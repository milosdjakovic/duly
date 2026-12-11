# F040 Agents tab, decluttered; Switch and Disclosure

## Goal
The Agents tab reads at a glance: an "MCP server" switch with one line on what agents may do,
the vaults' access, the agents to connect (each with its "ask before editing" switch), recent
activity; the command, the snippet for other agents and what agents are told under Advanced.

## Approach
`$lib/ui/Switch` (vendor switch, glass knob, label and note on the left) for settings that act at
once; `$lib/ui/Disclosure` (native details) for an Advanced part. Checkbox stays for forms.

## Acceptance
- [x] One switch turns agents on; vault access only then.
- [x] Per-agent "Ask before X edits vault files" is a switch.
- [x] Command, other agents' snippet and instructions sit under Advanced, closed.
