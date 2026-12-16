# 0022 Invoice numbers: a series per client, reset each year
Status: Accepted
Date: 2026-12-08

**Context:** The first user numbers invoices per client: a 2–4 letter prefix for the client, the
invoice's number for that client in the year, and the year, e.g. `AP-01/26` for the first invoice
to that client in 2026. One counter across all clients would tell each client how many invoices
went to others in between (01, then 05: three went elsewhere). An accountant still needs every
invoice in one list.

EU VAT rules (Directive 2006/112/EC, art. 226(2)) ask for "a sequential number, based on one or
more series, which uniquely identifies the invoice". A series per client fits that, as long as
each series has no gaps and the full number is never reused. National rules can add to this:
the user's accountant confirms (open question in STATE).

**Options:** one counter per company; a counter per client; per client with a yearly reset.

**Decision:** per client, reset yearly, as the default the app offers (it stays a choice, 0009 flexibility).
- `[numbering]` on the company: `scope = "client"`, `reset = "yearly"`, `seq_padding = 2`,
  `pattern = "{{prefix}}-{{seq}}/{{yy}}"`. A client's `[numbering] prefix` names its series.
- New placeholders (F008): `{{prefix}}` is the prefix of the series the number comes from (the
  client's with `scope = "client"`, else the company's); `{{yy}}` is the issue year in two digits.
  Padding is a minimum: the 100th invoice is `AP-100/26`.
- The series is (company, client prefix, issue year). The year is part of the number, so a reset
  never repeats a number.
- Late invoices: the number, its counter and its year follow the **issue date**; the work's month
  is the supply date (0018), printed beside it. December's work invoiced on 10 January 2027 is
  `AP-01/27`, "date of supply 31.12.2026". With a backdating rule (`period_end`) it is dated
  2026 and continues the 2026 series instead.
- A format change applies to series that start after it. A series keeps the format of its first
  number, so an invoice dated 2026 after the switch still reads like the other 2026 invoices
  (`AP-15/2026`), and 2027 starts at `AP-01/27`. The first user switches on 1 January 2027.
- Prefixes are written in capitals (the form upper-cases them).
- Prefix: 2–4 letters or digits, suggested from the client's name, unique among the company's
  clients. A client without a prefix can't be invoiced under this scope: the form asks for one.
- A number is given when the invoice is issued, never to a draft. Cancelling keeps the number
  (0010), so a series has no gaps. Issue dates stay in number order per series (0018 check).
- One register: the invoice list and its export show every invoice of a company in issue-date
  order with its number, for the accountant's book of issued invoices.

**Consequences:** F008 adds `{{prefix}}` and `{{yy}}`; F005's format choice (COMP-15) adds
"AP-01/26 · per client, yearly"; F009 numbers per series and checks prefixes; the client form
requires a prefix when its company counts per client.
