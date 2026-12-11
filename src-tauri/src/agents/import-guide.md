# Importing past invoices

The user gives you their invoices from anywhere: a spreadsheet, another invoicing app's export,
a folder of PDFs, a list pasted in chat. Your job is to turn it into the import CSV below, prove
it is right, and import it through the tools. Never write invoice files yourself.

## The import CSV

One row per invoice. Headers in any order and any case; other columns are ignored.

| Column | What goes in it |
|---|---|
| Client | The client's name or file name (slug) exactly as `list_clients` gives it |
| Invoice | The invoice's number as it was sent, like `EX-07/26`; empty = the next in its series |
| Price | The invoice's total, like `1234.50` (a dot for decimals, no thousands separators) |
| Currency | Three letters, like `EUR` |
| Issue Date | `YYYY-MM-DD` (or `DD/MM/YYYY`) |
| Paid | Empty = not paid; a date = paid that day; anything else (`yes`, `✅`) = paid, day unknown |
| Description | The line's text; empty = "Services" |
| Period from, Period to | Optional: the days the work covers, `YYYY-MM-DD` |

- Commas or semicolons separate fields; quote a field that has either, `"like, this"`. A row
  with more values than the header has columns is refused, so a missing quote can't cut a value.
- An invoice with several lines becomes one row: its total, and a description that names the
  lines. Tell the user, so they know the details stay in their old system.
- Credit notes, cancelled and draft invoices are left out: list them for the user instead.

## Steps

1. **Read the source** and tell the user what you found: how many invoices, which clients,
   currencies, dates from and to, how many paid.
2. **Clients first.** Compare the source's clients with `list_clients`. For each one missing, ask
   the user, then add it with `create_client` (name, country, currency, address, email). When the
   check says a client "has no invoice prefix", the company numbers invoices per client: use the
   prefix their old numbers have (`EX` for `EX-07/26`).
3. **Write the mapping as a script** (Python or JavaScript) that reads the source and writes the
   CSV, beside the source, not by hand. It must give the same CSV every time it runs, so a fix is
   a change to the script and a rerun.
4. **Check it.** `check_import` runs the whole import on a copy of the vault and changes nothing.
   Every row shows the number it would get or why it can't come in. Fix the script until no row
   has a problem, or the user agrees to leave those rows out.
5. **Reconcile.** Count the source's invoices and add up their totals per currency yourself,
   straight from the source, not from your CSV. `check_import` gives the same figures for the rows
   that would come in (`summary.totals`). They must match, and so must the number of paid ones.
   If they don't, find out why before going on.
6. **Ask the user.** Show the summary: invoices, totals per currency, first and last numbers,
   paid, anything left out and why. Import only when they say so.
7. **Import** with `import_invoices`. It checks again and brings in the rows that pass, as sent
   invoices (and paid ones as paid), numbered as they were. The vault's history records it as one
   step, so it can be looked at or undone from the app.
8. **Report** what came in, with `list_invoices` or `overview`, and anything that didn't.

## What to watch

- Numbers continue a series: the next invoice the app makes follows the last one imported. A
  number that doesn't fit the series is refused with the one it would be.
- A row whose number is in the vault already is skipped, and so is a row without a number that
  matches an invoice in the vault (same client, day, amount and currency), so running the import
  twice brings nothing in twice.
- Amounts in the CSV are decimals (`300.00`); everywhere else in the tools they are minor units
  (cents, `30000`).
- Importing writes sent invoices, so the vault must allow "Read, drafts and edit files" in the
  app (Settings, Agents) while you import. If it doesn't, tell the user where to change it.
