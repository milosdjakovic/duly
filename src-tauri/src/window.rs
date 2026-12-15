//! Native window styling.
//!
//! macOS: the window uses an overlay title bar (tauri.conf.json). On top of that we attach an empty
//! unified NSToolbar, like Safari and most modern Mac apps. macOS then lays out the title-bar area
//! itself: taller top area, toolbar-style corner radius and traffic-light placement. Don't position
//! the traffic lights by hand (`trafficLightPosition`); it fights this layout.

use tauri::{App, Manager};

pub fn setup(app: &App) {
    #[cfg(target_os = "macos")]
    if let Some(window) = app.get_webview_window("main") {
        add_unified_toolbar(&window);
    }
    #[cfg(all(target_os = "macos", debug_assertions))]
    if !crate::drive::background() {
        set_dock_icon();
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app;
}

/// Sets the main window's theme: `light`, `dark`, or anything else to follow the system (F029).
/// The web view follows the window's theme (`$lib/api/theme.ts`).
pub fn apply_appearance(app: &tauri::AppHandle, appearance: &str) {
    let theme = match appearance {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    };
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(theme);
    }
}

/// Shows the main window (it starts hidden; the page asks once it has painted, `show_window`).
/// An app run for an agent in the background is left where it is, behind (`drive`).
pub fn show(app: &tauri::AppHandle) {
    #[cfg(debug_assertions)]
    if crate::drive::background() {
        return;
    }
    if let Some(window) = app.get_webview_window("main")
        && !window.is_visible().unwrap_or(true)
    {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Shows the window after a while even if the page never asks (it failed to load), so the app is
/// never left running with no window.
pub fn show_later(app: &tauri::AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(10));
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || show(&handle));
    });
}

#[cfg(target_os = "macos")]
fn add_unified_toolbar(window: &tauri::WebviewWindow) {
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSToolbar, NSWindow, NSWindowToolbarStyle};

    // Setup runs on the main thread; bail out quietly if that ever changes.
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let Ok(ptr) = window.ns_window() else {
        return;
    };
    // SAFETY: Tauri returns a valid NSWindow pointer that lives as long as the window,
    // and we are on the main thread (checked above).
    let ns_window: &NSWindow = unsafe { &*(ptr as *const NSWindow) };
    let toolbar = NSToolbar::new(mtm);
    ns_window.setToolbar(Some(&toolbar));
    ns_window.setToolbarStyle(NSWindowToolbarStyle::Unified);
}

/// Dev builds run as a bare binary, not an app bundle, so macOS shows a generic Dock icon. Set the
/// app's own icon at runtime there; a bundled build gets it from `icon.icns`.
#[cfg(all(target_os = "macos", debug_assertions))]
fn set_dock_icon() {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let data = NSData::with_bytes(include_bytes!("../icons/icon.png"));
    if let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) {
        // SAFETY: on the main thread (checked above); the image is a valid NSImage.
        unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) };
    }
}
