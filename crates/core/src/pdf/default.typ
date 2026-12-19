// The app's default invoice template. Copy it to templates/pdf/default.typ in your vault to change
// it: the vault's file is used instead of this one. The invoice comes as /data.json with every
// amount and date already written out; docs/architecture/pdf.md lists the fields.
#let d = json("/data.json")
#let L = d.labels

// The look, in one place. Every style below is made from these values, so a different look
// (bigger text, another colour for headings) changes only this table.
#let theme = (
  font: "Inter",
  size: (title: 22pt, body: 9.5pt, note: 8.5pt, caption: 7.5pt),
  color: (
    text: rgb("#1a1a1a"),
    title: rgb("#1a1a1a"),
    caption: rgb("#6b6b6b"),
    muted: rgb("#6b6b6b"),
    rule: rgb("#d9d9d9"),
    strong-rule: rgb("#1a1a1a"),
    draft: luma(236),
  ),
  stroke: (rule: 0.5pt, strong: 0.8pt),
  space: (section: 8mm, cell: 6pt, row: 7pt, field: 5pt, caption: 7pt),
)

// The text styles: four of them, nothing else sets a size or a colour.
// title: the document's name. caption: every section's heading and the table's head. muted: a
// label before its value. Body text is the default.
#let title(body) = text(theme.size.title, weight: "bold", tracking: 0.02em, fill: theme.color.title, body)
#let caption(body) = text(
  theme.size.caption,
  weight: "semibold",
  tracking: 0.06em,
  fill: theme.color.caption,
  upper(body),
)
#let muted(body) = text(fill: theme.color.muted, body)
#let bold(body) = text(weight: "bold", body)

#set document(title: L.invoice + " " + d.number)
#set text(font: theme.font, size: theme.size.body, fill: theme.color.text, lang: d.at("language", default: "en"))
#set par(leading: 0.55em, spacing: 0.9em)
#set page(
  paper: d.paper,
  margin: (x: 18mm, top: 16mm, bottom: 18mm),
  background: if d.draft {
    rotate(-35deg, text(110pt, weight: "bold", fill: theme.color.draft, L.draft))
  },
  footer: context {
    let blocks = d.blocks.at("footer", default: ())
    set text(theme.size.caption, fill: theme.color.muted)
    grid(
      columns: (1fr, auto),
      gutter: 8pt,
      [#for b in blocks [#if b.text != none [#b.text] #for f in b.fields [#f.label: #f.value #h(6pt)] \ ]],
      if counter(page).final().first() > 1 [#counter(page).display("1 / 1", both: true)],
    )
  },
)

// A section: its caption, then what's in it.
#let section(heading, body) = {
  block(below: theme.space.caption, caption(heading))
  body
}

// Labeled values in two columns, the values lined up.
#let field-grid(list) = if list.len() > 0 {
  grid(
    columns: (auto, 1fr),
    column-gutter: 10pt,
    row-gutter: theme.space.field,
    ..list.map(f => (muted(f.label), f.value)).flatten(),
  )
}

// Labeled values on their own lines, "Label: value", where a column would be too narrow.
#let fields(list) = for f in list [
  #muted[#f.label:] #f.value \
]

#let blocks-at(place) = for b in d.blocks.at(place, default: ()) {
  block(above: 8pt)[
    #if b.heading != none [#text(weight: "semibold", b.heading) \ ]
    #if b.text != none [#b.text \ ]
    #fields(b.fields)
  ]
}

#let party(label, p, place) = section(label)[
  #text(weight: "semibold", p.name) \
  #for line in p.address [#line \ ]
  #fields(p.ids)
  #if p.email != none [#p.email \ ]
  #blocks-at(place)
]

