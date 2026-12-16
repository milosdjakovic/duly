# 0012 Native macOS window controls; light and dark mode from the system
Status: Accepted
Date: 2026-12-06

**Context:** After hiding the macOS title bar, the window buttons looked smaller, oval and "without
glass" compared with Safari and Rex. Several attempts went wrong before the cause was found:
- `trafficLightPosition` {16, 13}: moved the buttons by hand; looked worse.
- Suspected the dev binary, the SDK version in the binary, and `LSRequiresCarbon` in Info.plist. None mattered.
- Measuring Calculator's buttons on the same Mac showed they were **identical** to ours (14 pt, same style).

**Actual cause:** the system was in dark mode and Duly was always white. The same native buttons look
small and flat on a white background and rich on dark glass. The Tauri web view's
`prefers-color-scheme` reported light even with the system dark, so CSS alone didn't switch.

**Decision:**
- Window controls are the native macOS ones. Never draw, resize or hand-position them.
- macOS: overlay title bar + an empty unified `NSToolbar` (`src-tauri/src/window.rs`), so macOS lays out
  corners and controls exactly like Safari. No `trafficLightPosition`.
- The app supports light and dark mode and follows the system by default. The theme is read from the
  native window (`src/lib/api/theme.ts`: `getCurrentWindow().theme()` + `onThemeChanged`), applied as the
  `.dark` class. `app.html` only sets a first guess before paint.
- No transparent window or glass effect: it needs macOS private API, which blocks the Mac App Store.

**Consequences:**
- Every screen and component must work in both themes; colors come only from tokens.
- A light | dark | system override goes into settings (F029).
- When something native "looks wrong", compare with a native app on the same machine before changing anything.
