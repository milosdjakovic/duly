//! Sync conflict copies and duplicate invoice numbers (F017). A sync service that sees a file
//! changed on two computers keeps both: the second as a copy beside the first. The app finds
//! those copies, shows both texts, and keeps the one the user picks; the other goes to the trash.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use serde::Serialize;

use crate::invoices;
use crate::vault::{EntryKind, Result, Vault, VaultError, VaultPath};

/// A record file and a sync service's copy of it.
#[derive(Debug, Clone, PartialEq, Serialize, serde::Deserialize, specta::Type)]
pub struct Conflict {
    pub original: String,
    pub copy: String,
}

/// Both texts, to choose between.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct ConflictTexts {
    pub original: String,
    pub copy: String,
}

/// Two or more invoices of one company with the same number.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct DuplicateNumber {
    pub company: String,
    pub number: String,
    pub paths: Vec<String>,
}

/// The name of the file `stem` is a sync copy of, if it is one:
/// iCloud `name 2`, Google Drive `name (1)`, Dropbox and Nextcloud `name (… conflicted copy …)`,
/// Syncthing `name.sync-conflict-<date>-<time>-<id>`.
fn original_stem(stem: &str) -> Option<&str> {
    if let Some(i) = stem.find(".sync-conflict-") {
        return Some(&stem[..i]);
    }
    if let Some(open) = stem.rfind(" (")
        && stem.ends_with(')')
    {
        let inside = &stem[open + 2..stem.len() - 1];
        if inside.contains("conflicted copy")
            || inside.chars().all(|c| c.is_ascii_digit()) && !inside.is_empty()
        {
            return Some(&stem[..open]);
        }
    }
    if let Some(space) = stem.rfind(' ') {
        let n = &stem[space + 1..];
        if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) {
            return Some(&stem[..space]);
        }
    }
    None
}

/// Every sync copy of a record (`.toml`) or template (`.md`) whose original is there too.
pub fn find(vault: &Vault) -> Result<Vec<Conflict>> {
    let store = vault.store();
    let mut out = Vec::new();
    let mut todo = vec![VaultPath::root()];
    while let Some(dir) = todo.pop() {
        for entry in store.list(&dir)? {
            let rel = entry.path.as_str().to_owned();
            if rel.starts_with("output") {
                continue;
            }
            if entry.kind == EntryKind::Folder {
                todo.push(entry.path);
                continue;
            }
            let (folder, file) = rel.rsplit_once('/').unwrap_or(("", rel.as_str()));
            let Some((stem, ext)) = file.rsplit_once('.') else {
                continue;
            };
            if !matches!(ext, "toml" | "md") {
                continue;
            }
            let Some(orig) = original_stem(stem) else {
                continue;
            };
            let original = if folder.is_empty() {
                format!("{orig}.{ext}")
            } else {
                format!("{folder}/{orig}.{ext}")
            };
            if store.exists(&VaultPath::new(&original)?) {
                out.push(Conflict {
                    original,
                    copy: rel,
                });
            }
        }
    }
    out.sort_by(|a, b| a.copy.cmp(&b.copy));
    Ok(out)
}

fn checked(vault: &Vault, c: &Conflict) -> Result<(VaultPath, VaultPath)> {
    let found = find(vault)?;
    if !found.contains(c) {
        return Err(VaultError::NotFound {
            path: c.copy.clone(),
        });
    }
    Ok((VaultPath::new(&c.original)?, VaultPath::new(&c.copy)?))
}

/// The two texts of `c`.
pub fn texts(vault: &Vault, c: &Conflict) -> Result<ConflictTexts> {
    let (original, copy) = checked(vault, c)?;
    let read = |p: &VaultPath| -> Result<String> { Ok(vault.store().read(p)?.unwrap_or_default()) };
    Ok(ConflictTexts {
        original: read(&original)?,
        copy: read(&copy)?,
    })
}

/// Keeps the copy's text (`keep_copy`) or the original's; either way the copy goes to the trash.
pub fn resolve(vault: &Vault, c: &Conflict, keep_copy: bool) -> Result<()> {
    let (original, copy) = checked(vault, c)?;
    if keep_copy {
        let text = vault.store().read(&copy)?.unwrap_or_default();
        // The original goes to the trash too, so nothing is lost.
        vault.store().trash(&original)?;
        vault.store().write(&original, &text)?;
    }
    vault.store().trash(&copy)
}

/// Invoices of one company sharing a number.
pub fn duplicate_numbers(vault: &Vault, today: NaiveDate) -> Result<Vec<DuplicateNumber>> {
    let mut seen: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for card in invoices::list(vault, today)? {
        if let (Some(company), Some(number)) = (card.identity.clone(), card.number.clone())
            && card.status != "draft"
        {
            seen.entry((company, number)).or_default().push(card.path);
        }
    }
    Ok(seen
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .map(|((company, number), paths)| DuplicateNumber {
            company,
            number,
            paths,
        })
        .collect())
}

#[cfg(test)]
mod tests;
