//! The [`History`] adapter kept by git (decision 0021): a bare repository per vault in the app's
//! own data folder, never inside the vault, so a synced folder never gets a `.git`. Each record
//! is built straight from the vault's files as a tree, so git never touches the vault. Publishing
//! is a push with the user's own git and credentials, to a repository they name.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use git2::{Delta, ObjectType, Oid, Repository, Signature, Time, TreeBuilder};

use duly_core::ports::{ChangeKind, FileChange, History, VaultChange};

const BRANCH: &str = "refs/heads/main";

/// One record at a time per process: the watcher and a command may both ask.
static BUSY: Mutex<()> = Mutex::new(());

fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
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

/// The vault at `vault`'s history, kept by git in `git_dir`.
pub struct GitHistory {
    pub git_dir: PathBuf,
    pub vault: PathBuf,
}

impl GitHistory {
    /// The history of `vault`, kept in this computer's app data folder `config_dir`.
    pub fn new(config_dir: &Path, vault: &Path) -> Self {
        Self {
            git_dir: git_dir(config_dir, vault),
            vault: vault.to_path_buf(),
        }
    }
}

fn e(err: git2::Error) -> String {
    err.message().to_owned()
}

fn signature(now: &str) -> Result<Signature<'static>, String> {
    let at = chrono::DateTime::parse_from_rfc3339(now).map_err(|err| err.to_string())?;
    let time = Time::new(at.timestamp(), at.offset().local_minus_utc() / 60);
    Signature::new("Duly", "history@duly.invalid", &time).map_err(e)
}

impl History for GitHistory {
    fn kept(&self) -> bool {
        Repository::open_bare(&self.git_dir).is_ok()
    }

    fn start(&self, now: &str, message: &str) -> Result<(), String> {
        if !self.kept() {
            fs::create_dir_all(&self.git_dir).map_err(|err| err.to_string())?;
            let repo = Repository::init_bare(&self.git_dir).map_err(e)?;
            repo.set_head(BRANCH).map_err(e)?;
        }
        self.record(now, &|_| message.to_owned())?;
        Ok(())
    }

    fn delete(&self) -> Result<(), String> {
        if self.git_dir.exists() {
            fs::remove_dir_all(&self.git_dir).map_err(|err| err.to_string())?;
        }
        Ok(())
    }

    fn record(
        &self,
        now: &str,
        message: &dyn Fn(&[FileChange]) -> String,
    ) -> Result<Option<String>, String> {
        let _busy = BUSY.lock().unwrap_or_else(|e| e.into_inner());
        let repo = Repository::open_bare(&self.git_dir).map_err(e)?;
        let empty = repo.treebuilder(None).map_err(e)?.write().map_err(e)?;
        let new = tree(&repo, &self.vault)?.unwrap_or(empty);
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
        let diff = repo
            .diff_tree_to_tree(old_tree.as_ref(), Some(&new_tree), None)
            .map_err(e)?;
        let mut changes = Vec::new();
        for d in diff.deltas() {
            let (file, kind) = match d.status() {
                Delta::Added => (d.new_file(), ChangeKind::Created),
                Delta::Deleted => (d.old_file(), ChangeKind::Deleted),
                _ => (d.new_file(), ChangeKind::Changed),
            };
            let path = file
                .path()
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();
            let text = repo
                .find_blob(file.id())
                .ok()
                .and_then(|b| std::str::from_utf8(b.content()).ok().map(str::to_owned));
            changes.push(FileChange { path, kind, text });
        }
        let text = message(&changes);
        let sig = signature(now)?;
        let parents: Vec<&git2::Commit> = parent.iter().collect();
        repo.commit(Some(BRANCH), &sig, &sig, &text, &new_tree, &parents)
            .map_err(e)?;
        Ok(Some(text))
    }

    fn log(&self, n: usize) -> Result<Vec<VaultChange>, String> {
        log(&self.git_dir, n)
    }

    fn file_at(&self, id: &str, path: &str) -> Result<Option<String>, String> {
        file_at(&self.git_dir, id, path)
    }

    fn can_publish(&self) -> bool {
        git_program().is_some()
    }

    fn publish(&self, remote: &str) -> Result<(), String> {
        push(&self.git_dir, remote)
    }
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

/// The latest `n` commits, newest first.
fn log(git_dir: &Path, n: usize) -> Result<Vec<VaultChange>, String> {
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
fn file_at(git_dir: &Path, id: &str, path: &str) -> Result<Option<String>, String> {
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
fn push(git_dir: &Path, remote: &str) -> Result<(), String> {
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

#[cfg(test)]
mod tests;
