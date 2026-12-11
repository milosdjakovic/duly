# 0011 Generated invoices are drafts; automatic sending is opt-in
Status: accepted · 2026-12-06

**Decision:** Schedules and catch-up create drafts. Sending needs a click unless a schedule has
`mode = "send"`.
**Why:** Sending can't be undone; the app runs only while it's open, so timing isn't reliable anyway.
