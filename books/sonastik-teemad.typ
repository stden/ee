// Три смысловые ветви на каждой карте. Ссылки ведут к тому же значению слова.
#let groups = json("/tools/data/dictionary_mnemonics.json")
#let themes = json("/backend/eesti-trainer-backend/data/b1_vocabulary.json").themes
#let sans = "DejaVu Sans"
#let blue = rgb("#205875")

#let cue(e, size) = if "swatch" in e {
  circle(radius: size * 0.42, fill: rgb(e.swatch), stroke: 0.45pt + rgb("#8c9397"))
} else if "picture" in e {
  box(width: size, height: size)[
    #image(e.picture, width: size, height: size, fit: "contain", alt: "")
    #if "badge" in e {
      place(right + bottom, box(fill: white, radius: 2pt, inset: 0.6pt,
        text(font: sans, size: size * 0.24, fill: blue, e.badge)))
    }
  ]
}

#let branch-lines = block(width: 100%, height: 9mm, above: 0pt, below: 0pt, {
  let stroke = 1pt + blue
  place(top + left, line(start: (50%, 0pt), end: (50%, 3mm), stroke: stroke))
  place(top + left, line(start: (16%, 3mm), end: (84%, 3mm), stroke: stroke))
  for x in (16%, 50%, 84%) {
    place(top + left, line(start: (x, 3mm), end: (x, 9mm), stroke: stroke))
  }
})

#let term(index, e, color) = link(label("kirje-" + str(index)), block(
  width: 100%, height: 48mm, inset: (x: 3mm, y: 1.5mm), breakable: false,
  stroke: (left: 1pt + color, bottom: 0.35pt + rgb("#c8d5da")),
)[
  #cue(e, 16mm)
  #v(1mm)
  #text(size: 14pt, weight: "bold", e.word) \
  #text(lang: "en", size: 9pt, e.en) \
  #text(lang: "ru", size: 11pt, e.ru) \
  #text(lang: "tr", size: 9pt, e.tr)
])

#let theme-map(theme, entries) = {
  set align(center)
  set par(leading: 0.4em)
  let colors = (rgb("#205875"), rgb("#496652"), rgb("#85532e"))
  let map = groups.at(theme.theme)
  let branches = map.groups
  text(font: sans, size: 10pt, fill: blue)[B1 · Mõistekaart]
  v(3mm)
  block(width: 86%, inset: 4mm, fill: rgb("#eef4f6"), radius: 3pt)[
    #heading(level: 2, numbering: none)[#theme.theme]
    #v(1mm)
    #text(lang: "ru", size: 12pt, theme.ru)
  ]
  branch-lines
  grid(columns: (1fr,) * 3, gutter: 4mm, ..branches.enumerate().map(pair => {
    let (i, branch) = pair
    let color = colors.at(i)
    block(width: 100%, height: 18mm, inset: 2mm, fill: color, radius: 3pt)[
      #align(center + horizon)[
        #text(size: 14pt, weight: "bold", fill: white, branch.et) \
        #text(size: 10pt, lang: "ru", fill: white, branch.ru)
      ]
    ]
    for word in branch.words {
      let source = theme.words.find(w => w.word == word)
      let index = entries.position(e => e.word == word and e.en == source.en and e.ru == source.ru)
      v(2mm)
      term(index, entries.at(index), color)
    }
  }))
  v(3mm)
  block(width: 100%, inset: (x: 4mm, y: 2.5mm), fill: rgb("#eef4f6"))[
    #text(font: sans, size: 8pt, weight: "bold", fill: blue)[MEENUTA · ВСПОМНИТЕ СЛОВО] \
    #text(size: 13pt, map.recall.et) \
    #grid(columns: (1fr, auto), column-gutter: 3mm,
      align(left, text(lang: "ru", size: 10pt, map.recall.ru)),
      rotate(180deg, reflow: true, text(size: 9pt, fill: blue, map.recall.answer)),
    )
  ]
}
