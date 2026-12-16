# 0007 Our own agent workflow instead of OpenSpec or Spec Kit
Status: Accepted
Date: 2026-12-06

**Context:** The app is built mostly by Claude Code across many sessions. Work must resume after
a crash or a new session, and the agent's context must stay small.
**Options:** OpenSpec, GitHub Spec Kit, our own lightweight structure.
**Decision:** Own structure, based on Anthropic's long-running-agent pattern: `init.sh`,
`work/features.json` with pass/fail status, `work/STATE.md`, one feature per session, a clean
commit at the end; plus feature specs and notes, decision records, and a session journal.
**Why:** Less process than Spec Kit; keeps the parts that matter (current-state docs, small
change specs, verification). Hooks and scripts keep the starting context to ~40 lines.
**Consequences:** Discipline is enforced by CLAUDE.md rules and hooks (`.claude/settings.json`).
