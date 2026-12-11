# F009 Invoice editor (part 1: lines, tax, blocks, numbers, due date)

## Goal
I make an invoice by hand: pick a client, add lines (a period of work or a piece of work), and the
app fills in both parties, tax, blocks, currency, bank account and due date. Issuing gives it the
next number in the client's series; marking it as sent locks it.

## Approach
Draft → Send → Sent (decision 0023). A draft has no number, lives in `drafts/` and follows the
current records (Ruling: `drafts/` at the vault root, see notes); Send numbers it, writes the
snapshot, moves it to `invoices/<company>/<year>/<number-slug>.toml` and marks it sent, which
locks it. A numbered file not marked sent shows as Not sent and stays fixable. All amounts, tax,
numbers and dates are computed in Rust; the UI shows them and sends edits back.
Alt: number at creation (gaps from abandoned drafts, against 0022); snapshot at creation (a fixed
address wouldn't reach a draft).

## Scope
- Invoices section: list (drafts, issued, sent) in issue-date order; "New invoice" top right.
- Editor: client, company, currency, supply date or period, notes; lines (description + amount,
  or quantity × rate with unit; optional period; tax code per line); "Add from a service" fills
  text, period and the client's price; blocks chosen as for the client, removable, plus one-off text.
- Tax per line by the 0020 chain; summary per category and rate, tax rounded per category;
  totals. INV-06 warning when a charged rate meets a "not charged" note.
- Due date = issue date + terms (client → company → vault); bank account by currency.
- Numbers (0022): series = company + client prefix + issue year; next = highest in the vault + 1.
  First invoice of a series in a year asks where it continues and how it reads (e.g. XT-37/2026);
  later ones keep that format. No prefix → can't issue, asked to add one. Number order check (0018).
- Send (decision 0023): numbers the invoice and marks it sent → locked; for now "I sent it myself"
  (PDF: F010, email: F011). Delete a draft; a numbered invoice can't be deleted (cancel is F012).
- Company form: "EX-01/26 · per client, yearly" in the format choice (COMP-15).

## Out of scope
- Discounts and extra columns (new feature after F013) · PDF (F010) · email (F011)
- Payments, unlock, cancel, credit notes (F012) · schedules and catch-up (F013)

## Scenarios
INV-10 … INV-20, INV-03, INV-06 (invoicing.md); COMP-15 (companies.md).

## Acceptance
- [x] A one-off invoice with a period line and a body-of-work line saves and reloads (INV-10).
- [x] Its number follows the client's pattern and series; a second client's series is separate (INV-13).
- [x] Due date = issue date + client terms, falling back to company and vault (INV-16).
- [x] Every INV scenario above has a passing tagged test; checked in the app, light and dark.
- [x] `scripts/agent/check.sh` passes.

## Review focus
- Two invoices issued at once (two windows, sync): never the same number; the file move can't lose an invoice.
- Rounding: quantity × rate and tax per category, in minor units, for 0- and 3-digit currencies.
- An issued invoice never changes when a client, company, service, tax code or block changes.
- Unknown keys survive draft → issue → edit → sent (0013).
- A late December invoice issued in January: number of the new year, supply date in December.

## Plan
- [x] 1. Invoice model, file paths (drafts/, year folders), fixtures, invoice.md.
- [x] 2. Lines, tax resolution, tax summary, totals, due date, account by currency (pure, tested).
- [x] 3. Numbering: series, next number, first-in-year continuation, format kept, prefix and order checks.
- [x] 4. Commands: list, new draft, load (with resolved preview), save, delete draft, issue, mark sent.
- [x] 5. Invoices list and editor UI; issue dialog; read-only when sent.
- [x] 6. Company form: per-client format (COMP-15).
- [x] 7. Verify in the app, review, docs (review fixes with tests; e2e 12/12, light and dark).

## Docs to update
- docs/vault-format/invoice.md, README.md layout · docs/product/behaviour/invoicing.md ·
  docs/architecture/overview.md (numbering, invoices module) · work/STATE.md
