# F009 notes

- 2026-12-08: user said "proceed" with grill rounds 1–2 open; my recommendations taken as answers:
  editor first, then PDF (F010), then schedule and catch-up (F013); discounts and extra columns
  later as their own feature; Draft → Issue → Sent; drafts follow records, frozen at issue; simple
  lines with optional quantity × rate; "first number this year?" on a series' first issue; the
  catch-up ends at the week of 30 Nov – 4 Dec. Spec sent for confirmation before building.
- Open for the user (in the spec summary): draft files in `drafts/`; tax rounded per category; a
  series continued from outside the app also keeps its outside format (XT-37/2026 until 2027).
- 2026-12-08: user said "proceed" after the spec summary: the three flagged points taken as yes.
- Ruling: drafts live in `drafts/` at the vault root, not `invoices/<company>/drafts/` — a draft's
  company can change with its client, and a top-level folder needs no move then — cost if wrong:
  a one-line path change plus moving existing drafts.
- Ruling: after issue the number, issue date, parties and currency are fixed (the number depends on
  the date); lines, supply/due dates, notes and blocks stay editable until sent — cost if wrong: an
  issue-date fix waits for cancel/credit notes (F012).
- Ruling: every new series asks for its first number (01 offered), not only ones continued from
  outside the app — one dialog for both cases; INV-13 reworded to say so.
- Pitfall: an issued invoice without `[numbering]` (hand-made or imported) doesn't count towards
  the next number; only its exact number is guarded against reuse.
- Tests were seen failing by breaking each rule in turn (seq, yearly reset, prefix, kept format,
  order check, terms chain, rounding, snapshot, INV-06, account, lock, number, supply date).
- 2026-12-08 review (reviewer role, no blockers), fixed with tests seen failing: an unreadable
  numbered file no longer stops drafts opening; a broken client marks its draft's row instead of
  failing the list, and numbered invoices open from their snapshot; a sent invoice keeps "no tax"
  and "no due date" when rules are added later; typed money is read again when the currency
  changes; a service price in another currency is left to type; a first-number pattern that would
  repeat numbers is refused with the reason; a tax change keeps the line's unknown keys.
- Open (nits, low risk): if deleting the draft fails after its numbered file is written, or marking
  it sent fails after numbering, the editor reports an error and the next Send finds the numbered
  file; a duplicate is refused by the "number exists" check, not prevented up front.
