// Сборка из корня: typst compile --root . books/varvid-ja-mustrid.typ frontend/public/downloads/varvid-ja-mustrid.pdf
#let palette = csv("../DB/dictionary.csv", row-type: dictionary).filter(row => row.source_table == "colors")
#let patterns = (
  (kind: "stripes", et: "triibuline", ru: "полосатый", en: "striped", example: "triibuline särk"),
  (kind: "checks", et: "ruuduline", ru: "клетчатый", en: "checkered", example: "ruuduline sall"),
  (kind: "dots", et: "täpiline", ru: "в горошек", en: "polka-dot", example: "täpiline kleit"),
  (kind: "flowers", et: "lilleline", ru: "в цветочек", en: "floral", example: "lilleline seelik"),
)

#let ink = rgb("#182a3c")
#let muted = rgb("#4d5b66")
#let rule = rgb("#a8b1b7")
#let accent = rgb("#27596f")
#set document(title: "Värvid ja mustrid", author: "ee.hara.center")
#set page(paper: "a4", margin: (x: 15mm, y: 14mm))
#set text(font: "DejaVu Sans", lang: "et", size: 10pt, fill: ink)
#set par(leading: 0.55em)

#let position(x, y, shape) = place(top + left, dx: x, dy: y, shape)
#let tile(x, y, width, height, fill) = position(x, y, rect(
  width: width, height: height, fill: fill, stroke: none,
))
#let dot(x, y, radius, fill) = position(x - radius, y - radius, circle(radius: radius, fill: fill, stroke: none))

#let flower(x, y, petals, center) = {
  for (dx, dy) in ((0mm, -2.4mm), (2.3mm, -0.75mm), (1.45mm, 1.95mm), (-1.45mm, 1.95mm), (-2.3mm, -0.75mm)) {
    dot(x + dx, y + dy, 1.65mm, petals)
  }
  dot(x, y, 1mm, center)
}

#let pattern-swatch(kind) = {
  let height = 32mm
  let base = (
    stripes: rgb("#f6eddb"),
    checks: rgb("#e9d9b6"),
    dots: rgb("#e5edf0"),
    flowers: rgb("#f7edd4"),
  ).at(kind)
  block(width: 100%, height: height, fill: base, clip: true, below: 0pt, {
    if kind == "stripes" {
      for index in range(13) {
        tile(index * 7.5mm, 0mm, 4mm, height, rgb("#286581"))
        tile(index * 7.5mm + 4.6mm, 0mm, 0.6mm, height, rgb("#799caf"))
      }
    } else if kind == "checks" {
      for row in range(5) {
        for col in range(15) {
          let dark = calc.rem(row, 2) + calc.rem(col, 2)
          tile(col * 6.5mm, row * 6.5mm, 6.5mm, 6.5mm, (base, rgb("#7d9d83"), rgb("#355842")).at(dark))
        }
      }
    } else if kind == "dots" {
      for row in range(5) {
        for col in range(12) {
          dot(col * 8mm + calc.rem(row, 2) * 4mm, row * 8mm + 2mm, 1.65mm, rgb("#293d66"))
        }
      }
    } else {
      for row in range(4) {
        for col in range(9) {
          let x = col * 11.3mm + calc.rem(row, 2) * 5.65mm
          let y = row * 11mm + 3.5mm
          let petals = if calc.rem(row + col, 2) == 0 { rgb("#a83455") } else { rgb("#744e80") }
          flower(x, y, petals, rgb("#f1ae55"))
          dot(x + 5mm, y + 5mm, 0.9mm, rgb("#4b7750"))
        }
      }
    }
  })
}

#let color-card(row) = block(
  width: 100%, stroke: 0.55pt + rule, radius: 2mm, clip: true, breakable: false,
)[
  #block(width: 100%, height: 15mm, fill: rgb(row.swatch), stroke: (bottom: 0.55pt + rule), below: 0pt)
  #block(inset: (x: 2.7mm, y: 2mm))[
    #text(weight: "bold", size: 11.5pt, row.word) \
    #text(size: 8.5pt, fill: muted)[#row.ru · #row.en]
  ]
]

#let pattern-card(row) = block(
  width: 100%, stroke: 0.55pt + rule, radius: 2mm, clip: true, breakable: false,
)[
  #pattern-swatch(row.kind)
  #block(inset: (x: 3mm, y: 2mm))[
    #text(weight: "bold", size: 13pt, row.et) #h(2mm)
    #text(size: 9pt, fill: muted)[#row.ru · #row.en] \
    #text(size: 9pt, fill: accent, style: "italic", row.example)
  ]
]

#let section(et, ru) = block(below: 2.8mm)[
  #text(font: "Libertinus Serif", weight: "bold", size: 16pt, et)
  #h(2mm)#text(size: 9pt, fill: muted, ru)
]

#grid(columns: 1fr, row-gutter: 5mm,
  text(font: "Libertinus Serif", size: 39pt, weight: "bold")[Värvid ja mustrid],
  text(size: 11pt, fill: accent)[Цвета и узоры · Colours and patterns],
)
#v(3.5mm)
#line(length: 100%, stroke: 1pt + accent)
#v(2mm)

#section("Värvid", "Цвета")
#grid(columns: (1fr,) * 4, column-gutter: 3mm, row-gutter: 2.5mm, ..palette.map(color-card))

#v(5mm)
#section("Mustrid", "Узоры")
#grid(columns: (1fr, 1fr), column-gutter: 3.5mm, row-gutter: 3mm, ..patterns.map(pattern-card))

#v(1fr)
#line(length: 100%, stroke: 0.5pt + rule)
#align(right, text(size: 8pt, fill: muted, link("https://ee.hara.center/#varvid")[ee.hara.center]))
