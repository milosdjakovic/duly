# 0003 Vault of plain TOML files; no database as the source of truth
Status: Accepted
Date: 2026-12-06

**Context:** Users keep the vault in iCloud, Google Drive, Dropbox, or a local folder.
**Options:** SQLite file in the vault; one JSON/TOML file per record; remote database.
**Decision:** One TOML file per record. Optional SQLite cache only outside the vault.
**Why:** Sync services copy whole files and can corrupt or fork a live database. Per-record files
make conflicts small and visible; data stays readable and hand-editable without Duly.
**Consequences:** Atomic writes, unknown-key preservation, conflict detection and migrations are
required (see `architecture/storage.md`). Remote backends stay possible behind `VaultStore`.
