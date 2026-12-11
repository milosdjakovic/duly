# F003 notes

- 2026-12-06: toml_edit 0.25 has no serde support; records go through `toml` (1.x) to text and are
  parsed again as `DocumentMut`. Cheap enough for one-file records.
- 2026-12-06: "known keys" are computed as decode → encode of the current file, not by introspecting
  the struct. Works for nested tables without extra code. Side effect: a field skipped when empty
  (e.g. `tags = []`) counts as unknown while empty and is left alone, which is harmless.
- 2026-12-06: arrays of tables merge by position only when the length is unchanged. Adding or removing
  a line replaces the array, dropping hand-added keys inside its elements. Revisit if lines get ids (F009).
- 2026-12-06: `InlineTable`'s `TableLike::insert` converts `Item::Table` to an inline value, so merges
  can insert into inline and normal tables the same way.
- 2026-12-06: the project's `.claude/agents` aren't loaded when the session starts in the parent folder;
  use a general-purpose agent with the agent file's instructions.
- 2026-12-06 (review): `Table::insert` on an existing key resets the key's decor, deleting comment
  lines above it. Replace values in place (`*item = …`) instead.
- 2026-12-06 (review): toml_edit prints `[[x]]` blocks by document position, not array order.
  Reordering elements needs their positions reassigned (`merge::relayout`).
- 2026-12-06: temp files are unique per write, so a crash can leave a stale `*.tmp`. `list` ignores
  them; a cleanup of old ones could go into F017.
- 2026-12-06: not fixed (cosmetic): when a migrated file's root holds only tables, `format_version` is written above the header comment.
- 2026-12-06 (user): re-matching unknown keys at save time lost data in the add + edit case. Switched to
  carrying them in `extra` on every struct (decision 0013). `toml` datetimes survive the JSON round trip
  through `serde_json::Value` (tested).
