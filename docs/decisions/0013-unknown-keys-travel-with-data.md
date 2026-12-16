# 0013 Unknown keys travel with their record or list item
Status: Accepted
Date: 2026-12-06

**Context:** Vault files can be edited by hand, so they may hold keys Duly doesn't know. F003 first
kept them only in the file: on save, Duly re-matched old and new list items by content to put them
back. When one save both edited an item and added another, Duly couldn't tell which was which, and
the edited item's hand-added keys were lost. The user found that unacceptable.

**Options:**
- Hidden `id` on every list item: exact matching, but an extra line per item in every file.
- Keep unknown keys in memory with the item they were read from.

**Decision:** the second. Every vault struct (record, nested table, list item) has a flattened
`extra: Extra` (`model/extra.rs`). Unknown keys stay attached to their item through every edit in
the app and through the UI (as JSON), and are written back with it. The save merge stays, for
formatting and comments.

**Consequences:**
- No re-matching of data; add + rename in one save keeps everything.
- Deleting an item or clearing a table in Duly deletes its unknown keys too (they belonged to it).
- The UI must send records back with `extra` unchanged; new items start with an empty `extra`.
- Comment lines inside an edited list item can still be dropped in the add + edit case.
