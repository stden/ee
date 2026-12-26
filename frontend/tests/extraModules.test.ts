import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, render, screen, waitFor } from '@testing-library/svelte';
import { NUMBER_POOL, numberToEstonian } from '../src/lib/numbers';
import { pronounCases, pronounRows } from '../src/lib/externalCasePronouns';
import { pastSentences, templateParts } from '../src/lib/pastSentences';
import { progressStore } from '../src/lib/quiz';
import Accuracy from '../src/lib/Accuracy.svelte';
import ColorTrainer from '../src/lib/ColorTrainer.svelte';
import NumberTrainer from '../src/lib/NumberTrainer.svelte';
import ProgressTable from '../src/lib/ProgressTable.svelte';
import SectionNavigation from '../src/lib/SectionNavigation.svelte';

describe('additional Estonian modules and components', () => {
  const fetchMock = vi.fn();

  beforeEach(() => {
    fetchMock.mockReset();
    progressStore.set(new Map());
    vi.stubGlobal('fetch', fetchMock);
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
  });

  it('converts numbers 0..1000 to Estonian and validates range errors', () => {
    expect(numberToEstonian(0)).toBe('null');
    expect(numberToEstonian(7)).toBe('seitse');
    expect(numberToEstonian(14)).toBe('neliteist');
    expect(numberToEstonian(40)).toBe('nelikümmend');
    expect(numberToEstonian(42)).toBe('nelikümmend kaks');
    expect(numberToEstonian(100)).toBe('sada');
    expect(numberToEstonian(105)).toBe('sada viis');
    expect(numberToEstonian(365)).toBe('kolmsada kuuskümmend viis');
    expect(numberToEstonian(1000)).toBe('tuhat');
    expect(() => numberToEstonian(-1)).toThrow(RangeError);
    expect(() => numberToEstonian(1001)).toThrow(RangeError);
    expect(() => numberToEstonian(1.5)).toThrow(RangeError);
    expect(NUMBER_POOL).toContain(1000);
  });

  it('provides external case pronoun table and past sentence template parts', () => {
    expect(pronounCases.map((c) => c.id)).toEqual(['le', 'l', 'lt', 'ga', 'ta']);
    expect(pronounRows.length).toBe(7);
    expect(pastSentences.length).toBeGreaterThanOrEqual(7);
    expect(templateParts('Millest sa {0}, kui sa {1} väike?')).toEqual([
      { text: 'Millest sa ' },
      { blank: 0 },
      { text: ', kui sa ' },
      { blank: 1 },
      { text: ' väike?' },
    ]);
    expect(templateParts('{0}')).toEqual([{ blank: 0 }]);
  });

  it('renders Accuracy thresholds (good, mid, bad, none) and handles load error', async () => {
    fetchMock.mockRejectedValue(new Error('offline'));
    progressStore.set(
      new Map([
        ['hea', { word: 'hea', correct_count: 4, wrong_count: 1, streak: 4, last_correct_at: null, last_answered_at: '2026-12-20T00:00:00Z' }],
        ['keskmine', { word: 'keskmine', correct_count: 1, wrong_count: 1, streak: 1, last_correct_at: null, last_answered_at: '2026-12-20T00:00:00Z' }],
        ['halb', { word: 'halb', correct_count: 1, wrong_count: 3, streak: 0, last_correct_at: null, last_answered_at: '2026-12-20T00:00:00Z' }],
      ]),
    );

    const { rerender } = render(Accuracy, { word: 'hea' });
    expect(screen.getByText('80%').classList.contains('good')).toBe(true);

    await rerender({ word: 'keskmine' });
    expect(screen.getByText('50%').classList.contains('mid')).toBe(true);

    await rerender({ word: 'halb' });
    expect(screen.getByText('25%').classList.contains('bad')).toBe(true);

    await rerender({ word: 'tundmatu' });
    expect(screen.queryByTitle('Correct answers · Верных ответов')).toBeNull();
  });

  it('renders SectionNavigation active state and fallback', async () => {
    const { rerender } = render(SectionNavigation, { hash: '#arvud' });
    const link = screen.getByRole('link', { name: 'Arvud' });
    expect(link.getAttribute('aria-current')).toBe('page');

    await rerender({ hash: '#unknown-section' });
    expect(screen.getByRole('link', { name: 'Harjutused' }).getAttribute('aria-current')).toBe('page');
  });

  it('renders NumberTrainer reference list and quiz', () => {
    fetchMock.mockResolvedValue(Response.json([]));
    render(NumberTrainer);
    expect(screen.getByRole('heading', { name: /Arvud · Numbers/ })).toBeTruthy();
    expect(screen.getByText('tuhat')).toBeTruthy();
  });

  it('renders ColorTrainer with loaded colors and error fallback', async () => {
    fetchMock.mockResolvedValueOnce(
      Response.json([
        { id: 1, word: 'punane', translation: 'red', ru: 'красный', tr: 'kırmızı', picture: '#dc2626' },
      ]),
    );
    fetchMock.mockResolvedValue(Response.json([]));

    const first = render(ColorTrainer);
    await waitFor(() => expect(screen.getByText('punane')).toBeTruthy());
    first.unmount();

    fetchMock.mockRejectedValueOnce(new Error('HTTP 503'));
    render(ColorTrainer);
    expect(await screen.findByText(/Failed to fetch colors: HTTP 503/)).toBeTruthy();
  });

  it('renders ProgressTable empty, populated, and error states', async () => {
    fetchMock.mockResolvedValueOnce(Response.json([]));
    fetchMock.mockResolvedValueOnce(Response.json([]));
    const emptyRender = render(ProgressTable);
    expect(await screen.findByText(/Пока нет ответов/)).toBeTruthy();
    emptyRender.unmount();

    fetchMock.mockResolvedValueOnce(
      Response.json([
        {
          word: 'tere',
          attempts: 3,
          correct: 3,
          correct_count: 3,
          wrong_count: 0,
          streak: 3,
          last_correct_at: '2026-12-20T10:00:00Z',
        },
        {
          word: 'kass',
          attempts: 0,
          correct: 0,
          correct_count: 0,
          wrong_count: 0,
          streak: 0,
          last_correct_at: null,
        },
      ]),
    );
    fetchMock.mockResolvedValueOnce(
      Response.json([
        { answered_at: '2026-12-20T10:00:00Z', word: 'tere', answer: 'tere', correct: true },
        { answered_at: '2026-12-20T09:00:00Z', word: 'kass', answer: '', correct: false },
      ]),
    );
    const popRender = render(ProgressTable);
    expect(await screen.findByText(/Выучено:/)).toBeTruthy();
    expect(screen.getByText('∅')).toBeTruthy();
    popRender.unmount();

    fetchMock.mockRejectedValueOnce(new Error('DB down'));
    fetchMock.mockResolvedValueOnce(Response.json([]));
    render(ProgressTable);
    expect(await screen.findByText(/Failed to fetch progress: DB down/)).toBeTruthy();
  });
});
