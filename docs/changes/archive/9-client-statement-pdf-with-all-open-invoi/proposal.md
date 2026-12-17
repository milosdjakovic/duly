# Client statement PDF with all open invoices

Issue: #9
Outcome: Done. A statement PDF per client and company, from the Clients menu.
Spec: docs/product/behaviour/payments.md, docs/architecture/pdf.md

## Problem

There is no single document listing what a client still owes; the user collects it from the
invoice list by hand when a client asks, or before a reminder.

## What changes

- On Clients, a client's ⋮ menu gets "Statement PDF": a PDF, saved into a folder the user picks,
  listing every sent invoice the client still owes something on: number, issue date, due date,
  total, still owed, and how many days late; then what is owed in all per currency, and of that
  what is late.
- It is from one of the user's companies: their details, logo, paper size and bank account come
  from the latest open invoice's company as it printed. A client owed to from two companies gets
  one entry per company in the menu.
- The built-in template can be replaced, like the invoice's: `templates/pdf/statement.typ` in the
  vault is used instead when it is there.
- Dates are written as the client's invoices write them (the client's date format, else the vault's).

## Out of scope

- Emailing the statement (it can be attached by hand); paid invoices, or a full account history.
- A preview inside the app.

## Done when

- Scenarios PAY-13 to PAY-16 hold, with tests seen failing first.
- e2e saves a statement for the sample client and checks its text; screenshots of the menu.
