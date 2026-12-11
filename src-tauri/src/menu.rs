//! The menu bar: the platform's default menu, with Quit replaced by our own item, About given the
//! app's icon and a line on what it is (a dev build has no bundle to take them from), and File
//! opening with New ▸ Invoice, Client and so on and Import Invoices, which the UI carries out
//! (`MenuPicked`, the palette's action of the same name).
//!
//! The default Quit (⌘Q) sends `terminate:` to AppKit, which tears the window down before the app
//! can ask about unsaved edits (tao has no `applicationShouldTerminate:`). Our Quit goes through
//! the same check as the close button (`events::hold_quit`).

use tauri::AppHandle;
use tauri::image::Image;
use tauri::menu::{
    AboutMetadata, Menu, MenuEvent, MenuItem, MenuItemKind, PredefinedMenuItem, Submenu,
};
use tauri_specta::Event;

use crate::events::{self, MenuAction, MenuPicked};

pub const QUIT: &str = "quit";

/// File ▸ New: id, label, shortcut.
const NEW: [(&str, &str, Option<&str>); 5] = [
    ("new-invoice", "Invoice", Some("CmdOrCtrl+N")),
    ("new-client", "Client", None),
    ("new-service", "Service", None),
    ("new-schedule", "Schedule", None),
    ("new-company", "Company", None),
];
const IMPORT: &str = "import";

/// The UI action a menu item asks for, if it is one of ours.
fn action(id: &str) -> Option<MenuAction> {
    Some(match id {
        "new-invoice" => MenuAction::NewInvoice,
        "new-client" => MenuAction::NewClient,
        "new-service" => MenuAction::NewService,
        "new-schedule" => MenuAction::NewSchedule,
        "new-company" => MenuAction::NewCompany,
        IMPORT => MenuAction::Import,
        _ => return None,
    })
}

/// New ▸ and Import Invoices, then a separator, at the top of File.
fn add_to_file(app: &AppHandle, file: &Submenu<tauri::Wry>) -> tauri::Result<()> {
    let new = Submenu::with_id(app, "new", "New", true)?;
    for (id, label, shortcut) in NEW {
        new.append(&MenuItem::with_id(app, id, label, true, shortcut)?)?;
    }
    file.insert(&new, 0)?;
    file.insert(
        &MenuItem::with_id(app, IMPORT, "Import Invoices", true, None::<&str>)?,
        1,
    )?;
    file.insert(&PredefinedMenuItem::separator(app)?, 2)?;
    Ok(())
}

