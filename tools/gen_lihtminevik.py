"""Генерирует frontend/src/lib/lihtminevikForms.ts: простое прошедшее время (lihtminevik) глаголов.

Вход: tools/lihtminevik_verbs.txt, по одному инфинитиву ma на строке.
Формы строит vabamorf через gen_verb_reference (пакет estnltk): python3 -m pip install estnltk==1.7.5
Запуск из корня репозитория: python3 tools/gen_lihtminevik.py
Если глагола нет в словаре vabamorf, скрипт останавливается с ошибкой.
"""

import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
if str(ROOT / 'tools') not in sys.path:
    sys.path.insert(0, str(ROOT / 'tools'))

from gen_verb_reference import PERSONS, build_entry  # noqa: E402

VERBS_FILE = ROOT / 'tools' / 'lihtminevik_verbs.txt'
OUT_FILE = ROOT / 'frontend' / 'src' / 'lib' / 'lihtminevikForms.ts'


def build_verb_forms(lemma: str) -> dict:
    entry = build_entry(lemma, 'A1')
    forms = {person: entry['past'][person][0] for person in PERSONS}
    return {
        'ma': lemma,
        'forms': forms,
        'negative': entry['negative_past'][0],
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
    entries = [build_verb_forms(verb) for verb in read_verbs()]
    OUT_FILE.write_text(to_typescript(entries), encoding='utf-8')
    print(f'{len(entries)} глаголов → {OUT_FILE.relative_to(ROOT)}')


if __name__ == '__main__':
    main()
