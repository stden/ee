#import "common.typ": muted, rule
#import "word-picture.typ": cue

#let questions = (
  (label: "Vanus", ru: "Возраст", answers: "Olen …-aastane. · Olen kolmkümmend aastat vana. · Ei soovi vastata."),
  (label: "Sugu", ru: "Пол", answers: "Mees. · Naine. · Muu. · Ei soovi vastata."),
  (label: "Perekonnaseis", ru: "Семейное положение", answers: "Vallaline. · Abielus. · Vabaabielus. · Lahutatud. · Lesk. · Ei soovi vastata."),
  (label: "Elukoht (linn, maakond)", ru: "Место жительства", answers: "Tallinn, Harjumaa. · Tartu, Tartumaa. · Narva, Ida-Virumaa. · Elan Tallinnas, Harjumaal. · Elan …, … maakonnas."),
  (label: "Kas käite poes iga päev?", ru: "Ходите ли вы в магазин каждый день?", answers: "Jah, käin poes iga päev. · Ei, ma ei käi poes iga päev. · Käin poes paar korda nädalas. · Ostan toitu internetist."),
  (label: "Kas käite tihti turul?", ru: "Часто ли вы ходите на рынок?", answers: "Jah, käin tihti turul. · Ei, ma ei käi tihti turul. · Vahel käin. · Käin kord nädalas. · Ma ei käi turul üldse."),
  (label: "Kui palju raha läheb teil nädalas toidule?", ru: "Сколько денег в неделю уходит на еду?", answers: "Umbes … eurot nädalas. · Alla 50 euro. · 50–100 eurot. · Üle 100 euro. · See sõltub nädalast. · Ma ei tea. · Ei soovi vastata."),
  (label: "Kuupäev", ru: "Дата", answers: "12.05.2026. · 12. mai 2026. · Kirjuta küsitluse kuupäev."),
  (label: "Allkiri", ru: "Подпись", answers: "Anna oma allkiri."),
)

#let kusitlus(pictures: false) = [
  #let icons = ("calendar", "people", "family", "pin", "shop", "basket", "money", "calendar", "pencil")
  #let picture(index, size) = cue((icon: icons.at(index)), size)
  = Küsitlus
  #text(fill: muted)[Vasta küsimustele. · Заполни анкету.]
  #v(5pt)
  #table(
    columns: (9mm, 1.15fr, 1fr),
    rows: (8mm,) + (12mm,) * questions.len(),
    align: (center + horizon, left + horizon, left + horizon),
    inset: (x: 3mm, y: 1mm),
    stroke: 0.5pt + rule,
    fill: (x, y) => if y == 0 { rgb("#eef2f6") },
    table.header(if pictures { [*Pilt*] } else { [*Nr*] }, [*Küsimus*], [*Vastus*]),
    ..questions.enumerate().map(((index, field)) => {
      let first = if pictures {
        table.cell(inset: (x: 0pt, y: 1mm), picture(index, 6mm))
      } else { str(index + 1) }
      let question = if pictures { [#(index + 1). #field.label] } else { field.label }
      (first, question, [])
    }).flatten(),
  )

  = Küsitlus · Vastusevariandid
  #for (index, field) in questions.enumerate() {
    block(breakable: false)[
      #if pictures { picture(index, 4mm) }
      #strong[#(index + 1). #field.label] #text(size: 8.5pt, fill: muted)[· #field.ru]
      #linebreak()
      #text(size: 9.5pt, lang: "et")[#field.answers]
    ]
    v(4pt)
  }
]
