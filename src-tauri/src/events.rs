//! Events Rust sends to the UI, and the watch that follows the open vault.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

use crate::watch::{self, Change, Timing, Watch};

/// Files in the open vault changed outside the app (or were written by it: screens compare
/// revisions). Vault-relative paths with `/`.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, Event)]
pub struct VaultChanged {
    pub paths: Vec<String>,
}

/// The open vault's folder can or can't be reached; sent when that changes.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, Event)]
pub struct VaultReachable {
    pub reachable: bool,
}

/// The user asked to quit or close the window while the UI has unsaved edits.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, Event)]
pub struct QuitRequested;

/// Something the menu bar asks the UI to do; the palette's action of the same name runs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "kebab-case")]
pub enum MenuAction {
    NewInvoice,
    NewClient,
    NewService,
    NewSchedule,
    NewCompany,
    Import,
}

/// The user picked a menu bar item the UI carries out.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, Event)]
pub struct MenuPicked {
    pub action: MenuAction,
}

/// The watch on the open vault, with the path it watches.
#[derive(Default)]
pub struct Watching(Mutex<Option<(String, Watch)>>);

/// Watches `path` (the open vault), replacing a watch on another folder; `None` stops watching.
pub fn follow(app: &AppHandle, path: Option<&str>) {
    let watching = app.state::<Watching>();
    let Ok(mut current) = watching.0.lock() else {
        return;
    };
    if current.as_ref().map(|(p, _)| p.as_str()) == path {
        return;
    }
    // Drop the old watch first: its pending batch must not reach the screens of the new vault.
    *current = None;
    let Some(path) = path else { return };
    let handle = app.clone();
    let vault = path.to_owned();
    let watch = watch::start(std::path::Path::new(path), Timing::APP, move |change| {
        let _ = match change {
            Change::Files(paths) => {
                record_history(&handle, &vault);
                VaultChanged { paths }.emit(&handle)
            }
            Change::Reachable(reachable) => VaultReachable { reachable }.emit(&handle),
        };
    });
    *current = Some((path.to_owned(), watch));
    // Changes made while the app was closed.
    record_history(app, path);
}

/// Records the vault's history after a change, when it's kept, and pushes when asked (F034).
/// On its own thread, which also takes the session: callers may hold it (opening a vault does).
pub fn record_history(app: &AppHandle, vault: &str) {
    let app = app.clone();
    let vault = vault.to_owned();
    std::thread::spawn(move || {
        let Some(session) = app.try_state::<Mutex<crate::session::Session>>() else {
            return;
        };
        let (history, dir) = {
            let s = session.lock().unwrap_or_else(|e| e.into_inner());
            (s.history_for(&vault), s.config_dir())
        };
        let Some(history) = history else { return };
        let root = std::path::Path::new(&vault);
        let git = crate::history::git_dir(&dir, root);
        let made = crate::history::snapshot(&git, root, &crate::commands::now());
        if let (Ok(Some(_)), true, Some(remote)) = (&made, history.push_after, &history.remote) {
            let result = crate::history::push(&git, remote);
            let text = crate::history::pushed_text(&result, &crate::commands::now());
            crate::history::set_pushed(&vault, text);
        }
    });
}

/// Whether the UI has unsaved edits; while it does, quitting and closing the window are held and
/// the UI is asked instead ([`QuitRequested`]).
#[derive(Default)]
pub struct Unsaved(AtomicBool);

impl Unsaved {
    pub fn set(&self, unsaved: bool) {
        self.0.store(unsaved, Ordering::SeqCst);
    }
    pub fn get(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// A quit or window close the user started: held, and the UI asked, when there are unsaved edits.
/// Returns whether it was held.
pub fn hold_quit(app: &AppHandle) -> bool {
    let held = app.try_state::<Unsaved>().is_some_and(|u| u.get());
    if held {
        let _ = QuitRequested.emit(app);
    }
    held
}
