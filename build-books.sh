#!/usr/bin/env bash
# Собирает книги в PDF в корень репозитория.
set -euo pipefail
cd "$(dirname "$0")"

case "${1:-}" in
  ""|eesti-sonastik|minu-sonad) ;;
  *) echo "Использование: $0 [eesti-sonastik|minu-sonad]" >&2; exit 2 ;;
esac

mkdir -p books/build
if [[ ${1:-} != minu-sonad ]]; then
  node tools/prepare_dictionary.mjs > books/build/dictionary.json
  typst compile --root . books/eesti-sonastik.typ eesti-sonastik.pdf
  if [[ ${1:-} == eesti-sonastik ]]; then exit 0; fi
fi

node tools/prepare_minu_sonad.mjs > books/build/minu-sonad.json
typst compile --root . books/minu-sonad.typ minu-sonad.pdf
if [[ ${1:-} == minu-sonad ]]; then exit 0; fi

mkdir -p books/build/grammar
for chapter in grammar/*.md; do
  name=$(basename "$chapter" .md)
  # Строки «Назад / Дальше» ссылаются на .md-файлы, в печатной книге им не место.
  # Pandoc оборачивает таблицы в figure(align(...)): такой блок не делится между страницами, поэтому снимаем обёртку.
  pandoc -f markdown -t typst --wrap=none "$chapter" \
    | perl -0pe 's/#figure\(\n  align\(center\)\[(#table\(.*?\n  \))\]\n  , kind: table\n  \)/$1/gs' \
    | perl -pe 's/columns: \(20%, 20%, 20%, 20%, 20%\),/columns: (1.45fr, 1fr, 1.2fr, 1.1fr, 1.2fr),/' \
    | perl -pe 's/columns: \(14\.29%(?:, 14\.29%){6}\),/columns: (1.35fr, 1.1fr, 1.1fr, 0.9fr, 1.2fr, 1.2fr, 1.1fr),/' \
    | sed '/\.md/d' > "books/build/grammar/$name.typ"
done

for book in minu-grammatika-1 minu-tekstid; do
  typst compile --root . "books/$book.typ" "$book.pdf"
done
