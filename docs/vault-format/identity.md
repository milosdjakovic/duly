# identities/<slug>/identity.toml

One of the user's own companies (the FROM side). Logo and signature files sit next to it.

```toml
format_version = 9
name = "ACME STUDIO DOO"
display_name = "Acme Studio"           # optional, for UI and emails
country = "RS"
address = ["Example Street 1", "11000 Belgrade", "Serbia"]   # free-form lines
email = "billing@example.com"
logo = "logo.svg"                      # relative to this folder
signature = "signature.png"            # optional image; text signature below
signature_text = """
**Jane Doe**
Acme Studio · [example.com](https://example.com)
{{logo}}
"""
default_currency = "EUR"
paper = "us-letter"                    # optional, v5: the PDF's paper, a4 | us-letter; none = A4
tax = "rs-not-vat-registered"          # optional: code for clients at home (all clients without
                                       # tax_abroad); none = automatic (tax.md)
tax_abroad = "rs-services-abroad"      # optional, v3: code for clients in another country

ids = [                                # ordered, any labels; country presets only suggest
  { label = "Company registration no.", value = "12345678" },
  { label = "Tax identification no.",   value = "987654321" },
]

[numbering]                            # default; clients can override
pattern = "{{prefix}}-{{seq}}/{{yy}}"  # e.g. EX-01/26
prefix = "AS"                          # used when counting per company
scope = "client"                       # identity | client  (whose counter; decision 0022)
reset = "yearly"                       # yearly | never
seq_padding = 2                        # minimum digits: 01 … 99, 100
quote_pattern = "Q-{{seq}}/{{year}}"   # optional, v7: how quote numbers read; none = this, padded
                                       # to 2 (Q-01/2026). Its own series per company (and year)

[terms]                                # optional override of vault terms
type = "net"
days = 21

[[tax_thresholds]]                     # optional, any number: VAT registration limits (Overview shows each)
amount = 800000000                     # minor units of `currency`: 8,000,000.00
currency = "RSD"
window = "rolling"                     # rolling (`months` up to today) | calendar-year | previous-year
months = 12
basis = "paid"                         # paid (payments by their date) | supplied (invoices by date of supply, the default)
label = "Last 12 months"               # optional: a name, when there's more than one

[sending]                              # how invoices from this company are emailed (F011)
account = "work-gmail"                 # an [[email_accounts]] id in vault.toml; none = the first
template = "default"                   # templates/email/<name>.md; none = the bundled default

[[payment_accounts]]                   # chosen by invoice currency; client or invoice can pin one
id = "eur"
currencies = ["EUR"]
fields = [
  { label = "Bank",  value = "Example Bank" },
  { label = "IBAN",  value = "XX00 0000 0000 0000 0000 00" },
  { label = "SWIFT", value = "EXAMRSBG" },
]

[[payment_accounts]]
id = "usd"
currencies = ["USD"]
fields = [
  { label = "Bank",              value = "Example Bank" },
  { label = "IBAN",              value = "XX00 0000 0000 0000 0000 11" },
  { label = "SWIFT",             value = "EXAMRSBG" },
  { label = "Intermediary bank", value = "Example Correspondent NY, SWIFT EXAMUS33" },
]

[[custom]]                             # your own fields (custom-fields.md)
key = "vat_office"
label = "VAT office"
value = "Example Office 3"
type = "text"
show_on_pdf = "from"
```

## Rules
- Only `name` is required. The folder name (slug) comes from the name when the company is created
  and never changes, because clients and invoices refer to it.
- `logo` and `signature` are files in this folder (PNG, JPG or SVG), copied in by the app. A
  replaced or removed image goes to the vault's trash.
- `signature_text` is the email signature, in Markdown with each line kept (HTML in it stays text).
  `{{logo}}` and `{{signature_image}}` put those images where they stand; without them the logo
  is at the top of the email and the signature image under the text. Emails only, not PDFs.
- `paper` is the paper of the company's invoice PDFs, a Typst paper name. The app offers `a4`
  and `us-letter`; another Typst name typed by hand (`us-legal`, `a5`) works and shows in the
  form as it is, and one Typst doesn't know stops the PDF with a message naming this file. None
  means A4, and choosing A4 in the form writes none. Issuing an invoice copies it into the
  invoice's snapshot, so changing it later changes drafts and new invoices only.
- **Payment accounts:** an invoice uses the first account listed for its currency; a client or an
  invoice can pin another one by `id`. Several accounts may take the same currency.
- **Numbering:** `pattern` uses placeholders (`{{prefix}}`, `{{seq}}`, `{{year}}`, `{{yy}}`).
  With `scope = "client"` each client has its own series under its prefix, reset yearly
  (decision 0022). The app offers "EX-01/26" (per client: `{{prefix}}-{{seq}}/{{yy}}`, padding 2),
  "AS-1/2026" (`{{identity.prefix}}-{{seq}}/{{year}}`), "2026-001"
  (`{{year}}-{{seq}}`, padding 3) and "AS-2026-0001" (`{{identity.prefix}}-{{year}}-{{seq}}`,
  padding 4), or a custom pattern.
- **Custom fields** print `from` (with the company's details) or `footer`; other placements are kept
  if typed by hand.
- **Tax (decision 0026):** `tax` names the code in `tax.toml` for clients in the company's
  country, `tax_abroad` the one for clients in any other country (step 5 of the chain in tax.md).
  Without `tax_abroad`, `tax` is for every client; a client with no country is at home. Leave
  both out to let the rules by country decide. `[[tax_thresholds]]` only record the limits;
  codes say what counts toward it.
- The default company is `default_identity` in `vault.toml`.

Presets when adding an account: IBAN/SWIFT, USD wire (adds intermediary fields), custom.
