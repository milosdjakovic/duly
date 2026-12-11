# services.toml

The price list. One file, because it's small and edited together.

```toml
format_version = 3

[[services]]
slug = "software-development"    # id: from the name when created, never changed (schedules use it)
name = "Software Development Services"
description = "Software Development Services ({{period.start}} - {{period.end}})"  # default line text
unit = "week"                    # hour | day | week | month | item | fixed | any free text
rate = 30000                     # minor units; none = typed on each line
currency = "EUR"                 # needed with a rate; none (no rate) = the invoice's
tax = "rs-services-abroad"       # optional tax code id (tax.md); none = automatic

[[services]]
slug = "product-development"
name = "Product Development Services"
unit = "fixed"
currency = "EUR"

[[client_rates]]                 # a client's own price for a service
client = "example-tech"
service = "software-development"
rate = 25000
currency = "EUR"                 # none = the service's currency
```

## Rules
- Only `slug` and `name` are required. Description, unit, rate, currency and tax are defaults for
  a line; every line value stays editable on the invoice.
- A line picking a service gets its `description` (else its name), unit, rate, currency and tax;
  a `[[client_rates]]` entry for the invoice's client and the service replaces rate and currency.
  A rate and its currency go together: an entry with a rate uses its own currency, else the
  service's; an entry that only names another currency gives no rate (typed on the line).
- A rate is in minor units of its currency (ISO 4217), so a rate always has a currency, its own or
  the service's. The app asks for one; a file without it leaves the line's rate empty.
  One entry per client and service: the first one counts.
- The app edits every key above. Unknown keys, in the file or in an item, are kept.
- A line on an invoice doesn't have to use a service. Free-form lines are always allowed.
- Invoices copy what they use, so editing or deleting a service never changes an invoice.
