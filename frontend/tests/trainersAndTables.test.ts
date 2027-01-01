import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import Counter from '../src/lib/Counter.svelte';
import VerbFormHighlight from '../src/lib/VerbFormHighlight.svelte';
import VocabularyPicture from '../src/lib/VocabularyPicture.svelte';
import WordPicture from '../src/lib/WordPicture.svelte';
import SectionNavigation from '../src/lib/SectionNavigation.svelte';
import WordTrainer from '../src/lib/WordTrainer.svelte';
import VerbTrainer from '../src/lib/VerbTrainer.svelte';
import VerbForms from '../src/lib/VerbForms.svelte';
import VerbTable from '../src/lib/VerbTable.svelte';
import GradationTable from '../src/lib/GradationTable.svelte';
import B1Vocabulary from '../src/lib/B1Vocabulary.svelte';
import AllWordsTrainer from '../src/lib/AllWordsTrainer.svelte';
import MeeldibExercises from '../src/lib/MeeldibExercises.svelte';
import MeeldibForm from '../src/lib/MeeldibForm.svelte';
import MeeldibSentenceTrainer from '../src/lib/MeeldibSentenceTrainer.svelte';
import PastSentences from '../src/lib/PastSentences.svelte';
import { progressStore } from '../src/lib/quiz';

function deferredResponse<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((res) => {
    resolve = res;
  });
  return { promise, resolve };
}

describe('small visual widgets and navigation', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('increments Counter on click', async () => {
    render(Counter);
    const btn = screen.getByRole('button', { name: 'Count is 0' });
    await fireEvent.click(btn);
    expect(screen.getByRole('button', { name: 'Count is 1' })).toBeTruthy();
  });

  it('renders VerbFormHighlight with and without color classes', () => {
    const first = render(VerbFormHighlight, { word: 'minema', color: 'green' });
    expect(screen.getByText('minema').className).toBe('form-green');
    first.unmount();

    render(VerbFormHighlight, { word: 'tulla', color: null });
    expect(screen.getByText('tulla').getAttribute('class')).toBeNull();
  });

  it('renders VocabularyPicture swatches, drawings with and without badges, emojis, and empty fallback', () => {
    let view = render(VocabularyPicture, { word: 'punane', picture: '#ff0000' });
    expect(screen.getByRole('img', { name: 'Värv' })).toBeTruthy();
    view.unmount();

    view = render(VocabularyPicture, { word: 'punane', hint: 'red · красный', picture: '#ff0000' });
    expect(screen.getByRole('img', { name: 'red · красный' })).toBeTruthy();
    view.unmount();

    view = render(VocabularyPicture, { word: 'õun' });
    expect(screen.getByRole('img', { name: 'Sõna illustratsioon' })).toBeTruthy();
    view.unmount();

    view = render(VocabularyPicture, { word: 'ei kuule', hint: 'do not hear' });
    expect(screen.getByRole('img', { name: 'do not hear' }).textContent).toContain('×');
    view.unmount();

    view = render(VocabularyPicture, { word: 'tundmatu_xyz', picture: '🌟' });
    expect(screen.getByRole('img', { name: 'Sõna illustratsioon' }).textContent).toContain('🌟');
    view.unmount();

    view = render(VocabularyPicture, { word: 'tundmatu_xyz', hint: 'star', picture: '🌟' });
    expect(screen.getByRole('img', { name: 'star' }).textContent).toContain('🌟');
    view.unmount();

    view = render(VocabularyPicture, { word: 'tundmatu_xyz', picture: null });
    expect(view.container.querySelector('[role="img"]')).toBeNull();
  });

  it('renders WordPicture for picture, atlas index, and empty fallback', () => {
    let view = render(WordPicture, { card: { picture: 'apple' }, label: 'õun' });
    const img = screen.getByRole('img', { name: 'õun' }) as HTMLImageElement;
    expect(img.getAttribute('lang')).toBe('ru');
    expect(img.src).toContain('apple.webp');
    view.unmount();

    view = render(WordPicture, { card: { index: 5 }, label: 'koer', lang: 'et' });
    const atlas = screen.getByRole('img', { name: 'koer' });
    expect(atlas.getAttribute('lang')).toBe('et');
    view.unmount();

    view = render(WordPicture, { card: {}, label: 'puudub' });
    expect(view.container.querySelector('[role="img"]')).toBeNull();
  });

  it('navigates when mobile SectionNavigation select changes', async () => {
    window.location.hash = '#kaardid';
    const view = render(SectionNavigation, { hash: '#kaardid' });
    const select = view.container.querySelector('select')!;
    await fireEvent.change(select, { target: { value: '#verbid' } });
    expect(window.location.hash).toBe('#verbid');
  });
});

