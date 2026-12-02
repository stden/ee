import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  cardItems,
  dedupe,
  fetchJson,
  gradationItems,
  numberItems,
  plainWord,
  sentenceItems,
  sonaveebUrl,
  verbItems,
  vocabularyItems,
  wordItems,
  type Pair,
  type Verb,
  type VocabularyTheme,
  type Word,
} from '../src/lib/sources';
import { single, type QuizItem } from '../src/lib/quiz';
import { NUMBER_POOL } from '../src/lib/numbers';
import { pastSentences } from '../src/lib/pastSentences';
import { words as cardWords } from '../src/lib/wordCards';

afterEach(() => vi.unstubAllGlobals());

describe('source transport and links', () => {
  it('encodes an entire Estonian dictionary search word as one URL segment', () => {
    expect(sonaveebUrl('õppima/ära +?')).toBe(
      'https://sonaveeb.ee/search/unif/dlall/dsall/%C3%B5ppima%2F%C3%A4ra%20%2B%3F',
    );
  });

  it('returns the decoded JSON from the supplied endpoint', async () => {
    const payload = { themes: [{ theme: 'Kodu', words: [] }] };
    const fetchMock = vi.fn().mockResolvedValue(new Response(JSON.stringify(payload)));
    vi.stubGlobal('fetch', fetchMock);
    await expect(fetchJson<typeof payload>('/api/vocabulary')).resolves.toEqual(payload);
    expect(fetchMock).toHaveBeenCalledWith('/api/vocabulary');
  });

  it('reports the response status instead of parsing unsuccessful responses', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('unavailable', { status: 503 })));
    await expect(fetchJson('/api/verbs')).rejects.toThrow('HTTP error! status: 503');
  });

  it('propagates connection and invalid-JSON failures to the caller', async () => {
    const offline = new TypeError('offline');
    vi.stubGlobal('fetch', vi.fn()
      .mockRejectedValueOnce(offline)
      .mockResolvedValueOnce(new Response('not JSON')));
    await expect(fetchJson('/api/verbs')).rejects.toBe(offline);
    await expect(fetchJson('/api/verbs')).rejects.toBeInstanceOf(SyntaxError);
  });
});

describe('API data conversion', () => {
  it('keeps only the displayed word, translations and picture for word questions', () => {
    const words: Word[] = [
      { id: 42, word: 'õun', translation: 'apple', ru: 'яблоко', difficulty: 'easy', picture: '🍎' },
      { id: 43, word: 'leib', translation: 'bread', ru: 'хлеб', difficulty: 'easy', picture: null },
    ];
    expect(wordItems(words)).toEqual([
      { prompt: 'apple · яблоко', picture: '🍎', blanks: [{ label: 'eesti keeles', answer: 'õun' }] },
      { prompt: 'bread · хлеб', picture: null, blanks: [{ label: 'eesti keeles', answer: 'leib' }] },
    ]);
    expect(wordItems([])).toEqual([]);
  });

  it('asks for MA, DA and N forms in the order used by verb trainers', () => {
    const verb: Verb = {
      id: 1, ma: 'õppima', da: 'õppida', n: 'õpin', en: 'learn', ru: 'учить',
      highlight: 'forms', picture: '📖', ma_color: 'green', da_color: 'yellow', n_color: null,
    };
    expect(verbItems([verb])).toEqual([{
      prompt: 'learn · учить', picture: '📖',
      blanks: [
        { label: 'MA', answer: 'õppima' },
        { label: 'DA', answer: 'õppida' },
        { label: 'N (ma ...)', answer: 'õpin' },
      ],
    }]);
    expect(verbItems([])).toEqual([]);
  });

  it('removes gradation marks and lowercases Estonian words', () => {
    expect(plainWord('S[Õ]BER')).toBe('sõber');
    expect(plainWord('P[Õ]TRA[DE]')).toBe('põtrade');
    expect(plainWord('')).toBe('');
  });

  it('converts gradation pairs to singular and plural questions with their picture', () => {
    const pair: Pair = {
      id: 3, group: 'weak', sg: 'S[Õ]BER', pl: 'S[Õ]BRAD', en: 'friend', ru: 'друг', picture: '👥',
    };
    expect(gradationItems([pair])).toEqual([{
      prompt: 'friend · друг', picture: '👥',
      blanks: [
        { label: '1 · singular · единственное', answer: 'sõber' },
        { label: 'K · plural · множественное', answer: 'sõbrad' },
      ],
    }]);
    expect(gradationItems([])).toEqual([]);
  });

  it('flattens vocabulary themes while preserving source order', () => {
    const themes: VocabularyTheme[] = [
      { theme: 'Kodu', en: 'Home', ru: 'Дом', words: [
        { word: 'maja', en: 'house', ru: 'дом' },
        { word: 'tuba', en: 'room', ru: 'комната' },
      ] },
      { theme: 'Tühi', en: 'Empty', ru: 'Пусто', words: [] },
      { theme: 'Toit', en: 'Food', ru: 'Еда', words: [{ word: 'piim', en: 'milk', ru: 'молоко' }] },
    ];
    expect(vocabularyItems(themes)).toEqual([
      single('house · дом', 'maja'),
      single('room · комната', 'tuba'),
      single('milk · молоко', 'piim'),
    ]);
    expect(vocabularyItems([])).toEqual([]);
  });
});

