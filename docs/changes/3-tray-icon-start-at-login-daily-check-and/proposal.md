# Tray icon, start at login, daily check and notifications

Issue: #3
Outcome: Done. A menu bar icon, opening at login and a daily notification of what is due, each off by default.
Spec: docs/product/behaviour/notifications.md, docs/product/behaviour/README.md, docs/architecture/notifications.md

## Problem

Nothing tells the user that an invoice is late, due soon, or that a period is waiting to be billed
unless they open the app and look at Overview.

## What changes

- Settings gets a tab "This computer" holding three switches, each off by default and each for
  this computer only (the app's config, never the vault):
  - **Show Duly in the menu bar** (the tray on Windows and Linux): an icon with a menu that says
    what is due, Open Duly, and Quit. With it on, closing the window keeps the app running there.
  - **Open at login**: the OS starts the app when the user signs in; with the menu bar icon on it
    starts without a window.
  - **Notify me once a day about what's due**: once a day, from 9:00, a notification says how
    many invoices are late, due within a week, how many periods wait to be billed and drafts to
    send. Nothing to say, no notification. Clicking it opens Overview.
- The check runs on the vault that is open, while the app is running (in the menu bar or with its
  window open).
- It only notifies (decision 0031): it never sends, bills or reminds by itself.

## Out of scope

- A helper that runs while the app is closed; checks while the computer sleeps.
- Choosing the hour, or notifying more than once a day.
- Notifications on a vault server (decision 0031, later).

## Done when

- Scenarios NOTIFY-01 to NOTIFY-05 hold, with tests seen failing first.
- The switches save to the app config and apply at once; the e2e flow turns each on and off and
  checks the notification text through the e2e log (the real OS is never touched in e2e).
- Light and dark screenshots of the tab.
