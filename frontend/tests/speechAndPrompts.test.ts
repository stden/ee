import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import WordCards from '../src/lib/WordCards.svelte';
import WordCardPractice from '../src/lib/WordCardPractice.svelte';
import ReadingTrainer from '../src/lib/ReadingTrainer.svelte';
import PromptTrainer from '../src/lib/PromptTrainer.svelte';
import { dialogueLines } from '../src/lib/readingDialogue';

type SpeechInstance = {
  lang: string;
  continuous: boolean;
  interimResults: boolean;
  maxAlternatives: number;
  onresult: ((e: { resultIndex: number; results: ArrayLike<ArrayLike<{ transcript: string }> & { isFinal: boolean }> }) => void) | null;
  onerror: ((e: { error: string }) => void) | null;
  onend: (() => void) | null;
  start: () => void;
  abort: () => void;
};

function installMockSpeech(options: { throwOnStart?: boolean } = {}) {
  const instances: SpeechInstance[] = [];
  const abort = vi.fn();
  const start = vi.fn(() => {
    if (options.throwOnStart) throw new Error('mic blocked');
  });

  class MockSpeechRecognition {
    lang = '';
    continuous = false;
    interimResults = false;
    maxAlternatives = 1;
    onresult = null;
    onerror = null;
    onend = null;
    start = start;
    abort = abort;
    constructor() {
      instances.push(this);
    }
  }

  vi.stubGlobal('SpeechRecognition', MockSpeechRecognition);
  return { instances, start, abort };
}

