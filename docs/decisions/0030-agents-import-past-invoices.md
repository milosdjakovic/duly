# 0030 Agents import past invoices, at the highest access, each step in the history

Status: Accepted
Date: 2026-12-11

## Context
The user wants to give an agent a spreadsheet or another app's export and have it imported,
instead of mapping columns by hand. Agents could only read and prepare drafts (0021): nothing an
agent did numbered or marked an invoice sent. Importing does both, for invoices that were sent
elsewhere.

## Decision
- The agent turns the source into the app's import CSV with a script, and `check_import` (the
  import on a copy of the vault) proves it: each row's number or problem, and totals per currency
  the agent reconciles with totals it computes from the source. Then it asks the user.
- `import_invoices` works only where the vault allows "Read, drafts and edit files", the access
  that already trusts agents with the vault's files; `create_client` needs drafts.
- Every tool call that changes the vault is one commit in its history, "Agent: <what it did>",
  written by the agent's process right away, so it isn't marked "Changed outside the app".
- A row without a number that matches an invoice in the vault (client, day, amount, currency) is
  skipped, so an import run twice brings nothing in twice.

## Consequences
- An import can be looked at and undone from the history, step by step.
- The guide (`agents/import-guide.md`) is the agent's instructions; the check is deterministic.

## Rejected
- A new access level for importing: one more choice in Settings for a rare job; the files level
  already means "trust agents with this vault".
- The agent writing invoice files itself: skips numbering, totals and the snapshot rules.
- Drafts for imported invoices: the user would have to number and mark each one sent by hand.
