# 0031 A vault server later, then web and mobile; the boundaries that allow it hold now
Status: accepted · 2026-12-12

**Context:** the user wants invoices sent on a schedule (every Friday) while no computer of
theirs is on. Later they want a web app and a mobile app with the same screens as the desktop
app. Sending from the user's own machines fails when they sleep. A server reading iCloud or
Google Drive is fragile (no iCloud API off Apple devices), and two machines that both send can
send the same invoice twice.

**Options:**
- Background helper on the user's machine: no server, but nothing is sent while it sleeps.
- A server that reads the vault where it is synced (iCloud, Drive): fragile, and needs that
  account's keys.
- **The server is the vault:** the vault moves to the user's own server as a git repository of
  the same TOML files, and the server sends. Apps connect to it.

**Decision:**
- **No automatic sending from the user's machines,** ever. Automatic sending (decision 0011, opt-in
  per schedule) runs only on a vault server.
- **Vault server (later):** one Rust binary or Docker image, self-hosted by the user. Each vault
  is a git repository of the same files, so every change is a commit. The server is the only
  writer and the only sender. It also serves a small management page: passkeys, devices and
  their keys, the email account, the sending log.
- **Moving vaults:** "Move vault to server" (the files, plus their git history if there is any)
  and "Download vault" (the folder plus the git repository). Local folder vaults stay, with no
  account needed.
- **Sign-in:** passkeys, no passwords; one key per device, revocable; recovery codes. SSO later,
  only once other people use the server.
- **Secrets:** still never in the vault. On the server, the email password is kept in its own
  encrypted store.
- **Deploying:** one machine with a disk and no cloud services, so it runs the same on Hetzner,
  Contabo, AWS, Google Cloud and others:
  - settings from environment variables, plus one data folder (SQLite for accounts, one git
    repository per vault);
  - automatic HTTPS; Intel and ARM images;
  - email on port 587;
  - optional encrypted backups to S3-compatible storage.

  First a cloud-init file with Docker Compose, then Terraform for Hetzner and AWS. Serverless
  container platforms are out.
- **Order of work:** server first, then the desktop app adapts, then a web app, then mobile
  (Tauri mobile), each when wanted. The details are in `architecture/platforms.md`.
- **Now:** no folders move. Two boundaries are enforced, so the move is mechanical when it comes:
  - Rust: Tauri appears only in the desktop shell modules;
  - Svelte: `@tauri-apps/*` appears only in `src/lib/api`.

**Why:**
- It's the only option that sends on time without the user's machine.
- No double sends, because there's one writer and one sender.
- Git history comes free.
- It stays plain files the user can download.
- The core is already plain Rust, with the agents' CLI and MCP server as a second front end
  (decision 0021), so a server is a third.

**Consequences:**
- Principle 2 now reads "no account needed": the server is optional and the user's own.
- Decision 0005: on a server, the email password is kept in the server's own store, not a
  keychain.
- Decision 0011: automatic sending runs on the server only.
- Open, to decide when the server is built: whether the desktop keeps an offline copy of a server
  vault (recommended).
- **Anyone hosts their own:** the server is open source and self-hosted, never a service we run.
  Installing, configuring and deploying it must work for a person or for their AI agent: every
  step is a `duly` command with JSON output, and each step can be checked.
