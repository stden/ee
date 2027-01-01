import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buildPrompt, exercisesFor, exercisesWord, MAX_COUNT, pickSample, sourceLines } from '../src/lib/chatgptPrompt.ts';

const data = {
  verbs: [
    { ma: 'lugema', da: 'lugeda', n: 'loen', en: 'to read' },
    { ma: 'töötama', da: 'töötada', n: 'töötan', en: 'to work' },
    { ma: 'mängima', da: 'mängida', n: 'mängin', en: 'to play' },
  ],
  words: [{ word: 'kass', en: 'cat', ru: 'кошка' }],
  dialogue: ['Tere!', 'Kas tõesti?'],
};

test('словарный материал сохраняет EN, RU, TR после эстонских слов и форм', () => {
  const translated = {
    ...data,
    verbs: [{ ...data.verbs[0], ru: 'читать', tr: 'okumak' }],
    words: [{ ...data.words[0], tr: 'kedi' }],
  };
  assert.equal(sourceLines('verbs', translated)[0], '- MA lugema, DA lugeda, N loen — to read · читать · okumak');
  assert.equal(sourceLines('words', translated)[0], '- kass — cat · кошка · kedi');
});

// Детерминированный генератор случайных чисел для проверки перемешивания.
const sequence = (values) => {
  let index = 0;
  return () => values[index++ % values.length];
};

test('упражнения зависят от материала', () => {
  assert.deepEqual(exercisesFor('verbs'), ['gap', 'translate', 'ma-da']);
  assert.deepEqual(exercisesFor('words'), ['gap', 'translate']);
  assert.deepEqual(exercisesFor('dialogue'), ['dialogue']);
});

test('строки материала описывают каждый вид данных', () => {
  assert.equal(sourceLines('verbs', data)[0], '- MA lugema, DA lugeda, N loen — to read');
  assert.equal(sourceLines('words', data)[0], '- kass — cat · кошка');
  assert.deepEqual(sourceLines('dialogue', data), ['- Tere!', '- Kas tõesti?']);
});

test('выборка не повторяется и не превышает запрос', () => {
  const picked = pickSample([1, 2, 3, 4, 5], 3, sequence([0.1, 0.7, 0.4]));
  assert.equal(picked.length, 3);
  assert.equal(new Set(picked).size, 3);
  assert.equal(pickSample([1, 2], 10).length, 2);
  assert.deepEqual(pickSample([], 5), []);
});

test('промпт для пропусков содержит число упражнений, материал и формат ключа', () => {
  const prompt = buildPrompt({ source: 'verbs', exercise: 'gap', count: 2 }, data, sequence([0.9, 0.2]));
  assert.match(prompt, /Составь 2 упражнения/);
  assert.match(prompt, /____/);
  assert.match(prompt, /Ключ/);
  assert.equal(prompt.split('\n').filter((line) => line.startsWith('- ')).length, 2);
});

test('промпт для MA/DA ссылается на tahan и hakkan', () => {
  const prompt = buildPrompt({ source: 'verbs', exercise: 'ma-da', count: 1 }, data, () => 0);
  assert.match(prompt, /Ma tahan ____/);
  assert.match(prompt, /Ma hakkan ____/);
});

test('диалог строит ответы на реплики', () => {
  const prompt = buildPrompt({ source: 'dialogue', exercise: 'dialogue', count: 20 }, data, () => 0);
  assert.match(prompt, /Составь 2 упражнения/, 'не больше строк, чем есть в материале');
  assert.match(prompt, /ответ на эстонском/);
});

test('количество ограничивается пределами', () => {
  const big = { ...data, verbs: Array.from({ length: 30 }, (_, index) => ({ ma: `m${index}`, da: `d${index}`, n: `n${index}`, en: `e${index}` })) };
  assert.match(buildPrompt({ source: 'verbs', exercise: 'gap', count: 500 }, big, Math.random), new RegExp(`Составь ${MAX_COUNT} упражнений`));
  assert.match(buildPrompt({ source: 'verbs', exercise: 'gap', count: 0 }, big, Math.random), /Составь 1 упражнение/);
});

test('неподходящий тип упражнения и пустой материал отклоняются', () => {
  assert.throws(() => buildPrompt({ source: 'words', exercise: 'ma-da', count: 1 }, data), /не подходит/);
  assert.throws(() => buildPrompt({ source: 'words', exercise: 'gap', count: 1 }, { ...data, words: [] }), /нет строк/);
});

test('слово «упражнение» согласуется с числом', () => {
  assert.equal(exercisesWord(1), 'упражнение');
  assert.equal(exercisesWord(3), 'упражнения');
  assert.equal(exercisesWord(5), 'упражнений');
  assert.equal(exercisesWord(11), 'упражнений');
  assert.equal(exercisesWord(12), 'упражнений');
  assert.equal(exercisesWord(21), 'упражнение');
  assert.equal(exercisesWord(22), 'упражнения');
});
