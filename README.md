# Duly

Desktop invoicing for freelancers and small companies, on macOS, Windows and Linux.

Your data stays in a folder you choose, as plain text files: keep it on your computer, or sync it
with iCloud Drive, Google Drive or Dropbox. No account, no server, no subscription.

- **Invoices**: PDFs from editable templates, numbered per client or per company, credit notes
  and corrections, every value editable before sending.
- **Email** from your own account; the password stays in your computer's keychain.
- **Payments**: mark invoices paid (in full or in part), see what's late, send reminders.
- **Recurring schedules**: weekly, monthly or custom, catching up on periods you missed.
- **Companies, clients, services and tax codes**, with VAT notes and country rules.
- **Overview** of what you're owed, billed and received.
- **Exports**: CSV for your accountant, PDFs, a backup of the whole vault.
- **History** of every change, kept outside the vault, optionally pushed to your own repository.
- **AI agents** (Claude Code, Codex, Cursor and others) can look things up and prepare drafts
  through the built-in `duly` command and MCP server, only if you turn it on. A hook asks you
  before an agent edits your vault's files directly.

## Download

Get the installer for your system from [Releases](../../releases/latest):

| System | File |
|---|---|
| macOS (Apple silicon and Intel) | `Duly_<version>_universal.dmg` |
| Windows | `Duly_<version>_x64_en-US.msi` or `Duly_<version>_x64-setup.exe` |
| Linux | `.deb` (Debian, Ubuntu), `.rpm` (Fedora), or `.AppImage` (any) |

The installers aren't signed yet, so your system warns on first open:

- **macOS**: open the app once, then System Settings → Privacy & Security → Open Anyway. If macOS
  says the app is damaged, run `xattr -dr com.apple.quarantine /Applications/Duly.app` once.
- **Windows**: SmartScreen → More info → Run anyway.
- **Linux**: `sudo apt install ./Duly_*.deb`, or `chmod +x Duly_*.AppImage` and run it.

To update, install the new version over the old one. Your vault, settings, saved passwords and
history stay.

### Just the `duly` command

For agents and your terminal, without the app (it's also inside the app: Settings, Agents):

```sh
# macOS, Linux
curl -fsSL https://github.com/milosdjakovic/duly/releases/latest/download/install.sh | sh
```

```powershell
# Windows
irm https://github.com/milosdjakovic/duly/releases/latest/download/install.ps1 | iex
```

It goes into `~/.local/bin` (Windows: `%LOCALAPPDATA%\Programs\duly`), checked against its
checksum, without admin rights. Run the same line again to update. Then
`duly agents allow /path/to/your/vault` and `duly agents on`, both of which ask you to confirm.
Linux needs glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36).

## Build from source

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22 or newer and
[pnpm](https://pnpm.io) (`corepack enable`). On Linux also the WebKit libraries:

```sh
sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libssl-dev pkg-config
```

Then:

```sh
git clone https://github.com/milosdjakovic/duly.git
cd duly
pnpm install
pnpm tauri build    # installers in src-tauri/target/release/bundle/
pnpm tauri dev      # or run it in development
```

## Development

- `./init.sh`: checks your tools, installs, builds and runs every check.
- `docs/INDEX.md`: map of the documentation. `docs/vault-format/` is the file format.
- `AGENTS.md`: how coding agents work in this repository.
- `docs/architecture/release.md`: how releases are built.

## License

[MIT](LICENSE)
