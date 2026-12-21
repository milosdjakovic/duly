//! Thin Tauri command handlers. No logic here: call into the domain modules.
//! Commands are `async` so disk work runs off the main thread.

use std::sync::{Mutex, MutexGuard};

use tauri::{AppHandle, Manager};

use crate::blocks::{
    self, BlockCard, BlockDeleteResult, BlockFile, BlockPreset, ClientBlock, GroupChange,
    GroupPreset, GroupsState,
};
use crate::clients::{self, ClientCard, ClientDeleteResult, ClientFile, ClientOptions};
use crate::events;
use crate::identities::{self, CompanyCard, CompanyFile, DeleteResult, ImageChanges, SaveResult};
use crate::invoices::{self, Computed, InvoiceCard, InvoiceFile, InvoiceSave, IssueResult};
use crate::model::{
    Block, Client, ClientRate, Identity, Invoice, Line, Period, Service, TaxCode, TaxFile,
};
use crate::numbering::FirstNumber;
use crate::reports;
use crate::schedules;
use crate::services::{
    self, ClientPrice, LineDefaults, ServiceCards, ServiceDeleteResult, ServiceFile,
};
use crate::session::{Session, Status};
use crate::setup::{FolderState, Outcome};
use crate::tax::{self, CompanyTaxRow, TaxCheck, TaxDeleteResult, TaxPresets, TaxState};
use crate::vault::VaultError;

type AppState<'a> = tauri::State<'a, Mutex<Session>>;
type Result<T> = std::result::Result<T, VaultError>;

/// Looks for a missing last vault this many times, a second apart (cloud folders appear late).
const START_TRIES: u32 = 3;

/// Round-trip check between the UI and Rust.
#[tauri::command]
#[specta::specta]
pub fn ping(message: String) -> String {
    format!("pong: {message}")
}

/// Current vault, notice, recent vaults. The first call reopens the last vault.
#[tauri::command]
#[specta::specta]
pub async fn app_status(app: AppHandle, state: AppState<'_>) -> Result<Status> {
    let mut session = lock(&state);
    let status = session.start(&now(), START_TRIES, || {
        std::thread::sleep(std::time::Duration::from_secs(1))
    });
    events::follow(&app, session.current_path());
    status
}

/// What a folder is, before anything is done with it. Reads only.
#[tauri::command]
#[specta::specta]
pub async fn inspect_folder(path: String) -> Result<FolderState> {
    Ok(crate::setup::inspect(std::path::Path::new(&path)))
}

/// `replacing`: the recent entry this folder was located for.
#[tauri::command]
#[specta::specta]
pub async fn open_vault(
    app: AppHandle,
    state: AppState<'_>,
    path: String,
    replacing: Option<String>,
) -> Result<Outcome> {
    let mut session = lock(&state);
    let outcome = session.open(&path, replacing.as_deref(), &now());
    events::follow(&app, session.current_path());
    outcome
}

#[tauri::command]
#[specta::specta]
pub async fn create_vault(
    app: AppHandle,
    state: AppState<'_>,
    path: String,
    name: String,
    inside_other_files: bool,
    replacing: Option<String>,
) -> Result<Outcome> {
    let mut session = lock(&state);
    let outcome = session.create(
        &path,
        &name,
        inside_other_files,
        replacing.as_deref(),
        &now(),
    );
    events::follow(&app, session.current_path());
    outcome
}

#[tauri::command]
#[specta::specta]
pub async fn repair_vault(
    app: AppHandle,
    state: AppState<'_>,
    path: String,
    replacing: Option<String>,
) -> Result<Outcome> {
    let mut session = lock(&state);
    let outcome = session.repair(&path, replacing.as_deref(), &stamp(), &now());
    events::follow(&app, session.current_path());
    outcome
}

/// The UI has (or no longer has) unsaved edits: quitting and closing ask first while it has.
#[tauri::command]
#[specta::specta]
pub fn set_unsaved(app: AppHandle, unsaved: bool) {
    app.state::<events::Unsaved>().set(unsaved);
}

/// Quits after the user answered the unsaved-edits prompt.
#[tauri::command]
#[specta::specta]
pub fn quit(app: AppHandle) {
    app.state::<events::Unsaved>().set(false);
    app.exit(0);
}

/// The open vault's files that can't be read, looked at again (after files changed).
#[tauri::command]
#[specta::specta]
pub async fn vault_problems(state: AppState<'_>) -> Result<Vec<crate::setup::Problem>> {
    lock(&state).refresh_problems()
}

/// Removes a vault from the recent list. Its folder is untouched.
#[tauri::command]
#[specta::specta]
pub async fn forget_vault(state: AppState<'_>, path: String) -> Result<Status> {
    lock(&state).forget(&path)
}

#[tauri::command]
#[specta::specta]
pub async fn restore_agent_guide(state: AppState<'_>) -> Result<()> {
    lock(&state).restore_guide()
}

/// Shows the open vault's folder in Finder, Explorer or the file manager.
#[tauri::command]
#[specta::specta]
pub async fn reveal_vault(state: AppState<'_>) -> Result<()> {
    let Some(path) = lock(&state).current_path().map(str::to_owned) else {
        return Err(VaultError::NotFound {
            path: String::new(),
        });
    };
    tauri_plugin_opener::reveal_item_in_dir(&path).map_err(|e| VaultError::Io {
        path,
        message: e.to_string(),
    })
}

/// Suggested place for a new vault: `Documents/Duly`.
#[tauri::command]
#[specta::specta]
pub async fn suggested_vault_path(app: AppHandle) -> Result<String> {
    let docs = app
        .path()
        .document_dir()
        .or_else(|_| app.path().home_dir())
        .map_err(|e| VaultError::Io {
            path: "Documents".into(),
            message: e.to_string(),
        })?;
    Ok(docs.join("Duly").display().to_string())
}

// Companies (identities). Logic and tests: `identities.rs`.

#[tauri::command]
#[specta::specta]
pub async fn list_companies(state: AppState<'_>) -> Result<Vec<CompanyCard>> {
    identities::list(&lock(&state).records()?)
}

#[tauri::command]
#[specta::specta]
pub async fn load_company(state: AppState<'_>, slug: String) -> Result<CompanyFile> {
    identities::load(&lock(&state).records()?, &slug)
}

/// `slug: None` adds a company. `base`: the revision from `load_company`; `None` overwrites.
#[tauri::command]
#[specta::specta]
pub async fn save_company(
    state: AppState<'_>,
    slug: Option<String>,
    identity: Identity,
    base: Option<String>,
    images: ImageChanges,
) -> Result<SaveResult> {
    let session = lock(&state);
    identities::save(
        &session.records()?,
        slug.as_deref(),
        identity,
        base.as_deref(),
        &images,
    )
}

