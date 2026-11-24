# Глаголы EKI A1–B1

`eki_a1_b1_verbs.tsv` — все 814 строк с `POS=V` из официального файла
[EKI A1A2B1.txt](https://arhiiv.eki.ee/litsents/idkaart/A1A2B1/A1A2B1.txt), полученного
17 ноября 2026 года. Сохранены исходные поля `LEMMA`, `POS`, `SAGEDUS`, `TASE`;
пустая частотность многословных выражений не заполняется. Другие списки к нему
не добавляются. Уровень на карточке взят непосредственно из `TASE`.

Генератор `tools/gen_verb_reference.py` читает TSV и создаёт
`frontend/public/verb/index.html` по шаблону `tools/verb_reference.html`.
HTML содержит все формы; браузеру не нужны API или морфологический движок.
Порядок карточек задаёт явный эстонский алфавит, включая `š z ž` перед `t`
и `õ ä ö ü` после `w`, независимо от локали ОС.

## Воспроизведение

Из корня репозитория, в отдельном Python-окружении:

```bash
node tools/build_word_pictures.mjs
node --test tools/test_build_word_pictures.mjs
npx --yes tsx --test tools/test_gen_verb_pictures.ts
npx --yes tsx tools/gen_verb_pictures.ts
python3 -m venv /tmp/ee-verb-generator
/tmp/ee-verb-generator/bin/python -m pip install -r tools/requirements.txt
/tmp/ee-verb-generator/bin/python -m unittest discover -s tools -p "test_*.py" -v
/tmp/ee-verb-generator/bin/python tools/gen_b1_verbs.py
/tmp/ee-verb-generator/bin/python tools/gen_lihtminevik.py
/tmp/ee-verb-generator/bin/python tools/gen_verb_reference.py
```

В Vabamorf передаётся последний компонент выражения, `partofspeech='V'`,
`guess=False`. Неизвестная форма останавливает генерацию до записи HTML.
Все словарные варианты сохраняются, кроме двух проверенных уточнений ниже.
Отрицание настоящего образуется от формы `ma` без конечного `n`: `lähen → ei lähe`.
Императив запрашивается отдельно: `minema → mine!`.

Многословные выражения: `aru saama`, `aru saada`, но `saan aru`, `ei saa aru`,
`ei saanud aru`, `saa aru!`. В официальном наборе 238 таких выражений.
[EKI поясняет](https://eki.ee/teatmik/mitmeosaliste-tegusonade-pooramine/),
что таблица может показывать формально возможные формы, необычные по смыслу,
в том числе у глаголов погоды. Поэтому парадигмы не сокращаются до 3-го лица.

## Проверенные уточнения словаря

- `jooksma`, в том числе `ringi jooksma`: DA `joosta`. Устаревший вариант
  `jooksta` из словаря Vabamorf исключён по
  [текущей статье EKI](https://sonaveeb.ee/search/unif/est/dsall/jooksma/1/est).
- Девять выражений с `pidama` (`kinni`, `lugu`, `meeles`, `nõu`, `paika`,
  `silmas`, `vastu`, `ülal`, `üleval`) используют прошедшее `pidasin/pidas`.
  Омографическое `pidin/pidi` обозначает обязанность и для этих значений
  исключено. На отдельной карточке `pidama` обе парадигмы сохранены с пояснением.
  Пример: [kinni pidama в EKI](https://sonaveeb.ee/search/unif/est/dsall/kinni%20pidama/1/est).

Переводы EN / RU / TR для всех 814 глаголов EKI A1–B1 хранятся в
`tools/data/eki_verb_translations.json` (с сохранением 66 совпадающих
исходных записей из `VERBS` и значением `to believe` для `uskuma`). Генератор
`tools/gen_b1_verbs.py` строит по нему и `eki_a1_b1_verbs.tsv` данные для
бэкенда (`backend/eesti-trainer-backend/data/b1_verbs.json`,
`turkish_translations.json`), таблицу форм (`frontend/src/lib/verbForms.ts`) и
список `tools/lihtminevik_verbs.txt`; затем `gen_verb_reference.py` встраивает
переводы на карточки `/verb/`.

## Рисунки

Каждая из 814 карточек получает смысловую акварельную иллюстрацию из общего
набора `frontend/public/word-pictures/*.webp`. Этот же набор используется
компонентом `VocabularyPicture.svelte` во всех упражнениях. Идентификаторы сцен
сохранены от `frontend/public/word-illustrations.svg`, который остаётся словарём
идентификаторов для проверки совместимости. Подпись глагола остаётся видимой,
поэтому рисунок скрыт от экранных дикторов как повторяющий информацию ориентир.

Полные промпты встроенного `image_gen`, исходные листы и сетки нарезки описаны
в `watercolor_artwork.json`; английские описания сцен — в `word_picture_scenes.json`.
`tools/build_word_pictures.mjs` с ImageMagick 7 создаёт 164 изображения 256×256,
сохраняя пропорции. Художественная генерация выполняется через `image_gen`;
скрипт только подготавливает размер и формат. Существующий большой атлас
`frontend/src/assets/wordcards-atlas.png` не изменён; 15 точных сцен повторно
используются из него. Подробности — `tools/artwork/watercolor/README.md`.

`tools/gen_verb_pictures.ts` импортирует существующий `wordIllustration()`:
сначала выбирает точное выражение, затем проверенное смысловое уточнение из
`verb_picture_overrides.json`, затем сцену последнего глагола. Для направлений
добавляется короткая стрелка, если у сцены ещё нет собственного знака.
Идиомы получают смысловую сцену целого выражения: `aru saama` — понимание,
а не буквальный подарок из отдельного `saama`.

`verb_reference_pictures.json` — воспроизводимый снимок выбора для всех
814 глаголов; Python читает его при генерации HTML. Оба генератора проверяют
существование символов, Python также проверяет точное совпадение набора слов
с TSV. Неизвестный глагол или символ останавливает генерацию до записи файла.

При разработке использовался `tsx 4.23.15`; для фиксации версии можно вызвать
`npx --yes tsx@4.23.15 tools/gen_verb_pictures.ts`. Сторонние зависимости
проекта и `package.json` не изменены.
