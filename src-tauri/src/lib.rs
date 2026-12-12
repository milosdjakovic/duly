pub mod agents;
mod blocks;
#[cfg(test)]
mod boundary_tests;
mod clients;
mod cloud;
mod commands;
pub mod config;
mod conflicts;
mod dashboard;
#[cfg(debug_assertions)]
mod drive;
mod email;
mod events;
mod export;
pub mod history;
mod identities;
mod invoices;
mod menu;
pub mod model;
#[allow(dead_code)] // used by invoice totals and PDFs (F009)
mod money;
mod numbering;
mod pdf;
mod periods;
#[allow(dead_code)] // used by invoices, PDFs and emails (F009 on)
mod placeholders;
mod records;
mod schedules;
mod services;
pub mod session;
pub mod setup;
mod tax;
mod threshold;
pub mod vault;
mod watch;
mod window;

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
            commands::cancel_invoice,
            commands::unlock_invoice,
            commands::invoice_line_from_service,
            commands::reveal_invoice,
            commands::invoice_pdf_pages,
            commands::export_folder,
            commands::appearance,
            commands::export_invoices_csv,
            commands::export_pdfs,
            commands::backup_vault,
            commands::restore_backup,
            commands::conflict_texts,
            commands::resolve_conflict,
            commands::reminder_email,
            commands::send_reminder,
            commands::remind_by_hand,
            commands::set_appearance,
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

/// `duly <command>` and `duly mcp` (F033): run without the window and return the exit code.
/// `None`: the arguments aren't the command line's, so the app starts as usual.
pub fn command_line() -> Option<i32> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !agents::cli::wanted(&args) {
        return None;
    }
    let Some(dir) = agents::config_dir() else {
        agents::say("The app's settings folder can't be found.");
        return Some(1);
    };
    let today = || chrono::Local::now().date_naive();
    if args[0] == "guard" {
        // A hook: whatever happens, the agent's call is never broken (exit 0).
        let mut input = String::new();
        let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut input);
        let agent = args.get(1).map_or("", String::as_str);
        if let Some(out) = agents::guard::answer(agent, &input, &dir, &commands::now()) {
            println!("{out}");
        }
        return Some(0);
    }
    if args[0] == "mcp" {
        let vault = args
            .iter()
            .position(|a| a == "--vault")
            .and_then(|i| args.get(i + 1))
            .cloned();
        agents::mcp::serve(
            std::io::stdin().lock(),
            std::io::stdout().lock(),
            &dir,
            vault.as_deref(),
            commands::now,
            today,
        );
        return Some(0);
    }
    Some(agents::cli::run(
        &args,
        &dir,
        &mut std::io::stdout(),
        &commands::now(),
        today(),
    ))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[allow(clippy::expect_used)] // startup: the app cannot run without its window
pub fn run() {
    let builder = specta_builder();
    #[cfg(debug_assertions)]
    export_bindings(&builder);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(builder.invoke_handler())
        .menu(menu::build)
        .on_menu_event(menu::on_event)
        .setup(move |app| {
            builder.mount_events(app);
            app.manage(events::Watching::default());
            app.manage(events::Unsaved::default());
            app.manage(std::sync::Mutex::new(session::Session::load(
                config::ConfigStore::new(config_dir(app)?),
                &commands::stamp(),
            )));
            window::setup(app);
            let appearance = app
                .state::<std::sync::Mutex<session::Session>>()
                .lock()
                .map(|s| s.appearance().to_owned())
                .unwrap_or_default();
            window::apply_appearance(app.handle(), &appearance);
            #[cfg(target_os = "macos")]
            menu::guard_terminate(app.handle());
            #[cfg(debug_assertions)]
            drive::start(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event
                && events::hold_quit(window.app_handle())
            {
                api.prevent_close();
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
