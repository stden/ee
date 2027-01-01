// Презентация для распечатки: как устроен тренажёр эстонского и почему он учит именно так.
// Сборка: typst compile estonian-trainer.typ estonian-trainer.pdf

#set document(title: "Как учить эстонский: схема тренажёра и принципы", author: "ee.hara.center")
#set page(
  paper: "a4",
  flipped: true,
  margin: (x: 22mm, top: 18mm, bottom: 18mm),
  footer: context {
    set text(size: 10pt, fill: rgb("#5b6470"))
    grid(
      columns: (1fr, auto),
      [ee.hara.center · Eesti keele treener],
      [#counter(page).display()],
    )
  },
)
#set text(font: "DejaVu Sans", size: 15pt, lang: "ru", fill: rgb("#1c2430"))
#set par(leading: 0.65em)

#let accent = rgb("#1f5fa8")
#let muted = rgb("#5b6470")
#let line = rgb("#c9ced4")

#let slide(kicker, title, body) = {
  pagebreak(weak: true)
  text(size: 12pt, weight: "bold", fill: accent, upper(kicker))
  v(2pt)
  text(size: 30pt, weight: "bold", title)
  v(14pt)
  body
}

#let card(body) = block(
  stroke: 1pt + line,
  radius: 8pt,
  inset: 14pt,
  width: 100%,
  body,
)

#let step(num, label, hint) = block(
  stroke: 1.2pt + accent,
  radius: 8pt,
  inset: 12pt,
  width: 100%,
  [
    #text(weight: "bold", fill: accent)[#num] #h(4pt) #text(weight: "bold")[#label] \
    #text(size: 12pt, fill: muted)[#hint]
  ],
)

#let arrow = align(center + horizon, text(size: 26pt, fill: accent)[→])

// ---------- 1. Титул ----------
#v(1fr)
#text(size: 14pt, weight: "bold", fill: accent)[ЭСТОНСКИЙ · ДЛЯ РАСПЕЧАТКИ]
#v(6pt)
#text(size: 44pt, weight: "bold")[Как учить эстонский:]
#linebreak()
#text(size: 44pt, weight: "bold")[схема тренажёра и принципы]
#v(14pt)
#text(size: 18pt, fill: muted)[Что происходит с каждым ответом, почему вопросы идут именно так и как заниматься.]
#v(1fr)
#text(size: 13pt, fill: muted)[Тренажёр: ee.hara.center · Учебный материал для учеников и преподавателей]

// ---------- 2. Схема работы ----------
#slide("Схема работы", "Что происходит с каждым вопросом")[
  #grid(
    columns: (1fr, auto, 1fr, auto, 1fr, auto, 1fr, auto, 1fr),
    step("1", "Вопрос", "картинка, перевод или фраза с пропуском"),
    arrow,
    step("2", "Ответ", "печатаете, говорите в микрофон или читаете вслух"),
    arrow,
    step("3", "Проверка", "регистр и лишние пробелы не важны"),
    arrow,
    step("4", "Запись", "ответ попадает в прогресс и журнал ошибок"),
    arrow,
    step("5", "Очередь", "3 верных подряд — «выучено»; ошибка сбрасывает серию"),
  )
  #v(22pt)
  #card[
    *Если ответ неверный:* тренажёр показывает правильный вариант и прошлые ошибки по этому слову. Слово не пропадает: оно остаётся в очереди до следующей серии верных ответов.
  ]
  #v(12pt)
  #card[
    *Если ответ верный:* счётчик «Верно» растёт, а серия этого слова увеличивается на один. Когда серия достигает трёх, слово считается выученным.
  ]
]

