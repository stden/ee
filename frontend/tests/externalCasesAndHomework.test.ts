import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import ExternalCaseTrainer from '../src/lib/ExternalCaseTrainer.svelte';
import ExternalCasePronounTrainer from '../src/lib/ExternalCasePronounTrainer.svelte';
import PronounSentenceTrainer from '../src/lib/PronounSentenceTrainer.svelte';
import HomeworkPage from '../src/lib/HomeworkPage.svelte';
import { pronounCases, pronounRows } from '../src/lib/externalCasePronouns';
import { externalCaseQuestions } from '../src/lib/externalCaseQuestions';
import { HOMEWORK_STORAGE_KEY, homeworkSentences } from '../src/lib/homework';
import { progressStore } from '../src/lib/quiz';

describe('ExternalCaseTrainer, ExternalCasePronounTrainer, and PronounSentenceTrainer edge branches', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('covers translation toggle, guards, zero-mistake completion, and pronoun-sentences mode in ExternalCaseTrainer', async () => {
    const view = render(ExternalCaseTrainer);

    // Повторная/неготовая отправка формы не срабатывает; кнопка перевода показывает подсказку.
    const form = view.container.querySelector('form.task')!;
    await fireEvent.submit(form);
    expect(view.container.querySelector('.feedback')!.textContent?.trim()).toBe('');

    await fireEvent.click(view.getByRole('button', { name: /Tõlge · Перевод/ }));
    expect(view.getByText(externalCaseQuestions[0].en)).toBeTruthy();

    for (const item of externalCaseQuestions) {
      const groups = view.getAllByRole('group', { name: /^Lõpp/ });
      for (const [gap, answer] of item.answers.entries()) {
        await fireEvent.click(within(groups[gap]).getByRole('radio', { name: '-' + answer, exact: true }));
      }
      await fireEvent.submit(view.container.querySelector('form.task')!);
      // Повторный submit уже проверенного шага игнорируется.
      await fireEvent.submit(view.container.querySelector('form.task')!);
      await fireEvent.click(view.getByRole('button', { name: /Edasi|Tulemus/ }));
    }

    expect(view.getByRole('heading', { name: /25 \/ 25/ })).toBeTruthy();
    expect(view.queryByRole('button', { name: /Korda vigu/ })).toBeNull();
    await fireEvent.click(view.getByRole('button', { name: /Alusta uuesti/ }));
    await fireEvent.click(view.getByRole('button', { name: /Laused · Предложения/ }));
    await fireEvent.click(view.getByRole('button', { name: /SINA \/ SEE · Laused/ }));
    expect(view.getByRole('heading', { name: /Asesõnad lausetes/ })).toBeTruthy();
  });

  it('completes all 35 ExternalCasePronounTrainer items including guards, wrong answers, and restart', async () => {
    const view = render(ExternalCasePronounTrainer);
    const allTasks = pronounRows.flatMap((row) => pronounCases.map((rule) => row.forms[rule.id][0]));

    // Пустая отправка игнорируется.
    await fireEvent.submit(view.container.querySelector('form.task')!);
    expect(view.container.querySelector('.feedback')!.textContent?.trim()).toBe('');

    for (const [index, answer] of allTasks.entries()) {
      const input = view.getByRole('textbox', { name: /Vastus/ });
      await fireEvent.input(input, { target: { value: index === 0 ? 'vale' : answer } });
      await fireEvent.submit(view.container.querySelector('form.task')!);
      await fireEvent.submit(view.container.querySelector('form.task')!);
      if (index === 0) {
        expect(view.getByRole('status').textContent).toContain('Õige vastus');
      }
      await fireEvent.click(view.getByRole('button', { name: /Edasi|Tulemus/ }));
    }

    expect(view.getByRole('heading', { name: /Tulemus · Результат 34 \/ 35/ })).toBeTruthy();
    await fireEvent.click(view.getByRole('button', { name: /Alusta uuesti/ }));
    expect(view.getByText('1 / 35')).toBeTruthy();
  });

  it('covers all groups, modes, hints, special note id=20, and error repeat in PronounSentenceTrainer', async () => {
    const view = render(PronounSentenceTrainer);
    const groupSelect = view.getByLabelText('Asesõna') as HTMLSelectElement;
    const modeSelect = view.getByLabelText('Režiim') as HTMLSelectElement;

    // Группа worksheet, затем see (11 вопросов включая id=20).
    await fireEvent.change(groupSelect, { target: { value: 'worksheet' } });
    expect(view.getByText(/1 \/ 53/)).toBeTruthy();

    await fireEvent.change(groupSelect, { target: { value: 'see' } });
    await fireEvent.change(modeSelect, { target: { value: 'hard' } });
    await fireEvent.click(view.getByRole('button', { name: 'Vihje' }));
    expect(view.getByText('millega?')).toBeTruthy();

    const seeAnswers = ['sellega', 'sellest', 'seda', 'selles', 'selleta', 'sellele', 'sellel', 'sellelt', 'see', 'selle', 'seda'];
    for (const [idx, expected] of seeAnswers.entries()) {
      await fireEvent.click(view.getByRole('button', { name: expected, exact: true }));
      await fireEvent.submit(view.container.querySelector('form')!);
      if (idx === seeAnswers.length - 1) {
        expect(view.getByText(/Sellest возможно в значении/)).toBeTruthy();
        await fireEvent.submit(view.container.querySelector('form')!);
      }
      await fireEvent.click(view.getByRole('button', { name: 'Edasi' }));
    }
    expect(view.getByRole('heading', { name: 'Tulemus: 11 / 11' })).toBeTruthy();
    expect(view.queryByRole('button', { name: /Korda vigu/ })).toBeNull();

    // Группа sina в режиме write: пустой submit, 1 ошибка + 9 верных, затем Korda vigu и Alusta uuesti.
    await fireEvent.change(groupSelect, { target: { value: 'sina' } });
    await fireEvent.change(modeSelect, { target: { value: 'write' } });
    const sinaAnswers = ['sind', 'sinuga', 'sinult', 'sa', 'sul', 'sinust', 'sulle', 'sinu', 'sinuta', 'sind'];
    await fireEvent.submit(view.container.querySelector('form')!);

    for (const [idx, expected] of sinaAnswers.entries()) {
      const input = view.getByRole('textbox', { name: 'Vastus' });
      await fireEvent.input(input, { target: { value: idx === 0 ? 'vale' : expected } });
      await fireEvent.submit(view.container.querySelector('form')!);
      await fireEvent.click(view.getByRole('button', { name: 'Edasi' }));
    }

    expect(view.getByRole('heading', { name: 'Tulemus: 9 / 10' })).toBeTruthy();
    await fireEvent.click(view.getByRole('button', { name: /Korda vigu/ }));
    expect(view.getByText(/1 \/ 1/)).toBeTruthy();
    await fireEvent.click(view.getByRole('button', { name: 'Alusta uuesti' }));
    expect(view.getByText(/1 \/ 10/)).toBeTruthy();
  });
});

