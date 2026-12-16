# Adopt the project flow

Status: Accepted
Date: 2026-12-16 14:23

## Context

The app's base is done: F001–F049 were tracked in `work/features.json`, `work/STATE.md` and
`work/features/<id>/`, a system of this repository's own (decision 0007). New work is now mostly
improvements and changes asked for one at a time, and the same flow is used across other
repositories, with a shared command, GitHub issues as the backlog and a changelog per release.

## Decision

- New work follows the project flow (`tools/flow/FLOW.md`): GitHub issues labelled inbox, next,
  later and maybe; `flow start` for a feature (branch, `docs/changes/<issue>-<slug>/`); a small fix
  on main with a `changelog.d` line; `flow finish` with `scripts/agent/check.sh` as the gate.
- Decisions keep their place, `docs/decisions/`, and their index. The numbered ones now carry
  `Status:` and `Date:` in the flow's form; new ones are named by `flow decide`.
- `work/features.json` and `work/features/` stay as the record of F001–F049, never reworded.
  `work/STATE.md` keeps only the standing notes: blockers, settled rules, what to tell the user.
- `flow check` runs in `scripts/agent/check.sh`. ESLint and Prettier skip `.worktrees/` and
  `tools/flow/`.

## Consequences

- `flow status` at the start of a session says what is in progress and what is next, from files
  and issues rather than a hand-kept STATE.md.
- `CHANGELOG.md` starts with the first release after 0.2.0; 0.2.0's notes are on its GitHub release.
- The old workflows in `.agents/workflows/` (feature, resume, wrap) are kept for reference; the flow
  replaces them for new work. decide.md writes the flow's status form.

## Rejected

- Keeping `work/` as the only system: it has no backlog outside the conversation and no changelog.
- Moving F001–F049 into issues: they are done; their record is complete where it is.
