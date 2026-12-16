# 0023 Invoice flow: Draft, then Send, then Sent
Status: Accepted
Date: 2026-12-08

**Context:** F009 shipped three steps the user had to learn: Draft, Issue (number given, file
moved) and Mark as sent. The user found "issued" meaningless and Mark as sent hard to find: from
their side an invoice is prepared, then sent. PDF (F010) and email (F011) come next and must fit.

**Options:**
- Keep Draft → Issue → Mark as sent, with better wording.
- Number every invoice when it's created: no draft stage. Deleting one leaves a hole in the series.
- Draft → Send → Sent: one action gives the number, makes the PDF and sends or records sending.

**Decision:** Draft → Send → Sent.
- **Draft:** no number, everything editable, deletable. Its PDF preview shows the number it would get.
- **Send** (one button) gives the number (asking where a new series starts, decision 0022), locks
  the invoice and marks it sent. With F011 it opens the email first: To/Cc from the client,
  subject and message from a template with placeholders, the PDF attached, a preview of both,
  and "Send email" or "I sent it myself" ("Prepare email" when there is no account, decision 0025).
- **Sent:** locked; its PDF is the main thing on its row. Payments (F012) add Mark as paid.
- **Export PDF** saves the PDF to a folder the user picks, for any invoice (F010).
- A numbered file not marked sent (`status = "issued"`, from earlier versions, imports or hand
  edits) shows as **Not sent**, with Send to finish it.

**Why:** two words the user already uses. The number still comes only at Send, so deleting drafts
never leaves gaps.

**Consequences:** "Issue" and "Mark as sent" leave the UI; the commands become one `send_invoice`.
`status = "issued"` stays a valid file value (vault format unchanged). The Send dialog grows with
F010 (PDF) and F011 (email preview, templates).
