# Quotes and estimates that convert to invoices

Issue: #7
Outcome: Done. A Quotes section: quotes numbered, emailed, accepted or declined, and made into invoice drafts; vault format 7.
Spec: docs/product/behaviour/quotes.md, docs/vault-format/invoice.md, docs/product/behaviour/navigation.md

## Problem

There is no way to send a client a quote before the work. The user writes it elsewhere, then
types the same lines again into an invoice once the client agrees.

## What changes

- A **Quotes** section beside Invoices: a list of quotes, and an editor that is the invoice's
  editor (client, company, currency, lines from services or typed, tax, blocks, notes), with a
  **Valid until** date (30 days after the issue date to start with) in place of the due date.
- **Send** numbers the quote and locks it, like an invoice: it is emailed from the account with the
  built-in quote email (`templates/email/quote.md` in the vault replaces it), or its PDF is saved
  and the user's mail app opens. Quote numbers are their own series per company and year,
  `Q-01/2026`; a company's `[numbering] quote_pattern` changes how they read.
- The PDF is the invoice's, titled QUOTE, with Quote no. and Valid until, and no bank details.
- A sent quote can be marked **Accepted** or **Declined**; past its Valid until date and still only
  sent, the list shows it **Expired**.
- **Make invoice** (on a sent, accepted or invoiced quote) makes an invoice draft with its client,
  company, currency, tax, lines, notes and blocks, and opens it; the quote becomes **Invoiced** and
  its history names the draft. The invoice remembers which quote it came from.
- A quote is never money owed: it is left out of the dashboard, reports, VAT limits, statements,
  invoice numbers and the daily notification. A draft quote can be deleted; a sent one stays.
- Vault format 7: quotes live in `quotes/<day>-<client>.toml` (the file stays where it is once
  numbered); new keys `valid_until`, `quote`, and a company's `quote_pattern`.

## Out of scope

- Revising a sent quote into a new version; a quote's own number questions (the series simply
  starts at 1); a client accepting it online.
- Converting only part of a quote, or deposits.

## Done when

- Scenarios QUOTE-01 to QUOTE-08 hold, with tests seen failing first.
- e2e: a quote is made, sent to the e2e mail sink, accepted, and turned into an invoice draft;
  screenshots of the list, editor and PDF in light and dark.
