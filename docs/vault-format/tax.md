# tax.toml

Tax as data, not text (decisions 0017, 0020). Every invoice line has a **tax code**; the code says
the VAT category, the rate and, when no VAT is charged, why. The legal note printed on the invoice
is generated from the codes used, so the numbers and the wording can't contradict each other,
reports can total by category, and e-invoicing (EN 16931, Peppol, Factur-X) gets the data it needs.

```toml
format_version = 5
default = "rs-not-vat-registered"      # used when nothing more specific is set

[[codes]]
id = "rs-not-vat-registered"
label = "Not in the VAT system"        # name in the app
category = "O"                         # see categories below
rate_bp = 0                            # basis points: 2000 = 20 %
exemption_code = ""                    # optional standard reason code, e.g. "VATEX-EU-AE"
note = "Not registered for VAT."         # printed once per invoice if any line uses this code; optional
source = "preset; confirm with accountant"   # who confirmed the wording; not printed

[[codes]]
id = "rs-services-abroad"
label = "No Serbian VAT: services to a foreign client"
category = "O"
note = "VAT not charged: place of supply outside Serbia (Article 12(4), Serbian VAT Law)."   # yours to write; the preset has none
counts_toward_threshold = false        # default true; see "Registration threshold" below
[codes.when]                           # optional: use this code automatically
not_countries = ["RS"]                 # client country not in the list, or unknown
# countries = ["RS"]                   # client country in the list
# identities = ["acme-studio"]         # only for these companies

[[codes]]
id = "rs-standard"
label = "Serbian VAT 20 %"
category = "S"
rate_bp = 2000
[codes.when]
countries = ["RS"]
```

## Categories (EN 16931 / UNCL 5305)
| Code | Meaning | Rate |
|---|---|---|
| `S` | standard or reduced rate | > 0 |
| `Z` | zero rated | 0 |
| `E` | exempt | 0 |
| `AE` | reverse charge (the customer accounts for VAT) | 0 |
| `K` | intra-EU supply | 0 |
| `G` | export outside the EU | 0 |
| `O` | outside the scope of VAT (e.g. not VAT-registered, place of supply abroad) | 0 |
| `L`, `M` | Canary Islands, Ceuta and Melilla | any |

Validation (warnings in the editor, never silent changes): `S` needs a rate above 0; every other
category except `L`/`M` needs rate 0, and should have a `note` or `exemption_code` except `O`
(outside the scope), where printing a reason is the company's choice.

## Which code a line gets
Most specific wins (decision 0020):

1. the line's own code;
1a. the invoice's `tax` (invoice.md), for every line without its own;
2. the service's `tax`;
3. the schedule's `tax`;
4. the client's `tax`;
5. the company's code (identity.md): `tax_abroad` for a client in another country than the
   company's, else `tax` (a company that isn't VAT-registered names its codes here);
6. the first code whose `[codes.when]` matches: every list given must match (`countries`,
   `not_countries` against the client's country, `identities` against the billing company;
   `not_countries` also matches a client with no country, and a line without a client); a
   code without `[codes.when]` never matches;
7. `default`.

A code named at any step that isn't in the file is skipped. Every line's code is editable until
sending.

## Registration threshold
Where VAT registration becomes mandatory above a turnover, a company can watch it
(`[tax_threshold]` in identity.md). Invoices count toward it unless every line's code has
`counts_toward_threshold = false` (lines with such codes are left out). Overview shows, per company
that watches one (F032, `threshold.rs`): line amounts before tax whose code counts (a line with no
code, or a code no longer in the file, counts), on sent, part paid and paid invoices of that company
supplied in the window (date of supply, else issue date; rolling `months` up to today, or the
calendar year), less its credit notes; the share of the limit, "near" from 80 %, "over" at it; how
many invoices aren't counted; invoices in another currency listed, not converted.

## On the invoice (snapshot)
Each line stores `tax = { code, category, rate_bp }` and its tax amount. The invoice stores a
summary per category and rate (base, tax, note), so later edits to `tax.toml` never change it.
The PDF prints the summary in detailed mode and the notes of the codes used in both modes.

## Presets (shipped with the app; starting points, not legal advice)
By the company's country, plus ones for any country. Serbia: `rs-not-vat-registered`,
`rs-services-abroad` (not counted toward the threshold), `rs-standard` (20 %), `rs-reduced` (10 %),
and the 8,000,000 RSD threshold over any 12 months. Their notes are in English only;
`rs-services-abroad` has none, for the company to write in its own words. The company
form's "In the VAT system" switch uses three of them (decision 2026-12-17-1249): off,
`rs-not-vat-registered` for every client; on, `rs-standard` at home and `rs-services-abroad` abroad.
It writes only the company's `tax` and `tax_abroad`, copying a missing code here first; the note
under it is that code's `note`, saved here with the company. United States: `us-no-sales-tax` and
`us-outside-us-tax` (no rules: picked on the company for clients at home and abroad; no
threshold). Any country: `not-vat-registered`,
`eu-reverse-charge` (AE, "Reverse charge: VAT to be accounted for by the recipient, Article 196,
Council Directive 2006/112/EC"), `uk-reverse-charge` (AE), `export` (G). Choosing a preset copies
it here; the app shows "confirm the wording with your accountant" until `source` names someone
other than the preset.
