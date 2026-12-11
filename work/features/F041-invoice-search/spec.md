# F041 Finding invoices: palette words and a filter row

## Goal
Find an invoice by month, status or amount from the palette, and narrow the Invoices list with a
row of filters instead of a search box.

## Approach
- Palette (`palette/search.ts` plus a small query parser, `palette/query.ts`): a month
  ("2026-02", "feb 2026", "february"), a status word ("unpaid", "outstanding", "overdue",
  "draft", "sent", "paid", "cancelled") and an amount ("250", "250.00") narrow invoices; the rest
  of the query matches names as now. "acme unpaid march" works.
- Invoices list: the search box becomes a filter row: client, company (when more than one),
  status, date (Any, This month, Last month, This year, Last year, Custom range with two date
  fields), amount from and to. Filters combine; a Clear
  button resets them. Filtering happens on the list already loaded.
Not: a Rust search (lists are loaded already, hundreds of rows).

## Acceptance
- [x] ⌘K "2026-02" lists that month's invoices; "unpaid" lists outstanding ones; "250" an amount.
- [x] The Invoices list has no search box; its filters narrow the list and combine; Clear resets.
