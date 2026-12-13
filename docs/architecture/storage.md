# Storage

## Source of truth: the vault
- Plain TOML files, one per record (see `vault-format/`). The user picks the folder.
- Why not SQLite in the vault: sync services copy whole files and can corrupt or fork a live
  database. One file per record keeps conflicts small and visible (decision 0003).

## Code (`crates/core/src/vault/`)
- `VaultStore` trait: text files by `VaultPath` (vault-relative, `/`-separated, can't leave the vault).
  `read` (missing → `None`), `write` (atomic, creates folders), `list` (sorted; skips hidden and `*.tmp`),
  `trash`, plus `write_bytes` (images, same atomic write) and `exists`. `FileVault` is the folder implementation.
- `Vault`: typed records on any store. `load::<T>(path)`, `save(path, &record)` → `Written | Unchanged`,
  `delete(path)` (to trash). Records implement `Record` (`KIND`) and give their own path (`VaultSettings::path()`).
- `VaultStore` is a port (`ports/`, decision 0032). Later backends (the vault server, decision 0031)
  implement it and store the same TOML text; format logic stays in `Vault`.
- Errors: `VaultError`, serializable (`{"kind": "too_new", "path": …}`) for the UI.
- Slugs (`a-z0-9-`, no leading or trailing dash) are checked with `validate_slug` before they become paths.

## Writing files
- Atomic: write `<name>.<pid>-<n>.tmp` in the same folder (unique per write), fsync, rename over the
  original, fsync the folder. Keeps the file's permissions; writes through a symlink to its target.
  On Windows a rename blocked by a sync client or antivirus is retried briefly.
  On failure the temp file is removed; one left by a crash is ignored by `list`.
- Saves within the app are serialized (one lock per `Vault`). Two devices editing the same file
  offline is a sync conflict, handled in F017.
- Deleting moves the file to `.duly/trash/<timestamp>/<path>`; earlier trashed copies are never overwritten.
- Unknown keys travel with the data (decision 0013): every record struct and every nested table or
  list item struct has `extra: Extra` (`#[serde(flatten)]`), which holds the keys Duly doesn't know.
  They stay with their item through any edit in the app, and through the UI as JSON.
- Saving then merges the record into the current file (`vault/merge.rs`, `toml_edit`), which keeps
  the formatting and is a safety net for anything not carried in `extra`:
  - changed values are replaced in place: comments above and after them stay;
  - keys in the file that the record no longer has are removed (comment lines above them move to
    the next key); a table is removed only when nothing that Duly didn't read is left in it;
  - tables merge recursively; inline tables stay inline; unchanged values keep their formatting;
  - arrays of tables (`[[lines]]`, `x = [{…}]`) match elements by content, so an element's comments
    move with it when the list is reordered or shortened. Limit: when one save both edits and adds
    elements, comment lines inside the edited elements are dropped (data is not: it's in `extra`);
  - new tables go after existing ones;
  - new lists of short items (one or two plain values, e.g. `{ label, value }`) are written inline,
    one item per line; longer items as `[[…]]`. A file's existing form is kept;
  - `format_version` stays when a record is saved without the extras it was read with;
  - nothing is written if the result equals the file.

## Format versions
- `format_version` is one number for the whole vault format. Missing means 1.
- Older files are migrated in memory on read (`vault/migrations/`) and written in the new format only
  when saved. A file newer than the app is refused (`TooNew`) and never written.
- New files get `format_version` as the first key. Existing current files are not changed just to
  add it; migrated files get it (first, below any header comment) when saved.

## Sync conflicts and outside changes
- Editing a record in a form: the form gets a **revision** (FNV-1a of the file text) when it opens
  and saves against it. If the file changed or vanished meanwhile, nothing is written and the user
  chooses Reload or Overwrite (companies, F005; clients and services follow).
- A watcher (`notify`, F030) picks up changes from sync or hand edits and refreshes the UI.
- Conflict copies (e.g. `INV-0042 (conflicted copy).toml`, `INV-0042 (1).toml`) are detected and
  shown side by side; the user picks one, the other goes to `.duly/trash/`.
- Duplicate invoice numbers (two machines offline) are flagged on the dashboard.
- iCloud and OneDrive may keep only placeholders of files; reads must tolerate a short download delay.

## App config (per machine, not synced)
- `config.toml` in the OS config folder: macOS `~/Library/Application Support/Duly/`,
  Windows `%APPDATA%\Duly\`, Linux `~/.config/duly/`. Code: `crates/core/src/config.rs`.
- Holds: `current_vault`, `[[recent]]` (path, name, last_opened; at most 10, latest first), unknown
  keys kept. Later: window state, per-machine email account references.
- Written atomically like vault files. Invalid TOML → kept as `config.toml.broken-<stamp>`, the app
  starts fresh and says so. A file that can't be read at all (permissions, lock) is never
  overwritten: the app warns and doesn't save recents for that run.

## Opening a folder (`crates/core/src/setup/`, `session.rs`)
- Every chosen folder is inspected first, read-only: vault · empty · not a vault · damaged (vault
  folders but `vault.toml` missing or unreadable; shows what was found) · too new · missing ·
  unreachable. Create, make, repair and open write only when the state allows it.
- Every top-level entry counts when deciding "empty", hidden ones too (`.git/`); only system
  clutter (`.DS_Store`, `desktop.ini`, `Thumbs.db`) is ignored. A `.vault.toml.icloud` placeholder
  means "still downloading" (unreachable, retried), never "damaged".
- On start the last vault is looked for 3 times, a second apart (cloud folders appear late). If
  it isn't there: a notice on the welcome screen; nothing is created or switched.
- Opening lists `.toml` files that aren't valid TOML (path, line, error) and folders that can't be
  read, at the top level and in the record folders only, and never rewrites them. Neither these nor
  a failed guide update stop the vault from opening.
- Each vault gets an agent guide (`AGENTS.md` + `@AGENTS.md` in `CLAUDE.md`). The app owns the text
  between `<!-- app:start -->` and `<!-- app:end -->` and refreshes it on open; the rest is the user's.
  A deleted guide stays deleted until Settings → Vault → Restore agent guide. Making a vault in a
  folder with the user's own `AGENTS.md` (no markers) leaves that file alone.
- Opening also finishes format 2's step for v1 note groups (`blocks::adopt_note_groups`,
  vault-format/README.md "Versions"). A failure, such as a client file it can't read yet, is a
  listed problem, never a refusal; `note_groups` stays and the step runs again on the next open.

## Optional cache
Only if lists get slow: a SQLite index in the app data folder (outside the vault), rebuildable at any time.

## Export and backup
CSV (invoices, payments, clients), backup zip of the whole vault with a date in the name,
PDFs for a date range. The vault itself is already a readable export.

- **iCloud placeholders:** reads go through `cloud::read_with`: a file iCloud hasn't downloaded (EDEADLK on macOS) is requested and waited for (15 s), then reported in plain words.
