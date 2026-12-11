# F043 VAT limits: what was paid, several limits, presets by country

## Goal
Watch a VAT registration limit the way the law counts it: for some countries the money received
in the last 12 months, with no start date; for others a calendar year, or last year and this year
together. Invoices in another currency count by what actually arrived, typed with the payment:
no exchange rates.

## Approach (decision 0029)
1. Format v4: a company's `[tax_threshold]` becomes `[[tax_thresholds]]`, a list. Each limit:
   `amount`, `currency`, `window` (`rolling` with `months`, `calendar-year`, `previous-year`),
   `basis` (`paid`: payments by their date; `supplied`: invoices by supply date, as before) and
   an optional `label`. Migration: the table becomes a list of one with `basis = "supplied"`, so
   it counts what it counted.
2. A payment may record what arrived in another currency: `received` (minor units) and
   `received_currency`. Paid basis: a payment in the limit's currency counts its amount; one in
   another currency counts `received` when that is in the limit's currency, else it's listed as
   missing what arrived. Only the share of the invoice whose tax codes count is added
   (payment × counted lines ÷ invoice total); credit notes don't change what arrived.
3. Presets by the company's country, starting points to check: RS 8,000,000 RSD, rolling 12
   months, paid; GB 90,000 GBP rolling 12 months, supplied; DE 25,000 EUR last year and
   100,000 EUR this year, supplied; HR 60,000 EUR last year and this year, supplied.
4. Company form: a list of limits (add, remove, preset), each with amount, currency, period and
   what counts. Payment dialog: "Arrived in <currency>" when the invoice's currency isn't the
   company's limit currency. Overview: a bar per limit, with the payments missing what arrived.

## Scenarios
TAX-15 … TAX-18 (docs/product/behaviour/tax.md)

## Acceptance
- [x] 1. v4 format and migration; fixtures v4-sample; tests seen failing first.
- [x] 2. Paid basis with received amounts; share of counted lines; credit notes.
- [x] 3. Presets for RS, GB, DE, HR.
- [x] 4. Company form, payment dialog, Overview; vitest and an e2e flow, shots looked at in light
  and dark.

## Checked
- Rust: migration, paid basis, two limits, presets, received on payments; the paid share and
  received branch mutation-checked. Vitest: company form, payment dialog, Overview. e2e `vat limit`
  (shots looked at, light and dark).
- Codes decide what counts: "Services abroad" doesn't count in the RS preset, so foreign clients'
  payments add nothing unless that code counts. For the user to check with their accountant.
