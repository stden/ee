// Книга 1 из 3: учебник грамматики. Главы генерируются из grammar/*.md (см. build.sh).
#import "common.typ": book

#show: book.with(title: "Minu grammatika 1", subtitle: "Учебник эстонской грамматики")

#include "build/grammar/01-padezhi.typ"
#include "build/grammar/02-prilagatelnoe.typ"
#include "build/grammar/03-infinitivy.typ"
#include "build/grammar/04-olevik.typ"
#include "build/grammar/05-lihtminevik.typ"
#include "build/grammar/06-eitus-ja-kaskiv.typ"
