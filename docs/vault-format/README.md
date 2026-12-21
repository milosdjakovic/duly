# Vault format (v9)

Status: **v9** (#6: email accounts that sign in with Google or Microsoft). Read and written by `crates/core/src/vault/`;
samples: `fixtures/vaults/v9-sample/` (current), `v8-sample/`, `v7-sample/`, `v6-sample/`, `v5-sample/`, `v4-sample/`, `v3-sample/`, `v2-sample/` and `v1-sample/` (migrated in tests).
Record types beyond `vault.toml` are still drafts until their feature lands (F005+). Every change to
an implemented record needs a `format_version` bump, a migration and a new fixture vault.

## Layout
```
vault.toml                                   vault-wide settings
AGENTS.md, CLAUDE.md                         guide for AI agents; the app owns the marked section (F004)
identities/<slug>/identity.toml              + logo.(svg|png), signature.(png|svg)
clients/<slug>.toml
services.toml
tax.toml                                     tax codes: VAT category, rate, exemption note (v2)
schedules/<slug>.toml
blocks/<slug>.toml                           reusable invoice content: legal notes, payment text (v2, F031)
templates/pdf/<name>.typ
templates/pdf/labels/<language>.toml        a PDF's words in a language, or changes to a built-in one's (#10); Settings → Languages writes it (#17)
templates/email/<name>.md                    email templates; reminder-1.md and reminder-2.md for reminders (F016);
                                             <name>.<language>.md for clients in that language (#10)
drafts/<id>.toml                             invoices not issued yet: no number, follow the records
invoices/<identity-slug>/<year>/<number-slug>.toml   issued: numbered snapshots
quotes/<id>.toml                             quotes (v7, #7): draft or sent, the file stays where it is
payments/<year>/<file name>                  bank statements payments were recorded from, as the bank wrote them (#8)
output/…                                     PDFs saved when invoices are sent (pattern: defaults.pdf_output);
                                             a quote's in output/<identity>/quotes/<year>/
attachments/<invoice-number-slug>/…          optional files linked from invoices
.duly/                                       app-managed: trash/, locks, caches safe to delete
```

## General rules for every file
- TOML, UTF-8, `format_version = 9` at the top. A file without it is read as version 1.
- Any key Duly doesn't know stays attached to the record or list item it's in, and is written back
  with it, also when the item is renamed, moved or edited (decision 0013). Deleting an item in Duly
  deletes its unknown keys too. Comments are kept by the merge rules in `architecture/storage.md`.
- **Slugs** are file names: lowercase, `a-z0-9-`. Records reference each other by slug.
- **Money**: integer minor units plus an ISO 4217 currency on the record (`amount = 30000`, `currency = "EUR"`).
- **Dates**: ISO `YYYY-MM-DD`. Timestamps: RFC 3339 with offset.
- **Unknown keys are preserved** when the app rewrites a file.
- Every record may have `custom` fields and `tags` (see `custom-fields.md`).
- Optional means optional: a missing key falls back to the next layer (invoice → schedule → client → identity → vault).

## vault.toml
```toml
format_version = 9
name = "My invoices"
default_identity = "acme-studio"
date_format = "DD/MM/YYYY"          # default for placeholders; clients can override
language = "en"                     # of what clients receive: PDF words, emails, month names
number_format = "1,234.56"          # v8, how amounts print; none = the language's

[terms]                             # default due-date terms
type = "net"
days = 14

[defaults]
pdf_template = "default"
pdf_output = "{{vault}}/output/{{identity.slug}}/{{year}}/{{invoice.number_slug}}.pdf"

[issue_date]                        # default rule for generated invoices (see schedule.md)
rule = "generated_on"               # the period end goes into supply_date, not the issue date
offset_days = 0

[country_groups]                    # named country lists used by block rules (blocks.md)
eu = ["AT","BE","DE","FR","NL"]     # …

[[email_accounts]]                  # SMTP accounts invoices are emailed from (decision 0025)
id = "work-gmail"                   # companies' [sending].account and clients' [email].account name it
name = "Work Gmail"
email = "billing@example.com"       # the From address
from_name = "Acme Studio"           # optional; none = the sending company's name
host = "smtp.gmail.com"
port = 587
security = "starttls"               # starttls | tls | none (only for a server on this computer)
username = "billing@example.com"    # optional; none = email
bcc_self = true                     # optional: a copy of every invoice email to `email`
save_to_sent = true                 # optional, v6: append each email sent to the Sent folder (IMAP)
imap_host = "imap.gmail.com"        # optional, v6; none = `host` with smtp. changed to imap.
imap_port = 993                     # optional, v6; none = 993, always over TLS
sent_folder = "Sent"                # optional, v6; none = the folder the server marks as Sent, else "Sent"
# The password is never here: it's in the OS keychain (service "Duly SMTP", user <username>@<host>).

[[email_accounts]]                  # v9 (#6): signed in with Google or Microsoft, no password or server
id = "work"
name = "Work"
email = "billing@example.com"       # the From address: the account's, or an alias it may send as
provider = "google"                 # google | microsoft: sends through the Gmail API or Microsoft Graph
username = "me@example.com"         # optional; the address signed in as, none = email
client_id = "123.apps.googleusercontent.com"   # optional; the account's own OAuth client, none = Duly's
# No host, port, security or IMAP keys: the provider keeps what it sends in Sent. The sign-in is in
# the keychain (user <provider>:<address signed in as>), an own client's secret under
# client-secret:<client_id>; never here.
```

## Versions
- **v2** (F031): `blocks/`, `[country_groups]`, client `blocks` / `exclude_blocks`.
- **v1 → v2:** `note_groups` (name, countries, note; `[[…]]` or inline) became `[country_groups]` on read. When the
  app opens the vault, each note becomes an automatic block `blocks/<group>-note.toml` for its
  group, placed after the lines. A client with its own `notes` in that group gets the block in
  `exclude_blocks`, because in v1 its note replaced the group's. Then `note_groups` is removed.
  If that step fails (e.g. a client file it can't read), the vault still opens, the problem is
  listed, `note_groups` stays, and the step runs again next time. Other files are written as v2 the next time the app saves them.
- **v3** (F032, decision 0026): a company may have `tax_abroad`, an invoice `tax`. A v2 file
  reads unchanged; a hand-typed key that isn't text is kept as `<key>_v2`.
- **v4** (F043, decision 0029): a company's `[tax_threshold]` becomes the first of
  `[[tax_thresholds]]`, with `basis = "supplied"` so it counts what it did; a payment may have
  `received` and `received_currency`. A hand-typed key of the wrong shape is kept as `<key>_v3`.
- **v5** (#14): a company may have `paper` (`a4`, `us-letter`), and an issued invoice's snapshot
  records the `paper` it was issued on. A v4 file reads unchanged, on A4, as every PDF before v5
  was; a hand-typed company `paper` that isn't text is kept as `paper_v4`.
- **v6** (#13): an email account may have `save_to_sent`, `imap_host`, `imap_port` and
  `sent_folder`. A v5 account reads unchanged and saves no copies; a hand-typed one of these keys
  of another type is kept as `<key>_v5`. The copy uses the account's user name and keychain
  password.
- **v7** (#7): quotes, invoice files with `kind = "quote"` in `quotes/<id>.toml`, which may have
  `valid_until`; an invoice made from one names it in `quote`; a company's `[numbering]` may have
  `quote_pattern`. A v6 vault reads unchanged, with no quotes; a hand-typed one of these keys that
  isn't text is kept as `<key>_v6`.
- **v8** (#10): a client and vault.toml may have `number_format`, an example of how 1234.56 prints
  (`1.234,56`); a sent invoice's `[snapshot]` keeps the `language`, `date_format` and
  `number_format` it was issued in. A v7 vault reads unchanged, a v7 invoice printing in its
  client's language and formats of now; a hand-typed one of these keys that isn't text is kept as
  `<key>_v7`. Language rules: `product/behaviour/languages.md`.
- **v9** (#6): an email account may have `provider` (`google` or `microsoft`) and `client_id`, to
  sign in instead of a password (decision 2026-12-21-1456-sign-in-sending-send-only-provider-apis).
  A v8 vault reads unchanged; a hand-typed one of these keys that isn't text is kept as `<key>_v8`.
