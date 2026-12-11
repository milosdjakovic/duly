# Glossary

- **Vault**: the user-chosen folder holding all Duly data as plain files. Can live in a synced folder.
- **Damaged vault**: a folder with the vault's folders (clients, invoices…) whose `vault.toml` is missing or unreadable. The app shows what it found and offers Repair.
- **Agent guide**: `AGENTS.md` in the vault, telling AI agents what the folder is and the rules for editing it. The app keeps its own section current; the rest is the user's.
- **App config**: per-machine settings in the OS config folder (current vault, recent vaults, window). Not synced.
- **Identity**: one of the user's own companies (the "FROM" side). A vault can hold several. The
  app calls it a **company** ("Companies", "New company"); files keep the name `identities/`.
- **Default company**: the company used when a client or invoice names none (`default_identity` in
  `vault.toml`). The first company added becomes it.
- **Client**: who is billed (the "TO" side), one file in `clients/`. Empty fields use the
  user's defaults; "Billed from" names the company that invoices them (none = the default company).
- **Service**: a price-list entry (e.g. "Software Development Services", 300 EUR per week).
- **Line**: one row on an invoice. Has a description and an amount. May have qty × rate, tax, and a period.
- **Period**: a date range (start, end) that a line or invoice covers. Optional: body-of-work lines have none.
- **Schedule**: a recurring billing definition: client, cadence, lines, last billed period.
- **Cadence**: how often a schedule repeats (weekly, monthly, …, or a custom interval).
- **Catch-up**: generating all unbilled periods of a schedule at once.
- **Block**: a named piece of invoice content (text and/or labeled fields) placed on the PDF, e.g. a VAT note. Added automatically by rules or by hand.
- **Country group**: a named list of countries (e.g. eu) used by blocks and rules.
- **Issue date**: the day an invoice is made. **Date of supply**: when the work was done (with a period, the period end); printed when it differs.
- **Issue-date rule**: how a generated invoice's issue date is chosen (generated on by default; period end etc. for backdating), plus an offset.
- **Tax code**: a named tax treatment: VAT category (standard codes S, Z, E, AE, K, G, O…), rate and, if no VAT is charged, the reason note printed on the invoice.
- **Tax preset**: a ready-made tax code for a country (e.g. Serbia's "not in the VAT system"), copied into `tax.toml` and edited there. A starting point, not legal advice.
- **VAT registration threshold**: the turnover above which a company must register for VAT, set per company (amount, currency, rolling or calendar-year window). Each tax code says whether its invoices count toward it.
- **Client price**: a client's own rate for a service, overriding the service's rate on that client's lines.
- **Placeholder**: `{{…}}` text replaced when rendering descriptions, emails, file names, numbers.
- **Custom field**: a user-defined label and value on any record, usable on the PDF and as a placeholder.
- **Payment account**: a set of payment fields (bank, IBAN, SWIFT…) of an identity, chosen by currency.
- **Terms**: how the due date is computed (net N days, due on receipt, end of month + N, fixed date).
- **Status**: draft, sent, partially paid, paid, overdue (computed), cancelled.
- **Credit note**: a document, numbered with the client's invoices, that takes an amount off a sent
  invoice (part of it or all), lowering what it's owed.
- **Minor units**: an amount in cents (integer). 300.00 EUR is stored as 30000.
- **Block**: a reusable piece of invoice content (text and labeled values) in `blocks/`, placed somewhere on the invoice; automatic by rules or added per client.
- **Country group**: a named list of countries in `vault.toml` (e.g. `eu`) that block rules use.
