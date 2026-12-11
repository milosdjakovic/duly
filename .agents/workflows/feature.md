# Feature routine
Start or continue a feature (grill → spec → plan → build test-first → verify → review).

Feature: the id you were given; if none, the one `scripts/agent/next-feature.sh` prints.
Spec exists with an unfinished `## Plan`? Continue at the first unticked step (see `resume.md`).

1. **Start.** Status `in_progress` in `work/features.json`; "Now: <id> — <step>" in `work/STATE.md`.
2. **Understand.** Read only the docs `docs/INDEX.md` lists for this area, `docs/product/principles.md`
   (escape hatches!) and the area's `docs/product/behaviour/` file.
   User-facing or vault-format feature → follow the `grill` skill (it ends with 2–3 approaches and the
   user's choice). Otherwise decide yourself and state the approach in one line.
3. **Spec.** Copy `work/features/TEMPLATE.md` to `work/features/<id>-<slug>/spec.md` (≤ 80 lines), set
   `spec` in features.json. Write the scenarios (`planned (<id>)`) and the Plan: small steps, each
   ending in a passing test and a commit. User-facing or vault-format → show spec + scenarios and
   wait for approval.
4. **Build, test first.** Per plan step: update the Now line → write the test (tag `// scenario: <ID>`
   when it proves one) → run it and **see it fail for the right reason** → write the code → see it
   pass → commit → tick the step with its commits and result. Bugs on the way: the `debug` skill.
   A deviation from the plan gets a line in notes.md:
   `Ruling: <what> — <why> — <cost if wrong>`. No silent deviations.
5. **Verify with evidence.** Run `scripts/agent/check.sh` fresh. Go through Acceptance line by line,
   each with the command or check that proves it (UI flows: the verifier role). A feature the user
   can see adds its flows to `e2e/flows.py` (what a user does, checked on screen and in the vault
   files, with screenshots); `pnpm e2e` must pass and its report's screenshots be looked at, light
   and dark. Flip proven scenarios
   to `auto` or `manual`. Tick only what you saw pass in this session.
6. **Docs** the spec lists, in the same commit as the code.
7. **Review.** Run the reviewer role (`.agents/roles/reviewer.md`, as a separate agent with fresh context if your tool can) on the feature's commit range, giving it the spec (its Review
   focus) and the diff, not your opinion of the code. Then handle the findings:
   - check each finding against the code before acting; reproduce it if you can;
   - blocker and should-fix: failing test first, then the fix;
   - a finding you think is wrong: say why with evidence (Ruling line), don't just comply;
   - nits: fix if cheap, else a notes.md line.
8. **Finish.** Status `passes` only after steps 5–7, then follow `wrap.md`.
