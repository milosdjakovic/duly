# F005 notes

- 2026-12-07 grill round 1: the user said "do what you think is best", so every recommendation stands.
  - **Name: "Company" in the app, `identities/` on disk.** "Identity" is a developer word; people
    say "my company" even as sole traders. Renaming the folder would break existing vaults and
    every invoice path, for no gain to the user. The glossary records the mapping.
  - **Scope:** details, ID fields, logo, signature (image and/or text), payment accounts by
    currency, custom fields, numbering settings. Out: the live next-number preview (needs the
    placeholder engine F008 and numbering F009; the pattern is stored now and previewed then),
    the company's email account and payment terms (F-email / invoicing features). Reason: everything
    in scope is plain data in one file; the excluded parts need engines that don't exist yet.
  - **Editing: explicit Save (button and ⌘S), unsaved dot, discard prompt when leaving.** Autosave
    would write half-typed values into a folder that may be syncing to other machines, and the
    planned file watcher (F030) needs to know when the form holds unsaved changes so it can warn
    instead of overwriting.
  - **Delete: refused while clients or invoices point to the company (listed by name); otherwise
    confirm and move the folder to `.duly/trash/`.** Invoices are legal records: removing their
    issuer silently would break them. Trash instead of delete keeps a hand restore possible.
    **Folder name (slug) is set from the name at creation and never changes** on rename, because
    clients and invoice paths refer to it.
  - **ID label suggestions by country, from one data file:** Serbia ("Matični broj (company no.)",
    "PIB (tax ID)"), other EU ("VAT number", "Company registration no."), everywhere else ("Tax ID",
    "Registration no."). Only suggestions: any label, any order, nothing required (principles:
    never a country-specific required field). More countries are a one-line addition later.
- 2026-12-07 grill round 2: "proceed how you judged best", so every recommendation stands.
  - **Logo and signature images: PNG, JPG or SVG, copied into the company folder** (`logo.<ext>`,
    `signature.<ext>`); a replaced or removed image moves to the vault's trash. Copying keeps the
    vault whole when it syncs or the source folder is cleaned; trash means nothing is lost.
    Signature: image, text, or both.
  - **Several bank accounts per currency allowed; the first one listed is that currency's default**,
    reorderable, with a note under the list. Two EUR accounts at two banks is real life; order is
    already in the file, so no new key is needed. Clients and invoices can pin one later.
  - **Numbering: three ready formats ("AS-1/2026", "2026-001", "AS-2026-0001") plus Custom** (raw
    pattern), prefix and yearly reset fields. Most people want one of the three and shouldn't
    have to write placeholders. Per-client counters (`scope`) stay file-only until clients (F006).
  - **Default company: the first one created becomes it** (`vault.toml` `default_identity`); "Make
    default" and a badge for the rest; deleting the default passes it to the next by name. A
    one-company user never meets the concept.
  - **Hand edits: comments and unknown keys survive saves (the vault layer already does this); an
    unreadable file is shown as "can't be read" with line and Show in Finder and never written;
    if the file changed on disk since the form opened, Save asks Reload or Overwrite.** Plain
    files are the product's promise; silent overwrites would break it. The live watcher is F030.
- 2026-12-07 round 3 decided without asking (same instruction), reasons:
  - **Custom fields** in a "More fields" section: label, value, type (text, multiline, number,
    date, link) and where it prints (not printed, with my details, footer). The key is derived
    from the label when the field is created and then kept, so placeholders like
    `{{identity.custom.vat_office}}` don't break on a label change. The form shows that placeholder.
    Only the placements that make sense for the issuer are offered; others in the file are kept.
  - **Empty Companies screen**: one sentence and "Add company". Add opens an empty form; only the
    name is required (principles); the folder is created on the first Save, not on Add, so a
    cancelled add leaves nothing behind.
  - **Country and currency pickers**: searchable lists from built-in ISO code lists, names from the
    system (Intl.DisplayNames), so they read in the user's language. Typing a code works too.
  - **Form layout**: one scrolling form with headed sections (Details, IDs, Logo and signature,
    Bank accounts, Invoice numbers, More fields), Save in the top bar. Fewer clicks than tabs, and
    the whole company is visible at a glance.
