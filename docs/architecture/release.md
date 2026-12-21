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
- The `duly` command on its own (F047, decision 0031), in the same run (`cli` job):
  - Archives for `aarch64-apple-darwin`, `x86_64-apple-darwin`, `x86_64-unknown-linux-gnu`,
    `aarch64-unknown-linux-gnu` (`.tar.gz`) and `x86_64-pc-windows-msvc` (`.zip`, also runs on
    Windows on ARM), each with a `.sha256`. Built with `-p duly-cli --features standalone`.
  - Each native build is installed through its install script from a local copy of the release
    and run, so `install/install.sh` and `install/install.ps1` are tested there (`install.sh` also
    by `src/lib/install-script.test.ts`).
  - On a tag, `cli-release` attaches the archives and both scripts to the draft release. The
    scripts fetch from `releases/latest/download`, so they work once the release is published.
  - Linux builds on Ubuntu 22.04, so it needs glibc 2.35 or newer; it links only glibc and zlib
    (checked in the job: anything else fails it).
  - Unsigned, like the app. Downloaded by `curl` or PowerShell it gets no quarantine flag, so
    macOS and Windows don't warn.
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

## Sign-in clients (Google, Microsoft)
Accounts that sign in instead of using a password (#6) go through Duly's own OAuth clients, built
into release builds from three repository secrets. Without them a build still works: each account
gives its own client ID under "Your own client ID". Register once:

- **Google** (console.cloud.google.com): a project; APIs & Services, enable the **Gmail API**;
  OAuth consent screen: External, app name Duly, scopes `openid`, `email` and
  `https://www.googleapis.com/auth/gmail.send`, then Publish app (In production: an app left in
  Testing loses its sign-ins after 7 days). Credentials, Create OAuth client ID, type **Desktop
  app**. Its client ID and secret become `DULY_GOOGLE_CLIENT_ID` and `DULY_GOOGLE_CLIENT_SECRET`
  (a desktop app's secret isn't confidential: it ships in the app, PKCE protects the sign-in).
  Unverified, Google warns at sign-in and admits 100 users; verification for `gmail.send` needs a
  privacy policy URL, a home page and Google's review.
- **Microsoft** (entra.microsoft.com): App registrations, New registration, "Accounts in any
  organizational directory and personal Microsoft accounts"; Authentication, Add a platform,
  **Mobile and desktop applications**, redirect URI `http://localhost`; Allow public client flows,
  Yes; API permissions, Microsoft Graph, Delegated, `Mail.Send` (plus `openid`, `email`,
  `offline_access`). Its Application (client) ID becomes `DULY_MICROSOFT_CLIENT_ID`; no secret.
- Add the three as repository secrets (Settings, Secrets and variables, Actions). Both build jobs
  pass them in; `option_env!` in `crates/adapters/src/oauth.rs` reads them.

## Signing (later)
- macOS: an Apple Developer ID certificate and notarization. tauri-action takes
  `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`,
  `APPLE_PASSWORD`, `APPLE_TEAM_ID` as repository secrets.
- Windows: a code-signing certificate (`certificateThumbprint` in `tauri.conf.json`, or Azure
  Trusted Signing).
- Updates: tauri-plugin-updater with a key pair (`TAURI_SIGNING_PRIVATE_KEY`), the release
  publishing `latest.json`.
