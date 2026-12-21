# clients/<slug>.toml

```toml
format_version = 9
name = "EXAMPLE TECHNOLOGIES LTD"
country = "GB"
address = ["1 Example Road", "EC1V 0AA London", "United Kingdom"]
ids = [
  { label = "Company registration no.", value = "00000000" },
]
identity = "acme-studio"               # which of your companies bills them
currency = "EUR"
tax = "eu-reverse-charge"              # optional tax code for this client; none = automatic (tax.md)
language = "sr"                        # of what they receive: PDF words, emails, month names
date_format = "DD.MM.YYYY."            # optional override
number_format = "1.234,56"             # v8, optional: how amounts print; none = their language's
via_external_system = false            # true = invoiced elsewhere (e.g. national e-invoicing); Duly only tracks
tags = ["retainer"]
notes = "Thank you for your business."  # printed after the lines, after any blocks there
blocks = ["thank-you"]                 # blocks to add besides the automatic ones (blocks.md)
exclude_blocks = []                    # automatic blocks to leave out for this client

[contacts]
to  = ["accounts@example.co.uk"]
cc  = []
bcc = []

[numbering]                            # this client's series, e.g. EX-01/26 (decision 0022)
scope = "client"
prefix = "EX"                          # 2–4 letters or digits, unique among the company's clients

[terms]
type = "net"
days = 21

[pdf]
template = "default"
mode = "simple"                        # simple (description + price) | detailed (qty, rate, tax)
payment_account = "eur"                # optional pin
output = "/path/to/My Drive/{{year}}/Invoices/{{client.slug}}-{{year}}-{{seq}}.pdf"

[email]                                # overrides the company's [sending] (F011)
template = "example-weekly"            # templates/email/<name>.md
account = "work-gmail"                 # an [[email_accounts]] id in vault.toml

[[custom]]
label = "PO number"
value = "PO-88231"
show_on_pdf = "to"
```

Only `name` is required. Empty or missing means "use my defaults": currency from the company,
terms from the company or `vault.toml`, the company's number counter. Blocks for their country
and the rest come from `blocks/` (automatic ones apply unless excluded here). Without `identity` the client is billed from the default company.

The app edits: name, country, address, ids, identity, currency, notes, blocks, exclude_blocks, tags, `[contacts]`,
`[numbering]` (`scope = "client"` and `prefix`), `[terms]` days, `[[custom]]`. The app reads
`[pdf]` (template, mode, output) and `[email]` (account, template) for the client's invoices. The other keys are kept as written
until their feature adds them to the form.
