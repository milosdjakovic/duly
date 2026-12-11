# F034 Vault history

## Goal
See what changed in the vault and when, get earlier versions back, and keep a copy in the user's
own repository, without ever putting a `.git` folder in a synced vault (decision 0021).

## Approach
1. `history.rs`: a bare git repository per vault in `<config>/history/<name>-<hash>.git` (git2,
   no network). Each snapshot builds a tree from the vault's files (hidden and temporary files
   left out) and commits it when it differs from the last one. No index, no work tree.
2. Messages in words from the diff: "Invoice AS-37/2026 changed", "Client x created", "Services
   changed"; more than three: the first two "and N more changes", all of them below.
3. Changes the app didn't write: every atomic write and trash move is remembered (path, content
   hash); a file not as the app left it makes the entry "Changed outside the app: ".
4. When: after each burst the watcher reports, and when a vault opens (changes made while closed).
   On a thread of its own.
5. Push: the user's git (`git --git-dir push <remote> main`), never prompting; by hand or after
   each change. Per computer, in the app config.
6. Settings → Vault → History: "Keep history", recent changes, "Push to", "Push now", "Push
   after each change", "Stop keeping history" (keep or delete).

## Scenarios
HIST-01 … HIST-05 (docs/product/behaviour/vault.md)

## Acceptance
- [x] 1. Snapshots, messages, outside changes, no `.git`, stop, push: Rust tests, mutation-checked.
- [x] 2. Settings UI tests; e2e flow `history` (app change, hand edit, push to a local repository,
  delete); light and dark.

## Later
- Show a file as it was at an entry and restore it (`history::file_at` reads it already).
