# 0019 App flows: component tests plus the verifier, no WebDriver for now
Status: Accepted
Date: 2026-12-07

**Context:** F004 had to choose how to test the running app end to end. Apple ships no WebDriver for
WKWebView, so Tauri's official `tauri-driver` doesn't run on macOS (the main development machine).
WebdriverIO's embedded provider (`tauri-plugin-wdio-webdriver` 1.5.1, a server inside the app) does.

**Options:** (a) the embedded WebDriver plugin behind a cargo feature; (b) Playwright against the Vite
dev server with a faked backend; (c) Rust tests for logic, vitest component tests with a mocked
`$lib/api` for screens, and the verifier role in the running app for whole flows.

**Decision:** (c). The spike for (a), even as an optional dependency, re-resolved the whole lockfile:
Tauri went from 2.13.0 back to 2.11.6, about 1,500 lockfile lines changed (axum, tokio, GTK and
WebView2 crates), and the build failed. A test plugin must not choose the app's Tauri version.
(b) tests a fake backend, which our Rust tests already cover better, and needs a browser download.

**Update 2026-12-07:** whole flows are now also driven by an agent through a small driver built
into debug builds (`src-tauri/src/drive.rs`, on only with `AGENT_DRIVE=<port>`; client
`scripts/agent/drive.py`). It runs JS in the real window against the real Rust side, screenshots the
app's own window, switches light/dark, and sends close, menu Quit and AppKit `terminate:`. No new
dependency. `manual` scenarios can be checked this way; the spec records when.

**Consequences:** screens keep no logic (src/AGENTS.md), so component tests plus Rust tests cover
nearly everything; whole flows (start, restart, native folder picker) are `manual` scenarios checked
by the verifier, with the date and result in the feature's spec. Revisit when the plugin supports the
Tauri version we use (try it in a scratch copy first), or when CI on Linux can run `tauri-driver`.
