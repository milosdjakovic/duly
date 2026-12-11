# F008 Placeholders: the {{…}} engine

## Goal
Text the user writes (invoice number patterns, file paths, email text, line descriptions) can hold
`{{placeholders}}` that fill in from the vault, client, company, invoice and period, with date
formats in the client's language. Missing values never break anything: they come out empty with a
warning the screens can show.

## Approach
A small hand-written renderer over a context built from typed records (`placeholders::Facts`).
- Rejected: a template crate (Tera, Handlebars). Their syntax, escaping and errors differ from the
  documented `{{path | filter:"arg"}}`, and a failed render must never stop an invoice.

## Scope
- Syntax: `{{ path }}`, filters after `|` (chained), `\{{` for literal braces. An unclosed `{{` stays
  as text with a warning.
- Filters: `date:"D MMMM YYYY"` (tokens `YYYY YY MMMM MMM MM M DD D dddd ddd`, `[text]` literal),
  `pad:N`, `upper`, `lower`, `slug`, `default:"text"` (no warning when used).
- Every placeholder in `custom-fields.md`, plus `{{prefix}}` and `{{yy}}` (decision 0022).
  `{{invoice.custom.<key>}}`, `{{client.custom.<key>}}`, `{{identity.custom.<key>}}` by key, or
  by the key derived from the label.
- Dates print in the client's `date_format`, else the vault's, else `YYYY-MM-DD`. Month and day
  names in the client's language, else the vault's: English and Serbian (Latin); any other
  language prints English with a warning.
- Two uses: text, and file paths. In file paths a value can't add folders (`/ \ :` become `-`),
  and `{{vault}}` works only there.
- A catalog of placeholders (path, example) in Rust: a test checks it against the docs table.
- Client model: `language` and `date_format` become fields (they are in client.md already).

## Out of scope
- Invoice numbers per series and filling `seq` (F009); the placeholder picker in forms (F009/F011).
- Rendering PDFs (F010) and emails (F012) with it.

## Scenarios
New area `placeholders.md`: PH-01 … PH-07, all `auto`.

## Acceptance
- [x] Every placeholder in the docs table renders from sample records (test per group).
- [x] Missing values and unknown placeholders render empty with a warning naming them.
- [x] Date formats, languages and the format fallback chain (tests).
- [x] File-path use can't escape its folder; `{{vault}}` only there (tests).
- [x] Catalog and docs table agree (test). `scripts/agent/check.sh` passes.

## Review focus
- Parsing edge cases: `{{` inside values, nested braces, `}}` without `{{`, multibyte text.
- A value that contains `{{…}}` must not be rendered again.
- File paths: `..`, leading dots, empty segments.
- Week numbers at year edges (ISO weeks), 2-digit years, padding wider than the number.

## Plan
- [x] 1. Parser and renderer with filters over a plain value map (tests PH-02, PH-06; `cargo test placeholders` → 12 ok).
- [x] 2. Date formats and languages, amounts (PH-03; `cargo test placeholders` → 18 ok).
- [x] 3. `Facts` → context: vault, company, client, invoice, period, custom fields (PH-01, PH-04, PH-07); client `language`, `date_format` (`cargo test placeholders` → 24 ok).
- [x] 4. File-path use and `{{vault}}` (PH-05); catalog vs docs table; docs (`cargo test placeholders` → 28 ok; protections removed on purpose → 4 failed, restored).
- [x] 5. Verify, docs, review (1 blocker: huge `pad` panicked; 4 should-fix; nits 6–8 fixed or documented; 9–10 in notes; `cargo test placeholders` → 35 ok).

## Docs to update
- `docs/vault-format/custom-fields.md` (filters, languages, uses), `docs/product/behaviour/placeholders.md`,
  `docs/product/behaviour/README.md` (area list), `docs/architecture/overview.md` if needed.
