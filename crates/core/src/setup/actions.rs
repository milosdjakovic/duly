//! Create, make, repair and open a vault folder. Each one inspects the folder first and refuses
//! (writing nothing) unless the folder is in a state the action is meant for.

use std::path::Path;

use serde::Serialize;

use super::{FolderState, VAULT_FOLDERS, error_line, error_summary, guide, inspect};
use crate::model::VaultSettings;
use crate::vault::{EntryKind, FileVault, Result, Vault, VaultPath, VaultStore, keep_aside};

/// Result of create, repair and open.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum Outcome {
    /// The vault is ready to use.
    Ready {
        name: String,
        problems: Vec<Problem>,
    },
    /// Nothing was written; the folder is in this state (the UI explains and offers the next step).
    Refused { state: FolderState },
}

/// A file in the vault that can't be read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct Problem {
    /// Vault-relative, with `/`.
    pub path: String,
    pub message: String,
    pub line: Option<u32>,
}

/// Creates a vault named `name` in `root` (created if missing). Refuses a folder that already is
/// a vault (open it instead), a damaged or newer one, and a folder with other files unless
/// `inside_other_files` (the user confirmed). "Make it a vault" is this with the folder's name.
pub fn create(root: &Path, name: &str, inside_other_files: bool) -> Result<Outcome> {
    match inspect(root) {
        FolderState::Missing | FolderState::Empty => {}
        FolderState::NotAVault { .. } if inside_other_files => {}
        state => return Ok(Outcome::Refused { state }),
    }
    let store = FileVault::create(root)?;
    write_new_vault(store, name)
}

/// Repairs a damaged vault: keeps an unreadable `vault.toml` as `vault.toml.broken-<stamp>`,
/// writes a fresh one and the agent guide. Touches no other file.
pub fn repair(root: &Path, stamp: &str) -> Result<Outcome> {
    let state = inspect(root);
    if !matches!(state, FolderState::Damaged { .. }) {
        return Ok(Outcome::Refused { state });
    }
    let store = FileVault::open(root)?;
    let settings = VaultSettings::path();
    let file = root.join(settings.as_str());
    if file.is_file() {
        keep_aside(&file, stamp).map_err(|e| crate::vault::VaultError::io(&settings, e))?;
    }
    let name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Invoices".into());
    write_new_vault(store, &name)
}

fn write_new_vault(store: FileVault, name: &str) -> Result<Outcome> {
    let vault = Vault::new(store);
    let settings = VaultSettings {
        name: Some(name.to_owned()),
        ..VaultSettings::default()
    };
    vault.save(&VaultSettings::path(), &settings)?;
    let mut found = guide_problem(guide::install(vault.store()));
    found.extend(problems(vault.store())?);
    Ok(Outcome::Ready {
        name: name.to_owned(),
        problems: found,
    })
}

/// Opens a vault: finishes the format-2 step for v1 note groups, refreshes the agent guide's app
/// section and lists unreadable files.
pub fn open(root: &Path) -> Result<Outcome> {
    let name = match inspect(root) {
        FolderState::Vault { name } => name,
        state => return Ok(Outcome::Refused { state }),
    };
    let vault = Vault::new(FileVault::open(root)?);
    // Like the guide, never a reason not to open: the notes stay in vault.toml until it works.
    let mut found = match crate::blocks::adopt_note_groups(&vault) {
        Ok(_) => Vec::new(),
        Err(e) => vec![Problem {
            path: VaultSettings::path().to_string(),
            message: format!("Its notes for country groups couldn't be made into blocks yet: {e}"),
            line: None,
        }],
    };
    let store = vault.store();
    found.extend(guide_problem(guide::update(store)));
    found.extend(problems(store)?);
    Ok(Outcome::Ready {
        name,
        problems: found,
    })
}

/// The guide is a courtesy: failing to write it never stops a vault from opening.
fn guide_problem(result: Result<guide::GuideChange>) -> Vec<Problem> {
    match result {
        Ok(_) => Vec::new(),
        Err(e) => vec![Problem {
            path: "AGENTS.md".into(),
            message: format!("The agent guide couldn't be updated: {e}"),
            line: None,
        }],
    }
}

/// Every `.toml` file in the vault's own places (top level and the record folders) that isn't
/// valid TOML, and every folder there that can't be listed. Other folders aren't the app's.
pub fn problems(store: &dyn VaultStore) -> Result<Vec<Problem>> {
    let mut out = Vec::new();
    for entry in store.list(&VaultPath::root())? {
        match entry.kind {
            EntryKind::File => check_file(store, &entry.path, &mut out),
            EntryKind::Folder if VAULT_FOLDERS.contains(&entry.path.as_str()) => {
                collect_problems(store, &entry.path, &mut out)
            }
            EntryKind::Folder => {}
        }
    }
    Ok(out)
}

fn collect_problems(store: &dyn VaultStore, dir: &VaultPath, out: &mut Vec<Problem>) {
    let entries = match store.list(dir) {
        Ok(entries) => entries,
        Err(e) => {
            out.push(Problem {
                path: dir.to_string(),
                message: format!(
                    "This folder can't be read: {}",
                    error_summary(&e.to_string())
                ),
                line: None,
            });
            return;
        }
    };
    for entry in entries {
        match entry.kind {
            EntryKind::Folder => collect_problems(store, &entry.path, out),
            EntryKind::File => check_file(store, &entry.path, out),
        }
    }
}

fn check_file(store: &dyn VaultStore, path: &VaultPath, out: &mut Vec<Problem>) {
    if !path.as_str().ends_with(".toml") {
        return;
    }
    let message = match store.read(path) {
        Ok(Some(text)) => match text.parse::<toml_edit::DocumentMut>() {
            Ok(_) => return,
            Err(e) => e.to_string(),
        },
        Ok(None) => return, // deleted meanwhile
        Err(e) => e.to_string(),
    };
    out.push(Problem {
        path: path.to_string(),
        line: error_line(&message),
        message: error_summary(&message),
    });
}

#[cfg(test)]
mod tests;