- Approach (decided, see spec): Rust owns the model and every file operation (commands for list,
  load with a revision, save against that revision, create, make default, delete, import image);
  Svelte holds the draft. Alternatives not taken: writing from the UI with the fs plugin (breaks
  the rule that only `vault/file.rs` writes, loses the merge), a generic record editor driven by a
  schema (premature until clients and services show what's shared; revisit in F006).
- Shell (user, 2026-12-07): collapsing only narrows the sidebar; items keep one layout (icon fixed, names clip with an ellipsis and fade), min width 150 px instead of 200.
- Ruling: identity.md had `email = "…"` and an `[email]` table, which is invalid TOML; the table is now `[sending]` (sending lands with email) — cost if wrong: one rename before email ships.
- Ruling: module is `src-tauri/src/identities.rs` (no `records/` folder yet), matching the model and the vault folder — cost if wrong: a move when clients land.
- Bug found and fixed (vault layer): a record type with `extra` reads `format_version` as an extra, so saving a record built without its extras removed the version. `Vault::save` now puts it back if the file had it (test: the_format_version_stays_when_a_record_is_saved_without_its_extras).
- Ruling: new lists of short items (≤ 2 plain values, e.g. label/value) are written inline, one per line, like the docs; longer items stay `[[…]]`. Only new keys and files; the merge keeps a file's own form — cost if wrong: formatting only.
- Ruling: clients without `identity` count as using the default company when deleting it (they'd silently switch otherwise). Unreadable client files are skipped — cost if wrong: a delete allowed while a broken client file names the company; the client is broken anyway and listed as a problem.
- Ruling: revision = FNV-1a of the file text (stable across runs; no new crate). Images: type from content (PNG/JPG magic, `<svg`), ≤ 5 MB, written as `logo.<ext>` / `signature.<ext>`; nothing is written before Save.
- Pitfall: specta forbids exporting `serde_json::Value` (i64 inside); `Extra` is exported as `unknown` values (`specta_typescript::Unknown`).
- Pitfall: `deunicode` transliterates Cyrillic generically (ч → ch): "Рачуни" → `rachuni`. Folder names only.
- Shell (user, 2026-12-07): in the rail, a hovered or focused icon grows into the full item (open-sidebar width) over the pane, in pane style; all motion snappy, rules in docs/architecture/ui-layer.md → Motion.
- Ruling: bank accounts reorder with Move up / Move down buttons, not drag (round 2 said drag): keyboard-accessible and testable; drag can be added on top — cost if wrong: one more click.
- Ruling: Companies owns the top-bar actions (list: Add company; form: dot + Save via the form's exported `save()`); two components writing the shell slot raced and left it empty.
- Ruling: form helpers (draft ↔ file, presets, account ids, custom keys) live in `companies/draft.ts`, tested; nothing there computes invoice data, so the "logic in Rust" rule holds — cost if wrong: move key derivation to Rust save.
- Pitfall: `structuredClone` throws on Svelte state proxies; draft.ts copies via JSON.
- Pitfall: Bits UI Select picks an option on `pointerup`, not click (tests: fireEvent.pointerUp).
- Pitfall: `rm` is interactive here; `command rm` in scripts, or a command hangs until timeout.
- 2026-12-07 review (reviewer role, fresh agent): 1 blocker, 8 should-fix, 12 nits; checked against the code, failing tests first, then fixed:
  blocker: adding could merge into a hand-made `Acme/` folder on a case-insensitive disk → slugs compared ignoring case, never into an existing folder.
  should-fix: odd folder names listed as problem cards (not a failed list); unreadable vault.toml stops an add before writing and refuses delete; unreadable client files that mention the company (or any, for the default) block delete; image size checked before reading; new images written first, company file next, replaced images trashed last; only `{label, value}` lists inline; hand-written items missing a part still open (`serde(default)`); custom keys and account ids now given by Rust on save (UI shows the placeholder once saved).
  nits fixed: one read for load + revision; `seq_padding = 0` = none; Custom from a ready format drops its padding; currencies keyed by index; SVG must be the root element; a stray file with the new image name goes to the trash; a second leave request resolves the first.
- Ruling (nits not fixed): account ids can repeat an id of an account deleted earlier (a pin to it then moves) — no record of deleted ids exists; revisit with pinning in F006. Delete doesn't check `schedules/` yet, and closing the window or switching vault with unsaved changes isn't guarded: both in the spec's out of scope.
- Ruling: number-format presets and the "used for new EUR invoices" hint stay in `draft.ts`: display only; the numbering engine (F009) evaluates patterns in Rust.
- Dark surfaces (user, 2026-12-07, compared with a native sidebar app): measured from a screenshot — sidebar rgb(28 27 31) with a faint vertical gradient, pane darker than the sidebar (22 22 27) with a thin dark edge and a top/bottom highlight fading inward, selected item a lighter glass pill (58 57 61). Now tokens (`--item*`, `--pane-border`, `--rim-side`, `--sidebar-gradient`) and the `surface-pane` / `surface-item` utilities; light mode unchanged.
