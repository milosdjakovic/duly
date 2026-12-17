# Notifications, menu bar icon, opening at login

- Issue #3. Settings, This computer (`ComputerSettings.svelte`): three switches, each off by
  default, kept in this computer's `config.toml` under `[background]` (`config::BackgroundConfig`),
  never in the vault.
- What is due and when to say it is the core's: `notify::Due::of(dashboard)` counts late invoices,
  those due within `WEEK_DAYS`, periods to bill and drafts; `Due::text()` is the one line;
  `notify::due_now(last, now)` is once a day from `FROM_HOUR` (9:00). `notified_on` records the day.
- The shell (`src-tauri/src/background.rs`) shows it: a menu bar / tray icon whose menu says what is
  due, Open Duly and Quit Duly (`tray-icon` feature); `tauri-plugin-autostart` (a LaunchAgent on
  macOS) starts the app with `--at-login`, which keeps the window hidden when the icon is on;
  `tauri-plugin-notification` shows the day's line. With the icon on, closing the window hides it.
- A check runs every minute while the app runs, and at once when a switch changes.
- It only tells (decision 0031): nothing is sent, billed or reminded by itself.
- e2e: a debug run with `AGENT_CONFIG_DIR` never touches the OS; what it would do goes to
  `background.log` in that folder. `AGENT_NOW=YYYY-MM-DDTHH:MM` fixes the clock (`clock::now_local`).
- Not covered by automated tests: the real tray menu and login item (NOTIFY-05, manual).
