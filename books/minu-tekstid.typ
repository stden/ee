// Книга 3 из 3: тексты из content/dialogues/*.txt, без правок.
#import "common.typ": book, muted

#show: book.with(title: "Minu tekstid", subtitle: "Тексты из диалогов на эстонском")

// Иллюстрация к рассказу: дом с красной трубой, дерево, дорожка. Нарисована заново, не скопирована.
#let house-picture = align(center, box(width: 50mm, height: 50mm)[
  #place(top + left, rect(width: 50mm, height: 50mm, fill: rgb("#ffe600")))
  #place(top + left, dx: 3mm, dy: 3mm, rect(width: 44mm, height: 44mm, fill: rgb("#8fd3ff")))
  #place(top + left, dx: 3mm, dy: 33mm, rect(width: 44mm, height: 14mm, fill: rgb("#3ddc2e")))
  #place(top + left, dx: 0mm, dy: 8mm, circle(radius: 5mm, fill: rgb("#2e9b4e")))
  #place(top + left, dx: 4.5mm, dy: 17mm, rect(width: 1.5mm, height: 16mm, fill: rgb("#7a4a2b")))
  #place(top + left, dx: 10mm, dy: 6mm, polygon(fill: rgb("#9a9a9a"), (0mm, 12mm), (24mm, 12mm), (12mm, 0mm)))
  #place(top + left, dx: 12mm, dy: 18mm, rect(width: 20mm, height: 16mm, fill: rgb("#f4f4f4"), stroke: 0.6pt + rgb("#d00000")))
  #place(top + left, dx: 27mm, dy: 4mm, rect(width: 3mm, height: 9mm, fill: rgb("#d00000")))
  #place(top + left, dx: 15mm, dy: 21mm, rect(width: 4mm, height: 4mm, fill: rgb("#4a7bc8")))
  #place(top + left, dx: 25mm, dy: 21mm, rect(width: 4mm, height: 4mm, fill: rgb("#4a7bc8")))
  #place(top + left, dx: 20mm, dy: 26mm, rect(width: 4mm, height: 8mm, fill: rgb("#7a4a2b")))
  #place(top + left, dx: 18mm, dy: 33mm, polygon(fill: white, (3mm, 0mm), (7mm, 0mm), (13mm, 14mm), (-3mm, 14mm)))
])

#let texts = (
  (file: "dialogues/2026-10-29-visiting-friends.et.txt", ru: "Знакомство и приглашение в гости", date: "29.10.2026"),
  (file: "dialogues/2026-11-03-helping-each-other.txt", ru: "Помогать друг другу", date: "03.11.2026"),
  (file: "dialogues/2026-11-05-online-and-games.et.txt", ru: "Онлайн и игры", date: "05.11.2026"),
  (file: "texts/uhe-pere-lugu.et.txt", ru: "История одной семьи (Ühe pere lugu)", date: "", picture: house-picture),
)

#for t in texts {
  heading(level: 1)[#t.ru]
  text(size: 9pt, fill: muted)[#t.date]
  v(4pt)
  for paragraph in read("../content/" + t.file).split("\n\n") {
    if paragraph.trim() != "" {
      block(above: 8pt)[#for line in paragraph.split("\n") [#line #linebreak()]]
    }
  }
  if t.at("picture", default: none) != none {
    v(8pt)
    t.at("picture")
  }
}
