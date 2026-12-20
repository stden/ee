#import "common.typ": accent

#let country-flag(code) = {
  let code = upper(code)
  if code == "GB-ENG" {
    return "\u{1f3f4}\u{e0067}\u{e0062}\u{e0065}\u{e006e}\u{e0067}\u{e007f}"
  }
  assert(code.match(regex("^[A-Z]{2}$")) != none, message: "Неверный код страны: " + code)
  code.codepoints().map(letter => str.from-unicode(0x1f1e6 + letter.to-unicode() - "A".to-unicode())).join()
}

#let cue(e, size) = {
  box(width: size, height: size, align(center + horizon, {
    if "swatch" in e {
      circle(radius: size * 0.42, fill: rgb(e.swatch), stroke: 0.45pt + rgb("#8c9397"))
    } else if "flag" in e {
      text(font: "Noto Color Emoji", size: size * 0.78, country-flag(e.flag))
    } else if "icon" in e {
      assert(e.icon.match(regex("^[A-Za-z0-9-]+$")) != none, message: "Неверное имя иллюстрации: " + e.icon)
      let path = "/frontend/public/word-pictures/" + e.icon + ".webp"
      image(path, width: size, height: size, fit: "contain", alt: "")
      if "badge" in e {
        place(right + bottom, box(fill: white, radius: 2pt, inset: 0.6pt,
          text(font: "DejaVu Sans", size: size * 0.24, fill: accent, e.badge)))
      }
    } else {
      panic("Для строки не задана иллюстрация")
    }
  }))
}
