#import "common.typ": accent, muted
#import "kusitlus.typ": kusitlus

#set document(title: "Küsitlus", author: "ee.hara.center")
#set page(
  paper: "a5",
  margin: 10mm,
  numbering: "1",
  footer: context align(center, text(size: 9pt, fill: muted, counter(page).display())),
)
#set text(font: ("DejaVu Sans", "Noto Color Emoji"), size: 10.5pt, lang: "et", fill: rgb("#1c2430"))
#set par(leading: 0.7em)
#show table: set text(size: 9pt)
#show heading.where(level: 1): it => {
  pagebreak(weak: true)
  text(size: 19pt, weight: "bold", fill: accent, it.body)
  v(8pt)
}

#kusitlus(pictures: true)
