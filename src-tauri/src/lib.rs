//! The desktop app's shell: window, menu, Tauri commands and events. Everything else is the core
//! (`duly-core`) and the `duly` command (`duly-cli`); see docs/architecture/platforms.md.

mod background;
mod commands;
#[cfg(debug_assertions)]
mod drive;
mod events;
mod menu;
mod window;
mod wiring;

// The core's modules, reachable as `crate::…` in the shell like before the split.
pub(crate) use duly_cli::agents;
pub(crate) use duly_core::{
    blocks, clients, clock, config, conflicts, dashboard, email, export, history, identities,
    invoices, language, model, notify, numbering, pdf, placeholders, quotes, reports, schedules,
    services, session, setup, tax, vault,
};

/// Path of the generated TypeScript bindings, relative to `src-tauri/`.
use tauri::Manager;

#[cfg(any(test, debug_assertions))]
const BINDINGS_PATH: &str = "../src/lib/api/bindings.ts";

/// All commands exposed to the UI. TS bindings are generated from this list.
fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .commands(tauri_specta::collect_commands![
            commands::ping,
            commands::app_status,
            commands::inspect_folder,
            commands::open_vault,
            commands::create_vault,
            commands::repair_vault,
            commands::forget_vault,
            commands::restore_agent_guide,
            commands::reveal_vault,
            commands::suggested_vault_path,
            commands::list_companies,
            commands::load_company,
            commands::save_company,
            commands::make_default_company,
            commands::delete_company,
            commands::company_image,
            commands::image_preview,
            commands::reveal_company,
            commands::list_clients,
            commands::load_client,
            commands::save_client,
            commands::delete_client,
            commands::client_options,
            commands::reveal_client,
            commands::list_services,
            commands::load_service,
            commands::save_service,
            commands::delete_service,
            commands::client_prices,
            commands::line_defaults,
            commands::load_tax,
            commands::save_tax,
            commands::check_tax_code,
            commands::tax_code_uses,
            commands::delete_tax_code,
            commands::tax_for_company,
            commands::list_blocks,
            commands::load_block,
            commands::save_block,
            commands::delete_block,
            commands::block_uses,
            commands::block_presets,
            commands::blocks_for_client,
            commands::load_country_groups,
            commands::save_country_group,
            commands::delete_country_group,
            commands::country_group_presets,
            commands::reveal_block,
            commands::tax_presets,
            commands::list_invoices,
            commands::new_invoice,
            commands::load_invoice,
            commands::preview_invoice,
            commands::save_invoice,
            commands::delete_invoice_draft,
            commands::send_invoice,
            commands::record_payment,
            commands::dashboard,
            commands::report_periods,
            commands::report_income,
            commands::report_unpaid,
            commands::report_tax,
            commands::export_report_csv,
            commands::list_schedules,
            commands::read_schedule,
            commands::save_schedule,
            commands::delete_schedule,
            commands::schedule_periods,
            commands::generate_invoices,
            commands::batch_email,
            commands::send_together,
            commands::send_each,
            commands::check_import,
            commands::run_import,
            commands::remove_payment,
            commands::set_payment_received,
            commands::make_credit_note,
            commands::list_quotes,
            commands::languages,
            commands::format_example,
            commands::read_bank_statement,
            commands::record_bank_statement,
            commands::reveal_proof,
            commands::load_language_defaults,
            commands::save_language_defaults,
            commands::defaults_example,
            commands::load_language_words,
            commands::save_language_words,
            commands::delete_language_words,
            commands::new_quote,
            commands::answer_quote,
            commands::invoice_from_quote,
            commands::cancel_invoice,
            commands::unlock_invoice,
            commands::invoice_line_from_service,
            commands::reveal_invoice,
            commands::invoice_pdf_pages,
            commands::export_folder,
            commands::appearance,
            commands::export_invoices_csv,
            commands::export_pdfs,
            commands::statement_companies,
            commands::save_statement,
            commands::backup_vault,
            commands::restore_backup,
            commands::conflict_texts,
            commands::resolve_conflict,
            commands::reminder_email,
            commands::send_reminder,
            commands::remind_by_hand,
            commands::set_appearance,
            commands::background_settings,
            commands::set_background,
            commands::show_window,
            commands::agents_settings,
            commands::set_agents_enabled,
            commands::set_agent_vault,
            commands::install_command,
            commands::connect_agent,
            commands::set_agent_guard,
            commands::vault_history,
            commands::set_vault_history,
            commands::set_history_remote,
            commands::push_history,
            commands::export_invoice_pdf,
            commands::email_accounts,
            commands::email_presets,
            commands::save_email_account,
            commands::delete_email_account,
            commands::send_test_email,
            commands::sign_in_email,
            commands::cancel_email_sign_in,
            commands::invoice_email,
            commands::invoice_email_preview,
            commands::email_templates,
            commands::save_email_template,
            commands::create_email_template,
            commands::remove_email_template,
            commands::email_template_preview,
            commands::placeholders,
            commands::send_invoice_email,
            commands::prepare_invoice_email,
            commands::reveal_invoice_pdf,
            commands::vault_problems,
            commands::set_unsaved,
            commands::quit,
        ])
        .events(tauri_specta::collect_events![
            events::VaultChanged,
            events::VaultReachable,
            events::QuitRequested,
            events::MenuPicked,
        ])
}

