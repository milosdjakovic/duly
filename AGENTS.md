# Agent guide

Rules for any coding agent working in this repo (Claude Code, Codex, Cursor, …).

**This repository uses the project flow.** Every session, whichever agent, first runs
`tools/flow/bin/flow status` and reads `tools/flow/FLOW.md` and `tools/flow/PROCEDURES.md`.
Work, decisions, the backlog and releases are recorded as they say (decision
`2026-12-16-1423-adopt-the-project-flow`).

Cross-platform desktop invoicing app (macOS, Windows, Linux). The user's data lives in a
**vault**: a folder of plain TOML files they choose (home, iCloud, Google Drive…). The app
generates invoice PDFs from it, emails them from the user's own account, tracks payments,
and generates recurring invoices (including catching up on missed periods).

Stack: Tauri 2 · Rust core · Svelte 5 + TypeScript + Tailwind · shadcn-svelte (Bits UI)
behind our own `$lib/ui` layer · Typst for PDFs · lettre (SMTP) + OS keychain.

## Session routine (always)

1. Start from `flow status` and `scripts/agent/brief.sh` (both injected by hooks where the tool has
   them; otherwise run them yourself first). Trust them.
2. Run `./init.sh`. If it fails, fixing it is the first task.
3. Work on **one** change: the one `flow status` shows in progress, else one from the `next` issues.
   A small fix goes on main with a `changelog.d` line; a feature gets `flow start` (issue, branch,
   `docs/changes/<issue>-<slug>/proposal.md` and `tasks.md`).
4. Fill in the proposal before the code: scenarios in `docs/product/behaviour/` come with it.
5. Before each step, update `## Stopped at` in the change's `tasks.md`. If the session dies, it says where.
6. Build → verify against the proposal's "done when" → update docs in the same commit.
7. Finish with `flow finish` (it runs the gate, `scripts/agent/check.sh`). Leave the tree building and checks passing.
8. `work/features.json` and `work/features/` are the record of F001–F049, built before the flow:
   read them for history, never reword them. `work/STATE.md` keeps only the standing notes
   (blockers, settled rules, what to tell the user).

## Where things are (open only what the task needs)

- `docs/INDEX.md`: map of all docs, one line each. Start there, not with `ls`.
- `docs/vault-format/`: **the data contract**. Change it deliberately (see hard rules).
- `docs/decisions/INDEX.md`: why things are the way they are.
- `docs/product/behaviour/`: what the app does, as Given/When/Then scenarios linked to tests.
- `docs/architecture/testing.md`: how to test; read it before writing tests.
- `docs/changes/` changes in progress and archived · `changelog.d/` lines for the next release · GitHub issues the backlog.
- `work/STATE.md` standing notes · `work/features.json` features F001–F049 · `work/features/<id>/` their spec + notes.
- `src/AGENTS.md` and `src-tauri/AGENTS.md` (all Rust: `src-tauri/` and `crates/`): area rules; read the one for the folder you work in.

## Agent files (`.agents/`, tool-neutral)

| What | Where | In Claude Code |
|---|---|---|
| Workflows: feature, resume, wrap, decide | `.agents/workflows/*.md` | `/feature`, `/resume`, `/wrap`, `/decide` |
| Helper roles: reviewer, verifier, explorer | `.agents/roles/*.md` | sub-agents of the same name |
| Skills (Agent Skills format, `SKILL.md`) | `.agents/skills/<name>/` | skills (`.claude/skills` links here) |
| Hooks: brief at start, format on edit, checks at stop | `scripts/agent/*.sh` | `.claude/settings.json` |

Tool-specific folders (`.claude/`) hold only thin pointers to these files: change the files in
`.agents/`, never the pointers. A tool without sub-agents runs a role itself, in a fresh context if
it can. A tool without a stop hook runs `scripts/agent/check.sh` before saying it's done.

## Context budget

