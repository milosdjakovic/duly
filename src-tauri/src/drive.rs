//! Development only: lets an agent drive the running app, so whole flows can be checked against
//! the real Rust side and a real vault (decision 0019 has no WebDriver on macOS).
//!
//! Off unless the app is a debug build started with `AGENT_DRIVE=<port>`. It then listens on
//! `127.0.0.1:<port>` for one JSON request per line and answers one JSON line:
//! - `{"js": "<async function body>"}` runs it in the main window; answers `{"ok", "value"}`
//!   (the body's `return`, JSON-encoded).
//! - `{"shot": "/path.png"}` saves a screenshot of the app's own window only (`screencapture -l`).
//! - `{"theme": "dark" | "light" | "system"}` switches the window's appearance.
//! - `{"front": true}` shows the window and brings it to the front (WebKit pauses a hidden page).
//!   With `AGENT_BACKGROUND=1` it only makes sure the window is on screen, behind everything.
//!
//! `AGENT_BACKGROUND=1` (with `AGENT_DRIVE`): the app never takes focus. No Dock icon, the window
//! sits behind the user's windows, and WebKit keeps the page running while it's covered, so flows
//! and screenshots work without the window ever showing.
//! - `{"close": true}` closes the window as its close button does; `{"quit": true}` quits as the
//!   menu's Quit (⌘Q) does; `{"terminate": true}` sends AppKit's `terminate:` (the Dock's Quit).
//!
//! The client is `scripts/agent/drive.py`.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::{Value, json};
use tauri::{AppHandle, Listener, Manager};

type Waiting = Arc<Mutex<HashMap<u64, mpsc::Sender<Value>>>>;

/// Whether the app runs for an agent without ever taking focus (`AGENT_BACKGROUND=1`).
pub fn background() -> bool {
    std::env::var("AGENT_DRIVE").is_ok()
        && std::env::var("AGENT_BACKGROUND").is_ok_and(|v| v == "1")
}

pub fn start(app: &AppHandle) {
    if background() {
        #[cfg(target_os = "macos")]
        let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);
        if let Some(window) = app.get_webview_window("main") {
            keep_behind(&window);
        }
    }
    let Some(port) = std::env::var("AGENT_DRIVE")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
    else {
        return;
    };
    let Ok(listener) = TcpListener::bind(("127.0.0.1", port)) else {
        eprintln!("drive: port {port} is taken");
        return;
    };
    eprintln!("drive: listening on 127.0.0.1:{port}");
    let waiting: Waiting = Arc::default();
    {
        let waiting = waiting.clone();
        app.listen_any("drive-result", move |event| {
            let Ok(v) = serde_json::from_str::<Value>(event.payload()) else {
                return;
            };
            let id = v.get("id").and_then(Value::as_u64).unwrap_or(0);
            if let Some(tx) = waiting
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .remove(&id)
            {
                let _ = tx.send(v);
            }
        });
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let mut next = 0u64;
        for stream in listener.incoming().flatten() {
            let Ok(read) = stream.try_clone() else {
                continue;
            };
            let mut out = stream;
            for line in BufReader::new(read).lines().map_while(|l| l.ok()) {
                next += 1;
                let answer = match serde_json::from_str::<Value>(&line) {
                    Ok(req) => handle(&app, &waiting, next, &req),
                    Err(e) => json!({"ok": false, "value": e.to_string()}),
                };
                if writeln!(out, "{answer}").is_err() {
                    break;
                }
            }
        }
    });
}

fn handle(app: &AppHandle, waiting: &Waiting, id: u64, req: &Value) -> Value {
    let Some(window) = app.get_webview_window("main") else {
        return json!({"ok": false, "value": "no main window"});
    };
    if let Some(js) = req.get("js").and_then(Value::as_str) {
        let (tx, rx) = mpsc::channel();
        waiting
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id, tx);
        let script = format!(
            r#"(async () => {{
  const send = (ok, value) => window.__TAURI_INTERNALS__.invoke("plugin:event|emit", {{
    event: "drive-result", payload: {{ id: {id}, ok, value }} }});
  try {{
    const value = await (async () => {{ {js}
    }})();
    send(true, value === undefined ? null : JSON.parse(JSON.stringify(value)));
  }} catch (e) {{ send(false, e && e.stack ? `${{e}}\n${{e.stack}}` : String(e)); }}
}})();"#
        );
        if let Err(e) = window.eval(&script) {
            return json!({"ok": false, "value": e.to_string()});
        }
        return match rx.recv_timeout(Duration::from_secs(30)) {
            Ok(v) => json!({"ok": v["ok"], "value": v["value"]}),
            Err(_) => {
                waiting
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&id);
                json!({"ok": false, "value": "no answer within 30 s"})
            }
        };
    }
    if let Some(path) = req.get("shot").and_then(Value::as_str) {
        return shot(&window, path);
    }
    if let Some(theme) = req.get("theme").and_then(Value::as_str) {
        let t = match theme {
            "dark" => Some(tauri::Theme::Dark),
            "light" => Some(tauri::Theme::Light),
            _ => None,
        };
        return match window.set_theme(t) {
            Ok(()) => json!({"ok": true, "value": theme}),
            Err(e) => json!({"ok": false, "value": e.to_string()}),
        };
    }
    if req.get("front").is_some() && background() {
        keep_behind(&window);
        return json!({"ok": true, "value": "behind"});
    }
    if req.get("front").is_some() {
        return match window.show().and_then(|()| window.set_focus()) {
            Ok(()) => json!({"ok": true, "value": "front"}),
            Err(e) => json!({"ok": false, "value": e.to_string()}),
        };
    }
    if req.get("close").is_some() {
        return match window.close() {
            Ok(()) => json!({"ok": true, "value": "close requested"}),
            Err(e) => json!({"ok": false, "value": e.to_string()}),
        };
    }
    if req.get("quit").is_some() {
        crate::menu::quit(app);
        return json!({"ok": true, "value": "quit requested"});
    }
    if req.get("terminate").is_some() {
        return terminate(app);
    }
    json!({"ok": false, "value": "expected js, shot, theme, front, close, quit or terminate"})
}

