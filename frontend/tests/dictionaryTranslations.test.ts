import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor } from '@testing-library/svelte';
import App from '../src/App.svelte';
import B1Vocabulary from '../src/lib/B1Vocabulary.svelte';
import ColorTrainer from '../src/lib/ColorTrainer.svelte';
import VerbTable from '../src/lib/VerbTable.svelte';
import VerbForms from '../src/lib/VerbForms.svelte';
import VerbFormRecall from '../src/lib/VerbFormRecall.svelte';
import GradationTable from '../src/lib/GradationTable.svelte';
import PromptTrainer from '../src/lib/PromptTrainer.svelte';
import { cardItems, gradationItems, verbItems, vocabularyItems, wordItems } from '../src/lib/sources';
import { maDaPictureItems } from '../src/lib/maDaPictureItems';
import { verbForms, verbQuizItems } from '../src/lib/verbForms';
import { progressStore } from '../src/lib/quiz';

const word = { id: 1, word: 'õun', translation: 'apple', ru: 'яблоко', tr: 'elma', difficulty: 'easy', picture: null };
const verb = { id: 1, ma: 'lugema', da: 'lugeda', n: 'loen', en: 'to read', ru: 'читать', tr: 'okumak', highlight: '', picture: null, ma_color: null, da_color: null, n_color: null };
const pair = { id: 1, group: 'test', sg: 's[õ]ber', pl: 's[õ]brad', en: 'friend', ru: 'друг', tr: 'arkadaş', picture: null };
const theme = { theme: 'Kodu', en: 'Home', ru: 'Дом', tr: 'Ev', words: [{ word: 'maja', en: 'house', ru: 'дом', tr: 'ev' }] };

function serve(overrides: Record<string, unknown> = {}) {
  const payloads: Record<string, unknown> = {
    '/api/exercises': [word], '/api/colors': [word], '/api/verbs': [verb],
    '/api/gradation': [pair], '/api/vocabulary': { themes: [theme] }, '/api/progress': [],
    ...overrides,
  };
  vi.stubGlobal('fetch', vi.fn(async (url: string) => new Response(JSON.stringify(payloads[url] ?? []))));
}

beforeEach(() => {
  window.location.hash = '';
  progressStore.set(new Map());
  serve();
});
afterEach(cleanup);

function languageOrder(element: Element | null, expected: string[]) {
  expect(element).not.toBeNull();
  expect([...element!.querySelectorAll('[lang]')].map((node) => `${node.getAttribute('lang')}:${node.textContent?.trim()}`)).toEqual(expected);
}

