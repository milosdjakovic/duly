# Product overview

## What Duly is
A desktop invoicing app for freelancers and small companies who bill clients across countries.
The data is a folder of plain files the user owns and can sync with any service.

## Core jobs
- Keep **identities** (your own companies), **clients**, **services** (price list) and **schedules**.
- Create invoices:
  - **One-off**: fill in, send. Lines are either a time frame
    ("Product Development Services (01/09/2026 - 30/09/2026)") or a body of work ("Website redesign").
  - **Recurring**: a schedule (weekly, monthly, custom) generates them, including
    **catching up** on missed periods in one batch, each with the right dates and number.
- Render a PDF (Typst) that looks like the user's existing invoices; save it where they want.
- Email it from the user's own account with per-client templates, logo and signature.
- Track payments, due dates and overdue invoices; send reminders.
- Dashboard: to bill, drafts, overdue, awaiting payment, coming up, totals.
- Export: CSV, backup zip, PDFs for a date range. Import past invoices once, from a CSV.

## Typical user (the first one)
- Company outside the EU billing clients in the EU, UK and USA (and later Canada, UAE…),
  mostly in EUR. Domestic invoices go through the national e-invoicing system, not Duly.
- One weekly client with a fixed amount per week, plus one-off invoices for other clients.
- Often falls behind and generates several weeks of invoices at once.
- Has dated invoices on the last day of the period; the app issues them on the day they are made
  and prints the period as the date of supply instead (decision 0018); backdating is planned as an option.
  Terms are e.g. net 21 days.

## Non-goals
Bookkeeping or ledgers, expenses, inventory, client portals, team accounts.
Duly exports data for accountants instead.

## First version (MVP)
Done when the first user can run their invoicing in it for real, installed like any app:
- Companies, clients, services, tax (home/abroad, VAT limit), invoices with PDF and email,
  payments, cancel/unlock, credit notes, Overview, CSV import (F005–F014, F031, F032, F035, F036).
- Schedules, with a quantity asked per period when billing (F013).
- Reminders for late invoices (F016).
- Exports for the accountant and a backup that restores; sync conflict copies (F017).
- Appearance: light, dark or system (F029).
- Agents: the command-line tool and MCP server (F033); vault history in git (F034); importing past
  invoices from any source with a checked CSV, each step in the history (F045).
- An installable macOS app, built by CI for macOS, Windows and Linux (F020).

Left out for good: PDF import (F015; the CSV import covers it) and exchange rates for the VAT
limit (F032 step 5; a payment in another currency records what arrived instead, decision 0029).

## Since the first version
- Reports: income, unpaid invoices by age, tax per rate, as CSV (0.2.0).
- Quotes that turn into invoices; client statement PDFs; a client's language, date and number
  format, with Settings → Languages; US Letter paper; a copy of sent mail in the Sent folder;
  a menu bar icon, opening at login and a daily notification of what is due (0.3.0).
- Payments from a bank statement CSV, one payment paying several invoices, the statement kept as
  proof (0.4.0).

## Planned
The backlog is the GitHub issues labelled `next`, `later` and `maybe`: among them Gmail and
Microsoft sign-in for sending, e-invoicing formats (Peppol, Factur-X), PDF themes, payment links,
schedule issue-date rules, signed builds with updates, and the vault server (decision 0031), which
alone may ever send by itself.
