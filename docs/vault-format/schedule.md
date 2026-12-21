# schedules/<slug>.toml

Recurring billing. Behavior is described in `architecture/scheduling.md`.

```toml
format_version = 9
name = "Example Tech, weekly"      # optional, shown in the app
client = "example-tech"
identity = "acme-studio"           # optional, defaults to the client's identity
active = true

cadence = "weekly"                 # weekly | biweekly | monthly | quarterly | yearly | none (made on demand); custom planned
# Periods follow from starts_on: weekly starts on its weekday, monthly on its day of month.
period_display = "workweek"        # full | workweek
starts_on = "2026-01-05"           # first period start
last_billed_until = "2026-09-04"   # updated when invoices are created
include_current_period = false

[issue_date]                       # optional; falls back to client → identity → vault
rule = "generated_on"              # generated_on (default) | period_end | period_start | next_period_start
offset_days = 0                    # added to the rule's date, may be negative
# issue_date = "period_end"        # short form, same as rule = "period_end"
# The period end goes into supply_date either way (invoice.md), so nothing needs backdating.
combine = false                    # false: one invoice per period; true: one invoice, a line per period
mode = "draft"                     # draft | send: kept for a vault server (decision 0031); the app never sends by itself

[terms]                            # optional override
type = "net"
days = 21
from = "issue_date"                # issue_date | generated_on: matters only with a backdating rule

blocks = ["payment-reference"]     # blocks to add besides the automatic ones (blocks.md)
exclude_blocks = []

[[lines]]
service = "software-development"   # optional; fills description, rate, unit, tax
description = "Software Development Services ({{period.start}} - {{period.end}})"
quantity = 1                       # number, or "ask" (entered per period when billing)
# rate = 30000                     # optional override
```

## What the app uses now (F013)
- `name`, `client`, `identity`, `active`, `cadence`, `period_display`, `starts_on`,
  `last_billed_until`, `include_current_period`, `combine`, `currency`, `blocks`,
  `exclude_blocks`, `notes` (printed after the lines), and `[[lines]]` with `service`,
  `description`, `quantity` (a number, or `"ask"`), `unit`, `rate`.
- `quantity = "ask"`: Bill asks it for each period; one left empty makes the line with no quantity
  (amount 0), to fill in on the draft. A schedule without periods always leaves it to the draft.
  Any other text is refused when the file is read.
- Still kept but not used yet: `[issue_date]`, `[terms]`, `mode`.
- An invoice a schedule made names it: `schedule = "<slug>"` (invoice.md).
