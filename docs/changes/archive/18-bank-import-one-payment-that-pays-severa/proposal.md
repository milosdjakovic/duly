# Bank import: one payment that pays several invoices

Issue: #18
Outcome: Done. A bank row pays several invoices, found by their numbers, by a client's set or chosen by hand; checked in light and dark.
Spec: docs/product/behaviour/payments.md

## Problem

A client often pays two or three invoices in one bank transfer. The bank statement import (#8)
matches a row to one invoice only. A row whose text names several invoices says "Names EX-02/26
and EX-03/26: choose one.", and a row paying the sum of a client's invoices matches nothing. Such
payments have to be split and entered by hand.

## What changes

- A row whose text names several invoices pays them all, in number order, each up to what it
  owes. What's left over is said, as for one invoice.
- A row with no number, whose amount is exactly what one client owes on a unique set of their
  open invoices in that currency, pays that set, found by its amount.
- By hand, a row can be set to pay more invoices: "Also pays" adds one, and each added one can be
  taken off again.
- Recording records one payment on each invoice, with the statement as proof. Importing the same
  statement again says the row is already recorded on all of them, and records nothing twice.
- Money in another currency still pays one invoice only; a row set to several says so.

## Out of scope

- Splitting money in another currency across several invoices.
- Choosing how much of a row goes to each invoice: each takes up to what it owes, in order. A
  different split is entered by hand on the invoices.

## Done when

- PAY-23 to PAY-25 pass in the core and the UI tests, each seen failing first.
- The bank statement e2e flow pays two invoices from one row and the screens are checked in light
  and dark.
