# 0024 PDF: saved when sent, previewed as page images
Status: Accepted
Date: 2026-12-08

**Context:** F010 adds the PDF. The user wants to preview it and export it to a folder they pick.
The vault format already has an output path pattern (`defaults.pdf_output`, client `[pdf].output`).
Until email (F011) the user sends the file themselves, so they need it at Send.

**Options:**
- PDFs only on Export: nothing is kept; what was sent can drift from what a later render shows.
- Saved at Send to the output path, Export for extra copies anywhere.
- Preview in the web view's own PDF viewer: WebKit only, and not the same on Windows and Linux.
- Preview as page images rendered from the same Typst document in Rust.

**Decision:** sending saves the PDF to the output path (default inside the vault, or a synced
folder set in the pattern) and says where; Export writes a copy to a picked folder. A sent
invoice's saved PDF is rewritten only when asked. The preview is page images from the same
document. Until F011 the Send button reads "Save PDF and mark sent".

**Why:** the file that was sent is kept next to the record that made it, which is what an
accountant asks for, and the user's existing habit (a synced folder per year) is one pattern away.
Images look the same on every OS and need no viewer.

**Consequences:** sending can fail on a file write, so the PDF is written after the number is
given and before the invoice is marked sent; a failed write leaves it numbered and not sent
(Send tries again). Where it went is kept in the invoice's history (`pdf_saved`). Text in the preview can't be selected;
Export or "Show in Finder" gives the real file.
