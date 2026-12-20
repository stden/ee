import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import QuizTrainer from '../src/lib/QuizTrainer.svelte';
import { progressStore, single, type Progress, type QuizItem } from '../src/lib/quiz';

function progress(word: string, correct = true): Progress {
  return {
    word,
    correct_count: Number(correct),
    wrong_count: Number(!correct),
    streak: Number(correct),
    last_correct_at: correct ? '2026-11-03T12:00:00Z' : null,
    last_answered_at: '2026-11-03T12:00:00Z',
  };
}

const fetchMock = vi.fn<typeof fetch>();

beforeEach(() => {
  progressStore.set(new Map());
  vi.spyOn(Math, 'random').mockReturnValue(0.999);
  vi.stubGlobal('fetch', fetchMock);
  fetchMock.mockReset().mockImplementation(async (url, init) => {
    if (init?.method === 'POST') {
      const { word, correct } = JSON.parse(String(init.body));
      return Response.json(progress(word, correct));
    }
    return Response.json([]);
  });
});

afterEach(cleanup);

async function answer(text: string, label = 'eesti keeles') {
  await fireEvent.input(screen.getByRole('textbox', { name: label }), { target: { value: text } });
}

async function submit() {
  await fireEvent.submit(screen.getByRole('button', { name: 'Kontrolli' }).closest('form')!);
}

