# Rust rules (src-tauri/)

Tauri 2, edition 2024. All logic and I/O live here. Module map: `docs/architecture/overview.md`.

## The core stays free of Tauri
Only the desktop shell (`lib.rs`, `main.rs`, `commands.rs`, `events.rs`, `window.rs`, `menu.rs`, `drive.rs`)
may use Tauri. Every other module is the core, which a server will reuse later
(`docs/architecture/platforms.md`, checked by `boundary_tests.rs`). The shell passes what the core needs in.

## Commands
- `src/commands.rs` (later a folder): thin handlers with `#[tauri::command] #[specta::specta]`.
  Validate input, call a domain module, map errors. No logic of their own.
- Register every command in `specta_builder()` in `lib.rs`. Bindings are written to
  `src/lib/api/bindings.ts` by `cargo test` and at debug startup; commit the regenerated file.
- Return types must derive `serde::Serialize` + `specta::Type`; errors are a serializable enum, never a bare String in new code.

## Data
- Vault I/O only through `VaultStore` (F003). Never `std::fs::write` a vault file directly.
- Every vault struct (record, nested table, list item) has a flattened `extra: Extra` for unknown keys.
- Atomic writes, unknown keys preserved, `format_version` + migration for format changes
  (the `add-vault-entity` skill).
- Money: integer minor units (`i64`) plus currency. Dates: `chrono::NaiveDate`. No floats for amounts.
- Secrets: `keyring` only, never written to disk.

## Quality
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, `cargo test` must pass (`scripts/agent/check.sh`).
- Tests: `docs/architecture/testing.md`. Unit tests next to the code; vault tests use copies of
  `fixtures/vaults/` in a temp dir; pass the clock and paths in, never read the real time in logic.
- No `unwrap()`/`expect()` outside tests (clippy denies them; startup code has an explicit `#[allow]`).
- Versions of `tauri-specta`, `specta` and `specta-typescript` are pinned exactly (release candidates): upgrade them together.
