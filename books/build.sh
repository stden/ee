#!/usr/bin/env bash
# Собирает три книги в PDF. Главы грамматики переводятся из Markdown в Typst через pandoc.
set -euo pipefail
cd "$(dirname "$0")"

mkdir -p build/grammar
for chapter in ../grammar/*.md; do
  name=$(basename "$chapter" .md)
  # Строки «Назад / Дальше» ссылаются на .md-файлы, в печатной книге им не место.
  # Pandoc оборачивает таблицы в figure(align(...)): такой блок не делится между страницами, поэтому снимаем обёртку.
  pandoc -f markdown -t typst --wrap=none "$chapter" \
    | perl -0pe 's/#figure\(\n  align\(center\)\[(#table\(.*?\n  \))\]\n  , kind: table\n  \)/$1/gs' \
    | perl -pe 's/columns: \(20%, 20%, 20%, 20%, 20%\),/columns: (1.45fr, 1fr, 1.2fr, 1.1fr, 1.2fr),/' \
    | perl -pe 's/columns: \(14\.29%(?:, 14\.29%){6}\),/columns: (1.35fr, 1.1fr, 1.1fr, 0.9fr, 1.2fr, 1.2fr, 1.1fr),/' \
    | sed '/\.md/d' > "build/grammar/$name.typ"
done

for book in minu-grammatika-1 minu-sonad minu-tekstid; do
  typst compile --root .. "$book.typ" "$book.pdf"
done
