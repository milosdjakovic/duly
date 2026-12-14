//! Exports and backups (F017): invoices as CSV, sent invoices' PDFs by range, the vault as a zip
//! and a zip back into a folder. Files go where the user picks, never into the vault.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use serde::Serialize;

use crate::invoices::{self, compute};
use crate::vault::{Result, Vault, VaultError};

fn io(path: &Path, e: impl std::fmt::Display) -> VaultError {
    VaultError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    }
}

fn refuse(path: &Path, message: impl Into<String>) -> VaultError {
    VaultError::Invalid {
        path: path.display().to_string(),
        message: message.into(),
    }
}

/// `minor` as a plain decimal for the currency (`1234.50`), as a spreadsheet reads it.
pub(crate) fn plain(minor: i64, currency: &str) -> String {
    let digits = crate::money::minor_digits(currency);
    if digits == 0 {
        return minor.to_string();
    }
    let scale = 10_i64.pow(digits);
    let sign = if minor < 0 { "-" } else { "" };
    let m = minor.unsigned_abs();
    let s = scale.unsigned_abs();
    format!("{sign}{}.{:0width$}", m / s, m % s, width = digits as usize)
}

/// One CSV field: quoted when it holds a comma, quote or line break.
pub(crate) fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

pub const CSV_HEADER: &str = "number,kind,company,client,issue_date,supply_date,due_date,currency,subtotal,tax,total,paid,owed,status";

/// Every numbered invoice issued in `from..=to` (drafts left out), a row each, by issue date.
pub fn invoices_csv(
    vault: &Vault,
    from: NaiveDate,
    to: NaiveDate,
    today: NaiveDate,
) -> Result<String> {
    let mut rows: Vec<(String, String)> = Vec::new();
    for card in invoices::list(vault, today)? {
        if card.problem.is_some() || card.status == "draft" {
            continue;
        }
        let Some(issued) = card.issue_date.as_deref().and_then(compute::date) else {
            continue;
        };
        if issued < from || issued > to {
            continue;
        }
        let file = invoices::load(vault, &card.path, today)?;
        let c = &file.computed;
        let currency = c.currency.clone().unwrap_or_default();
        let money = |m: i64| plain(m, &currency);
        let t = &c.totals;
        let row = [
            card.number.clone().unwrap_or_default(),
            card.kind.clone().unwrap_or_else(|| "invoice".into()),
            c.from.name.clone(),
            c.to.name.clone(),
            compute::iso(issued),
            c.supply_date.clone(),
            c.due_date.clone().unwrap_or_default(),
            currency.clone(),
            money(t.subtotal),
            money(t.tax),
            money(t.total),
            money(invoices::payments::paid(&file.invoice)),
            money(file.owed),
            card.status.clone(),
        ]
        .iter()
        .map(|f| field(f))
        .collect::<Vec<_>>()
        .join(",");
        rows.push((
            format!(
                "{} {}",
                compute::iso(issued),
                card.number.unwrap_or_default()
            ),
            row,
        ));
    }
    rows.sort();
    let mut out = String::from(CSV_HEADER);
    out.push_str("\r\n");
    for (_, row) in rows {
        out.push_str(&row);
        out.push_str("\r\n");
    }
    Ok(out)
}

/// What a PDF export by range did.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct PdfsExported {
    /// File names written.
    pub saved: Vec<String>,
    /// File names already there, left as they were.
    pub skipped: Vec<String>,
}

