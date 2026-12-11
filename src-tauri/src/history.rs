//! Vault history (F034, decision 0021): a git repository per vault in the app's own data folder,
//! never inside the vault, so a synced folder never gets a `.git`. The repository is bare: each
//! snapshot is built straight from the vault's files as a tree, so git never touches the vault.
//! After each burst of changes the watcher reports, one commit says what changed, in words
//! ("Invoice AS-37/2026 changed"); changes the app didn't write are marked "Changed outside the
//! app". Pushing uses the user's own git and credentials, to a repository they name.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use git2::{Delta, ObjectType, Oid, Repository, Signature, Time, TreeBuilder};
use serde::Serialize;

const BRANCH: &str = "refs/heads/main";
const OUTSIDE: &str = "Changed outside the app";

/// One commit, for Settings → Vault → History.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
pub struct VaultChange {
    pub id: String,
    /// RFC 3339.
    pub at: String,
    /// The first line.
    pub message: String,
    pub files: Vec<String>,
}

/// One snapshot at a time per process: the watcher and a command may both ask.
static BUSY: Mutex<()> = Mutex::new(());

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

/// Where the history of the vault at `vault` is kept: `<config>/history/<name>-<hash>.git`.
pub fn git_dir(config_dir: &Path, vault: &Path) -> PathBuf {
    let name: String = vault
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let hash = fnv(vault.to_string_lossy().as_bytes());
    config_dir
        .join("history")
        .join(format!("{name}-{hash:016x}.git"))
}

pub fn exists(git_dir: &Path) -> bool {
    Repository::open_bare(git_dir).is_ok()
}

fn e(err: git2::Error) -> String {
    err.message().to_owned()
}

fn signature(now: &str) -> Result<Signature<'static>, String> {
    let at = chrono::DateTime::parse_from_rfc3339(now).map_err(|err| err.to_string())?;
    let time = Time::new(at.timestamp(), at.offset().local_minus_utc() / 60);
    Signature::new("Duly", "history@duly.invalid", &time).map_err(e)
}

/// Starts keeping history (or resumes it, when it was kept before): records the vault as it is.
pub fn start(git_dir: &Path, vault: &Path, now: &str) -> Result<(), String> {
    if !exists(git_dir) {
        fs::create_dir_all(git_dir).map_err(|err| err.to_string())?;
        let repo = Repository::init_bare(git_dir).map_err(e)?;
        repo.set_head(BRANCH).map_err(e)?;
    }
    snapshot_as(git_dir, vault, now, Some("History started"), None)?;
    Ok(())
}

/// Deletes what's recorded.
pub fn delete(git_dir: &Path) -> Result<(), String> {
    if git_dir.exists() {
        fs::remove_dir_all(git_dir).map_err(|err| err.to_string())?;
    }
    Ok(())
}

/// Hidden entries, temporary files from atomic writes, editor backups: never recorded.
fn skipped(name: &str) -> bool {
    name.starts_with('.') || name.ends_with(".tmp") || name.ends_with('~')
}

/// The tree of `dir`, or `None` when nothing in it is recorded.
fn tree(repo: &Repository, dir: &Path) -> Result<Option<Oid>, String> {
    let mut builder: TreeBuilder = repo.treebuilder(None).map_err(e)?;
    let entries = fs::read_dir(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if skipped(&name) {
            continue;
        }
        let path = entry.path();
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            if entry.file_type().is_ok_and(|t| t.is_symlink()) {
                continue;
            }
            if let Some(oid) = tree(repo, &path)? {
                builder.insert(&name, oid, 0o040000).map_err(e)?;
            }
        } else if meta.is_file() {
            let bytes = fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
            let oid = repo.blob(&bytes).map_err(e)?;
            builder.insert(&name, oid, 0o100644).map_err(e)?;
        }
    }
    if builder.is_empty() {
        return Ok(None);
    }
    builder.write().map(Some).map_err(e)
}

