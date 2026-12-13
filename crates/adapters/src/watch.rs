//! The [`Changes`] adapter that watches a vault folder (decision 0032): changed files are reported in batches, and the folder going away (or
//! coming back) is reported too. Native file events where the OS has them, polling otherwise.
//!
//! Reported paths are vault-relative with `/` separators. Hidden entries (`.duly/`, `.git/`,
//! `.DS_Store`), temporary files from atomic writes (`*.tmp`) and editor backups (`*~`) are
//! dropped, and so is anything outside the vault or with a name that isn't UTF-8. The empty path
//! `""` means "the whole vault": the OS dropped events, or the folder was away; reload everything.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use notify::{RecursiveMode, Watcher};

pub use duly_core::ports::{Change, Changes, Watching};

/// The [`Changes`] adapter for a vault folder: native file events, polling where there are none.
pub struct FolderWatcher {
    pub timing: Timing,
}

impl Changes for FolderWatcher {
    fn watch(&self, root: &Path, report: Box<dyn Fn(Change) + Send + 'static>) -> Watching {
        Box::new(start(root, self.timing, report))
    }
}

/// Timing, so tests can run fast.
#[derive(Debug, Clone, Copy)]
pub struct Timing {
    /// A batch is sent after this long without new events.
    pub quiet: Duration,
    /// A batch is sent at the latest this long after its first event, even during a long burst.
    pub longest: Duration,
    /// How often the folder is checked, and the polling interval when there are no native events.
    pub check: Duration,
}

impl Timing {
    pub const APP: Timing = Timing {
        quiet: Duration::from_millis(300),
        longest: Duration::from_secs(2),
        check: Duration::from_secs(2),
    };
}

/// A running watch. Dropping it stops the watching; the thread ends within one check interval.
pub struct Watch {
    alive: Arc<AtomicBool>,
}

impl Drop for Watch {
    /// From here on nothing is sent, so the screens of a newly opened vault get nothing from this
    /// one (a send already under way may still land; screens compare revisions, so it's harmless).
    fn drop(&mut self) {
        self.alive.store(false, Ordering::SeqCst);
    }
}

/// Starts watching `root`, which may not exist yet. `send` is called from the watcher's thread.
pub fn start(root: &Path, timing: Timing, send: impl Fn(Change) + Send + 'static) -> Watch {
    let alive = Arc::new(AtomicBool::new(true));
    let live = alive.clone();
    let folder = root.to_path_buf();
    thread::spawn(move || {
        let send = |c: Change| {
            if live.load(Ordering::SeqCst) {
                send(c);
            }
        };
        run(&folder, timing, &live, &send);
    });
    Watch { alive }
}

/// Native file events, or polling where there are none. The handler only forwards paths; a
/// rescan (the OS dropped events in a big burst) is forwarded as the root: reload everything.
fn native_or_polling(
    root: &Path,
    timing: Timing,
    tx: &mpsc::Sender<PathBuf>,
) -> Option<Box<dyn Watcher + Send>> {
    let handler = {
        let tx = tx.clone();
        let root = root.to_path_buf();
        move |res: notify::Result<notify::Event>| match res {
            Ok(event) if event.need_rescan() => {
                let _ = tx.send(root.clone());
            }
            Ok(event) => {
                for path in event.paths {
                    let _ = tx.send(path);
                }
            }
            Err(_) => {
                let _ = tx.send(root.clone());
            }
        }
    };
    if let Ok(mut w) = notify::recommended_watcher(handler.clone())
        && w.watch(root, RecursiveMode::Recursive).is_ok()
    {
        return Some(Box::new(w));
    }
    let config = notify::Config::default().with_poll_interval(timing.check);
    let mut w = notify::PollWatcher::new(handler, config).ok()?;
    w.watch(root, RecursiveMode::Recursive).ok()?;
    Some(Box::new(w))
}

/// The root as given and as the OS spells it (macOS reports `/private/var/…` for `/var/…`).
fn roots_of(root: &Path) -> Vec<PathBuf> {
    let mut all = vec![root.to_path_buf()];
    if let Ok(real) = root.canonicalize()
        && real != root
    {
        all.push(real);
    }
    all
}

fn run(folder: &Path, timing: Timing, alive: &AtomicBool, send: &dyn Fn(Change)) {
    // The thread keeps a sender, so the channel stays open while there is no watcher (folder
    // missing); it ends when the Watch is dropped.
    let (tx, rx) = mpsc::channel::<PathBuf>();
    let mut reachable = folder.is_dir();
    let mut watcher = if reachable {
        native_or_polling(folder, timing, &tx)
    } else {
        None
    };
    let mut roots = roots_of(folder);
    let mut batch = BTreeSet::new();
    let mut first: Option<Instant> = None;
    let mut last = Instant::now();
    let mut checked = Instant::now();
    while alive.load(Ordering::SeqCst) {
        let wait = if first.is_some() {
            timing.quiet
        } else {
            timing.check
        };
        match rx.recv_timeout(wait) {
            Ok(path) => {
                if let Some(rel) = roots.iter().find_map(|r| relevant(r, &path)) {
                    batch.insert(rel);
                    first.get_or_insert_with(Instant::now);
                    last = Instant::now();
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if let Some(start) = first
            && (last.elapsed() >= timing.quiet || start.elapsed() >= timing.longest)
        {
            send(Change::Files(
                std::mem::take(&mut batch).into_iter().collect(),
            ));
            first = None;
        }
        if checked.elapsed() >= timing.check {
            checked = Instant::now();
            let now = folder.is_dir();
            if now != reachable {
                reachable = now;
                send(Change::Reachable(now));
                if now {
                    // A native watch may have died with the folder (Linux, Windows): start a new
                    // one. What changed meanwhile was never seen, so every screen reloads.
                    drop(watcher.take());
                    watcher = native_or_polling(folder, timing, &tx);
                    roots = roots_of(folder);
                    send(Change::Files(vec![String::new()]));
                }
            }
        }
    }
    drop(watcher);
}

/// The vault-relative path of `path`, or `None` when it isn't a vault file worth reporting.
pub fn relevant(root: &Path, path: &Path) -> Option<String> {
    let rel = path.strip_prefix(root).ok()?;
    let mut parts = Vec::new();
    for c in rel.components() {
        let Component::Normal(name) = c else {
            return None;
        };
        let name = name.to_str()?;
        if name.starts_with('.') {
            return None;
        }
        parts.push(name);
    }
    // The root itself (a rescan, or the folder replaced): the whole vault.
    let Some(last) = parts.last() else {
        return Some(String::new());
    };
    if last.ends_with(".tmp") || last.ends_with('~') {
        return None;
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests;
