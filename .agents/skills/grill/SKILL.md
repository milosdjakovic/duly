---
name: grill
description: Interview the user in rounds about a feature, plan or decision until nothing is left to guess, sharpening the project's terms and recording decisions as they settle. Use before writing a spec for anything user-facing or that changes the vault format, and whenever the user says "grill me". Results go into behaviour scenarios, the spec, the glossary and decision records.
---
# Grill the plan

Adapted from Matt Pocock's `grilling` + `domain-modeling` skills (MIT, github.com/mattpocock/skills).

Interview the user until there's shared understanding. Map it as a **design tree**: every decision
branches into the decisions that hang off it.

## Before the first round
Read only what's needed: the feature in `work/features.json`, `docs/product/principles.md`,
`docs/product/glossary.md`, the area's `docs/product/behaviour/<area>.md`, the relevant
`docs/vault-format/` file. Don't ask what these or the code already answer.

## Rounds
The **frontier** is every decision whose prerequisites are settled: the questions you can ask now
without guessing at answers you haven't heard. Ask the whole frontier in one round, then wait.

**Write it like you'd talk it through with a colleague**, not like a form:
- **Open with a short catch-up** (2–4 sentences): which feature this is in plain words (never just
  its id), what it lets the user do, what's already settled and what this round is about. Someone
  coming back after a break should be able to answer without scrolling up.
- **Tell each question as a small story:** the situation in the user's real case ("you add your
  second company and send it an invoice…"), what could happen, then what you'd do and why. Prose,
  short paragraphs, no nested bullets or label/value lists; a bullet list only for options that
  really are a list.
- **Number the questions** so the user can answer "2: no, …", and end each with your
  recommendation in one sentence, worded so "yes" accepts it:

```
**1. <plain-language title>**
<the situation and the choice, two to five sentences>

➡️ <what you'd do, and the one reason that matters most>
```

- Keep rounds to ~5 questions, most important first.
- **"Do what you think is best"** accepts every recommendation in the round. Record each one with
  its reason in the feature's `notes.md`, then go on.
- A question that depends on another one still open this round belongs to a later round.
- After the answers, recompute the frontier and ask the next round.
- **Facts are your job, decisions are the user's.** Look facts up (or send a sub-agent); never ask
  the user for something you can find. Implementation details the user doesn't care about: decide
  them and say so in one line.
- Cover each branch: happy path, what the user sees, what is saved where, edge cases (empty, many,
  wrong, late, offline, synced from another machine), undo, and the escape hatch (principle 1).

## Sharpen the language while you go
- A term that conflicts with `docs/product/glossary.md`: say so at once ("the glossary says a
  *period* is X, you seem to mean Y; which?"). Vague words (account, company, customer): propose
  the precise glossary term.
- Test relationships with invented edge-case scenarios that force a precise answer.
- If the user says how something works and the code or vault docs disagree, surface it.
- When a term settles, update the glossary right away (user-facing meaning only, no code details).
- Offer a decision record (`.agents/workflows/decide.md`) only when all three hold: hard to reverse, surprising without
  context, a real trade-off between alternatives.

## Approaches (last round)
When the behaviour is settled, give 2–3 ways to build it in a message of their own: each with its
trade-off in a line or two, then your recommendation. The user picks; it goes into the spec's
Approach line. A hard-to-reverse choice also gets a decision record (`.agents/workflows/decide.md`).

## Done
The tree is done when the frontier is empty: every branch visited, nothing silently assumed.
Then write:
- scenarios in `docs/product/behaviour/<area>.md` (status `planned (Fxxx)`),
- the spec (from `work/features/TEMPLATE.md`): Approach, Scope, Out of scope, Scenarios, Acceptance,
  Review focus,
- anything still open to `work/STATE.md` → "Open questions".

Show the user the scenarios (short) and don't build until they confirm the understanding is shared.
