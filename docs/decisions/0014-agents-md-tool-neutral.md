# 0014 Tool-neutral agent files: AGENTS.md and .agents/
Status: Accepted
Date: 2026-12-06

**Context:** The workflow lived in Claude Code's files (`CLAUDE.md`, `.claude/commands|agents|skills`).
The user wants it usable by any coding agent, and the repo shouldn't depend on one tool.

**Options:**
- Keep `CLAUDE.md` and copy it for other tools: two sources that drift.
- `AGENTS.md` (the cross-tool convention) as the only source; tool folders point to it.

**Decision:** the second.
- `AGENTS.md` at the root and in `src/`, `src-tauri/` hold the rules. `CLAUDE.md` files only import
  them (`@AGENTS.md`), plus a few Claude-only notes at the root.
- `.agents/workflows/` (feature, resume, wrap, decide), `.agents/roles/` (reviewer, verifier,
  explorer), `.agents/skills/` (Agent Skills format) hold the procedures.
- `.claude/commands` and `.claude/agents` are pointers of a few lines; `.claude/skills` is a symlink
  to `.agents/skills`. Hooks stay in `.claude/settings.json` and call `scripts/agent/`.
- `scripts/agent/test-rules.sh` checks that the pointers stay thin and resolve.

**Consequences:**
- Edit only `.agents/` and `AGENTS.md`; another tool needs only its own pointers.
- Tools without hooks must run `scripts/agent/brief.sh` first and `check.sh` before claiming done
  (stated in AGENTS.md).
- The symlink needs a checkout that keeps links (Windows: `core.symlinks=true` or developer mode).