#[tauri::command]
#[specta::specta]
pub async fn make_default_company(state: AppState<'_>, slug: String) -> Result<()> {
    identities::make_default(&lock(&state).records()?, &slug)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_company(state: AppState<'_>, slug: String) -> Result<DeleteResult> {
    identities::delete(&lock(&state).records()?, &slug)
}

/// A company's logo or signature (`file` in its folder) as a `data:` URL.
#[tauri::command]
#[specta::specta]
pub async fn company_image(state: AppState<'_>, slug: String, file: String) -> Result<String> {
    let root = lock(&state)
        .current_path()
        .map(str::to_owned)
        .ok_or_else(|| VaultError::NotFound {
            path: String::new(),
        })?;
    let path = Identity::folder(&slug)?.join(&file)?;
    identities::image_url(&std::path::Path::new(&root).join(path.as_str()))
}

/// An image the user picked and hasn't saved yet, as a `data:` URL. Refuses non-images.
#[tauri::command]
#[specta::specta]
pub async fn image_preview(source: String) -> Result<String> {
    identities::image_url(std::path::Path::new(&source))
}

/// Shows a company's file in Finder, Explorer or the file manager (to fix it by hand).
#[tauri::command]
#[specta::specta]
pub async fn reveal_company(state: AppState<'_>, slug: String) -> Result<()> {
    reveal(&state, &Identity::path(&slug)?)
}

// Clients. Logic and tests: `clients.rs`.

#[tauri::command]
#[specta::specta]
pub async fn list_clients(state: AppState<'_>) -> Result<Vec<ClientCard>> {
    clients::list(&lock(&state).records()?)
}

#[tauri::command]
#[specta::specta]
pub async fn load_client(state: AppState<'_>, slug: String) -> Result<ClientFile> {
    clients::load(&lock(&state).records()?, &slug)
}

/// `slug: None` adds a client. `base`: the revision from `load_client`; `None` overwrites.
#[tauri::command]
#[specta::specta]
pub async fn save_client(
    state: AppState<'_>,
    slug: Option<String>,
    client: Client,
    base: Option<String>,
) -> Result<SaveResult> {
    clients::save(
        &lock(&state).records()?,
        slug.as_deref(),
        client,
        base.as_deref(),
    )
}

#[tauri::command]
#[specta::specta]
pub async fn delete_client(state: AppState<'_>, slug: String) -> Result<ClientDeleteResult> {
    clients::delete(&lock(&state).records()?, &slug)
}

/// The companies a client can be billed from, and the defaults its empty fields use.
#[tauri::command]
#[specta::specta]
pub async fn client_options(state: AppState<'_>) -> Result<ClientOptions> {
    clients::options(&lock(&state).records()?)
}

#[tauri::command]
#[specta::specta]
pub async fn reveal_client(state: AppState<'_>, slug: String) -> Result<()> {
    reveal(&state, &Client::path(&slug)?)
}

#[tauri::command]
#[specta::specta]
pub async fn list_services(state: AppState<'_>) -> Result<ServiceCards> {
    services::list(&lock(&state).records()?)
}

#[tauri::command]
#[specta::specta]
pub async fn load_service(state: AppState<'_>, slug: String) -> Result<ServiceFile> {
    services::load(&lock(&state).records()?, &slug)
}

/// `slug: None` adds a service. `base`: the file's revision from `load_service` or `list_services`.
#[tauri::command]
#[specta::specta]
pub async fn save_service(
    state: AppState<'_>,
    slug: Option<String>,
    service: Service,
    prices: Vec<ClientRate>,
    base: String,
) -> Result<SaveResult> {
    services::save(
        &lock(&state).records()?,
        slug.as_deref(),
        service,
        prices,
        &base,
    )
}

#[tauri::command]
#[specta::specta]
pub async fn delete_service(
    state: AppState<'_>,
    slug: String,
    base: String,
) -> Result<ServiceDeleteResult> {
    services::delete(&lock(&state).records()?, &slug, &base)
}

/// A client's own prices, for the client's form.
#[tauri::command]
#[specta::specta]
pub async fn client_prices(state: AppState<'_>, client: String) -> Result<Vec<ClientPrice>> {
    services::client_prices(&lock(&state).records()?, &client)
}

/// What an invoice line gets from a service, for a client.
#[tauri::command]
#[specta::specta]
pub async fn line_defaults(
    state: AppState<'_>,
    service: String,
    client: Option<String>,
) -> Result<LineDefaults> {
    services::line_defaults(&lock(&state).records()?, &service, client.as_deref())
}

#[tauri::command]
#[specta::specta]
pub async fn load_tax(state: AppState<'_>) -> Result<TaxState> {
    tax::load(&lock(&state).records()?)
}

/// `base`: the revision from `load_tax` ("none" when there was no file).
#[tauri::command]
#[specta::specta]
pub async fn save_tax(state: AppState<'_>, file: TaxFile, base: String) -> Result<SaveResult> {
    tax::save(&lock(&state).records()?, file, &base)
}

/// Warnings for a code being edited.
#[tauri::command]
#[specta::specta]
pub fn check_tax_code(code: TaxCode) -> TaxCheck {
    tax::check(&code)
}

/// Which code a company's clients get, by country, for the company form (as typed, unsaved).
#[tauri::command]
#[specta::specta]
pub async fn tax_for_company(
    state: AppState<'_>,
    tax: Option<String>,
    tax_abroad: Option<String>,
    country: Option<String>,
    company: Option<String>,
) -> Result<Vec<CompanyTaxRow>> {
    let file = tax::load(&lock(&state).records()?)?.file;
    Ok(tax::for_company(
        &file,
        tax.as_deref(),
        tax_abroad.as_deref(),
        country.as_deref(),
        company.as_deref(),
    ))
}

/// Deletes a tax code unless something names it. `base`: the revision from `load_tax`.
#[tauri::command]
#[specta::specta]
pub async fn delete_tax_code(
    state: AppState<'_>,
    id: String,
    base: String,
) -> Result<TaxDeleteResult> {
    tax::delete(&lock(&state).records()?, &id, &base)
}

/// Where a code is used, as paths in the vault; empty when it can be deleted.
#[tauri::command]
#[specta::specta]
pub async fn tax_code_uses(state: AppState<'_>, id: String) -> Result<Vec<String>> {
    tax::uses(&lock(&state).records()?, &id)
}

/// Presets for a country (the company's), plus ones for any country.
#[tauri::command]
#[specta::specta]
pub fn tax_presets(country: Option<String>) -> TaxPresets {
    tax::presets(country.as_deref())
}

// Blocks and country groups. Logic and tests: `blocks.rs`.

#[tauri::command]
#[specta::specta]
pub async fn list_blocks(state: AppState<'_>) -> Result<Vec<BlockCard>> {
    blocks::list(&lock(&state).records()?)
}

#[tauri::command]
#[specta::specta]
pub async fn load_block(state: AppState<'_>, slug: String) -> Result<BlockFile> {
    blocks::load(&lock(&state).records()?, &slug)
}

/// `slug: None` adds a block. `base`: the revision from `load_block`; `None` overwrites.
#[tauri::command]
#[specta::specta]
pub async fn save_block(
    state: AppState<'_>,
    slug: Option<String>,
    block: Block,
    base: Option<String>,
) -> Result<SaveResult> {
    blocks::save(
        &lock(&state).records()?,
        slug.as_deref(),
        block,
        base.as_deref(),
    )
}

#[tauri::command]
#[specta::specta]
pub async fn delete_block(state: AppState<'_>, slug: String) -> Result<BlockDeleteResult> {
    blocks::delete(&lock(&state).records()?, &slug)
}

/// Clients and schedules naming the block; empty when it can be deleted.
#[tauri::command]
#[specta::specta]
pub async fn block_uses(state: AppState<'_>, slug: String) -> Result<Vec<String>> {
    blocks::uses(&lock(&state).records()?, &slug)
}

#[tauri::command]
#[specta::specta]
pub fn block_presets() -> Vec<BlockPreset> {
    blocks::presets()
}

/// Every block, and whether it is automatic for this client as edited (maybe unsaved).
#[tauri::command]
#[specta::specta]
pub async fn blocks_for_client(
    state: AppState<'_>,
    slug: Option<String>,
    client: Client,
) -> Result<Vec<ClientBlock>> {
    blocks::for_client(&lock(&state).records()?, slug.as_deref(), &client)
}

#[tauri::command]
#[specta::specta]
pub async fn load_country_groups(state: AppState<'_>) -> Result<GroupsState> {
    blocks::load_groups(&lock(&state).records()?)
}

/// Adds or replaces a group. `base`: the revision from `load_country_groups`.
#[tauri::command]
#[specta::specta]
pub async fn save_country_group(
    state: AppState<'_>,
    name: String,
    countries: Vec<String>,
    base: String,
) -> Result<GroupChange> {
    blocks::save_group(&lock(&state).records()?, &name, countries, &base)
}

#[tauri::command]
#[specta::specta]
pub async fn delete_country_group(
    state: AppState<'_>,
    name: String,
    base: String,
) -> Result<GroupChange> {
    blocks::delete_group(&lock(&state).records()?, &name, &base)
}

#[tauri::command]
#[specta::specta]
pub fn country_group_presets() -> Vec<GroupPreset> {
    blocks::group_presets()
}

#[tauri::command]
#[specta::specta]
pub async fn reveal_block(state: AppState<'_>, slug: String) -> Result<()> {
    reveal(&state, &Block::path(&slug)?)
}

fn reveal(state: &AppState<'_>, path: &crate::vault::VaultPath) -> Result<()> {
    let root = lock(state)
        .current_path()
        .map(str::to_owned)
        .ok_or_else(|| VaultError::NotFound {
            path: String::new(),
        })?;
    let file = std::path::Path::new(&root).join(path.as_str());
    tauri_plugin_opener::reveal_item_in_dir(&file).map_err(|e| VaultError::Io {
        path: file.display().to_string(),
        message: e.to_string(),
    })
}

// Invoices. Logic and tests: `invoices.rs`; ids are vault-relative paths.

#[tauri::command]
#[specta::specta]
pub async fn list_invoices(state: AppState<'_>) -> Result<Vec<InvoiceCard>> {
    invoices::list(&lock(&state).records()?, today())
}

/// A new draft, for `client` if given.
#[tauri::command]
#[specta::specta]
pub async fn new_invoice(state: AppState<'_>, client: Option<String>) -> Result<InvoiceFile> {
    invoices::new_draft(&lock(&state).records()?, client.as_deref(), &now(), today())
}

#[tauri::command]
#[specta::specta]
pub async fn load_invoice(state: AppState<'_>, path: String) -> Result<InvoiceFile> {
    invoices::load(&lock(&state).records()?, &path, today())
}

/// What an invoice being edited shows, without saving it.
#[tauri::command]
#[specta::specta]
pub async fn preview_invoice(state: AppState<'_>, invoice: Invoice) -> Result<Computed> {
    invoices::preview(&lock(&state).records()?, &invoice, today())
}

/// `base`: the revision from `load_invoice`.
#[tauri::command]
#[specta::specta]
pub async fn save_invoice(
    state: AppState<'_>,
    path: String,
    invoice: Invoice,
    base: String,
) -> Result<InvoiceSave> {
    invoices::save(
        &lock(&state).records()?,
        &path,
        invoice,
        &base,
        &now(),
        today(),
    )
}

/// What importing the CSV at `file` would do: every row with the number it would get or why not.
/// Nothing in the vault changes.
#[tauri::command]
#[specta::specta]
pub async fn check_import(
    state: AppState<'_>,
    file: String,
) -> Result<Vec<invoices::import::ImportRow>> {
    let (text, name) = read_import(&file)?;
    let dir = std::path::PathBuf::from(lock(&state).current_path().unwrap_or_default());
    invoices::import::check(&dir, &text, &name, &now())
}

/// Imports the rows of the CSV at `file` that the check passes.
#[tauri::command]
#[specta::specta]
pub async fn run_import(
    state: AppState<'_>,
    file: String,
) -> Result<Vec<invoices::import::ImportRow>> {
    let (text, name) = read_import(&file)?;
    let session = lock(&state);
    let vault = session.records()?;
    let dir = std::path::PathBuf::from(session.current_path().unwrap_or_default());
    invoices::import::run(&vault, &dir, &text, &name, &now())
}

/// The CSV's text and its file name (recorded in each invoice's history).
fn read_import(file: &str) -> Result<(String, String)> {
    let path = std::path::Path::new(file);
    let text = std::fs::read_to_string(path).map_err(|e| crate::vault::VaultError::Io {
        path: file.to_owned(),
        message: e.to_string(),
    })?;
    let name = path
        .file_name()
        .map_or_else(|| file.to_owned(), |n| n.to_string_lossy().into_owned());
    Ok((text, name))
}

/// Records a payment on a sent invoice (F012). `base`: the revision it was read at.
#[tauri::command]
#[specta::specta]
pub async fn record_payment(
    state: AppState<'_>,
    path: String,
    base: String,
    payment: invoices::payments::NewPayment,
) -> Result<InvoiceSave> {
    invoices::payments::record(
        &lock(&state).records()?,
        &path,
        &base,
        payment,
        &now(),
        today(),
    )
}

fn read_bytes(file: &str) -> Result<(Vec<u8>, String)> {
    let path = std::path::Path::new(file);
    let bytes = std::fs::read(path).map_err(|e| crate::vault::VaultError::Io {
        path: file.to_owned(),
        message: e.to_string(),
    })?;
    let name = path
        .file_name()
        .map_or_else(|| file.to_owned(), |n| n.to_string_lossy().into_owned());
    Ok((bytes, name))
}

/// A bank statement's money in, each row matched to the invoice it pays (#8). `columns`: as
/// chosen, else found by name; `choices`: a row's line to the invoices it pays, empty for none.
#[tauri::command]
#[specta::specta]
pub async fn read_bank_statement(
    state: AppState<'_>,
    file: String,
    columns: Option<invoices::bank::Columns>,
    choices: std::collections::BTreeMap<u32, Vec<String>>,
) -> Result<invoices::bank::Statement> {
    let (bytes, name) = read_bytes(&file)?;
    invoices::bank::read(
        &lock(&state).records()?,
        &bytes,
        &name,
        columns,
        &choices,
        today(),
    )
}

/// Records the payments `read_bank_statement` shows, keeping the statement in the vault.
#[tauri::command]
#[specta::specta]
pub async fn record_bank_statement(
    state: AppState<'_>,
    file: String,
    columns: Option<invoices::bank::Columns>,
    choices: std::collections::BTreeMap<u32, Vec<String>>,
) -> Result<invoices::bank::Recorded> {
    let (bytes, name) = read_bytes(&file)?;
    invoices::bank::record(
        &lock(&state).records()?,
        &bytes,
        &name,
        columns,
        &choices,
        &now(),
        today(),
    )
}

/// Shows a payment's proof, a file in the vault, in the file manager.
#[tauri::command]
#[specta::specta]
pub async fn reveal_proof(state: AppState<'_>, path: String) -> Result<()> {
    reveal(&state, &crate::vault::VaultPath::new(&path)?)
}

/// The languages a PDF has words for (#10): built in, then the vault's labels files.
#[tauri::command]
#[specta::specta]
pub async fn languages(state: AppState<'_>) -> Result<Vec<crate::language::Language>> {
    crate::language::languages(&lock(&state).records()?)
}

/// The vault's language, date format and number format, for Settings → Languages (#17).
#[tauri::command]
#[specta::specta]
pub async fn load_language_defaults(
    state: AppState<'_>,
) -> Result<crate::language::settings::Defaults> {
    crate::language::settings::load_defaults(&lock(&state).records()?)
}

/// Writes the three into `vault.toml`; a blank one is taken out. `base`: the revision read.
#[tauri::command]
#[specta::specta]
pub async fn save_language_defaults(
    state: AppState<'_>,
    language: String,
    date_format: String,
    number_format: String,
    base: String,
) -> Result<crate::language::settings::Change> {
    crate::language::settings::save_defaults(
        &lock(&state).records()?,
        &language,
        &date_format,
        &number_format,
        &base,
    )
}

/// How a date and an amount print with these defaults, as the form has them.
#[tauri::command]
#[specta::specta]
pub fn defaults_example(
    language: String,
    date_format: String,
    number_format: String,
) -> crate::language::Example {
    crate::language::settings::defaults_example(&language, &date_format, &number_format, today())
}

/// A language's words, what its labels file gives and what prints without it.
#[tauri::command]
#[specta::specta]
pub async fn load_language_words(
    state: AppState<'_>,
    language: String,
) -> Result<crate::language::settings::WordsState> {
    crate::language::settings::load_words(&lock(&state).records()?, &language)
}

/// Writes the words typed in into the language's labels file. `base`: the revision read.
#[tauri::command]
#[specta::specta]
pub async fn save_language_words(
    state: AppState<'_>,
    language: String,
    words: std::collections::BTreeMap<String, String>,
    base: String,
) -> Result<crate::language::settings::Change> {
    crate::language::settings::save_words(&lock(&state).records()?, &language, &words, &base)
}

/// Moves the language's labels file to the vault's trash.
#[tauri::command]
#[specta::specta]
pub async fn delete_language_words(
    state: AppState<'_>,
    language: String,
    base: String,
) -> Result<crate::language::settings::Change> {
    crate::language::settings::delete_words(&lock(&state).records()?, &language, &base)
}

/// How a date and an amount print with a client's language and formats; empty ones are the vault's.
#[tauri::command]
#[specta::specta]
pub async fn format_example(
    state: AppState<'_>,
    language: String,
    date_format: String,
    number_format: String,
) -> Result<crate::language::Example> {
    crate::language::example_in(
        &lock(&state).records()?,
        &language,
        &date_format,
        &number_format,
        today(),
    )
}

/// Every quote (#7): drafts first, then the latest sent.
#[tauri::command]
#[specta::specta]
pub async fn list_quotes(state: AppState<'_>) -> Result<Vec<crate::quotes::QuoteCard>> {
    crate::quotes::list(&lock(&state).records()?, today())
}

/// A new quote, for `client` if given. It opens, saves and sends through the invoice commands.
#[tauri::command]
#[specta::specta]
pub async fn new_quote(state: AppState<'_>, client: Option<String>) -> Result<InvoiceFile> {
    crate::quotes::new_draft(&lock(&state).records()?, client.as_deref(), &now(), today())
}

/// Marks a sent quote accepted, or declined.
#[tauri::command]
#[specta::specta]
pub async fn answer_quote(
    state: AppState<'_>,
    path: String,
    base: String,
    accepted: bool,
) -> Result<InvoiceSave> {
    crate::quotes::answer(
        &lock(&state).records()?,
        &path,
        &base,
        accepted,
        &now(),
        today(),
    )
}

/// An invoice draft from a sent quote; the quote becomes invoiced.
#[tauri::command]
#[specta::specta]
pub async fn invoice_from_quote(
    state: AppState<'_>,
    path: String,
    base: String,
) -> Result<crate::quotes::Made> {
    crate::quotes::make_invoice(&lock(&state).records()?, &path, &base, &now(), today())
}

/// A draft credit note correcting the sent invoice at `path` (F012).
#[tauri::command]
#[specta::specta]
pub async fn make_credit_note(state: AppState<'_>, path: String) -> Result<InvoiceFile> {
    invoices::corrections::credit_note(&lock(&state).records()?, &path, &now(), today())
}

/// Cancels a sent invoice with nothing paid; `reason` goes into its history (F012).
#[tauri::command]
#[specta::specta]
pub async fn cancel_invoice(
    state: AppState<'_>,
    path: String,
    base: String,
    reason: String,
) -> Result<InvoiceSave> {
    invoices::corrections::cancel(
        &lock(&state).records()?,
        &path,
        &base,
        &reason,
        &now(),
        today(),
    )
}

/// Unlocks a sent invoice with nothing paid, to fix it and send it again (F012).
#[tauri::command]
#[specta::specta]
pub async fn unlock_invoice(
    state: AppState<'_>,
    path: String,
    base: String,
    reason: String,
) -> Result<InvoiceSave> {
    invoices::corrections::unlock(
        &lock(&state).records()?,
        &path,
        &base,
        &reason,
        &now(),
        today(),
    )
}

/// Takes back payment number `index` (from 0) on an invoice.
#[tauri::command]
#[specta::specta]
pub async fn remove_payment(
    state: AppState<'_>,
    path: String,
    base: String,
    index: u32,
) -> Result<InvoiceSave> {
    invoices::payments::remove(
        &lock(&state).records()?,
        &path,
        &base,
        index as usize,
        &now(),
        today(),
    )
}

/// Sets or clears what arrived in another currency for payment number `index` (F043).
#[tauri::command]
#[specta::specta]
pub async fn set_payment_received(
    state: AppState<'_>,
    path: String,
    base: String,
    index: u32,
    received: Option<invoices::payments::Received>,
) -> Result<InvoiceSave> {
    let (amount, currency) = received.map_or((None, None), |r| (Some(r.amount), Some(r.currency)));
    invoices::payments::set_received(
        &lock(&state).records()?,
        &path,
        &base,
        index as usize,
        amount,
        currency,
        &now(),
        today(),
    )
}

#[tauri::command]
#[specta::specta]
pub async fn delete_invoice_draft(state: AppState<'_>, path: String) -> Result<()> {
    invoices::delete_draft(&lock(&state).records()?, &path)
}

/// Sends an invoice (decision 0023): numbers a draft and marks it sent. `first`: the answer to
/// "where does this series start?", when it was asked.
#[tauri::command]
#[specta::specta]
pub async fn send_invoice(
    state: AppState<'_>,
    path: String,
    base: String,
    first: Option<FirstNumber>,
) -> Result<IssueResult> {
    let session = lock(&state);
    let vault = session.records()?;
    let dir = std::path::PathBuf::from(session.current_path().unwrap_or_default());
    invoices::send(
        &vault,
        &path,
        &base,
        first.as_ref(),
        &now(),
        today(),
        &|inv| crate::pdf::invoice::save_on_send(&vault, &dir, inv, today()).map(Some),
    )
}

/// A line from a service for `client`, with the period's dates in its text; its price only when
/// it is in the invoice's `currency`.
#[tauri::command]
#[specta::specta]
pub async fn invoice_line_from_service(
    state: AppState<'_>,
    service: String,
    client: Option<String>,
    period: Option<Period>,
    currency: Option<String>,
) -> Result<Line> {
    invoices::line_from_service(
        &lock(&state).records()?,
        &service,
        client.as_deref(),
        period,
        currency.as_deref(),
    )
}

/// The invoice as it is in the editor, as PDF pages (PNG `data:` URLs).
#[tauri::command]
#[specta::specta]
pub async fn invoice_pdf_pages(state: AppState<'_>, invoice: Invoice) -> Result<Vec<String>> {
    use base64::Engine;
    let pages = crate::pdf::invoice::pages(&lock(&state).records()?, &invoice, today())?;
    Ok(pages
        .iter()
        .map(|png| {
            format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(png)
            )
        })
        .collect())
}

