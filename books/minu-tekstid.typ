// Книга 3 из 3: тексты из content/dialogues/*.txt, без правок.
#import "common.typ": book, muted

#show: book.with(title: "Minu tekstid", subtitle: "Тексты из диалогов на эстонском", cover-image: "assets/minu-tekstid-cover.webp")

#let texts = (
  (
    file: "dialogues/2026-10-29-visiting-friends.et.txt",
    ru: "Знакомство и приглашение в гости",
    date: "29.10.2026",
    picture: align(center, image("assets/visiting-friends.webp", width: 58mm)),
  ),
  (
    file: "texts/uhe-pere-lugu.et.txt",
    ru: "История одной семьи (Ühe pere lugu)",
    date: "",
    picture: align(center, image("assets/uhe-pere-lugu.webp", width: 58mm)),
  ),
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
