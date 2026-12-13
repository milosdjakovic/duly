# Rust rules (src-tauri/ and crates/)

Edition 2024, one Cargo workspace (root `Cargo.toml`). All logic and I/O live in Rust. Module map:
`docs/architecture/overview.md`. Run cargo from the repo root, with `--workspace`.

## Where code goes
- `crates/core`: the core; every domain module. No Tauri (checked by `boundary_tests.rs`), so a server
  and a standalone command can reuse it (`docs/architecture/platforms.md`).
- `crates/core` reaches the outside only through its ports (`src/ports/`: vault files, history, mail,
  passwords, changes, settings); it never uses `git2`, `lettre`, `keyring` or `notify`
  (`boundary_tests.rs`). A new outside dependency gets a port first
  (`docs/architecture/ports-and-adapters.md`).
- `crates/adapters`: the adapters (git history, SMTP, the keychain, file watching), with tests that
  run them for real. No business rules: what to record or send, and when, stays in the core.
- `crates/cli`: the `duly` command and MCP server (`agents`). No Tauri either.
- `src-tauri`: the desktop shell only (Tauri 2): `lib.rs`, `main.rs`, `commands.rs`, `events.rs`,
  `window.rs`, `menu.rs`, `drive.rs`, `wiring.rs` (its adapters, built in one place). It passes what
  the core needs in (time, paths, window state).
- Test helpers other crates need go in `crates/core/src/testing.rs` (feature `test-support`).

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
