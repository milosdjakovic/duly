# F037 Agent guard: agents use the app, not the vault's files, unless allowed

## Goal
An agent connected to the app works through its tools. Editing a vault's files directly, past the
app's checks, never happens unnoticed: the user is asked once per agent session, or allows it for
good per vault. What agents are told is visible in Settings.

## Approach
1. Instructions: the MCP server's `instructions` become a full guide (tools first, never edit
   vault files directly, if the user asks for it say it skips the app's checks). Settings → Agents
   shows them read only.
2. Access: a vault can also be `files` ("Read, drafts and edit files"): agents may edit its files
   directly and the guard stays silent there. Tools treat it like `drafts`.
3. `duly guard <agent>`: a hook command. It reads the agent's hook input (JSON on stdin), finds the
   paths a tool call writes (file edits; shell commands naming a vault or run inside one, except
   plainly read-only ones), and for a vault the app knows that isn't `files`:
   - Claude Code (PreToolUse): answers `ask` with the reason. PostToolUse after an allowed edit
     records the session: no more asking in that session for that vault.
   - Codex (PreToolUse; it can't ask): blocks the first edit in a session with a reason telling
     the agent to ask the user in chat; the same session's next attempt goes through.
   Anything it can't read lets the call through: the guard never breaks the agent.
   Allowed edits go to the activity log.
4. Connecting Claude Code or Codex adds the hook too (on by default) in `~/.claude/settings.json`
   or `~/.codex/config.toml`; a switch per agent, "Ask before editing vault files", adds or
   removes it; disconnecting removes it. Only the app's own entries are touched.
5. Cursor: instructions only (its hook format couldn't be confirmed).

## Scenarios
AGENT-05 … AGENT-08 (docs/product/behaviour/agents.md)

## Acceptance
- [x] 1. Guard decisions, paths from edits, patches and shell commands, sessions: Rust tests.
- [x] 2. Hook entries added and removed without touching the rest of the files: Rust tests.
- [x] 3. Settings → Agents: access level, switch per agent, instructions shown: UI tests; e2e flow
  `agents` extended; light and dark.
- [x] 4. The built binary answers a real hook input from stdin.

## Limits
- A hook is a guardrail, not a wall: a shell command that reaches a vault in a way the guard can't
  see (a variable, a script) goes through. History still marks such edits as made outside the app.
- Codex skips a new hook until the user trusts it once (`/hooks` in Codex).
