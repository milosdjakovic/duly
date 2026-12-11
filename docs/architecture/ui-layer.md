# UI layer

Goal: the component library can be replaced by rewriting files in `src/lib/ui/` only.

## Layers
1. `src/lib/styles/tokens.css`: colors, spacing, radius, fonts as CSS variables. Restyling = editing this.
2. `src/lib/ui/vendor/`: shadcn-svelte output, as generated (built on Bits UI). Only `src/lib/ui/` may import it.
3. `src/lib/ui/*.svelte` + `index.ts`: **our** components with **our** API. The only public UI entry point.
4. `src/lib/components/`: app components (ClientPicker, MoneyInput, LineItemsTable), built only from `$lib/ui`.
5. `src/routes/`: screens.

## Current state
- Vendor: shadcn-svelte, style `vega`, base color `neutral`, Lucide icons, Inter font; `components.json`
  points all aliases at `$lib/ui/vendor`. Class merging via the `cn` package (`src/lib/utils.ts`).
- Ours: `Button` (variant primary|secondary|tertiary|danger, icon, href),
  `Input` (label, hint, error, bindable value), `Select` (items, bindable value, placeholder, label, onchange),
  `Dialog` (bindable open, title, description, body, footer snippet, onclose).
- Vendor edits are logged in `src/lib/ui/vendor/CHANGES.md`.

## Rules
- Screens and app components import only from `$lib/ui`. Enforced by ESLint `no-restricted-imports`
  on `bits-ui` and `$lib/ui/vendor/*` outside `src/lib/ui/`.
- Our components take simple props named in app terms (`items`, `value`, `placeholder`, `onchange`),
  not the vendor's compound parts. Most uses should be a single tag.
- Pass through only `class` and standard HTML attributes. Never vendor-specific props.
- Always wrap complex components: Combobox, Select, Dialog, DatePicker, Table, Toast, Menu.
  Simple ones (Button, Input, Checkbox) may be the shadcn file itself, edited in place.

## Sizes and spacing
- **Controls are 36 px tall, one size:** buttons, icon buttons (36 px circles), inputs, selects,
  comboboxes, sidebar items and the sidebar button. `Button` has no size prop. Button labels never
  end in "…".
- **Controls follow macOS 27 (Golden Gate), measured from AppKit at 36 pt:** 12 px side padding
  (`px-control`), 8 px between an icon and its text.
  - Buttons are pills filled with `bg-control`, no border; an icon-only button is a circle.
  - Text fields (inputs, text areas, the tag box) are `bg-field` with a 1 px `border-field-border`.
  - Select and combobox triggers are filled with `bg-control`, no border.
  - Fields, triggers and the menus they open share `rounded-field` (12 px). Only buttons and
    sidebar items are pills.
  - Menus (select, combobox) have `--menu-padding` (4 px) inside, also between a search
    field and the first item; the search field and items are `rounded-menu-item`, the field radius
    less that padding, so the corners run parallel.
  - Hover: filled controls go to `control-hover`; everything unfilled (tertiary buttons, the
    sidebar button, sidebar items) to `hover`, the sidebar item's hover.
  - Set in the `$lib/ui` wrappers and the vendor styling (logged in `vendor/CHANGES.md`), tested
    in `src/lib/ui/controls.test.ts`. `cn` (`$lib/utils.ts`) knows our token names, so
    `rounded-field` replaces a vendor's `rounded-md` instead of losing to it.
- **Every field takes `label`, `description` and `error`** (Input, Textarea, TagInput, Select,
  Combobox), drawn by `Field`: the description sits under the control, an error replaces it. Help
  about a field goes there, never as loose text beside it.
- **Records in a list are rows of a table** (`RecordRows` + `RecordRow`: invoices, clients,
  services, companies): each row is a card whose cells line up with the other rows' (CSS
  subgrid). The row itself is still (no hover, not clickable). On the right: the main action, a
  secondary button with a pencil, "Edit" ("View" for a sent invoice); before it one other action
  as a tertiary button, or several in a ⋮ `Menu`. Destructive actions stay in the record's form.