// ---------- 3. Архитектура ----------
#slide("Из чего состоит", "Сайт, API и база знаний")[
  #grid(
    columns: (1fr, auto, 1fr, auto, 1fr, auto, 1fr),
    step("Браузер", "Тренажёры", "страницы сайта с вопросами и проверкой"),
    arrow,
    step("Caddy", "Сервер сайта", "отдаёт страницы и пересылает /api"),
    arrow,
    step("API", "Бэкенд на Rust", "отдаёт словарь и принимает ответы"),
    arrow,
    step("PostgreSQL", "База", "словарь, прогресс и журнал ответов"),
  )
  #v(30pt)
  #text(size: 18pt, weight: "bold")[Тренировка в чате]
  #v(8pt)
  #grid(
    columns: (1fr, auto, 1fr, auto, 1fr),
    step("Чат", "Claude", "предлагает слово и проверяет ответ"),
    arrow,
    step("MCP-сервер", "инструменты", "тренировка идёт через API, правка словаря — через базу"),
    arrow,
    step("Ответ", "в прогресс", "тот же прогресс, что и на сайте"),
  )
]

// ---------- 4. Принципы ----------
#slide("Принципы обучения", "Девять решений, которые стоят за тренажёром")[
  #text(size: 12.5pt)[#table(
    columns: (auto, 1fr),
    stroke: 0.6pt + line,
    inset: 6pt,
    align: (left, left),
    [*Принцип*], [*Как это сделано в тренажёре*],
    [Вспоминать, а не узнавать], [Слово вы печатаете сами, а не выбираете из списка.],
    [Сразу видеть результат], [После проверки: «Õige!» или «Vale. Õige: …».],
    [Повторять до автоматизма], [Слово выучено после трёх верных ответов подряд. Ошибка обнуляет серию.],
    [Сначала то, что не знаешь], [Невыученные слова идут первыми, в случайном порядке.],
    [Грамматика в контексте], [MA или DA выбирается по управляющему слову (tahan, pean…), а не по таблице.],
    [Опора на образ], [Картинки к словам и цвета форм глаголов, как на листе учителя.],
    [Несколько каналов], [Письмо, речь через микрофон и чтение вслух одной и той же фразы.],
    [Настоящий язык], [Фразы из диалогов и листа учителя, а не отдельные слова без контекста.],
    [Видимый прогресс], [Счётчики «Верно» и «Выучено», таблица «Edusammud» и журнал ошибок.],
  )]
  #v(4pt)
  #text(size: 11pt, fill: muted)[Принципы опираются на известные подходы: активное вспоминание, обратную связь и повторение. Очерёдность упрощённая: расписания повторов по дням нет.]
]

// ---------- 5. MA и DA ----------
#slide("Грамматика", "MA или DA: что стоит перед глаголом")[
  #grid(
    columns: (1fr, 1fr),
    gutter: 18pt,
    card[
      #text(size: 20pt, weight: "bold", fill: accent)[MA-инфинитив (-ma)]
      #v(6pt)
      Перед ним: *pean* (должен), *hakkan* (начинаю), *lähen / tulen* (иду / прихожу с целью).
      #v(8pt)
      - Ma pean _töötama_.
      - Ma hakkan _kirjutama_.
      - Ma lähen _mängima_.
    ],
    card[
      #text(size: 20pt, weight: "bold", fill: accent)[DA-инфинитив (-da)]
      #v(6pt)
      Перед ним: *tahan* (хочу), *oskan* (умею), *saan / võin* (могу, можно), *meeldib* (нравится).
      #v(8pt)
      - Ma tahan _töötada_.
      - Ma oskan _kirjutada_.
      - Mulle meeldib _elada_ suures linnas.
    ],
  )
  #v(18pt)
  #card[
    *Частая ошибка:* «Ma tahan _töötama_» — неправильно. После *tahan* нужен DA: «Ma tahan _töötada_». Тренажёр «MA или DA с картинками» на странице #raw("#ma-da") проверяет именно это.
  ]
]

// ---------- 6. Порядок вопросов ----------
#slide("Порядок вопросов", "Когда слово считается выученным")[
  #grid(
    columns: (1fr, 1fr),
    gutter: 18pt,
    card[
      #text(size: 20pt, weight: "bold")[Как выбирается следующий вопрос]
      #v(8pt)
      + Сначала невыученные вопросы (серия меньше трёх) — в случайном порядке.
      + Потом выученные — те, на которые давно не отвечали верно.
    ],
    card[
      #text(size: 20pt, weight: "bold")[Что значит «выучено»]
      #v(8pt)
      Три верных ответа подряд. Ошибка в любой момент обнуляет серию, и слово снова попадает в начало очереди.
    ],
  )
  #v(12pt)
  #align(center)[
    #text(size: 30pt)[✓ #h(8pt) ✓ #h(8pt) ✓ #h(18pt) = #h(14pt) #text(weight: "bold", fill: accent)[выучено]]
    #v(4pt)
    #text(size: 30pt, fill: rgb("#b3261e"))[✗ #h(8pt) #text(size: 18pt, fill: muted)[ошибка: серия = 0, слово снова в очереди]]
  ]
]

