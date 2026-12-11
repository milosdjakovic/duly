# blocks/<slug>.toml

A **block** is a named, reusable piece of invoice content: text, labeled fields, or both. Payment
instructions, purpose codes, "thank you" lines, legal lines that aren't about VAT, anything a
country, client or accountant wants on the invoice. **VAT notes are not blocks**: they come from
tax codes (`tax.md`, decision 0017), so the wording always matches the tax on the lines. Blocks are the escape hatch for invoice content: if the
app has no field for something, it can be a block. (Decision 0015, F031.)

```toml
format_version = 3
title = "Payment purpose code"      # name in the app
heading = ""                         # optional heading printed above the block
placement = "payment"                # from | to | before_lines | after_lines (default) | payment | footer
order = 10                           # order among blocks at the same placement (default 0)
auto = true                          # true: added to every new invoice that matches [when]
                                     # false (default): only when a client, schedule or invoice lists it
text = "For payments from abroad, please use purpose code 280."
source = ""                          # free note (e.g. who asked for it), not printed

[[fields]]                           # optional labeled values, printed as a small table
key = "purpose_code"                 # for placeholders; from the label when added, then kept
label = "Purpose code"
value = "280"

[when]                               # all optional; every condition given must hold
country_groups = ["eu"]              # client country is in one of these groups (vault.toml)
countries = []                       # client country is one of these (ISO 3166 alpha-2)
not_countries = ["RS"]
currencies = []
identities = []                      # issued by one of these identities
clients = []
tags = []                            # client or invoice has one of these tags
kinds = []                           # invoice | credit_note
```
A list that's empty or missing matches anything. Codes, currencies and tags match whatever their case. A group not in `[country_groups]` has no
countries. A rule key the app doesn't know makes the block never match automatically.

## Rules
- Text and field values may use placeholders (`{{client.name}}`, `{{invoice.number}}`…). Blocks are
  placeholders too: `{{blocks.<slug>.text}}`, `{{blocks.<slug>.fields.<key>}}` (emails, file names).
- **Choosing blocks for a new invoice:** every `auto` block whose `[when]` matches, plus the blocks
  listed by the client (`blocks = [...]`) and schedule, minus their `exclude_blocks` (leaving a
  block out wins over listing it), ordered by placement and then `order`. The invoice editor shows the result; the user can add, remove or
  edit any of them before sending.
- **Snapshot:** the invoice stores the rendered content (see `invoice.md`, `[[blocks]]`), so editing
  a block later never changes an existing invoice. Sent invoices are locked as usual.
- **One-off text:** an invoice can have its own blocks with no file behind them (no `slug`).
- Every block file also takes `custom` fields and unknown keys like any record.

## Country groups (vault.toml)
```toml
[country_groups]
eu = ["AT","BE","BG","HR","CY","CZ","DK","EE","FI","FR","DE","GR","HU","IE","IT","LV","LT","LU","MT","NL","PL","PT","RO","SK","SI","ES","SE"]
domestic = ["RS"]
```
Any names, any members. Used by blocks and anywhere else a rule needs "these countries".
Replaces v1's `note_groups` (README.md, Versions).

## Presets (shipped with the app, not in the vault)
Offered when setting up an identity or a client; picking one copies it into `blocks/` where the
user edits it. VAT wording presets are tax codes (`tax.md`).

| Preset | Text (starting point) |
|---|---|
| `payment-reference` | "Please quote {{invoice.number}} as the payment reference." |
| `thank-you` | "Thank you for your business." |