describe('QuizTrainer', () => {
  it.each([true, false])('сохраняет положение страницы на сенсорном устройстве (coarse=%s)', async (coarse) => {
    vi.stubGlobal('matchMedia', vi.fn(() => ({ matches: coarse })));
    render(QuizTrainer, { items: [single('apple', 'õun')] });
    const input = await screen.findByRole('textbox');
    expect(document.activeElement === input).toBe(!coarse);
  });

  it('отключает исправления и заглавные буквы при вводе эстонского ответа', async () => {
    render(QuizTrainer, { items: [single('apple', 'õun')] });
    const input = await screen.findByRole('textbox');
    expect(input.getAttribute('autocapitalize')).toBe('none');
    expect(input.getAttribute('autocorrect')).toBe('off');
    expect(input.getAttribute('spellcheck')).toBe('false');
  });

  it('показывает загрузку, затем первое задание', async () => {
    let finish!: (response: Response) => void;
    fetchMock.mockReturnValueOnce(new Promise((resolve) => { finish = resolve; }));
    render(QuizTrainer, { items: [single('Ma tahan ___', 'töötada')] });
    expect(screen.getByText('Laen...')).toBeTruthy();
    finish(Response.json([]));
    await screen.findByText('Ma tahan ___');
    expect(screen.getByRole('heading', { name: 'Treening' })).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByRole('textbox'));
  });

  it('завершает пустой набор и позволяет начать его снова', async () => {
    render(QuizTrainer);
    await screen.findByText('Valmis! Skoor: 0 / 0 · Learned · Выучено: 0 / 0');
    await fireEvent.click(screen.getByRole('button', { name: 'Uuesti' }));
    expect(screen.getByText('Valmis! Skoor: 0 / 0 · Learned · Выучено: 0 / 0')).toBeTruthy();
  });

  it('принимает регистр и пробелы, сохраняет ответ, считает результат и повторяет', async () => {
    const { container } = render(QuizTrainer, { title: 'MA/DA', items: [single('Ma tahan ___', 'töötada')] });
    await screen.findByRole('textbox');
    await answer('  TÖÖTADA  ');
    const form = container.querySelector('form')!;
    await submit();
    await screen.findByText('Õige!', { exact: false });
    expect((screen.getByRole('textbox') as HTMLInputElement).disabled).toBe(true);
    await waitFor(() => expect(container.querySelector('.stats')?.textContent).toContain('Correct · правильно: 1'));
    expect(fetchMock).toHaveBeenCalledWith('/api/progress', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ word: 'töötada', correct: true, answer: 'TÖÖTADA' }),
    });
    const count = fetchMock.mock.calls.length;
    await fireEvent.submit(form);
    expect(fetchMock).toHaveBeenCalledTimes(count);
    expect(screen.getByRole('link', { name: 'töötada' }).getAttribute('href')).toContain('t%C3%B6%C3%B6tada');
    await fireEvent.click(screen.getByRole('button', { name: 'Edasi' }));
    expect(screen.getByText('Valmis! Skoor: 1 / 1 · Learned · Выучено: 0 / 1')).toBeTruthy();
    await fireEvent.submit(form);
    expect(fetchMock).toHaveBeenCalledTimes(count);
    await fireEvent.click(screen.getByRole('button', { name: 'Uuesti' }));
    expect((screen.getByRole('textbox') as HTMLInputElement).value).toBe('');
    expect(screen.getByText('1 / 1 · Skoor: 0 · Learned · Выучено: 0 / 1')).toBeTruthy();
  });

  it('показывает рисунок и проверяет каждое поле без балла за частичный ответ', async () => {
    const item: QuizItem = {
      prompt: 'to live', picture: '🏠',
      blanks: [{ label: 'MA', answer: 'elama' }, { label: 'DA', answer: 'elada' }, { label: 'N', answer: 'elan' }],
    };
    const { container } = render(QuizTrainer, { items: [item] });
    await screen.findByRole('textbox', { name: 'MA' });
    expect(screen.getByRole('img', { name: 'to live' }).querySelector('img')?.getAttribute('src')).toContain('/word-pictures/home.webp');
    await answer('elama', 'MA');
    await answer('vale', 'DA');
    await fireEvent.focusIn(screen.getByRole('textbox', { name: 'DA' }));
    await fireEvent.click(screen.getByRole('button', { name: 'ä' }));
    expect((screen.getByRole('textbox', { name: 'DA' }) as HTMLInputElement).value).toBe('valeä');
    await fireEvent.focusIn(screen.getByRole('button', { name: 'õ' }));
    await submit();
    await waitFor(() => expect(container.querySelectorAll('.stats')).toHaveLength(3));
    expect(container.querySelectorAll('.right')).toHaveLength(1);
    expect(container.querySelectorAll('.wrong')).toHaveLength(2);
    expect(fetchMock.mock.calls.filter(([, init]) => init?.method === 'POST').map(([, init]) => JSON.parse(String(init?.body)))).toEqual([
      { word: 'elama', correct: true, answer: 'elama' },
      { word: 'elada', correct: false, answer: 'valeä' },
      { word: 'elan', correct: false, answer: '' },
    ]);
    expect(container.textContent?.replace(/\s+/g, ' ')).toContain('last · последний раз: —');
    await fireEvent.click(screen.getByRole('button', { name: 'Edasi' }));
    expect(screen.getByText('Valmis! Skoor: 0 / 1 · Learned · Выучено: 0 / 1')).toBeTruthy();
  });

  it('показывает цветовой образец, освоенность и пять последних ошибок', async () => {
    progressStore.set(new Map([['roheline', { ...progress('roheline'), streak: 3 }]]));
    fetchMock.mockImplementation(async (url, init) => {
      if (init?.method === 'POST') return Response.json({ ...progress('roheline'), streak: 4 });
      if (String(url).startsWith('/api/answers')) {
        return Response.json([
          { answer: 'roheline', correct: true, answered_at: '2026-11-03T12:00:00Z' },
          ...['', 'rohelin', 'green', 'rohe', 'rohelinee', 'excluded'].map((text) => ({ answer: text, correct: false, answered_at: '2026-11-03T11:00:00Z' })),
        ]);
      }
      return Response.json([]);
    });
    const { container } = render(QuizTrainer, { items: [single('colour', 'roheline', '#00ff00')] });
    await screen.findByRole('textbox');
    expect((container.querySelector('.swatch') as HTMLElement).style.background).toBe('rgb(0, 255, 0)');
    expect(container.textContent).toContain('Выучено: 1 / 1');
    await answer('roheline'); await submit();
    await screen.findByText('rohelin', { selector: 's' });
    expect([...container.querySelectorAll('s')].map((node) => node.textContent)).toEqual(['∅', 'rohelin', 'green', 'rohe', 'rohelinee']);
    expect(container.textContent).toContain('learned ✓ запомнил');
    expect(container.textContent).not.toContain('excluded');
    expect(container.textContent).toContain(', rohelin');
  });

  it('сохраняет предупреждение и позволяет идти дальше при ошибке записи', async () => {
    fetchMock.mockResolvedValue(Response.json({}, { status: 503 }));
    const { container } = render(QuizTrainer, { items: [single('Ma tahan ___', 'töötada')] });
    await screen.findByRole('textbox');
    await answer('vale'); await submit();
    await screen.findByText('Progress not saved · прогресс не сохранён: HTTP error! status: 503');
    expect(container.querySelector('.bad')?.textContent).toContain('Vale. Õige: töötada');
    expect(container.querySelector('.stats')).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: 'Edasi' }));
    expect(container.textContent).toContain('Valmis! Skoor: 0 / 1');
  });

  it('сообщает об ошибке загрузки истории после успешной записи', async () => {
    fetchMock.mockImplementation(async (_url, init) => init?.method === 'POST'
      ? Response.json(progress('töötada')) : Response.json({}, { status: 502 }));
    render(QuizTrainer, { items: [single('Ma tahan ___', 'töötada')] });
    await screen.findByRole('textbox'); await answer('töötada'); await submit();
    await screen.findByText('Progress not saved · прогресс не сохранён: HTTP error! status: 502');
    expect(screen.getByText('Õige!', { exact: false })).toBeTruthy();
  });

  it.fails('известный дефект: возвращает фокус после перехода к тому же ответу', async () => {
    render(QuizTrainer, { items: [single('Ma tahan ___', 'töötada'), single('Mulle meeldib ___', 'töötada')] });
    await screen.findByRole('textbox'); await answer('töötada'); await submit();
    await screen.findByText('Õige!', { exact: false });
    const next = screen.getByRole('button', { name: 'Edasi' });
    next.focus();
    await fireEvent.click(next);
    expect(document.activeElement).toBe(screen.getByRole('textbox'));
  });

  it.fails('известный дефект: запоздалая история не переходит к новому слову', async () => {
    let finish!: (response: Response) => void;
    fetchMock.mockImplementation(async (url, init) => {
      if (init?.method === 'POST') return Response.json(progress(JSON.parse(String(init.body)).word));
      if (String(url).includes('word=t%C3%B6%C3%B6tada')) return new Promise<Response>((resolve) => { finish = resolve; });
      return Response.json([]);
    });
    const { container } = render(QuizTrainer, { items: [single('Ma tahan ___', 'töötada'), single('Ma oskan ___', 'kirjutada')] });
    await screen.findByRole('textbox'); await answer('töötada'); await submit();
    await waitFor(() => expect(finish).toBeTypeOf('function'));
    await fireEvent.click(screen.getByRole('button', { name: 'Edasi' }));
    await answer('kirjutada'); await submit();
    await waitFor(() => expect(container.querySelector('.stats')?.textContent).toContain('Correct · правильно: 1'));
    const response = Response.json([{ word: 'töötada', answer: 'OLD-WORD-MISTAKE', correct: false, answered_at: '2026-11-03T12:00:00Z' }]);
    const readHistory = vi.spyOn(response, 'json');
    finish(response);
    await waitFor(() => expect(readHistory).toHaveBeenCalled());
    await tick();
    expect(container.textContent).not.toContain('OLD-WORD-MISTAKE');
  });

  it.fails('известный дефект: переход во время записи не теряет второе поле ответа', async () => {
    let finish!: (response: Response) => void;
    fetchMock.mockImplementation(async (_url, init) => {
      if (init?.method !== 'POST') return Response.json([]);
      const { word } = JSON.parse(String(init.body));
      if (word === 'elama') return new Promise<Response>((resolve) => { finish = resolve; });
      return Response.json(progress(word));
    });
    render(QuizTrainer, { items: [
      { prompt: 'to live', blanks: [{ label: 'MA', answer: 'elama' }, { label: 'DA', answer: 'elada' }] },
      single('Ma oskan ___', 'kirjutada'),
    ] });
    await screen.findByRole('textbox', { name: 'MA' });
    await answer('elama', 'MA'); await answer('elada', 'DA'); await submit();
    await waitFor(() => expect(finish).toBeTypeOf('function'));
    await fireEvent.click(screen.getByRole('button', { name: 'Edasi' }));
    finish(Response.json(progress('elama')));
    await waitFor(() => expect(fetchMock.mock.calls.filter(([, init]) => init?.method === 'POST')).toHaveLength(2));
    const secondSave = fetchMock.mock.calls.filter(([, init]) => init?.method === 'POST')[1][1];
    expect(JSON.parse(String(secondSave?.body))).toEqual({ word: 'elada', correct: true, answer: 'elada' });
  });
});
