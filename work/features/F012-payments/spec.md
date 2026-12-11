# F012 Payments and statuses

## Goal
I mark a sent invoice paid (all of it or part, on a date), see Paid, Partly paid and Overdue on
the list with what is still owed, and can take back a payment I recorded by mistake.

## Approach
Payments are `[[payments]]` on the invoice file (format already in invoice.md); the status follows
them (`sent` → `partially_paid` → `paid`), overdue is computed from the due date, every change adds
history. Alternative: a separate payments ledger file; no, an invoice carries its own story and
the vault stays one file per invoice.

## Scope
- Mark as paid on a sent invoice: date (default today), amount (default what's owed), note.
- Status from the payments; overdue (computed) when not paid and the due date passed.
- Remove a payment (history `payment_removed`, with what it was).
- The list: status badge Paid / Partly paid / Overdue / Sent, what's owed.
- The editor of a sent invoice: payments, owed, Mark as paid.
- A paid invoice is still locked, and its saved PDF still the one that was sent.

## Out of scope
- Credit notes, cancel, unlock (F012 part 2, after the import and F014).
- Bank import and matching (F023); reminders (F016); dashboard totals (F014).

## Scenarios
PAY-01 … PAY-12 (docs/product/behaviour/payments.md)

## Acceptance
- [x] Marking paid writes the payment, status `paid`, history `paid` (Rust test).
- [x] A part payment gives `partially_paid` and the rest owed; a second one completes it.
- [x] Overdue shows for an unpaid invoice past its due date, never for a paid one.
- [x] A draft or a not-sent invoice can't be marked paid; a payment over what's owed is refused.
- [x] e2e: mark a sent invoice paid, see it on the list, light and dark.
- [x] `scripts/agent/check.sh` passes.

## Review focus
- A paid invoice becoming editable, or its PDF regenerated.
- Money as floats anywhere between the form and the file.
- A payment saved over a change made on disk (revision check).
- Status and payments disagreeing after a removal.

## Plan
- [x] 1. Core: model, record and remove payments, status, overdue, card fields (cargo test paying → 6 pass, each rule mutation-checked; PAY-06 export test).
- [x] 2. UI: list badges and owed, Mark as paid dialog, payments in the editor (vitest 205 pass; overdue label and dialog close mutation-checked).
- [x] 3. e2e and docs (pnpm e2e → 17/17, invoice paid flow, screenshots light and dark checked).
- [x] 4a. Cancel and unlock, with a reason kept in the history (PAY-07..09; Rust and UI tests
  seen failing, mutation-checked; e2e invoice correct, light and dark).
- [x] 4b. Credit notes (PAY-10..12): numbered in the client's series, lower what's owed and
  billed, PDF says CREDIT NOTE and what it corrects; tests mutation-checked; e2e credit note.
- [x] 5. Review of all of F012: credit notes keep the invoice's status in step, block
  cancel/unlock while they correct it, are checked when sent, and match by company and number.

## Docs to update
- vault-format invoice.md (status, payments, history events); behaviour payments.md; glossary;
  architecture overview status line.
