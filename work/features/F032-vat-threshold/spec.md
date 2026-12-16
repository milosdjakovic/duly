# F032 VAT threshold (and a company's tax for home and abroad)

## Goal
See how close each company is to its VAT registration limit, counting only what the law counts,
and set a company's tax in plain words: one code for clients at home, one for clients abroad.

## Approach (decision 0026)
1. Company: `tax` (home) and `tax_abroad`; vault format v3, migration, `fixtures/vaults/v3-sample`.
   The chain uses the abroad code when the client's country isn't the company's. The company form
   shows "Clients in <country>" and "Clients abroad" (needs the company's country); presets add
   the codes to pick.
2. Invoice: `tax` names one code for all lines (under More), below a line's own.
3. `threshold::status(vault, today)`: per company with `[tax_threshold]`, the sum of line amounts
   (before tax) whose code counts, on sent, part paid and paid invoices by supply date in the
   window (rolling months up to today, or the calendar year), less credit notes. Invoices in
   another currency are listed, not added. Overview shows a bar per company, warns from 80 %.
4. US preset: no sales tax at home, outside US tax abroad.
5. Typed rates: replaced by F043's optional "what arrived" on a payment (decision 0029).

## Scenarios
TAX-11 … TAX-14 (docs/product/behaviour/tax.md)

## Acceptance
- [x] 1. Home and abroad codes; v3 format; tests mutation-checked.
- [x] 2. Invoice-wide code; tests mutation-checked.
- [x] 3. VAT limit on Overview; Rust and UI tests mutation-checked; e2e flow `vat limit`
  (shots looked at, light and dark).
- [x] 4. US preset (TAX-14).
- [x] Review (2026-12-09): fixes for the service-pinned code, the issued invoice's code, codes
  named as tax_abroad in use, date fallback, other-currency credit notes, the abroad select
  without a country, overflow, and odd v2 keys in the migration. All tested.
- [x] 5. Replaced by F043 (decision 0029): no exchange rates; a payment in another currency can
  record what arrived, optionally. Watching a limit is optional too (TAX-19, 2026-12-16).
