---
name: add-vault-entity
description: Use when adding a record type or changing fields of an existing one in the vault format (Rust model, file I/O, migration, fixtures, docs). Use for any change that affects files written to the user's vault.
---
# Add or change a vault record

The vault is the user's data. A mistake here loses data, so every step is required.

1. **Contract first:** update or create `docs/vault-format/<entity>.md` with a full example.
   Check `docs/product/principles.md`: new fields are optional unless truly universal, and records
   get `custom` and `tags` support.
2. **Version:** if existing files would read differently, bump `format_version` and write a migration
   `crates/core/src/vault/migrations/vN_to_vN+1.rs` (pure function on the TOML document) with tests.
3. **Model:** add or change the Rust type in `crates/core/src/model/`. Every struct (the record and each
   nested table or list item) ends with
   `#[serde(flatten, default, skip_serializing_if = "Extra::is_empty")] pub extra: Extra`,
   so unknown keys stay with their item (decision 0013). Money in minor units; dates as
   `chrono::NaiveDate`; optional fields as `Option`.
4. **I/O:** read and write through `VaultStore`. Writes go through the existing atomic,
   unknown-key-preserving writer. Never write files directly.
5. **Fixtures:** add the record to `fixtures/vaults/v<N>-sample/` (fictional data only). Keep old
   versions' fixtures; a test loads every fixture vault and checks migration results.
6. **Tests:** round trip (read → write → read is identical), unknown key kept, missing optional fields,
   migration from every older fixture.
7. **Types to UI:** regenerate the TS bindings; never hand-write TS types for vault records.
