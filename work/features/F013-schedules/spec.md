# F013 Schedules

## Goal
I bill a client every week (or month) without retyping the invoice: the app shows the weeks not
billed yet, makes a draft for each (or one for all), and I check and send them. An invoice I only
make now and then is a schedule too.

## Approach
A schedule is the invoice's template: client, lines (a service or my own text with
`{{period.start}}`), how often, from when. Period math is pure (`periods.rs`, today passed in);
generating writes drafts through the invoice code, so they follow every rule a hand-made draft
does. Drafts get their issue date when sent, so catch-up is never backdated (decision 0018).

## Scope
- Cadences weekly, biweekly, monthly, quarterly, yearly, and none (on demand).
- To bill: periods over since `last_billed_until`; option to bill the period under way.
- Bill: choose among the periods to bill; a range by hand; the next one now.
- Combine: several periods in one invoice, a line each.
- Week shown Monday to Friday.
- Sending several drafts in one email (one client), or one email each.

## Out of scope (for now)
- Issue-date rules, terms.from and the number-order check (SCHED-02, SCHED-03).
- Custom cadences; sending automatically (mode = "send").

## Scenarios
SCHED-01, SCHED-04 … SCHED-12 (docs/product/behaviour/invoicing.md)

## Acceptance
- [x] Rust tests, mutation-checked.
- [x] UI test SCHED-08 and draft tests, mutation-checked.
- [x] e2e: add a schedule, bill weeks, see drafts; light and dark.
- [x] Send several drafts in one email or one each (SCHED-10, SCHED-11).

## Plan
- [x] 1. Model, periods, generate, commands, Schedules screen.
- [x] 2. e2e flow.
- [x] 3. Send several invoices at once.
- [x] 5. Quantity asked when billing (SCHED-12), 2026-12-09.
- [x] 4. Review (2026-12-09): fixed a monthly period trimmed to weekdays, Bcc dropped in one
  email, a recording error losing the report, untested send loops, unreached drafts not
  reported, all drafts ticked by default; and the nits.
