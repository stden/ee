"""Создаёт статический /verb/ из официального списка EKI A1–B1.

Зависимость: estnltk==1.7.5. Запуск из корня: python3 tools/gen_verb_reference.py.
Источник, проверенные исключения и команды описаны в tools/data/README.md.
"""

import csv
from html import escape
import json
from pathlib import Path
import re
from typing import NotRequired, TypedDict
from xml.etree import ElementTree

from estnltk.vabamorf.morf import Vabamorf, synthesize


ROOT = Path(__file__).resolve().parent.parent
VERBS_FILE = ROOT / 'tools/data/eki_a1_b1_verbs.tsv'
TEMPLATE_FILE = ROOT / 'tools/verb_reference.html'
PICTURES_FILE = ROOT / 'tools/data/verb_reference_pictures.json'
TRANSLATIONS_FILE = ROOT / 'tools/data/eki_verb_translations.json'
SPRITE_FILE = ROOT / 'frontend/public/word-illustrations.svg'
OUT_FILE = ROOT / 'frontend/public/verb/index.html'
PERSONS = ('ma', 'sa', 'ta', 'me', 'te', 'nad')
PRESENT_TAGS = ('n', 'd', 'b', 'me', 'te', 'vad')
PAST_TAGS = ('sin', 'sid', 's', 'sime', 'site', 'sid')
ESTONIAN_ALPHABET = 'abcdefghijklmnopqrsšzžtuvwõäöüxy'
LETTER_ORDER = {letter: index for index, letter in enumerate(ESTONIAN_ALPHABET)}
PIDAMA_PHRASES = {
    'kinni pidama', 'lugu pidama', 'meeles pidama', 'nõu pidama', 'paika pidama',
    'silmas pidama', 'vastu pidama', 'ülal pidama', 'üleval pidama',
}


class VerbReference(TypedDict):
    lemma: str
    level: str
    verb: str
    da: list[str]
    past: dict[str, list[str]]
    negative_past: list[str]
    present: dict[str, list[str]]
    negative_present: list[str]
    imperative: list[str]


class VerbPicture(TypedDict):
    icon: str
    badge: NotRequired[str]


class VerbTranslation(TypedDict):
    en: str
    ru: str
    tr: str


def estonian_sort_key(word: str) -> tuple[int, ...]:
    return tuple(LETTER_ORDER.get(letter, -1 if letter == ' ' else 100 + ord(letter))
                 for letter in word.casefold())


def read_verbs(path: Path = VERBS_FILE) -> list[tuple[str, str]]:
    with path.open(encoding='utf-8', newline='') as source:
        rows = list(csv.DictReader(source, delimiter='\t'))
    verbs = []
    seen = set()
    for row in rows:
        lemma, level = row['LEMMA'].strip(), row['TASE'].strip()
        if row['POS'] != 'V' or level not in ('A1', 'A2', 'B1') or not lemma.endswith('ma'):
            raise ValueError(f'Некорректная строка EKI: {row!r}')
        if lemma in seen:
            raise ValueError(f'Повтор глагола в источнике: {lemma}')
        seen.add(lemma)
        verbs.append((lemma, level))
    return sorted(verbs, key=lambda item: estonian_sort_key(item[0]))


def read_pictures(path: Path = PICTURES_FILE) -> dict[str, VerbPicture]:
    pictures = json.loads(path.read_text(encoding='utf-8'))
    symbols = {node.attrib['id'] for node in ElementTree.parse(SPRITE_FILE).iter()
               if node.tag.endswith('symbol')}
    for lemma, picture in pictures.items():
        if picture.get('icon') not in symbols:
            raise ValueError(f'Неизвестный рисунок {picture.get("icon")!r} для {lemma!r}')
        if 'badge' in picture and not isinstance(picture['badge'], str):
            raise ValueError(f'Некорректный знак иллюстрации для {lemma!r}')
    expected = {lemma for lemma, _ in read_verbs()}
    if pictures.keys() != expected:
        raise ValueError(f'Неполный набор иллюстраций: отсутствуют {expected - pictures.keys()}; '
                         f'лишние {pictures.keys() - expected}')
    return pictures