fn day_arg(text: &str) -> Result<chrono::NaiveDate> {
    invoices::compute::date(text).ok_or_else(|| VaultError::Invalid {
        path: String::new(),
        message: format!("\"{text}\" isn't a day."),
    })
}

fn vault_dir(state: &AppState<'_>) -> Result<std::path::PathBuf> {
    lock(state)
        .current_path()
        .map(std::path::PathBuf::from)
        .ok_or_else(|| VaultError::NotFound {
            path: String::new(),
        })
}

/// Invoices issued from `from` to `to` as CSV in `folder` (F017). Returns the file's path.
#[tauri::command]
#[specta::specta]
pub async fn export_invoices_csv(
    state: AppState<'_>,
    from: String,
    to: String,
    folder: String,
) -> Result<String> {
    let csv = crate::export::invoices_csv(
        &lock(&state).records()?,
        day_arg(&from)?,
        day_arg(&to)?,
        today(),
    )?;
    save_new(&folder, &format!("invoices {from} to {to}"), &csv)
}

/// The companies a client still owes to: one statement each (#9).
#[tauri::command]
#[specta::specta]
pub async fn statement_companies(
    state: AppState<'_>,
    client: String,
) -> Result<Vec<crate::pdf::statement::StatementFrom>> {
    crate::pdf::statement::companies(&lock(&state).records()?, &client, today())
}

