// Книга 2 из 3: слова уровня B1 по темам, читаются из b1_vocabulary.json.
#import "common.typ": book, muted
#import "kusitlus.typ": kusitlus
#import "word-picture.typ": cue
#let illustrations = json("build/minu-sonad.json")
#let selected = json("/tools/data/minu-sonad-illustrations.json")
#let worksheet-pictures = illustrations.worksheets + selected.adjectives

#let picture-cell(picture, size, vertical-inset: 1pt) = table.cell(
  breakable: false,
  align: center + horizon,
  inset: (x: 0pt, y: vertical-inset),
  cue(picture, size),
)

#let vocab(rows, pictures, size: 7mm, widths: (1.2fr, 1fr, 1fr)) = {
  assert(rows.len() == pictures.len(), message: "Число иллюстраций не совпадает с числом строк")
  set table.cell(breakable: false)
  table(
    columns: (size + 2mm, ..widths),
    align: left + horizon,
    inset: (x: 3pt, y: 2.5pt),
    fill: (x, y) => if y == 0 { rgb("#eef2f6") },
    table.header([Pilt], [Eesti], [English], [Русский]),
    ..rows.zip(pictures).map(((row, picture)) => {
      let (et, en, ru) = row
      (picture-cell(picture, size), text(lang: "et", et), text(lang: "en", en), text(lang: "ru", hyphenate: true, ru))
    }).flatten(),
  )
}

#let front-vocab(rows, size: 7mm) = vocab(rows, rows.map(row => selected.front.at(row.first())), size: size)

// Страницы из тетради за обложкой. Переводы, которых не было в тетради, добавлены по смыслу.
#let useful = (
  ("Tere!", "Hi!", "Привет!"),
  ("Tere hommikust!", "Good morning!", "Доброе утро!"),
  ("Tere päevast!", "Good day!", "Добрый день!"),
  ("Tere õhtust!", "Good evening!", "Добрый вечер!"),
  ("Head aega! Nägemiseni! (Nägemist!)", "Bye! See you! Goodbye!", "Пока! До свидания! До встречи!"),
  ("Kõike head! Homseni! Head päeva!", "All the best! See you tomorrow! Have a nice day!", "Всего доброго! До завтра! Хорошего дня!"),
  ("Head ööd!", "Good night!", "Спокойной ночи!"),
  ("Ja(h)", "Yes", "Да"),
  ("Ei", "No", "Нет"),
  ("minu", "my", "мой / моя / моё / мои"),
  ("Olgu!", "OK!", "Ладно!"),
  ("Hea küll!", "Fine! All right!", "Хорошо, ладно!"),
  ("Palun!", "Please! You're welcome!", "Пожалуйста!"),
  ("Aitäh! Tänan!", "Thank you! Thanks!", "Спасибо!"),
  ("Vabandust! – Pole viga!", "Sorry! – No problem!", "Извините! – Ничего страшного!"),
  ("Palun vabandust!", "I'm sorry! Excuse me!", "Простите! Извините!"),
  ("Head isu! Jätku leiba!", "Enjoy your meal! Bread never ends!", "Приятного аппетита! Пусть хлеба не убывает!"),
  ("Kuidas läheb?", "How are you?", "Как дела?"),
  ("Hästi!", "Good! Fine!", "Хорошо!"),
  ("Pole viga.", "Not bad.", "Неплохо."),
  ("Kuidas, palun?", "Pardon? What, please?", "Простите? Как?"),
  ("Kuidas on eesti keeles „…“?", "How do you say „…“ in Estonian?", "Как это по-эстонски „…“?"),
  ("Mis see on – „…“?", "What is „…“?", "Что это такое „…“?"),
  ("Tere tulemast!", "Welcome!", "Добро пожаловать!"),
  ("Ma ei saa aru.", "I don't understand.", "Я не понимаю."),
  ("Ma saan aru.", "I understand.", "Я понимаю."),
  ("Ma palun üks …", "I'll ask for one …", "Я попрошу один (одну) …"),
  ("Must / piimaga kohv ja kook / pirukas / sai.", "Black / with milk coffee and a cake / pie / bun.", "Чёрный / с молоком кофе и торт / пирог / булочка."),
  ("Palun üks vesi gaasiga / ilma gaasita!", "One water with gas / without gas, please!", "Одну воду с газом / без газа, пожалуйста!"),
  ("Kas see koht on vaba?", "Is this seat free?", "Это место свободно?"),
  ("Kas teil on …?", "Do you have …?", "У вас есть …?"),
  ("Kuidas maitses? – Hästi.", "How was it? – Good.", "Как было? – Хорошо."),
  ("Kui palju see maksab? Mis see maksab?", "How much does it cost?", "Сколько это стоит?"),
  ("Palun arve(t)!", "The bill, please!", "Счёт, пожалуйста!"),
  ("Kas koos või eraldi?", "Together or separately?", "Вместе или отдельно?"),
  ("Ma maksan kaardiga.", "I'll pay by card.", "Я плачу картой."),
  ("Kas te soovite tšekki? Jah, palun / Ei, aitäh.", "Would you like a receipt? Yes, please / No, thanks.", "Вам нужен чек? Да, пожалуйста / Нет, спасибо."),
  ("Palun, kus on WC / tualett?", "Excuse me, where is the toilet?", "Простите, где туалет?"),
  ("Mul on hea meel.", "I'm glad.", "Я рад(а). Мне приятно."),
  ("Lahti (avatud)", "Open (opened)", "Открыт(о)"),
  ("Kinni (suletud)", "Closed (closed)", "Закрыт(о)"),
  ("Täis", "Full", "Полный, полон"),
  ("Tühi (tühjad)", "Empty", "Пустой, пуст"),
  ("Tellin", "I order", "Я заказываю"),
  ("Kaks kohvi ühe hinnaga", "Two coffees for one price", "Два кофе по цене одного"),
  ("Tule meile", "Come to us", "Приходи к нам"),
  ("Kõht", "Stomach, belly", "Живот"),
  ("Kõht tühi / Mul on kõht tühi.", "I’m hungry.", "Я голоден / голодна."),
  ("Kõht täis / Mul on kõht täis.", "I’m full.", "Я сыт / сыта."),
  ("Armastan", "I love", "Я люблю"),
  ("Kardan", "I’m afraid", "Я боюсь"),
  ("Silm (silma)", "Eye", "Глаз"),
  ("Kõrv", "Ear", "Ухо"),
  ("Ma vaatan", "I watch / I look", "Я смотрю"),
  ("Silma ma vaatan", "I look into the eye", "Я смотрю в глаз"),
  ("Kuulan", "I listen", "Я слушаю"),
  ("Kuulen", "I hear", "Я слышу"),
)

