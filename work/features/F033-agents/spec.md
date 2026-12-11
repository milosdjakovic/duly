# F033 Agents: the duly command and MCP server

## Goal
Any AI agent the user runs (Claude Code, Codex, Cursor, scripts) can look things up and prepare
drafts through the app's own rules, only when and where the user allowed it (decision 0021).

## Approach
1. The app binary doubles as the command: `duly <tool>` and `duly mcp` run before the window opens
   (`agents/cli.rs`, `agents/mcp.rs`); anything else starts the app. Results are JSON on stdout.
2. Tools (`agents/tools.rs`): overview, list clients, services, invoices, schedules, one invoice,
   invoices as CSV; `create_draft` and `bill_schedule` write drafts only. None sends, numbers,
   locks or unlocks.
3. The gate (`agents/mod.rs`) reads the app config at every call: off, or a vault not listed,
   refuses with where to turn it on. Each vault is `read` or `drafts`.
4. Activity: every call goes to `agent-activity.jsonl` in the config folder (last 500).
5. Settings → Agents: the switch, access per vault, install or remove `~/.local/bin/duly` (a link
   to the app), connect Claude Code (`~/.claude.json`), Codex (`~/.codex/config.toml`), Cursor
   (`~/.cursor/mcp.json`) by writing only the `duly` entry, a snippet for others, recent activity.

## Scenarios
AGENT-01 … AGENT-04 (docs/product/behaviour/agents.md)

## Acceptance
- [x] 1. Gate, tools, MCP, install and connect: Rust tests, mutation-checked.
- [x] 2. Settings → Agents: UI tests; e2e flow `agents` (the real command makes a draft, the open
  window shows it, activity lists it); light and dark.
- [x] 3. The built binary as an MCP server answers initialize, tools/list and tools/call.

## Limits
- On Windows the app is a windowed program: `duly mcp` works (agents use pipes), but output typed
  in a console window doesn't show. A console shim is for F020 (installers).