describe('dictionary translations', () => {
  it('shows the main dictionary word before English, Russian and Turkish', async () => {
    const view = render(App);
    const entry = (await view.findByRole('link', { name: 'õun' })).closest('.exercise-item');
    languageOrder(entry, ['et:õun', 'en:apple', 'ru:яблоко', 'tr:elma']);
    expect(view.getByRole('img', { name: 'apple · яблоко · elma' })).toBeTruthy();
  });

  it('shows B1 theme and word translations in the same language order', async () => {
    const view = render(B1Vocabulary);
    expect(await view.findByRole('option', { name: 'Kodu · Home · Дом · Ev (1)' })).toBeTruthy();
    languageOrder(view.getByRole('heading', { name: 'Kodu · Home · Дом · Ev' }), ['et:Kodu', 'en:Home', 'ru:Дом', 'tr:Ev']);
    languageOrder(view.getByRole('link', { name: 'maja' }).closest('li'), ['et:maja', 'en:house', 'ru:дом', 'tr:ev']);
  });

  it.each([
    ['colors', ColorTrainer, 'õun', ['et:õun', 'en:apple', 'ru:яблоко', 'tr:elma']],
    ['verbs', VerbTable, 'lugema', ['et:lugema', 'et:lugeda', 'et:loen', 'en:to read', 'ru:читать', 'tr:okumak']],
    ['gradation', GradationTable, 'sõber', ['et:sõber', 'et:sõbrad', 'en:friend', 'ru:друг', 'tr:arkadaş']],
  ] as const)('keeps Estonian forms ahead of translations in %s', async (_, component, label, expected) => {
    const view = render(component);
    const estonian = await view.findByText((_, node) => node?.textContent === label, { selector: '[lang="et"]' });
    languageOrder(estonian.closest('tr') ?? estonian.closest('li'), [...expected]);
  });

  it('shows Turkish meanings for every local verb form without changing the tense answers', () => {
    const view = render(VerbForms);
    languageOrder(view.getByRole('link', { name: 'panema' }).closest('tr'), ['et:panema', 'et:panna', 'et:panen', 'et:panin', 'et:pani', 'en:to put', 'ru:класть', 'tr:koymak']);
    expect(verbForms.every((form) => 'tr' in form && typeof form.tr === 'string' && form.tr.length > 0)).toBe(true);
    expect(verbQuizItems(['present'])[0]).toMatchObject({ prompt: 'panema — to put · класть · koymak', blanks: [{ answer: 'panen' }] });
  });

  it('keeps recall answers hidden while showing all three translation hints', async () => {
    const view = render(VerbFormRecall);
    const input = await view.findByRole('textbox', { name: 'verbivorm: to read' });
    const row = input.closest('li');
    languageOrder(row, ['en:to read', 'ru:читать', 'tr:okumak', 'et:']);
    expect(row?.querySelector('.forms')).toBeNull();
    expect(row?.textContent).not.toContain('lugema');
    await fireEvent.input(input, { target: { value: 'lugeda' } });
    expect(row?.querySelector('.forms')?.textContent).toContain('MA: lugema');
  });

  it('accepts older responses without Turkish and omits the missing separator', async () => {
    const { tr, ...legacy } = word;
    serve({ '/api/exercises': [legacy] });
    const view = render(App);
    const entry = (await view.findByRole('link', { name: 'õun' })).closest('.exercise-item');
    languageOrder(entry, ['et:õun', 'en:apple', 'ru:яблоко']);
    expect(entry?.textContent).toContain('apple · яблоко');
    expect(entry?.textContent).not.toMatch(/undefined|яблоко\s*·/);
  });
});

describe('dictionary quiz hints', () => {
  it('passes the complete dictionary translations into generated ChatGPT material', async () => {
    const view = render(PromptTrainer);
    const generate = await view.findByRole('button', { name: 'Сгенерировать промпт' });
    await waitFor(async () => {
      await fireEvent.click(generate);
      expect((view.getByRole('textbox', { name: 'Текст промпта' }) as HTMLTextAreaElement).value).toContain('- MA lugema, DA lugeda, N loen — to read · читать · okumak');
    });
  });

  it('uses EN, RU and TR hints with Estonian confined to answer fields', () => {
    const examples = [
      [wordItems([word])[0], 'apple · яблоко · elma'],
      [verbItems([verb])[0], 'to read · читать · okumak'],
      [gradationItems([pair])[0], 'friend · друг · arkadaş'],
      [vocabularyItems([theme])[0], 'house · дом · ev'],
      [cardItems()[0], 'cat · кошка · kedi'],
      [maDaPictureItems([verb])[0], 'Ma tahan ___ · to read · читать · okumak'],
    ] as const;
    for (const [item, prompt] of examples) {
      expect(item.prompt).toBe(prompt);
      for (const blank of item.blanks) expect(item.prompt).not.toContain(blank.answer);
    }
  });

  it('keeps older API hints usable with no undefined translations', () => {
    const { tr: wordTr, ...oldWord } = word;
    const { tr: verbTr, ...oldVerb } = verb;
    const { tr: pairTr, ...oldPair } = pair;
    const oldTheme = { ...theme, words: theme.words.map(({ tr, ...entry }) => entry) };
    expect(wordItems([oldWord])[0].prompt).toBe('apple · яблоко');
    expect(verbItems([oldVerb])[0].prompt).toBe('to read · читать');
    expect(gradationItems([oldPair])[0].prompt).toBe('friend · друг');
    expect(vocabularyItems([oldTheme])[0].prompt).toBe('house · дом');
    expect(maDaPictureItems([oldVerb])[0].prompt).toBe('Ma tahan ___ · to read · читать');
  });
});
