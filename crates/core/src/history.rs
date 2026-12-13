//! Vault history (F034, decisions 0021 and 0032). The core decides when to record and words each
//! change ("Invoice AS-37/2026 changed"; "Changed outside the app" for what it didn't write);
//! where and how it's stored is the [`History`] port's adapter: git outside the vault today
//! ([`git`]), maybe a journal inside the vault (F048) or the vault server later.

pub mod git;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub use crate::ports::{ChangeKind, FileChange, History, VaultChange};

const OUTSIDE: &str = "Changed outside the app";
const STARTED: &str = "History started";

/// What the app itself wrote lately (path, content hash; `None` = removed), so a change it didn't
/// write is told apart.
static WROTE: Mutex<Vec<(PathBuf, Option<u64>)>> = Mutex::new(Vec::new());
const REMEMBER: usize = 2000;

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// `path` with its folder resolved (links, `/var` and `/private/var`), so one file has one key.
fn key(path: &Path) -> PathBuf {
    match (
        path.parent().and_then(|d| fs::canonicalize(d).ok()),
        path.file_name(),
    ) {
        (Some(dir), Some(name)) => dir.join(name),
        _ => path.to_path_buf(),
    }
}

fn remember(path: &Path, hash: Option<u64>) {
    let path = &key(path);
    let mut w = WROTE.lock().unwrap_or_else(|e| e.into_inner());
    w.retain(|(p, _)| p != path);
    w.push((path.to_path_buf(), hash));
    if w.len() > REMEMBER {
        let extra = w.len() - REMEMBER;
        w.drain(..extra);
    }
}

/// The app wrote `bytes` to `path` (called by every atomic write).
pub fn wrote(path: &Path, bytes: &[u8]) {
    remember(path, Some(fnv(bytes)));
}

/// The app moved `path` away (to the vault's trash).
pub fn removed(path: &Path) {
    remember(path, None);
}

/// Whether the file at `rel` in `vault` is as the app last left it (written, or removed).
fn by_app(vault: &Path, rel: &str) -> bool {
    let now = fs::read(vault.join(rel)).ok().map(|b| fnv(&b));
    let path = key(&vault.join(rel));
    WROTE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .rev()
        .find(|(p, _)| *p == path)
        .is_some_and(|(_, h)| *h == now)
}

/// Starts keeping history (or resumes it, when it was kept before): records the vault as it is.
pub fn start(history: &dyn History, now: &str) -> Result<(), String> {
    history.start(now, STARTED)
}

/// Records the vault at `vault` as it is now if anything changed. Returns the first line.
pub fn snapshot(history: &dyn History, vault: &Path, now: &str) -> Result<Option<String>, String> {
    let made = history.record(now, &|changes| {
        let lines: Vec<String> = changes.iter().map(line).collect();
        let outside = changes.iter().any(|c| !by_app(vault, &c.path));
        message(&lines, outside)
    })?;
    Ok(made.map(|m| m.lines().next().unwrap_or_default().to_owned()))
}

/// [`snapshot`] for one step someone took, like an agent's tool call (F045): `head` is the first
/// line ("Agent: Imported 12 invoices from 2025.csv") and the files it changed follow.
pub fn snapshot_step(
    history: &dyn History,
    now: &str,
    head: &str,
) -> Result<Option<String>, String> {
    let made = history.record(now, &|changes| {
        let lines: Vec<String> = changes.iter().map(line).collect();
        format!("{head}\n\n{}", lines.join("\n"))
    })?;
    Ok(made.map(|m| m.lines().next().unwrap_or_default().to_owned()))
}

/// After a change to the vault at `vault`: records it (worded as a `step` someone took, when
/// given) and, when the user asked for it, publishes at once; the push's result is kept for
/// Settings. Nothing happens unless history is kept.
pub fn after_change(
    history: &dyn History,
    vault: &Path,
    config: &crate::config::HistoryConfig,
    now: &str,
    step: Option<&str>,
) -> Result<Option<String>, String> {
    if !history.kept() {
        return Ok(None);
    }
    let made = match step {
        Some(head) => snapshot_step(history, now, head),
        None => snapshot(history, vault, now),
    }?;
    if let (Some(_), true, Some(remote)) = (&made, config.push_after, &config.remote) {
        let result = history.publish(remote);
        set_pushed(&vault.display().to_string(), pushed_text(&result, now));
    }
    Ok(made)
}

/// Publishes now, keeping the result for Settings.
pub fn publish(history: &dyn History, vault: &str, remote: &str, now: &str) {
    let result = history.publish(remote);
    set_pushed(vault, pushed_text(&result, now));
}

fn line(c: &FileChange) -> String {
    describe(&c.path, c.kind, c.text.as_deref())
}

/// "Invoice AS-37/2026 changed", "Client example-tech created", "Services changed"; other files
/// by their path.
fn describe(path: &str, kind: ChangeKind, text: Option<&str>) -> String {
    let verb = match kind {
        ChangeKind::Created => "created",
        ChangeKind::Deleted => "deleted",
        ChangeKind::Changed => "changed",
    };
    let parts: Vec<&str> = path.split('/').collect();
    let stem = |p: &str| {
        Path::new(p)
            .file_stem()
            .map_or(p.to_owned(), |s| s.to_string_lossy().into_owned())
    };
    let toml = path.ends_with(".toml");
    let what = match parts.as_slice() {
        ["vault.toml"] => "Vault settings".to_owned(),
        ["services.toml"] => "Services".to_owned(),
        ["tax.toml"] => "Tax settings".to_owned(),
        ["identities", slug, "identity.toml"] => format!("Company {slug}"),
        ["invoices", .., file] if toml => {
            let number = text
                .and_then(|t| t.parse::<toml_edit::DocumentMut>().ok())
                .and_then(|d| d.get("number").and_then(|n| n.as_str()).map(str::to_owned));
            format!("Invoice {}", number.unwrap_or_else(|| stem(file)))
        }
        ["drafts", file] if toml => format!("Draft {}", stem(file)),
        ["clients", file] if toml => format!("Client {}", stem(file)),
        ["schedules", file] if toml => format!("Schedule {}", stem(file)),
        ["blocks", file] if toml => format!("Block {}", stem(file)),
        _ => path.to_owned(),
    };
    format!("{what} {verb}")
}

/// The message for `lines`: up to three in the first line, all of them below when there are more.
fn message(lines: &[String], outside: bool) -> String {
    let head = if lines.len() <= 3 {
        lines.join("; ")
    } else {
        format!(
            "{}; and {} more changes",
            lines[..2].join("; "),
            lines.len() - 2
        )
    };
    let head = if outside {
        format!("{OUTSIDE}: {head}")
    } else {
        head
    };
    if lines.len() > 3 {
        format!("{head}\n\n{}", lines.join("\n"))
    } else {
        head
    }
}

/// The result of the last push per vault this run, for Settings.
static PUSHED: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);

/// What Settings says about a push made at `at` (RFC 3339): the time to the minute, or the error.
pub fn pushed_text(result: &Result<(), String>, at: &str) -> String {
    match result {
        Ok(()) => format!("Pushed {}", at.get(..16).unwrap_or(at).replace('T', " ")),
        Err(e) => format!("The last push failed: {e}"),
    }
}

pub fn set_pushed(vault: &str, text: String) {
    let mut p = PUSHED.lock().unwrap_or_else(|e| e.into_inner());
    p.get_or_insert_with(HashMap::new)
        .insert(vault.to_owned(), text);
}

pub fn pushed(vault: &str) -> Option<String> {
    PUSHED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .and_then(|m| m.get(vault).cloned())
}

#[cfg(test)]
mod tests;