/// "Invoice AS-37/2026 changed", "Client example-tech created", "Services changed"; other files
/// by their path.
fn describe(path: &str, status: Delta, text: Option<&str>) -> String {
    let verb = match status {
        Delta::Added => "created",
        Delta::Deleted => "deleted",
        _ => "changed",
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

/// Records the vault as it is now if anything changed. Returns the commit's first line.
pub fn snapshot(git_dir: &Path, vault: &Path, now: &str) -> Result<Option<String>, String> {
    snapshot_as(git_dir, vault, now, None, None)
}

/// [`snapshot`] for one step someone took, like an agent's tool call (F045): `head` is the first
/// line ("Agent: Imported 12 invoices from 2025.csv") and the files it changed follow.
pub fn snapshot_step(
    git_dir: &Path,
    vault: &Path,
    now: &str,
    head: &str,
) -> Result<Option<String>, String> {
    snapshot_as(git_dir, vault, now, None, Some(head))
}

fn snapshot_as(
    git_dir: &Path,
    vault: &Path,
    now: &str,
    fixed: Option<&str>,
    step: Option<&str>,
) -> Result<Option<String>, String> {
    let _busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    let repo = Repository::open_bare(git_dir).map_err(e)?;
    let empty = repo.treebuilder(None).map_err(e)?.write().map_err(e)?;
    let new = tree(&repo, vault)?.unwrap_or(empty);
    let parent = repo
        .refname_to_id(BRANCH)
        .ok()
        .and_then(|id| repo.find_commit(id).ok());
    let old = parent.as_ref().map(|p| p.tree_id());
    if old == Some(new) {
        return Ok(None);
    }
    let new_tree = repo.find_tree(new).map_err(e)?;
    let old_tree = old.map(|o| repo.find_tree(o)).transpose().map_err(e)?;
    let text = match fixed {
        Some(t) => t.to_owned(),
        None => {
            let diff = repo
                .diff_tree_to_tree(old_tree.as_ref(), Some(&new_tree), None)
                .map_err(e)?;
            let mut lines = Vec::new();
            let mut outside = false;
            for d in diff.deltas() {
                let file = if d.status() == Delta::Deleted {
                    d.old_file()
                } else {
                    d.new_file()
                };
                let path = file
                    .path()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();
                let blob = repo.find_blob(file.id()).ok();
                let content = blob
                    .as_ref()
                    .and_then(|b| std::str::from_utf8(b.content()).ok());
                lines.push(describe(&path, d.status(), content));
                outside |= !by_app(vault, &path);
            }
            match step {
                Some(head) => format!("{head}\n\n{}", lines.join("\n")),
                None => message(&lines, outside),
            }
        }
    };
    let sig = signature(now)?;
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    repo.commit(Some(BRANCH), &sig, &sig, &text, &new_tree, &parents)
        .map_err(e)?;
    Ok(Some(text.lines().next().unwrap_or_default().to_owned()))
}

/// The latest `n` commits, newest first.
pub fn log(git_dir: &Path, n: usize) -> Result<Vec<VaultChange>, String> {
    let repo = Repository::open_bare(git_dir).map_err(e)?;
    let Ok(head) = repo.refname_to_id(BRANCH) else {
        return Ok(Vec::new());
    };
    let mut walk = repo.revwalk().map_err(e)?;
    walk.push(head).map_err(e)?;
    let mut out = Vec::new();
    for id in walk.take(n) {
        let c = repo.find_commit(id.map_err(e)?).map_err(e)?;
        let tree = c.tree().map_err(e)?;
        let before = c.parent(0).ok().and_then(|p| p.tree().ok());
        let diff = repo
            .diff_tree_to_tree(before.as_ref(), Some(&tree), None)
            .map_err(e)?;
        let files = diff
            .deltas()
            .filter_map(|d| {
                let f = if d.status() == Delta::Deleted {
                    d.old_file()
                } else {
                    d.new_file()
                };
                f.path().map(|p| p.to_string_lossy().replace('\\', "/"))
            })
            .collect();
        let t = c.time();
        let at = chrono::FixedOffset::east_opt(t.offset_minutes() * 60)
            .and_then(|o| {
                chrono::DateTime::from_timestamp(t.seconds(), 0).map(|d| d.with_timezone(&o))
            })
            .map(|d| d.to_rfc3339())
            .unwrap_or_default();
        out.push(VaultChange {
            id: id_short(c.id()),
            at,
            message: c.summary().ok().flatten().unwrap_or_default().to_owned(),
            files,
        });
    }
    Ok(out)
}

fn id_short(id: Oid) -> String {
    id.to_string()[..7].to_owned()
}

/// The text of `path` as recorded in commit `id` (for tests and a later "see this version").
pub fn file_at(git_dir: &Path, id: &str, path: &str) -> Result<Option<String>, String> {
    let repo = Repository::open_bare(git_dir).map_err(e)?;
    let obj = repo.revparse_single(id).map_err(e)?;
    let tree = obj
        .peel(ObjectType::Tree)
        .map_err(e)?
        .into_tree()
        .map_err(|_| "no tree".to_owned())?;
    let Ok(entry) = tree.get_path(Path::new(path)) else {
        return Ok(None);
    };
    let blob = repo.find_blob(entry.id()).map_err(e)?;
    Ok(std::str::from_utf8(blob.content()).ok().map(str::to_owned))
}

/// The user's own git, where a program started from the dock can find it. On macOS `/usr/bin/git`
/// is only a stub that asks to install the developer tools, so it counts only when they're there.
pub fn git_program() -> Option<PathBuf> {
    let name = if cfg!(windows) { "git.exe" } else { "git" };
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    for d in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"] {
        dirs.push(PathBuf::from(d));
    }
    dirs.into_iter().map(|d| d.join(name)).find(|p| {
        p.is_file()
            && (!cfg!(target_os = "macos")
                || p != Path::new("/usr/bin/git")
                || Path::new("/Library/Developer/CommandLineTools/usr/bin/git").exists()
                || Path::new("/Applications/Xcode.app").exists())
    })
}

/// Pushes the history to `remote` (a URL or path) with the user's git and credentials; never asks
/// in a terminal. Returns git's own words when it fails.
pub fn push(git_dir: &Path, remote: &str) -> Result<(), String> {
    let git = git_program().ok_or("Pushing needs git on this computer: install it first.")?;
    let _busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
    let out = std::process::Command::new(git)
        .arg(format!("--git-dir={}", git_dir.display()))
        .args(["push", "--quiet", remote, &format!("{BRANCH}:{BRANCH}")])
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|err| err.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        let text = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(if text.is_empty() {
            "The push failed.".into()
        } else {
            text
        })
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
