# F030 notes

- 2026-12-07 grill round 1, user: "proceed" (all recommendations stand):
  - **Every screen refreshes itself** from outside changes within ~1 s, the list of unreadable files
    too. Reason: plain files are the product's promise; a stale screen makes hand edits feel broken.
  - **Open, untouched form: reload silently** with a brief "Updated from the file" note. Nothing of
    the user's is at risk; the note explains why values moved.
  - **Open form with unsaved edits: a bar at once** ("changed outside the app": Load the new
    version / Keep editing); Save still asks before overwriting. Knowing early beats finding out at Save.
  - **File deleted or moved while open: a bar** (Save to put it back / Close). Never recreate or
    discard silently.
  - **Quit, window close and vault switch with unsaved edits ask** Save / Don't save / Cancel.
- 2026-12-07 round 2 decided without asking (same instruction), reasons:
  - **Vault folder unreachable** (drive unplugged, folder moved, cloud offline): a bar across the
    app ("The vault folder can't be reached"), screens keep what they show, saving fails with that
    message; the app checks every 2 s and the bar goes when the folder is back. Reason: kicking
    the user to the welcome screen would drop unsaved edits for what is often a short outage.
  - **Bursts** (a sync dropping many files): changes are collected for 300 ms and sent as one
    batch; screens reload what they show once per batch. Reason: one reload per file would stutter.
  - **No native watching** (some network or cloud folders): fall back to checking every 2 s,
    silently. Reason: the user can't act on "native watching unavailable"; slower refresh is fine.
  - **The leave-section prompt gets Save too** (Save / Don't save / Cancel), same as quit. One
    prompt everywhere; switching vault goes through Settings, so this guard covers it.
  - **The app's own saves**: no suppression list; screens compare the file's revision with what
    they hold, so an echo of our own save is a no-op. Reason: simpler, and also right for saves
    from a second window later.
- 2026-12-07 user: "when I click add company or open any form, focus the first field; make it
  tabbable". Rule in `docs/architecture/ui-layer.md` (Forms and keyboard) and `src/AGENTS.md`;
  CompanyForm's Name has `autofocus` (COMP-21).
- 2026-12-07 build rulings:
  - The leave prompt is now Save / Don't save / Cancel everywhere (section change, Back, quit).
    Save that fails (no name, conflict) keeps the user on the form.
  - A company file that becomes unreadable while open: the form stays as it is (no bar); the list
    and the problem list show it. "Load the new version" would fail on it.
  - "Save to put it back" saves with overwrite: the folder is recreated; a logo that went with the
    moved folder is then missing (the file still names it).
  - Watcher events carry no vault id: replacing the watch marks the old one dead, so it sends
    nothing more; a send already under way may still land, which is harmless (screens compare
    revisions, an extra reload is a no-op).
  - Quit: Rust holds `ExitRequested { code: None }` and window `CloseRequested` while the UI said
    it has unsaved edits (`set_unsaved`); `quit` exits with a code, which isn't held.
  - Pitfall: `notify` on macOS reports `/private/var/…` for temp dirs under `/var/…`; paths are
    matched against both the given and the canonical root.
- 2026-12-07 review (no blockers), fixed test-first:
  - A company folder moved away as a whole is reported as the folder only (`identities/acme`),
    not its files: matching uses `touches()` in `$lib/api` (the path, inside it, a folder above it,
    or `""`). The problem list is looked at again on any change.
  - `""` = the whole vault: sent on a rescan (the OS dropped events in a burst) and when the folder
    comes back; every screen reloads.
  - The watcher thread owns the native watch, keeps its own sender (so a folder missing at start is
    still checked) and starts a new watch when the folder comes back (inotify and Windows handles
    die with the folder; FSEvents doesn't).
  - The quit flow is tested (Cancel stays, Don't save quits, a failed Save doesn't quit). Whether
    ⌘Q from the macOS menu reaches `ExitRequested { code: None }` is VAULT-15, by hand.
  - Not changed (nits): an outside edit landing during our own save-and-reload is ignored; the next
    Save reports the conflict. `is_dir()` on a dead network mount may stall the watcher thread
    (not the UI).
- 2026-12-07 pitfall: macOS FSEvents reports a just-created folder late, sometimes as the watched
  root (now `""`, reload all). Watcher tests let 500 ms settle after starting (helper `watch()`);
  in the app that's at most one extra reload when a vault is created.
- 2026-12-07 real-vault check (the app's Rust code on the user's vault, a temporary test, not
  committed): creating a company with a logo, list, load and the default all fine; an outside edit
  arrived 0.5 s later and reloaded with a new revision. The app's own save came back as three
  batches, one of them `""` (macOS's late folder report): one extra reload, revisions unchanged.
- **Bug found:** a file iCloud hasn't downloaded yet (Documents synced, "optimise storage") fails
  to read with "Resource deadlock avoided (os error 11)". Picking such a logo shows that text.
  Fix: map EDEADLK on macOS to "This file is in iCloud and isn't on this Mac yet: open it in
  Finder once, then try again" (or start the download). Same for vault files in an iCloud vault.
- 2026-12-07 iCloud bug fixed (`src-tauri/src/cloud.rs`, VAULT-19): reads of vault files and picked
  images ask iCloud for a placeholder (`NSFileManager startDownloadingUbiquitousItemAtURL`) and
  wait up to 15 s; otherwise a plain message. Checked for real: an evicted logo read in 1.7 s.
- 2026-12-07 running-app check (dev driver) found a real bug: macOS Quit (menu ⌘Q, Dock) sends
  `terminate:`; tao answers no `applicationShouldTerminate:`, so the window was torn down before
  the prompt and the app stayed running windowless, edits lost. Fix (`menu.rs`): the menu's Quit is
  our own item through `hold_quit`; `applicationShouldTerminate:` is added to tao's delegate class
  at startup (cancel + ask while unsaved). Verified all paths. Pitfall: calling `terminate:` from
  inside a tao callback deadlocks on tao's handler lock; the driver queues it on the run loop.
