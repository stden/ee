// Книга 1 из 3: учебник грамматики. Главы генерируются из grammar/*.md (см. build.sh).
#import "common.typ": book

#show: book.with(
  title: "Minu grammatika 1",
  subtitle: "Учебник эстонской грамматики",
  cover-image: "assets/minu-grammatika-cover.webp",
)

#let chapter-icons = (
  ("book", "home", "door"),
  ("palette", "flower", "apple"),
  ("walk", "read", "write"),
  ("clock", "person", "speech"),
  ("calendar", "sun", "home"),
  ("hand", "speech", "cross"),
)

#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  text(size: 19pt, weight: "bold", fill: rgb("#1f5fa8"), it.body)
  let title = repr(it.body)
  for (i, icons) in chapter-icons.enumerate() {
    if title.contains("Глава " + str(i + 1) + ".") {
      v(4pt)
      align(center, stack(dir: ltr, spacing: 6mm,
        ..icons.map(name => image("/frontend/public/word-pictures/" + name + ".webp", width: 13mm, height: 13mm, fit: "contain", alt: ""))
      ))
      break
    }
  }
  v(8pt)
}

#include "build/grammar/01-padezhi.typ"
#include "build/grammar/02-prilagatelnoe.typ"
#include "build/grammar/03-infinitivy.typ"
#include "build/grammar/04-olevik.typ"
#include "build/grammar/05-lihtminevik.typ"
#include "build/grammar/06-eitus-ja-kaskiv.typ"