/// A client's statement from one company as a PDF in `folder` (#9). Returns its path.
#[tauri::command]
#[specta::specta]
pub async fn save_statement(
    state: AppState<'_>,
    client: String,
    identity: String,
    folder: String,
) -> Result<String> {
    let vault = lock(&state).records()?;
    let today = today();
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        crate::pdf::statement::pdf(&vault, &client, &identity, today).map(|b| (b, client))
    })
    .await
    .map_err(|e| crate::email::fail(e.to_string()))?;
    let (bytes, client) = bytes?;
    let name = crate::pdf::statement::file_name(&client, today);
    save_new_file(&folder, name.trim_end_matches(".pdf"), "pdf", &bytes)
}

/// The PDFs of sent invoices issued from `from` to `to`, into `folder` (F017).
#[tauri::command]
#[specta::specta]
pub async fn export_pdfs(
    state: AppState<'_>,
    from: String,
    to: String,
    folder: String,
) -> Result<crate::export::PdfsExported> {
    let dir = vault_dir(&state)?;
    crate::export::pdfs(
        &lock(&state).records()?,
        &dir,
        day_arg(&from)?,
        day_arg(&to)?,
        std::path::Path::new(&folder),
        today(),
    )
}

/// The open vault as a zip in `folder` (F017). Returns the zip's path.
#[tauri::command]
#[specta::specta]
pub async fn backup_vault(state: AppState<'_>, folder: String) -> Result<String> {
    let dir = vault_dir(&state)?;
    let name = lock(&state)
        .status()
        .vault
        .map(|v| v.name)
        .unwrap_or_default();
    crate::export::backup(&dir, std::path::Path::new(&folder), &name, today())
        .map(|p| p.display().to_string())
}

/// Unpacks a backup into an empty `folder` and opens it as the vault (F017).
#[tauri::command]
#[specta::specta]
pub async fn restore_backup(
    app: AppHandle,
    state: AppState<'_>,
    zip: String,
    folder: String,
) -> Result<Outcome> {
    crate::export::restore(std::path::Path::new(&zip), std::path::Path::new(&folder))?;
    let mut session = lock(&state);
    let outcome = session.open(&folder, None, &now());
    events::follow(&app, session.current_path());
    outcome
}

/// Both texts of a sync conflict (F017).
#[tauri::command]
#[specta::specta]
pub async fn conflict_texts(
    state: AppState<'_>,
    conflict: crate::conflicts::Conflict,
) -> Result<crate::conflicts::ConflictTexts> {
    crate::conflicts::texts(&lock(&state).records()?, &conflict)
}

