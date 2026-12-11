# F002 notes

- 2026-12-06: `shadcn-svelte init/add` are interactive (clack). Non-interactive runs need a pseudo-terminal:
  `expect` with `"◆" { send "\r"; exp_continue }`. Escape `$lib` as `\$lib` inside `expect -c`.
- 2026-12-06: shadcn-svelte now needs `--preset` (nova, vega, maia, lyra, mira, luma, sera, rhea). We use `vega`.
  It validates aliases against tsconfig, so run `svelte-kit sync` first.
- 2026-12-06: shadcn uses the `cn` package (shadcn-ui org) instead of clsx + tailwind-merge.
- 2026-12-06: our wrappers cast rest props to the vendor's prop type (`{...rest as VendorProps}`); the vendor's
  ButtonProps is a button ∩ anchor intersection that TS can't check against plain button attributes.
- 2026-12-06: jsdom fires synthetic clicks on disabled buttons; test the `disabled` attribute instead.
- 2026-12-06: the webview's DOM isn't reachable via macOS accessibility (osascript). UI click flows need a
  different harness later (e.g. WebDriver via tauri-driver, which doesn't support macOS; or Playwright against the Vite dev server with mocked commands).
- 2026-12-06: shell aliases on this machine (`ls`→eza, `cat`→bat, `rm` interactive) can hang or prompt in
  agent shells. Use `command ls`, `command cat`, `command rm`.
- 2026-12-06: title bar: macOS uses `titleBarStyle: "Overlay"` + `hiddenTitle` (ignored on Windows/Linux).
  The layout has a 40 px `data-tauri-drag-region` header with `pl-20` for the traffic lights; dragging needs
  the `core:window:allow-start-dragging` permission. Interactive elements in that strip must not be drag regions.
- 2026-12-06: a debug build's target/ was 2.3 GB and filled the disk. `[profile.dev] debug = "line-tables-only"`
  and no debug info for dependencies keep it smaller.
- 2026-12-06: traffic lights looked oval on white without a bar (measured: still 14×14 pt circles). Moving them to
  `trafficLightPosition` {16, 13} (centered in the 40 px header) gives them room and fixes the impression.
- 2026-12-06: the user found {16,13} worse. Safari/Rex look comes from a unified NSToolbar (larger corner radius,
  more inset traffic lights; buttons are still 14 pt everywhere). Implemented in `window.rs` via objc2 /
  objc2-app-kit (versions matching Tauri's: objc2 0.6, objc2-app-kit 0.3); `trafficLightPosition` removed.
- 2026-12-06: "buttons look small, no glass": measured Calculator's buttons on the same Mac: identical (14 pt, same style).
  The difference was the background: the system is in dark mode and Duly was always light. The Tauri web view's
  prefers-color-scheme reported light, so the theme comes from the native window (`$lib/api/theme.ts`,
  `getCurrentWindow().theme()` + `onThemeChanged`). The user wants plain native controls, nothing custom.
