# One Email tab in Settings, with Accounts and Templates

Issue: #15
Outcome: Done, one Email tab with Accounts and Templates sections; the palette opens Email at Templates
Spec: docs/product/behaviour/email.md, docs/architecture/email.md

## Problem

Settings has two tabs for one subject, Email (the sending accounts) and Email templates, side by
side. They make the tab row longer than it needs to be (nine tabs) and split what belongs together.

## What changes

- One Email tab with two sections, Accounts then Templates, each under its own heading.
- Editing an account or a template fills the tab, as now; Back returns to both sections.
- Saving, ⌘S, the unsaved-changes guard and the top bar's Save behave as now in each section: only
  the section being edited owns them.
- The command palette's "Email templates" opens the Email tab scrolled to Templates.
- Settings has eight tabs.

## Out of scope

- Changing what the accounts or the templates screens do.
- Moving any other Settings tab.

## Done when

- MAIL-16 passes as a unit test, seen failing first.
- The e2e flows that used the Email templates tab go through the Email tab and pass; screenshots
  of the tab in light and dark look right.
- The gate passes.