- **"Manage …" buttons** (`ManageButton`, with the cog) open the Settings tab behind a field, e.g.
  "Manage tax codes" beside a Tax select.
- **Placeholders:** an Input or Textarea given `placeholders` (from `usePlaceholders(kind)` in
  `components/placeholders.svelte.ts`, loaded from Rust) gets "Placeholder" at its label (a
  searchable list) and "/" in the field (an inline list the field's keys drive; only the starts of
  a key's words match, so "07/09" or "a/b" close it at once). A pick goes in as `{{key}}` through
  an input event, so bindings and handlers follow (F044).
- **Long pickers render in pages:** a Combobox filters by itself and renders 40 matches at a time,
  more as the list scrolls (300 currencies opened in ~150 ms, now ~60 ms).
- **Four button variants, nothing else:**
  - `primary` (default): the selected sidebar tab, via the `tab` utility (app.css) both use. The
    top bar's action is primary.
  - `secondary`: a filled pill (`bg-control`).
  - `tertiary`: no fill until hovered, like the sidebar toggle (muted text, `hover` fill).
  - `danger`: anything that removes or deletes. Red text on the secondary fill, a see-through
    red fill on hover; as an icon (×) it stays unfilled until hovered.
- **Dialogs have no ×.** The bottom row always starts with the button that leaves: "Cancel" before
  the actions, "Close" when the dialog only explains something. `Dialog` adds it itself, so a
  footer holds only the actions; never add a Cancel or OK of your own. Esc does the same.
- **The tab's shadow has no offset**, only a soft blur under the 8 px gap, so it never reaches a
  neighbouring element.
- **One gap: 8 px** (`--pane-gap`) between the window edge, the sidebar items, the pane and the
  controls. The top bar is 52 px = 8 + 36 + 8, so its controls sit 8 px from the window top and
  8 px from the pane, the same distance as the sidebar items from the window edge and the pane.
- **The main pane has no title** and **the same padding on all four sides** (32 px, `p-8`). The
  sidebar says which section is open, a tab bar which tab; with the sidebar collapsed to icons the
  section's name shows in the top bar. Headings naming a record ("New schedule") stay.
- **A section's explanation is a ? in the pane's bottom-right corner** (`PaneHelp`, drawn by
  `AppShell` outside the scrolling content). Its tooltip opens above, right-aligned. The pane's end
  then grows by the button plus a gap, so scrolled to the bottom the last row ends above it.
  Lists have no search of their own. Invoices has a row of filters at the top (`InvoiceFilters`,
  rules in `invoices/find.ts`, shared with the palette's month, status and amount words). Empty
  lists show "No X yet." and the New button.

- **The command palette** (`palette/Palette.svelte` on `CommandPalette`): ⌘K or the Search button
  centred in the top bar. Opening grows the button into the field (240 ms, like the sidebar), fades
  the rest of the bar and drops the results below the field, as wide as it; not a dialog. Closing (Esc,
  ⌘K) gives the focus back to what had it before, or to nothing, never the Search button; a pick
  leaves it to what opens. It ranks records, places and actions together (`palette/search.ts`);
  `>` narrows to actions, ⌘O to records; nothing typed shows recent places, the sections, then
  actions. Picking goes through `openTarget` in AppShell (leave guard, section, `reopen`); a jump
  straight to a record doesn't record its section's list on the way. Each list loads on its own,
  the cached ones first (`lists.ts`). Invoices takes `NEW` and `IMPORT` from it.
- **Record forms have no back arrow.** The top bar's Back goes back a step; a click on the open
  section's sidebar item goes to its list (`pick` in AppShell; `go` from screens never does).
  Settings editors not in the history yet keep theirs (`no-form-back.test.ts`).
- **Floating controls** (over the pane's content, like the ? in its corner) use `floating`: the
  tab's glass plus `--float-shadow`, which falls below them. One style for all of them.
- **Settings that act at once** use `Switch` (label and note left, switch right, glass knob);
  `Checkbox` is for choices inside a form. Things most people never need go under a closed
  `Disclosure` ("Advanced").
- **Shortcuts** show as keycaps: `Keys shortcut="⌘K"` (one `Key` per key). Never as plain text.
- **The menu bar** (`menu.rs`): File ▸ New ▸ Invoice (⌘N), Client, Service, Schedule, Company and
  Import Invoices send `MenuPicked`; AppShell runs the palette action with the same id. Records are
  made with "New X" everywhere; "Add" is for rows inside a form.
- **Loading** is the `Loading` spinner, centred in the pane, shown only after 400 ms. Never a
  written "Opening" or "Loading" line (`src/lib/ui-only.test.ts`).
- **Button groups** (`ButtonGroup`) look like one button: the group has the single button's
  tab glass and height, its parts (tertiary Buttons) have no surface of their own and highlight
  their whole part on hover, clipped to the pill. A short divider, 8 px short of the top and
  bottom, is centred on the boundary and fades while either neighbour is hovered or focused.
- **Back and forward** (`NavButtons` in a `ButtonGroup`, 20 px carets) start the top bar's own
  area, so in the rail they follow the sidebar button and come before the title. History
  (`history.svelte.ts`) keeps the last 50 places for the session: sections, Settings tabs and the
  record a screen has open. A screen reports where it is with `shell.here(section, record, label)`
  and says how to reopen a place with `shell.reopens(section, open)`; a new screen with records
  must do both. Holding a button (450 ms), right-clicking it or ArrowDown lists the places that way.
  Keys ⌘[ and ⌘], and the mouse's side buttons.
  The lists show each place once, at its nearest visit, never the one shown, at most 10.
- **Floating things keep the pane's gap from the window's edge** (`EDGE_GAP`, 8 px, as
  `collisionPadding` on menus, selects, pickers and tooltips). Menus are at most 22rem tall and
  scroll.
- **Collapsing the sidebar:** one CSS transition (`SLIDE` in AppShell: 240 ms, `ease-slide`)
  moves the sidebar's width, the pane's left edge and the bar's back and forward together, so
  nothing drifts apart. The pane's right edge stays and its content widens as it goes
  (`contain: layout` keeps the work inside it). The pane stays above the sidebar while it moves,
  so its shadow and rim stay whole; the sidebar has no background of its own and comes on top
  only in the rail, at rest. The bar title fades. Rail labels hide after the same 240 ms.
- **The top bar's main button is the shell's** (`shell.primary`: label, onclick, disabled):
  one button that stays while its label morphs (`MorphText`: the width follows, old and new
  words cross-fade at once in 140 ms with a 1.5 px blur). Screens put only extras before it (`shell.actions`, which fade).

## Forms and keyboard

- Opening a form (adding a record, opening one, a dialog with fields) puts the cursor in its first
  field: `autofocus` on that field. Skip it only when the first thing to do isn't typing (a list,
  a confirmation).
- Tab follows reading order: never a positive `tabindex`, no `tabindex` on things that aren't
  controls. Every control is reachable and works with the keyboard (Enter/Space, arrows in lists
  and selects, Esc closes dialogs and popovers). Focus is always visible (`focus-visible` ring).
- Bars that ask something (changed outside the app, file gone) use `role="alert"`; brief notes use
  `role="status"`.

## Motion
Animations are snappy: they confirm what happened, they never make the user wait.
- **100–150 ms, `ease-out`.** `duration-100` for hover and colour changes, `duration-150` for size
  and position (sidebar width, an item growing). Nothing longer, no bounce or spring.
- **No delays, except one:** what is shrinking keeps its content (text, background) until the
  shrink has finished, then fades (`delay-150`). Growing shows everything at once.
- **Grow to the content:** something that expands to show more (a rail icon showing its name)
  grows to fit that content, not to a fixed width.
- **Start at once and follow the pointer:** drags and resizes don't animate (`transition` off while
  dragging).
- **Animate the thing itself, not its neighbours:** width or opacity of one element; things around
  it must not jump (the sidebar's icons stay in place while it collapses).
- **Respect reduced motion:** `prefers-reduced-motion` turns transitions off (`app.css`).
- Opacity fades go with size changes, never alone for something the user waits on.

## Adding a component
Use the `add-ui-component` skill.
