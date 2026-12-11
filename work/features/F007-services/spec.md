# F007 Services, tax codes, client prices

## Goal
I keep a price list of services (name, unit, rate, currency, line text, tax), give clients their
own price for a service, and keep my tax codes as data: what each one means (category, rate,
note), which one each company uses, and whether it counts toward a VAT registration threshold.
Picking a service for a client gives an invoice line its description, unit, rate and tax code
(used by F009).

## Approach
Same shape as companies and clients: Rust owns models and file operations (load with a revision,
save against it), Svelte keeps a draft. `services.toml` and `tax.toml` are one file each, so the
revision is the whole file's. Tax per company and the threshold as data, country specifics only in
presets (decision 0020). Not: a "VAT registered" switch with built-in per-country behaviour.

## Scope
- Models `ServiceList` (`Service`, `ClientRate`) and `TaxFile` (`TaxCode`, `TaxWhen`); `Identity`
  gains `tax` and `tax_threshold`; `Client` gains `tax`. Fixture files round-trip unchanged.
- `services.rs`: list, load one (with its client prices), save one (slug from name, unique,
  never changed), delete (refused while a schedule uses it), `line_defaults(company?, client?,
  service)`.
- `tax.rs`: load the codes with warnings, save the whole file, presets by country, add presets,
  delete a code (refused while referenced), `resolve` (the chain in tax.md).
- UI: Services screen (list, search, form with client prices); Settings gains Tax (codes,
  default, presets, warnings); company form gains Tax (code, threshold); client form gains Tax
  and shows the client's prices.

## Out of scope
- The threshold meter and warnings (F032), invoice lines (F009), schedules (F013).

## Scenarios
SERVICE-01 … SERVICE-11 in `docs/product/behaviour/services.md`; TAX-01 … TAX-09 in
`docs/product/behaviour/tax.md`.

## Acceptance
- [x] Every SERVICE and TAX scenario `auto`, test-rules ok.
- [x] In the running app: add services, client prices, tax codes from presets; set the company's
      tax and threshold; the files match `docs/vault-format/` (dev driver, light and dark; the
      company's threshold was shown filled from the preset and not saved, it's the user's real company).
- [x] `line_defaults` gives description, unit, rate (client price first), currency, tax code.
- [x] `scripts/agent/check.sh` passes (cargo 204 ok, vitest 143 ok).

## Review focus
- One file for all services: saving one service must not drop or reorder others, their client
  prices or hand edits; a conflict when another service changed meanwhile.
- Tax code ids referenced elsewhere: renaming is impossible, deleting is refused while used.
- Money as integer minor units; currencies with 0 or 3 decimals.
- The chain order (decision 0020), unknown codes skipped.
- Presets copied, never linked: editing one doesn't change the preset.

## Plan
- [x] 1. Models + round-trip tests; docs (decision 0020, formats, behaviour) (9b27c55, cargo test → 181 ok).
- [x] 2. `tax.rs` + `services.rs` + tests; commands + bindings (cargo test → 200 ok, clippy ok).
- [x] 3. Settings → Tax screen; company and client tax fields (vitest → 129 ok).
- [x] 4. Services screen and form with client prices; client form shows prices.
- [x] 5. Docs, review (9 findings fixed test-first), running-app check, wrap.

## Docs to update
- vault-format service.md, tax.md, identity.md, client.md; glossary; behaviour README;
  architecture overview (services.rs, tax.rs).
