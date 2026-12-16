# 0026 A company's tax: one code for home clients, one for clients abroad; the VAT limit on Overview
Status: Accepted
Date: 2026-12-09

**Context:** A company's `tax` named one code for every invoice. A company that isn't
VAT-registered but has clients at home and abroad (a Serbian sole trader: Article 33 at home,
Article 12 abroad) had to use rules by country instead, which is the advanced path. Whether an
invoice counts toward a VAT registration threshold differs by country (out-of-scope services
abroad don't count in Serbia, the UK or Australia; in Canada all taxable supplies worldwide do),
so it can't be a rule about the client's country: it stays on the tax code (0020).

**Options:**
- Rules by country only (as now): correct, but most people never need more than home and abroad.
- One code per company plus a second for clients abroad (`tax_abroad`).
- A tax "profile" per company with named variants: more than anyone asked for.

**Decision:** `tax` is the code for clients in the company's country, `tax_abroad` the code for
clients in any other country; without `tax_abroad`, `tax` is for every client, as before. A client
without a country is home. Both stay below a line's, service's, schedule's and client's own code,
and above the rules by country. An invoice can name one code for all its lines (`tax` on the
invoice), below a line's own. The VAT limit is shown on Overview per company that watches one:
the counted total of sent invoices in its window, a warning from 80 % and when over, and what
isn't counted and why. The app says "VAT" everywhere; other languages come with localisation.

**Why:** two choices cover almost every small business, read in plain words, and keep the rules
for those who need them. Counting stays a property of the code, which is where countries differ.

**Consequences:** a line added from a service no longer has the service's code pinned on it: the
chain gives it, so an invoice-wide code wins. An invoice-wide code applies to drafts; a numbered
invoice's lines keep their tax. Vault format v3 (`tax_abroad` on companies, `tax` on invoices); migration
v2 to v3 changes nothing else. The form names both choices in plain words ("Clients in Serbia",
"Clients abroad"); presets offer the codes to pick. Invoices in another currency than the
threshold's are listed as not in the total until rates are typed (a later step of F032).