/// Keeps the copy's text or the original's; the copy goes to the trash (F017).
#[tauri::command]
#[specta::specta]
pub async fn resolve_conflict(
    state: AppState<'_>,
    conflict: crate::conflicts::Conflict,
    keep_copy: bool,
) -> Result<()> {
    crate::conflicts::resolve(&lock(&state).records()?, &conflict, keep_copy)
}

/// `light`, `dark` or `system`: this machine's appearance (F029).
#[tauri::command]
#[specta::specta]
pub async fn appearance(state: AppState<'_>) -> Result<String> {
    Ok(lock(&state).appearance().to_owned())
}

/// Sets this machine's appearance and applies it to the window at once.
#[tauri::command]
#[specta::specta]
pub async fn set_appearance(app: AppHandle, state: AppState<'_>, appearance: String) -> Result<()> {
    lock(&state)
        .set_appearance(&appearance)
        .map_err(|message| VaultError::Invalid {
            path: crate::config::FILE.into(),
            message,
        })?;
    crate::window::apply_appearance(&app, &appearance);
    Ok(())
}

/// The menu bar icon, opening at login and the daily notification on this computer (#3).
#[tauri::command]
#[specta::specta]
pub async fn background_settings(state: AppState<'_>) -> Result<crate::config::BackgroundConfig> {
    Ok(lock(&state).background().clone())
}

/// Turns them on or off; applied at once, and the day's check runs.
#[tauri::command]
#[specta::specta]
pub async fn set_background(
    app: AppHandle,
    state: AppState<'_>,
    tray: bool,
    at_login: bool,
    daily: bool,
) -> Result<()> {
    lock(&state).set_background(tray, at_login, daily);
    crate::background::apply(&app);
    std::thread::spawn(move || crate::background::check(&app));
    Ok(())
}

/// Shows the main window, once the page has painted in its theme: the window starts hidden, so
/// the first frame is never a blank white one (tauri.conf.json `visible: false`).
#[tauri::command]
#[specta::specta]
pub fn show_window(app: AppHandle) {
    crate::window::show(&app);
}

/// A vault in Settings → Agents: one agents may use, or one this computer opened.
#[derive(Debug, Clone, PartialEq, serde::Serialize, specta::Type)]
pub struct AgentVaultRow {
    pub path: String,
    pub name: String,
    /// `none`, `read` or `drafts`.
    pub access: String,
}

/// Everything Settings → Agents shows.
#[derive(Debug, Clone, PartialEq, serde::Serialize, specta::Type)]
pub struct AgentsView {
    pub enabled: bool,
    pub vaults: Vec<AgentVaultRow>,
    pub command: crate::agents::install::CommandState,
    pub agents: Vec<crate::agents::install::AgentState>,
    pub activity: Vec<crate::agents::Activity>,
    /// What the MCP server tells agents (F037).
    pub instructions: String,
    /// What `import_guide` tells them about importing (F045).
    pub import_guide: String,
}

fn agents_err(message: String) -> VaultError {
    VaultError::Invalid {
        path: String::new(),
        message,
    }
}

fn home_and_exe() -> Result<(std::path::PathBuf, std::path::PathBuf)> {
    let home = crate::agents::home_dir().ok_or_else(|| agents_err("No home folder.".into()))?;
    let exe = std::env::current_exe().map_err(|e| agents_err(e.to_string()))?;
    Ok((home, exe))
}

fn agents_view(session: &Session) -> Result<AgentsView> {
    let (home, exe) = home_and_exe()?;
    let config = session.agents().clone();
    let mut vaults: Vec<AgentVaultRow> = session
        .known_vaults()
        .into_iter()
        .map(|(path, name)| {
            let access = config
                .vaults
                .iter()
                .find(|v| v.path == path)
                .map_or("none".into(), |v| v.access.clone());
            AgentVaultRow { path, name, access }
        })
        .collect();
    for v in &config.vaults {
        if !vaults.iter().any(|r| r.path == v.path) {
            let name = std::path::Path::new(&v.path)
                .file_name()
                .map_or(v.path.clone(), |n| n.to_string_lossy().into_owned());
            vaults.push(AgentVaultRow {
                path: v.path.clone(),
                name,
                access: v.access.clone(),
            });
        }
    }
    Ok(AgentsView {
        enabled: config.enabled,
        vaults,
        command: crate::agents::install::command_state(&home, &exe),
        agents: crate::agents::install::agents(&home, &exe),
        activity: crate::agents::recent(&session.config_dir(), 50),
        instructions: crate::agents::mcp::INSTRUCTIONS.to_owned(),
        import_guide: crate::agents::tools::IMPORT_GUIDE.to_owned(),
    })
}

/// Settings → Agents (F033).
#[tauri::command]
#[specta::specta]
pub async fn agents_settings(state: AppState<'_>) -> Result<AgentsView> {
    let mut s = lock(&state);
    s.reload_agents();
    agents_view(&s)
}

/// Turns agents on or off.
#[tauri::command]
#[specta::specta]
pub async fn set_agents_enabled(state: AppState<'_>, enabled: bool) -> Result<AgentsView> {
    let mut s = lock(&state);
    s.reload_agents();
    let mut config = s.agents().clone();
    config.enabled = enabled;
    s.set_agents(config);
    agents_view(&s)
}

/// What agents may do with the vault at `path`: `none`, `read`, `drafts` or `files`.
#[tauri::command]
#[specta::specta]
pub async fn set_agent_vault(
    state: AppState<'_>,
    path: String,
    access: String,
) -> Result<AgentsView> {
    if !["none", "read", "drafts", "files"].contains(&access.as_str()) {
        return Err(agents_err(format!("\"{access}\" isn't an access.")));
    }
    let mut s = lock(&state);
    s.reload_agents();
    let mut config = s.agents().clone();
    match config.vaults.iter_mut().find(|v| v.path == path) {
        Some(_) if access == "none" => config.vaults.retain(|v| v.path != path),
        Some(v) => v.access = access,
        None if access == "none" => {}
        None => config.vaults.push(crate::config::AgentVault {
            path,
            access,
            ..Default::default()
        }),
    }
    s.set_agents(config);
    agents_view(&s)
}

/// Installs (`on`) or removes the `duly` command.
#[tauri::command]
#[specta::specta]
pub async fn install_command(state: AppState<'_>, on: bool) -> Result<AgentsView> {
    let (home, exe) = home_and_exe()?;
    if on {
        crate::agents::install::install_command(&home, &exe).map_err(agents_err)?;
    } else {
        crate::agents::install::remove_command(&home, &exe).map_err(agents_err)?;
    }
    agents_view(&lock(&state))
}

/// Connects (`on`) or disconnects agent `id`: only the app's own entry in its settings file.
#[tauri::command]
#[specta::specta]
pub async fn connect_agent(state: AppState<'_>, id: String, on: bool) -> Result<AgentsView> {
    let (home, exe) = home_and_exe()?;
    crate::agents::install::connect(&home, &exe, &id, on).map_err(agents_err)?;
    agents_view(&lock(&state))
}

/// Adds (`on`) or removes the hook that asks before agent `id` edits vault files (F037).
#[tauri::command]
#[specta::specta]
pub async fn set_agent_guard(state: AppState<'_>, id: String, on: bool) -> Result<AgentsView> {
    let (home, exe) = home_and_exe()?;
    crate::agents::install::set_guard(&home, &exe, &id, on).map_err(agents_err)?;
    agents_view(&lock(&state))
}

/// Settings → Vault → History for the open vault (F034).
#[derive(Debug, Clone, PartialEq, serde::Serialize, specta::Type)]
pub struct HistoryView {
    pub on: bool,
    pub entries: Vec<crate::history::VaultChange>,
    pub remote: Option<String>,
    pub push_after: bool,
    /// Whether git is on this computer, for pushing.
    pub git: bool,
    /// The last push this run, in words.
    pub pushed: Option<String>,
}

fn open_path(s: &Session) -> Result<String> {
    s.current().ok_or_else(|| VaultError::NotFound {
        path: String::new(),
    })
}

fn history_view(s: &Session) -> Result<HistoryView> {
    let path = open_path(s)?;
    let config = s.history_for(&path);
    let kept = crate::wiring::history(&s.config_dir(), std::path::Path::new(&path));
    let entries = if config.is_some() {
        kept.log(30).map_err(agents_err)?
    } else {
        Vec::new()
    };
    Ok(HistoryView {
        on: config.is_some(),
        entries,
        remote: config.as_ref().and_then(|c| c.remote.clone()),
        push_after: config.as_ref().is_some_and(|c| c.push_after),
        git: kept.can_publish(),
        pushed: crate::history::pushed(&path),
    })
}

