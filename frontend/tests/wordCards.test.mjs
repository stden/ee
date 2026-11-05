import assert from 'node:assert/strict';
import { test } from 'node:test';
import { words, normalizeEstonianAnswer } from '../src/lib/wordCards.ts';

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