describe('WordCards and WordCardPractice', () => {
  beforeEach(() => {
    vi.stubGlobal('fetch', vi.fn(async () => Response.json([])));
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('switches themes, toggles translations, and enters write/speak modes in WordCards', async () => {
    render(WordCards);

    await fireEvent.click(screen.getByRole('button', { name: /Toit · Food/ }));
    const bulkToggle = screen.getByRole('button', { name: 'Show translations · Показать переводы' });
    await fireEvent.click(bulkToggle);
    expect(screen.getByRole('button', { name: 'Hide translations · Скрыть переводы' })).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: 'Hide translations · Скрыть переводы' }));
    expect(screen.getByRole('button', { name: 'Show translations · Показать переводы' })).toBeTruthy();

    const mobileSelect = screen.getByLabelText(/Teema/) as HTMLSelectElement;
    await fireEvent.change(mobileSelect, { target: { value: 'Все слова' } });

    await fireEvent.click(screen.getByRole('button', { name: 'Write · Написать' }));
    expect(screen.getByRole('textbox', { name: /Answer in Estonian/ })).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: 'Speak · Сказать' }));
    expect(screen.getByText(/Voice answers are unavailable/)).toBeTruthy();
  });

  it('covers WordCardPractice write flow, speak flow with SpeechRecognition, errors, and stale callbacks', async () => {
    // Фиксируем random чтобы порядок колоды был предсказуем и воспроизводим.
    vi.spyOn(Math, 'random').mockReturnValue(0.999);
    const sampleCards = [
      { word: 'kass', plural: 'kassid', en: 'cat', translation: 'кошка', tr: 'kedi', index: 0 },
      { word: 'õun', en: 'apple', translation: 'яблоко', tr: 'elma', index: 4 },
    ];

    const writeView = render(WordCardPractice, { words: sampleCards, mode: 'write' });
    const form = () => writeView.container.querySelector('form')!;
    const input = () => screen.getByRole('textbox', { name: /Answer in Estonian/ }) as HTMLInputElement;

    // Пустой ответ игнорируется.
    await fireEvent.submit(form());
    expect(screen.getByText('Слово 1 / 3')).toBeTruthy();

    // Вопрос 1: верный ответ + повторный submit игнорируется + Next (фокус в режиме write).
    await fireEvent.input(input(), { target: { value: 'kass' } });
    await fireEvent.submit(form());
    await fireEvent.submit(form());
    expect(screen.getByText('Верно: 1')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Next/ }));

    // Вопрос 2: Не знаю -> Next.
    await fireEvent.click(screen.getByRole('button', { name: /I don't know/ }));
    await fireEvent.click(screen.getByRole('button', { name: /Next/ }));

    // Вопрос 3: неверный ответ -> финиш -> Practise again -> Restart.
    await fireEvent.input(input(), { target: { value: 'vale' } });
    await fireEvent.submit(form());
    await fireEvent.click(screen.getByRole('button', { name: /See the result/ }));
    expect(screen.getByText('Practice finished · Тренировка завершена!')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Practise again/ }));
    await fireEvent.click(screen.getByRole('button', { name: /Restart/ }));
    writeView.unmount();

    // Режим speak без SpeechRecognition.
    const speakUnavailable = render(WordCardPractice, { words: [sampleCards[1]], mode: 'speak' });
    expect(screen.getByText(/Voice answers are unavailable/)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /I don't know/ }));
    await fireEvent.click(screen.getByRole('button', { name: /See the result/ }));
    speakUnavailable.unmount();

    // Режим speak с моком SpeechRecognition.
    const speech = installMockSpeech();
    const speakView = render(WordCardPractice, { words: sampleCards, mode: 'speak' });
    const micBtn = () => screen.getByRole('button', { name: /Say it in Estonian|Stop microphone/ });

    // Пустое/пунктуационное распознавание -> speechMessage.
    await fireEvent.click(micBtn());
    const inst1 = speech.instances[0];
    inst1.onresult?.({ resultIndex: 0, results: [Object.assign([{ transcript: '...' }], { isFinal: true })] });
    await tick();
    expect(screen.getByText(/Слово не распознано/)).toBeTruthy();

    // Повторный запуск и несовпадающее слово -> wrong, затем Next.
    await fireEvent.click(micBtn());
    const inst2 = speech.instances[1];
    inst2.onresult?.({ resultIndex: 0, results: [Object.assign([{ transcript: 'koer' }], { isFinal: true })] });
    await tick();
    expect(screen.getByText(/Recognised · Распознано:/)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Next/ }));

    // Совпадающее слово -> correct, затем Next.
    await fireEvent.click(micBtn());
    const inst3 = speech.instances[2];
    inst3.onresult?.({ resultIndex: 0, results: [Object.assign([{ transcript: 'kassid' }], { isFinal: true })] });
    await tick();
    expect(screen.getByText('Верно: 1')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Next/ }));

    // Ручная остановка и устаревшие callbacks (session !== speechSession), onError, onEnd, throw start.
    await fireEvent.click(micBtn());
    const inst4 = speech.instances[3];
    await fireEvent.click(micBtn()); // stopListening
    inst4.onresult?.({ resultIndex: 0, results: [Object.assign([{ transcript: 'õun' }], { isFinal: true })] });
    inst4.onerror?.({ error: 'network' });
    inst4.onend?.();
    await tick();

    await fireEvent.click(micBtn());
    speech.instances[4].onerror?.({ error: 'network' });
    await tick();
    expect(screen.getByText(/Не удалось распознать речь/)).toBeTruthy();

    await fireEvent.click(micBtn());
    speech.instances[5].onend?.();
    await tick();
    expect(screen.getByText(/Слово не распознано/)).toBeTruthy();

    // Удаляем глобальный конструктор перед кликом: !recognition -> speechAvailable = false.
    vi.stubGlobal('SpeechRecognition', undefined);
    await fireEvent.click(micBtn());
    expect(screen.getByText(/Voice answers are unavailable/)).toBeTruthy();
    speakView.unmount();

    // Ошибка recognition.start() попадает в catch.
    installMockSpeech({ throwOnStart: true });
    render(WordCardPractice, { words: [sampleCards[1]], mode: 'speak' });
    await fireEvent.click(screen.getByRole('button', { name: /Say it in Estonian/ }));
    expect(screen.getByText(/Не удалось включить микрофон/)).toBeTruthy();
  });
});

