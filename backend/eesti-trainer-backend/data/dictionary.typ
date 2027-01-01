#let dictionary = json("dictionary.json")
#let ink = rgb("#192b39")
#let blue = rgb("#205875")
#let rule = rgb("#c8d5da")
#let tint = rgb("#edf3f5")
#let sans = "DejaVu Sans"
#let title = "Eesti keele sõnastik"

#set document(title: title, author: "ee.hara.center")
#set text(font: ("Libertinus Serif", "DejaVu Serif"), size: 9pt, lang: "et", fill: ink)
#set page(
  paper: "a4",
  margin: (x: 16mm, top: 18mm, bottom: 16mm),
  header: [
    #set text(font: sans, size: 8pt, fill: blue)
    #grid(columns: (1fr, auto), title, "ee.hara.center")
    #v(2pt)
    #line(length: 100%, stroke: 0.7pt + blue)
  ],
  footer: context {
    set text(font: sans, size: 8pt, fill: blue)
    align(right, counter(page).display())
  },
)
#show heading.where(level: 1): set text(size: 21pt, fill: blue)
#show heading.where(level: 2): set text(size: 13pt, fill: blue)

#let col-title(value) = text(font: sans, weight: "bold", size: 7.5pt, fill: blue, value)
#let translations(row) = (row.translation, row.ru, row.tr)
#let translated-headers = ("English", "Русский", "Türkçe")
#let render-table(headers, widths, rows) = table(
  columns: widths,
  align: left + horizon,
  inset: (x: 3.5pt, y: 3pt),
  fill: (x, y) => if y == 0 { tint },
  stroke: (x, y) => (bottom: if y == 0 { 0.8pt + blue } else { 0.3pt + rule }),
  table.header(..headers.map(col-title)),
  ..rows.flatten().map(value => if value == "" { [—] } else { text(value) }),
)
#let words(rows) = render-table(
  ("Eesti", ..translated-headers),
  (1.18fr, 1fr, 1fr, 1fr),
  rows.map(row => (row.word, ..translations(row))),
)
#let plain(form) = form.replace("[", "").replace("]", "")

#block(below: 6pt, text(size: 34pt, weight: "bold", title))
#block(below: 12pt, text(font: sans, size: 11pt, fill: blue)[Tõlked inglise, vene ja türgi keelde])
#outline(title: [Sisukord], depth: 2)

#pagebreak()
= Sõnad ja väljendid
#words(dictionary.exercises)

#pagebreak()
= Värvid
#words(dictionary.colors)

#pagebreak()
= Tegusõnad
#render-table(
  ("MA", "DA", "N", "Tase", ..translated-headers),
  (1fr, 1fr, 1fr, 0.32fr, 1.04fr, 1.04fr, 1.04fr),
  dictionary.verbs.map(row => (row.ma, row.da, row.n, row.level, ..translations(row))),
)

#pagebreak()
= Ainsus ja mitmus
#for group in dictionary.gradation.map(row => row.grp).dedup() {
  heading(level: 2, group)
  render-table(
    ("Ainsus", "Mitmus", ..translated-headers),
    (0.95fr, 0.95fr, 1fr, 1fr, 1fr),
    dictionary.gradation.filter(row => row.grp == group)
      .map(row => (plain(row.sg), plain(row.pl), ..translations(row))),
  )
}

#pagebreak()
= B1 sõnavara
#for theme in dictionary.b1_themes {
  heading(level: 2, theme.theme)
  text(fill: blue, translations(theme).filter(value => value != "").join(" · "))
  words(dictionary.b1_words.filter(row => row.theme_id == theme.id))
}
