import assert from 'node:assert/strict';
import { test } from 'node:test';
import { categoryLabels, words, normalizeEstonianAnswer } from '../src/lib/wordCards.ts';

test('у всех карточек есть точный турецкий перевод', () => {
  assert.deepEqual(
    Object.fromEntries(words.map(({ word, tr }) => [word, tr])),
    {
      kass: 'kedi', koer: 'köpek', lind: 'kuş', kala: 'balık',
      õun: 'elma', leib: 'ekmek', piim: 'süt', banaan: 'muz',
      maja: 'ev', raamat: 'kitap', tool: 'sandalye', kell: 'saat',
      auto: 'araba', jalgratas: 'bisiklet', puu: 'ağaç', päike: 'güneş',
    },
  );
});

test('темы карточек подписаны в порядке ET, EN, RU, TR', () => {
  assert.deepEqual(categoryLabels, {
    'Все слова': 'Kõik sõnad · All words · Все слова · Tüm kelimeler',
    Животные: 'Loomad · Animals · Животные · Hayvanlar',
    Еда: 'Toit · Food · Еда · Yiyecekler',
    Дом: 'Kodu · Home · Дом · Ev',
    'Мир вокруг': 'Maailm meie ümber · World around · Мир вокруг · Çevremizdeki dünya',
    'Единственное и множественное число': 'Ainsus ja mitmus · Singular and plural · Единственное и множественное число · Tekil ve çoğul',
    Анатомия: 'Anatoomia · Anatomy · Анатомия · Anatomi',
    Транспорт: 'Transport · Transport · Транспорт · Ulaşım',
    'Природа и животные': 'Loodus ja loomad · Nature and animals · Природа и животные · Doğa ve hayvanlar',
  });
});

test('ответ принимает регистр, пробелы и завершающую пунктуацию речи', () => {
  for (const answer of ['õun', ' ÕUN ', 'Õun.', 'õun!', 'o\u0303un']) {
    assert.equal(normalizeEstonianAnswer(answer), 'õun');
  }
});

test('эстонские диакритические знаки не теряются при проверке', () => {
  assert.notEqual(normalizeEstonianAnswer('oun'), 'õun');
  assert.notEqual(normalizeEstonianAnswer('paike'), 'päike');
  assert.equal(normalizeEstonianAnswer('   '), '');
  assert.equal(normalizeEstonianAnswer('...'), '');
});

test('набор содержит 16 уникальных слов и по четыре слова в теме', () => {
  assert.equal(words.length, 16);
  assert.equal(new Set(words.map((entry) => entry.word)).size, 16);
  for (const category of new Set(words.map((entry) => entry.category))) {
    assert.equal(words.filter((entry) => entry.category === category).length, 4);
  }
});
