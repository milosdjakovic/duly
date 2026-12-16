# 0028 Going public: a fresh repository, v0.1.0 without installers
Status: Accepted
Date: 2026-12-11

**Context:** the repository goes public. Its early history may hold things the rules now keep
out (real names, the user's data), and commits carried a personal email address.

**Options:**
- Rewrite the history (filter-repo) and publish it: keeps the story, but every old commit must be
  checked, and a missed one is public for good.
- A fresh public repository from today's tree, one commit; the old one renamed and kept private.
- Publish as is: rejected, the old history isn't checked.

**Decision:** a fresh public `duly` with one commit ("Duly 0.1.0"), its tree checked for names,
IBANs, addresses and emails first; the old repository is `duly-private` (local branch
`archive/private-history`, remote `private`). Commits use the GitHub no-reply address. v0.1.0 is
a tag and a release with notes only: unsigned macOS builds are blocked on download, so
installers wait for signing.

**Consequences:** pushing a `v*` tag runs `release.yml`, which uploads installers to that tag's
release, draft or not. For v0.1.0 the run was cancelled, so nothing is attached. Next time, let
the workflow make the draft release and publish it after checking (0027), rather than creating
the release first.
