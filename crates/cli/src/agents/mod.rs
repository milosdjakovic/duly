//! Agents (F033, decision 0021): the `duly` command and its MCP server (`duly mcp`) run the same
//! core as the window. Off unless the user turns them on in Settings → Agents, and only on the
//! vaults listed there, each read only or also preparing drafts. Nothing is sent or locked here:
//! a draft an agent makes waits in the app for the user to check and send.

pub mod cli;
pub mod guard;
pub mod install;
pub mod manage;
pub mod mcp;
pub mod tools;

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::config::{AgentsConfig, AppConfig, ConfigStore};
use crate::vault::{FileVault, Vault};

/// The app's config folder, as the window uses it, found without the window.
pub fn config_dir() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("AGENT_CONFIG_DIR") {
        return Some(dir.into());
    }
    let name = if cfg!(target_os = "linux") {
        "duly"
    } else {
        "Duly"
    };
    dirs::config_dir().map(|d| d.join(name))
}

/// The home folder agents' settings and the command go in (tests and e2e point it elsewhere).
pub fn home_dir() -> Option<PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("AGENT_HOME") {
        return Some(dir.into());
    }
    dirs::home_dir()
}

/// What an agent may do with a vault.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Read,
    Drafts,
    /// Drafts, and the guard lets agents edit the vault's files directly (F037).
    Files,
}

/// The vault an agent asked for (`wanted`, else the one open in the app), if agents may use it.
pub fn gate(config: &AppConfig, wanted: Option<&str>) -> Result<(Vault, Access, String), String> {
    let agents: &AgentsConfig = &config.agents;
    if !agents.enabled {
        return Err(
            "Agents are off. Turn them on with `duly agents on`, or in Duly: Settings, Agents, \"Let agents use the app\"."
                .into(),
        );
    }
    let path = match wanted.map(str::trim).filter(|w| !w.is_empty()) {
        Some(w) => w.to_owned(),
        None => config
            .current_vault
            .clone()
            .ok_or("No vault is open in Duly; name one with --vault.")?,
    };
    let same = |a: &str| same_folder(a, &path);
    let allowed = agents
        .vaults
        .iter()
        .find(|v| same(&v.path))
        .ok_or_else(|| {
            format!("Agents may not use the vault at {path}: allow it with `duly agents allow`, or in Duly: Settings, Agents.")
        })?;
    let access = match allowed.access.as_str() {
        "drafts" => Access::Drafts,
        "files" => Access::Files,
        "read" => Access::Read,
        _ => {
            return Err(format!(
                "Agents may not use the vault at {path}: allow it with `duly agents allow`, or in Duly: Settings, Agents."
            ));
        }
    };
    let store = FileVault::open(Path::new(&path)).map_err(|e| e.to_string())?;
    Ok((Vault::new(store), access, path))
}

/// Records a step an agent took that changed the vault as one commit in its history, when this
/// computer keeps it (F045): "Agent: <summary>", then the files. Pushed when the user asked for
/// that. Before the window's watcher sees the change, so it isn't "Changed outside the app".
pub fn commit_step(config: &AppConfig, config_dir: &Path, vault: &str, summary: &str, now: &str) {
    let Some(h) = config
        .history
        .iter()
        .find(|h| Path::new(&h.path) == Path::new(vault))
    else {
        return;
    };
    let root = Path::new(vault);
    let git = crate::history::git_dir(config_dir, root);
    if !crate::history::exists(&git) {
        return;
    }
    let made = crate::history::snapshot_step(&git, root, now, &format!("Agent: {summary}"));
    if let (Ok(Some(_)), true, Some(remote)) = (&made, h.push_after, &h.remote) {
        let _ = crate::history::push(&git, remote);
    }
}

/// One thing an agent did, for Settings → Agents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct Activity {
    /// RFC 3339.
    pub at: String,
    pub tool: String,
    pub vault: String,
    /// What it read or changed, in a few words.
    pub summary: String,
    pub ok: bool,
}

const LOG: &str = "agent-activity.jsonl";
const KEEP: usize = 500;

/// Adds `a` to the activity log in `dir`, keeping the last few hundred.
pub fn record(dir: &Path, a: &Activity) {
    let path = dir.join(LOG);
    let mut lines: Vec<String> = std::fs::read_to_string(&path)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect();
    if let Ok(line) = serde_json::to_string(a) {
        lines.push(line);
    }
    let start = lines.len().saturating_sub(KEEP);
    let text = lines[start..].join("\n") + "\n";
    let _ = std::fs::create_dir_all(dir);
    let _ = crate::vault::atomic_write(&path, text.as_bytes());
}

/// The latest `n` entries, newest first.
pub fn recent(dir: &Path, n: usize) -> Vec<Activity> {
    std::fs::read_to_string(dir.join(LOG))
        .unwrap_or_default()
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str(l).ok())
        .take(n)
        .collect()
}

/// The app config in `dir`, read as the window reads it.
pub fn load_config(dir: &Path) -> AppConfig {
    ConfigStore::new(dir).load("agent").0
}

/// Writes a line to stderr (the command's messages; stdout carries results).
pub fn say(text: &str) {
    let _ = writeln!(std::io::stderr(), "{text}");
}

#[cfg(test)]
mod manage_tests;
#[cfg(test)]
mod tests;

/// A folder's real path: links and `..` resolved; on Windows without the `\\?\` prefix.
pub fn real_path(path: &str) -> Option<String> {
    let real = std::fs::canonicalize(path).ok()?.display().to_string();
    Some(
        real.strip_prefix(r"\\?\")
            .map(str::to_owned)
            .unwrap_or(real),
    )
}

/// Whether two paths name the same folder, however each is written.
pub fn same_folder(a: &str, b: &str) -> bool {
    Path::new(a) == Path::new(b) || real_path(a).is_some_and(|r| Some(r) == real_path(b))
}
