# F018 Reports

## Goal
The user sees their income, their unpaid invoices by age, and their tax for any period, per
company and client, and saves each report as CSV for their accountant.

## Approach
A new section, Reports, with three tabs: Income, Unpaid, Tax. One row of filters at the top:
period, company, client. Each report is a pure function in the core (`crates/core/src/reports/`)
over the invoices in the vault; the screens only show what it returns. Read only: no report
changes a file.
- Rejected: more cards on Overview. Overview answers "what now"; reports answer "how did the
  period go", with a period the user picks. Overview keeps its cards.
- Rejected: one report with every column. Three short tables read better than one wide one.

## Rules (the same as Overview, so the numbers agree)
- **Counted invoices:** sent, part paid and paid. Not drafts, issued but not sent, or cancelled.
- **Billed:** by issue date. A credit note takes its amount off, on its own issue date.
- **Received:** payments by their own date.
- **Currency:** a total per currency, never converted. A company that bills in EUR and RSD gets
  two rows. (Conversion is F032 step 5, and only for the VAT limit.)
- **Amounts:** minor units from the core; the screen formats them with the shared helper.

## The three reports
1. **Income.** Billed and received for each month of the period, then for each client. Both
   columns show, so the user needs no choice between "invoiced" and "paid" income.
2. **Unpaid.** The invoices not paid in full, today. The period doesn't apply: what is owed is
   owed whenever it was billed. For each client,
   what is owed in five groups: not due yet, 1 to 30 days late, 31 to 60, 61 to 90, more than
   90. A total row per currency. Each client row has a button that opens Invoices filtered to
   that client's unpaid invoices.
3. **Tax.** For each company and tax rate (category and rate, as the invoices print them, since
   tax is rounded per rate): the codes that gave it, the number of invoices, the amount before
   tax, and the tax. By date of supply, as the VAT limit counts (decision 0020). Codes with no tax (exempt,
   reverse charge, not VAT) show too: accountants need those amounts.

## Scope
- The Reports section: last in the sidebar, so ⌘1 to ⌘6 keep their sections; ⌘7 opens it.
- Filters: period (this month, last month, this quarter, last quarter, this year, last year, or
  two dates), company, client. Default: this year, all companies, all clients.
- Save as CSV, one button per tab, with the columns as shown.
- The `duly` command: `duly report --kind income|unpaid|tax [--from --to --company --client --format csv]`, read only, for agents (AGENT-12).
- A ? in the corner says what each tab counts and by which date.
- An empty period says only that there's nothing in it.

## Out of scope
- Exchange rates and converted totals (F032 step 5).
- Reports as PDF; charts beyond the bars Overview has.
- Expenses, profit, or income tax: the app holds only what the user bills.

## Scenarios
REPORT-01 to REPORT-08 in `docs/product/behaviour/reports.md` (planned).

## Acceptance
- [x] Every REPORT scenario has a test (`// scenario: REPORT-xx`), mutation-checked.
- [x] For this year, Income's totals equal Overview's billed and received, per month (one test over
      the sample vault).
- [x] The CSV opens in a spreadsheet with the same numbers as the screen.
- [x] e2e flow `reports` (filters, each tab, CSV), screenshots looked at in light and dark.
- [x] `scripts/agent/check.sh` passes; the reviewer role has run (no blockers; its fixes are in).

## Review focus
- A credit note counted twice, or in the wrong period.
- An invoice paid in part: in Unpaid with only what is still owed, and its payments in Income.
- The day an invoice becomes late: due today is "not due yet"; the day after is 1 day late.
- A period that starts or ends mid-month: months cut to the period, not whole.
- Overview and Reports disagree on any number for the same year.

## Open questions (for the user's accountant; the defaults above stand until they answer)
1. Tax by date of supply, or by issue date? (Default: date of supply.)
2. Unpaid groups of 30 days: the usual ones, or others?
3. Any column the accountant wants in the CSV that isn't here?

## Plan
- [x] 1. Behaviour file `reports.md`, scenarios REPORT-01 to REPORT-08 (planned).
- [x] 2. Core: `reports::income`, with the Overview agreement test.
- [x] 3. Core: `reports::unpaid`.
- [x] 4. Core: `reports::tax`.
- [x] 5. CSV for each, in `reports::csv` (cargo test -p duly-core reports:: → 11 passed; 6 mutations caught).
- [x] 6. Commands and bindings; the `duly report` command (AGENT-12, mutation-checked).
- [x] 7. Screens: the section, filters, three tabs, ?, empty state; `Tabs`, `Chip`, `SidebarItem` added to
      `$lib/ui` and the showcase (Reports.test.ts 6 passed, 2 mutations caught).
- [x] 8. e2e flow `reports` (Overview agreement, Unpaid to Invoices, CSV, column gaps); e2e 39/39;
      screenshots looked at in light and dark.
- [x] 9. Docs: overview.md (module), behaviour README (area).

## Docs to update
- `docs/architecture/overview.md` (the `reports` module).
- `docs/product/behaviour/README.md` (the new area).
