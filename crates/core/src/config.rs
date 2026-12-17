//! Per-machine app config: current vault, recent vaults. Not synced, not in the vault.
//! See docs/architecture/storage.md ("App config"). The folder is passed in, so tests use temp dirs.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::Extra;
use crate::vault::{atomic_write, keep_aside};

/// File name inside the app's config folder.
pub const FILE: &str = "config.toml";
/// How many vaults the recent list keeps.
pub const MAX_RECENT: usize = 10;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct AppConfig {
    /// Folder of the vault that opens on start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_vault: Option<String>,
    /// Latest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub recent: Vec<RecentVault>,
    /// The folder invoice PDFs were last exported to, offered again next time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub export_folder: Option<String>,
    /// `light` or `dark`; none = follow the system (F029). Per machine, never in the vault.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<String>,
    /// What agents may do through the `duly` command and MCP server (F033, decision 0021).
    #[serde(default, skip_serializing_if = "AgentsConfig::is_off")]
    pub agents: AgentsConfig,
    /// Vaults whose history this computer keeps (F034): one entry each, absent when off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub history: Vec<HistoryConfig>,
    /// The menu bar icon, opening at login and the daily notification (#3): each off by default.
    #[serde(default, skip_serializing_if = "BackgroundConfig::is_off")]
    pub background: BackgroundConfig,
    /// Keys this version doesn't know (a newer version may have written them).
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct RecentVault {
    pub path: String,
    #[serde(default)]
    pub name: String,
    /// RFC 3339.
    #[serde(default)]
    pub last_opened: String,
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// Reads and writes `config.toml` in one folder.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    dir: PathBuf,
    /// Set when the file exists but couldn't be read: saving would overwrite recents that may be fine.
    read_only: std::cell::Cell<bool>,
}

impl ConfigStore {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            read_only: std::cell::Cell::new(false),
        }
    }

    /// The folder the config is in (the agents' activity log is kept there too).
    pub fn dir(&self) -> &std::path::Path {
        &self.dir
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join(FILE)
    }

    /// Never fails: startup must go on. A missing file is a fresh start. An unreadable one is kept
    /// as `config.toml.broken-<stamp>` and reported, so recent vaults are never lost silently.
    pub fn load(&self, stamp: &str) -> (AppConfig, Option<String>) {
        let path = self.path();
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return (AppConfig::default(), None);
            }
            Err(e) => {
                self.read_only.set(true);
                let warning = format!(
                    "Couldn't read the app settings at {}: {e}. Recent vaults won't be saved until the app restarts.",
                    path.display()
                );
                return (AppConfig::default(), Some(warning));
            }
        };
        match toml::from_str(&text) {
            Ok(config) => (config, None),
            Err(e) => {
                let kept = match keep_aside(&path, stamp) {
                    Ok(kept) => format!("It was kept as {}.", kept.display()),
                    Err(err) => format!("It couldn't be moved aside: {err}."),
                };
                let warning = format!(
                    "The app settings file was unreadable, so recent vaults were reset. {kept} ({e})"
                );
                (AppConfig::default(), Some(warning))
            }
        }
    }

    pub fn save(&self, config: &AppConfig) -> Result<(), String> {
        if self.read_only.get() {
            return Err(format!(
                "The app settings at {} weren't saved: they couldn't be read.",
                self.path().display()
            ));
        }
        let text = toml::to_string(config).map_err(|e| e.to_string())?;
        atomic_write(&self.path(), text.as_bytes()).map_err(|e| {
            format!(
                "Couldn't save the app settings at {}: {e}",
                self.path().display()
            )
        })
    }
}

/// The [`Settings`](crate::ports::Settings) adapter: a broken file is kept aside under the time.
impl crate::ports::Settings for ConfigStore {
    fn load(&self) -> (AppConfig, Option<String>) {
        ConfigStore::load(self, &crate::clock::stamp())
    }
    fn save(&self, config: &AppConfig) -> Result<(), String> {
        ConfigStore::save(self, config)
    }
}

