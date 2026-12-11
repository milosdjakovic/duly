# F031 notes

- 2026-12-08: Ruling: the client's `notes` stays a field (printed after the lines) instead of
  becoming a block. It's the simplest place for a note to one client, and the user's vault uses
  it. Cost if wrong: a later migration of notes into blocks.
- 2026-12-08: the v1→v2 migration is pure per file and can't write new files, so turning notes into
  blocks is an open step (`blocks::adopt_note_groups`). Until that step succeeds, `note_groups`
  stays in `vault.toml` as an unknown key. A failed step is a listed problem, never a refusal to
  open.
- 2026-12-08: a file without `format_version` is version 1, so the first save writes it as 2. The
  merge tests now edit current files; one test checks the upgrade on save.
- 2026-12-08: Ruling: F031's verify items 2–3 (a new invoice gets the block; a snapshot doesn't
  change) need invoices. `blocks::chosen` is tested here, and the items are run again in F009.
  Cost if wrong: F009 finds a gap in `chosen`.
- 2026-12-08: Ruling: Settings became tabs (Vault, Tax, Country groups, Invoice blocks). Two editors on one page would both claim the top-bar Save and the leave guard, and the page was getting long (Agents and History come later). Cost if wrong: one more click to reach Tax.
- 2026-12-08: review: inline `note_groups = [{…}]` was valid v1 and made the vault look damaged.
  The migration now reads both forms, and leaves any other shape in place instead of failing.
- 2026-12-08: review: an unreadable client used to lose its v1 note override. Now the step keeps
  `note_groups` until every client can be read.
- 2026-12-08: Ruling: leaving a block out wins over listing it (the client's or schedule's exclude
  beats any list). It matches "minus their exclude_blocks" in the docs. Cost if wrong: a schedule
  can't force a block the client leaves out.
- 2026-12-08: review nits fixed: tags match whatever their case; adding a group re-checks the name
  after a change on disk; the client form keys block rows by index and shows blocks left out that
  no longer apply.
