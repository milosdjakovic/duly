# F003 Vault core: VaultStore + FileVault

## Goal
One safe way to read and write vault files, used by every later feature. A crash, a sync service or
a hand edit must never lose the user's data.

## Scope
- `VaultStore` trait (text by vault-relative path: read, write, list, trash) and `FileVault`.
  Format logic sits above the trait (`Vault`), so a later backend (F027) stores the same TOML text.
- Atomic write: `<name>.tmp` in the same folder, fsync, rename over the original, fsync the folder.
  Leftover `.tmp` files are ignored when listing.
- Typed records (`Record` trait: kind + path). Save = merge into the existing document with
  `toml_edit`: unknown keys, comments and key order are kept; keys Duly knows and cleared are removed.
  Nothing is written if the merged text equals the file.
- `format_version`: missing means 1. Older files migrate in memory on read (migration registry,
  empty for v1). Newer than the app: error, file untouched.
- Slugs validated (`a-z0-9-`), so paths can't escape the vault.
- Trash: deleting moves the file to `.duly/trash/<date-time>/<path>`.
- First record type: `VaultSettings` (`vault.toml`), as documented in `docs/vault-format/README.md`.
- `fixtures/vaults/v1-sample/` with fictional data (vault.toml, a client, an identity, an invoice as raw TOML).
- `VaultError`: serializable enum for future commands.

## Out of scope
Commands and UI (F004), other record types (F005+), watcher and conflict copies (F017),
binary files such as logos (F005).

## Acceptance
- [x] `cargo test vault` passes.
- [x] Rewriting a file with an unknown key (top level, nested table, list item) keeps it, and keeps comments; it stays with its item through rename + add in one save.
- [x] A failure between writing the temp file and the rename leaves the old file intact (fault injection test).
- [x] Clearing an optional known field removes its key.
- [x] Saving an unchanged record doesn't touch the file (also a v1 file without `format_version`).
- [x] A file with a higher `format_version` is refused and left untouched.
- [x] Invalid slugs (`../x`, `A b`) are rejected.
- [x] Every file in `fixtures/vaults/v1-sample` parses; `vault.toml` loads as `VaultSettings` and round-trips byte-identical.
- [x] `scripts/agent/check.sh` passes.

## Scenarios
VAULT-01 … VAULT-09 (`docs/product/behaviour/vault.md`), all `auto`.

## Docs to update
`docs/architecture/storage.md` (API and merge rules), `docs/vault-format/README.md` (status, missing
`format_version`, array merge rule), `docs/architecture/overview.md` if the module map changes.