// ---------- 7. Тренажёры ----------
#slide("Тренажёры на сайте", "Где что тренировать")[
  #table(
    columns: (auto, 1fr),
    stroke: 0.6pt + line,
    inset: 8pt,
    [*Раздел*], [*Что тренирует*],
    [#raw("#kaardid")], [Карточки: картинка → эстонское слово, печатью или голосом],
    [#raw("#verbid")], [Таблица глаголов MA / DA / N с цветами форм и тренировка],
    [#raw("#ma-da")], [Схема MA и DA, картинки к глаголам, поиск формы и фразы],
    [#raw("#meeldib")], [«Mulle meeldib / ei meeldi»: фразы с глаголом в DA],
    [#raw("#ajavormid") · #raw("#minevik")], [Формы глаголов и прошедшее время],
    [#raw("#astmevaheldus")], [Чередование ступеней: tor-t / tor-d-id и другие],
    [#raw("#kirjutamine") · #raw("#varvid") · #raw("#arvud")], [Письмо слов, цвета и числа],
    [#raw("#b1")], [Словарь уровня B1 по темам, 745 слов],
    [#raw("#lugemine")], [Диалог: 18 реплик, читаются вслух или печатаются],
    [#raw("#edusammud")], [Что выучено, где ошибки и сколько верных ответов],
  )
]

// ---------- 8. План занятия ----------
#slide("Как заниматься", "Пример занятия на 15 минут")[
  #grid(
    columns: (1fr, 1fr),
    gutter: 18pt,
    card[
      #text(size: 20pt, weight: "bold", fill: accent)[3 мин · #raw("#kaardid")]
      #v(6pt)
      Несколько карточек. Говорите слово вслух, а не только печатаете.
    ],
    card[
      #text(size: 20pt, weight: "bold", fill: accent)[5 мин · #raw("#ma-da")]
      #v(6pt)
      Вопросы MA и DA с картинками. Перед ответом вслух назовите управляющее слово.
    ],
    card[
      #text(size: 20pt, weight: "bold", fill: accent)[4 мин · #raw("#b1") или #raw("#koik")]
      #v(6pt)
      Новые слова. Повторяйте только невыученные: они идут первыми.
    ],
    card[
      #text(size: 20pt, weight: "bold", fill: accent)[3 мин · #raw("#lugemine")]
      #v(6pt)
      Три-четыре реплики диалога вслух, микрофон или чтение.
    ],
  )
  #v(14pt)
  #text(size: 14pt, fill: muted)[Раз в неделю откройте #raw("#edusammud"): там видно, какие слова повторить. Это пример, а не обязательная программа.]
]

// ---------- 9. Ссылки ----------
#slide("Ссылки", "Открыть тренажёр")[
  #text(size: 18pt)[Сайт: #link("https://ee.hara.center/")[ee.hara.center]]
  #v(14pt)
  #table(
    columns: (auto, 1fr),
    stroke: 0.6pt + line,
    inset: 8pt,
    [#raw("ee.hara.center/#ma-da")], [MA и DA: схема, картинки, поиск формы],
    [#raw("ee.hara.center/#verbid")], [Таблица глаголов с цветами форм],
    [#raw("ee.hara.center/#b1")], [Словарь B1 по темам],
    [#raw("ee.hara.center/#lugemine")], [Чтение вслух, диалог из 18 реплик],
    [#raw("ee.hara.center/#edusammud")], [Прогресс и ошибки],
  )
  #v(14pt)
  #text(size: 13pt, fill: muted)[Для печати: ссылки выше написаны полностью, чтобы их можно было набрать вручную.]
]