describe('local data conversion', () => {
  it('uses the complete persistent number pool, including boundary values', () => {
    const items = numberItems();
    expect(items).toHaveLength(NUMBER_POOL.length);
    expect(items.map((item) => item.prompt)).toEqual(NUMBER_POOL.map(String));
    expect(items.find((item) => item.prompt === '0')).toEqual(single('0', 'null'));
    expect(items.find((item) => item.prompt === '365')).toEqual(single('365', 'kolmsada kuuskümmend viis'));
    expect(items.find((item) => item.prompt === '1000')).toEqual(single('1000', 'tuhat'));
  });

  it('replaces all sentence slots while preserving answer order and bilingual cues', () => {
    const items = sentenceItems();
    expect(items).toHaveLength(pastSentences.length);
    expect(items[0]).toEqual({
      prompt: 'Millest sa ___, kui sa ___ väike?',
      blanks: [
        { label: 'dreamed · мечтал(а)', answer: 'unistasid' },
        { label: 'were · был(а)', answer: 'olid' },
      ],
    });
    expect(items.every((item) => !/\{\d+\}/.test(item.prompt))).toBe(true);
    expect(items.every((item) => item.blanks.length > 0)).toBe(true);
  });

  it('uses English, Russian and Turkish translations from every word card', () => {
    const items = cardItems();
    expect(items).toHaveLength(cardWords.length);
    expect(items[0]).toEqual(single('cat · кошка · kedi', 'kass'));
    expect(items.at(-1)).toEqual(single('sun · солнце · güneş', 'päike'));
    expect(items.find((item) => item.blanks[0].answer === 'õun')?.prompt).toBe('apple · яблоко · elma');
  });
});

describe('question deduplication', () => {
  it('compares normalized complete answer sequences and keeps the first question', () => {
    const first = single('first cat', ' KASS ', '🐈');
    const repeated = single('later cat', '\tkass\n');
    const different = single('dog', 'koer');
    const pair: QuizItem = { prompt: 'pair', blanks: [{ label: 'a', answer: ' KASS ' }, { label: 'b', answer: 'KOER' }] };
    const repeatedPair: QuizItem = { prompt: 'same answers', blanks: [{ label: 'x', answer: 'kass' }, { label: 'y', answer: 'koer' }] };
    const reversedPair: QuizItem = { prompt: 'reversed', blanks: [{ label: 'a', answer: 'koer' }, { label: 'b', answer: 'kass' }] };
    const items = [first, repeated, different, pair, repeatedPair, reversedPair];
    expect(dedupe(items)).toEqual([first, different, pair, reversedPair]);
    expect(items).toHaveLength(6);
    expect(dedupe(items)[0]).toBe(first);
    expect(dedupe([])).toEqual([]);
  });
});
