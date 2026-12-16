# 0006 Escape hatches everywhere
Status: Accepted
Date: 2026-12-06

**Context:** Users bill clients in many countries with different required fields and habits.
Modelling every case up front is impossible.
**Decision:** Built-in options for known cases, plus a free-form path in every area: custom fields
on every record, labeled field lists, editable templates, placeholders, tags, editable invoice
values before sending, hand-editable files with unknown keys preserved.
**Consequences:** Only a minimal set of fields is ever required. See `product/principles.md`.