impl AppConfig {
    /// Makes `path` the current vault and puts it first in the recent list.
    pub fn remember(&mut self, path: &str, name: &str, now: &str) {
        let path = normalize(path);
        let path = path.as_str();
        let extra = match self.recent.iter().position(|r| r.path == path) {
            Some(i) => self.recent.remove(i).extra,
            None => Extra::default(),
        };
        self.recent.insert(
            0,
            RecentVault {
                path: path.to_owned(),
                name: name.to_owned(),
                last_opened: now.to_owned(),
                extra,
            },
        );
        self.recent.truncate(MAX_RECENT);
        self.current_vault = Some(path.to_owned());
    }

    /// Removes `path` from the recent list (the folder is untouched). If it was current, no vault
    /// is current any more.
    pub fn forget(&mut self, path: &str) {
        let path = normalize(path);
        let path = path.as_str();
        self.recent.retain(|r| r.path != path);
        if self.current_vault.as_deref() == Some(path) {
            self.current_vault = None;
        }
    }
}

/// `/a/V/` and `/a/V` are the same folder. The root (`/`, `C:\\`) keeps its separator.
fn normalize(path: &str) -> String {
    let trimmed = path.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() || trimmed.ends_with(':') {
        path.to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> (tempfile::TempDir, ConfigStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = ConfigStore::new(dir.path().join("Config Folder"));
        (dir, store)
    }

    #[test]
    fn fresh_start_has_no_vault_and_no_warning() {
        let (_dir, store) = store();
        assert_eq!(store.load("s"), (AppConfig::default(), None));
    }

    #[test]
    fn saved_config_loads_back_and_folder_is_created() {
        let (_dir, store) = store();
        let mut config = AppConfig::default();
        config.remember("/Users/x/Računi", "Računi", "2026-12-07T10:00:00+01:00");
        store.save(&config).unwrap();
        assert_eq!(
            std::fs::read_to_string(store.path()).unwrap(),
            "current_vault = \"/Users/x/Računi\"\n\n[[recent]]\npath = \"/Users/x/Računi\"\nname = \"Računi\"\nlast_opened = \"2026-12-07T10:00:00+01:00\"\n"
        );
        assert_eq!(store.load("s"), (config, None));
    }

    #[test]
    fn unknown_keys_in_config_survive_a_save() {
        let (_dir, store) = store();
        std::fs::create_dir_all(&store.dir).unwrap();
        std::fs::write(store.path(), "window_width = 900\n[[recent]]\npath = \"/a\"\nname = \"A\"\nlast_opened = \"t\"\npinned = true\n").unwrap(); // allow-direct-write
        let (mut config, _) = store.load("s");
        config.remember("/b", "B", "t2");
        store.save(&config).unwrap();
        let text = std::fs::read_to_string(store.path()).unwrap();
        assert!(
            text.starts_with("current_vault = \"/b\"\nwindow_width = 900\n"),
            "{text}"
        );
        assert!(
            text.contains("path = \"/a\"\nname = \"A\"\nlast_opened = \"t\"\npinned = true\n"),
            "{text}"
        );
    }

    #[test]
    fn unreadable_config_is_kept_aside_and_reported() {
        let (_dir, store) = store();
        std::fs::create_dir_all(&store.dir).unwrap();
        std::fs::write(store.path(), "recent = [oops").unwrap(); // allow-direct-write
        let (config, warning) = store.load("20261207-100000");
        assert_eq!(config, AppConfig::default());
        assert!(
            warning
                .unwrap()
                .contains("config.toml.broken-20261207-100000")
        );
        assert_eq!(
            std::fs::read_to_string(store.dir.join("config.toml.broken-20261207-100000")).unwrap(),
            "recent = [oops"
        );
        assert!(!store.path().exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_config_that_cannot_be_read_is_never_overwritten() {
        use std::os::unix::fs::PermissionsExt;
        let (_dir, store) = store();
        std::fs::create_dir_all(&store.dir).unwrap();
        std::fs::write(store.path(), "current_vault = \"/a\"\n").unwrap(); // allow-direct-write
        let mode =
            |m| std::fs::set_permissions(store.path(), std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o000);
        let (config, warning) = store.load("s");
        let saved = store.save(&config);
        mode(0o644);
        assert_eq!(config, AppConfig::default());
        assert!(warning.is_some());
        assert!(saved.is_err());
        assert_eq!(
            std::fs::read_to_string(store.path()).unwrap(),
            "current_vault = \"/a\"\n"
        );
    }

    #[test]
    fn a_recent_entry_without_name_or_date_does_not_lose_the_others() {
        let (_dir, store) = store();
        std::fs::create_dir_all(&store.dir).unwrap();
        std::fs::write(store.path(), "[[recent]]\npath = \"/a\"\n[[recent]]\npath = \"/b\"\nname = \"B\"\nlast_opened = \"t\"\n").unwrap(); // allow-direct-write
        let (config, warning) = store.load("s");
        assert_eq!(warning, None);
        assert_eq!(config.recent.len(), 2);
    }

    #[test]
    fn the_same_folder_with_a_trailing_slash_is_one_recent_entry() {
        let mut config = AppConfig::default();
        config.remember("/a/V", "V", "t1");
        config.remember("/a/V/", "V", "t2");
        assert_eq!(config.recent.len(), 1);
        assert_eq!(config.current_vault.as_deref(), Some("/a/V"));
    }

    // scenario: SETUP-12
    #[test]
    fn recent_list_is_latest_first_without_duplicates_and_at_most_ten() {
        let mut config = AppConfig::default();
        for i in 0..12 {
            config.remember(&format!("/v{i}"), &format!("V{i}"), &format!("t{i}"));
        }
        config.remember("/v5", "V5 renamed", "t99");
        let paths: Vec<_> = config.recent.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "/v5", "/v11", "/v10", "/v9", "/v8", "/v7", "/v6", "/v4", "/v3", "/v2"
            ]
        );
        assert_eq!(config.recent[0].name, "V5 renamed");
        assert_eq!(config.recent[0].last_opened, "t99");
        assert_eq!(config.current_vault.as_deref(), Some("/v5"));
    }

    // scenario: SETUP-12
    #[test]
    fn forgetting_a_vault_only_changes_the_list() {
        let dir = tempfile::tempdir().unwrap();
        let vault = dir.path().join("v");
        std::fs::create_dir(&vault).unwrap();
        std::fs::write(vault.join("vault.toml"), "name = \"V\"\n").unwrap(); // allow-direct-write
        let path = vault.display().to_string();
        let mut config = AppConfig::default();
        config.remember("/other", "O", "t1");
        config.remember(&path, "V", "t2");
        config.forget(&path);
        assert_eq!(config.recent.len(), 1);
        assert_eq!(config.current_vault, None);
        assert_eq!(
            std::fs::read_to_string(vault.join("vault.toml")).unwrap(),
            "name = \"V\"\n"
        );
    }
}

/// Agents' access: off unless turned on, and only to the vaults listed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct AgentsConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub vaults: Vec<AgentVault>,
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl AgentsConfig {
    fn is_off(&self) -> bool {
        *self == Self::default()
    }
}

/// A vault agents may use: `read` (look only) or `drafts` (also prepare drafts).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct AgentVault {
    pub path: String,
    pub access: String,
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// A vault's history on this computer: kept while the entry is here; pushed to `remote` (the
/// user's own repository) by hand, or after each change when `push_after`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct HistoryConfig {
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remote: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub push_after: bool,
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

/// What this computer does around the window (#3): each off until turned on.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct BackgroundConfig {
    /// An icon in the menu bar (the tray on Windows and Linux); closing the window keeps the app there.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tray: bool,
    /// The OS opens the app when the user signs in.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub at_login: bool,
    /// A notification of what's due, once a day.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub daily: bool,
    /// The day the last one showed, `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notified_on: Option<String>,
    #[serde(flatten, default, skip_serializing_if = "Extra::is_empty")]
    pub extra: Extra,
}

impl BackgroundConfig {
    fn is_off(&self) -> bool {
        *self == Self::default()
    }
}
