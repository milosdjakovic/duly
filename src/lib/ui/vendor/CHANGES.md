# Changes to vendor (shadcn-svelte) files

Record every manual edit here so updating a vendor component doesn't silently drop it.

- 2026-12-06: initial install (style `vega`, base color `neutral`): button, input, select, dialog, label, separator. No edits.
- Note: `shadcn-svelte init/add` may rewrite CSS variables in `src/app.css`. Our tokens live in
  `src/lib/styles/tokens.css`; if the CLI adds variables to app.css, move them there.
- 2026-12-07: added textarea, checkbox, popover, command (+ input-group, which command uses), unedited.
- 2026-12-08: menus match the fields (tokens `--field-radius`, `--menu-padding`): popover and
  select content `rounded-field`; command root `rounded-field p-menu gap-menu` (was `rounded-xl! p-1`);
  command input wrapper lost its `p-1 pb-0` and its box is `rounded-menu-item!`; command and select
  items `rounded-menu-item` (was `rounded-sm`); select viewport `p-menu`.
- 2026-12-08: added dropdown-menu. Content `rounded-field p-menu` (was `rounded-md p-1`) and no
  `w-(--bits-dropdown-menu-anchor-width)` (a ⋮ trigger is narrower than its items); item
  `rounded-menu-item` (was `rounded-sm`).

## switch (added 2026-12-11)
- Thumb: the glass of a raised surface (`surface-item glass-rim border`) instead of a flat fill.
- Size: 38 × 22 px with an 18 px thumb (was 32 × 18.4 and 16), closer to macOS.
- Thumb slides on the app's curve (`duration-200 ease-slide`).

## Dropdowns line up with their trigger (2026-12-12)
- Popover content: `align` defaults to `start` (was `center`) and gets
  `min-w-(--bits-popover-anchor-width)`: at least as wide as what opened it, from its left edge.
- Dropdown-menu content: `min-w-(--bits-dropdown-menu-anchor-width)` (a minimum, not the width:
  a ⋮ trigger is narrower than its items).

## Dropdowns are glass (2026-12-16, decision 0033)
- Select, dropdown-menu (and sub) and popover content: `glass` instead of `bg-popover`, `ring-1
  ring-foreground/10` and `shadow-md` / `shadow-lg`.
- Command root and the select's scroll buttons: `bg-transparent` (was `bg-popover`), so they don't
  cover the glass.

## Highlighted items stand out (2026-12-16)
- Select, dropdown-menu (item, checkbox, radio, sub trigger) and command items: the highlighted or
  focused item is `bg-menu-highlight text-foreground` (was `bg-accent` / `bg-muted`, which barely
  showed on the glass).
