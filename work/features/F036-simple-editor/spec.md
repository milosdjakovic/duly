# F036 A simpler invoice editor

## Goal
Opening an invoice shows what I usually touch: the client, the lines as description and amount,
and the total. Dates, currency, layout, blocks and notes are one click away, never gone.

## Approach
Same editor, same data: a line shows description and amount; "Quantity, rate and tax" opens the
rest of that line. Everything else sits under one "More" toggle whose closed label says what's in
it (due date, period, layout, blocks). Alternative: a separate "quick" editor — two editors to keep
in step, no.

## Scope
- A line is short when its quantity is empty or 1 and its tax is automatic (a unit with quantity 1
  stays, folded); a short line's amount is typed directly (with quantity 1 and a rate, the rate
  follows it).
- A sent invoice shows everything, without More.
- A line with more than that opens on its own; I can open or close any line.
- "More": currency, issue and due date, period, supply date, PDF layout, From and To, blocks,
  notes. Its open or closed state is remembered. Closed, its label lists the values that are set.
- A warning from "Check before sending" stays at the top, whether More is open or not.

## Out of scope
- Changing the vault format or the PDF.

## Scenarios
INV-21, INV-22 (docs/product/behaviour/invoicing.md)

## Acceptance
- [x] UI tests INV-21, INV-22 seen failing first, then passing; mutation-checked.
- [x] e2e: the draft flows still pass; screenshots of the short editor, light and dark.
- [x] `scripts/agent/check.sh` passes.

## Review focus
- A line typed in the short form saves the same numbers as before (rate vs amount, qty 1).
- Nothing becomes unreachable: every field is still editable from the editor.
- Sent (locked) invoices still show everything they print.

## Plan
- [x] 1. Short lines and the More toggle, tests, e2e (0bc99ab).
- [x] 2. Review (2026-12-09): a whole line folded while typing (open state now fixed when shown),
  clearing a rate-as-amount swapped the field (cleared = 0), sent invoices folded lines; tests
  for each, seen failing; aria and label nits.
