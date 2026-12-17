// The app's statement template: what a client still owes. Copy it to templates/pdf/statement.typ
// in your vault to change it. The statement comes as /data.json, every amount and date written
// out: from, to (as on the latest open invoice), logo, payment, date, rows, totals.
#let d = json("/data.json")

#let theme = (
  font: "Inter",
  size: (title: 22pt, body: 9.5pt, caption: 7.5pt),
  color: (text: rgb("#1a1a1a"), muted: rgb("#6b6b6b"), rule: rgb("#d9d9d9"), strong: rgb("#1a1a1a")),
)
#let caption(body) = text(theme.size.caption, weight: "semibold", tracking: 0.06em, fill: theme.color.muted, upper(body))
#let muted(body) = text(fill: theme.color.muted, body)

#set document(title: "Statement " + d.to.name)
#set text(font: theme.font, size: theme.size.body, fill: theme.color.text, lang: "en")
#set par(leading: 0.55em, spacing: 0.9em)
#set page(paper: d.paper, margin: (x: 18mm, top: 16mm, bottom: 18mm))

#let party(p) = [
  #text(weight: "semibold", p.name) \
  #for l in p.address [#l \ ]
  #for f in p.ids [#muted(f.label + ":") #f.value \ ]
]

#grid(
  columns: (1fr, auto),
  align: (left + top, right + top),
  text(theme.size.title, weight: "bold", tracking: 0.02em, "STATEMENT"),
  if d.logo != none { image(d.logo, height: 14mm) },
)
#v(2mm)
#muted[Open invoices on #d.date]
#v(8mm)
#grid(
  columns: (1fr, 1fr),
  gutter: 10mm,
  [#caption[From] #v(1mm) #party(d.from)],
  [#caption[To] #v(1mm) #party(d.to)],
)
#v(8mm)

#table(
  columns: (auto, auto, auto, 1fr, 1fr, auto),
  align: (left, left, left, right, right, right),
  stroke: (x, y) => if y == 0 { (bottom: 0.8pt + theme.color.strong) } else { (bottom: 0.5pt + theme.color.rule) },
  inset: (x: 0pt, y: 6pt),
  column-gutter: 10pt,
  table.header(
    caption[Invoice], caption[Issued], caption[Due], caption[Total], caption[Still owed], caption[Late],
  ),
  ..d.rows.map(r => (
    r.number, r.issue_date, r.due_date, r.total + " " + r.currency, r.owed + " " + r.currency,
    if r.late != none { r.late } else { muted[–] },
  )).flatten(),
)
#v(6mm)
#align(right, grid(
  columns: (auto, auto),
  column-gutter: 12pt,
  row-gutter: 6pt,
  align: (right, right),
  ..d.totals.map(t => (
    (caption[Owed in all], text(weight: "bold", t.owed + " " + t.currency)),
    if t.late != none { (muted[Of that, late], t.late + " " + t.currency) } else { () },
  )).flatten(),
))

#if d.payment.len() > 0 [
  #v(10mm)
  #caption[How to pay] \
  #v(1mm)
  #for f in d.payment [#muted(f.label + ":") #f.value \ ]
]
