# 0027 First releases: unsigned installers from CI, updates by hand
Status: Accepted
Date: 2026-12-09

**Context:** the first version needs installers for macOS, Windows and Linux (F020). Signing
needs an Apple Developer account (99 USD a year) and a Windows code-signing certificate; an
updater needs a signing key and a place to publish update manifests. There is one user for now.

**Options:**
- Signed and notarized builds with Tauri's updater from the start: the polished path, but costs
  and secrets before anyone but the user installs it.
- Unsigned builds from CI, updates by downloading the next installer: free, no secrets in CI;
  macOS and Windows warn on first open.
- Build locally only: no CI, so no Windows or Linux builds from a Mac.

**Decision:** CI (`.github/workflows/release.yml`) builds unsigned installers on a tag (a draft
GitHub release) or by hand (attached to the run). No auto-update yet; the app's version is in the
installer name, and a new version installs over the old one. The vault and settings are untouched
by reinstalling.

**Why:** the user is the only user; the warnings are a one-time click; nothing to pay for or keep
secret yet. The release workflow takes signing secrets later without changing shape.

**Consequences:**
- macOS: the first open needs right-click → Open (or System Settings → Privacy & Security →
  Open Anyway). Windows: SmartScreen → More info → Run anyway.
- Before sharing the app with others: add Apple signing and notarization (APPLE_* secrets for
  tauri-action), a Windows certificate, and tauri-plugin-updater with a signing key, then
  revisit this decision.
- The `duly` command on Windows prints nothing in a console window (a windowed program); MCP over
  pipes works. A console shim comes with signing.
