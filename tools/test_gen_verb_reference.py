"""Проверки полноты и сложных парадигм статического справочника /verb/."""

from html.parser import HTMLParser
import importlib
import json
from pathlib import Path
import tempfile
import unittest
from xml.etree import ElementTree


ROOT = Path(__file__).resolve().parent.parent


class CardsParser(HTMLParser):
    def __init__(self):
        super().__init__()
        self.cards = []
        self.pictures = []
        self.text = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == 'section' and attrs.get('class') == 'card':
            self.cards.append(attrs)
        if tag == 'img':
            self.pictures.append(attrs)

    def handle_data(self, data):
        self.text.append(data)


class VerbReferenceTests(unittest.TestCase):
    def setUp(self):
        self.assertTrue((ROOT / 'tools/gen_verb_reference.py').is_file(),
                        'Нет генератора полного справочника')
        self.reference = importlib.import_module('gen_verb_reference')

    def test_complete_eki_source_has_exactly_one_card_per_verb(self):
        rows = self.reference.read_verbs()
        entries = [self.reference.build_entry(lemma, level) for lemma, level in rows]
        document = self.reference.render_document(entries)
        parser = CardsParser()
        parser.feed(document)
        expected = {lemma: level for lemma, level in rows}
        self.assertEqual(len(rows), 814)
        self.assertEqual(len(parser.cards), 814)
        self.assertEqual({card['data-lemma']: card['data-level'] for card in parser.cards},
                         expected)
        self.assertEqual(len({card['id'] for card in parser.cards}), 814)
        self.assertIn('believe', ' '.join(parser.text))
        self.assertIn('id="verb-search"', document)
        self.assertIn('id="verb-count"', document)
        self.assertIn('id="verb-empty"', document)
        self.assertIn('id="verb-cards"', document)

    def test_gold_paradigms_cover_irregular_stems_and_negation(self):
        cases = {
            'uskuma': ('uskuda', 'usun usud usub usume usute usuvad',
                       'uskusin uskusid uskus uskusime uskusite uskusid',
                       'ei uskunud', 'ei usu', 'usu'),
            'minema': ('minna', 'lähen lähed läheb lähme lähte lähvad',
                       'läksin läksid läks läksime läksite läksid',
                       'ei läinud', 'ei lähe', 'mine'),
            'olema': ('olla', 'olen oled on oleme olete on',
                       'olin olid oli olime olite olid',
                       'ei olnud', 'ei ole', 'ole'),
            'pesema': ('pesta', 'pesen pesed peseb peseme pesete pesevad',
                       'pesin pesid pesi pesime pesite pesid',
                       'ei pesnud', 'ei pese', 'pese'),
            'andma': ('anda', 'annan annad annab anname annate annavad',
                       'andsin andsid andis andsime andsite andsid',
                       'ei andnud', 'ei anna', 'anna'),
        }
        for lemma, (da, present, past, negative_past, negative_present, imperative) in cases.items():
            with self.subTest(lemma=lemma):
                entry = self.reference.build_entry(lemma, 'A1')
                self.assertEqual(entry['da'], [da])
                self.assertEqual([forms[0] for forms in entry['present'].values()], present.split())
                self.assertEqual([forms[0] for forms in entry['past'].values()], past.split())
                self.assertEqual(entry['negative_past'], [negative_past])
                self.assertEqual(entry['negative_present'], [negative_present])
                self.assertEqual(entry['imperative'], [imperative])

    def test_dictionary_alternatives_are_preserved(self):
        entry = self.reference.build_entry('mõtlema', 'A1')
        self.assertEqual(entry['da'], ['mõelda', 'mõtelda'])
        self.assertEqual(entry['negative_past'], ['ei mõelnud', 'ei mõtelnud'])
        self.assertEqual(self.reference.build_entry('minema', 'A1')['present']['me'],
                         ['lähme', 'läheme'])

    def test_compound_word_order_keeps_every_particle(self):
        entry = self.reference.build_entry('aru saama', 'A1')
        self.assertEqual(entry['da'], ['aru saada'])
        self.assertEqual(entry['present']['ma'], ['saan aru'])
        self.assertEqual(entry['past']['ma'], ['sain aru'])
        self.assertEqual(entry['negative_present'], ['ei saa aru'])
        self.assertEqual(entry['negative_past'], ['ei saanud aru'])
        self.assertEqual(entry['imperative'], ['saa aru'])

    def test_pidama_compounds_exclude_obligation_homonym(self):
        for lemma in ('kinni pidama', 'lugu pidama', 'meeles pidama', 'nõu pidama',
                      'paika pidama', 'silmas pidama', 'vastu pidama',
                      'ülal pidama', 'üleval pidama'):
            with self.subTest(lemma=lemma):
                entry = self.reference.build_entry(lemma, 'B1')
                self.assertEqual(entry['past']['ma'], ['pidasin ' + lemma.rsplit(' ', 1)[0]])
        self.assertEqual(self.reference.build_entry('pidama', 'A1')['past']['ma'],
                         ['pidin', 'pidasin'])

    def test_jooksma_da_uses_current_eki_form(self):
        self.assertEqual(self.reference.build_entry('jooksma', 'A1')['da'], ['joosta'])
        self.assertEqual(self.reference.build_entry('ringi jooksma', 'B1')['da'],
                         ['ringi joosta'])

    def test_unknown_verb_fails_instead_of_guessing(self):
        with self.assertRaisesRegex(ValueError, 'tundmatuverbma'):
            self.reference.build_entry('tundmatuverbma', 'B1')

    def test_duplicate_source_rows_fail_instead_of_losing_an_entry(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'verbs.tsv'
            path.write_text('LEMMA\tPOS\tSAGEDUS\tTASE\n'
                            'uskuma\tV\t1\tA1\nuskuma\tV\t1\tA1\n', encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'uskuma'):
                self.reference.read_verbs(path)

    def test_estonian_sort_places_z_before_t_and_diacritics_after_w(self):
        words = ['üürima', 'tundma', 'šokeerima', 'zooloogia', 'sõitma', 'õppima',
                 'ära minema', 'ööbima', 'vaatama']
        self.assertEqual(sorted(words, key=self.reference.estonian_sort_key),
                         ['sõitma', 'šokeerima', 'zooloogia', 'tundma', 'vaatama',
                          'õppima', 'ära minema', 'ööbima', 'üürima'])

    def test_html_escapes_labels_and_attributes(self):
        entry = self.reference.build_entry('uskuma', 'A1')
        entry['lemma'] = 'uskuma " <script>&'
        document = self.reference.render_card(entry, {'icon': 'thought'})
        parser = CardsParser()
        parser.feed(document)
        self.assertEqual(parser.cards[0]['data-lemma'], 'uskuma " <script>&')
        self.assertNotIn('<script>&', document)

    def test_highlighted_endings_keep_form_spelling(self):
        for lemma in ('uskuma', 'minema', 'olema', 'pesema', 'andma'):
            with self.subTest(lemma=lemma):
                entry = self.reference.build_entry(lemma, 'A1')
                document = self.reference.render_document([entry])
                parser = CardsParser()
                parser.feed(document)
                text = ''.join(parser.text)
                self.assertIn(entry['da'][0], text)
                self.assertIn(entry['past']['ma'][0], text)
                self.assertIn(entry['negative_present'][0], text)
                self.assertIn('class="end end-inf"', document)
                self.assertIn('class="end end-past"', document)

    def test_negative_rows_do_not_repeat_ei_as_person_label(self):
        document = self.reference.render_document([self.reference.build_entry('uskuma', 'A1')])
        parser = CardsParser()
        parser.feed(document)
        text = ''.join(parser.text)
        self.assertNotIn('ei ei', text)
        self.assertIn('ei uskunud', text)
        self.assertIn('ei usu', text)

    def test_all_814_cards_have_a_raster_picture_for_their_semantic_scene(self):
        entries = [self.reference.build_entry(lemma, level)
                   for lemma, level in self.reference.read_verbs()]
        parser = CardsParser()
        parser.feed(self.reference.render_document(entries))
        sprite = ElementTree.parse(ROOT / 'frontend/public/word-illustrations.svg')
        symbols = {node.attrib['id'] for node in sprite.iter()
                   if node.tag.endswith('symbol')}
        pictures = self.reference.read_pictures()
        self.assertEqual(len(parser.pictures), 814)
        for card, image in zip(parser.cards, parser.pictures):
            icon = pictures[card['data-lemma']]['icon']
            self.assertIn(icon, symbols)
            self.assertEqual(image['src'], f'/word-pictures/{icon}.webp')
            self.assertEqual(image['alt'], '')
            self.assertEqual((image['width'], image['height']), ('64', '64'))
            self.assertEqual(image['loading'], 'lazy')
            self.assertEqual(image['decoding'], 'async')

    def test_picture_badges_are_escaped(self):
        picture = self.reference.render_picture({'icon': 'thought', 'badge': '<img>&"'})
        self.assertIn('&lt;img&gt;&amp;&quot;', picture)
        self.assertNotIn('<img>', picture)
        self.assertIn('aria-hidden="true"', picture)

    def test_unknown_picture_icon_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'pictures.json'
            path.write_text(json.dumps({'uskuma': {'icon': 'invented-icon'}}), encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'invented-icon'):
                self.reference.read_pictures(path)

    def test_translations_are_rendered_and_escaped_on_all_814_cards(self):
        translations = self.reference.read_translations()
        self.assertEqual(len(translations), 814)
        self.assertIn('believe', translations['uskuma']['en'])
        entries = [self.reference.build_entry(lemma, level)
                   for lemma, level in self.reference.read_verbs()]
        document = self.reference.render_document(entries, translations=translations)
        self.assertEqual(document.count('class="card-translation"'), 814)
        self.assertIn('data-level-filter="B1"', document)

        entry = self.reference.build_entry('uskuma', 'A1')
        card = self.reference.render_card(
            entry,
            {'icon': 'thought'},
            {'en': 'to <believe>', 'ru': 'верить & ждать', 'tr': '"inanmak"'},
        )
        self.assertIn('to &lt;believe&gt;', card)
        self.assertIn('верить &amp; ждать', card)
        self.assertIn('&quot;inanmak&quot;', card)
        self.assertNotIn('<believe>', card)

    def test_missing_or_blank_translation_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'translations.json'
            path.write_text(json.dumps({'uskuma': {'en': 'to believe', 'ru': '', 'tr': 'inanmak'}}),
                            encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'Пустой перевод ru'):
                self.reference.read_translations(path)
            path.write_text(json.dumps({'uskuma': {'en': 'to believe', 'ru': 'верить', 'tr': 'inanmak'}}),
                            encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'Неполный словарь переводов'):
                self.reference.read_translations(path)


if __name__ == '__main__':
    unittest.main()
