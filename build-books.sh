#!/usr/bin/env bash
# Собирает акварельные иллюстрации и все учебные книги/раздатки в PDF.
set -euo pipefail

out_dir=""
skip_pictures=0
target=""

usage() {
  echo "Использование: $0 [--out-dir DIR] [--skip-pictures] [all|eesti-sonastik|minu-sonad|minu-grammatika-1|minu-tekstid|kusitlus|varvid-ja-mustrid|omadussonad|estonian-trainer]" >&2
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --out-dir)
      if [[ $# -lt 2 ]]; then usage; exit 2; fi
      out_dir="$2"
      shift 2
      ;;
    --skip-pictures)
      skip_pictures=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    -*)
      usage
      exit 2
      ;;
    *)
      if [[ -n $target ]]; then usage; exit 2; fi
      target="$1"
      shift
      ;;
  esac
done

target="${target:-all}"
case "$target" in
  all|eesti-sonastik|minu-sonad|minu-grammatika-1|minu-tekstid|kusitlus|varvid-ja-mustrid|omadussonad|estonian-trainer) ;;
  *) usage; exit 2 ;;
esac

repo_root="$(cd "$(dirname "$0")" && pwd)"
out_dir="${out_dir:-$repo_root}"
out_dir="$(realpath -m -- "$out_dir")"
cd "$repo_root"

mkdir -p "$out_dir" books/build

if [[ $skip_pictures -eq 0 ]]; then
  node tools/build_word_pictures.mjs
fi

wants() {
  [[ $target == all || $target == "$1" ]]
}

if wants eesti-sonastik; then
  node tools/prepare_dictionary.mjs > books/build/dictionary.json
  typst compile --root . books/eesti-sonastik.typ "$out_dir/eesti-sonastik.pdf"
fi

if wants minu-sonad; then
  node tools/prepare_minu_sonad.mjs > books/build/minu-sonad.json
  typst compile --root . books/minu-sonad.typ "$out_dir/minu-sonad.pdf"
fi

if wants minu-grammatika-1; then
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
  typst compile --root . books/minu-grammatika-1.typ "$out_dir/minu-grammatika-1.pdf"
fi

if wants minu-tekstid; then
  typst compile --root . books/minu-tekstid.typ "$out_dir/minu-tekstid.pdf"
fi

if wants kusitlus; then
  typst compile --root . books/kusitlus-print.typ "$out_dir/kusitlus.pdf"
fi

if wants varvid-ja-mustrid; then
  typst compile --root . books/varvid-ja-mustrid.typ "$out_dir/varvid-ja-mustrid.pdf"
fi

if wants omadussonad; then
  typst compile --root . books/omadussonad.typ "$out_dir/omadussonad-ja-varvid.pdf"
fi

if wants estonian-trainer; then
  typst compile --root . estonian-trainer.typ "$out_dir/estonian-trainer.pdf"
fi