/// What About shows: the icon, one version (not "0.1.0 (0.1.0)") and a line on what the app does.
pub fn about(version: &str, icon: Option<Image<'static>>) -> AboutMetadata<'static> {
    AboutMetadata {
        short_version: Some(version.to_string()),
        // AppKit shows this in brackets after the version; empty, it shows none.
        version: Some(String::new()),
        credits: Some(
            "Invoices, emails and payments, kept as plain files in a folder you choose."
                .to_string(),
        ),
        icon,
        ..Default::default()
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let menu = Menu::default(app)?;
    for item in menu.items()? {
        let MenuItemKind::Submenu(sub) = item else {
            continue;
        };
        if sub.text()? == "File" {
            add_to_file(app, &sub)?;
        }
        for entry in sub.items()? {
            let Some(predefined) = entry.as_predefined_menuitem() else {
                continue;
            };
            let text = predefined.text()?;
            let position = sub.items()?.iter().position(|i| i.id() == entry.id());
            let replacement: MenuItemKind<tauri::Wry> = if text.starts_with("Quit") {
                MenuItemKind::MenuItem(MenuItem::with_id(
                    app,
                    QUIT,
                    &text,
                    true,
                    Some("CmdOrCtrl+Q"),
                )?)
            } else if text.starts_with("About") {
                let icon = app.default_window_icon().cloned().map(Image::to_owned);
                let version = app.package_info().version.to_string();
                MenuItemKind::Predefined(PredefinedMenuItem::about(
                    app,
                    Some(&text),
                    Some(about(&version, icon)),
                )?)
            } else {
                continue;
            };
            sub.remove(predefined)?;
            match position {
                Some(p) => sub.insert(&replacement, p)?,
                None => sub.append(&replacement)?,
            }
        }
    }
    Ok(menu)
}

pub fn on_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id().as_ref();
    if id == QUIT {
        quit(app);
    } else if let Some(action) = action(id) {
        let _ = MenuPicked { action }.emit(app);
    }
}

/// Quit, unless there are unsaved edits: then the UI asks (and calls the `quit` command).
pub fn quit(app: &AppHandle) {
    if !events::hold_quit(app) {
        app.exit(0);
    }
}

/// The Dock's Quit, logging out and other `terminate:` senders: AppKit asks the app delegate
/// `applicationShouldTerminate:`, which tao doesn't answer, so the window was torn down with the
/// edits in it. This adds that answer to tao's delegate class: with unsaved edits, cancel and let
/// the UI ask (as `quit`); otherwise terminate as usual.
#[cfg(target_os = "macos")]
pub fn guard_terminate(app: &AppHandle) {
    use objc2::runtime::{AnyObject, Bool, Imp, Sel};
    use objc2::{MainThreadMarker, msg_send, sel};
    use objc2_app_kit::NSApplication;
    use std::sync::OnceLock;

    static APP: OnceLock<AppHandle> = OnceLock::new();
    if APP.set(app.clone()).is_err() {
        return;
    }

    /// `NSApplicationTerminateReply`: 0 = cancel, 1 = now.
    unsafe extern "C-unwind" fn should_terminate(
        _this: *mut AnyObject,
        _cmd: Sel,
        _sender: *mut AnyObject,
    ) -> usize {
        let held = APP.get().is_some_and(events::hold_quit);
        if held { 0 } else { 1 }
    }

    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let ns_app = NSApplication::sharedApplication(mtm);
    // SAFETY: `delegate` is an object or nil; the method is added to its own class only if the
    // class has none (class_addMethod never replaces), with the matching type encoding.
    unsafe {
        let delegate: *mut AnyObject = msg_send![&*ns_app, delegate];
        let Some(delegate) = delegate.as_ref() else {
            return;
        };
        let class = delegate.class() as *const _ as *mut objc2::runtime::AnyClass;
        let imp: Imp = std::mem::transmute::<
            unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> usize,
            Imp,
        >(should_terminate);
        let added: Bool = objc2::ffi::class_addMethod(
            class,
            sel!(applicationShouldTerminate:),
            imp,
            c"Q@:@".as_ptr(),
        );
        if !added.as_bool() {
            eprintln!("could not guard quitting: the app delegate already answers it");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_menu_items_map_to_the_ui_actions() {
        let all = [
            ("new-invoice", MenuAction::NewInvoice),
            ("new-client", MenuAction::NewClient),
            ("new-service", MenuAction::NewService),
            ("new-schedule", MenuAction::NewSchedule),
            ("new-company", MenuAction::NewCompany),
            ("import", MenuAction::Import),
        ];
        for (id, want) in all {
            assert_eq!(action(id), Some(want), "{id}");
        }
        assert_eq!(action(QUIT), None);
        // Every item the File menu gets is one of them, with its label.
        assert_eq!(NEW.len(), 5);
        assert!(NEW.iter().all(|(id, _, _)| action(id).is_some()));
        assert_eq!(NEW[0], ("new-invoice", "Invoice", Some("CmdOrCtrl+N")));
    }

    #[test]
    fn about_shows_one_version_the_icon_and_what_the_app_is() {
        let icon = Image::new_owned(vec![0; 4], 1, 1);
        let meta = about("0.1.0", Some(icon));
        assert_eq!(meta.short_version.as_deref(), Some("0.1.0"));
        assert_eq!(meta.version.as_deref(), Some(""));
        assert!(meta.icon.is_some());
        assert!(
            meta.credits
                .as_deref()
                .is_some_and(|c| c.contains("invoices") || c.contains("Invoices"))
        );
    }
}