/// The PDFs of the sent invoices issued in `from..=to`, into `folder`.
pub fn pdfs(
    vault: &Vault,
    vault_dir: &Path,
    from: NaiveDate,
    to: NaiveDate,
    folder: &Path,
    today: NaiveDate,
) -> Result<PdfsExported> {
    let mut done = PdfsExported {
        saved: vec![],
        skipped: vec![],
    };
    for card in invoices::list(vault, today)? {
        if card.problem.is_some() || matches!(card.status.as_str(), "draft" | "issued") {
            continue;
        }
        let Some(issued) = card.issue_date.as_deref().and_then(compute::date) else {
            continue;
        };
        if issued < from || issued > to {
            continue;
        }
        match crate::pdf::invoice::export(vault, vault_dir, &card.path, folder, false, today)? {
            crate::pdf::invoice::Exported::Saved { file } => done.saved.push(name(&file)),
            crate::pdf::invoice::Exported::Exists { file } => done.skipped.push(name(&file)),
        }
    }
    Ok(done)
}

fn name(file: &str) -> String {
    Path::new(file)
        .file_name()
        .map_or_else(|| file.to_owned(), |n| n.to_string_lossy().into_owned())
}

/// The vault's files, relative and with `/`, `.duly/` and the OS's own files left out.
fn files(root: &Path) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).map_err(|e| io(&dir, e))? {
            let entry = entry.map_err(|e| io(&dir, e))?;
            let path = entry.path();
            let rel = path
                .strip_prefix(root)
                .map_err(|e| io(&path, e))?
                .to_string_lossy()
                .replace('\\', "/");
            let first = rel.split('/').next().unwrap_or_default();
            if first == ".duly" || first == ".git" || rel.ends_with(".DS_Store") {
                continue;
            }
            let kind = entry.file_type().map_err(|e| io(&path, e))?;
            if kind.is_dir() {
                todo.push(path);
            } else if kind.is_file() {
                out.push(rel);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Writes the vault at `root` as `<folder>/<name> backup <day>.zip` (a number added when one is
/// there). Returns the zip's path.
pub fn backup(root: &Path, folder: &Path, name: &str, today: NaiveDate) -> Result<PathBuf> {
    let stem = format!(
        "{} backup {}",
        crate::records::word(name, '-', "vault"),
        compute::iso(today)
    );
    let mut target = folder.join(format!("{stem}.zip"));
    let mut n = 2;
    while target.exists() {
        target = folder.join(format!("{stem} ({n}).zip"));
        n += 1;
    }
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for rel in files(root)? {
        let bytes = std::fs::read(root.join(&rel)).map_err(|e| io(&root.join(&rel), e))?;
        zip.start_file(rel.as_str(), options)
            .map_err(|e| io(&target, e))?;
        zip.write_all(&bytes).map_err(|e| io(&target, e))?;
    }
    let bytes = zip.finish().map_err(|e| io(&target, e))?.into_inner();
    crate::vault::atomic_write(&target, &bytes).map_err(|e| io(&target, e))?;
    Ok(target)
}

/// Unpacks the backup `zip` into `folder`, which must be empty (or not there yet).
pub fn restore(zip_path: &Path, folder: &Path) -> Result<()> {
    if folder.exists()
        && std::fs::read_dir(folder)
            .map_err(|e| io(folder, e))?
            .filter_map(std::result::Result::ok)
            .any(|e| e.file_name() != ".DS_Store")
    {
        return Err(refuse(
            folder,
            "Choose an empty folder to restore the backup into.",
        ));
    }
    let file = std::fs::File::open(zip_path).map_err(|e| io(zip_path, e))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|_| refuse(zip_path, "This file isn't a backup the app can read."))?;
    let has_vault =
        (0..archive.len()).any(|i| archive.by_index(i).is_ok_and(|f| f.name() == "vault.toml"));
    if !has_vault {
        return Err(refuse(
            zip_path,
            "This zip isn't a vault backup: it has no vault.toml.",
        ));
    }
    std::fs::create_dir_all(folder).map_err(|e| io(folder, e))?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| io(zip_path, e))?;
        // Only names that stay inside the folder.
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let target = folder.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| io(&target, e))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| io(parent, e))?;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).map_err(|e| io(zip_path, e))?;
        crate::vault::atomic_write(&target, &bytes).map_err(|e| io(&target, e))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
