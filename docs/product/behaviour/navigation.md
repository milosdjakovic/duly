# Navigation behaviour: moving around the window

### NAV-01 Back and forward · auto
Given I opened Clients, then a client, then Services
When I click Back, or press ⌘[ (or the mouse's back button)
Then I am on that client again; Back once more shows the clients list, and Forward (⌘]) goes the
other way. A button is greyed out when there is nowhere to go. The last 50 places are kept until
the app closes.

### NAV-02 Holding Back or Forward lists the places · auto
Given I have been to a few places
When I hold the Back button (or right-click it)
Then a list shows the places behind me, nearest first, each with its section's icon, each once
and at most 10, never closer than the pane's gap to the window's edge; picking one goes straight
there, and letting go of the hold doesn't also go back

### NAV-03 Unsaved changes are asked about first · manual
Given a form with changes I haven't saved
When I go back or forward
Then the app asks first, as it does when I pick another section

### NAV-04 What a section is for · auto
Given a section with records, like Clients
When I hover or focus the round ? at the right end of the top bar
Then a short text below it says what the section is for; the button looks like the bar's other
buttons and never covers the pane's content, and the pane keeps the same padding on all four sides

### NAV-05 Finding anything with ⌘K · auto
Given clients, invoices and other records
When I press ⌘K (or click Search at the top of the window) and type part of a name
Then the matching records, sections, Settings tabs and actions are listed, best match first, each
with its section; Enter (or a click) opens the chosen one, and Back (⌘[) returns where I was

### NAV-06 Only actions, with > · auto
Given the palette is open
When I type > first
Then only actions are listed (New invoice, Import invoices, New client and the like, Back,
Forward, Collapse sidebar), each with its shortcut if it has one; New invoice makes a draft and
opens it

### NAV-07 Only records, with ⌘O · auto
Given clients with countries and tags
When I press ⌘O and type a country or a tag
Then only records are listed, and the clients with it are among them

### NAV-08 Nothing typed yet · auto
Given I have been to a few places
When I open the palette
Then the places I was at lately come first, newest first, each once and not the one I'm at;
then the sections and Settings tabs with their shortcuts; then the actions

### NAV-09 Unsaved changes are asked about first · auto
Given a form with changes I haven't saved
When I open something from the palette
Then the app asks first, as it does when I pick another section

### NAV-10 New things from the menu bar · auto
Given the app is open
When I pick File ▸ New ▸ Client (or Invoice with ⌘N, Service, Schedule, Company), or File ▸ Import Invoices
Then that section opens with a new form (or the import), as the palette's action of the same name does,
asking first about unsaved changes

### NAV-11 Back to a section's list · auto
Given a record is open (a client, an invoice, a new schedule)
When I click its section in the sidebar
Then its list shows, after asking about unsaved changes; forms have no back arrow of their own
(the top bar's Back goes back one step, which may be another section)

### NAV-12 Finding invoices by month, status or amount · auto
Given invoices in several months and states
When I type a month ("2026-02", "feb 2026", "february"), a year, a status ("unpaid", "overdue",
"paid", "draft", "cancelled") or an amount ("250", "250.00") in the palette, alone or with a name
Then the invoices it describes are listed ("acme unpaid march"); a credit note is found by
"credit" and the number it corrects

### NAV-13 Another vault starts the history afresh · auto
Given I moved between places in one vault
When another vault opens without the welcome screen (a backup restored from Settings → Export)
Then Back and Forward have nowhere to go: places in the old vault aren't offered in the new one

### NAV-14 Opening and closing is smooth · auto
Given the palette, or any dropdown (a Select, a menu, a popover)
When I close it (Esc, a click outside, a pick), quickly and again, or open it while it's closing
Then its list fades out once and is gone: no frame shows it again before it goes, and opened again
mid-close it shows fully; the palette's field and its list grow and shrink together, at
the same pace; the Search button turns into the field without a jump:
"Search" stays where it was while "(type > for commands)" fades in and the shortcut fades out,
the reverse when it closes; closed, the field is empty again, however it's opened next
The top bar's main button ("New invoice", "New client") morphs to the next section's label and
always settles to that label's own width, however quickly I switch sections

### NAV-15 Dropdowns line up with what opened them · auto
Given any dropdown: a Select, a ⋮ menu, a Placeholder list, a filter
When it opens
Then it starts at its trigger's left edge and is at least as wide as the trigger (wider when its
items need it), unless the window's edge pushes it in

### NAV-16 Back goes up the way I came down · auto
Given I went from Invoices to an invoice, to its PDF, to the invoice and to its PDF again
When I click Back twice
Then I am on the invoice, then on Invoices: coming back up to a place closes the loop under it,
so Back doesn't go round it again. Another section, or another Settings tab, is added as usual

### NAV-17 Long names in a menu are cut in the middle · auto
Given a place or a menu item with a long name ("EX-36/2026 EXAMPLE TECHNOLOGIES LTD")
When the menu shows it
Then the menu is no wider than 24rem, and the name keeps its start and its end, with the middle
faded out, never a "…"; the whole name shows on hover and is read out in full

### NAV-18 One space inside the pane · auto
Given any section
When it shows
Then the space above its first block (filters, a list, a section) is the same as the space
between its blocks, and the same as the pane's padding on every side (32 px, `--content-space`)

### NAV-19 Switching sections is instant · auto
Given a section I've seen before (Quotes among them), or one whose list was fetched ahead once the
vault opened (Invoices, Clients, Services, Schedules)
When I switch to it
Then it draws what it showed last on the next frame, at its full size: no blank pane, no spinner
and no jump; what changed since comes in underneath

### NAV-20 Dropdowns are glass · auto
Given any dropdown: a Select, a ⋮ menu, a popover (a Combobox, a filter, the placeholders), the
command palette's list
When it opens over the content
Then it's frosted glass: a little see-through, what's under it blurred, with the primary button's
edge and highlight, in light and dark; all of them alike (decision 0033)

### NAV-21 The palette drops over the content · auto
Given the top bar
When I open the palette (⌘K, or its Search button)
Then the rest of the bar stays as it is, and the palette moves down over the content, still centred
on the window, until its field is the content space (32 px) below the pane's top edge; it moves and
grows on a slight spring, and its field and results cast a wider, softer shadow; closing, it goes
back up into the bar

### NAV-22 The highlighted item in a dropdown stands out · auto
Given an open dropdown: a Select, a ⋮ menu, a Combobox, the command palette
When an item is highlighted, by the pointer or the arrow keys
Then its fill is clearly darker (light) or lighter (dark) than the glass around it, in both themes

### NAV-23 The sections, in their shortcuts' order · auto
Given the sidebar
When I press ⌘1 to ⌘8
Then they open Overview, Invoices, Quotes, Schedules, Clients, Services, Companies and Reports, in
that order; ⌘, opens Settings
