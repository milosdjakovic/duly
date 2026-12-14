# Agents behaviour

AI agents use the app through the `duly` command and its MCP server (`duly mcp`), on the same core
as the window (decision 0021). Switched in Settings → Agents.

### AGENT-01 Agents are off until I turn them on, and only reach vaults I allow · auto
Given agents are off, or a vault isn't allowed in Settings → Agents
When an agent runs a `duly` command or an MCP tool on it
Then it gets nothing but a message saying where to turn agents on, and the vault is untouched

### AGENT-02 An agent reads, and prepares drafts only where I allowed drafts · auto
Given a vault agents may read, or read and prepare drafts
When an agent lists invoices and asks for a draft
Then it reads them; a read-only vault refuses the draft; an allowed one gets a draft that is never
numbered, sent or locked, and Settings → Agents lists both under recent activity

### AGENT-03 The MCP server answers tools and stops at once when I turn agents off · auto
Given an agent connected to `duly mcp`
When it lists and calls tools, and I then turn agents off
Then its next call is refused, without restarting anything

### AGENT-04 Installing the command and connecting an agent touch only the app's own entries · auto
Given my agent's settings file with my own entries in it
When I install the command and connect, then disconnect, the agent
Then `duly` runs this app, the agent's file gains and then loses only the app's entry, in the same
order as before, and disconnecting never creates a file

### AGENT-05 Agents are told how to use the app, and I can read what they're told · auto
Given an agent connecting to `duly mcp`
When it starts
Then it gets the app's guide: use the tools, never edit vault files directly unless I ask, and say
that doing so skips the app's checks; Settings → Agents shows the same text

### AGENT-06 An agent editing a vault's files directly asks me once per session · auto
Given Claude Code connected with "Ask before editing vault files" on, and a vault not set to edit files
When it edits a file in the vault, or runs a shell command that writes there
Then Claude Code asks me first; once I allow it, the rest of that session isn't asked again for
that vault, and Settings → Agents lists the edit. Reading files, and other folders, aren't asked about.
Codex, which can't ask, refuses the first edit with a message telling the agent to ask me in chat;
its next attempt in that session goes through

### AGENT-07 A vault I let agents edit is never asked about · auto
Given a vault set to "Read, drafts and edit files"
When an agent edits its files
Then nothing asks, and the tools work as with drafts

### AGENT-08 The guard is added and removed with the agent, touching only its own entries · auto
Given my agent's settings with my own hooks in them
When I connect the agent, turn the switch off and on, and disconnect
Then the app's hook appears, goes, comes back and goes, and my own entries stay as they were

### AGENT-09 Turning agents on and allowing a vault from the terminal needs me · auto
Given the `duly` command, with or without the app
When `duly agents on` or `duly agents allow PATH [--access read|drafts|files]` runs
Then it asks me to type yes, and refuses without changing anything when no one is at a terminal
(an agent, a pipe); `off` and `remove` never ask; `duly agents` lists what's allowed; the running
app keeps these changes when it saves its own settings and shows them in Settings → Agents.
(Stops an agent from granting itself access in passing; an agent that drives a terminal on
purpose could answer, so the vault list is still worth checking.)

### AGENT-10 Installing `duly` on its own from a release · auto
Given a release with `duly` archives for macOS, Linux and Windows
When I run the install script for my platform
Then it downloads my platform's archive, checks its checksum, installs `duly` into my own folder
(no admin rights) and tells me if that folder isn't on my PATH; a wrong checksum installs nothing

### AGENT-11 Settings → Agents shows a standalone `duly` · auto
Given `duly` on my PATH is a standalone install, not the app's link
When I open Settings → Agents
Then it shows that `duly`, its path and version, and offers no install over it

### AGENT-12 An agent reads the reports, even with read-only access · auto
Given agents may only read the vault
When an agent asks for the income, unpaid or tax report, as JSON or as CSV
Then it gets the report the app shows, for this year when it names no period, and nothing in the
vault changes
