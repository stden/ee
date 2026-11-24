// Сборка из корня: typst compile --root . books/omadussonad.typ omadussonad-ja-varvid.pdf
#let entries = csv("../content/vocabulary/omadussonad.csv", row-type: dictionary)
#let ink = rgb("#182a3c")
#let accent = rgb("#27596f")
#let rule = rgb("#d6e0e5")

#set document(title: "Omadussõnad ja värvid", author: "ee.hara.center")
#set page(paper: "a4", margin: (x: 14mm, y: 12mm))
#set text(font: "Verdana", size: 14pt, lang: "et", fill: ink)
#set par(leading: 0.4em)

#text(size: 28pt, weight: "bold")[Omadussõnad ja värvid] \
#text(fill: accent)[#text(lang: "en")[Adjectives and colours] · #text(lang: "ru")[Прилагательные и цвета]]
#v(4mm)

#table(
  columns: (1fr, 1fr, 1.13fr, 1.3fr),
  inset: (x: 7pt, y: 5pt),
  align: left + horizon,
  stroke: (top: none, right: none, bottom: 0.45pt + rule, left: none),
  fill: (x, y) => if y == 0 { accent } else if calc.odd(y) { rgb("#f2f6f8") },
  table.header(
    ..([AINSUS], [MITMUS], [EN], [RU]).map(label => text(fill: white, weight: "bold", label)),
  ),
  ..entries.map(row => (
    strong(row.sg),
    row.pl,
    text(lang: "en", row.en),
    text(lang: "ru", row.ru),
  )).flatten(),
)

#v(1fr)
#block(width: 100%, fill: rgb("#eaf2f5"), radius: 2mm, inset: (x: 3.5mm, y: 2.5mm), breakable: false)[
  *Mis värvi see on?* \
  #text(lang: "en")[What colour is it?] · #text(lang: "ru")[Какого это цвета?]
]