- Don't read `work/journal/`, features that pass, or superseded decisions unless the task needs history.
- Broad searches ("where is X used", "how does Y work") → the explorer role, which returns a summary.
- Procedures live in skills (`.agents/skills/`) and workflows (`.agents/workflows/`); use them instead of re-deriving steps.
- Read `flow status` and the `next` issues, not the whole `features.json`.
- Long command output (test runs, builds) goes to a scratch file; read its tail or grep it.
- Briefing a sub-agent: give it file paths and the question, not the session's history or your conclusion.

## Writing rules

- `work/STATE.md`: **rewrite**, never append. ≤ 30 lines.
- `notes.md`: dated bullets of findings and pitfalls only, not a log of every edit.
- Docs state what is true **now**, as bullets. History goes to decisions and the journal. A doc over ~200 lines gets split.
- Choosing between real alternatives → `flow decide "title"` (≤ 1 page) and add a line to `docs/decisions/INDEX.md`.
- `features.json`: set `"passes"` only after the verify steps ran. Never delete or reword entries.
- Small commits: `scope: what changed`, e.g. `invoices: add catch-up period calculation`; name
  what a commit settles on its own lines at the end, `Refs: #12`, `Fixes: #12`, `Refs: <decision id>`. End commit messages with the
  Co-Authored-By line from the session's attribution instructions.

## Shell on this machine
`ls`, `cat` and `rm` are aliased (eza, bat, interactive). In scripts and commands use `command ls`,
`command cat`, `command rm`. Rust comes from rustup: `. "$HOME/.cargo/env"` if `cargo` is missing.

## Hard rules

- **Escape hatches everywhere** (docs/product/principles.md). Built-in options are shortcuts, never walls:
  custom fields, free text, editable templates, and every invoice value editable before sending.
- **Vault safety:** atomic writes (temp file + rename); keep unknown keys when rewriting a file;
  every format change bumps `format_version`, adds a migration, and updates `fixtures/vaults/`.
- **Never put secrets in the vault** (it gets synced). Passwords and tokens go to the OS keychain.
- **Money is integer minor units** (cents), never floats.
- **Sent invoices are immutable.** Corrections use credit notes or a recorded unlock.
- **Light and dark mode everywhere.** Colors only from tokens (`tokens.css` has both); check new UI in both
  themes. Window controls stay native (decision 0012).
- **UI goes through our own components (`$lib/ui`), always.** Never a UI library directly
  (`bits-ui`, `$lib/ui/vendor`: lint-enforced) and no raw controls or loading text in screens
  (`src/lib/ui-only.test.ts`). A missing component is added to `$lib/ui` first.
- **No ellipsis in the UI, ever.** No "…" or "..." in any label, button, menu item, title,
  placeholder or status text: "Send", never "Send…". CSS doesn't draw one either: no `truncate`,
  `text-ellipsis` or `line-clamp`; long text wraps or is cut with `clip-end` / `clip-lines-2`.
  Checked by `src/lib/no-ellipsis.test.ts`.
- **Nothing is ever sent automatically from the user's machines** (decision 0031): sending, billing
  and reminders are a click. The app may only notify the user about what's due. This holds until the
  user explicitly decides otherwise, in a new decision; never relax it on an agent's own judgement.
- No personal or business data (names, IBANs, addresses) in the repo. Use fictional fixtures.
- **Evidence before claims.** Say "passes", "fixed" or "done" only about a check you ran in this
  message and saw succeed; otherwise say it's unverified. "Should work", "probably", "seems to" are
  red flags: run the check instead. A sub-agent's "success" is a claim: check the diff and rerun.
  (Adapted from superpowers' verification-before-completion, MIT.)
- **Tests:** behaviour has a scenario and a tagged test; new behaviour and bugs get a test that is seen failing first; never
  weaken or skip a test to get green (docs/architecture/testing.md, checked by `test-rules.sh`).
