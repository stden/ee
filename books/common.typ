// Общий шаблон для трёх книг: A5, DejaVu Sans, обложка, оглавление, заголовки.

#let accent = rgb("#1f5fa8")
#let muted = rgb("#5b6470")
#let rule = rgb("#c9ced4")

#let book(title: none, subtitle: none, front: none, cover-image: none, margin: (x: 16mm, top: 18mm, bottom: 18mm), body) = {
  set document(title: title, author: "ee.hara.center")
  set page(
    paper: "a5",
    margin: margin,
    numbering: "1",
    footer: context align(center, text(size: 9pt, fill: muted, counter(page).display())),
  )
  set text(font: ("DejaVu Sans", "Noto Color Emoji"), size: 10.5pt, lang: "ru", fill: rgb("#1c2430"))
  set par(leading: 0.7em)
  set table(stroke: 0.5pt + rule, inset: 3pt)
  show table: set text(size: 8pt)

  show heading.where(level: 1): it => {
    pagebreak(weak: true)
    text(size: 19pt, weight: "bold", fill: accent, it.body)
    v(8pt)
  }
  show heading.where(level: 2): it => {
    v(8pt)
    text(size: 13pt, weight: "bold", fill: accent, it.body)
    v(2pt)
  }

  page(numbering: none, footer: none)[
    #v(1fr)
    #if cover-image != none [
      #align(center)[#image(cover-image, width: 80%)]
      #v(10pt)
      #align(center)[#text(size: 13pt, fill: muted)[#subtitle]]
    ] else [
      #text(size: 11pt, weight: "bold", fill: accent)[EESTI KEEL · ee.hara.center]
      #v(8pt)
      #text(size: 30pt, weight: "bold")[#title]
      #v(6pt)
      #text(size: 13pt, fill: muted)[#subtitle]
    ]
    #v(1fr)
  ]

  if front != none {
    front
    pagebreak(weak: true)
  }
  outline(title: [Содержание], depth: 1)
  body
}
