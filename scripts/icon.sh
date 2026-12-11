#!/usr/bin/env bash
# Makes the app icons. Sources:
#   src-tauri/icons/icon.svg    the icon as drawn: every flat icon (Windows, Linux, macOS 15 and
#                               older) is rendered from it
#   design/icon/layers/*.svg    the same icon split into its sheet, lines and folds, scaled so the
#                               canvas is the tile; copied into src-tauri/icons/Duly.icon, the
#                               macOS 26+ glass icon (Icon Composer format, compiled by the bundler),
#                               which macOS shows in its own icon style (Default, Dark, Clear, Tinted)
# Needs librsvg, ImageMagick and pnpm.
set -euo pipefail
cd "$(dirname "$0")/.."
ICON=src-tauri/icons/Duly.icon
tmp=$(mktemp -d)
trap 'command rm -rf "$tmp"' EXIT

# Flat icons, from icon.svg (mobile sets dropped). macOS 15 and older (icon.icns) keep icon.svg's
# own padding, the tile at 824 of 1024 as macOS's grid wants; Windows and Linux (the .ico and
# PNGs) get the tile at 90% of the square, as their icons fill more of it.
rsvg-convert -w 1024 -h 1024 src-tauri/icons/icon.svg -o "$tmp/mac.png"
magick "$tmp/mac.png" -crop 916x916+54+54 +repage -resize 1024x1024 "$tmp/wide.png"
pnpm tauri icon "$tmp/mac.png" -o "$tmp/mac" >/dev/null
pnpm tauri icon "$tmp/wide.png" -o "$tmp/wide" >/dev/null
for f in src-tauri/icons/*.png src-tauri/icons/icon.ico; do
	cp "$tmp/wide/$(basename "$f")" "$f"
done
cp "$tmp/mac/icon.icns" src-tauri/icons/icon.icns

# The glass icon.
command rm -f "$ICON"/Assets/*.svg
cp design/icon/layers/*.svg "$ICON/Assets/"
echo "icons made"
