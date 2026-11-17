"""Генерирует frontend/src/lib/lihtminevikForms.ts: простое прошедшее время (lihtminevik) глаголов.

Вход: tools/lihtminevik_verbs.txt, по одному инфинитиву ma на строке.
Формы строит vabamorf (пакет estnltk): python3 -m pip install estnltk==1.7.5
Запуск из корня репозитория: python3 tools/gen_lihtminevik.py
Если глагола нет в словаре vabamorf, скрипт останавливается с ошибкой.
"""

import json
from pathlib import Path

from estnltk.vabamorf.morf import synthesize

ROOT = Path(__file__).resolve().parent.parent
VERBS_FILE = ROOT / 'tools' / 'lihtminevik_verbs.txt'
OUT_FILE = ROOT / 'frontend' / 'src' / 'lib' / 'lihtminevikForms.ts'

# Теги vabamorf для окончаний: rääkisin, rääkisid, rääkis, rääkisime, rääkisite, rääkinud.
PERSON_TAGS = {'ma': 'sin', 'sa': 'sid', 'ta': 's', 'me': 'sime', 'te': 'site', 'nad': 'sid'}
NEGATIVE_TAG = 'nud'
VERB_POS = 'V'


def synthesize_form(lemma: str, tag: str) -> str:
    forms = synthesize(lemma, tag, VERB_POS, guess=False)
    if not forms:
        raise SystemExit(f'vabamorf не знает форму {tag!r} для глагола {lemma!r}')
    return forms[0]


def build_entry(lemma: str) -> dict:
    forms = {person: synthesize_form(lemma, tag) for person, tag in PERSON_TAGS.items()}
    return {
        'ma': lemma,
        'forms': forms,
        'negative': f'ei {synthesize_form(lemma, NEGATIVE_TAG)}',
    }


def read_verbs() -> list[str]:
    lines = VERBS_FILE.read_text(encoding='utf-8').splitlines()
    return [line.strip() for line in lines if line.strip() and not line.startswith('#')]


def to_typescript(entries: list[dict]) -> str:
    body = json.dumps(entries, ensure_ascii=False, indent=2)
    return (
        '// Сгенерировано tools/gen_lihtminevik.py из tools/lihtminevik_verbs.txt. Не править вручную.\n'
        "import type { LihtminevikVerb } from './lihtminevik';\n\n"
        f'export const lihtminevikVerbs: LihtminevikVerb[] = {body};\n'
    )


def main() -> None:
    entries = [build_entry(verb) for verb in read_verbs()]
    OUT_FILE.write_text(to_typescript(entries), encoding='utf-8')
    print(f'{len(entries)} глаголов → {OUT_FILE.relative_to(ROOT)}')


if __name__ == '__main__':
    main()
