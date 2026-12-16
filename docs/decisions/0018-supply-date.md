# 0018 Date of supply separate from issue date; catch-up issues today
Status: Accepted
Date: 2026-12-07
Note: supersedes 0016

**Context:** 0016 kept backdating as the default for schedules (issue date = period end). Invoices
can instead carry the date of supply separately (EU VAT Directive art. 226(7); Serbian "datum
prometa"), which records when the work happened without backdating.

**Options:** backdate by default with a number-order warning (0016); issue today with the period as
the date of supply, backdating available as a rule.

**Decision:** the second. Invoices have `issue_date` and `supply_date` (period end by default,
printed with the period when it differs). Issue-date rule default is `generated_on` everywhere;
`period_end`, `period_start`, `next_period_start` and `offset_days` remain for bookkeeping that wants
them. The number-order check (`warn` | `strict` | `off`) and `terms.from` stay as safeguards for
those rules.

**Consequences:** numbers follow dates; nothing is overdue on arrival; the first user's invoices
change from "dated the period end" to "issued today, supply date = period end" unless they set
`period_end`. The catch-up review screen (F013) shows both dates.
