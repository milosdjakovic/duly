# Schedules, periods, due dates, statuses

## Periods
- A **period** is an inclusive date range. Lines and invoices may have one; body-of-work lines don't.
- Cadences (`crate::periods`): weekly, biweekly, monthly, quarterly, yearly, and `none` (a
  template made on demand). Periods follow from `starts_on`: its weekday, or its day of month.
  `anchor` and `custom` are planned; an `anchor` key is kept in the file but not used.
- `period_display = "workweek"`: a week (weekly, biweekly) reads Monday to Friday, e.g.
  "31/08/2026 - 04/09/2026". Other cadences always show their whole period, whatever the file says.

## Catch-up
- A schedule stores `last_billed_until`. Unbilled periods = every full period after it that ended
  on or before today (option: include the current, unfinished period).
- Schedules shows "N weeks to bill" per schedule → Bill N weeks: a checkbox per period, all ticked.
  Also: Bill a range (periods starting between two days), Make the next one now.
  Planned: inputs for lines with `quantity = "ask"`.
- Generate = one draft invoice per period (default) or combined into one invoice with a line per
  period (option per schedule). Numbers are assigned in period order.
- **Dates** (decision 0018): an invoice has an **issue date** (when it's made) and a **supply date**
  (when the work happened; with a period, the period end). Catch-up invoices are issued today and
  carry each period as their supply date, so nothing is backdated and numbers follow dates.
- **Planned** (stored and kept, not used yet): the issue-date rule, number order check and
  `terms.from` below.
- **Issue-date rule** (for users whose bookkeeping wants backdating): resolved invoice → schedule →
  client → identity → vault: `generated_on` (default), `period_end`, `period_start`,
  `next_period_start`, plus `offset_days`. The invoice records which rule set it; every date stays
  editable until sending.
- **Number order check:** if an issue date is earlier than the newest issued invoice in the same
  number sequence, the review screen warns before numbering: keep the date, use today, or cancel.
  Per identity, `numbering.chronological = "warn"` (default) | `"strict"` (refuse) | `"off"`.
- `last_billed_until` moves on with each draft made (a failure halfway never bills a week twice),
  never back: billing an old range leaves it.
- Drafts are made through the invoice code; nothing is sent. Sending several at once: one email
  with all their PDFs (one client and company), or one each from the template; numbered in period
  order; each says how it went (`email/batch.rs`).
- Manual range: "generate weekly from 01/06 to 31/08" uses the same code.

## Due dates
- Terms resolved in layers, most specific wins: vault → identity → client → schedule → invoice.
- Types: `net N` days, `on_receipt`, `end_of_month + N`, `fixed` date (invoice only).
- `terms.from`: count from the `issue_date` (default) or from `generated_on`; only matters with a
  backdating rule, where `generated_on` avoids invoices that are overdue on arrival.
- The computed due date is **stored** on the invoice when it's created.

## Statuses
`draft → sent → partially_paid → paid`, plus `cancelled`. `overdue` is computed:
sent or partially paid, due date passed, open amount > 0. Payments are records (date, amount,
method, note, optional proof file link). Sent invoices are locked.

## Dashboard sections (in order)
To bill (schedules behind) · Drafts · Overdue (days overdue, send reminder, mark paid) ·
Awaiting payment · Coming up (next 14 days) · Totals per identity and currency (billed, received, open).

## Notifications
Optional tray icon + start at login + daily check → OS notification for due schedules and overdue invoices.
