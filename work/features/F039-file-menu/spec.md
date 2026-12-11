# F039 File menu: New and Import

## Goal
The menu bar offers what the app makes, the way Mac apps do: File ▸ New ▸ Invoice (⌘N), Client,
Service, Schedule, Company, and File ▸ Import Invoices. Records are made with "New X" everywhere
(menu, palette, buttons), never "Add X"; "Add" stays for rows inside a form.

## Approach
`menu.rs` puts a New submenu and Import Invoices at the top of the default File menu. A pick sends
`MenuAction` (a typed event) to the UI; AppShell runs the palette action of the same name, so the
menu, the palette and the buttons share one path (leave guard, section, `reopen`).
Not: a menu built in JS (Tauri's JS menu API, a second source of truth); accelerators handled in
the web view (the menu owns ⌘N, so it works with focus anywhere).

## Scope
- File ▸ New ▸ Invoice ⌘N · Client · Service · Schedule · Company; File ▸ Import Invoices.
- The palette shows ⌘N on New invoice.
- About: the app's icon, one version, a line on what the app does.
- Wording: New client / service / schedule / company in buttons, palette and docs.

## Out of scope
- A Go menu (sections, Back, Forward): later, if wanted.

## Acceptance
- [x] File ▸ New ▸ Client opens a new client form (unsaved changes asked about first).
- [x] ⌘N makes a new invoice. (menu accelerator, Rust test)
- [x] No "Add client/service/schedule/company" left in the UI.
- [x] About shows the app icon and "Version 0.1.0" once. (read via accessibility: one image, one version)

## Plan
- [x] 1. Wording, About, keycaps.
- [x] 2. Menu and MenuAction event, tests.
- [x] 3. e2e, docs, wrap.

## Review focus
- Menu accelerators vs the web view's own key handling (no double run).
