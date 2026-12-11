# F005 Companies

## Goal
I can add, edit and delete the companies I invoice from: details, IDs, logo, signature, bank
accounts by currency, invoice number format and my own fields, saved as readable files in the vault.

## Approach
Rust owns the model and every file operation: commands to list, load (with a revision = hash of
the file text), save against that revision (conflict → ask), create, make default, delete (checks
references, trashes the folder) and import an image. Svelte keeps the draft and the form.
Not: writing from the UI with the fs plugin (only `vault/file.rs` writes; loses the merge); a
generic schema-driven record editor (wait for F006 to show what clients share).

## Scope
- Model `Identity` (+ numbering, payment account, labeled value, custom field), every struct with
  `extra`; fixture `v1-sample` round-trips unchanged.
- `src-tauri/src/identities.rs`: list (unreadable files as problems), slug from name (unique, never
  renamed), create on first save, save with revision check, default in `vault.toml`, delete with
  reference check (clients' `identity`, `invoices/<slug>/`), image import (PNG/JPG/SVG, binary
  write via the store, old file to trash).
- Data: ISO country and currency code lists (names via `Intl.DisplayNames`), ID label suggestions
  per country group (Serbia, EU, other) in one file.
- UI: Companies list (cards, Default badge, can't-be-read cards, empty state), company form with
  sections Details · IDs · Logo and signature · Bank accounts · Invoice numbers · More fields;
  Save in the top bar, ⌘S, unsaved dot, discard prompt; delete and conflict dialogs.
- `$lib/ui`: Textarea, Combobox (searchable), Checkbox as needed (`add-ui-component`).

## Out of scope
- Next-number preview (F008/F009), the company's email account and terms (email/invoicing features),
  per-client numbering in the UI (F006), live file watching (F030), pinning accounts on clients.
- Delete checking schedules that name the company (schedules feature adds it), and the unsaved-changes
  prompt on closing the window or switching vault (F030 with the watcher).

## Scenarios
COMP-01 … COMP-20 in `docs/product/behaviour/companies.md`.

## Acceptance
- [x] Every COMP scenario `auto` (Rust or vitest): 20/20, test-rules ok.
- [x] Create and edit a company in the running app; the file matches `docs/vault-format/identity.md` (2026-12-07, dev driver; edit + revert left the file byte-identical).
- [x] Hand-written comments and unknown keys in `identity.toml` survive a save (identity + identities tests).
- [x] Companies screen and form checked in light and dark.
- [x] `scripts/agent/check.sh` passes.

## Review focus
- A path that writes an unreadable or newer-format file, or writes before Save.
- Slug collisions, non-ASCII names (`Računi Đorđević`), empty names after trimming.
- Image import: huge files, wrong extension for the content, a source inside the vault already.
- Revision check races: two saves from this app, save right after an external change.
- Deleting the default or the only company; references in hand-edited client files.

## Plan
- [x] 1. Model `Identity` + round-trip tests on the fixture and a hand-edited copy (cargo test identity → 5 ok).
- [x] 2. `identities.rs`: list, slug, create, save with revision, default (COMP-02…07, 19, 20) (cargo test → 128 ok).
- [x] 3. Delete with references, image import with binary store write (COMP-10, 11, 17, 18) (same run).
- [x] 4. Commands + bindings (`$lib/api` re-exports them; pnpm check ok).
- [x] 5. `$lib/ui` Textarea, Checkbox, Combobox; data files (countries, currencies, ID labels) (vitest → ok).
- [x] 6. Companies list + empty state + dialogs, vitest (COMP-01, 06, 07, 17, 18, 19).
- [x] 7. Company form sections, unsaved/⌘S/discard, vitest (COMP-08, 09, 12…16, 20) (check.sh → 128 Rust, 66 UI ok).
- [x] 8. Verify in the running app, docs, review, wrap.

## Docs to update
- `docs/vault-format/identity.md` (signature/logo copy rule, account order = default, custom placements),
  `docs/architecture/storage.md` (binary writes, revisions), glossary (default company).
