# 0002 Svelte 5 + shadcn-svelte behind our own UI layer
Status: Accepted
Date: 2026-12-06

**Context:** The UI library must be replaceable later without touching screens.
**Options:** Svelte 5 or Solid; Bits UI directly or shadcn-svelte (copied into the repo, built on Bits UI).
**Decision:** Svelte 5 + shadcn-svelte in `src/lib/ui/vendor/`, wrapped by our components in `src/lib/ui/`.
**Why:** Svelte has the larger component ecosystem (shadcn-svelte, Bits UI). Svelte 5 runes remove
Solid's performance edge for this app. Wrapping with our own props keeps the vendor swappable.
**Consequences:** ESLint blocks vendor imports outside `src/lib/ui/`. See `architecture/ui-layer.md`.