describe('HomeworkPage storage, keyboard, error, and empty-filter edge branches', () => {
  const fetchMock = vi.fn();

  beforeEach(() => {
    localStorage.clear();
    progressStore.set(new Map());
    fetchMock.mockReset();
    fetchMock.mockImplementation(async (url: string, init?: RequestInit) => {
      if (url === '/api/progress' && init?.method === 'POST') {
        return Response.json({
          word: 'x',
          correct_count: 1,
          wrong_count: 0,
          streak: 1,
          last_correct_at: '2026-12-20T00:00:00Z',
          last_answered_at: '2026-12-20T00:00:00Z',
        });
      }
      return Response.json([]);
    });
    vi.stubGlobal('fetch', fetchMock);
  });

  afterEach(() => {
    cleanup();
    localStorage.clear();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('tolerates invalid localStorage payloads and storage write/remove errors', async () => {
    for (const raw of ['{bad json', '{}', '[null]', '[[42]]']) {
      localStorage.setItem(HOMEWORK_STORAGE_KEY, raw);
      const mounted = render(HomeworkPage);
      expect((screen.getByLabelText('Lause 1, read') as HTMLInputElement).value).toBe('');
      mounted.unmount();
    }

    vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => {
      throw new Error('quota exceeded');
    });
    vi.spyOn(Storage.prototype, 'removeItem').mockImplementation(() => {
      throw new Error('storage locked');
    });

    const view = render(HomeworkPage);
    await fireEvent.input(screen.getByLabelText('Lause 1, read'), { target: { value: 'lugesime' } });
    await fireEvent.click(screen.getByRole('button', { name: /Alusta uuesti/ }));
    expect((screen.getByLabelText('Lause 1, read') as HTMLInputElement).value).toBe('');
    view.unmount();
  });

  it('handles non-input focus in sticky bar, Enter/other keydown, checkAll cache & errors, and empty filter messages', async () => {
    const view = render(HomeworkPage);

    // Фокус на кнопке (не HTMLInputElement) внутри sticky-bar не ломает rememberInput.
    await fireEvent.focusIn(screen.getByRole('button', { name: /Kontrolli kõik/ }));

    // keyDown: обычная клавиша и Enter.
    const firstInput = screen.getByLabelText('Lause 1, read') as HTMLInputElement;
    await fireEvent.keyDown(firstInput, { key: 'a' });
    expect(screen.queryByText('Pühapäeval me lugesime ja jalutasime.')).toBeNull();
    await fireEvent.keyDown(firstInput, { key: 'Enter' });
    expect(screen.getByText('Pühapäeval me lugesime ja jalutasime.')).toBeTruthy();

    // Фильтр Vead при 0 ошибках и Täitmata после заполнения всех 71 пропусков.
    await fireEvent.click(screen.getByRole('button', { name: /Alusta uuesti/ }));
    await fireEvent.click(screen.getByRole('button', { name: 'Vead (0)' }));
    expect(screen.getByText('Kontrollitud lausetes vigu ei ole.')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Kõik (58)' }));

    for (const sentence of homeworkSentences) {
      for (const blank of sentence.blanks) {
        const input = screen.getByLabelText(`Lause ${sentence.id}, ${blank.en}`) as HTMLInputElement;
        await fireEvent.input(input, { target: { value: blank.answer } });
      }
    }

    await fireEvent.click(screen.getByRole('button', { name: 'Täitmata (0)' }));
    expect(screen.getByText('Kõik laused on täidetud!')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: 'Kõik (58)' }));

    // checkAll: ошибка Error, затем строка, затем успех и повторный вызов (recorded.has(key) skip).
    const progressPosts = () => fetchMock.mock.calls.filter(([, init]) => init?.method === 'POST').length;
    fetchMock.mockRejectedValueOnce(new Error('net down'));
    fetchMock.mockRejectedValueOnce('raw failure');
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli kõik/ }));
    await waitFor(() => expect(progressPosts()).toBe(71));
    expect(screen.getByText(/Progress not saved .* raw failure/)).toBeTruthy();

    // Повторный вызов дописывает только 2 неудавшихся ответа (71 + 2 = 73) и очищает saveError.
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli kõik/ }));
    await waitFor(() => expect(progressPosts()).toBe(73));
    expect(view.container.querySelector('.warn')).toBeNull();

    // Третий вызов пропускает все 71 записанных ответа (if (recorded.has(key)) continue).
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli kõik/ }));
    expect(progressPosts()).toBe(73);
  });
});
