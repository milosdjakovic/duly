# 0001 Tauri 2 over GPUI
Status: Accepted
Date: 2026-12-06

**Context:** Desktop app for macOS, Windows, Linux; mostly forms and tables; must be easy to install.
**Options:** GPUI + gpui-component (all Rust, native feel), Tauri 2 (Rust core + web UI), Electron.
**Decision:** Tauri 2.
**Why:** Installers for all three OSes built in; stable API (GPUI is pre-1.0 with breaking changes
and thin docs); large ecosystem of form and table components; small download (~5–10 MB vs Electron's 100+).
**Consequences:** All logic stays in Rust; UI is web tech. Webview differences between OSes must be tested.
