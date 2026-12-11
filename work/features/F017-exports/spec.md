# F017 Exports, backup, sync conflicts, duplicate numbers

## Goal
Hand the accountant what they need, keep a backup that restores, and never lose a change when a
sync service makes a conflict copy.

## Approach
1. Settings → Export (this computer picks the folder; nothing is written to the vault):
   - Invoices as CSV for issue dates in a range: one row per invoice (number, company, client,
     dates, currency, subtotal, tax, total, paid, owed, status). Drafts left out.
   - PDFs of the sent invoices in a range, into a folder (an existing file isn't replaced).
   - Backup: the vault as one zip (`.duly/` left out), named with the vault and the day.
   - Restore: a backup zip into an empty folder, then opened as the vault.
2. Sync conflicts: files the sync services leave beside a record (iCloud "name 2.toml", Dropbox
   "name (… conflicted copy …).toml", Google Drive "name (1).toml", OneDrive
   "name-<computer>.toml" is too loose and isn't matched). Overview lists them; a dialog shows both
   texts and keeps the one I choose; the other goes to the vault's trash.
3. Duplicate numbers: two invoices of one company with the same number are listed on Overview.

## Scenarios
EXP-01 … EXP-05 (docs/product/behaviour/vault.md)

## Acceptance
- [x] 1. CSV, PDFs by range, backup and restore: Rust tests (a backup restores as a working vault).
- [x] 2. Conflicts and duplicate numbers: Rust tests; Overview and dialog UI tests.
- [x] 3. e2e flow; light and dark.
