# Bank statement CSV import and payment matching

Issue: #8
Outcome: Done. Bank statement on Invoices matches and records payments, keeping the statement as proof; checked in light and dark.
Spec: docs/product/behaviour/payments.md, docs/vault-format/README.md

## Problem

Every payment is recorded by hand, one invoice at a time, by reading the bank statement and
finding the invoice it pays. The statement itself, the proof, isn't kept with the payment.

## What changes

Invoices gets **Import bank statement**: pick the CSV the bank exports, see each incoming payment
with the invoice it pays, check it, and record them all at once.

- **Reading the file:** the columns are found by their names, in English and Serbian (Date/Datum,
  Amount/Iznos, Credit/Potražuje/Uplata, Description/Opis/Svrha, Reference/Poziv na broj,
  Payer/Nalogodavac, Currency/Valuta). Any column can be changed by hand, as can the order of a
  date's parts and the account's currency when the file has no currency column. Amounts are read
  as `1.234,56` or `1,234.56`. Outgoing payments are left out.
- **Matching, in Rust:** a row pays the owed invoice whose number is in its text (`EX-02/26`,
  `EX 02 26`, `EX0226`); else the one owed invoice whose outstanding equals its amount, in the same
  currency, the payer's name breaking a tie between clients. A row for another currency than the
  invoice (RSD arriving for an EUR invoice) pays it in full and keeps what arrived, as a payment
  in another currency does today.
- **Checking:** every row shows the invoice it would pay, or none, and any invoice owed can be
  picked instead, or none. A row already recorded (same invoice, day and amount) is shown as such
  and not recorded again; so is a second row for an invoice another row pays in full.
- **Recording:** each payment is recorded as by hand (method `bank`, the row's text as its note),
  so status, history and totals follow. A row paying more than is owed records what is owed and
  says so.
- **The proof:** the statement is copied into the vault, `payments/<year>/<file name>`, and each
  payment's `proof` names it. An invoice's payments show the file and open it.

## Out of scope

- One row paying several invoices; such a row is matched to none and paid by hand.
- Bank formats other than CSV (MT940, CAMT.053, PDF statements), and fetching from a bank.
- A part payment in another currency: the normal payment form does it.
- No vault format change: `proof` is already a payment's key; the new folder is listed in the
  layout.

## Done when

- Scenarios PAY-17 to PAY-22 have tagged tests, seen failing first, in the core and the UI.
- An e2e flow imports a statement, records its payments, and the invoices show Paid with the
  statement as proof.
- The screen is checked in light and dark.
