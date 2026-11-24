"""Проверки генератора каталогов глаголов A1–B1 (tools/gen_b1_verbs.py)."""

import importlib
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parent.parent


class B1VerbsGeneratorTests(unittest.TestCase):
    def setUp(self):
        self.gen = importlib.import_module('gen_b1_verbs')
        self.ref = importlib.import_module('gen_verb_reference')

    def test_generated_catalogs_cover_all_814_eki_verbs_and_preserve_existing_ids(self):
        existing = self.gen.parse_existing_verbs()
        self.assertEqual(len(existing), 67)
        eki_rows = self.ref.read_verbs()
        eki_lemmas = {lemma for lemma, _ in eki_rows}
        catalog = json.loads((ROOT / 'backend/eesti-trainer-backend/data/b1_verbs.json').read_text(encoding='utf-8'))
        added = catalog['verbs']
        self.assertEqual(len(added), 748)
        self.assertEqual([v['id'] for v in added], list(range(68, 68 + 748)))
        added_lemmas = {v['ma'] for v in added}
        existing_lemmas = {ma for _, ma, _, _, _, _ in existing}
        self.assertEqual(added_lemmas | (existing_lemmas & eki_lemmas), eki_lemmas)
        self.assertTrue(all(v['level'] in ('A1', 'A2', 'B1') for v in added))
        for _, ma, _, _, _, _ in existing:
            self.assertIn(catalog['levels'].get(ma), ('A1', 'A2', 'B1'))

    def test_turkish_catalog_has_unique_context_keys_and_covers_b1_verbs(self):
        catalog = json.loads((ROOT / 'backend/eesti-trainer-backend/data/b1_verbs.json').read_text(encoding='utf-8'))
        turkish = json.loads((ROOT / 'backend/eesti-trainer-backend/data/turkish_translations.json').read_text(encoding='utf-8'))
        keys = {(item['word'], item['en'], item['ru']): item['tr'] for item in turkish}
        self.assertEqual(len(keys), len(turkish))
        for verb in catalog['verbs']:
            self.assertTrue(keys.get((verb['ma'], verb['en'], verb['ru']), '').strip())

    def test_lihtminevik_list_keeps_initial_14_and_covers_all_814_verbs(self):
        lines = [
            line.strip()
            for line in (ROOT / 'tools/lihtminevik_verbs.txt').read_text(encoding='utf-8').splitlines()
            if line.strip() and not line.startswith('#')
        ]
        self.assertEqual(len(lines), 814)
        self.assertEqual(lines[:14], self.gen.INITIAL_LIHTMINEVIK)
        self.assertEqual(set(lines), {lemma for lemma, _ in self.ref.read_verbs()})


if __name__ == '__main__':
    unittest.main()
