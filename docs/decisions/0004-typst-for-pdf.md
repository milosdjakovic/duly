# 0004 Typst for PDF rendering
Status: Accepted
Date: 2026-12-06

**Options:** Typst as a library; HTML printed to PDF by the webview; a low-level PDF crate.
**Decision:** Typst embedded in Rust.
**Why:** Same output on every OS, no browser or external tool, good typography and page breaks,
templates are text files users can edit, PDF/A support for future e-invoicing.
**Consequences:** Bundle fonts. Template authors write Typst. Keep the data interface (JSON) stable.
