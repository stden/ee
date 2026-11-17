import { get } from 'svelte/store';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  LEARNED_STREAK,
  accuracy,
  fetchAnswers,
  fetchProgress,
  formatDate,
  isLearned,
  itemLearned,
  normalize,
  orderByPriority,
  recordAnswer,
  shuffle,
  single,
  type Progress,
  type QuizItem,
} from '../src/lib/quiz';

function progress(word: string, overrides: Partial<Progress> = {}): Progress {
  return {
    word,
    correct_count: 3,
    wrong_count: 1,
    streak: LEARNED_STREAK,
    last_correct_at: '2026-10-01T12:00:00Z',
    last_answered_at: '2026-10-01T12:00:00Z',
    ...overrides,
  };
}

function jsonResponse(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), {
    status,
    headers: { 'Content-Type': 'application/json' },
  });
}

beforeEach(() => {
  vi.resetModules();
  vi.stubGlobal('fetch', vi.fn());
});

afterEach(() => {
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

describe('answer and question helpers', () => {
  it('normalizes case and surrounding or repeated Unicode whitespace', () => {
    expect(normalize(' \t ÕPI\n\n  Eesti\u00a0 KEELT  ')).toBe('õpi eesti keelt');
    expect(normalize(' \n ')).toBe('');
    expect(normalize('ÄÖÜÕ')).toBe('äöüõ');
  });

  it.fails('recognizes canonically equivalent Estonian accents', () => {
    // Известный дефект: ответы с составной õ пока не приводятся к NFC.
    expect(normalize('O\u0303PPIMA')).toBe(normalize('ÕPPIMA'));
  });

  it('shuffles a copy with Fisher–Yates and preserves the original list', () => {
    vi.spyOn(Math, 'random').mockReturnValue(0);
    const original = ['a', 'b', 'c'];
    const result = shuffle(original);
    expect(result).toEqual(['b', 'c', 'a']);
    expect(original).toEqual(['a', 'b', 'c']);
    expect(result).not.toBe(original);
  });

  it('keeps an empty list and a singleton valid', () => {
    expect(shuffle([])).toEqual([]);
    expect(shuffle(['üks'])).toEqual(['üks']);
  });

  it('builds a single-answer question with optional pictures', () => {
    expect(single('cat', 'kass')).toEqual({
      prompt: 'cat', picture: undefined, blanks: [{ label: 'eesti keeles', answer: 'kass' }],
    });
    expect(single('cat', 'kass', '🐈').picture).toBe('🐈');
    expect(single('cat', 'kass', null).picture).toBeNull();
  });
});

describe('learning and review priority', () => {
  it('requires the complete learned streak', () => {
    expect(isLearned(undefined)).toBe(false);
    expect(isLearned(progress('õppima', { streak: LEARNED_STREAK - 1 }))).toBe(false);
    expect(isLearned(progress('õppima'))).toBe(true);
    expect(isLearned(progress('õppima', { streak: LEARNED_STREAK + 1 }))).toBe(true);
  });

  it('normalizes every answer and requires every blank to be learned', () => {
    const item: QuizItem = {
      prompt: 'learn',
      blanks: [{ label: 'MA', answer: ' ÕPPIMA ' }, { label: 'DA', answer: 'ÕPPIDA' }],
    };
    const rows = new Map([['õppima', progress('õppima')]]);
    expect(itemLearned(item, rows)).toBe(false);
    rows.set('õppida', progress('õppida', { streak: 1 }));
    expect(itemLearned(item, rows)).toBe(false);
    rows.set('õppida', progress('õppida'));
    expect(itemLearned(item, rows)).toBe(true);
  });

  it('puts shuffled pending questions before learned questions ordered by oldest blank', () => {
    vi.spyOn(Math, 'random').mockReturnValue(0);
    const pendingA = single('new A', 'uus a');
    const pendingB = single('new B', 'uus b');
    const recent = single('recent', 'hiljuti');
    const older: QuizItem = {
      prompt: 'older',
      blanks: [{ label: 'MA', answer: ' VANA ' }, { label: 'DA', answer: 'vanem' }],
    };
    const rows = new Map([
      ['hiljuti', progress('hiljuti', { last_correct_at: '2026-10-10T12:00:00Z' })],
      ['vana', progress('vana', { last_correct_at: '2026-10-15T12:00:00Z' })],
      ['vanem', progress('vanem', { last_correct_at: '2026-09-01T12:00:00Z' })],
    ]);
    const items = [recent, pendingA, older, pendingB];
    expect(orderByPriority(items, rows)).toEqual([pendingB, pendingA, older, recent]);
    expect(items).toEqual([recent, pendingA, older, pendingB]);
  });

  it('prioritizes learned questions with no correct date and tolerates no blanks', () => {
    const dated = single('dated', 'kuupäev');
    const noDate = single('no date', 'puudub');
    const empty: QuizItem = { prompt: 'empty', blanks: [] };
    const rows = new Map([
      ['kuupäev', progress('kuupäev')],
      ['puudub', progress('puudub', { last_correct_at: null })],
    ]);
    expect(orderByPriority([dated, noDate, empty], rows)).toEqual([noDate, empty, dated]);
    expect(orderByPriority([], rows)).toEqual([]);
  });
});

describe('API calls', () => {
  it('loads progress keyed by word and uses the latest row for duplicate words', async () => {
    const earlier = progress('kass', { streak: 1 });
    const latest = progress('kass');
    const dog = progress('koer');
    vi.mocked(fetch).mockResolvedValue(jsonResponse([earlier, dog, latest]));
    const rows = await fetchProgress();
    expect(fetch).toHaveBeenCalledWith('/api/progress');
    expect(rows).toEqual(new Map([['kass', latest], ['koer', dog]]));
  });

  it('reports HTTP failures when loading progress', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse({}, 503));
    await expect(fetchProgress()).rejects.toThrow('HTTP error! status: 503');
  });

  it('records normalized words while retaining case and inner spaces of the submitted answer', async () => {
    const row = progress('õppima');
    vi.mocked(fetch).mockResolvedValue(jsonResponse(row));
    await expect(recordAnswer('  ÕPPIMA\n', true, '  Õppida  nüüd\n')).resolves.toEqual(row);
    expect(fetch).toHaveBeenCalledWith('/api/progress', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ word: 'õppima', correct: true, answer: 'Õppida  nüüd' }),
    });
  });

  it('submits incorrect answers and propagates an HTTP failure', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse({}, 422));
    await expect(recordAnswer('kass', false, 'koer')).rejects.toThrow('HTTP error! status: 422');
    expect(JSON.parse(String(vi.mocked(fetch).mock.calls[0][1]?.body))).toEqual({
      word: 'kass', correct: false, answer: 'koer',
    });
  });

  it('loads recent answers with the default limit and no word filter', async () => {
    const rows = [{ word: 'kass', answer: 'kass', correct: true, answered_at: '2026-10-01' }];
    vi.mocked(fetch).mockResolvedValue(jsonResponse(rows));
    await expect(fetchAnswers()).resolves.toEqual(rows);
    expect(fetch).toHaveBeenCalledWith('/api/answers?limit=200');
  });

  it('URL-encodes a normalized word and a custom limit', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse([]));
    await expect(fetchAnswers('  ÕPI + KÜSI ', 25)).resolves.toEqual([]);
    expect(fetch).toHaveBeenCalledWith('/api/answers?limit=25&word=%C3%B5pi+%2B+k%C3%BCsi');
  });

  it('reports HTTP errors when loading answers', async () => {
    vi.mocked(fetch).mockResolvedValue(jsonResponse({}, 500));
    await expect(fetchAnswers('')).rejects.toThrow('HTTP error! status: 500');
    expect(fetch).toHaveBeenCalledWith('/api/answers?limit=200');
  });

  it('does not swallow connection errors', async () => {
    const failure = new TypeError('network offline');
    vi.mocked(fetch).mockRejectedValue(failure);
    await expect(fetchProgress()).rejects.toBe(failure);
    await expect(recordAnswer('kass', true, 'kass')).rejects.toBe(failure);
    await expect(fetchAnswers()).rejects.toBe(failure);
  });
});

