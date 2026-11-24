import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, waitFor, within } from '@testing-library/svelte';
import MaDaTrainer from '../src/lib/MaDaTrainer.svelte';
import MaDaPictureTrainer from '../src/lib/MaDaPictureTrainer.svelte';
import MaDaInfographic from '../src/lib/MaDaInfographic.svelte';
import VerbFormRecall from '../src/lib/VerbFormRecall.svelte';
import { maDaPictureItems } from '../src/lib/maDaPictureItems';
import { meeldibItems } from '../src/lib/meeldibItems';
import { progressStore } from '../src/lib/quiz';
import type { Verb } from '../src/lib/sources';

const expectedMeeldib = [
  ['read', 'lugeda', 'paksu romaani'],
  ['wake up', 'ärgata', 'vara/hilja'],
  ['work', 'töötada', 'kodukontoris'],
  ['drink', 'juua', 'kanget kohvi'],
  ['wait', 'oodata', 'kedagi'],
  ['meet', 'kohtuda', 'töökaaslastega'],
  ['sit', 'istuda', 'öösel netis'],
  ['eat', 'süüa', 'midagi eksootilist'],
  ['go, visit', 'käia', 'turul'],
  ['clean', 'koristada', 'kodu'],
  ['watch', 'vaadata', 'seebiseriaale'],
  ['exercise', 'treenida', 'jõusaalis'],
  ['walk', 'jalutada', 'surnuaias'],
  ['show', 'näidata', 'sõbrale oma puhkuse fotosid'],
  ['go, visit', 'käia', 'poodides'],
  ['call', 'helistada', 'sõpradele'],
  ['get', 'saada', 'kingitusi'],
  ['travel', 'reisida', 'suure pagasiga'],
  ['drink', 'juua', 'igal õhtul klaas veini'],
  ['talk', 'rääkida', 'palju ülemusega'],
  ['listen', 'kuulata', 'muusikat'],
  ['eat', 'süüa', 'uhkes restoranis'],
  ['say', 'öelda', 'midagi eesti keeles'],
  ['think', 'mõelda', 'elust'],
  ['dream', 'unistada', 'suurest rahast'],
  ['study', 'õppida', 'XXX keelt'],
  ['help', 'aidata', 'kedagi'],
  ['be late', 'hilineda', 'tööle'],
  ['take pictures', 'teha', 'pilte telefoniga'],
  ['swim', 'ujuda', 'külmas vees'],
  ['go', 'minna', 'vara magama'],
];

function verb(id: number, forms: [string, string, string], en: string, picture: string | null = null, level?: string, tr?: string): Verb {
  return { id, ma: forms[0], da: forms[1], n: forms[2], en, ru: en, tr, level, picture, highlight: '', ma_color: null, da_color: null, n_color: null };
}

const go = verb(1, ['minema', 'minna', 'lähen'], 'go', '🚶');
const eat = verb(2, ['sööma', 'süüa', 'söön'], 'eat', '🍽️');

function jsonResponse(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), { status, headers: { 'Content-Type': 'application/json' } });
}

