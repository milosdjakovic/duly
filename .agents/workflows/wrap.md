# Wrap-up routine
End a session cleanly (state, notes, features, journal, commit).

1. Run `scripts/agent/check.sh`. Don't wrap with failing checks: fix them, or record the failure
   as a blocker in STATE.md.
2. **Rewrite** `work/STATE.md` (≤ 30 lines): Now (or "nothing in progress"), Next (one concrete step),
   Blockers, Open questions for the user.
3. Update `work/features.json` status (`passes` only if every verify step ran).
4. Add findings to the feature's `notes.md` (only things a future session needs).
5. Add 3–5 lines to `work/journal/<YYYY-MM>.md` under today's date and the feature id.
6. Commit: `<feature id>: <what changed>`, with the session's Co-Authored-By line.
7. Tell the user in ≤ 5 lines what was done and what's next.
