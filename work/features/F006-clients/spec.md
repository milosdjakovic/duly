# F006 Clients

## Goal
I can add, find, edit and delete the clients I invoice: details, IDs, who gets the invoice email,
currency, which company bills them, terms, own invoice numbers, note, tags and my own fields,
saved as readable files in the vault.

## Approach
Same as companies (F005): Rust owns the model and every file operation (list, load with revision,
save against it, create with a unique slug, delete with an invoice check); Svelte keeps the draft.
Shared helpers move out of `identities.rs` into `records.rs`; the IDs and "More fields" sections
become shared form components. Not: a generic schema-driven editor (two record types still differ
more than they share; revisit with services, F007).

## Scope
- Model `Client` (+ `Contacts`), every struct with `extra`; fixture client round-trips unchanged.
- `src-tauri/src/clients.rs`: list (cards with country, currency, tags; unreadable files as
  problems), load, save (slug from name, unique ignoring case, never renamed), delete (refused
  while invoices name it, else trash), options for the form (companies, default, fallbacks).
- `$lib/ui` TagInput (type, Enter or comma adds; for email addresses and tags).
- UI: Clients list (search, cards, empty state, problem cards), client form (Details · IDs ·
  Invoice email · Invoice settings for this client (folded) · More fields), Save in the top bar,
  ⌘S, unsaved dot, leave prompt, conflict and delete dialogs, watcher reload as in F005/F030.

## Out of scope
- Archive (invoices feature); tax code, language, date format, PDF and email overrides, blocks
  (their features); per-client rates (F007); next-number preview (F009).

## Scenarios
CLIENT-01 … CLIENT-14 in `docs/product/behaviour/clients.md`.

## Acceptance
- [x] Every CLIENT scenario `auto`, test-rules ok.
- [x] Create and edit a client in the running app; the file matches `docs/vault-format/client.md` (2026-12-07, dev driver: every section, search, outside edits, delete, Billed from with two companies).
- [x] Hand-written comments and unknown keys in a client file survive a save (clients + draft tests).
- [x] Clients screen and form checked in light and dark.
- [x] `scripts/agent/check.sh` passes (175 Rust, 110 UI).

## Review focus
- Slug collisions with existing files (case), names that slug to nothing, non-ASCII names.
- A save that drops later-feature keys (`[pdf]`, `[email]`, `tax`…) or reorders the file.
- Delete while an invoice (or an unreadable invoice file) names the client.
- Empty values written as empty keys/tables (`[contacts] to = []`), terms with a hand-written type.
- Billed-from with one company but the file naming another (or a missing) company.

## Plan
- [x] 1. Model `Client` + round-trip tests; `records.rs` shared helpers (cargo test → 173 ok).
- [x] 2. `clients.rs`: list, load, save, delete, options + tests; commands + bindings (same run, clippy ok).
- [x] 3. `$lib/ui` TagInput; shared IdList / CustomFieldList components (Companies uses them) (vitest → companies 38 ok).
- [x] 4. Clients list + search + form + dialogs, vitest (check.sh → 173 Rust, 107 UI ok).
- [x] 5. Docs, review, wrap; running-app check (dev driver).

## Docs to update
- `docs/vault-format/client.md` (order fix, which keys the app edits), glossary (client),
  `docs/product/behaviour/README.md` (clients.md), architecture overview (clients.rs, records.rs).
