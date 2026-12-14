# F018 notes
- 2026-12-14: Spec written; waiting for the user's read before step 1.
- 2026-12-14: Ruling: Tax groups by category and rate, not by code: invoices round tax per rate,
  so per-code tax would not add up to what was printed; each row names the codes that gave it.
- 2026-12-14: Ruling: Unpaid is as of today and ignores the period (what is owed is owed); the
  screen hides the period on that tab. An "as of" date picker can come later.
- 2026-12-14: Ruling: the CSV lives in `reports::csv` (beside what it prints), using `export`'s
  `plain` and `field`.
- 2026-12-14: Test invoices written by hand must carry `[totals]` and `[[tax_summary]]` as sending
  stores them; the card and the tax summary read those for a sent invoice.
- 2026-12-14: Found on the way: `ui-only.test.ts` missed a `<button` ending its line; four raw
  buttons had slipped by (Settings and send dialog tabs, sidebar items, currency chips). Fixed with
  `Tabs`, `Chip`, `SidebarItem` in `$lib/ui`; the rule test was seen failing on them first.
- 2026-12-14: The screenshots showed Unpaid's headings and amounts running together; the e2e flow
  now checks the headings keep 8 px apart (seen failing at -1 px) and amounts stay on one line
  (that check not seen failing: the wrapped build was gone by then).
- 2026-12-14: Opening Invoices from Reports with a long client name wraps the Client filter to three
  lines (InvoiceFilters, w-40). Older than F018; left as it is.
- 2026-12-14: Review (no blockers) fixed: lines with no tax code now count in Tax as "No tax code"
  (they aren't in an invoice's tax summary); rates show their category; Unpaid's Invoices button
  hands over the company too; rows are keyed by client file name, so two clients of one name stay
  apart; a tab's result is tied to the filter it was asked for (no old rows, no CSV of other
  numbers, while a reload is out); refused navigation drops the filters handed to Invoices.
  New tests seen failing on the old code (an invoice without a due date was already right).
