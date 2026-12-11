# Custom fields, tags, placeholders

## Custom fields (any record: identity, client, service, schedule, invoice)
```toml
[[custom]]
key = "po_number"                  # optional; derived from label if missing. Used in placeholders.
label = "PO number"
value = "PO-88231"
type = "text"                      # text | multiline | number | date | link
show_on_pdf = "to"                 # false | from | to | before_lines | after_lines | footer
```
An invoice snapshot copies the client's and identity's custom fields; it can add or edit its own.

## Tags
`tags = ["retainer", "eu"]` on clients and invoices. Used in filters and exports.

## Placeholders
- Syntax: `{{path}}`, with filters after `|`, chained: `{{period.start | date:"D MMMM, YYYY"}}`,
  `{{client.name | upper}}`. Spaces inside the braces don't matter. `\{{` writes literal braces (not in file paths,
  where `\` separates folders).
- A missing value, an unknown placeholder or a filter that doesn't fit renders as a gap (or the
  value unfiltered) and adds a warning to the preview. Nothing ever stops an invoice.
- Values are never read as placeholders again: a client called `{{seq}}` prints that text.

| Filter | Does |
|---|---|
| `date:"…"` | formats a date (or `YYYY-MM-DD` text): `YYYY` `YY` `MMMM` (September) `MMM` (Sep) `MM` `M` `DD` `D` `dddd` (Monday) `ddd` (Mon); `[text]` is printed as it is |
| `pad:N` | at least N digits (up to 32): `{{seq \| pad:3}}` → 007; a longer number is never cut |
| `upper` `lower` `slug` | UPPER, lower, `a-file-name` |
| `default:"…"` | text for an empty value, without a warning |

- Dates without a filter print in the client's `date_format`, else the vault's, else `YYYY-MM-DD`.
- Month and day names follow the client's `language`, else the vault's: `en` and `sr` (Serbian,
  Latin). Other languages print English names and add a warning; number-only formats need none.
- Amounts print with the currency's digits: `1,234.50 EUR`; Serbian: `1.234,50 EUR`.
- In file paths, a value can't make folders or hidden files: `/ \ : < > " | ? *` and control
  characters become `-`, and so do leading dots. A gap becomes `-`, so a path never turns
  absolute or gets an empty folder name. `{{vault}}` works only in file paths.
- `{{period.week}}` is the ISO week of the period's start; `{{period.year}}` is the calendar year
  of its start (a week starting 30 Dec 2024 is week 1, year 2024).

| Placeholder | Example |
|---|---|
| `{{period.start}}` `{{period.end}}` | 07/09/2026 (client or vault date format) |
| `{{period.month}}` `{{period.week}}` `{{period.year}}` | September 2026 · 37 · 2026 |
| `{{invoice.number}}` `{{invoice.number_slug}}` `{{seq}}` `{{year}}` `{{yy}}` | EX-37/26 · ex-37-26 · 37 · 2026 · 26 |
| `{{prefix}}` | EX (the prefix of the number's series: the client's when counting per client, else the company's) |
| `{{invoice.issue_date}}` `{{invoice.due_date}}` `{{total}}` | 11/09/2026 · 02/10/2026 · 300.00 EUR |
| `{{outstanding}}` (what's still to be paid once sent, after payments and credit notes; for reminders). the earlier name owed works too | 200.00 EUR |
| `{{client.name}}` `{{client.slug}}` | |
| `{{identity.name}}` `{{identity.prefix}}` `{{identity.slug}}` | |
| `{{client.custom.<key>}}` `{{identity.custom.<key>}}` `{{invoice.custom.<key>}}` | any custom field, by its key (or the key its label gives); a `date` field reads as a date |
| `{{vault}}` | vault folder path (file paths only) |

Used in: line descriptions, email subject and body, file paths, invoice number patterns, PDF templates.
