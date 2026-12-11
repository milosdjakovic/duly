# F038 Command palette

## Goal
One place to find and do anything: ⌘K searches every record, place and action together and opens
or runs the chosen one; `>` narrows to actions, ⌘O to records. Lists lose their own search boxes
(Invoices keeps a filter).

## Approach
`$lib/ui/CommandPalette` wraps the vendor command (Bits UI Command): the top bar's Search button
grows into the field, the rest of the bar fades, and the results drop down below it (changed from a
dialog on the user's request, 2026-12-10), with our own ranking (`palette/search.ts`, `shouldFilter` off). The app part
(`palette/Palette.svelte`) builds items from the five list commands, the sections and Settings tabs,
history and a fixed set of actions, and opens a place the way back/forward does (guard, section,
`reopen`), recorded as an ordinary visit.
Not: Bits' built-in filter (no control over ranking or fields like tags); a Rust search command
(the lists are already loaded per section; a vault has hundreds of records, not millions).

## Scope
- ⌘K: records (clients, invoices, services, schedules, companies), places (sections, Settings
  tabs), actions; each result shows its section's icon and name, actions their shortcut.
- `>` first: actions only. ⌘O: records only. Empty query: recent places, then places, then actions.
- Matching: name first, then word starts, then anywhere, then letters in order; also a record's
  other fields (client country and tags, invoice number and client, schedule client and cadence).
- Actions: New invoice, Import invoices, Add client/service/company/schedule, Collapse or expand
  the sidebar, Back, Forward.
- Opening asks the leave guard first (unsaved changes), like changing section.
- Per-list search boxes removed from Clients, Services, Schedules, Companies; Invoices keeps it.

## Out of scope
- Searching inside invoices' lines or amounts; saved searches.

## Scenarios
NAV-05 … NAV-09 in docs/product/behaviour/navigation.md; CLIENT-05 moves to the palette.

## Acceptance
- [x] ⌘K, type part of a client's name, Enter: that client is open; ⌘[ goes back.
- [x] `>` lists only actions; "New invoice" makes a draft and opens it.
- [x] ⌘O lists only records; a client's tag or country finds it.
- [x] Unsaved changes: opening something from the palette asks first.
- [x] Clients, Services, Schedules, Companies have no search box; Invoices does.
- [x] e2e flow with screenshots, light and dark; `scripts/agent/check.sh` passes.

## Review focus
- A record opened while its section's screen isn't mounted yet (reopen registered late).
- Keyboard: arrows, Enter, Esc, focus returning to where it was; ⌘K while a dialog is open.
- Stale records after an edit, or another vault's records (lists.ts forgets on vault change).
- No ellipsis, no raw controls, tokens only, both themes.

## Plan
- [x] 1. Ranking (search.ts) with tests. (5bec4a1, vitest search.test.ts → 7 passed)
- [x] 2. CommandPalette in $lib/ui (vendor command + dialog) with tests. (fd06a7e, 6 passed)
- [x] 3. Palette: items, modes, opening through the shell; AppShell ⌘K/⌘O; Invoices handles new/import. (6f3d2fc, palette tests 7 passed)
- [x] 4. Remove per-list search (not Invoices); move CLIENT-05. (this commit, vitest 304 passed, e2e 32/32)
- [x] 5. e2e flow, screenshots; docs; deflake the two UI tests. (dde78a8..this, e2e 32/32, vitest 3x under load 304)
- [x] 6. Review, fixes, wrap. (2 should-fix and 4 nits fixed, each with a test seen failing; e2e 32/32)

## Docs to update
- docs/product/behaviour/navigation.md, clients.md; docs/architecture/ui-layer.md; src/AGENTS.md (list search).
