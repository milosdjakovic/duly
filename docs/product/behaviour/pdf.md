# PDF behaviour

### PDF-01 An invoice prints as I see it in the editor · auto
Given an invoice with two lines, a tax note and a bank account
When I open its PDF
Then it shows the same number, dates, parties, amounts, total and payment details as the editor

### PDF-02 A draft's PDF shows the number it would get · auto
Given a draft for a client whose series is at AS-38/2026
When I open its PDF
Then it reads AS-39/2026, and nothing is numbered until I send it

### PDF-03 Simple or detailed · auto
Given a client whose invoices are simple
When I open an invoice's PDF
Then each line shows its description and amount; switched to detailed, it also shows quantity,
unit, rate and tax, and a tax summary; a long invoice continues on the next page under the same header

### PDF-04 My own template wins · auto
Given a file `templates/pdf/default.typ` in my vault
When I open an invoice's PDF
Then it uses my file; if my file has a mistake, I see the error and no PDF, not the built-in look

### PDF-05 Sending saves the PDF where my invoices go · auto
Given the PDF path "{{vault}}/output/{{identity.slug}}/{{year}}/{{invoice.number_slug}}.pdf"
When I send AS-39/2026
Then its PDF is saved in output/acme-studio/2026/ and the app says where; if it can't be saved,
the invoice keeps its number but isn't marked sent, I'm told why, and Send tries again

### PDF-06 Export a copy to any folder · auto
Given a sent invoice
When I export its PDF and pick a folder
Then the file is written there under its number, the folder is offered again next time, and a
file already there is replaced only if I say so

### PDF-07 A sent invoice's PDF doesn't change behind my back · auto
Given a sent invoice whose company has since changed its address
When I open its PDF
Then it shows the address and layout it was sent with, and its export is the file that was sent

### PDF-08 A path can't escape its folder · auto
Given a client named "../../Evil"
When its invoice's PDF is saved
Then the file lands inside the output folder, with the name made safe

### PDF-09 A draft's export says it's a draft · auto
Given a draft
When I export its PDF
Then the file is marked "Draft" across each page and named after the client, not the number

### PDF-10 A logo that can't be read doesn't stop the PDF · auto
Given my company's logo file is missing, or isn't an image
When I open an invoice's PDF or send it
Then the PDF is made without the logo; a logo that reads prints top left

### PDF-11 The invoice reads as one clean page · auto
Given an invoice with lines, a total and a bank account
When I open its PDF
Then every section's heading (From, To, the table's head, Payment details) is in one style and
starts at the page's left edge; the payment details are as big as the lines, their values lined
up, with the invoice number as the reference to quote; one rule, not two, sits above the total

### PDF-12 The PDF opens on its own, in the whole pane · auto
Given an invoice
When I open its PDF (its PDF button, or a sent invoice's row)
Then its pages fill the pane, big, with no dialog or form around them; the top bar has Export
PDF; Back closes it, to the invoice with my unsaved edits still there, or to the list it came
from; Forward opens it again

### PDF-13 The PDF fits the pane, and zooms · auto
Given an invoice's PDF, on its own in the pane
When it opens
Then its pages are as wide as the pane inside its padding (100%); the PDF's title bar shows the zoom
level and a group of Zoom out, Fit to width and Zoom in (PDF-16); a pinch on the trackpad zooms too, around the
pointer; the zoom stays between 50% and 300%

### PDF-14 The PDF is made once, and says so while it is made · auto
Given an invoice
When I open its PDF
Then "Generating PDF" and a spinner show in the middle of the pane while it is made (at once,
PDF-17); opening the same invoice's PDF again soon after (its details and back) shows the
same pages at once; a change to the invoice, or to anything in the vault, makes it again

### PDF-15 No button repeats Back · auto
Given an invoice's PDF opened from the invoice
Then its top bar has no Details button: Back is the invoice
Given a sent invoice's PDF opened from its row
When I press Details
Then the invoice has no PDF button: Back is its PDF

### PDF-16 The PDF's title and zoom stay at the top · auto
Given an invoice's PDF, on its own in the pane
When it opens
Then nothing stands in for it while the invoice is read (no "PDF of this draft" first), only
"Generating PDF"; then its title, with the zoom level and the zoom buttons on its right, stays at
the top of the pane as the pages scroll under it; Details and Export PDF stay in the top bar

### PDF-17 The spinner shows at once, and the pages have room · auto
Given an invoice
When I open its PDF
Then "Generating PDF" shows at once, fading in, and the same spinner stays while the invoice is read
and its pages are made, never starting over; the pages have room above them for their edge and
shadow, and the last one ends the pane's padding above the pane's bottom

### PDF-18 The pages are paper · auto
Given an invoice's PDF
When its pages show, on their own or in the send dialog
Then each page has square corners, as paper has, with its edge and shadow

### PDF-19 The PDF is on the company's paper · auto
Given a company set to US Letter, and another left at A4
When I open an invoice's PDF from each, in the preview or the exported file
Then the first is 8.5 × 11 in and the second is A4, with the same layout on both, and a long
invoice runs onto a second page with its total and payment details whole

### PDF-20 A sent invoice keeps its paper · auto
Given a sent invoice from a company on A4
When the company changes to US Letter and I open the sent invoice's PDF
Then it is still A4, and a new draft from that company is US Letter