describe('ReadingTrainer', () => {
  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('completes all 18 lines, covers speech unavailable, mock recognition events, errors, and restart', async () => {
    const view = render(ReadingTrainer);
    expect(screen.getByText(/Распознавание речи в этом браузере недоступно/)).toBeTruthy();

    // Пустой ввод игнорируется.
    await fireEvent.submit(view.container.querySelector('form')!);
    expect(view.queryByRole('button', { name: /Edasi/ })).toBeNull();

    for (const [idx, line] of dialogueLines.entries()) {
      const input = screen.getByRole('textbox', { name: /Прочитай/ });
      await fireEvent.input(input, { target: { value: idx === 0 ? 'täiesti vale' : line.et } });
      await fireEvent.submit(view.container.querySelector('form')!);
      await fireEvent.submit(view.container.querySelector('form')!);
      await fireEvent.click(screen.getByRole('button', { name: /Edasi/ }));
    }

    expect(screen.getByText(`Готово! Верно: 17 из ${dialogueLines.length}`)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Сначала/ }));
    expect(screen.getByText(`Реплика 1 / ${dialogueLines.length} · Верно: 0`)).toBeTruthy();
    view.unmount();

    // Режим с SpeechRecognition.
    const speech = installMockSpeech();
    const sView = render(ReadingTrainer);
    const mic = () => screen.getByRole('button', { name: /Говорить/ });

    // Пустая альтернатива -> речь не распознана.
    await fireEvent.click(mic());
    speech.instances[0].onresult?.({ resultIndex: 0, results: [Object.assign([{ transcript: '' }], { isFinal: true })] });
    await tick();
    expect(screen.getByText(/Речь не распознана/)).toBeTruthy();

    // Выход без результата (alternatives пустой).
    await fireEvent.click(mic());
    speech.instances[1].onresult?.({ resultIndex: 0, results: [Object.assign([], { isFinal: true })] });
    await tick();
    expect(screen.getByText(/Речь не распознана/)).toBeTruthy();

    // Точная альтернатива -> correct.
    await fireEvent.click(mic());
    speech.instances[2].onresult?.({
      resultIndex: 0,
      results: [Object.assign([{ transcript: 'vale' }, { transcript: dialogueLines[0].et }], { isFinal: true })],
    });
    await tick();
    expect(screen.getByText('Õige! · Верно!')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Edasi/ }));

    // Несовпавшая альтернатива -> first fallback -> wrong.
    await fireEvent.click(mic());
    speech.instances[3].onresult?.({
      resultIndex: 0,
      results: [Object.assign([{ transcript: 'tere' }], { isFinal: true })],
    });
    await tick();
    expect(screen.getByText(/Vale\. Õige:/)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Edasi/ }));

    // onError, onEnd, устаревшие вызовы после unmount.
    await fireEvent.click(mic());
    speech.instances[4].onerror?.({ error: 'network' });
    await tick();
    expect(screen.getByText(/Не удалось распознать речь/)).toBeTruthy();

    await fireEvent.click(mic());
    speech.instances[5].onend?.();
    await tick();
    expect(screen.getByText(/Речь не распознана/)).toBeTruthy();

    await fireEvent.click(mic());
    const stale = speech.instances[6];
    // Удаляем конструктор до следующего клика.
    vi.stubGlobal('SpeechRecognition', undefined);
    sView.unmount();
    stale.onresult?.({ resultIndex: 0, results: [Object.assign([{ transcript: dialogueLines[2].et }], { isFinal: true })] });
    stale.onerror?.({ error: 'network' });
    stale.onend?.();

    const noRecView = render(ReadingTrainer);
    // Временно подменим SpeechRecognition при mount, затем уберём перед кликом.
    noRecView.unmount();
    installMockSpeech();
    const sView2 = render(ReadingTrainer);
    vi.stubGlobal('SpeechRecognition', undefined);
    await fireEvent.click(screen.getByRole('button', { name: /Говорить/ }));
    expect(screen.getByText(/Распознавание речи в этом браузере недоступно/)).toBeTruthy();
    sView2.unmount();

    installMockSpeech({ throwOnStart: true });
    render(ReadingTrainer);
    await fireEvent.click(screen.getByRole('button', { name: /Говорить/ }));
    expect(screen.getByText(/Не удалось включить микрофон/)).toBeTruthy();
  });
});

