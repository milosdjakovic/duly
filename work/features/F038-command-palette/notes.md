# F038 notes

- 2026-12-10: Ruling: the search tests of Clients, Services and Schedules became "no search box"
  checks, and CLIENT-05's finding is proven by the palette's ⌘O test — the user asked for the
  list searches to go — cost if wrong: finding by country or tag would need the list filter back.
- 2026-12-10: the e2e run opens a restored copy of the vault in backup_restore; later flows must
  ask the app which vault is open (`app_status`) before reading files.
- 2026-12-10: Overview has its own "Drafts" heading; wait for the editor's "Draft invoice".
- 2026-12-10: the two flaky UI tests clicked Save before the form had taken the input in; they
  now wait for Save to be enabled and for the call (saveWhenReady). Three suites at once only
  measures CPU starvation (5 s timeouts on each file's first test); one suite beside a cargo build
  passed 3 of 3.
- 2026-12-10: review fixes. The highlight stays unless the query or rows change (a slow list
  arriving moved it before Enter). A pick runs after the palette has closed and blurs first:
  Svelte's `autofocus` only acts when the body has the focus, and Bits hands focus back after
  its exit animation. Keywords now beat a label's letters merely in order.
- Follow-up (not F038): the shell's history isn't cleared when another vault opens in place, so
  Recent and Back can list the old vault's places.
- 2026-12-10: the palette became inline (user): the Search button grows into the field, the bar
  fades, results drop below. No FocusScope any more, so Esc returns focus by hand (recorded in
  `$effect.pre`, before the button is replaced) and outside click / Tab away close it.
