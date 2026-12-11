@AGENTS.md

## Claude Code only
- Workflows are slash commands (`/feature`, `/resume`, `/wrap`, `/decide`), roles are sub-agents,
  skills load from `.claude/skills` (a link to `.agents/skills`). All of them are thin pointers:
  edit the files in `.agents/`.
- Hooks in `.claude/settings.json` run `scripts/agent/` (brief at start, format on edit, checks at stop).
- Start sessions in this folder, or the project's commands, sub-agents and skills don't load.
