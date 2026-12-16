# 0009 Money as integer minor units
Status: Accepted
Date: 2026-12-06

**Decision:** Amounts are integers in minor units (cents) with an ISO 4217 currency; tax rates in
basis points. Rounding happens per line, with a documented rule (half away from zero).
**Why:** Floats produce rounding errors in totals.