#[tauri::command]
#[specta::specta]
pub async fn vault_history(state: AppState<'_>) -> Result<HistoryView> {
    history_view(&lock(&state))
}

/// Starts keeping the open vault's history, or stops: `forget` also removes what's recorded.
#[tauri::command]
#[specta::specta]
pub async fn set_vault_history(state: AppState<'_>, on: bool, forget: bool) -> Result<HistoryView> {
    let mut s = lock(&state);
    let path = open_path(&s)?;
    let kept = crate::wiring::history(&s.config_dir(), std::path::Path::new(&path));
    if on {
        crate::history::start(kept.as_ref(), &now()).map_err(agents_err)?;
        let keep = s
            .history_for(&path)
            .unwrap_or(crate::config::HistoryConfig {
                path: path.clone(),
                ..Default::default()
            });
        s.set_history(&path, Some(keep));
    } else {
        s.set_history(&path, None);
        if forget {
            kept.delete().map_err(agents_err)?;
        }
    }
    history_view(&s)
}

/// The repository the history is pushed to (none: not pushed), and whether after each change.
#[tauri::command]
#[specta::specta]
pub async fn set_history_remote(
    state: AppState<'_>,
    remote: Option<String>,
    push_after: bool,
) -> Result<HistoryView> {
    let mut s = lock(&state);
    let path = open_path(&s)?;
    let mut h = s
        .history_for(&path)
        .ok_or_else(|| agents_err("Keep the history first.".into()))?;
    h.remote = remote
        .map(|r| r.trim().to_owned())
        .filter(|r| !r.is_empty());
    h.push_after = push_after && h.remote.is_some();
    s.set_history(&path, Some(h));
    history_view(&s)
}

/// Pushes the open vault's history now.
#[tauri::command]
#[specta::specta]
pub async fn push_history(state: AppState<'_>) -> Result<HistoryView> {
    let (path, kept, remote) = {
        let s = lock(&state);
        let path = open_path(&s)?;
        let remote = s
            .history_for(&path)
            .and_then(|h| h.remote)
            .ok_or_else(|| agents_err("Name a repository to push to first.".into()))?;
        let kept = crate::wiring::history(&s.config_dir(), std::path::Path::new(&path));
        (path, kept, remote)
    };
    crate::history::publish(kept.as_ref(), &path, &remote, &now());
    history_view(&lock(&state))
}

/// The folder PDFs were last exported to on this machine.
#[tauri::command]
#[specta::specta]
pub async fn export_folder(state: AppState<'_>) -> Result<Option<String>> {
    Ok(lock(&state).export_folder())
}

/// Writes the invoice's PDF into `folder`; a file there is replaced only with `replace`.
#[tauri::command]
#[specta::specta]
pub async fn export_invoice_pdf(
    state: AppState<'_>,
    path: String,
    folder: String,
    replace: bool,
) -> Result<crate::pdf::invoice::Exported> {
    let mut session = lock(&state);
    let vault_dir = std::path::PathBuf::from(session.current_path().unwrap_or_default());
    let done = crate::pdf::invoice::export(
        &session.records()?,
        &vault_dir,
        &path,
        std::path::Path::new(&folder),
        replace,
        today(),
    )?;
    session.set_export_folder(&folder);
    Ok(done)
}

/// Shows the PDF saved when the invoice was sent in Finder (or the system's file manager).
#[tauri::command]
#[specta::specta]
pub async fn reveal_invoice_pdf(state: AppState<'_>, path: String) -> Result<()> {
    let session = lock(&state);
    let file = invoices::load(&session.records()?, &path, today())?;
    let Some(saved) = crate::pdf::invoice::saved_at(&file.invoice) else {
        return Err(VaultError::Invalid {
            path: path.clone(),
            message: "This invoice's PDF wasn't saved when it was sent; use Export PDF.".into(),
        });
    };
    let root = session.current_path().unwrap_or_default();
    let full = std::path::Path::new(root).join(saved);
    tauri_plugin_opener::reveal_item_in_dir(&full).map_err(|e| VaultError::Io {
        path: full.display().to_string(),
        message: e.to_string(),
    })
}

#[tauri::command]
#[specta::specta]
pub async fn reveal_invoice(state: AppState<'_>, path: String) -> Result<()> {
    reveal(&state, &crate::vault::VaultPath::new(&path)?)
}

/// Whether an agent drives the app in the background (debug builds only; never in a release).
fn agent_background() -> bool {
    #[cfg(debug_assertions)]
    return crate::drive::background();
    #[cfg(not(debug_assertions))]
    false
}

fn today() -> chrono::NaiveDate {
    crate::clock::today()
}

/// A poisoned lock only means an earlier command panicked; the session data is still usable.
fn lock<'a>(state: &'a AppState<'_>) -> MutexGuard<'a, Session> {
    state.lock().unwrap_or_else(|e| e.into_inner())
}

pub use crate::clock::{now, stamp};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ping_echoes_message() {
        assert_eq!(ping("hi".into()), "pong: hi");
    }
}

// Email accounts (F011, decision 0025). Passwords only pass through to the keychain.

#[tauri::command]
#[specta::specta]
pub async fn email_accounts(state: AppState<'_>) -> Result<crate::email::accounts::AccountsState> {
    let secrets = crate::wiring::secrets();
    crate::email::accounts::load(&lock(&state).records()?, secrets.as_ref())
}

#[tauri::command]
#[specta::specta]
pub fn email_presets() -> Vec<crate::email::accounts::Preset> {
    crate::email::accounts::presets()
}

/// Adds (`old` none) or changes an account. `password`: a new one, else the saved one stays.
#[tauri::command]
#[specta::specta]
pub async fn save_email_account(
    state: AppState<'_>,
    old: Option<String>,
    account: crate::model::EmailAccount,
    password: Option<String>,
    base: String,
) -> Result<crate::email::accounts::AccountChange> {
    let secrets = crate::wiring::secrets();
    crate::email::accounts::save(
        &lock(&state).records()?,
        secrets.as_ref(),
        old.as_deref(),
        account,
        password.as_deref(),
        &base,
    )
}

#[tauri::command]
#[specta::specta]
pub async fn delete_email_account(
    state: AppState<'_>,
    id: String,
    base: String,
) -> Result<crate::email::accounts::AccountChange> {
    let secrets = crate::wiring::secrets();
    crate::email::accounts::delete(&lock(&state).records()?, secrets.as_ref(), &id, &base)
}

/// Set to stop a sign-in that is waiting for the browser.
static SIGN_IN_CANCEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Signs in with Google or Microsoft in the browser (#6) and keeps what lets Duly send in the
/// keychain: the address signed in as. `client_id`: the account's own, else Duly's; its
/// `client_secret` (Google's) goes to the keychain first. Waits up to five minutes.
#[tauri::command]
#[specta::specta]
pub async fn sign_in_email(
    provider: String,
    client_id: Option<String>,
    client_secret: Option<String>,
    hint: Option<String>,
) -> Result<String> {
    SIGN_IN_CANCEL.store(false, std::sync::atomic::Ordering::SeqCst);
    tauri::async_runtime::spawn_blocking(move || {
        let secrets = crate::wiring::secrets();
        let own = client_id
            .map(|c| c.trim().to_owned())
            .filter(|c| !c.is_empty());
        if let (Some(id), Some(secret)) = (
            own.as_deref(),
            client_secret
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty()),
        ) {
            secrets.set(&crate::email::secrets::client_secret_key(id), secret)?;
        }
        let provider = duly_adapters::oauth::provider(&provider)?;
        let open = |url: &str| {
            tauri_plugin_opener::open_url(url, None::<&str>).map_err(|e| VaultError::Io {
                path: url.to_owned(),
                message: format!("Couldn't open the browser: {e}"),
            })
        };
        duly_adapters::oauth::sign_in(
            &provider,
            own.as_deref(),
            hint.as_deref(),
            secrets.as_ref(),
            &open,
            &SIGN_IN_CANCEL,
        )
        .map(|done| done.email)
    })
    .await
    .map_err(|e| crate::email::fail(e.to_string()))?
}

