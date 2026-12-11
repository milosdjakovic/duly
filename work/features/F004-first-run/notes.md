# F004 notes

- 2026-12-07 grill round 1, accepted: welcome = create / open / recent list only; create asks name
  ("Invoices") + location (`~/Documents/Duly/`), offers to open an existing vault.toml, asks before
  writing into a non-empty folder; missing last vault → welcome with notice (Try again / Locate… /
  Open another), never auto-create or auto-switch, entry stays in recents marked missing, short wait
  for cloud placeholders; Settings → Vault: name, path, Show in Finder, Switch vault…; recents ≤ 10,
  removing only drops the entry; one vault open at a time.
- Q3 reopened by the user: be robust about damaged vaults (show what's wrong, list files) and put a
  file in the vault that tells AI agents what the folder is and the rules. → round 2.
- Ruling: setup logic in `src-tauri/src/setup/` and `session.rs`, not `vault/inspect.rs` — it needs the
  model (VaultSettings) and the vault layer must not depend on the model — cost if wrong: a move.
- Ruling: end-to-end harness dropped after the spike (decision 0019): the WebDriver crate re-resolved
  Tauri 2.13 → 2.11.6 and broke the build — cost if wrong: flows stay manual (verifier) for now.
- Pitfall: @testing-library/svelte doesn't clean up between tests here; add `afterEach(cleanup)`.
- Pitfall: `{a}{#if b} (x){/if}` drops the space in Svelte output; build the string instead.
- 2026-12-07 review (reviewer role, fresh agent): 1 blocker, 4 should-fix, 7 nits; all checked
  against the code, failing tests first, then fixed (blocker: open failed on guide/listing errors →
  now problems; user AGENTS.md left alone on make; hidden entries and iCloud placeholder; unreadable
  config never overwritten; Locate → Make/Repair replaces the recent entry; nits: settings warning on
  every screen, Repair in the start notice, full error summary, lenient recent entries, start waits
  without holding the session lock, problem scan limited to the vault's folders, trailing-slash paths).
- Ruling: no Locate… on a missing entry in the recent list (nit) — the start notice has Locate…,
  and a missing entry can be removed — cost if wrong: one more click for a moved non-last vault.
- Pitfall: prettier reformats files after the first commit; scripted text replacements must match
  the formatted text (two test edits silently didn't apply, caught because tests passed too early).
- Running app (2026-12-07, dev build, temp copy of fixtures/vaults/v1-sample): restart reopened the
  vault from config (name read from vault.toml, last_opened updated, vault files unchanged, broken
  client file untouched); missing last vault: nothing created, config unchanged. Not seen: the
  screens themselves (no screen-recording permission in the terminal), light/dark.

- UI feedback (user, running app): welcome centered on the whole window (title bar strip overlays, no offset); recent rows not highlighted, plain Open + Remove buttons; vault view is a desktop shell (sidebar with vault name, Home, Settings at the bottom; main pane with its own title bar), not a centered web column.
- Shell look settled with the user (modelled on a native sidebar app): grey sidebar, inset off-white pane (gap, radius, centred shadow, glass rim: tokens in tokens.css), pill items (selected = pane style, hover = darker grey), pane title bar aligned with the traffic lights, no divider lines, no vault name in the sidebar. Welcome is centred on the whole window (title bar strip overlays).
- Shell v2 (user, 2026-12-07): top bar across the window (controls, sidebar button, bar area from the pane edge, never left of the button); sidebar full (resizable 200–320, remembered) or icon rail; title in the bar only in the rail; ⌃⌘S, ⌘1…⌘9, ⌘,. Buttons are pills, icon-only buttons circles of the same height. Mockups: https://claude.ai/artifact/UDeMYaahN2ZafSWNivTnPB