#let questions = (
  ("Kas?", "Question particle (yes/no)", "Ли? (вопросительная частица)"),
  ("Kes?", "Who?", "Кто?"),
  ("Mis?", "What?", "Что?"),
  ("Mis värvi see on?", "What colour is it?", "Какого это цвета?"),
  ("Kus?", "Where?", "Где?"),
  ("Millal?", "When?", "Когда?"),
  ("Kuidas?", "How?", "Как?"),
  ("Miks?", "Why?", "Почему?"),
  ("Kuhu?", "Where to?", "Куда?"),
  ("Kust?", "From where?", "Откуда?"),
  ("Kelle?", "Whose? Whom?", "Чей? Кого?"),
  ("Kellel on?", "Who has?", "У кого есть?"),
  ("Kellele?", "To whom?", "Кому?"),
  ("Kellelt?", "From whom?", "От кого?"),
  ("Mitu?", "How many?", "Сколько?"),
  ("Kui palju?", "How much?", "Сколько?"),
  ("Keda? / Mida?", "Whom? / What?", "Кого? / Что?"),
  ("Missugune? / Milline?", "Which? What kind?", "Какой? Какого вида?"),
  ("Kellest? / Millest?", "About whom? / About what?", "О ком? / О чём?"),
  ("Kellena?", "As whom? As what?", "Кем? (в качестве кого)"),
  ("Kelleks?", "To become whom?", "Кем стать?"),
  ("Kellega?", "With whom?", "С кем?"),
)

