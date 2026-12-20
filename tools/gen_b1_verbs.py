"""Генерирует каталоги глаголов A1–B1 для бэкенда, тренажёров времён, lihtminevik и иллюстраций."""

import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent.parent
if str(ROOT / 'tools') not in sys.path:
    sys.path.insert(0, str(ROOT / 'tools'))

from gen_verb_reference import build_entry, read_pictures, read_translations, read_verbs  # noqa: E402

BACKEND_MAIN = ROOT / 'backend/eesti-trainer-backend/src/main.rs'
TURKISH_FILE = ROOT / 'backend/eesti-trainer-backend/data/turkish_translations.json'
B1_VERBS_FILE = ROOT / 'backend/eesti-trainer-backend/data/b1_verbs.json'
VERB_FORMS_FILE = ROOT / 'frontend/src/lib/verbForms.ts'
LIHTMINEVIK_LIST_FILE = ROOT / 'tools/lihtminevik_verbs.txt'
PICTURES_TS_FILE = ROOT / 'frontend/src/lib/ekiVerbPictures.ts'

# Первые 13 глаголов таблицы Ajavormid/Minevik сохраняют прежний порядок и глоссы.
INITIAL_VERB_FORMS = [
    {'ma': 'panema', 'da': 'panna', 'present': 'panen', 'pastMa': 'panin', 'pastTa': 'pani', 'en': 'to put', 'ru': 'класть', 'tr': 'koymak'},
    {'ma': 'andma', 'da': 'anda', 'present': 'annan', 'pastMa': 'andsin', 'pastTa': 'andis', 'en': 'to give', 'ru': 'давать', 'tr': 'vermek'},
    {'ma': 'saama', 'da': 'saada', 'present': 'saan', 'pastMa': 'sain', 'pastTa': 'sai', 'en': 'to get', 'ru': 'получать', 'tr': 'almak'},
    {'ma': 'saatma', 'da': 'saata', 'present': 'saadan', 'pastMa': 'saatsin', 'pastTa': 'saatis', 'en': 'to send', 'ru': 'посылать', 'tr': 'göndermek'},
    {'ma': 'naerma', 'da': 'naerda', 'present': 'naeran', 'pastMa': 'naersin', 'pastTa': 'naeris', 'en': 'to laugh', 'ru': 'смеяться', 'tr': 'gülmek'},
    {'ma': 'nutma', 'da': 'nutta', 'present': 'nutan', 'pastMa': 'nutsin', 'pastTa': 'nuttis', 'en': 'to cry', 'ru': 'плакать', 'tr': 'ağlamak'},
    {'ma': 'maksma', 'da': 'maksta', 'present': 'maksan', 'pastMa': 'maksin', 'pastTa': 'maksis', 'en': 'to pay', 'ru': 'платить', 'tr': 'ödemek'},
    {'ma': 'pesema', 'da': 'pesta', 'present': 'pesen', 'pastMa': 'pesin', 'pastTa': 'pesi', 'en': 'to wash', 'ru': 'мыть', 'tr': 'yıkamak'},
    {'ma': 'reisima', 'da': 'reisida', 'present': 'reisin', 'pastMa': 'reisisin', 'pastTa': 'reisis', 'en': 'to travel', 'ru': 'путешествовать', 'tr': 'seyahat etmek'},
    {'ma': 'tõlkima', 'da': 'tõlkida', 'present': 'tõlgin', 'pastMa': 'tõlkisin', 'pastTa': 'tõlkis', 'en': 'to translate', 'ru': 'переводить', 'tr': 'çevirmek'},
    {'ma': 'hilinema', 'da': 'hilineda', 'present': 'hilinen', 'pastMa': 'hilinesin', 'pastTa': 'hilines', 'en': 'to be late', 'ru': 'опаздывать', 'tr': 'geç kalmak'},
    {'ma': 'helistama', 'da': 'helistada', 'present': 'helistan', 'pastMa': 'helistasin', 'pastTa': 'helistas', 'en': 'to call', 'ru': 'звонить', 'tr': 'telefon etmek'},
    {'ma': 'tegema', 'da': 'teha', 'present': 'teen', 'pastMa': 'tegin', 'pastTa': 'tegi', 'en': 'to do', 'ru': 'делать', 'tr': 'yapmak'},
]

INITIAL_LIHTMINEVIK = [
    'panema', 'andma', 'saama', 'saatma', 'naerma', 'nutma', 'maksma',
    'pesema', 'reisima', 'tõlkima', 'hilinema', 'helistama', 'tegema', 'rääkima',
]

VERB_ROW_RE = re.compile(
    r'^\s*\(\s*(\d+)\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,',
    re.M,
)


def parse_existing_verbs(path: Path = BACKEND_MAIN) -> list[tuple[int, str, str, str, str, str]]:
    source = path.read_text(encoding='utf-8')
    block = source.split('const VERBS:')[1].split('\n];')[0]
    rows = []
    for match in VERB_ROW_RE.finditer(block):
        row_id, ma, da, n, en, ru = match.groups()
        rows.append((int(row_id), ma, da, n, en, ru))
    if not rows:
        raise ValueError(f'Не найдены глаголы VERBS в {path}')
    return rows


