# F031 Blocks: reusable invoice content, country groups, format v2

## Goal
The user keeps reusable invoice content (payment text, purpose codes, thank-you lines, any text or
labeled values the app has no field for) as blocks. Blocks are chosen for an invoice automatically
by rules or by hand per client, and country groups are named lists of countries the rules use.
Vaults from format 1 move to format 2 with their note groups turned into blocks.

## Approach
Blocks are one file each (`blocks/<slug>.toml`, like clients), edited in Settings next to tax codes.
The rule matching lives in Rust (`blocks::chosen`), and the invoice editor (F009) will use it.
- Rejected: blocks inside `vault.toml`. One file per block keeps hand edits and sync conflicts small.
- Rejected: a sidebar section for blocks. They are set up once, like tax codes, not daily work.

## Scope
- Format v2. `CURRENT = 2`, with the migration v1→v2:
  - `vault.toml`: `[[note_groups]]` → `[country_groups]`, done in memory on read (pure).
  - On open, a one-time step writes each old note as an automatic block for its group.
    It then adds the block to `exclude_blocks` of every client that has its own `notes`, because in
    v1 a client's note replaced the group's note. Last, it drops `note_groups`. Running it again
    does nothing.
  - Every other file only gets its version raised when it's next saved.
- `blocks/<slug>.toml` model and module:
  - list, load, save (checked against the file's revision), delete;
  - delete is refused while a client or schedule names the block;
  - presets: payment reference, thank you, purpose code (any country, editable copies).
- `[country_groups]` in `vault.toml`:
  - Settings → Country groups: add, edit members, delete (refused while a block names the group);
  - an "EU member states" preset.
- Client: `blocks` and `exclude_blocks` fields. The client form gets an "Invoice blocks" section:
  - the automatic blocks that apply to the client, each with a "Leave out" checkbox;
  - a way to add other blocks.
- Client `notes` stays: it is still printed after the lines. Its hint no longer mentions country
  notes.
- `blocks::chosen(vault, ctx)`: the blocks for a new invoice, in placement and order.
  - It takes the identity, client, currency, tags, kind and schedule lists.
  - Result: every automatic block whose `[when]` matches, plus the blocks the client and schedule
    list, minus their excludes.

## Out of scope
- Putting blocks on an invoice, the snapshot, and editing them on the invoice (F009). F031's
  verify items 2–3 are run again there, on real invoices.
- Placeholders in block text (F008). Printing blocks in the PDF (F010).

## Scenarios
INV-02 (auto via `chosen`), INV-05, INV-07 (new: a client's own block is chosen), INV-08 (new:
country groups), INV-09 (new: presets are copies). INV-03 and INV-04 are moved to F009 and F010.

## Acceptance
- [x] The v1-sample vault migrates: country groups, an automatic "eu" block, and no `note_groups`.
      A second run changes nothing (test).
- [x] `chosen` picks blocks by auto/when, client lists and excludes, ordered by placement and then
      order (tests).
- [x] Blocks CRUD with the revision check and the in-use refusal (tests). Unknown keys survive.
- [x] Settings → Invoice blocks and → Country groups, and the client's Invoice blocks section, each
      work in the running app in light and dark.
- [x] `fixtures/vaults/v2-sample/` exists; `scripts/agent/check.sh` passes.

## Review focus
- The migration loses or duplicates a note, or writes files a second time.
- A client's v1 note override is not preserved.
- `when` semantics differ from tax codes (an empty list means any; an unknown group matches
  nothing).
- An old app opening a v2 vault: it refuses the file, and must never overwrite it.
- Deleting a group or block that is still named somewhere.

## Plan
- [x] 1. Format v2: model `Block`, `country_groups`, client fields, v1→v2 migration + open step, v2 fixture (b4949fd, cargo test 213 ok)
- [x] 2. `blocks.rs`: list/load/save/delete/presets/chosen + commands (cargo test 224 ok)
- [x] 3. Country groups Settings UI (Rust done in step 2); Settings split into tabs (vitest ok; app: EU preset saved, light/dark)
- [x] 4. Settings → Invoice blocks UI (vitest ok; app: purpose-code preset saved, light/dark)
- [x] 5. Client form: Invoice blocks section (vitest 33 ok; app: add, Manage blocks asks then opens the tab, light/dark)
- [x] 6. Verify in app, docs, review (review: 1 blocker, 3 should-fix, 4 nits, all fixed in f419d1b; cargo 228 ok, check.sh ok)

## Docs to update
- vault-format: README (v2), blocks.md, client.md, schedule.md, invoice.md; storage.md (open step)
- behaviour/invoicing.md; glossary (Block, Country group); setup/guide.md (format 2, blocks)
- architecture/overview.md (blocks module)