describe('dictionary tables and quiz trainer wrappers', () => {
  const fetchMock = vi.fn();

  beforeEach(() => {
    fetchMock.mockReset();
    progressStore.set(new Map());
    vi.stubGlobal('fetch', fetchMock);
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('handles loading, loaded quiz, and error states in WordTrainer', async () => {
    const pending = deferredResponse<Response>();
    fetchMock.mockReturnValueOnce(pending.promise);
    fetchMock.mockImplementation(async () => Response.json([]));

    const first = render(WordTrainer);
    expect(screen.getByText('Laen sõnu...')).toBeTruthy();

    pending.resolve(
      Response.json([{ id: 1, word: 'kass', translation: 'cat', ru: 'кошка', tr: 'kedi', difficulty: 'A1' }]),
    );
    expect(await screen.findByRole('heading', { name: 'Kirjutamine: kõik sõnad' })).toBeTruthy();
    first.unmount();

    fetchMock.mockRejectedValueOnce(new Error('HTTP 502'));
    render(WordTrainer);
    expect(await screen.findByText(/Failed to fetch exercises: HTTP 502/)).toBeTruthy();
  });

  it('filters VerbTrainer by level with default and custom props', async () => {
    fetchMock.mockImplementation(async () => Response.json([]));
    const first = render(VerbTrainer);
    expect(screen.getByRole('heading', { name: 'Treening' })).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /^A1 \(/ }));
    await fireEvent.click(screen.getByRole('button', { name: /^Kõik \(/ }));
    first.unmount();

    render(VerbTrainer, { tenses: ['present'], title: 'Olevik' });
    expect(screen.getByRole('heading', { name: 'Olevik' })).toBeTruthy();
  });

  it('searches, filters levels, paginates, and shows empty state in VerbForms', async () => {
    fetchMock.mockImplementation(async () => Response.json([]));
    render(VerbForms);

    const next = screen.getByRole('button', { name: /Järgmine/ }) as HTMLButtonElement;
    const prev = screen.getByRole('button', { name: /Eelmine/ }) as HTMLButtonElement;
    await fireEvent.click(next);
    expect(screen.getByText(/Lehekülg · страница 2 \//)).toBeTruthy();
    await fireEvent.click(prev);
    expect(screen.getByText(/Lehekülg · страница 1 \//)).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: /^A2 \(/ }));
    const search = screen.getByRole('searchbox', { name: /Otsi verbi/ });
    await fireEvent.input(search, { target: { value: 'zzzz_pole_olemas' } });
    expect(screen.getByText('Ühtegi sobivat verbi ei leitud.')).toBeTruthy();
  });

  it('handles loading, pagination, filters, empty search, and fetch errors in VerbTable', async () => {
    const sampleVerbs = Array.from({ length: 21 }, (_, idx) => ({
      id: idx + 1,
      ma: `tegema${idx}`,
      da: `teha${idx}`,
      n: `teen${idx}`,
      en: `do ${idx}`,
      ru: `делать ${idx}`,
      tr: idx <= 1 ? undefined : `yapmak ${idx}`,
      highlight: '',
      picture: null,
      ma_color: idx === 0 ? 'green' : null,
      da_color: null,
      n_color: null,
      level: idx === 0 ? '' : 'A1',
    }));

    const pending = deferredResponse<Response>();
    fetchMock.mockReturnValueOnce(pending.promise);
    fetchMock.mockImplementation(async () => Response.json([]));

    const first = render(VerbTable);
    expect(screen.getByText('Laen verbe...')).toBeTruthy();

    pending.resolve(Response.json(sampleVerbs));
    expect(await screen.findByText('21 / 21 verbi')).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: /Järgmine/ }));
    expect(screen.getByText('Lehekülg · страница 2 / 2')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Eelmine/ }));
    expect(screen.getByText('Lehekülg · страница 1 / 2')).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: /^A1 \(20\)/ }));
    expect(screen.getByText('20 / 21 verbi')).toBeTruthy();

    await fireEvent.input(screen.getByRole('searchbox', { name: /Otsi verbi/ }), {
      target: { value: 'ei_leidu_kunagi' },
    });
    expect(screen.getByText('Ühtegi sobivat verbi ei leitud.')).toBeTruthy();
    first.unmount();

    fetchMock.mockRejectedValueOnce(new Error('verbs offline'));
    render(VerbTable);
    expect(await screen.findByText(/Failed to fetch verbs: verbs offline/)).toBeTruthy();
  });

  it('renders partial and whole-word highlights and errors in GradationTable', async () => {
    const pending = deferredResponse<Response>();
    fetchMock.mockReturnValueOnce(pending.promise);
    fetchMock.mockImplementation(async () => Response.json([]));

    const first = render(GradationTable);
    expect(screen.getByText('Laen sõnu...')).toBeTruthy();

    pending.resolve(
      Response.json([
        { id: 1, group: 'T → D', sg: 'tor[t]', pl: 'tor[d]id', en: 'cake', ru: 'торт', tr: 'pasta' },
        { id: 2, group: 'Tüvi', sg: '[tuba]', pl: '[toad]', en: 'room', ru: 'комната', tr: 'oda' },
      ]),
    );
    expect(await screen.findByText('T → D')).toBeTruthy();
    expect(document.querySelector('.whole-sg')).toBeTruthy();
    expect(document.querySelector('.whole-pl')).toBeTruthy();
    first.unmount();

    fetchMock.mockRejectedValueOnce(new Error('grad err'));
    render(GradationTable);
    expect(await screen.findByText(/Failed to fetch gradation: grad err/)).toBeTruthy();
  });

  it('renders loading, empty, populated/filtered themes, and error states in B1Vocabulary', async () => {
    const pending = deferredResponse<Response>();
    fetchMock.mockReturnValueOnce(pending.promise);
    fetchMock.mockImplementation(async () => Response.json([]));

    const first = render(B1Vocabulary);
    expect(screen.getByText('Laen sõnu...')).toBeTruthy();
    pending.resolve(
      Response.json({
        themes: [
          {
            theme: 'Aeg',
            en: 'Time',
            ru: 'Время',
            tr: 'Zaman',
            words: [{ word: 'aeg', en: 'time', ru: 'время', tr: 'zaman' }],
          },
          {
            theme: 'Toit',
            en: 'Food',
            ru: 'Еда',
            tr: 'Yemek',
            words: [{ word: 'leib', en: 'bread', ru: 'хлеб', tr: 'ekmek' }],
          },
        ],
      }),
    );
    const select = (await screen.findByLabelText(/Teema/)) as HTMLSelectElement;
    await fireEvent.change(select, { target: { value: 'Toit' } });
    expect(screen.getByText('Sõnad · Words · Слова (1)')).toBeTruthy();
    await fireEvent.change(select, { target: { value: '' } });
    expect(screen.getByText('Sõnad · Words · Слова (2)')).toBeTruthy();
    first.unmount();

    fetchMock.mockResolvedValueOnce(Response.json({ themes: [] }));
    const empty = render(B1Vocabulary);
    expect(await screen.findByText(/Sõnastik on veel tühi/)).toBeTruthy();
    empty.unmount();

    fetchMock.mockRejectedValueOnce(new Error('vocab down'));
    render(B1Vocabulary);
    expect(await screen.findByText(/Failed to fetch vocabulary: vocab down/)).toBeTruthy();
  });

  it('loads all five sources, filters words/phrases, toggles sources, and handles errors in AllWordsTrainer', async () => {
    const pending = deferredResponse<Response>();
    fetchMock.mockReturnValueOnce(pending.promise);
    fetchMock.mockImplementation(async (url: string) =>
      url === '/api/vocabulary' ? Response.json({ themes: [] }) : Response.json([]),
    );

    const first = render(AllWordsTrainer);
    expect(screen.getByText('Laen sõnu...')).toBeTruthy();

    fetchMock.mockReset();
    fetchMock.mockImplementation(async (url: string) => {
      if (url === '/api/exercises') {
        return Response.json([
          { id: 1, word: 'tere hommikust', translation: 'good morning', ru: 'доброе утро', tr: 'günaydın', difficulty: 'A1' },
        ]);
      }
      if (url === '/api/colors') {
        return Response.json([{ id: 1, word: 'sinine', translation: 'blue', ru: 'синий', tr: 'mavi', picture: '#00f' }]);
      }
      if (url === '/api/verbs') {
        return Response.json([{ id: 1, ma: 'elama', da: 'elada', n: 'elan', en: 'live', ru: 'жить', tr: 'yaşamak', highlight: '', picture: null, ma_color: null, da_color: null, n_color: null, level: 'A1' }]);
      }
      if (url === '/api/gradation') {
        return Response.json([{ id: 1, group: 'T → D', sg: 'leib', pl: 'leivad', en: 'bread', ru: 'хлеб', tr: 'ekmek' }]);
      }
      if (url === '/api/vocabulary') {
        return Response.json({ themes: [{ theme: 'Aeg', en: 'Time', ru: 'Время', tr: 'Zaman', words: [] }] });
      }
      return Response.json([]);
    });

    pending.resolve(Response.json([]));
    await first.unmount();

    const full = render(AllWordsTrainer);
    expect(await screen.findByText(/Allikad · Sources/)).toBeTruthy();

    await fireEvent.click(screen.getByRole('radio', { name: /Sõnad · Words/ }));
    expect(screen.getByRole('heading', { name: 'Treening: sõnad' })).toBeTruthy();

    await fireEvent.click(screen.getByRole('radio', { name: /Fraasid · Phrases/ }));
    expect(screen.getByRole('heading', { name: 'Treening: fraasid' })).toBeTruthy();

    const colorCheckbox = screen.getByRole('checkbox', { name: /Värvid · Colors/ }) as HTMLInputElement;
    await fireEvent.click(colorCheckbox);
    expect(colorCheckbox.checked).toBe(false);
    full.unmount();

    fetchMock.mockRejectedValueOnce(new Error('all failed'));
    render(AllWordsTrainer);
    expect(await screen.findByText(/Failed to load words: all failed/)).toBeTruthy();
  });

  it('renders MeeldibExercises, MeeldibForm, MeeldibSentenceTrainer, and PastSentences', async () => {
    fetchMock.mockImplementation(async () => Response.json([]));

    const mEx = render(MeeldibExercises);
    const exSelect = screen.getByLabelText('meeldib või ei meeldi: to live in a big city') as HTMLSelectElement;
    await fireEvent.change(exSelect, { target: { value: 'ei meeldi' } });
    expect(screen.getByText('Mulle ei meeldi elada suures linnas.')).toBeTruthy();
    mEx.unmount();

    const mForm = render(MeeldibForm);
    const formSelect = screen.getByLabelText('meeldib või ei meeldi: read') as HTMLSelectElement;
    await fireEvent.focusIn(formSelect);
    await fireEvent.change(formSelect, { target: { value: 'ei meeldi' } });
    const verbInput = screen.getByLabelText('tegusõna: read') as HTMLInputElement;
    await fireEvent.focusIn(verbInput);
    await fireEvent.input(verbInput, { target: { value: 'lugeda' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Kontrolli' }));
    expect(screen.getByText('Õige!')).toBeTruthy();
    expect(screen.getAllByText(/Vale\. Õige:/).length).toBeGreaterThan(0);
    mForm.unmount();

    const mSent = render(MeeldibSentenceTrainer);
    expect(screen.getByRole('heading', { name: /Treening: Mulle meeldib/ })).toBeTruthy();
    mSent.unmount();

    // PastSentences: не-input focusIn, верные/неверные ответы, успех/ошибка сохранения и reset.
    const past = render(PastSentences);
    const list = document.querySelector('ol')!;
    await fireEvent.focusIn(list);
    const inputs = past.container.querySelectorAll('ol input');
    await fireEvent.focusIn(inputs[0]);
    await fireEvent.input(inputs[0], { target: { value: 'unistasid' } });
    await fireEvent.input(inputs[1], { target: { value: 'olid' } });

    fetchMock.mockRejectedValueOnce(new Error('save failed'));
    fetchMock.mockImplementation(async () => Response.json({ word: 'x', correct_count: 0, wrong_count: 1, streak: 0, last_correct_at: null, last_answered_at: '2026-12-20T00:00:00Z' }));

    await fireEvent.click(screen.getByRole('button', { name: 'Kontrolli' }));
    expect(await screen.findByText(/Progress not saved .* save failed/)).toBeTruthy();
    expect(screen.getByText(/Õigeid: 2 \//)).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: 'Uuesti' }));
    await waitFor(() => expect((inputs[0] as HTMLInputElement).value).toBe(''));
  });
});