// Header: logo and title on the left, number and dates on the right.
#grid(
  columns: (1fr, auto),
  align: (left + top, right + top),
  [
    #if d.logo != none { image(d.logo, height: 14mm) ; v(6pt) }
    #title(L.invoice)
  ],
  grid(
    columns: (auto, auto),
    column-gutter: 10pt,
    row-gutter: theme.space.field,
    align: (right, right),
    ..if d.number != "" { (muted(L.number), text(weight: "semibold", d.number)) } else { () },
    muted(L.issue_date), d.issue_date,
    ..if d.period != none { (muted(L.period), d.period) } else if d.supply_date != none { (muted(L.supply_date), d.supply_date) } else { () },
    ..if d.due_date != none { (muted(L.due_date), d.due_date) } else { () },
    ..if d.at("corrects", default: none) != none { (muted(L.corrects), d.corrects) } else { () },
  ),
)

#v(12mm)
#grid(
  columns: (1fr, 1fr),
  column-gutter: 12mm,
  party(L.from, d.from, "from"),
  party(L.to, d.to, "to"),
)

#v(theme.space.section)
#blocks-at("before_lines")

// Lines: simple (description and amount) or detailed (quantity, unit, rate, tax, amount). The
// first and last columns sit on the page's edges, like every other section; rules run between
// lines, and the total's rule closes the table (no second line under the last one).
#let detailed = d.mode == "detailed"
#let columns = if detailed { 6 } else { 2 }
#let cells = if detailed {
  d.lines.map(l => (
    [#l.description],
    align(right, l.quantity),
    [#l.unit],
    align(right, l.rate),
    align(right, l.tax),
    align(right, l.amount),
  )).flatten()
} else {
  d.lines.map(l => ([#l.description], align(right, l.amount))).flatten()
}
#table(
  columns: if detailed { (1fr, auto, auto, auto, auto, auto) } else { (1fr, auto) },
  stroke: (x, y) => (
    bottom: if y == 0 { theme.stroke.strong + theme.color.strong-rule } else if y < d.lines.len() { theme.stroke.rule + theme.color.rule } else { none },
  ),
  inset: (x, y) => (
    left: if x == 0 { 0pt } else { theme.space.cell },
    right: if x == columns - 1 { 0pt } else { theme.space.cell },
    y: theme.space.row,
  ),
  table.header(
    repeat: true,
    caption(L.description),
    ..if detailed {
      (align(right, caption(L.quantity)), caption(L.unit), align(right, caption(L.rate)), align(right, caption(L.tax)))
    } else { () },
    align(right, caption(L.amount + " (" + d.currency + ")")),
  ),
  ..cells.map(c => if c == none { [] } else { c }),
)

// Totals, right aligned under the amounts.
#v(4pt)
#align(right, block(width: 62%, grid(
  columns: (1fr, auto),
  row-gutter: 7pt,
  column-gutter: 10pt,
  align: (left, right),
  ..if detailed or d.tax_summary.len() > 1 {
    (muted(L.subtotal), d.subtotal) + d.tax_summary.map(t => (muted(t.label), t.tax)).flatten()
  } else { () },
  grid.hline(stroke: theme.stroke.strong + theme.color.strong-rule),
  pad(top: 3pt, bold(L.total)), pad(top: 3pt, bold(d.total + " " + d.currency)),
)))

#blocks-at("after_lines")

#if d.tax_notes.len() > 0 or d.notes != none {
  v(6mm)
  set text(theme.size.note)
  for n in d.tax_notes [#n \ ]
  if d.notes != none [#v(4pt) #d.notes]
}

// Payment details: the account, then what to quote with the payment so it can be matched.
#if d.payment.len() > 0 or d.blocks.at("payment", default: ()).len() > 0 {
  v(theme.space.section)
  let reference = if d.payment.len() > 0 and d.number != "" {
    ((label: L.at("reference", default: "Reference"), value: d.number),)
  } else { () }
  block(breakable: false, section(L.payment)[
    #field-grid(d.payment + reference)
    #blocks-at("payment")
  ])
}