describe('PromptTrainer', () => {
  const fetchMock = vi.fn();

  beforeEach(() => {
    fetchMock.mockReset();
    vi.stubGlobal('fetch', fetchMock);
  });

  afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.restoreAllMocks();
  });

  it('generates conversation and exercise prompts, handles clipboard success/failure, and surfaces errors', async () => {
    fetchMock.mockImplementation(async (url: string) => {
      if (url === '/api/verbs') {
        return Response.json([{ id: 1, ma: 'lugema', da: 'lugeda', n: 'loen', en: 'read', ru: 'читать', tr: 'okumak', highlight: '', picture: null, ma_color: null, da_color: null, n_color: null, level: 'A1' }]);
      }
      return Response.json({
        themes: [{ theme: 'Aeg', en: 'Time', ru: 'Время', tr: 'Zaman', words: [{ word: 'aeg', en: 'time', ru: 'время', tr: 'zaman' }] }],
      });
    });

    const writeText = vi.fn().mockResolvedValue(undefined);
    vi.stubGlobal('navigator', { clipboard: { writeText } });

    render(PromptTrainer);

    // Ждём загрузки материала.
    await vi.waitFor(() => expect(fetchMock).toHaveBeenCalledTimes(2));

    // Своя тема, уровень, длительность и feedback = 'end'.
    const selects = document.querySelectorAll('select');
    const levelSelect = selects[0] as HTMLSelectElement;
    const topicSelect = selects[1] as HTMLSelectElement;
    const minutesSelect = selects[2] as HTMLSelectElement;
    const feedbackSelect = selects[3] as HTMLSelectElement;
    await fireEvent.change(levelSelect, { target: { value: 'B1' } });
    await fireEvent.change(topicSelect, { target: { value: '7' } });
    const customArea = screen.getByPlaceholderText(/разговор с коллегой/);
    await fireEvent.input(customArea, { target: { value: 'Arutelu kinos' } });
    await fireEvent.change(minutesSelect, { target: { value: '20' } });
    await fireEvent.change(feedbackSelect, { target: { value: 'end' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Создать / обновить промпт' }));
    const convText = screen.getByLabelText('Редактируемый промпт') as HTMLTextAreaElement;
    expect(convText.value).toContain('CEFR level is B1');
    expect(convText.value).toContain('Arutelu kinos');
    expect(convText.value).toContain('20 minutes');
    expect(convText.value).toContain('Save corrections');

    await fireEvent.click(screen.getByRole('button', { name: 'Копировать промпт' }));
    expect(await screen.findByText(/Промпт скопирован/)).toBeTruthy();
    await fireEvent.input(convText, { target: { value: convText.value + '!' } });

    writeText.mockRejectedValueOnce(new Error('denied'));
    await fireEvent.click(screen.getByRole('button', { name: 'Копировать промпт' }));
    expect(await screen.findByText(/Автоматическое копирование недоступно/)).toBeTruthy();

    // Выбор материала и автоматическая смена типа упражнения.
    const sourceSelect = screen.getByLabelText('Материал') as HTMLSelectElement;
    const exerciseSelect = screen.getByLabelText('Упражнение') as HTMLSelectElement;
    await fireEvent.change(exerciseSelect, { target: { value: 'ma-da' } });
    await fireEvent.change(sourceSelect, { target: { value: 'words' } });
    expect(exerciseSelect.value).toBe('gap');
    await fireEvent.change(sourceSelect, { target: { value: 'verbs' } });
    expect(exerciseSelect.value).toBe('gap');
    await fireEvent.input(screen.getByLabelText(/Сколько строк материала взять/), { target: { value: '8' } });

    await fireEvent.click(screen.getByRole('button', { name: 'Сгенерировать промпт' }));
    const resultArea = screen.getByLabelText('Текст промпта') as HTMLTextAreaElement;
    expect(resultArea.value).toContain('lugema');

    writeText.mockResolvedValueOnce(undefined);
    await fireEvent.click(screen.getByRole('button', { name: 'Копировать' }));
    expect(await screen.findByText('Промпт скопирован. Вставьте его в чат ChatGPT.')).toBeTruthy();

    writeText.mockRejectedValueOnce(new Error('clipboard denied'));
    await fireEvent.click(screen.getByRole('button', { name: 'Копировать' }));
    expect(await screen.findByText(/Не удалось скопировать автоматически/)).toBeTruthy();
    await fireEvent.input(resultArea, { target: { value: resultArea.value + '!' } });
    expect(screen.queryByText(/Не удалось скопировать автоматически/)).toBeNull();
  });

  it('reports load error and empty source error in PromptTrainer', async () => {
    fetchMock.mockRejectedValueOnce(new Error('offline'));
    fetchMock.mockImplementation(async () => Response.json([]));

    render(PromptTrainer);
    expect(await screen.findByText(/Не удалось загрузить материал: offline/)).toBeTruthy();

    const sourceSelect = screen.getByLabelText('Материал') as HTMLSelectElement;
    await fireEvent.change(sourceSelect, { target: { value: 'words' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Сгенерировать промпт' }));
    expect(screen.getByText(/пока нет строк/)).toBeTruthy();
  });
});