/// Stops a sign-in waiting for the browser.
#[tauri::command]
#[specta::specta]
pub fn cancel_email_sign_in() {
    SIGN_IN_CANCEL.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Sends a test email to the account's own address. The vault isn't held while it goes.
#[tauri::command]
#[specta::specta]
pub async fn send_test_email(state: AppState<'_>, id: String) -> Result<()> {
    let account = crate::email::accounts::find(&lock(&state).records()?, &id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let email = crate::email::accounts::test_email(&account);
        let sent = crate::email::deliver(crate::wiring::mailer().as_ref(), &account, &email)?;
        // The setting can be tried here: a copy that didn't save is this test's answer (MAIL-18).
        match sent.copy_problem {
            Some(problem) => Err(crate::email::fail(problem)),
            None => Ok(()),
        }
    })
    .await
    .map_err(|e| crate::email::fail(e.to_string()))?
}

/// The email for the invoice as it is in the editor, filled in from its template.
#[tauri::command]
#[specta::specta]
pub async fn invoice_email(
    state: AppState<'_>,
    invoice: Invoice,
) -> Result<crate::email::invoice::InvoiceEmail> {
    let secrets = crate::wiring::secrets();
    crate::email::invoice::compose(
        &lock(&state).records()?,
        secrets.as_ref(),
        &invoice,
        today(),
    )
}

/// The email's HTML with its images, for the preview.
#[tauri::command]
#[specta::specta]
pub async fn invoice_email_preview(
    state: AppState<'_>,
    invoice: Invoice,
    body: String,
) -> Result<String> {
    crate::email::invoice::preview(&lock(&state).records()?, &invoice, &body)
}

/// The email templates for Settings: the app's three, then the vault's own (F044).
#[tauri::command]
#[specta::specta]
pub async fn email_templates(
    state: AppState<'_>,
) -> Result<Vec<crate::email::templates::EmailTemplate>> {
    crate::email::templates::list(&lock(&state).records()?)
}

/// Writes an email template's subject and message.
#[tauri::command]
#[specta::specta]
pub async fn save_email_template(
    state: AppState<'_>,
    name: String,
    subject: String,
    body: String,
) -> Result<()> {
    crate::email::templates::save(&lock(&state).records()?, &name, &subject, &body)
}

/// A new email template, a copy of the invoice email; returns its file name.
#[tauri::command]
#[specta::specta]
pub async fn create_email_template(state: AppState<'_>, name: String) -> Result<String> {
    crate::email::templates::create(&lock(&state).records()?, &name)
}

/// Puts a built-in template back to the app's, or deletes one of the vault's own.
#[tauri::command]
#[specta::specta]
pub async fn remove_email_template(state: AppState<'_>, name: String) -> Result<()> {
    crate::email::templates::remove(&lock(&state).records()?, &name)
}

/// The template as edited, filled in from an invoice (or examples) and built as the email.
#[tauri::command]
#[specta::specta]
pub async fn email_template_preview(
    state: AppState<'_>,
    draft: crate::email::templates::TemplateDraft,
    invoice: Option<String>,
) -> Result<crate::email::templates::TemplatePreview> {
    let secrets = crate::wiring::secrets();
    crate::email::templates::preview(
        &lock(&state).records()?,
        secrets.as_ref(),
        &draft,
        invoice.as_deref(),
        today(),
    )
}

/// The placeholders a field can offer: the built-in ones and the vault's custom fields.
#[tauri::command]
#[specta::specta]
pub async fn placeholders(
    state: AppState<'_>,
) -> Result<Vec<crate::placeholders::available::Placeholder>> {
    crate::placeholders::available::available(&lock(&state).records()?)
}

/// Sends the invoice by email (decision 0025): number → PDF saved → email → marked sent.
/// `expected`: the number the email was written with. The vault isn't held while the email goes.
#[tauri::command]
#[specta::specta]
pub async fn send_invoice_email(
    state: AppState<'_>,
    path: String,
    base: String,
    first: Option<FirstNumber>,
    expected: Option<String>,
    message: crate::email::invoice::EmailMessage,
) -> Result<IssueResult> {
    use crate::email::send::{self, Prepared};
    let ready = {
        let session = lock(&state);
        let vault = session.records()?;
        let dir = std::path::PathBuf::from(session.current_path().unwrap_or_default());
        let secrets = crate::wiring::secrets();
        match send::prepare(
            &vault,
            &dir,
            secrets.as_ref(),
            &path,
            &base,
            first.as_ref(),
            expected.as_deref(),
            &message,
            &now(),
            today(),
        )? {
            Prepared::Go(ready) => ready,
            Prepared::Stop(stop) => return Ok(stop),
        }
    };
    let (account, email) = (ready.account.clone(), ready.email.clone());
    let sent = tauri::async_runtime::spawn_blocking(move || {
        crate::email::deliver(crate::wiring::mailer().as_ref(), &account, &email)
    })
    .await
    .map_err(|e| crate::email::fail(e.to_string()))?;
    let session = lock(&state);
    let vault = session.records()?;
    match sent {
        Ok(d) => send::record(&vault, &ready, &d.id, &now(), today())
            .map(|r| send::with_copy(r, d.copy_problem)),
        Err(e) => send::not_sent(
            &vault,
            &ready.path,
            today(),
            format!("It has its number and its PDF is saved, but the email didn't go: {e}"),
        ),
    }
}

/// The reminder for the sent invoice at `path`, filled in from `reminder-1` or `reminder-2` (F016).
#[tauri::command]
#[specta::specta]
pub async fn reminder_email(
    state: AppState<'_>,
    path: String,
) -> Result<crate::email::invoice::InvoiceEmail> {
    let vault = lock(&state).records()?;
    let inv = vault
        .load::<Invoice>(&crate::vault::VaultPath::new(&path)?)?
        .ok_or_else(|| VaultError::NotFound { path: path.clone() })?;
    let secrets = crate::wiring::secrets();
    crate::email::reminder::compose(&vault, secrets.as_ref(), &inv, today())
}

/// Sends the reminder with the invoice's PDF and adds it to the history. The vault isn't held while
/// the email goes.
#[tauri::command]
#[specta::specta]
pub async fn send_reminder(
    state: AppState<'_>,
    path: String,
    message: crate::email::invoice::EmailMessage,
) -> Result<crate::email::reminder::ReminderSent> {
    use crate::email::reminder;
    let ready = {
        let vault = lock(&state).records()?;
        let secrets = crate::wiring::secrets();
        reminder::prepare(&vault, secrets.as_ref(), &path, &message, today())?
    };
    let (account, email) = (ready.account.clone(), ready.email.clone());
    let sent = tauri::async_runtime::spawn_blocking(move || {
        crate::email::deliver(crate::wiring::mailer().as_ref(), &account, &email)
    })
    .await
    .map_err(|e| crate::email::fail(e.to_string()))??;
    let vault = lock(&state).records()?;
    reminder::record(&vault, &path, &ready.email, &sent.id, &now())?;
    Ok(reminder::ReminderSent {
        file: invoices::load(&vault, &path, today())?,
        copy_problem: sent.copy_problem,
    })
}

/// A reminder sent another way: `prepare` opens the mail app with it first. Kept in the history.
#[tauri::command]
#[specta::specta]
pub async fn remind_by_hand(
    state: AppState<'_>,
    path: String,
    message: crate::email::invoice::EmailMessage,
    prepare: bool,
) -> Result<InvoiceFile> {
    let vault = lock(&state).records()?;
    let how = if prepare {
        // An agent's run never opens other apps.
        if !agent_background() {
            let mailto = crate::email::send::mailto(&message);
            tauri_plugin_opener::open_url(mailto, None::<&str>).map_err(|e| VaultError::Io {
                path: "mailto".into(),
                message: e.to_string(),
            })?;
        }
        "Prepared in the mail app"
    } else {
        "Sent by hand"
    };
    crate::email::reminder::record_by_hand(&vault, &path, how, &now())?;
    invoices::load(&vault, &path, today())
}

/// "Prepare email" (no account): numbers the invoice, saves its PDF, shows it in the file manager
/// and opens the mail app with the message. Marking it sent stays with the user.
#[tauri::command]
#[specta::specta]
pub async fn prepare_invoice_email(
    state: AppState<'_>,
    path: String,
    base: String,
    first: Option<FirstNumber>,
    expected: Option<String>,
    message: crate::email::invoice::EmailMessage,
) -> Result<IssueResult> {
    let session = lock(&state);
    let vault = session.records()?;
    let dir = std::path::PathBuf::from(session.current_path().unwrap_or_default());
    let r = crate::email::send::by_hand(
        &vault,
        &dir,
        &path,
        &base,
        first.as_ref(),
        expected.as_deref(),
        &message,
        &now(),
        today(),
    )?;
    // An agent's run never opens other apps.
    if let IssueResult::Prepared { pdf, mailto, .. } = &r
        && !agent_background()
    {
        let _ = tauri_plugin_opener::reveal_item_in_dir(dir.join(pdf));
        tauri_plugin_opener::open_url(mailto, None::<&str>).map_err(|e| VaultError::Io {
            path: "mailto".into(),
            message: e.to_string(),
        })?;
    }
    Ok(r)
}

