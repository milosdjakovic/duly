# 0029 VAT limits: counted by payments, several per company, no exchange rates
Status: Accepted
Date: 2026-12-11

**Context:** F032 counted invoices by supply date in one window, and left invoices in another
currency out. The user's limit (Serbia) is the money received in the last 12 months, and they
invoice in EUR against an RSD limit. Other countries test last year and this year together
(Germany, Croatia).

**Options:**
- Exchange rates per invoice (fetched from the national bank or typed): exact in theory, but the
  sum the law cares about for the user is what arrived, which the bank already converted.
- What arrived, typed with the payment: one number the user has on the bank statement.
- One limit per company with more window kinds: can't say "last year and this year".

**Decision:** a company has a list of limits (`[[tax_thresholds]]`, format v4), each with a window
(rolling months, calendar year, previous year) and a basis (`paid` or `supplied`). A payment can
record what arrived in another currency (`received`, `received_currency`); paid limits count it.
Presets by country are starting points, labelled as such.

**Consequences:** no rate service and no rates in the vault. A payment in another currency without
what arrived isn't added; Overview lists it so it can be filled in. Supersedes the single
`[tax_threshold]` of 0026.
