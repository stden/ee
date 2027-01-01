// Сборка из корня: ./build-books.sh eesti-sonastik
#import "sonastik-teemad.typ": themes, theme-map, cue
#import "sonastik-seosed.typ": grammar-maps
#import "sonastik-liitsonad.typ": compound-map
#let entries = json("build/dictionary.json")
#let initials = entries.map(e => upper(e.word.first())).dedup()
#let initial-label(letter) = label("algus-" + str(letter.to-unicode()))
#let ink = rgb("#192b39")
#let blue = rgb("#205875")
#let rule = rgb("#c8d5da")
#let sans = "DejaVu Sans"

#set document(title: "Eesti keele sõnastik", author: "ee.hara.center")
#set text(font: "Libertinus Serif", size: 11pt, lang: "et", fill: ink, hyphenate: false)
#set par(leading: 0.45em)
#set page(
  paper: "a4",
  margin: (x: 16mm, top: 19mm, bottom: 16mm),
  header: context {
    let words = query(<entry>).filter(w => w.location().page() == here().page())
    set text(font: sans, size: 8pt, fill: blue)
    grid(columns: (auto, 1fr), [#link(<contents>)[Sisukord · Содержание]], align(right)[
      #if words.len() > 0 { words.first().value + "  –  " + words.last().value } else { [ee.hara.center] }
    ])
    v(2pt)
    line(length: 100%, stroke: 0.7pt + blue)
  },
  footer: context {
    set text(font: sans, size: 8pt, fill: blue)
    grid(columns: (1fr, auto), [Eesti keele sõnastik], counter(page).display())
  },
)

#show heading.where(level: 2): it => text(size: 23pt, weight: "bold", fill: ink, it.body)
#let pageref(dest) = context str(counter(page).at(dest).first())
#let jump(dest, et, ru) = link(dest, block(
  width: 100%, above: 0pt, below: 0pt, inset: (y: 2.4mm),
  stroke: (bottom: 0.4pt + rule),
)[
  #grid(columns: (1fr, auto), column-gutter: 2mm, [
    #text(size: 12pt, weight: "bold", et) \
    #text(lang: "ru", size: 10pt, ru)
  ], text(font: sans, size: 9pt, fill: blue, pageref(dest)))
])
#text(size: 32pt, weight: "bold")[Eesti keele sõnastik] <contents>
#v(2pt)
#text(font: sans, size: 10pt, fill: blue)[
  #entries.len() kirjet · Tõlked inglise, vene ja türgi keelde
]
#v(6mm)
#text(size: 20pt, weight: "bold")[Mõistekaardid] #h(1.5mm) #text(lang: "ru", fill: blue)[Карты понятий]
#v(1mm)
#text(lang: "ru")[Закройте подписи под рисунками и назовите слова по-эстонски. Затем вставьте пропущенное слово в предложение под схемой. Нажатие на карточку открывает словарную статью.]
#v(3mm)
#let contents-items = themes.enumerate().map(pair => {
  let (i, t) = pair
  jump(label("teema-" + str(i)), t.theme, t.ru)
})
#grid(columns: (1fr, 1fr), column-gutter: 8mm,
  stack(dir: ttb, ..contents-items.slice(0, 8)),
  stack(dir: ttb, ..contents-items.slice(8)),
)
#v(4mm)
#grid(columns: (1fr, 1fr), column-gutter: 8mm,
  jump(<seosed>, "Sõnade seosed", "Связи между словами"),
  jump(<liitsonad>, "Liitsõnad", "Как устроены сложные слова"),
)
#v(5mm)
#text(size: 20pt, weight: "bold")[Tähestikuline sõnastik]
#v(3mm)
#set par(justify: false)
#grid(columns: (1fr,) * 12, row-gutter: 3mm, ..initials.map(letter => {
  let dest = initial-label(letter)
  link(dest, align(center)[
    #text(font: sans, size: 11pt, weight: "bold", fill: blue, letter) \
    #text(size: 9pt, pageref(dest))
  ])
}))
#for (i, theme) in themes.enumerate() {
  pagebreak()
  [#metadata(theme.theme)#label("teema-" + str(i))]
  theme-map(theme, entries)
}
#pagebreak()
#metadata("seosed") <seosed>
#grammar-maps
#pagebreak()
#metadata("liitsonad") <liitsonad>
#compound-map
#pagebreak()
#heading(level: 2)[Tähestikuline sõnastik]
#v(2mm)

#let col-title(name) = text(font: sans, size: 8pt, weight: "bold", fill: blue, name)
#show heading.where(level: 1): it => text(size: 15pt, weight: "bold", fill: blue, it.body)
#let rows = ()
#for (i, e) in entries.enumerate() {
  let letter = upper(e.word.first())
  let starts = i == 0 or upper(entries.at(i - 1).word.first()) != letter
  rows.push(if starts {
    [#heading(level: 1, outlined: true, numbering: none)[#letter]#initial-label(letter)]
  })
  rows.push(cue(e, 8mm))
  rows.push([#metadata(e.word) <entry>#text(weight: "bold", e.word)#label("kirje-" + str(i))])
  rows.push(text(lang: "en", e.en))
  rows.push(text(lang: "ru", e.ru))
  rows.push(text(lang: "tr", e.tr))
}
#table(
  columns: (6mm, 10mm, 0.95fr, 1.08fr, 1.12fr, 1fr),
  align: left + horizon,
  inset: (x: 2.6pt, y: 2.5pt),
  stroke: (x, y) => (bottom: if y == 0 { 0.8pt + blue } else { 0.3pt + rule }),
  fill: (x, y) => if y == 0 { rgb("#edf3f5") },
  table.header([], [], col-title("Eesti"), col-title("English"), col-title("Русский"), col-title("Türkçe")),
  ..rows,
)
