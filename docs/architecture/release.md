# Releases

How installers are made (F020, decision 0027).

## Building
- `.github/workflows/release.yml` builds on GitHub's machines:
  - macOS: one `.dmg` whose app runs on Apple silicon and Intel.
  - Windows: `.msi` and an `.exe` setup.
  - Linux: `.deb`, `.rpm`, `.AppImage`.
- By hand: Actions → Release → Run workflow. The installers are attached to the run, one zip
  per system (`duly-macos`, `duly-windows`, `duly-linux`).
- On a tag: `git tag v0.1.0 && git push origin v0.1.0` makes the same builds and a **draft**
  release with them. Check it, then publish it on GitHub.
- The version comes from `src-tauri/tauri.conf.json` (`version`); bump it, together with
  `package.json` and the workspace `Cargo.toml`, before tagging.
- Locally: `pnpm tauri build` makes the installers for the machine it runs on, in
  `src-tauri/target/release/bundle/`.

## Installing an unsigned build
- The README's Download section says the same for users; keep the two in step.
- macOS: open the `.dmg`, drag the app to Applications. Open it once, then System Settings →
  Privacy & Security → Open Anyway. If macOS calls it damaged (the download's quarantine flag on an
  unsigned app): `xattr -dr com.apple.quarantine /Applications/Duly.app`.
- Windows: run the `.msi`. SmartScreen: More info → Run anyway.
- Linux: `sudo apt install ./Duly_*.deb`, or make the `.AppImage` executable and run it.
- Updating: install the new version over the old one. The vault, the app's settings, saved
  passwords and the history stay.

## Signing (later)
- macOS: an Apple Developer ID certificate and notarization. tauri-action takes
  `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`,
  `APPLE_PASSWORD`, `APPLE_TEAM_ID` as repository secrets.
- Windows: a code-signing certificate (`certificateThumbprint` in `tauri.conf.json`, or Azure
  Trusted Signing).
- Updates: tauri-plugin-updater with a key pair (`TAURI_SIGNING_PRIVATE_KEY`), the release
  publishing `latest.json`.
