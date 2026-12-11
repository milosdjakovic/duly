# F035 Import past invoices from a spreadsheet

## Goal
I bring my past invoices in from the spreadsheet I kept them in, so their numbers continue and I
see what was paid.

## Approach
A CSV (what any spreadsheet saves) read by header; every row goes through the app's own steps
(draft, number, sent, paid) so nothing is written that the app wouldn't write. The whole import
runs first on a copy of the vault; the real run imports only the rows that passed. Alternative:
writing invoice files directly; no, it would skip the snapshot, tax, totals and numbering checks.

## Scope
- Columns Client, Invoice, Price, Currency, Issue Date, Paid; optional Description, Period from/to.
- Dates DD/MM/YYYY or YYYY-MM-DD; amounts with thousands commas; `;` files too.
- Paid: a date, or any mark (the day then unknown, noted on the payment).
- No number: the next in its series. A series not in the vault starts at the file's first number.
- History `imported` with the file's name. No PDF is saved: the old ones are elsewhere.

## Out of scope
- PDF import (F015); Excel files directly (save as CSV).

## Scenarios
IMP-01 … IMP-06 (docs/product/behaviour/import.md)

## Acceptance
- [x] Rust tests IMP-01..06, each mutation-checked.
- [x] UI test: check first, import after I say so.
- [x] e2e invoice import flow, light and dark.
- [x] `scripts/agent/check.sh` passes.

## Review focus
- A wrong number given for real (the check-first gate).
- Imported invoices printing today's company address (snapshot is taken at import).

## Plan
- [x] 1. Core, commands, dialog, tests, e2e.

## Docs to update
- behaviour import.md; vault-format invoice.md history event `imported`.
