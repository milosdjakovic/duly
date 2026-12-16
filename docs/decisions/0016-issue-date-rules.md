# 0016 Issue date as a layered rule, with a number-order check
Status: Superseded by 0018-supply-date
Date: 2026-12-07

**Context:** The first user dates generated invoices on the last day of the period, also when
catching up weeks later. Whether backdating is acceptable differs by country, accountant and
bookkeeping. Backdating can also put invoice numbers out of date order (a one-off invoice dated
today gets #40, then a catch-up invoice dated last month gets #41), and makes due dates already past.

**Options:** always today; always period end; a rule with an override, plus safeguards.

**Decision:** a rule (`docs/vault-format/schedule.md`): `period_end` | `period_start` |
`next_period_start` | `generated_on`, plus `offset_days`, resolved invoice → schedule → client →
identity → vault. Defaults: `period_end` for schedules (the user's practice), `generated_on` for
one-off invoices. Every date stays editable until sending; the invoice records which rule set it.
Safeguards:
- number-order check per identity: `numbering.chronological = "warn"` (default) | `"strict"` | `"off"`;
- `terms.from = "issue_date" | "generated_on"`, so backdated invoices needn't be overdue on arrival.

**Consequences:** the catch-up review screen (F013) shows the computed dates and any order warning
before numbers are assigned. No legal judgement is built in; the user's rule decides.
