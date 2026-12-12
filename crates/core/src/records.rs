//! Helpers shared by the record modules (companies in `identities.rs`, clients in `clients.rs`):
//! file names from names, placeholder keys, revisions, and the save result.

use serde::Serialize;

use crate::model::CustomField;
use crate::setup::{Problem, error_line, error_summary};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum SaveResult {
    Saved {
        slug: String,
        revision: String,
    },
    /// The file changed on disk since it was opened (or was deleted). Nothing was written.
    ChangedOnDisk,
}

/// ASCII lowercase letters and digits, other runs replaced by `sep`; `fallback` if nothing is left.
pub fn word(text: &str, sep: char, fallback: &str) -> String {
    let mut out = String::new();
    for c in deunicode::deunicode(text).to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.is_empty() && !out.ends_with(sep) {
            out.push(sep);
        }
    }
    out.truncate(60);
    let out = out.trim_end_matches(sep);
    if out.is_empty() {
        fallback.to_owned()
    } else {
        out.to_owned()
    }
}

/// `base`, or `base<sep>2`, `base<sep>3`… whichever isn't taken (case ignored).
pub fn unique(base: &str, taken: &[String], sep: char) -> String {
    let mut candidate = base.to_owned();
    let mut n = 2;
    while taken.iter().any(|t| t.eq_ignore_ascii_case(&candidate)) {
        candidate = format!("{base}{sep}{n}");
        n += 1;
    }
    candidate
}

/// Gives new custom fields a placeholder key from their label. Existing keys never change:
/// placeholders refer to them.
pub fn fill_custom_keys(fields: &mut [CustomField]) {
    let mut keys: Vec<String> = fields.iter().filter_map(|c| c.key.clone()).collect();
    for field in fields {
        if field.key.as_deref().is_none_or(|k| k.trim().is_empty()) {
            let key = unique(&word(&field.label, '_', "field"), &keys, '_');
            keys.push(key.clone());
            field.key = Some(key);
        }
    }
}

/// A file the app can't use, for a list card.
pub fn problem(path: String, message: &str) -> Problem {
    Problem {
        path,
        line: error_line(message),
        message: error_summary(message),
    }
}

/// FNV-1a of the file's text: stable across runs and machines, enough to notice a change.
pub fn revision(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// [`revision`] of a file that may not exist: a missing file has the revision "none", so saving
/// a file that didn't exist when the form opened fails if someone created it meanwhile.
pub fn revision_of(text: Option<&str>) -> String {
    text.map_or_else(|| "none".to_owned(), revision)
}

/// Every `.toml` file under `dir`, in subfolders too. A missing folder has none.
pub fn toml_files(
    vault: &crate::vault::Vault,
    dir: &crate::vault::VaultPath,
) -> crate::vault::Result<Vec<crate::vault::VaultPath>> {
    use crate::vault::EntryKind;
    let mut out = Vec::new();
    for entry in vault.store().list(dir)? {
        match entry.kind {
            EntryKind::Folder => out.extend(toml_files(vault, &entry.path)?),
            EntryKind::File if entry.path.as_str().ends_with(".toml") => out.push(entry.path),
            EntryKind::File => {}
        }
    }
    Ok(out)
}