def read_translations(path: Path = TRANSLATIONS_FILE) -> dict[str, VerbTranslation]:
    translations = json.loads(path.read_text(encoding='utf-8'))
    if not isinstance(translations, dict):
        raise ValueError(f'Ожидался JSON-объект переводов в {path}')
    for lemma, entry in translations.items():
        if not isinstance(entry, dict):
            raise ValueError(f'Некорректный перевод для {lemma!r}')
        for lang in ('en', 'ru', 'tr'):
            value = entry.get(lang)
            if not isinstance(value, str) or not value.strip():
                raise ValueError(f'Пустой перевод {lang} для {lemma!r}')
    expected = {lemma for lemma, _ in read_verbs()}
    if translations.keys() != expected:
        raise ValueError(f'Неполный словарь переводов: отсутствуют {expected - translations.keys()}; '
                         f'лишние {translations.keys() - expected}')
    return translations


def synthesize_forms(lemma: str, tag: str) -> list[str]:
    verb = lemma.rsplit(' ', 1)[-1]
    forms = list(dict.fromkeys(synthesize(verb, tag, 'V', guess=False)))
    if not forms:
        raise ValueError(f'Vabamorf не знает форму {tag!r} для {lemma!r}')
    # EKI: joosta; jooksta из старого словаря Vabamorf не показываем.
    if verb == 'jooksma' and tag == 'da':
        return ['joosta']
    # В этих выражениях pidama означает «держать», а не «быть должным».
    if lemma in PIDAMA_PHRASES and tag in PAST_TAGS:
        forms = [form for form in forms if form.startswith('pidas')]
        if not forms:
            raise ValueError(f'Нет формы pidas- для {lemma!r}, {tag!r}')
    return forms


def build_entry(lemma: str, level: str) -> VerbReference:
    prefix, _, verb = lemma.rpartition(' ')
    tail = f' {prefix}' if prefix else ''
    present = {person: [form + tail for form in synthesize_forms(lemma, tag)]
               for person, tag in zip(PERSONS, PRESENT_TAGS)}
    past = {person: [form + tail for form in synthesize_forms(lemma, tag)]
            for person, tag in zip(PERSONS, PAST_TAGS)}
    first_person_forms = synthesize_forms(lemma, 'n')
    if any(not form.endswith('n') for form in first_person_forms):
        raise ValueError(f'Неожиданная форма настоящего времени: {lemma!r}')
    return {
        'lemma': lemma,
        'level': level,
        'verb': verb,
        'da': [f'{prefix} {form}'.strip() for form in synthesize_forms(lemma, 'da')],
        'past': past,
        'negative_past': [f'ei {form}{tail}' for form in synthesize_forms(lemma, 'nud')],
        'present': present,
        'negative_present': [f'ei {form[:-1]}{tail}' for form in first_person_forms],
        'imperative': [form + tail for form in synthesize_forms(lemma, 'o')],
    }


def render_form(phrase: str, verb: str, tag: str, category: str) -> str:
    words = phrase.split()
    word_index = len(words) - 1 if category == 'inf' else int(words[0] == 'ei')
    word = words[word_index]
    analyses = Vabamorf.instance().analyze(
        [word], disambiguate=False, guess=False, compound=False,
    )[0]['analysis']
    endings = [item['ending'] for item in analyses
               if item['partofspeech'] == 'V' and item['lemma'] == verb and item['form'] == tag]
    ending = next((ending for ending in endings if ending != '0' and word.endswith(ending)), '')
    stem = word[:-len(ending)] if ending else word
    words = [escape(word) for word in words]
    words[word_index] = f'<span class="stem">{escape(stem)}</span>'
    if ending:
        words[word_index] += f'<span class="end end-{category}">{escape(ending)}</span>'
    if words[0] == 'ei':
        words[0] = '<span class="end end-neg">ei</span>'
    return ' '.join(words)


def render_row(forms: list[str], entry: VerbReference, tag: str, category: str,
               label: str = '') -> str:
    variants = ' / '.join(render_form(form, entry['verb'], tag, category) for form in forms)
    label_html = f'<span class="person">{escape(label)}</span> ' if label else ''
    if tag == 'o' and category == 'pres' and not forms[0].startswith('ei '):
        variants += '!'
    highlight = ' class="hl green"' if tag in ('ma', 'da') else ''
    return f'      <p{highlight} lang="et">{label_html}{variants}</p>'