#let examples = (
  ("Kas sa oled programmeerija?", "Are you a programmer?", "Ты программист?"),
  ("Kes sa oled?", "Who are you?", "Кто ты?"),
  ("Kus sa elad?", "Where do you live?", "Где ты живёшь?"),
  ("Kuidas sul läheb?", "How are you?", "Как у тебя дела?"),
  ("Miks sa jood nii palju kohvi?", "Why do you drink so much coffee?", "Почему ты пьёшь столько кофе?"),
  ("Kuhu sa lähed?", "Where are you going?", "Куда ты идёшь?"),
  ("Kust sa tuled?", "Where are you coming from?", "Откуда ты?"),
  ("Kellena sa töötad?", "As what do you work?", "Кем ты работаешь?"),
  ("Kus ma olen? Kus sa oled? Kus ta on?", "Where am I? Where are you? Where is he / she?", "Где я? Где ты? Где он / она?"),
)

#let country-row(code, et, en, ..labels) = (
  picture-cell((flag: code), 5.8mm, vertical-inset: 0.2pt),
  [#et #text(size: 8pt, fill: muted)[· #en]],
  ..labels.pos(),
)

#let countries = {
  set table.cell(breakable: false)
  table(
    columns: (10mm, 1.4fr, 0.88fr, 1.05fr, 1.07fr),
    align: left + horizon,
    inset: (x: 2.5pt, y: 2pt),
    fill: (x, y) => if y == 0 { rgb("#eef2f6") },
    table.header([Pilt], [Maa · Country], [Keel (näited)], [Elanik], [Elanikud]),
    ..country-row("EE", "Eesti", "Estonia", [eesti], [eestlane], [eestlased]),
    ..country-row("LV", "Läti", "Latvia", [läti], [lätlane], [lätlased]),
    ..country-row("LT", "Leedu", "Lithuania", [leedu], [leedulane], [leedulased]),
    ..country-row("RU", "Venemaa", "Russia", [vene], [venelane], [venelased]),
    ..country-row("FR", "Prantsusmaa", "France", [prantsuse], [prantslane], [prantslased]),
    ..country-row("DE", "Saksamaa", "Germany", [saksa], [sakslane], [sakslased]),
    ..country-row("GB-ENG", "Inglismaa", "England", [inglise], [inglane], [inglased]),
    ..country-row("IT", "Itaalia", "Italy", [itaalia], [itaallane], [itaallased]),
    ..country-row("ES", "Hispaania", "Spain", [hispaania], [hispaanlane], [hispaanlased]),
    ..country-row("FI", "Soome", "Finland", [soome], [soomlane], [soomlased]),
    ..country-row("SE", "Rootsi", "Sweden", [rootsi], [rootslane], [rootslased]),
    ..country-row("CN", "Hiina", "China", [hiina], [hiinlane], [hiinlased]),
    ..country-row("US", "Ameerika Ühendriigid (USA)", "United States", [inglise], [ameeriklane], [ameeriklased]),
    ..country-row("BR", "Brasiilia", "Brazil", [portugali], [brasiillane], [brasiillased]),
    ..country-row("UA", "Ukraina", "Ukraine", [ukraina], [ukrainlane], [ukrainlased]),
    ..country-row("PL", "Poola", "Poland", [poola], [poolakas], [poolakad]),
    ..country-row("EG", "Egiptus", "Egypt", [araabia], [egiptlane], [egiptlased]),
    ..country-row("NG", "Nigeeria", "Nigeria", [inglise], [nigeerlane], [nigeerlased]),
    ..country-row("IN", "India", "India", [hindi, inglise], [indialane], [indialased]),
    ..country-row("LK", "Sri Lanka", "Sri Lanka", [singali, tamili], [srilankalane], [srilankalased]),
    ..country-row("BD", "Bangladesh", "Bangladesh", [bengali], [bangladeshlane], [bangladeshlased]),
    ..country-row("TR", "Türgi", "Turkey", [türgi], [türklane], [türklased]),
  )
}

#let ainsus-mitmus = csv("../content/vocabulary/ainsus-mitmus.csv").slice(1)
#let lesson-worksheets = (
  ("Anatoomia", "anatoomia.csv"),
  ("Transport", "transport.csv"),
  ("Loodus", "loodus.csv"),
)