function serveVerbs(verbs: Verb[]) {
  const fetchMock = vi.fn(async (url: string, options?: RequestInit) => {
    if (url === '/api/verbs') return jsonResponse(verbs);
    if (url.startsWith('/api/answers?')) return jsonResponse([]);
    if (url === '/api/progress' && options?.method === 'POST') {
      const answer = JSON.parse(options.body as string);
      return jsonResponse({ word: answer.word, correct_count: Number(answer.correct), wrong_count: Number(!answer.correct), streak: Number(answer.correct), last_correct_at: null, last_answered_at: '2026-11-03T12:00:00Z' });
    }
    if (url === '/api/progress') return jsonResponse([]);
    throw new Error(`Unexpected request: ${url}`);
  });
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

beforeEach(() => {
  progressStore.set(new Map());
  vi.spyOn(Math, 'random').mockReturnValue(0.999999);
});

afterEach(() => cleanup());

describe('MA/DA sentence trainer', () => {
  it('preserves all 31 meeldib prompts, DA answers and sentence endings', () => {
    expect(meeldibItems.map(({ en, answers, rest }) => [en, answers[0], rest])).toEqual(expectedMeeldib);
    expect(meeldibItems.every(({ answers }) => answers.length === 1)).toBe(true);
  });

  it('accepts the prescribed form for all five rules and all 31 meeldib sentences', async () => {
    const fetchMock = serveVerbs([]);
    const view = render(MaDaTrainer);
    expect(view.getByRole('heading', { name: 'Treening: MA või DA infinitiiv · MA или DA инфинитив' })).toBeTruthy();
    const expectedSentences = [
      ['Ma tahan ___ (work)', 'töötada'],
      ['Ma oskan ___ (write)', 'kirjutada'],
      ['Ma pean ___ (work)', 'töötama'],
      ['Ma hakkan ___ (write)', 'kirjutama'],
      ['Ma lähen ___ (play)', 'mängima'],
      ...expectedMeeldib.map(([en, answer, rest]) => [`Mulle meeldib ___ ${rest}. (${en})`, answer]),
    ];

    for (const [prompt, answer] of expectedSentences) {
      expect(await view.findByText(prompt)).toBeTruthy();
      await fireEvent.input(view.getByRole('textbox'), { target: { value: answer } });
      await fireEvent.click(view.getByRole('button', { name: 'Kontrolli' }));
      expect(await view.findByText('Õige!')).toBeTruthy();
      expect(view.getByRole('link', { name: answer })).toBeTruthy();
      await fireEvent.click(view.getByRole('button', { name: 'Edasi' }));
    }

    expect(view.getByText('Valmis! Skoor: 36 / 36 · Learned · Выучено: 0 / 36')).toBeTruthy();
    const attempts = fetchMock.mock.calls.filter(([, options]) => options?.method === 'POST');
    expect(attempts).toHaveLength(36);
    expect(attempts.map(([, options]) => JSON.parse(options!.body as string).correct)).toEqual(Array(36).fill(true));
  });
});

describe('MA/DA picture trainer', () => {
  it('builds both contextual questions for verbs with SVG scenes, including those without emoji', () => {
    expect(maDaPictureItems([go, verb(3, ['olema', 'olla', 'olen'], 'be'), eat, verb(4, ['tegema', 'teha', 'teen'], 'do', '')])).toEqual([
      { prompt: 'Ma tahan ___ · go · go', picture: '🚶', blanks: [{ label: 'eesti keeles', answer: 'minna' }] },
      { prompt: 'Ma hakkan ___ · go · go', picture: '🚶', blanks: [{ label: 'eesti keeles', answer: 'minema' }] },
      { prompt: 'Ma tahan ___ · be · be', picture: null, blanks: [{ label: 'eesti keeles', answer: 'olla' }] },
      { prompt: 'Ma hakkan ___ · be · be', picture: null, blanks: [{ label: 'eesti keeles', answer: 'olema' }] },
      { prompt: 'Ma tahan ___ · eat · eat', picture: '🍽️', blanks: [{ label: 'eesti keeles', answer: 'süüa' }] },
      { prompt: 'Ma hakkan ___ · eat · eat', picture: '🍽️', blanks: [{ label: 'eesti keeles', answer: 'sööma' }] },
      { prompt: 'Ma tahan ___ · do · do', picture: '', blanks: [{ label: 'eesti keeles', answer: 'teha' }] },
      { prompt: 'Ma hakkan ___ · do · do', picture: '', blanks: [{ label: 'eesti keeles', answer: 'tegema' }] },
    ]);
    expect(maDaPictureItems([])).toEqual([]);
  });

  it('shows loading until verbs arrive, then checks irregular DA and MA forms with their pictures', async () => {
    const regularFetch = serveVerbs([go, eat]);
    let resolveVerbs!: (response: Response) => void;
    const pendingVerbs = new Promise<Response>((resolve) => { resolveVerbs = resolve; });
    regularFetch.mockImplementationOnce(() => pendingVerbs);
    const view = render(MaDaPictureTrainer);
    expect(view.getByText('Laen verbe...')).toBeTruthy();
    resolveVerbs(jsonResponse([go, eat]));
    expect(await view.findByRole('heading', { name: 'Treening: MA või DA pildiga · MA или DA с картинками' })).toBeTruthy();

    for (const [prompt, answer, icon] of [
      ['Ma tahan ___ · go · go', 'minna', 'walk'],
      ['Ma hakkan ___ · go · go', 'minema', 'walk'],
      ['Ma tahan ___ · eat · eat', 'süüa', 'eat'],
      ['Ma hakkan ___ · eat · eat', 'sööma', 'eat'],
    ]) {
      expect(await view.findByText(prompt)).toBeTruthy();
      expect(view.getByRole('img', { name: prompt }).querySelector('img')?.getAttribute('src')).toContain(`/word-pictures/${icon}.webp`);
      await fireEvent.input(view.getByRole('textbox'), { target: { value: answer } });
      await fireEvent.click(view.getByRole('button', { name: 'Kontrolli' }));
      expect(await view.findByText('Õige!')).toBeTruthy();
      await fireEvent.click(view.getByRole('button', { name: 'Edasi' }));
    }
    expect(view.getByText('Valmis! Skoor: 4 / 4 · Learned · Выучено: 0 / 4')).toBeTruthy();
  });

  it('uses a drawn scene when a verb has no legacy emoji', async () => {
    serveVerbs([verb(3, ['olema', 'olla', 'olen'], 'be')]);
    const view = render(MaDaPictureTrainer);
    expect(await view.findByRole('textbox')).toBeTruthy();
    expect(view.getByRole('img', { name: 'Ma tahan ___ · be · be' }).querySelector('img')?.getAttribute('src')).toContain('/word-pictures/person.webp');
    expect(view.getByText('1 / 2 · Skoor: 0 · Learned · Выучено: 0 / 2')).toBeTruthy();
  });

  it.fails('known defect: a successful empty verb response must stop showing loading', async () => {
    serveVerbs([]);
    const view = render(MaDaPictureTrainer);
    await waitFor(() => expect(view.queryByText('Laen verbe...')).toBeNull(), { timeout: 100 });
  });

  it.each([
    ['network rejection', () => Promise.reject(new Error('offline')), 'Failed to fetch verbs: offline'],
    ['HTTP failure', () => Promise.resolve(jsonResponse({}, 503)), 'Failed to fetch verbs: HTTP error! status: 503'],
  ] as const)('reports %s instead of opening a quiz', async (_, response, message) => {
    vi.stubGlobal('fetch', vi.fn(response));
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    const view = render(MaDaPictureTrainer);
    expect(await view.findByText(message)).toBeTruthy();
    expect(error).toHaveBeenCalledWith(message);
    expect(view.queryByText('Laen verbe...')).toBeNull();
    expect(view.queryByRole('textbox')).toBeNull();
  });
});

describe('verb form recall', () => {
  it('loads forms and recognises MA, irregular DA, N, whitespace, uppercase and Cyrillic Ы', async () => {
    serveVerbs([go, eat, verb(3, ['ootama', 'oodata', 'ootan'], 'wait'), verb(4, ['ära minema', 'ära minna', 'ära lähen'], 'leave')]);
    const view = render(VerbFormRecall);
    expect(view.getByText('Laen verbe...')).toBeTruthy();
    const input = await view.findByRole('textbox', { name: 'verbivorm: go' });
    const row = input.closest('li')!;
    expect(row.querySelector('.forms')).toBeNull();

    await fireEvent.focusIn(view.getByRole('heading'));
    for (const [answer, expectedForm] of [['  MINEMA  ', 'MA'], [' MINNA ', 'DA'], ['LÄHEN', 'N']]) {
      await fireEvent.input(input, { target: { value: answer } });
      expect(within(row).getByText('minema')).toBeTruthy();
      expect(within(row).getByText('minna')).toBeTruthy();
      expect(within(row).getByText('lähen')).toBeTruthy();
      expect(row.querySelector('.matched')?.textContent).toBe(`${expectedForm}: ${expectedForm === 'MA' ? 'minema' : expectedForm === 'DA' ? 'minna' : 'lähen'}`);
    }
    await fireEvent.input(input, { target: { value: 'minema?' } });
    expect(row.querySelector('.forms')).toBeNull();
    await fireEvent.input(input, { target: { value: '   ' } });
    expect(row.querySelector('.forms')).toBeNull();

    const waiting = view.getByRole('textbox', { name: 'verbivorm: wait' });
    await fireEvent.input(waiting, { target: { value: ' ЫЫTAMA ' } });
    expect(waiting.closest('li')!.querySelector('.matched')?.textContent).toBe('MA: ootama');
    const leaving = view.getByRole('textbox', { name: 'verbivorm: leave' });
    await fireEvent.input(leaving, { target: { value: '  ÄRA   MINNA  ' } });
    expect(leaving.closest('li')!.querySelector('.matched')?.textContent).toBe('DA: ära minna');
  });

  it('updates its bound value when special-letter buttons edit the focused field', async () => {
    serveVerbs([eat]);
    const view = render(VerbFormRecall);
    const input = await view.findByRole('textbox', { name: 'verbivorm: eat' }) as HTMLInputElement;
    await fireEvent.focusIn(input);
    await fireEvent.input(input, { target: { value: 'sa' } });
    input.setSelectionRange(1, 1);
    await fireEvent.click(view.getByRole('button', { name: 'ü' }));
    await fireEvent.click(view.getByRole('button', { name: 'ü' }));
    expect(input.value).toBe('süüa');
    expect(input.closest('li')!.querySelector('.matched')?.textContent).toBe('DA: süüa');
  });

  it.fails('known defect: a successful empty recall response must stop showing loading', async () => {
    serveVerbs([]);
    const view = render(VerbFormRecall);
    await waitFor(() => expect(view.queryByText('Laen verbe...')).toBeNull(), { timeout: 100 });
  });

  it.each([
    ['network rejection', () => Promise.reject(new Error('offline')), 'Failed to fetch verbs: offline'],
    ['HTTP failure', () => Promise.resolve(jsonResponse({}, 500)), 'Failed to fetch verbs: HTTP error! status: 500'],
  ] as const)('reports %s with no answer inputs', async (_, response, message) => {
    vi.stubGlobal('fetch', vi.fn(response));
    const error = vi.spyOn(console, 'error').mockImplementation(() => {});
    const view = render(VerbFormRecall);
    expect(await view.findByText(message)).toBeTruthy();
    expect(error).toHaveBeenCalledWith(message);
    expect(view.queryByRole('textbox')).toBeNull();
  });

  it('filters by level and search query and paginates results', async () => {
    const manyVerbs: Verb[] = Array.from({ length: 25 }, (_, i) =>
      verb(
        i + 1,
        [`verb${i + 1}ma`, `verb${i + 1}da`, `verb${i + 1}n`],
        `meaning ${i + 1}`,
        null,
        i % 2 === 0 ? 'A1' : 'B1',
        i === 0 ? 'gitmek' : undefined,
      ),
    );
    serveVerbs(manyVerbs);
    const view = render(VerbFormRecall);

    await view.findByRole('textbox', { name: 'verbivorm: meaning 1' });
    expect(view.getAllByRole('textbox')).toHaveLength(20);
    expect(view.getByText('1 / 2 (25)')).toBeTruthy();

    await fireEvent.click(view.getByRole('button', { name: /Järgmine/ }));
    expect(view.getAllByRole('textbox')).toHaveLength(5);
    expect(view.getByText('2 / 2 (25)')).toBeTruthy();

    await fireEvent.click(view.getByRole('button', { name: /Eelmine/ }));
    expect(view.getAllByRole('textbox')).toHaveLength(20);

    await fireEvent.click(view.getByRole('button', { name: 'B1' }));
    expect(view.getAllByRole('textbox')).toHaveLength(12);
    expect(view.queryByRole('navigation', { name: /Leheküljed/ })).toBeNull();

    await fireEvent.click(view.getByRole('button', { name: 'Kõik' }));
    const search = view.getByRole('searchbox', { name: /Otsi verbi/ });
    await fireEvent.input(search, { target: { value: 'gitmek' } });
    expect(view.getAllByRole('textbox')).toHaveLength(1);
    expect(view.getByRole('textbox', { name: 'verbivorm: meaning 1' })).toBeTruthy();

    await fireEvent.input(search, { target: { value: 'zzzzzz' } });
    expect(view.getByText('Ühtegi sobivat verbi ei leitud.')).toBeTruthy();

    await fireEvent.input(search, { target: { value: '' } });
    expect(view.getAllByRole('textbox')).toHaveLength(20);
  });
});

it('explains both infinitives with all forms, examples, corrections and irregular DA reminders', () => {
  const view = render(MaDaInfographic);
  expect(view.getByRole('img', { name: 'Схема: какой инфинитив стоит после глагола' })).toBeTruthy();
  expect(view.getByRole('heading', { name: 'MA-infinitive · MA-инфинитив (-ma)' })).toBeTruthy();
  expect(view.getByRole('heading', { name: 'DA-infinitive · DA-инфинитив (-da)' })).toBeTruthy();
  expect(Array.from(view.container.querySelectorAll('.chip'), (chip) => chip.textContent)).toEqual(['elama', 'kirjutama', 'töötama', 'mängima', 'elada', 'kirjutada', 'töötada', 'mängida']);
  expect(Array.from(view.container.querySelectorAll('.card li [lang="et"]'), (example) => example.textContent)).toEqual(['Ma lähen mängima.', 'Ma pean töötama.', 'Ma hakkan kirjutama.', 'Ma tahan töötada.', 'Ma oskan kirjutada.', 'Mulle meeldib elada suures linnas.']);
  expect(Array.from(view.container.querySelectorAll('.mistakes li'), (mistake) => mistake.textContent)).toEqual(['Ma tahan töötama → Ma tahan töötada', 'Ma pean töötada → Ma pean töötama']);
  expect(view.getByText(/minema → minna, sööma → süüa, tegema → teha/)).toBeTruthy();
  expect(view.getByText('Mul on vaja minna. Mul tuleb minna.')).toBeTruthy();
});