def generate_all() -> None:
    existing_verbs = parse_existing_verbs()
    existing_ma = {ma for _, ma, _, _, _, _ in existing_verbs}
    max_existing_id = max(row_id for row_id, _, _, _, _, _ in existing_verbs)

    eki_rows = read_verbs()
    translations = read_translations()
    pictures = read_pictures()

    levels: dict[str, str] = {lemma: level for lemma, level in eki_rows}
    if 'võtama' in existing_ma and 'võtama' not in levels:
        levels['võtama'] = levels['võtma']

    entries = {lemma: build_entry(lemma, level) for lemma, level in eki_rows}

    added_verbs = []
    next_id = max_existing_id + 1
    for lemma, level in eki_rows:
        if lemma in existing_ma:
            continue
        entry = entries[lemma]
        tr_entry = translations[lemma]
        added_verbs.append({
            'id': next_id,
            'ma': lemma,
            'da': entry['da'][0],
            'n': entry['present']['ma'][0],
            'en': tr_entry['en'],
            'ru': tr_entry['ru'],
            'tr': tr_entry['tr'],
            'level': level,
        })
        next_id += 1

    b1_catalog = {
        'levels': {lemma: levels[lemma] for lemma in sorted(levels, key=lambda item: (item not in existing_ma, item))},
        'verbs': added_verbs,
    }
    B1_VERBS_FILE.write_text(json.dumps(b1_catalog, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')

    turkish_list = json.loads(TURKISH_FILE.read_text(encoding='utf-8'))
    seen_keys = {(item['word'], item['en'], item['ru']) for item in turkish_list}
    for verb in added_verbs:
        key = (verb['ma'], verb['en'], verb['ru'])
        if key not in seen_keys:
            seen_keys.add(key)
            turkish_list.append({
                'word': verb['ma'],
                'en': verb['en'],
                'ru': verb['ru'],
                'tr': verb['tr'],
            })
    TURKISH_FILE.write_text(json.dumps(turkish_list, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')

    verb_forms_rows = [{**row, 'level': levels[row['ma']]} for row in INITIAL_VERB_FORMS]
    initial_ma = {row['ma'] for row in INITIAL_VERB_FORMS}
    for lemma, level in eki_rows:
        if lemma in initial_ma:
            continue
        entry = entries[lemma]
        tr_entry = translations[lemma]
        verb_forms_rows.append({
            'ma': lemma,
            'da': entry['da'][0],
            'present': entry['present']['ma'][0],
            'pastMa': entry['past']['ma'][0],
            'pastTa': entry['past']['ta'][0],
            'en': tr_entry['en'],
            'ru': tr_entry['ru'],
            'tr': tr_entry['tr'],
            'level': level,
        })

    verb_forms_ts = (
        '// Сгенерировано tools/gen_b1_verbs.py. Первые 13 глаголов — учебный список, далее все глаголы EKI A1–B1.\n'
        "import type { QuizItem } from './quiz';\n"
        "import { translationText } from './dictionaryTranslations.js';\n\n"
        "export type VerbLevel = 'A1' | 'A2' | 'B1';\n\n"
        'export type VerbForm = {\n'
        '  ma: string;\n'
        '  da: string;\n'
        '  present: string;\n'
        '  pastMa: string;\n'
        '  pastTa: string;\n'
        '  en: string;\n'
        '  ru: string;\n'
        '  tr: string;\n'
        '  level?: VerbLevel;\n'
        '};\n\n'
        f'export const verbForms: VerbForm[] = {json.dumps(verb_forms_rows, ensure_ascii=False, indent=2)};\n\n'
        "export type Tense = 'present' | 'pastMa' | 'pastTa';\n\n"
        'export const tenseLabels: Record<Tense, string> = {\n'
        "  present: 'Present · Настоящее (ma)',\n"
        "  pastMa: 'Past · Прошедшее (ma)',\n"
        "  pastTa: 'Past · Прошедшее (ta)',\n"
        '};\n\n'
        "export const allTenses: Tense[] = ['present', 'pastMa', 'pastTa'];\n\n"
        "export const pastTenses: Tense[] = ['pastMa', 'pastTa'];\n\n"
        'export function verbQuizItems(tenses: Tense[], list: VerbForm[] = verbForms): QuizItem[] {\n'
        '  return list.map((verb) => ({\n'
        '    prompt: `${verb.ma} — ${translationText(verb.en, verb.ru, verb.tr)}`,\n'
        '    blanks: tenses.map((tense) => ({ label: tenseLabels[tense], answer: verb[tense] })),\n'
        '  }));\n'
        '}\n'
    )
    VERB_FORMS_FILE.write_text(verb_forms_ts, encoding='utf-8')

    initial_lihtminevik_set = set(INITIAL_LIHTMINEVIK)
    lihtminevik_order = list(INITIAL_LIHTMINEVIK) + [
        lemma for lemma, _ in eki_rows if lemma not in initial_lihtminevik_set
    ]
    LIHTMINEVIK_LIST_FILE.write_text(
        '# Инфинитивы ma для тренажёра «Lihtminevik». По одному на строке, строки с # игнорируются.\n'
        + '\n'.join(lihtminevik_order)
        + '\n',
        encoding='utf-8',
    )

    pictures_ts = (
        '// Сгенерировано tools/gen_b1_verbs.py из tools/data/verb_reference_pictures.json. Не править вручную.\n'
        "import type { WordIllustration } from './wordIllustrations.ts';\n\n"
        f'export const ekiVerbPictures: Record<string, WordIllustration> = {json.dumps(pictures, ensure_ascii=False, indent=2)};\n'
    )
    PICTURES_TS_FILE.write_text(pictures_ts, encoding='utf-8')

    print(
        f'b1_verbs: {len(added_verbs)} добавлено (всего {len(existing_verbs) + len(added_verbs)}); '
        f'verbForms: {len(verb_forms_rows)}; lihtminevik: {len(lihtminevik_order)}; '
        f'ekiVerbPictures: {len(pictures)}'
    )


if __name__ == '__main__':
    generate_all()