#[cfg(target_os = "macos")]
fn shot(window: &tauri::WebviewWindow, path: &str) -> Value {
    let number = {
        let (tx, rx) = mpsc::channel();
        let w = window.clone();
        // AppKit wants the main thread.
        let _ = window.run_on_main_thread(move || {
            let n = w.ns_window().ok().map(|p| {
                // SAFETY: Tauri hands out the live NSWindow of this window.
                let ns: &objc2_app_kit::NSWindow =
                    unsafe { &*(p as *const objc2_app_kit::NSWindow) };
                ns.windowNumber()
            });
            let _ = tx.send(n);
        });
        rx.recv_timeout(Duration::from_secs(5)).ok().flatten()
    };
    let Some(number) = number else {
        return json!({"ok": false, "value": "no window number"});
    };
    match std::process::Command::new("screencapture")
        .args(["-x", "-o", "-l", &number.to_string(), path])
        .status()
    {
        Ok(s) if s.success() => json!({"ok": true, "value": path}),
        Ok(s) => json!({"ok": false, "value": format!("screencapture: {s}")}),
        Err(e) => json!({"ok": false, "value": e.to_string()}),
    }
}

#[cfg(target_os = "macos")]
fn terminate(app: &AppHandle) -> Value {
    let result = app.run_on_main_thread(|| {
        if let Some(mtm) = objc2::MainThreadMarker::new() {
            let ns_app = objc2_app_kit::NSApplication::sharedApplication(mtm);
            // From the run loop, as the Dock's Quit arrives: calling `terminate:` inside tao's
            // event callback deadlocks on tao's own handler lock.
            // SAFETY: NSObject's performSelector:withObject:afterDelay:, a nil argument.
            unsafe {
                let _: () = objc2::msg_send![
                    &*ns_app,
                    performSelector: objc2::sel!(terminate:),
                    withObject: std::ptr::null::<objc2::runtime::AnyObject>(),
                    afterDelay: 0.0f64
                ];
            }
        }
    });
    match result {
        Ok(()) => json!({"ok": true, "value": "quit requested"}),
        Err(e) => json!({"ok": false, "value": e.to_string()}),
    }
}

#[cfg(not(target_os = "macos"))]
fn terminate(app: &AppHandle) -> Value {
    app.exit(0);
    json!({"ok": true, "value": "quit"})
}

/// Puts the window behind every other window, without focus, and tells WebKit to keep the page
/// running while it's covered (it pauses timers and animations of a page it thinks is hidden).
#[cfg(target_os = "macos")]
fn keep_behind(window: &tauri::WebviewWindow) {
    let _ = window.with_webview(|v| {
        let view = v.inner() as *mut objc2::runtime::AnyObject;
        if view.is_null() {
            return;
        }
        // SAFETY: `inner` is the live WKWebView. Both selectors are checked before they're sent;
        // `_setWindowOcclusionDetectionEnabled:` is WebKit SPI, used in debug builds only.
        unsafe {
            let view = &*view;
            let occlusion = objc2::sel!(_setWindowOcclusionDetectionEnabled:);
            let responds: bool = objc2::msg_send![view, respondsToSelector: occlusion];
            if responds {
                let _: () = objc2::msg_send![view, _setWindowOcclusionDetectionEnabled: false];
            }
            // Moved behind after the switch, so WebKit works out its visibility again with it.
            let ns: *mut objc2::runtime::AnyObject = objc2::msg_send![view, window];
            if let Some(ns) = ns.as_ref() {
                // On every desktop (Space), so it can be captured whichever one the user is on.
                let _: () = objc2::msg_send![ns, setCollectionBehavior: 1usize];
                let _: () =
                    objc2::msg_send![ns, orderOut: std::ptr::null::<objc2::runtime::AnyObject>()];
                let _: () =
                    objc2::msg_send![ns, orderBack: std::ptr::null::<objc2::runtime::AnyObject>()];
            }
            let config: *mut objc2::runtime::AnyObject = objc2::msg_send![view, configuration];
            if let Some(config) = config.as_ref() {
                let prefs: *mut objc2::runtime::AnyObject = objc2::msg_send![config, preferences];
                if let Some(prefs) = prefs.as_ref() {
                    let policy = objc2::sel!(setInactiveSchedulingPolicy:);
                    let responds: bool = objc2::msg_send![prefs, respondsToSelector: policy];
                    if responds {
                        // WKInactiveSchedulingPolicyNone
                        let _: () = objc2::msg_send![prefs, setInactiveSchedulingPolicy: 2isize];
                    }
                }
            }
        }
    });
}

#[cfg(not(target_os = "macos"))]
fn keep_behind(_window: &tauri::WebviewWindow) {}

#[cfg(not(target_os = "macos"))]
fn shot(_window: &tauri::WebviewWindow, _path: &str) -> Value {
    json!({"ok": false, "value": "screenshots are macOS only"})
}
