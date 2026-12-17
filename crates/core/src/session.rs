//! The app's state between screens: app config plus the open vault. Commands are thin wrappers
//! around this, so it's tested without a window. Clock and waiting are passed in.

use std::path::Path;

use serde::Serialize;

use crate::config::AppConfig;
use crate::ports::Settings;
use crate::setup::{self, FolderState, Outcome, Problem};
use crate::vault::{FileVault, Result, VaultError};

/// The vault that is open now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct OpenVault {
    pub path: String,
    pub name: String,
    pub problems: Vec<Problem>,
}

/// The last vault couldn't be opened at start.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Notice {
    pub path: String,
    pub name: String,
    pub state: FolderState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct RecentEntry {
    pub path: String,
    pub name: String,
    pub last_opened: String,
    /// The folder isn't there now (moved, drive not connected).
    pub missing: bool,
}

/// Everything the welcome and settings screens show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Status {
    pub vault: Option<OpenVault>,
    pub notice: Option<Notice>,
    pub recent: Vec<RecentEntry>,
    /// Problems with the app's own settings file, shown once.
    pub warning: Option<String>,
}

pub struct Session {
    store: Box<dyn Settings>,
    /// Where this program keeps its own data (history, the agents' log); only handed back.
    data_dir: std::path::PathBuf,
    config: AppConfig,
    vault: Option<OpenVault>,
    notice: Option<Notice>,
    warning: Option<String>,
    started: bool,
}

impl Session {
    /// Reads the app config. Cheap: the last vault is reopened by [`Session::start`].
    pub fn load(store: Box<dyn Settings>, data_dir: std::path::PathBuf) -> Self {
        let (config, warning) = store.load();
        Self {
            store,
            data_dir,
            config,
            vault: None,
            notice: None,
            warning,
            started: false,
        }
    }

    /// Reopens the last vault, once per run. A folder that isn't there yet gets `tries` looks,
    /// with `wait` in between. Never creates or switches anything: if it fails, there's a notice.
    pub fn start(&mut self, now: &str, tries: u32, wait: impl FnMut()) -> Result<Status> {
        if let Some(path) = self.begin_start() {
            let state = setup::inspect_patiently(Path::new(&path), tries, wait);
            self.finish_start(&path, state, now);
        }
        Ok(self.status())
    }

    /// First half of [`Session::start`]: the folder to look for, once per run. The caller looks
    /// (and waits) without holding the session, then calls [`Session::finish_start`].
    pub fn begin_start(&mut self) -> Option<String> {
        if std::mem::replace(&mut self.started, true) {
            return None;
        }
        self.config.current_vault.clone()
    }

    /// Opens the last vault if it was found; otherwise a notice. Never fails: start must go on.
    pub fn finish_start(&mut self, path: &str, state: FolderState, now: &str) {
        let state = match state {
            FolderState::Vault { .. } => match self.open(path, None, now) {
                Ok(Outcome::Ready { .. }) => return,
                Ok(Outcome::Refused { state }) => state,
                Err(e) => FolderState::Unreachable {
                    message: e.to_string(),
                },
            },
            state => state,
        };
        self.notice = Some(self.notice_for(path, state));
    }

    pub fn status(&self) -> Status {
        Status {
            vault: self.vault.clone(),
            notice: self.notice.clone(),
            recent: self
                .config
                .recent
                .iter()
                .map(|r| RecentEntry {
                    path: r.path.clone(),
                    name: r.name.clone(),
                    last_opened: r.last_opened.clone(),
                    missing: !Path::new(&r.path).is_dir(),
                })
                .collect(),
            warning: self.warning.clone(),
        }
    }

    /// Opens the vault at `path`. `replacing`: the recent entry it was located for (dropped on success).
    pub fn open(&mut self, path: &str, replacing: Option<&str>, now: &str) -> Result<Outcome> {
        let outcome = setup::open(Path::new(path))?;
        self.opened(path, &outcome, replacing, now);
        Ok(outcome)
    }

    pub fn create(
        &mut self,
        path: &str,
        name: &str,
        inside_other_files: bool,
        replacing: Option<&str>,
        now: &str,
    ) -> Result<Outcome> {
        let outcome = setup::create(Path::new(path), name, inside_other_files)?;
        self.opened(path, &outcome, replacing, now);
        Ok(outcome)
    }

    pub fn repair(
        &mut self,
        path: &str,
        replacing: Option<&str>,
        stamp: &str,
        now: &str,
    ) -> Result<Outcome> {
        let outcome = setup::repair(Path::new(path), stamp)?;
        self.opened(path, &outcome, replacing, now);
        Ok(outcome)
    }

    pub fn forget(&mut self, path: &str) -> Result<Status> {
        self.config.forget(path);
        self.save_config();
        Ok(self.status())
    }

    /// Writes the agent guide into the open vault again.
    pub fn restore_guide(&self) -> Result<()> {
        let Some(path) = self.current_path() else {
            return Err(VaultError::NotFound {
                path: String::new(),
            });
        };
        setup::guide::restore(&FileVault::open(path)?)?;
        Ok(())
    }

    /// After an action: a ready vault becomes the open one and is remembered.
    fn opened(&mut self, path: &str, outcome: &Outcome, replacing: Option<&str>, now: &str) {
        let Outcome::Ready { name, problems } = outcome else {
            return;
        };
        self.vault = Some(OpenVault {
            path: path.to_owned(),
            name: name.clone(),
            problems: problems.clone(),
        });
        self.notice = None;
        if let Some(old) = replacing.filter(|old| *old != path) {
            self.config.forget(old);
        }
        self.config.remember(path, name, now);
        self.save_config();
    }

