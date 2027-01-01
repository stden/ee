import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  buildPrompt,
  exercisesFor,
  exercisesWord,
  MAX_COUNT,
  pickSample,
  sourceLines,
} from '../src/lib/chatgptPrompt';
import { createEstonianRecognition } from '../src/lib/estonianSpeech';
import { dialogueLines, normalizeSentence, segments } from '../src/lib/readingDialogue';
import {
  categories,
  categoryLabels,
  collectWordCards,
  normalizeEstonianAnswer,
  words,
} from '../src/lib/wordCards';
import { baseWordIllustration, wordIllustration } from '../src/lib/wordIllustrations';

afterEach(() => {
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe('chatgptPrompt module', () => {
  const data = {
    verbs: [
      { ma: 'lugema', da: 'lugeda', n: 'loen', en: 'to read', ru: 'читать', tr: 'okumak' },
      { ma: 'töötama', da: 'töötada', n: 'töötan', en: 'to work' },
    ],
    words: [{ word: 'kass', en: 'cat', ru: 'кошка', tr: 'kedi' }],
    dialogue: ['Tere!', 'Kas tõesti?'],
  };

  it('returns allowed exercise kinds and formatted source lines', () => {
    expect(exercisesFor('verbs')).toEqual(['gap', 'translate', 'ma-da']);
    expect(exercisesFor('words')).toEqual(['gap', 'translate']);
    expect(exercisesFor('dialogue')).toEqual(['dialogue']);

    expect(sourceLines('verbs', data)).toEqual([
      '- MA lugema, DA lugeda, N loen — to read · читать · okumak',
      '- MA töötama, DA töötada, N töötan — to work',
    ]);
    expect(sourceLines('words', data)).toEqual(['- kass — cat · кошка · kedi']);
    expect(sourceLines('dialogue', data)).toEqual(['- Tere!', '- Kas tõesti?']);
  });

  it('shuffles samples, formats Russian plural forms, and validates prompt options', () => {
    expect(pickSample([1, 2, 3], 2)).toHaveLength(2);
    expect(pickSample([1, 2, 3], 2, () => 0)).toEqual([2, 3]);
    expect(pickSample([1, 2], 50)).toHaveLength(2);

    expect(exercisesWord(1)).toBe('упражнение');
    expect(exercisesWord(21)).toBe('упражнение');
    expect(exercisesWord(2)).toBe('упражнения');
    expect(exercisesWord(24)).toBe('упражнения');
    expect(exercisesWord(5)).toBe('упражнений');
    expect(exercisesWord(11)).toBe('упражнений');
    expect(exercisesWord(12)).toBe('упражнений');

    const builtDefault = buildPrompt({ source: 'dialogue', exercise: 'dialogue', count: 100 }, data);
    expect(builtDefault).toContain('Составь 2 упражнения');

    const builtClamped = buildPrompt({ source: 'verbs', exercise: 'ma-da', count: 0 }, data, () => 0.5);
    expect(builtClamped).toContain('Составь 1 упражнение');
    expect(MAX_COUNT).toBe(20);

    expect(() => buildPrompt({ source: 'words', exercise: 'ma-da', count: 1 }, data)).toThrow(/не подходит/);
    expect(() =>
      buildPrompt({ source: 'words', exercise: 'gap', count: 1 }, { ...data, words: [] }),
    ).toThrow(/пока нет строк/);
  });
});

describe('estonianSpeech module', () => {
  it('returns null when window or Web Speech API is absent', () => {
    expect(createEstonianRecognition({ onResult: vi.fn(), onError: vi.fn(), onEnd: vi.fn() })).toBeNull();

    vi.stubGlobal('window', undefined);
    expect(createEstonianRecognition({ onResult: vi.fn(), onError: vi.fn(), onEnd: vi.fn() })).toBeNull();
  });

  it('wraps webkitSpeechRecognition and dispatches final results, errors, and end events', () => {
    const start = vi.fn();
    const abort = vi.fn();
    let instance!: {
      lang: string;
      continuous: boolean;
      interimResults: boolean;
      maxAlternatives: number;
      onresult: ((e: { resultIndex: number; results: ArrayLike<ArrayLike<{ transcript: string }> & { isFinal: boolean }> }) => void) | null;
      onerror: ((e: { error: string }) => void) | null;
      onend: (() => void) | null;
      start: typeof start;
      abort: typeof abort;
    };

    class MockWebkitRecognition {
      lang = '';
      continuous = true;
      interimResults = true;
      maxAlternatives = 1;
      onresult = null;
      onerror = null;
      onend = null;
      start = start;
      abort = abort;
      constructor() {
        instance = this;
      }
    }

    vi.stubGlobal('webkitSpeechRecognition', MockWebkitRecognition);
    const onResult = vi.fn();
    const onError = vi.fn();
    const onEnd = vi.fn();

    const api = createEstonianRecognition({ onResult, onError, onEnd })!;
    expect(api).not.toBeNull();
    expect(instance.lang).toBe('et-EE');
    expect(instance.continuous).toBe(false);
    expect(instance.interimResults).toBe(false);
    expect(instance.maxAlternatives).toBe(3);

    api.start();
    api.abort();
    expect(start).toHaveBeenCalledTimes(1);
    expect(abort).toHaveBeenCalledTimes(1);

    const interim = Object.assign([{ transcript: 'ei' }], { isFinal: false });
    const final = Object.assign([{ transcript: 'jah' }, { transcript: 'ja' }], { isFinal: true });
    instance.onresult?.({ resultIndex: 0, results: [interim, final] });
    expect(onResult).toHaveBeenCalledWith(['jah', 'ja']);

    instance.onerror?.({ error: 'aborted' });
    expect(onError).not.toHaveBeenCalled();

    instance.onerror?.({ error: 'not-allowed' });
    expect(onError).toHaveBeenLastCalledWith('Разрешите доступ к микрофону в настройках браузера.');

    instance.onerror?.({ error: 'unknown-code' });
    expect(onError).toHaveBeenLastCalledWith('Не удалось распознать речь. Попробуйте ещё раз.');

    instance.onend?.();
    expect(onEnd).toHaveBeenCalledTimes(1);
  });
});

describe('readingDialogue module', () => {
  it('normalizes Estonian dialogue lines and splits marked, unmarked, and missing marks', () => {
    expect(normalizeSentence('  Ära siis aita, kui sa selline oled... ')).toBe(
      'ära siis aita kui sa selline oled',
    );
    expect(segments(dialogueLines[0])).toEqual([{ text: dialogueLines[0].et }]);
    const marked = segments(dialogueLines[5]);
    expect(marked).toHaveLength(3);
    expect(marked[1].color).toBe('magenta');
    expect(segments({ et: 'Tere!', mark: { text: 'puudub', color: 'blue' } })).toEqual([{ text: 'Tere!' }]);
  });
});

describe('wordCards and wordIllustrations modules', () => {
  it('parses CSV sheets, merges plural forms without overwriting, and rejects invalid CSV', () => {
    expect(categories).toContain('Все слова');
    expect(categoryLabels['Все слова']).toContain('Kõik sõnad');
    expect(words).toHaveLength(16);
    expect(normalizeEstonianAnswer(' O\u0303un! ')).toBe('õun');

    const sheetAinsus = 'word,plural,en,ru,tr\ninimene,inimesed,human,"человек, ""люди""",insan\ntundmatu,tundmatud,unknown,неизвестный,bilinmeyen\r\n';
    const sheetOther = 'word,plural,en,ru,tr\nkass,kassid,cat,кошка,kedi\ninimene,IGNORED,human,человек,insan\n';
    const collected = collectWordCards({
      'ainsus-mitmus': sheetAinsus,
      anatoomia: sheetOther,
      transport: 'word,plural,en,ru,tr\n',
      loodus: 'word,plural,en,ru,tr\n',
    });

    const inimene = collected.find((c) => c.word === 'inimene');
    expect(inimene?.picture).toBe('ainsus-inimene');
    expect(inimene?.plural).toBe('inimesed');

    const tundmatu = collected.find((c) => c.word === 'tundmatu');
    expect(tundmatu?.picture).toBe('person');

    const kass = collected.find((c) => c.word === 'kass');
    expect(kass?.plural).toBe('kassid');
    expect(kass?.categories).toContain('Анатомия');

    expect(() =>
      collectWordCards({
        'ainsus-mitmus': 'word,plural,en,ru,tr\n"unterminated',
        anatoomia: '',
        transport: '',
        loodus: '',
      }),
    ).toThrow(/Не удалось прочитать CSV/);
  });

  it('covers homonyms, meeldib sentence patterns, and missing illustrations', () => {
    expect(baseWordIllustration('kurk', 'cucumber')).toEqual({ icon: 'cucumber' });
    expect(baseWordIllustration('kurk', 'throat')).toEqual({ icon: 'throat' });
    expect(baseWordIllustration('vastuvõtt', 'doctor appointment')).toEqual({ icon: 'doctor' });
    expect(baseWordIllustration('vastuvõtt', 'hotel reception')).toEqual({ icon: 'building', badge: '1' });
    expect(baseWordIllustration('teha', 'take pictures with phone')).toEqual({ icon: 'camera' });
    expect(baseWordIllustration('mulle meeldib õun')).toEqual({ icon: 'apple' });
    expect(baseWordIllustration('mulle ei meeldi õun')).toEqual({ icon: 'apple', badge: '×' });
    expect(baseWordIllustration('mulle ei meeldi tundmatu_xyz')).toBeUndefined();
    expect(wordIllustration('lugeda')?.icon).toBeTruthy();
    expect(wordIllustration('tundmatu_xyz')).toBeUndefined();
  });
});
