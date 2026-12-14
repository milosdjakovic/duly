# Architecture overview

Status: companies, clients, services, tax, blocks and invoices are in (F003 to F009). PDFs are in (F010), email too (F011), payments (F012, part one). Periods and schedules are still empty modules.
Update this file as code lands.

## Split
Why it's shaped like this, and where it's going (server, web, mobile): `platforms.md`.
- **Rust** owns all logic and I/O: vault read/write, validation, migrations, numbering, periods
  and schedules, placeholders, PDF rendering, email, keychain, file watching. A Cargo workspace:
  - `crates/core` (`duly-core`): all of it, with no Tauri, reaching the outside only through its
    ports (`ports/`, decision 0032); `testing` (feature `test-support`) lends the sample vault and a
    recording mailer to other crates' tests;
  - `crates/adapters` (`duly-adapters`): the ports' implementations: git history, SMTP, the
    keychain, file watching (`ports-and-adapters.md`);
  - `crates/cli` (`duly-cli`): the `duly` command and MCP server (`agents`);
  - `src-tauri`: the desktop shell (window, menu, commands, events, `wiring.rs` for its adapters),
    whose binary also answers `duly …`.
  The build folder stays `src-tauri/target` (`.cargo/config.toml`).
- **Svelte (`src/`)** owns presentation only. It calls Rust through typed Tauri commands and
  never touches the file system, network or keychain directly.

## Rust modules (`crates/core/src/` unless marked)
| Module | Responsibility |
|---|---|
| `ports/` | The core's interfaces to the outside: `VaultStore`, `History`, `Mailer`, `Secrets`, `Changes`, `Settings` (`ports-and-adapters.md`) |
| `watch.rs` (adapters), `events.rs` (shell) | Watching the open vault (batched changes, reachability); events to the UI; quit held while unsaved |
| `vault/` | `Vault` over the `VaultStore` port, `FileVault`, atomic writes, unknown-key preservation, migrations |
| `model/` | Identity, Client, Service, Schedule, Invoice, Line, Payment, CustomField, Money, Period |
| `numbering` | Invoice numbers (decision 0022): series = company + client prefix + issue year; next = highest in the vault + 1; the first number of a series asks where it starts and how it reads; prefix and order checks. Pure: the numbered invoices are passed in |
| `periods/` | Cadence math, period lists, catch-up calculation, due-date terms |
| `placeholders/` | `{{…}}` engine shared by descriptions, emails, file names, numbers |
| `pdf` | Typst world and bundled fonts (`pdf.rs`), template data (`pdf/data.rs`), the default template (`pdf/default.typ`), an invoice's PDF from the vault: template choice, output path, save on send, export (`pdf/invoice.rs`) |
| `agents` (`crates/cli`) | the `duly` command and MCP server for AI agents (F033): the gate on the app config (`mod.rs`), tools (`tools.rs`; importing past invoices with `import-guide.md`, F045, decision 0030), each writing call one history commit (`commit_step`), stdio MCP (`mcp.rs`), command line (`cli.rs`), installing the command and connecting agents, with their guard hooks (`install.rs`), the hook that asks before an agent edits vault files (`guard.rs`, F037) |
| `history` | vault history (F034): messages in words, what the app wrote vs. changes outside it, when to record and push (`after_change`), over the `History` port; the git adapter (a bare repository per vault in the config folder, push with the user's git) is `crates/adapters/src/git.rs` |
| `reports` | Reports (F018): income by month and client, unpaid by age (today), tax per company and rate by date of supply, and each as CSV; the same counting rules as `dashboard`. Read only |
| `export`, `conflicts` | CSV, PDFs, backup and restore; sync conflict copies and duplicate numbers (F017) |
| `email/` | SMTP via lettre, keychain via keyring, email templates (Markdown → HTML + text) |
| `identities` | The user's companies: list, create, save against a revision, default, delete, images |
| `clients` | Clients: list, create, save against a revision, delete (refused while invoices name them), defaults for the form |
| `services` | The price list in `services.toml`: list, save one service and its client prices against the file's revision, delete (refused while schedules bill it), defaults for an invoice line |
| `tax` | Tax codes in `tax.toml`: load, save, warnings, which code a line gets (decision 0020), where a code is used, presets per country |
| `blocks` | Blocks in `blocks/`: list, save against the file's revision, delete (refused while a client or schedule names it), presets; which blocks a new invoice gets (`chosen`); country groups in `vault.toml`; the format-2 open step for v1 note groups |
| `invoices` | Invoices (decision 0023): list, new draft, load with what it computes (lines, tax summary, totals, due date, account, the number it would get), save against a revision, delete a draft, send (numbers a draft, writes its snapshot, moves it to `invoices/<company>/<year>/`, marks it sent and locks it), lines from services. `invoices/compute.rs` does the pure money and tax math in minor units |
| `records` | Helpers shared by record modules: file names from names, placeholder keys, revisions |
| `config/` | Per-machine app config (current vault, recent vaults) |
| `commands` (shell) | Thin Tauri command handlers; no logic of their own |

## UI layout (`src/`)
```
src/lib/styles/tokens.css    design tokens
src/lib/ui/                   our components (only public UI API); vendor/ = shadcn-svelte output
src/lib/components/           app components built from $lib/ui (ClientPicker, MoneyInput, LineItemsTable…)
src/lib/api/                  index.ts re-exports generated bindings.ts (commands.*)
src/routes/                   screens
```

## Data flow
UI → `lib/api` → Tauri command → domain logic → `VaultStore` → files.
File watcher → event → UI refreshes (changes made by sync or by hand).

## Types across the boundary
Rust types are the source of truth. `tauri-specta` generates `src/lib/api/bindings.ts` from the
commands registered in `specta_builder()` (`lib.rs`), on `cargo test` and at debug startup.
Never written by hand. Crate versions are pinned exactly (release candidates).

## Window
- macOS: overlay title bar (no visible bar) plus an empty unified `NSToolbar` attached at startup
  (`src-tauri/src/window.rs`). macOS then lays out corners and traffic lights like Safari. Don't set
  `trafficLightPosition`; it fights this layout. `src/routes/+layout.svelte` provides a
  52 px draggable header (unified toolbar height) with room for the traffic lights. Windows/Linux: native title bar for now.

## Appearance
- Light/dark follows the system via the native window theme (`src/lib/api/theme.ts`), applied as the
  `.dark` class on `<html>`. The web view's `prefers-color-scheme` is only a first guess (`app.html`).
- Window controls are the native macOS ones; never restyle or resize them.

## Tooling
- `pnpm tauri dev`: run the app. `./init.sh`: install + build + checks. `scripts/agent/check.sh`: all checks.
- UI: svelte-check, ESLint (flat config, vendor-import rule), Prettier (tabs, width 100), Vitest + jsdom.
- Rust: rustfmt, clippy with `-D warnings`, cargo test.
