// Книга 3 из 3: тексты из content/dialogues/*.txt, без правок.
#import "common.typ": book, muted

#show: book.with(title: "Minu tekstid", subtitle: "Тексты из диалогов на эстонском")

#let texts = (
  (file: "2026-10-29-visiting-friends.et.txt", ru: "Знакомство и приглашение в гости", date: "29.10.2026"),
  (file: "2026-11-03-helping-each-other.txt", ru: "Помогать друг другу", date: "03.11.2026"),
  (file: "2026-11-05-online-and-games.et.txt", ru: "Онлайн и игры", date: "05.11.2026"),
)

#for t in texts {
  heading(level: 1)[#t.ru]
  text(size: 9pt, fill: muted)[#t.date]
  v(4pt)
  for paragraph in read("../content/dialogues/" + t.file).split("\n\n") {
    if paragraph.trim() != "" {
      block(above: 8pt)[#for line in paragraph.split("\n") [#line #linebreak()]]
    }
  }
}