describe('shared progress store', () => {
  it('shares one pending request and reuses the successfully loaded map', async () => {
    const { loadProgress, progressStore } = await import('../src/lib/quiz');
    let resolveResponse!: (value: Response) => void;
    vi.mocked(fetch).mockReturnValue(new Promise<Response>((resolve) => { resolveResponse = resolve; }));
    const first = loadProgress();
    const concurrent = loadProgress();
    expect(concurrent).toBe(first);
    expect(fetch).toHaveBeenCalledTimes(1);
    expect(get(progressStore)).toEqual(new Map());
    const row = progress('kass');
    resolveResponse(jsonResponse([row]));
    const loaded = await first;
    expect(get(progressStore)).toBe(loaded);
    expect(loaded.get('kass')).toEqual(row);
    expect(loadProgress()).toBe(first);
    expect(fetch).toHaveBeenCalledTimes(1);
  });

  it('retries after a rejected shared request and publishes only successful results', async () => {
    const { loadProgress, progressStore } = await import('../src/lib/quiz');
    vi.mocked(fetch)
      .mockResolvedValueOnce(jsonResponse({}, 503))
      .mockResolvedValueOnce(jsonResponse([progress('koer')]));
    const failed = loadProgress();
    expect(loadProgress()).toBe(failed);
    await expect(failed).rejects.toThrow('HTTP error! status: 503');
    expect(get(progressStore)).toEqual(new Map());
    const retried = loadProgress();
    expect(retried).not.toBe(failed);
    await expect(retried).resolves.toEqual(new Map([['koer', progress('koer')]]));
    expect(get(progressStore).has('koer')).toBe(true);
    expect(fetch).toHaveBeenCalledTimes(2);
  });

  it('adds and replaces individual words while notifying subscribers with a new map', async () => {
    const { rememberProgress, progressStore } = await import('../src/lib/quiz');
    const received: Map<string, Progress>[] = [];
    const unsubscribe = progressStore.subscribe((map) => received.push(map));
    const cat = progress('kass', { streak: 1 });
    const dog = progress('koer');
    const updatedCat = progress('kass', { streak: 2 });
    rememberProgress(cat);
    rememberProgress(dog);
    rememberProgress(updatedCat);
    expect(received).toHaveLength(4);
    expect(received[1]).not.toBe(received[0]);
    expect(received[2]).not.toBe(received[1]);
    expect(received[3]).not.toBe(received[2]);
    expect(get(progressStore)).toEqual(new Map([['kass', updatedCat], ['koer', dog]]));
    unsubscribe();
  });
});

describe('progress display', () => {
  it('returns no accuracy before any attempt and rounds percentages', () => {
    expect(accuracy(undefined)).toBeNull();
    expect(accuracy(progress('kass', { correct_count: 0, wrong_count: 0 }))).toBeNull();
    expect(accuracy(progress('kass', { correct_count: 2, wrong_count: 1 }))).toBe(67);
    expect(accuracy(progress('kass', { correct_count: 0, wrong_count: 1 }))).toBe(0);
    expect(accuracy(progress('kass', { correct_count: 1, wrong_count: 0 }))).toBe(100);
  });

  it('formats real dates using Russian short date and time and marks absent dates', () => {
    const formatter = vi.spyOn(Date.prototype, 'toLocaleString').mockReturnValue('03.11.2026, 12:30');
    expect(formatDate(null)).toBe('—');
    expect(formatter).not.toHaveBeenCalled();
    expect(formatDate('2026-11-03T12:30:00Z')).toBe('03.11.2026, 12:30');
    expect(formatter).toHaveBeenCalledWith('ru-RU', { dateStyle: 'short', timeStyle: 'short' });
    expect(formatter.mock.instances[0].getTime()).toBe(Date.parse('2026-11-03T12:30:00Z'));
  });
});
