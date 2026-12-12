// The app's default invoice template. Copy it to templates/pdf/default.typ in your vault to change
// it: the vault's file is used instead of this one. The invoice comes as /data.json with every
// amount and date already written out; docs/architecture/pdf.md lists the fields.
#let d = json("/data.json")
#let L = d.labels
#let ink = rgb("#1a1a1a")
#let muted = rgb("#6b6b6b")
#let rule = rgb("#d9d9d9")

#set document(title: d.labels.invoice + " " + d.number)
#set text(font: "Inter", size: 9.5pt, fill: ink, lang: "en")
#set par(leading: 0.55em, spacing: 0.9em)
#set page(
  paper: "a4",
  margin: (x: 18mm, top: 16mm, bottom: 18mm),
  background: if d.draft {
    rotate(-35deg, text(110pt, weight: "bold", fill: luma(236), L.draft))
  },
  footer: context {
    let blocks = d.blocks.at("footer", default: ())
    set text(7.5pt, fill: muted)
    grid(
      columns: (1fr, auto),
      gutter: 8pt,
      [#for b in blocks [#if b.text != none [#b.text] #for f in b.fields [#f.label: #f.value #h(6pt)] \ ]],
      if counter(page).final().first() > 1 [#counter(page).display("1 / 1", both: true)],
    )
  },
)

#let small(body) = text(7.5pt, weight: "semibold", fill: muted, tracking: 0.06em, body)

#let fields(list) = for f in list [
  #text(fill: muted)[#f.label:] #f.value \
]

#let blocks-at(place) = for b in d.blocks.at(place, default: ()) {
  block(above: 8pt)[
    #if b.heading != none [#text(weight: "semibold", b.heading) \ ]
    #if b.text != none [#b.text \ ]
    #fields(b.fields)
  ]
}

#let party(label, p, place) = [
  #small(label)
  #v(2pt)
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
    #text(22pt, weight: "bold", tracking: 0.02em, L.invoice)
  ],
  grid(
    columns: (auto, auto),
    column-gutter: 10pt,
    row-gutter: 5pt,
    align: (right, right),
    ..if d.number != "" { (text(fill: muted, L.number), text(weight: "semibold", d.number)) } else { () },
    text(fill: muted, L.issue_date), d.issue_date,
    ..if d.period != none { (text(fill: muted, L.period), d.period) } else if d.supply_date != none { (text(fill: muted, L.supply_date), d.supply_date) } else { () },
    ..if d.due_date != none { (text(fill: muted, L.due_date), d.due_date) } else { () },
    ..if d.at("corrects", default: none) != none { (text(fill: muted, L.corrects), d.corrects) } else { () },
  ),
)

#v(12mm)
#grid(
  columns: (1fr, 1fr),
  column-gutter: 12mm,
  party(L.from, d.from, "from"),
  party(L.to, d.to, "to"),
)

#v(8mm)
#blocks-at("before_lines")

// Lines: simple (description and amount) or detailed (quantity, unit, rate, tax, amount).
#let detailed = d.mode == "detailed"
#let head(body) = small(body)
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
  stroke: (x, y) => (bottom: if y == 0 { 0.8pt + ink } else { 0.5pt + rule }),
  inset: (x: 6pt, y: 7pt),
  table.header(
    repeat: true,
    head(L.description),
    ..if detailed {
      (align(right, head(L.quantity)), head(L.unit), align(right, head(L.rate)), align(right, head(L.tax)))
    } else { () },
    align(right, head(L.amount + " (" + d.currency + ")")),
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
    (text(fill: muted, L.subtotal), d.subtotal) + d.tax_summary.map(t => (text(fill: muted, t.label), t.tax)).flatten()
  } else { () },
  grid.hline(stroke: 0.8pt + ink),
  pad(top: 3pt, text(weight: "bold", L.total)), pad(top: 3pt, text(weight: "bold", d.total + " " + d.currency)),
)))

#blocks-at("after_lines")

#if d.tax_notes.len() > 0 or d.notes != none {
  v(6mm)
  set text(8.5pt)
  for n in d.tax_notes [#n \ ]
  if d.notes != none [#v(4pt) #d.notes]
}

#if d.payment.len() > 0 or d.blocks.at("payment", default: ()).len() > 0 {
  v(8mm)
  block(breakable: false)[
    #small(L.payment)
    #v(2pt)
    #fields(d.payment)
    #blocks-at("payment")
  ]
}
