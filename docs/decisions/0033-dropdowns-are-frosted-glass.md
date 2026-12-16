# 0033 Dropdowns are frosted glass
Status: Accepted
Date: 2026-12-16

**Context:** Dropdowns (Selects, ⋮ menus, popovers, the command palette's list) were a solid white
or dark fill with a thin ring, unlike the glass look of the primary button and the selected sidebar
item. The tokens said "no blur or transparency (decision 0012)", but 0012 is about the window
itself: a see-through window needs a private macOS API. Blur drawn inside the page is plain CSS.

**Options:**
- Keep solid dropdowns: consistent with 0012's wording, but out of step with the rest of the glass.
- Frosted glass inside the page (`backdrop-filter`), the window staying opaque.

**Decision:**
- Every dropdown surface uses one `glass` utility (`src/app.css`): a see-through fill (`--glass`,
  at `--glass-opacity`, 68%, the one opacity every see-through surface reuses), a blur of what's
  under it (`--glass-blur`), the primary button's edge and highlight
  (`--glass-border`, `--item-rim-*`) and the floating lift (`--float-shadow`), all tokens in both
  themes.
- Nothing inside a dropdown paints its own solid fill over the glass.
- The window stays opaque (0012 holds): no window transparency or vibrancy.

**Why:** one glass language across the app; one utility, so a change reaches every dropdown.

**Consequences:** `src/lib/ui/glass.test.ts` and the e2e dropdowns flow check it. Text on glass
must stay readable in both themes: raise `--glass` before lowering contrast elsewhere.
