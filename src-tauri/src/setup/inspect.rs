//! What a folder is: a vault, empty, something else, a damaged vault, too new, or not there.
//! Reads only; never writes.

use std::path::Path;

use serde::Serialize;

use crate::model::VaultSettings;
use crate::vault::{EntryKind, FileVault, Vault, VaultError, VaultPath, VaultStore};

/// Folders that hold the vault's records. The problem scan looks only in these (and top-level files).
pub(crate) const VAULT_FOLDERS: &[&str] = &[
    "identities",
    "clients",
    "invoices",
    "schedules",
    "blocks",
    "templates",
];

/// System files that don't make a folder "not empty".
const IGNORED: &[&str] = &[".DS_Store", ".localized", "desktop.ini", "Thumbs.db"];

/// macOS iCloud placeholder of a `vault.toml` that isn't downloaded yet.
const VAULT_TOML_IN_CLOUD: &str = ".vault.toml.icloud";

/// Top-level entries that only a vault has. Any of them without `vault.toml` means "damaged".
const VAULT_MARKERS: &[&str] = &[
    "identities",
    "clients",
    "invoices",
    "schedules",
    "blocks",
    "templates",
    "services.toml",
    "tax.toml",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum FolderState {
    /// A readable vault of this version or older.
    Vault { name: String },
    /// The path doesn't exist or isn't a folder (moved, drive not connected).
    Missing,
    /// Couldn't be read (permissions, offline cloud folder).
    Unreachable { message: String },
    /// Exists and has no visible files.
    Empty,
    /// Has files or folders (`items` at the top level), none of them a vault's.
    NotAVault { items: u32 },
    /// Has a vault's folders, but `vault.toml` is missing or unreadable.
    Damaged {
        found: Found,
        problem: String,
        line: Option<u32>,
    },
    /// Written by a newer version of the app.
    TooNew { found: u32, supported: u32 },
}

/// What a damaged vault still holds, so the user recognizes it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, specta::Type)]
pub struct Found {
    pub identities: u32,
    pub clients: u32,
    pub invoices: u32,
    pub schedules: u32,
}

/// Looks at `root` once.
pub fn inspect(root: &Path) -> FolderState {
    let store = match FileVault::open(root) {
        Ok(store) => store,
        Err(_) => return FolderState::Missing,
    };
    // Every entry counts here, hidden or oddly named, so nothing is written next to files the
    // user didn't see listed; only system clutter is ignored.
    let top: Vec<String> = match std::fs::read_dir(root) {
        Ok(entries) => entries
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !IGNORED.contains(&n.as_str()))
            .collect(),
        Err(e) => {
            return FolderState::Unreachable {
                message: e.to_string(),
            };
        }
    };
    let has = |name: &str| top.iter().any(|n| n == name);
    if !has("vault.toml") && has(VAULT_TOML_IN_CLOUD) {
        return FolderState::Unreachable {
            message: "vault.toml is still downloading from iCloud".into(),
        };
    }
    if top.is_empty() {
        return FolderState::Empty;
    }
    if !has("vault.toml") {
        if !VAULT_MARKERS.iter().any(|m| has(m)) {
            return FolderState::NotAVault {
                items: top.len() as u32,
            };
        }
        return damaged(&store, "vault.toml is missing".into(), None);
    }

    let vault = Vault::new(store.clone());
    match vault.load::<VaultSettings>(&VaultSettings::path()) {
        Ok(settings) => {
            let name = settings
                .and_then(|s| s.name)
                .filter(|n| !n.trim().is_empty());
            FolderState::Vault {
                name: name.unwrap_or_else(|| folder_name(root)),
            }
        }
        Err(VaultError::TooNew {
            found, supported, ..
        }) => FolderState::TooNew { found, supported },
        Err(VaultError::Io { message, .. }) => FolderState::Unreachable { message },
        Err(VaultError::Parse { message, .. } | VaultError::Invalid { message, .. }) => {
            let line = super::error_line(&message);
            let summary = super::error_summary(&message);
            damaged(&store, format!("vault.toml can't be read: {summary}"), line)
        }
        Err(e) => unreachable(e),
    }
}

/// Like [`inspect`], but a missing or unreachable folder is tried again `tries - 1` more times,
/// calling `wait` in between: cloud folders can take a moment to appear or download.
pub fn inspect_patiently(root: &Path, tries: u32, mut wait: impl FnMut()) -> FolderState {
    let mut state = inspect(root);
    for _ in 1..tries {
        if !matches!(
            state,
            FolderState::Missing | FolderState::Unreachable { .. }
        ) {
            break;
        }
        wait();
        state = inspect(root);
    }
    state
}

fn unreachable(e: VaultError) -> FolderState {
    FolderState::Unreachable {
        message: e.to_string(),
    }
}

fn folder_name(root: &Path) -> String {
    root.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| root.display().to_string())
}

fn damaged(store: &FileVault, problem: String, line: Option<u32>) -> FolderState {
    let found = Found {
        identities: count(store, "identities", false, |k, _| k == EntryKind::Folder),
        clients: count(store, "clients", false, is_toml),
        invoices: count(store, "invoices", true, is_toml),
        schedules: count(store, "schedules", false, is_toml),
    };
    FolderState::Damaged {
        found,
        problem,
        line,
    }
}

fn is_toml(kind: EntryKind, path: &VaultPath) -> bool {
    kind == EntryKind::File && path.as_str().ends_with(".toml")
}

/// Entries in `dir` (and below it if `deep`) that match. Unreadable folders count as empty:
/// this is only for showing the user what's there.
fn count(
    store: &FileVault,
    dir: &str,
    deep: bool,
    matches: fn(EntryKind, &VaultPath) -> bool,
) -> u32 {
    let Ok(dir) = VaultPath::new(dir) else {
        return 0;
    };
    let mut n = 0;
    let mut todo = vec![dir];
    while let Some(dir) = todo.pop() {
        for entry in store.list(&dir).unwrap_or_default() {
            if matches(entry.kind, &entry.path) {
                n += 1;
            }
            if deep && entry.kind == EntryKind::Folder {
                todo.push(entry.path);
            }
        }
    }
    n
}

#[cfg(test)]
mod tests;
