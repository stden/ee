// Схемы для печатного словаря. Границы страницы задаёт основной документ.
#let ink = rgb("#192b39")
#let blue = rgb("#205875")
#let pale = rgb("#edf3f5")
#let rule = rgb("#c8d5da")
#let sans = "DejaVu Sans"

#let caption(body) = text(font: sans, size: 11pt, fill: blue, body)
#let term(body) = text(size: 14pt, weight: "bold", body)
#let section(et, ru) = block(width: 100%, above: 5mm, below: 2mm,
  stroke: (top: 0.6pt + rule), inset: (top: 2mm))[
  #text(font: sans, size: 12pt, weight: "bold", et) #h(2mm) #caption(ru)
]
#let picture(name, size) = image("../frontend/public/word-pictures/" + name + ".webp",
  width: size, height: size, fit: "contain", alt: "")

// Последовательно показываем вход, положение внутри и выход из одной комнаты.
#let room(phase) = box(width: 28mm, height: 13mm, {
  place(top + left, polygon(fill: pale, stroke: 1pt + blue,
    (8mm, 5mm), (14mm, 1mm), (20mm, 5mm), (20mm, 12mm), (8mm, 12mm)))
  if phase == "inside" {
    place(top + left, dx: 12.8mm, dy: 7mm, circle(radius: 1.3mm, fill: blue))
  } else {
    let end = if phase == "enter" { 13mm } else { 26mm }
    let start = if phase == "enter" { 1mm } else { 14mm }
    place(top + left, line(start: (start, 8.5mm), end: (end, 8.5mm), stroke: 1.4pt + blue))
    place(top + left, polygon(fill: blue,
      (end - 2.4mm, 6.8mm), (end + 0.5mm, 8.5mm), (end - 2.4mm, 10.2mm)))
  }
})

#let route(phase, question, house, school) = align(center)[
  #room(phase) \
  #caption(question) \
  #house \
  #school
]

// Одна верхняя точка расходится на две равные ветви.
#let fork = block(width: 100%, height: 6mm, above: 0pt, below: 0pt, {
  let stroke = 0.9pt + blue
  place(top + left, line(start: (50%, 0mm), end: (50%, 2.5mm), stroke: stroke))
  place(top + left, line(start: (25%, 2.5mm), end: (75%, 2.5mm), stroke: stroke))
  for x in (25%, 75%) {
    place(top + left, line(start: (x, 2.5mm), end: (x, 5.5mm), stroke: stroke))
  }
})

#let meaning(icon, title, phrase, gloss) = align(center)[
  #picture(icon, 16mm) \
  #term(title) \
  #phrase \
  #emph(gloss)
]

#let time(when, form, meaning) = align(center)[
  #caption(when) \
  #term(form) \
  #meaning
]

#let grammar-maps = [
  #set text(font: "Libertinus Serif", size: 12pt, lang: "et", fill: ink, hyphenate: false)
  #set par(leading: 0.42em)
  #text(font: sans, size: 15pt, weight: "bold")[Sõnade seosed] #h(2mm) #caption[Связи между словами]

  #section[Liikumine ja asukoht][Движение и место]
  #grid(columns: (1fr, 1fr, 1fr), align: center,
    route("enter", [Kuhu? · Куда?], [*majja* · в дом], [*kooli* · в школу]),
    route("inside", [Kus? · Где?], [*majas* · в доме], [*koolis* · в школе]),
    route("leave", [Kust? · Откуда?], [*majast* · из дома], [*koolist* · из школы]),
  )

  #section[Üks sõnakuju, kaks tähendust][Одна форма, два значения]
  #align(center, term[kurk])
  #fork
  #grid(columns: (1fr, 1fr),
    meaning("cucumber", [огурец], [Ma söön kurki.], [Я ем огурец.]),
    meaning("throat", [горло], [Mul on kurk valus.], [У меня болит горло.]),
  )

  #section[Tegusõna „õppima“][Глагол «учиться» во времени]
  #grid(columns: (1fr, auto, 1fr, auto, 1fr), align: center + horizon,
    time([eile · вчера], [ma õppisin], [я учился / училась]), caption[→],
    time([täna · сегодня], [ma õpin], [я учусь]), caption[→],
    time([homme · завтра], [ma õpin], [я буду учиться]),
  )

  #section[Liitsõnad][Как складываются слова]
  #align(center, term[töö · работа])
  #fork
  #grid(columns: (1fr, 1fr), align: center,
    [#caption[#sym.plus päev · день] \ #term[tööpäev] · рабочий день],
    [#caption[#sym.plus koht · место] \ #term[töökoht] · рабочее место],
  )

  #section[Koos või ilma?][С кем или без кого?]
  #align(center, term[sõber · друг])
  #fork
  #grid(columns: (1fr, 1fr), align: center,
    [#caption[kellega? · с кем?] \ koos *sõbraga* · с другом],
    [#caption[kelleta? · без кого?] \ ilma *sõbrata* · без друга],
  )

  #section[Üks, kaks, kolm][Как считать предметы]
  #grid(columns: (1fr, auto, 1fr, auto, 1fr), align: center + horizon,
    ..(1, 2, 3).map(n => [
      #for i in range(n) { box(picture("apple", 9mm)) }
      \
      #term(("üks õun", "kaks õuna", "kolm õuna").at(n - 1)) \
      #("одно яблоко", "два яблока", "три яблока").at(n - 1)
    ]).intersperse(caption[→]),
  )
]