    /// The folder PDFs were last exported to on this machine.
    pub fn export_folder(&self) -> Option<String> {
        self.config.export_folder.clone()
    }

    pub fn set_export_folder(&mut self, folder: &str) {
        if self.config.export_folder.as_deref() != Some(folder) {
            self.config.export_folder = Some(folder.to_owned());
            self.save_config();
        }
    }

    /// What agents may do (F033).
    pub fn agents(&self) -> &crate::config::AgentsConfig {
        &self.config.agents
    }

    /// Agents' settings as on disk now: `duly agents` may have changed them while the app runs.
    pub fn reload_agents(&mut self) {
        if let (disk, None) = self.store.load() {
            self.config.agents = disk.agents;
        }
    }

    /// Changes what agents may do, saved at once.
    pub fn set_agents(&mut self, agents: crate::config::AgentsConfig) {
        self.config.agents = agents;
        self.write_config();
    }

    /// The vaults this computer opened lately, latest first, and the open one.
    pub fn known_vaults(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        if let Some(v) = &self.vault {
            out.push((v.path.clone(), v.name.clone()));
        }
        for r in &self.config.recent {
            if !out.iter().any(|(p, _)| *p == r.path) {
                out.push((r.path.clone(), r.name.clone()));
            }
        }
        out
    }

    /// This computer's history settings for the vault at `path`, when its history is kept (F034).
    pub fn history_for(&self, path: &str) -> Option<crate::config::HistoryConfig> {
        self.config.history.iter().find(|h| h.path == path).cloned()
    }

    /// Keeps (`Some`) or stops keeping (`None`) the history of the vault at `path`, saved at once.
    pub fn set_history(&mut self, path: &str, history: Option<crate::config::HistoryConfig>) {
        self.config.history.retain(|h| h.path != path);
        self.config.history.extend(history);
        self.save_config();
    }

    pub fn current(&self) -> Option<String> {
        self.vault.as_ref().map(|v| v.path.clone())
    }

    pub fn config_dir(&self) -> std::path::PathBuf {
        self.data_dir.clone()
    }

    /// `light`, `dark` or `system` (F029).
    pub fn appearance(&self) -> &str {
        match self.config.appearance.as_deref() {
            Some(a @ ("light" | "dark")) => a,
            _ => "system",
        }
    }

    /// Sets the appearance for this machine; `system` follows the OS.
    pub fn set_appearance(&mut self, appearance: &str) -> std::result::Result<(), String> {
        let value = match appearance {
            "light" | "dark" => Some(appearance.to_owned()),
            "system" => None,
            other => {
                return Err(format!(
                    "\"{other}\" isn't an appearance: light, dark or system."
                ));
            }
        };
        if self.config.appearance != value {
            self.config.appearance = value;
            self.save_config();
        }
        Ok(())
    }

    /// The menu bar icon, opening at login and the daily notification, as this computer has them.
    pub fn background(&self) -> &crate::config::BackgroundConfig {
        &self.config.background
    }

    /// Turns the three switches on or off (#3); the day of the last notification stays.
    pub fn set_background(&mut self, tray: bool, at_login: bool, daily: bool) {
        let b = &mut self.config.background;
        if (b.tray, b.at_login, b.daily) != (tray, at_login, daily) {
            (b.tray, b.at_login, b.daily) = (tray, at_login, daily);
            self.save_config();
        }
    }

    /// Records that the day's notification showed on `day`.
    pub fn notified_on(&mut self, day: chrono::NaiveDate) {
        self.config.background.notified_on = Some(day.to_string());
        self.save_config();
    }

    /// A failed save of the app config doesn't stop the user; it's reported.
    /// Saves the config, keeping the agents' settings as on disk (`duly agents` owns them too).
    fn save_config(&mut self) {
        self.reload_agents();
        self.write_config();
    }

    fn write_config(&mut self) {
        if let Err(e) = self.store.save(&self.config) {
            self.warning = Some(e);
        }
    }

    fn notice_for(&self, path: &str, state: FolderState) -> Notice {
        let name = self
            .config
            .recent
            .iter()
            .find(|r| r.path == path)
            .map(|r| r.name.clone())
            .unwrap_or_else(|| path.to_owned());
        Notice {
            path: path.to_owned(),
            name,
            state,
        }
    }

    /// Looks at the open vault's files again and keeps the result for [`Session::status`].
    pub fn refresh_problems(&mut self) -> Result<Vec<Problem>> {
        let vault = self.vault.as_mut().ok_or_else(|| VaultError::NotFound {
            path: String::new(),
        })?;
        let found = setup::problems(&FileVault::open(Path::new(&vault.path))?)?;
        vault.problems = found.clone();
        Ok(found)
    }

    pub fn current_path(&self) -> Option<&str> {
        self.vault.as_ref().map(|v| v.path.as_str())
    }

    /// The open vault's records. Commands hold the session lock while they use it, so two
    /// saves from this app never interleave.
    pub fn records(&self) -> Result<crate::vault::Vault> {
        let path = self.current_path().ok_or_else(|| VaultError::NotFound {
            path: String::new(),
        })?;
        Ok(crate::vault::Vault::new(FileVault::open(Path::new(path))?))
    }
}

#[cfg(test)]
mod tests;