/// The dashboard (F014): what to bill and send, who owes what, the year in numbers.
#[tauri::command]
#[specta::specta]
pub async fn dashboard(state: AppState<'_>) -> Result<crate::dashboard::Dashboard> {
    crate::dashboard::build(&lock(&state).records()?, today())
}

/// The periods Reports offers by name, worked out from today (F018).
#[tauri::command]
#[specta::specta]
pub async fn report_periods() -> Result<Vec<reports::NamedPeriod>> {
    Ok(reports::periods(today()))
}

/// Billed and received in the filter's period, by month and client (F018).
#[tauri::command]
#[specta::specta]
pub async fn report_income(
    state: AppState<'_>,
    filter: reports::ReportFilter,
) -> Result<reports::Income> {
    reports::income(&lock(&state).records()?, &filter, today())
}

/// What each client owes today, by how late (F018).
#[tauri::command]
#[specta::specta]
pub async fn report_unpaid(
    state: AppState<'_>,
    filter: reports::ReportFilter,
) -> Result<reports::Unpaid> {
    reports::unpaid(&lock(&state).records()?, &filter, today())
}

/// Tax on what was supplied in the period, per company and rate (F018).
#[tauri::command]
#[specta::specta]
pub async fn report_tax(
    state: AppState<'_>,
    filter: reports::ReportFilter,
) -> Result<reports::TaxReport> {
    reports::tax(&lock(&state).records()?, &filter, today())
}

/// A report as CSV in `folder` (F018). Returns the file's path.
#[tauri::command]
#[specta::specta]
pub async fn export_report_csv(
    state: AppState<'_>,
    kind: reports::ReportKind,
    filter: reports::ReportFilter,
    folder: String,
) -> Result<String> {
    let csv = reports::csv(&lock(&state).records()?, kind, &filter, today())?;
    let name = match kind {
        reports::ReportKind::Income => "income",
        reports::ReportKind::Unpaid => "unpaid",
        reports::ReportKind::Tax => "tax",
    };
    let stem = match kind {
        reports::ReportKind::Unpaid => format!("{name} {}", today().format("%Y-%m-%d")),
        _ => format!("{name} {} to {}", filter.from, filter.to),
    };
    save_new(&folder, &stem, &csv)
}

/// Writes `text` as `<stem>.csv` in `folder`, numbering the name when one is there.
fn save_new(folder: &str, stem: &str, text: &str) -> Result<String> {
    save_new_file(folder, stem, "csv", text.as_bytes())
}

/// `bytes` as `<stem>.<ext>` in `folder`, or `<stem> (2).<ext>` and on when that exists.
fn save_new_file(folder: &str, stem: &str, ext: &str, bytes: &[u8]) -> Result<String> {
    let dir = std::path::Path::new(folder);
    let mut target = dir.join(format!("{stem}.{ext}"));
    let mut n = 2;
    while target.exists() {
        target = dir.join(format!("{stem} ({n}).{ext}"));
        n += 1;
    }
    crate::vault::atomic_write(&target, bytes).map_err(|e| VaultError::Io {
        path: target.display().to_string(),
        message: e.to_string(),
    })?;
    Ok(target.display().to_string())
}

/// Every schedule, with the periods it has to bill today (F013).
#[tauri::command]
#[specta::specta]
pub async fn list_schedules(state: AppState<'_>) -> Result<Vec<schedules::ScheduleCard>> {
    schedules::list(&lock(&state).records()?, today())
}

#[tauri::command]
#[specta::specta]
pub async fn read_schedule(state: AppState<'_>, slug: String) -> Result<schedules::ScheduleFile> {
    schedules::load(&lock(&state).records()?, &slug)
}

/// Saves a schedule read at `base`; a new one when `slug` is empty.
#[tauri::command]
#[specta::specta]
pub async fn save_schedule(
    state: AppState<'_>,
    slug: String,
    schedule: crate::model::Schedule,
    base: String,
) -> Result<schedules::ScheduleSave> {
    let v = lock(&state).records()?;
    if slug.is_empty() {
        schedules::create(&v, schedule)
    } else {
        schedules::save(&v, &slug, schedule, &base)
    }
}

#[tauri::command]
#[specta::specta]
pub async fn delete_schedule(state: AppState<'_>, slug: String) -> Result<()> {
    schedules::delete(&lock(&state).records()?, &slug)
}

/// The periods of a schedule starting between two days (billing a range by hand).
#[tauri::command]
#[specta::specta]
pub async fn schedule_periods(
    state: AppState<'_>,
    slug: String,
    from: String,
    to: String,
) -> Result<Vec<schedules::PeriodView>> {
    schedules::between(&lock(&state).records()?, &slug, &from, &to)
}

/// Makes drafts for the periods starting on `starts` (none: a template's one draft).
/// Returns the drafts' paths. Nothing is sent.
#[tauri::command]
#[specta::specta]
pub async fn generate_invoices(
    state: AppState<'_>,
    slug: String,
    starts: Vec<String>,
    quantities: std::collections::HashMap<String, Vec<Option<f64>>>,
) -> Result<Vec<String>> {
    schedules::generate(
        &lock(&state).records()?,
        &slug,
        &starts,
        &quantities,
        &now(),
        today(),
    )
}

/// The email for several drafts of one client, to edit before sending them together.
#[tauri::command]
#[specta::specta]
pub async fn batch_email(
    state: AppState<'_>,
    paths: Vec<String>,
) -> Result<crate::email::invoice::InvoiceEmail> {
    let secrets = crate::wiring::secrets();
    crate::email::batch::compose_together(
        &lock(&state).records()?,
        secrets.as_ref(),
        &paths,
        today(),
    )
}

/// The mail server of `account`, for the batch sends.
fn smtp_send(
    account: &crate::model::EmailAccount,
    email: &crate::email::outgoing::Outgoing,
) -> std::result::Result<crate::email::Delivered, String> {
    crate::email::deliver(crate::wiring::mailer().as_ref(), account, email)
        .map_err(|e| e.to_string())
}

/// Sends several drafts of one client in one email: each numbered (in the order of their
/// periods), its PDF saved and attached, then all marked sent. Runs off the UI thread; the vault
/// isn't held while the email goes (numbers have their own lock).
#[tauri::command]
#[specta::specta]
pub async fn send_together(
    state: AppState<'_>,
    paths: Vec<String>,
    message: crate::email::invoice::EmailMessage,
) -> Result<Vec<crate::email::batch::SentOne>> {
    let (vault, dir) = {
        let session = lock(&state);
        (
            session.records()?,
            std::path::PathBuf::from(session.current_path().unwrap_or_default()),
        )
    };
    let (now, today) = (now(), today());
    tauri::async_runtime::spawn_blocking(move || {
        let secrets = crate::wiring::secrets();
        crate::email::batch::send_together(
            &vault,
            &dir,
            secrets.as_ref(),
            &paths,
            &message,
            &smtp_send,
            &now,
            today,
        )
    })
    .await
    .map_err(|e| crate::email::fail(e.to_string()))?
}

/// Sends several drafts, one email each from their template, in the order of their periods.
/// Goes on after one that can't go; each row says how it went.
#[tauri::command]
#[specta::specta]
pub async fn send_each(
    state: AppState<'_>,
    paths: Vec<String>,
) -> Result<Vec<crate::email::batch::SentOne>> {
    let (vault, dir) = {
        let session = lock(&state);
        (
            session.records()?,
            std::path::PathBuf::from(session.current_path().unwrap_or_default()),
        )
    };
    let (now, today) = (now(), today());
    tauri::async_runtime::spawn_blocking(move || {
        let secrets = crate::wiring::secrets();
        crate::email::batch::send_each(
            &vault,
            &dir,
            secrets.as_ref(),
            &paths,
            &smtp_send,
            &now,
            today,
        )
    })
    .await
    .map_err(|e| crate::email::fail(e.to_string()))?
}
