// Схема для печатного словаря. Общая вторая часть разветвляется на примеры.
#let ink = rgb("#192b39")
#let blue = rgb("#205875")
#let line-color = rgb("#91aab5")
#let sans = "DejaVu Sans"

#let family(last, meaning, examples) = {
  let count = examples.len()
  let half-column = 50% / count
  let branch = 0.85pt + blue

  align(center, box(
    fill: rgb("#edf3f5"), radius: 4pt, inset: (x: 8mm, y: 2.6mm),
    [#text(font: sans, size: 15pt, weight: "bold", fill: blue, last) #h(2mm) #meaning],
  ))
  block(width: 100%, height: 7mm, above: 0pt, below: 0pt, {
    place(top + left, line(start: (50%, 0mm), end: (50%, 3mm), stroke: branch))
    place(top + left, line(start: (half-column, 3mm),
      end: (100% - half-column, 3mm), stroke: branch))
    for i in range(count) {
      let x = (2 * i + 1) * half-column
      place(top + left, line(start: (x, 3mm), end: (x, 7mm), stroke: branch))
    }
  })
  grid(
    columns: (1fr,) * count,
    ..examples.map(((first, first-meaning, gloss)) => align(center)[
      #text(font: sans, size: 10pt, fill: blue)[#first + #last] \
      #text(lang: "ru", size: 11pt, fill: blue)[#first-meaning + #meaning]
      #v(1.6mm)
      #text(size: 16pt, weight: "bold", first + last) \
      #text(lang: "ru", gloss)
    ]),
  )
}

#let compound-map = [
  #set text(font: "Libertinus Serif", size: 12pt, lang: "et", fill: ink, hyphenate: false)
  #set par(leading: 0.48em)
  #text(font: sans, size: 15pt, weight: "bold")[Liitsõnad]
  #h(2mm) #text(font: sans, size: 11pt, fill: blue, lang: "ru")[Сложные слова]

  #v(1mm)
  #text(lang: "ru")[Начните со второй части. Она подскажет, о чём идёт речь. Первая часть уточняет значение.]

  #v(8mm)
  #family("keel", [язык], (
    ("ema", "мать", "родной язык"),
    ("võõr", "чужой", "иностранный язык"),
    ("riigi", "государство", "государственный язык"),
  ))
  #v(10mm)
  #family("kaart", [карта], (
    ("kliendi", "клиент", "карта клиента"),
    ("parda", "борт", "посадочный талон"),
  ))
  #v(10mm)
  #family("töö", [работа], (
    ("kodu", "дом", "домашнее задание"),
    ("käsi", "рука", "рукоделие"),
    ("kontroll", "проверка", "контрольная работа"),
  ))

  #v(9mm)
  #block(width: 100%, stroke: (top: 0.65pt + line-color), inset: (top: 3mm))[
    #text(font: sans, size: 11pt, weight: "bold", lang: "ru")[Как меняется первая часть]
    #v(1mm)
    #text(lang: "ru")[У этих слов форма родительного падежа отличается от словарной. Именно её вы видите в первой части сложного слова.]
    #v(2mm)
    #grid(columns: (1fr, 1fr, 1fr), align: center,
      [*riik → riigi* \ государство],
      [*klient → kliendi* \ клиент],
      [*parras → parda* \ борт],
    )
  ]
]
