# Resume routine
Pick up where the last session stopped.

Trust the written record (STATE.md, the spec's Plan ledger, `git log`) over any recollection or summary.

1. Use the session brief already in context (re-run `scripts/agent/brief.sh` only if it's missing).
2. If there are uncommitted changes, inspect `git diff --stat` against the "Now" line in
   `work/STATE.md` and the spec's first unticked Plan step to tell what was interrupted.
   Don't discard anything.
3. Run `./init.sh`. If it fails, that is the first thing to fix.
4. Open the current feature's `spec.md` and `notes.md` (only those). Check that every ticked Plan
   step's commits exist in `git log`; untick any that don't.
5. Tell the user in ≤ 6 lines: where we are, what was interrupted (if anything), the next unticked
   step. Then continue with it unless they said otherwise.
