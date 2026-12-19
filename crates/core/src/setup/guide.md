# This folder is an invoicing vault

Plain-text data of a desktop invoicing app: companies, clients, services, invoices. People and AI
agents may read and edit these files; the app picks up the changes.

Format version: {version}

## Layout
- `vault.toml`: vault-wide settings (name, default terms, country groups).
- `identities/<slug>/identity.toml`: the user's own companies (who issues invoices), with logo files.
- `clients/<slug>.toml`: who gets invoiced.
- `services.toml`: things that are billed, with default rates.
- `tax.toml`: tax codes (VAT category, rate, the note printed when no VAT is charged).
- `schedules/<slug>.toml`: recurring invoices.
- `blocks/<slug>.toml`: reusable invoice content (payment instructions, purpose codes and the like).
  `auto = true` with a `[when]` (e.g. `country_groups = ["eu"]`) adds it to matching new invoices;
  a client lists others in `blocks` and leaves automatic ones out with `exclude_blocks`.
- `templates/`: PDF and email templates; `templates/pdf/labels/<language>.toml` gives a PDF's words in
  a language, `templates/email/<name>.<language>.md` an email in one. `output/`: generated PDFs.
- `drafts/<id>.toml`: invoices not issued yet. No number; they follow the current records.
- `invoices/<identity>/<year>/<number>.toml`: issued invoices, one file each, with everything they
  print copied in.
- `quotes/<id>.toml`: quotes, `kind = "quote"`, draft or sent. Never money owed; Make invoice in the
  app turns one into an invoice draft.
- `.duly/`: belongs to the app (trash, locks). Deleted files are kept in `.duly/trash/`.

## Rules for editing
- TOML, UTF-8. Keep `format_version` as it is; never raise it. Files with a newer version than the
  app supports are not opened.
- Money is in integer minor units with a currency: `rate = 30000` and `currency = "EUR"` is 300.00 EUR.
  Never write decimals for money.
- Dates are `YYYY-MM-DD`. File names are slugs: lowercase letters, digits and dashes. Records refer to
  each other by slug (`identity = "acme-studio"`).
- Only the app gives invoice numbers (issuing a draft): never write `number` or `[numbering]`.
  Invoices with `status` other than `draft` are issued: change them in the app only (`sent` ones are
  locked). Corrections are credit notes, made in the app.
- Never put passwords, tokens or API keys here: this folder is often synced. They live in the
  computer's keychain.
- You may add your own keys anywhere; the app keeps them. Comments are kept too.
- A file the app can't read is listed under Problems in the app and left unchanged. Fix the TOML
  and it is picked up again.
- To delete, move files into `.duly/trash/` rather than deleting them.

## Example: `clients/example-tech.toml`
```toml
format_version = {version}
name = "Example Technologies Ltd"
country = "GB"
address = ["1 Example Road", "EC1V 0AA London", "United Kingdom"]
currency = "EUR"
identity = "acme-studio"

[contacts]
to = ["accounts@example.com"]

[terms]
type = "net"
days = 21
```