#let ainsus-mitmus-sheet(words, answers: false, bilingual: false) = {
  let headings = if bilingual { ("AINSUS", "MITMUS", "EN", "RU") } else { ("AINSUS", "MITMUS", "TÄHENDUS") }
  let illustrated = words.len() > 0
  let picture-slot = if illustrated { (8.5mm,) } else { () }
  let row-blanks = ([],) * headings.len()
  let empty-rows = if answers { 0 } else { calc.max(0, 24 - words.len()) }
  let cells = words.map(row => {
    let terms = if answers { row.slice(0, headings.len()) } else { (row.first(), ..row-blanks.slice(1)) }
    (picture-cell(worksheet-pictures.at(row.first()), 5.8mm), ..terms)
  }).flatten()
  let blanks = ([],) * (headings.len() + picture-slot.len()) * empty-rows
  let text-columns = if bilingual { (1fr, 1fr, 1.08fr, 1.32fr) } else { (1fr, 1fr, 1fr) }
  let headers = headings.map(label => align(center, strong(label)))
  set table.cell(breakable: false)
  table(
    columns: picture-slot + text-columns,
    rows: if answers { (8mm, auto) } else { (8mm,) + (6.4mm,) * (words.len() + empty-rows) },
    align: left + horizon,
    inset: (x: 2mm, y: if answers { 1.4mm } else { 0pt }),
    stroke: 0.5pt + rgb("#83909d"),
    fill: (x, y) => if y == 0 { rgb("#eef2f6") },
    table.header(..if illustrated { (align(center, strong[Pilt]), ..headers) } else { headers }),
    ..cells,
    ..blanks,
  )
}

#let lesson-worksheet(title, words, bilingual: false) = {
  heading(level: 1)[#title · Ainsus ja mitmus]
  text(fill: muted)[Kirjuta mitmuse vorm ja sõna tähendus.]
  v(4pt)
  ainsus-mitmus-sheet(words)

  heading(level: 1)[#title · Vastused]
  ainsus-mitmus-sheet(words, answers: true, bilingual: bilingual)
}

#let front = [
  #show table: set text(size: 9pt)
  = Vajalik ja kasulik
  #text(fill: muted)[Useful things · Полезное]
  #v(4pt)
  #front-vocab(useful)

  = Küsisõnad
  #text(fill: muted)[Question words · Вопросительные слова]
  #v(4pt)
  #front-vocab(questions, size: 6mm)

  = Näited küsisõnadega
  #text(fill: muted)[Examples · Примеры]
  #v(4pt)
  #front-vocab(examples)

  = Maad, rahvad ja keeled
  #text(fill: muted)[Countries, peoples and languages · Страны, народы и языки]
  #v(4pt)
  #countries

  #text(size: 9pt, grid(
    columns: (10mm, 1fr),
    align: (center + horizon, left + horizon),
    row-gutter: 1pt,
    cue((icon: "people"), 4.8mm), [*rahvas → rahvad* — a people → peoples · народ → народы],
    cue((icon: "flag"), 4.8mm), [*rahvus → rahvused* — nationality → nationalities · национальность → национальности],
  ))

  = Ainsus ja mitmus
  #text(fill: muted)[Kirjuta mitmuse vorm ja sõna tähendus.]
  #v(4pt)
  #ainsus-mitmus-sheet(ainsus-mitmus)

  = Tühi tööleht
  #ainsus-mitmus-sheet(())

  = Ainsus ja mitmus · Vastused
  #ainsus-mitmus-sheet(ainsus-mitmus, answers: true)

  #for (title, filename) in lesson-worksheets {
    lesson-worksheet(title, csv("../content/vocabulary/" + filename).slice(1))
  }

  #let properties = csv("../content/vocabulary/omadussonad.csv").slice(1)
  #let first-colour = properties.position(row => row.first() == "roosa")
  #lesson-worksheet("Omadussõnad", properties.slice(0, first-colour), bilingual: true)
  #lesson-worksheet("Värvid", properties.slice(first-colour), bilingual: true)

  #kusitlus(pictures: true)
]

#show outline.entry: set text(size: 10pt)
#show: book.with(
  title: "Minu sõnad",
  subtitle: "Слова уровня B1 по темам, с переводами",
  front: front,
  cover-image: "assets/minu-sonad-cover.jpg",
  margin: (x: 10mm, top: 10mm, bottom: 10mm),
)

#let themes = json("../backend/eesti-trainer-backend/data/b1_vocabulary.json").themes
#show table: set text(size: 9.5pt)

#for theme in themes {
  heading(level: 1)[#theme.theme]
  text(fill: muted)[#theme.ru · #theme.en]
  v(4pt)
  let entries = theme.words.map(w => (w.word, w.en, w.ru))
  vocab(entries, illustrations.themes.at(theme.theme), size: 8mm, widths: (1fr, 1fr, 1fr))
}
