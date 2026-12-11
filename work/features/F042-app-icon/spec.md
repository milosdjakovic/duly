# F042 App icon: layered glass on macOS, flat elsewhere

## Goal
A paper icon (background, page, text lines, folded corner) as an Icon Composer `.icon`, so macOS
26+ renders it as glass in Default, Dark, Clear and Tinted following the system; a polished flat
icon for macOS 15 and older, Windows and Linux.

## Approach (research 2026-12-11)
- SVG layers on a 1024 grid (`design/icon/layers/`); Icon Composer builds `src-tauri/icons/Duly.icon`.
- tauri-bundler 2.11+ compiles a `.icon` in `bundle.icon` with actool (Xcode 26+) into Assets.car
  and sets CFBundleIconName; `icon.icns` stays for older macOS.
- Flat fallback from the same layers: `pnpm tauri icon` for PNG and ICO; `.icns` padded to 824/1024.
- A forced appearance (Light, Dark, Clear) can only change the Dock icon while the app runs
  (`applicationIconImage`, a flat render from `ictool`); the Finder icon always follows the
  system. Setting the bundle's icon breaks its code signature: not done.

## Acceptance
- [x] macOS 26+: the Dock and Finder icon is glass and follows the system's look. (built app: CFBundleIconName, Assets.car with Aqua, DarkAqua and tintable; ictool renders of all six looks checked)
- [x] Windows and Linux: the flat icon, readable on light and dark. (`scripts/icon.sh`)

## Design
- The icon is `src-tauri/icons/icon.svg` as drawn: black tile, white sheet with two folded corners,
  13 lines. No colours added. The glass icon is the same geometry split into sheet, lines and folds
  (`design/icon/layers`), scaled so the canvas is the tile.
- Flat icons: macOS 15 and older keep icon.svg's padding (tile 824 of 1024); Windows and Linux
  get the tile at 90% of the square, as their icons fill more of it.
- The icon's look is left to macOS. A forced look (Settings → App icon) was built and dropped
  (2026-12-11): it could only set a still picture in the Dock while the app runs, which looks
  flat next to the system's live glass.
