# F014 Dashboard

## Goal
One screen that says what needs doing and how money stands: weeks to bill, drafts to send,
invoices late or due soon, what each client owes, and the year so far.

## Approach
One Rust call (`dashboard::build`, today passed in) reads the invoice list, the payments and the
schedules; the screen (Overview, first in the sidebar, the start screen) only shows it. Actions
reuse the Schedules bill dialog and the send-several dialog. The month chart uses two validated
series colours (`--chart-billed`, `--chart-received`, both themes) and has a table view.

## Scope
- Per currency: owed, of that late, billed this year (sent invoices by issue date), received this
  year (payments by date).
- To do: schedules with periods to bill; drafts to send.
- Late (days late), due soon (next 14 days), owed by client.
- Billed and received per month, January to now.

## Out of scope (for now)
- Other years than the current one; filters; currency conversion.

## Scenarios
DASH-01 … DASH-05 (docs/product/behaviour/dashboard.md)

## Acceptance
- [x] Rust tests DASH-01, 02, 05 and an empty vault, mutation-checked.
- [x] UI tests DASH-03, 04 and the chart helpers, mutation-checked.
- [x] e2e flow `overview`, light and dark screenshots looked at.
