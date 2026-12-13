# Principles

Every feature is checked against these. If a design breaks one, write a decision record explaining why.

## 1. Escape hatches everywhere
Built-in options cover common cases. Every area also has a free-form way around them, so a
missing option is never a blocker.

| Area | Built-in | Escape hatch |
|---|---|---|
| Any record | Typed fields | Custom fields (label, value, type, show-on-PDF, position) |
| Company and client IDs | Country presets suggest labels | Any label and value, in any order |
| Payment details | Account presets (IBAN/SWIFT, USD wire) | Any label and value fields, free text |
| Invoice lines | Description, qty, unit, rate, tax, optional period | A plain "description + price" line; extra columns |
| Tax | Tax codes with standard categories, rates and generated VAT notes; presets per country | Own codes with any wording; per-line override |
| Text on the invoice | Blocks with presets (payment text, purpose codes), chosen by country group, client, currency | Own blocks with any text and fields at any placement; one-off text per invoice |
| Dates | Issue date + date of supply; issue-date rules and due-date terms | Any offset; every date editable before sending |
| Placeholders | Built-in ones | Every custom field is a placeholder too |
| PDF and email | Default templates | Templates are editable files in the vault, per client if needed |
| Numbering, file names, folders | Common patterns | Any pattern built from placeholders |
| Cadence | Weekly, monthly, quarterly, yearly | Custom interval, plus manual invoices |
| Organizing | Statuses | Tags |
| Before sending | Pre-filled values | Every value on an invoice is editable |
| Files | Written by the app | Readable and hand-editable; unknown keys are preserved |

Only these are required: identity name, client name, invoice number, dates, currency, one line.
Never make a country-specific field required.

## 2. The user owns the data
Plain files in a folder they chose. Readable without Duly. No account needed and no lock-in.
A vault server (decision 0031, later) is optional and the user's own, and a vault can always be
downloaded back as plain files with their git history.

## 3. Nothing irreversible happens without a click
Generated invoices are drafts. Sending is always a click on the user's machines, never automatic
(decision 0031); only a vault server may ever send on a schedule, and only if the user turns it on there.
The app may notify the user about what's due, nothing more.
Sent invoices are locked; corrections go through credit notes or a recorded unlock.

## 4. Safe on synced folders
Small files, atomic writes, conflict copies detected and shown. Never a database as the source of truth in the vault.

## 5. Secrets stay on the machine
Passwords and tokens go to the OS keychain, never into the vault. On a vault server they go to the
server's own encrypted store.

## 6. Native and theme-aware
Native window controls, never custom ones. Light and dark mode everywhere, following the system by
default (decision 0012). Colors only from design tokens, so both themes stay correct.
