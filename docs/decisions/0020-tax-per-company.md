# 0020 Tax status per company; registration threshold as data; codes as presets, not country logic
Status: Accepted
Date: 2026-12-07
Note: amends 0017 (order of the tax-code chain)

**Context:** A company that isn't VAT-registered charges no VAT on any line and prints a "not in
the VAT system" note, whatever the client's country. Once its taxable turnover crosses its
country's registration threshold it registers, and from then on the client's country decides
the code (domestic VAT, or a "place of supply abroad" note). The rules differ per country: the
amount, the window (any 12 months, a calendar year), and which supplies count. The app must
support this without being written for one country.

**Options:** (a) keep 0017's chain (line → service → schedule → client → country rule → vault
default) and let a not-registered user delete the country rules; (b) a "VAT registered" switch per
company with built-in behaviour per country; (c) everything as data: a company names its own tax
code, a code says whether it counts toward a registration threshold, and a company may watch a
threshold (amount, currency, window). Presets per country fill these in.

**Decision:** (c). The chain becomes line → service → schedule → client → **company** → first
code whose `[codes.when]` matches → vault `default`. A not-registered company names its code
("not in the VAT system") and every invoice it issues gets it; a registered company leaves it on
automatic and the country rules decide. Each code has `counts_toward_threshold` (default true);
a company has an optional `[tax_threshold]` (amount, currency, `rolling` months or
`calendar-year`). Country specifics live only in presets, which the user copies and can edit.

**Consequences:** F007 stores codes, the company's code and threshold. The running total and
warnings (in the threshold's currency, each invoice converted at its own date) are F032, after
invoices exist. Registering later is two edits (company tax to automatic, add the domestic and
abroad codes); issued invoices keep their snapshots.