def render_picture(picture: VerbPicture) -> str:
    badge = picture.get('badge', '')
    badge_html = f'<span class="picture-badge">{escape(badge)}</span>' if badge else ''
    return ('<span class="verb-picture" aria-hidden="true">'
            f'<img src="/word-pictures/{escape(picture["icon"])}.webp" alt="" '
            'width="64" height="64" loading="lazy" decoding="async">'
            f'{badge_html}</span>')


def render_card(
    entry: VerbReference,
    picture: VerbPicture,
    translation: VerbTranslation | None = None,
) -> str:
    lemma = entry['lemma']
    slug = re.sub(r'[^\w-]+', '-', lemma.casefold()).strip('-')
    heading = f'{escape(lemma)} <span class="level">{escape(entry["level"])}</span>'
    if translation is None and lemma == 'uskuma':
        heading += ' <span class="gloss" lang="en">— believe</span>'
    translation_html = ''
    if translation is not None:
        translation_html = (
            '  <p class="card-translation">'
            f'<span lang="en">{escape(translation["en"])}</span> · '
            f'<span lang="ru">{escape(translation["ru"])}</span> · '
            f'<span lang="tr">{escape(translation["tr"])}</span></p>\n'
        )
    note = ''
    if lemma == 'pidama':
        note = '<p class="verb-note">pidin — kohustus; pidasin — hoidmine.</p>\n'
    past_rows = [render_row([lemma], entry, 'ma', 'inf')]
    past_rows.extend(render_row(entry['past'][person], entry, tag, 'past', person)
                     for person, tag in zip(PERSONS, PAST_TAGS))
    da_rows = [render_row(entry['da'], entry, 'da', 'inf'),
               render_row(entry['negative_past'], entry, 'nud', 'neg')]
    present_rows = [render_row(entry['present'][person], entry, tag, 'pres', person)
                    for person, tag in zip(PERSONS, PRESENT_TAGS)]
    present_rows.extend((render_row(entry['negative_present'], entry, 'o', 'neg'),
                         render_row(entry['imperative'], entry, 'o', 'pres', 'sa')))
    columns = []
    for heading_text, rows in (('MA · Lihtminevik', past_rows), ('DA · Eitus', da_rows),
                               ('Olevik · Käskiv', present_rows)):
        columns.append('    <div class="col">\n'
                       f'      <h3 class="column-title">{heading_text}</h3>\n'
                       + '\n'.join(rows) + '\n    </div>')
    return (f'<section class="card" data-lemma="{escape(lemma)}" '
            f'data-level="{escape(entry["level"])}" id="verb-{escape(slug)}">\n'
            f'  <div class="card-heading">{render_picture(picture)}'
            f'<h2 class="card-title">{heading}</h2></div>\n{translation_html}{note}'
            '  <div class="cols">\n' + '\n'.join(columns) + '\n  </div>\n</section>')


def render_document(
    entries: list[VerbReference],
    pictures: dict[str, VerbPicture] | None = None,
    translations: dict[str, VerbTranslation] | None = None,
) -> str:
    pictures = read_pictures() if pictures is None else pictures
    translations = read_translations() if translations is None else translations
    cards = '\n'.join(
        render_card(entry, pictures[entry['lemma']], translations[entry['lemma']])
        for entry in entries
    )
    return TEMPLATE_FILE.read_text(encoding='utf-8').replace('{{COUNT}}', str(len(entries))).replace(
        '{{CARDS}}', cards,
    )


def main() -> None:
    entries = [build_entry(lemma, level) for lemma, level in read_verbs()]
    document = render_document(entries)
    OUT_FILE.write_text(document, encoding='utf-8')
    variant_cards = sum(any(len(forms) > 1 for forms in (
        entry['da'], *entry['past'].values(), entry['negative_past'],
        *entry['present'].values(), entry['negative_present'], entry['imperative'],
    )) for entry in entries)
    compounds = sum(' ' in entry['lemma'] for entry in entries)
    print(f'{len(entries)} карточек; {compounds} многословных; '
          f'{variant_cards} с вариантами; неизвестных форм: 0 → {OUT_FILE.relative_to(ROOT)}')


if __name__ == '__main__':
    main()