#[cfg(any(test, debug_assertions))]
#[allow(clippy::expect_used)] // startup: missing bindings must stop the dev build
fn export_bindings(builder: &tauri_specta::Builder<tauri::Wry>) {
    builder
        .export(
            specta_typescript::Typescript::default()
                .header("// Generated by tauri-specta from src-tauri. Do not edit."),
            BINDINGS_PATH,
        )
        .expect("failed to export TypeScript bindings");
}

/// `duly <command>` and `duly mcp` (F033): the app's own binary answers them too.
pub use duly_cli::command_line;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(clippy::expect_used)] // startup: the app cannot run without its window
pub fn run() {
    let builder = specta_builder();
    #[cfg(debug_assertions)]
    export_bindings(&builder);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![background::AT_LOGIN_ARG]),
        ))
        .invoke_handler(builder.invoke_handler())
        .menu(menu::build)
        .on_menu_event(menu::on_event)
        .setup(move |app| {
            builder.mount_events(app);
            app.manage(events::Watched::default());
            app.manage(events::Unsaved::default());
            let dir = config_dir(app)?;
            app.manage(std::sync::Mutex::new(session::Session::load(
                wiring::settings(&dir),
                dir,
            )));
            window::setup(app);
            let appearance = app
                .state::<std::sync::Mutex<session::Session>>()
                .lock()
                .map(|s| s.appearance().to_owned())
                .unwrap_or_default();
            window::apply_appearance(app.handle(), &appearance);
            background::start(app.handle());
            if !background::starts_hidden(app.handle()) {
                window::show_later(app.handle());
            }
            #[cfg(target_os = "macos")]
            menu::guard_terminate(app.handle());
            #[cfg(debug_assertions)]
            drive::start(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if events::hold_quit(window.app_handle()) {
                    api.prevent_close();
                } else if background::keeps_running(window.app_handle()) {
                    // The menu bar icon is on: the app stays there, Open Duly brings it back.
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            // `code: None` is the user quitting (⌘Q, last window); `quit` passes a code.
            if let tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } = event
                && events::hold_quit(app)
            {
                api.prevent_exit();
            }
        });
}

/// The app's per-machine config folder: `Duly` in the OS config folder (`duly` on Linux).
/// A debug build started with `AGENT_CONFIG_DIR=<folder>` uses that folder instead, so the
/// end-to-end run (`e2e/run.py`) never sees the user's own recent vaults.
fn config_dir(app: &tauri::App) -> tauri::Result<std::path::PathBuf> {
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("AGENT_CONFIG_DIR") {
        return Ok(dir.into());
    }
    let name = &app.package_info().name;
    let name = if cfg!(target_os = "linux") {
        name.to_lowercase()
    } else {
        name.clone()
    };
    Ok(app.path().config_dir()?.join(name))
}

#[cfg(test)]
mod tests {
    /// Regenerates src/lib/api/bindings.ts, so `cargo test` keeps the UI types in sync.
    #[test]
    fn export_typescript_bindings() {
        super::export_bindings(&super::specta_builder());
    }
}
