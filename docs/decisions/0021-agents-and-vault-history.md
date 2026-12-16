# 0021 Agents pilot the installed app through a CLI and an MCP server; vault history in git, kept outside the synced folder
Status: Accepted
Date: 2026-12-08

**Context:** the user wants any AI agent they use to operate the installed app (look things up,
analyse, prepare invoices) and an option to keep the vault's history in git, possibly pushed
somewhere. Agents can already read and edit the vault's TOML (its AGENTS.md says how), but edits
by hand skip the app's rules (numbering, totals, locks), and nothing records what changed.

**Options:**
- Agents drive the GUI (clicks, screenshots, like the debug-only dev driver): fragile, slow, and a
  remote-control port in every installed app.
- Agents edit files only: works today, but every rule is re-implemented by the agent.
- A `duly` command-line tool and a stdio MCP server in the installed app, calling the same Rust
  core as the UI: one implementation, any agent (Claude, Codex, Cursor, scripts).
- History: the vault's own `.git` folder; git with its folder outside the vault; snapshots (zip).

**Decision:**
- Agents: the app ships `duly` (CLI) with `duly mcp` (MCP over stdio). Everything is switched on
  and off in Settings → Agents, off by default, so the user always sees what agents can do:
  - "Let agents use the app" (app setting, not in the vault). Off: the command and the MCP server
    start, say it's off and where to turn it on, and do nothing else.
  - Which vaults agents may use, each "read only" or "read and prepare drafts".
  - "Install the `duly` command" / "Remove": a link in `~/.local/bin` (or `/usr/local/bin` when
    asked), with its state shown (installed, missing, points at an older app).
  - Per agent (Claude Code, Codex, Cursor, others as text): "Connect" writes the MCP entry into
    that agent's own settings file, "Disconnect" removes exactly that entry; the snippet is shown
    either way, for agents the app doesn't know.
  - "Recent agent activity": what agents read and changed, newest first.
  Tools read anything allowed and prepare drafts. Sending email and anything irreversible (lock,
  unlock) stays a click in the app, as the hard rules say; a tool can only queue it for the user.
- History: set up per vault in Settings → Vault → History, off by default. "Keep history" turns it
  on; after each save the app commits the files it wrote, with a message saying what ("Invoice
  SS-4/2026 created"). The git folder lives in the app's data folder, with the vault as its work
  tree, never `.git` inside a synced vault. History is per computer. The same section shows recent
  changes, an optional remote (the user's own private repository) with "Push now" and "Push after
  each change", and "Stop keeping history", which asks whether to keep or delete what's recorded.

**Why:** one rule set for the UI, the CLI and agents; the watcher already picks up changes made
outside the window, and revisions already stop two writers overwriting each other. Cloud sync
(iCloud, Google Drive, Dropbox) is known to corrupt git folders: thousands of small files synced
out of order. Keeping the git folder outside the vault avoids that and keeps it off the cloud.

**Consequences:**
- Every UI command needs a non-UI entry point: the core stays free of Tauri types (already the rule).
- The MCP server runs only when an agent starts it and only while the switch is on; no network
  port, no background service. Turning the switch off stops agents at their next call.
- Connecting an agent edits a file the app doesn't own: only its own entry, and only on a click.
- An invoice vault holds client and business data: pushing is opt-in, to a repository the user
  names, with a one-time warning; secrets never live in the vault, so none are pushed.
- Hand edits (by people or agents) are committed when the app next sees them, as "Changed outside
  the app", so history covers them too.
- Planned after invoices exist: F033 (CLI + MCP), F034 (history).
