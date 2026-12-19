# Behaviour: what the app does, as scenarios

The living description of the app's behaviour, one file per area, in plain Given / When / Then.
Written so the user can read and correct it. Specs say what a feature adds; these files say what is
true now, and they keep growing as features land.

## Format
```
### VAULT-02 Hand-added fields survive edits · auto
Given …
When …
Then …
```
- **ID**: area prefix + number, never reused or renumbered. A removed scenario keeps its ID with
  status `retired` and a line saying why.
- **Status** after the `·`:
  - `auto`: a test proves it. The test has the comment `// scenario: VAULT-02` (Rust) or
    `// scenario: VAULT-02` (TS). `scripts/agent/test-rules.sh` fails if an `auto` scenario has no
    test, or a test names an unknown scenario.
  - `manual`: checked by hand or by the verifier agent in the running app. The feature's spec
    records when and by whom.
  - `planned`: agreed, not built yet (with the feature id).
  - `retired`: no longer true.
- Use the user's words (client, invoice, line, vault), not code names. One behaviour per scenario.

## Areas
- `vault.md`: storing data in the vault folder, safety, hand edits.
- `invoicing.md`: invoice content (blocks), issue and due dates, catch-up.
- `dashboard.md`: what to bill and send, who owes what, the year in numbers.
- `setup.md`: first run, creating, opening and switching vaults.
- `navigation.md`: back and forward, and the ? that explains a section.
- `agents.md`: the `duly` command and MCP server for AI agents.
- `companies.md`: the user's own companies (identities): details, images, bank accounts, numbering.
- `services.md`: the price list, client prices, what a line gets from a service.
- `tax.md`: tax codes, which code a line gets, a company's tax and VAT threshold.
- `placeholders.md`: `{{…}}` in numbers, file paths, emails and descriptions.
- `pdf.md`: an invoice as a PDF: preview, templates, where it's saved, export.
- `clients.md`: the clients the user invoices: details, contacts, defaults that differ, delete.
- `import.md`: past invoices from a spreadsheet, numbered and paid as they were.
- `payments.md`: marking invoices paid, part payments, overdue, what is owed.
- `quotes.md`: quotes sent before the work, accepted or declined, and turned into invoices.
- `languages.md`: the PDF and email in the client's language, with their date and number formats.
- `notifications.md`: the menu bar icon, opening at login, and the daily notification of what's due.
- `reports.md`: income, unpaid invoices by age, and tax for a period (F018, planned).
