# Platforms: why the project is shaped this way

Today Duly is one desktop app. Later it may also be a vault server, a web app and a mobile
app (decision 0031). The project is shaped so each one can be added without rewriting what exists.

## The idea in one picture
```
            ┌──────────── one set of screens and components (Svelte) ───────────┐
            │  desktop (Tauri)      web (browser)       mobile (Tauri mobile)     │
            └──────────┬──────────────────┬───────────────────┬──────────────────┘
                       │ $lib/api: the only door to the core   │
             in-process (desktop)          HTTP (web, mobile, desktop with a server vault)
                       │                                       │
                 ┌─────▼──────────── the Rust core ───────────▼─────┐
                 │ vault, model, invoices, numbering, tax, PDF, email │
                 └────────────────────────────────────────────────────┘
```
- **One core.** All rules (numbering, totals, locks, PDFs, email) live once, in Rust. The desktop
  app, the agents' CLI and MCP server, and later the server all call the same code.
- **One door.** Screens talk to the core only through `$lib/api`. Today it calls Tauri commands.
  Later it gets a second implementation that calls the server over HTTP, and the screens don't change.
- **One set of components.** `$lib/ui` (atoms, molecules, organisms; see `/showcase`) and the
  screens are shared. Only the app shell around them differs: window controls on desktop, none
  on the web, a bottom bar on mobile.

## What is enforced now
- **Rust:** a workspace of four crates. `crates/core` (the core) and `crates/cli` (the `duly` command
  and MCP server) don't depend on Tauri (`crates/core/src/boundary_tests.rs`); only `src-tauri`, the
  desktop shell, does. The core reaches files, history, mail, passwords and changes only through its
  ports; `crates/adapters` holds the implementations (ports-and-adapters.md, decision 0032), so the
  server is new adapters, not a new core.
- **Svelte:** `@tauri-apps/*` is imported only in `src/lib/api` (lint rule in `eslint.config.js`).
- **Commands stay thin:** a handler only validates, calls a core function and maps errors, so an HTTP
  route can mirror it one to one.

## Where it's going, step by step
Each step comes only when it's wanted. Folders move at the step that needs them, not before.

| Step | What | Structure change |
|---|---|---|
| 0. Now | The core and the `duly` command as crates of their own (F046); `duly` released on its own for five platforms, with install scripts (F047) | `crates/core`, `crates/cli`, `install/`, done |
| 1. Server | Vault as a git repository on the user's own server; passkeys, device keys, management page, sending on schedule | new `apps/server` |
| 2. Desktop adapts | "Move vault to server", "Download vault"; `$lib/api` gets the HTTP implementation | none |
| 3. Web app | The same screens in a browser, served by the server | pnpm workspace: `packages/ui` and the screens become packages; `apps/web` |
| 4. Mobile | Tauri mobile with the same screens and a mobile shell | `apps/mobile` |

Target layout after step 4:
```
crates/core      Rust core (no Tauri, no HTTP)
crates/adapters  git history, SMTP, keychain, file watching; the server's adapters beside them
crates/cli       the `duly` command and MCP server
apps/desktop     Tauri shell (today's src-tauri shell modules and src/routes layout)
apps/server      HTTP API, accounts, passkeys, git vaults, sending, management page
apps/web         browser shell
apps/mobile      Tauri mobile shell
packages/ui      today's src/lib/ui
packages/app     today's screens and src/lib/components, shared by every shell
```

## Server rules (when it's built)
- Runs on one machine with a disk, with no cloud services, so it deploys the same on Hetzner,
  Contabo, AWS, Google Cloud and others. Settings come from environment variables, plus one data
  folder; a backup is that folder.
- It's the only writer of a vault and the only sender, so nothing is sent twice. No user machine
  sends automatically.
- A vault can always be downloaded as plain files plus its git history.
