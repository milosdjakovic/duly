# F045 Import with an agent

## Goal
Give an agent a spreadsheet, another app's export or anything else and say "import this": it
turns it into the app's import CSV, proves it right, and imports it through the app, each step
recorded in the vault's history.

## Approach
- The agent's instructions are a guide the tools serve (`import_guide`); the deterministic check
  is the import run on a copy of the vault (`check_import`) with totals per currency to reconcile
  against the source; `import_invoices` and `create_client` write through the app's core.
- Every tool call that changes the vault is one history commit, "Agent: <what it did>", made by
  the agent's process at once (decision 0030).
- Rejected: the agent writing files itself; a new access level; drafts for past invoices (0030).

## Scope
- Tools (MCP and the `duly` command): import_guide, check_import (CSV text or file),
  import_invoices (needs "Read, drafts and edit files"), create_client (with a prefix).
- History: one commit per writing tool call.
- Import safety for everyone: a row without a number matching an invoice already in the vault is
  skipped; a row with more values than columns is refused.
- Settings → Agents shows the import guide.

## Out of scope
- Multi-line invoices from the source (one row each, total and a description naming the lines).

## Scenarios
IMP-07 .. IMP-10 in docs/product/behaviour/import.md.

## Acceptance
- [x] Agent instructions and check (Rust tests, mutation-checked).
- [x] Import tools over MCP and the command; refused below files access.
- [x] History commit per step, worded for the agent.
- [x] e2e `agent import`: client added, a missing quote caught, totals, import, history, list
      (shots looked at in light and dark).
- [x] `scripts/agent/check.sh` passes.

## Review focus
- A second import must bring nothing in twice, numbered or not.
- A value cut by a comma must not come in silently.
- The window's watcher and the agent's process both commit to the same history.

## Plan
- [x] 1. Tools, guide, commit per step, duplicate and comma rules, tests.
- [x] 2. Settings shows the guide; e2e; docs.

## Docs to update
- docs/product/behaviour/import.md, docs/decisions/0030, architecture and product overviews.

## Checked
- Found by the e2e flow: an unquoted comma used to cut a value silently, and re-running an import
  without numbers duplicated invoices. Both fixed for the app's Import too.
