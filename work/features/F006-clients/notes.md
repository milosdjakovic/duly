# F006 notes

- 2026-12-07 grill round 1: the user said "proceed", so every recommendation stands.
  - **Screen: the Companies pattern (list of cards + one scrolling form, "Add client" in the top
    bar), plus a search box and a "Country · currency" line on each card.** Clients grow to dozens;
    names repeat across countries. Same pattern = nothing new to learn.
  - **"Billed from" only when there's a choice.** Hidden with one company (most users); with
    several, a new client is preselected with the default company and the choice is written to
    the file, so a later change of default doesn't silently move the client. A client file
    without `identity` keeps meaning "the default company" (option "Default company (…)").
  - **Invoice email: To always visible; Cc and Bcc behind "Add copy"** (shown when they have
    addresses). Addresses are typed and added with Enter or a comma.
  - **"Invoice settings for this client": one folded section, empty = my defaults, each field
    shows the default it falls back to.** In it: payment terms (days), own invoice numbers
    (`[numbering] scope = "client"` + prefix), the note printed on their invoices. Keys of later
    features (tax, language, date_format, via_external_system, `[pdf]`, `[email]`, blocks) stay
    in the file untouched (decision 0013) and get fields with those features.
  - **Delete moves `clients/<slug>.toml` to the vault's trash; refused while an invoice names the
    client.** Archive comes with invoices. Checking invoices now costs little (the company delete
    already scans them) and hand-made invoice files may exist.
- Ruling: client.md had `notes`, `blocks`, `exclude_blocks` after the `[email]` table (invalid as
  meant: they'd belong to `[email]`); moved above the first table — cost if wrong: none, doc only.
- Ruling: the defaults shown in the settings section (company currency, terms days) come from
  Rust (`client_options`): company terms, else vault terms. Display only; invoices (F009) resolve
  them for real — cost if wrong: a hint shows a wrong default.
- Ruling: Clients.svelte repeats Companies.svelte's leave guard and top bar (~60 lines) instead of
  sharing them; extract when services (F007) make it three — cost if wrong: a fix made in one copy.
- Ruling: the folded section is a native `<details>` (keyboard and screen readers for free), not a
  new `$lib/ui` component — cost if wrong: a later restyle touches one form.
- Ruling: "Company default (EUR)" is a sentinel item in the currency picker (`__default__` → ""),
  since an empty item value isn't safe in the vendor command list.
- Ruling: a new client's preselected company doesn't count as an unsaved edit (the snapshot moves
  with it), so Add → Back doesn't ask.
- 2026-12-07 review (fresh agent): no blockers, 2 should-fix, 5 nits; all fixed, tests first:
  should-fix: a hand-written duplicate tag or address crashed the list or form (Svelte keyed
  each) → keyed by position, duplicates dropped on save in Rust; an address typed without Enter
  was lost on ⌘S and didn't count as unsaved → TagInput exposes `pending`, the form counts it as
  dirty and Save blurs the field first.
  nits: days capped at 3650; hand-written `[terms]` kept when days weren't touched; delete also
  refused while schedules or services' `[[client_rates]]` name the client (any `client` key,
  files listed); "Default company (…)" always offered so a chosen company can be undone; CLIENT-06
  test checks the saved file has no company with one company.
- 2026-12-07 running-app check (dev driver, user: "test click navigate update all"): everything in
  the scenarios works on the real vault. Change from it: a card without its own currency showed only
  the country; cards now show the currency invoices will use (the billing company's when the client
  names none). Sample client "Example Technologies GmbH" left in the user's vault.
