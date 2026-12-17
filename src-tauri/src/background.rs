//! The menu bar icon, opening at login and the day's notification (#3), as Settings, On this
//! computer, has them: each off until turned on. What is due and when to tell is the core's
//! (`notify`); this only shows it. It never sends, bills or reminds (decision 0031).
//!
//! A debug run with `AGENT_CONFIG_DIR` (e2e) never touches the OS: what it would do goes, a line
//! each, to `background.log` in that folder.

use std::sync::Mutex;

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

use crate::notify::Due;
use crate::session::Session;

const TRAY: &str = "duly";
/// Started by the OS at login: no window when the menu bar icon is on.
pub const AT_LOGIN_ARG: &str = "--at-login";

/// The menu bar menu's first line, what is due, to update.
#[derive(Default)]
struct Status(Mutex<Option<MenuItem<Wry>>>);

fn session(app: &AppHandle) -> Option<std::sync::MutexGuard<'_, Session>> {
    let state = app.try_state::<Mutex<Session>>()?;
    Some(state.inner().lock().unwrap_or_else(|e| e.into_inner()))
}

/// The e2e log, in place of the OS.
fn trial_log() -> Option<std::path::PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("AGENT_CONFIG_DIR") {
        return Some(std::path::PathBuf::from(dir).join("background.log"));
    }
    None
}

fn log(line: &str) {
    if let Some(path) = trial_log() {
        use std::io::Write;
        // allow-direct-write: the e2e log in the config folder, never a vault file.
        if let Ok(mut f) = std::fs::OpenOptions::new() // allow-direct-write
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(f, "{line}");
        }
    }
}

/// Starts it: the managed state, the switches as saved, and a check every minute.
pub fn start(app: &AppHandle) {
    app.manage(Status::default());
    apply(app);
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            check(&app);
            std::thread::sleep(std::time::Duration::from_secs(60));
        }
    });
}

/// Whether the app was opened by the OS at login with the menu bar icon on: then no window.
pub fn starts_hidden(app: &AppHandle) -> bool {
    std::env::args().any(|a| a == AT_LOGIN_ARG) && session(app).is_some_and(|s| s.background().tray)
}

/// Whether closing the window keeps the app running in the menu bar.
pub fn keeps_running(app: &AppHandle) -> bool {
    session(app).is_some_and(|s| s.background().tray)
}

/// Puts the menu bar icon and opening at login as the switches say.
pub fn apply(app: &AppHandle) {
    let Some(b) = session(app).map(|s| s.background().clone()) else {
        return;
    };
    if trial_log().is_some() {
        log(&format!(
            "tray {}, at login {}, daily {}",
            on(b.tray),
            on(b.at_login),
            on(b.daily)
        ));
        return;
    }
    if b.tray && app.tray_by_id(TRAY).is_none() {
        if let Err(e) = add_tray(app) {
            eprintln!("The menu bar icon couldn't be added: {e}");
        }
    } else if !b.tray {
        app.remove_tray_by_id(TRAY);
    }
    use tauri_plugin_autostart::ManagerExt;
    let launch = app.autolaunch();
    if launch.is_enabled().unwrap_or(false) != b.at_login {
        let done = if b.at_login {
            launch.enable()
        } else {
            launch.disable()
        };
        if let Err(e) = done {
            eprintln!("Opening at login couldn't be changed: {e}");
        }
    }
}

fn on(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

fn add_tray(app: &AppHandle) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "tray-status", "Nothing due", false, None::<&str>)?;
    let open = MenuItem::with_id(app, "tray-open", "Open Duly", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "tray-quit", "Quit Duly", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&status, &PredefinedMenuItem::separator(app)?, &open, &quit],
    )?;
    if let Some(s) = app.try_state::<Status>() {
        *s.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(status);
    }
    let mut tray = TrayIconBuilder::with_id(TRAY)
        .tooltip("Duly")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "tray-open" => open_window(app),
            "tray-quit" => {
                if !crate::events::hold_quit(app) {
                    app.exit(0);
                } else {
                    open_window(app);
                }
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    check(app);
    Ok(())
}

fn open_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// What is due in the open vault, on the menu bar menu; and the day's notification when it's time.
pub fn check(app: &AppHandle) {
    let now = crate::clock::now_local();
    let (vault, daily, last) = {
        let Some(s) = session(app) else { return };
        let b = s.background();
        if !b.tray && !b.daily {
            return;
        }
        let last = b
            .notified_on
            .as_deref()
            .and_then(|d| chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok());
        let Ok(vault) = s.records() else {
            log("checked: no vault open");
            return;
        };
        (vault, b.daily, last)
    };
    let due = match crate::dashboard::build(&vault, now.date()) {
        Ok(d) => Due::of(&d),
        Err(e) => {
            log(&format!("couldn't check: {e}"));
            Due::default()
        }
    };
    let text = due.text();
    set_status(app, text.as_deref().unwrap_or("Nothing due"));
    if daily && crate::notify::due_now(last, now) {
        if let Some(mut s) = session(app) {
            s.notified_on(now.date());
        }
        match text {
            Some(text) => notify(app, &text),
            None => log("checked: nothing due, no notification"),
        }
    }
}

fn set_status(app: &AppHandle, text: &str) {
    let item = app
        .try_state::<Status>()
        .and_then(|s| s.0.lock().unwrap_or_else(|e| e.into_inner()).clone());
    if let Some(item) = item {
        let text = text.to_owned();
        let _ = app.run_on_main_thread(move || {
            let _ = item.set_text(text);
        });
    }
}

fn notify(app: &AppHandle, text: &str) {
    if trial_log().is_some() {
        log(&format!("notified: {text}"));
        return;
    }
    use tauri_plugin_notification::NotificationExt;
    if let Err(e) = app
        .notification()
        .builder()
        .title("Duly: what's due")
        .body(text)
        .show()
    {
        eprintln!("The notification couldn't show: {e}");
    }
}
