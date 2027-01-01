import assert from 'node:assert/strict';
import { test } from 'node:test';
import { maDaPictureItems } from '../src/lib/maDaPictureItems.ts';

const verbs = [
  { id: 1, ma: 'olema', da: 'olla', n: 'olen', en: 'to be', ru: 'быть', highlight: '', picture: null },
  { id: 2, ma: 'elama', da: 'elada', n: 'elan', en: 'to live', ru: 'жить', highlight: 'forms', picture: '🏠' },
  { id: 3, ma: 'lugema', da: 'lugeda', n: 'loen', en: 'to read', ru: 'читать', highlight: '', picture: '📖' },
];

test('для каждого глагола два вопроса, в том числе с новым SVG вместо emoji', () => {
  const items = maDaPictureItems(verbs);
  assert.equal(items.length, 6);
  assert.deepEqual(items.slice(0, 2).map((item) => item.blanks[0].answer), ['olla', 'olema']);
});

test('после tahan ответ DA, после hakkan ответ MA', () => {
  const items = maDaPictureItems(verbs);
  const live = items.filter((item) => item.prompt.endsWith('to live · жить'));
  assert.deepEqual(live.map((item) => item.blanks[0].answer), ['elada', 'elama']);
  assert.ok(live[0].prompt.startsWith('Ma tahan ___'));
  assert.ok(live[1].prompt.startsWith('Ma hakkan ___'));
});

test('пустой список глаголов даёт пустой набор вопросов', () => {
  assert.deepEqual(maDaPictureItems([]), []);
});
