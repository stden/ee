// Книга 2 из 3: слова уровня B1 по темам, читаются из b1_vocabulary.json.
#import "common.typ": book, muted

#show: book.with(title: "Minu sõnad", subtitle: "Слова уровня B1 по темам, с переводами")

#let themes = json("../backend/eesti-trainer-backend/data/b1_vocabulary.json").themes
#show table: set text(size: 9.5pt)

#for theme in themes {
  heading(level: 1)[#theme.theme]
  text(fill: muted)[#theme.ru · #theme.en]
  v(4pt)
  let cells = ()
  for (i, w) in theme.words.enumerate() {
    cells += ([#(i + 1)], [#w.word], [#w.en], [#w.ru])
  }
  text(size: 9.5pt, table(
    columns: (9mm, 1fr, 1fr, 1fr),
    table.header([№], [Eesti], [English], [Русский]),
    ..cells,
  ))
}
