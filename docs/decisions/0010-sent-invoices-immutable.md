# 0010 Sent invoices are immutable snapshots
Status: Accepted
Date: 2026-12-06

**Decision:** An invoice copies identity, client and payment details at creation. After sending it
is locked; corrections go through a credit note or an explicit unlock recorded in its history.
Invoices are never deleted, only cancelled, so numbering has no gaps.
**Why:** Legal requirements in most countries; editing a client must not change past invoices.
