import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import HomeworkPage from '../src/lib/HomeworkPage.svelte';
import { lihtminevikVerbs } from '../src/lib/lihtminevikForms';
import { progressStore } from '../src/lib/quiz';
import {
  HOMEWORK_KEELEKLIKK_URL,
  HOMEWORK_STORAGE_KEY,
  clothingReviewWords,
  homeworkSentences,
  isHomeworkBlankCorrect,
  patternQuizItems,
  patternWords,
} from '../src/lib/homework';

const verbLookup = new Map(lihtminevikVerbs.map((verb) => [verb.ma, verb]));

function jsonResponse(data: unknown, status = 200): Response {
  return new Response(JSON.stringify(data), { status, headers: { 'Content-Type': 'application/json' } });
}

beforeEach(() => {
  localStorage.clear();
  progressStore.set(new Map());
  vi.stubGlobal(
    'fetch',
    vi.fn(async () => jsonResponse([])),
  );
});

afterEach(() => {
  cleanup();
  localStorage.clear();
});

describe('homework dataset consistency', () => {
  it('defines all six clothing pattern words with EN, RU and TR translations', () => {
    expect(patternWords.map((item) => item.word)).toEqual([
      'triibuline',
      'täpiline',
      'lilleline',
      'ruuduline',
      'ühetooniline',
      'kirju',
    ]);
    for (const item of patternWords) {
      expect(item.en.trim().length).toBeGreaterThan(0);
      expect(item.ru.trim().length).toBeGreaterThan(0);
      expect(item.tr.trim().length).toBeGreaterThan(0);
    }
    expect(clothingReviewWords.length).toBeGreaterThanOrEqual(10);
    expect(patternQuizItems()).toHaveLength(6);
  });

  it('contains 58 sentences and 71 EstNLTK-verified blanks matching full Estonian sentences', () => {
    expect(homeworkSentences).toHaveLength(58);
    const totalBlanks = homeworkSentences.reduce((sum, sentence) => sum + sentence.blanks.length, 0);
    expect(totalBlanks).toBe(71);

    for (const sentence of homeworkSentences) {
      const filled = sentence.template.replace(/\{(\d+)\}/g, (_, index) => sentence.blanks[Number(index)].answer);
      expect(filled).toBe(sentence.estonian);

      for (const blank of sentence.blanks) {
        const entry = verbLookup.get(blank.verb);
        expect(entry, `Missing EstNLTK entry for verb ${blank.verb}`).toBeTruthy();
        const validForms = [...Object.values(entry!.forms), entry!.negative];
        expect(validForms, `Answer "${blank.answer}" not in ${blank.verb} paradigm`).toContain(blank.answer);
      }
    }
  });

  it('accepts primary, whitespace/case-normalized, and listed alternative forms', () => {
    const walkBlank = homeworkSentences[0].blanks[1];
    expect(isHomeworkBlankCorrect('  Jalutasime  ', walkBlank)).toBe(true);
    expect(isHomeworkBlankCorrect('käisime   jalutamas', walkBlank)).toBe(true);
    expect(isHomeworkBlankCorrect('   ', walkBlank)).toBe(false);
    expect(isHomeworkBlankCorrect('jalutan', walkBlank)).toBe(false);

    const sayNegBlank = homeworkSentences[26].blanks[0];
    expect(isHomeworkBlankCorrect('ei öelnud', sayNegBlank)).toBe(true);
    expect(isHomeworkBlankCorrect('EI ÜTELNUD', sayNegBlank)).toBe(true);

    const speakNegBlank = homeworkSentences[32].blanks[0];
    expect(isHomeworkBlankCorrect('ei osanud rääkida', speakNegBlank)).toBe(true);
  });
});

describe('HomeworkPage component', () => {
  it('renders pattern words, Keeleklikk link, and all 58 sentences', () => {
    render(HomeworkPage);

    for (const item of patternWords) {
      expect(screen.getByText(item.word)).toBeTruthy();
    }

    const link = screen.getByRole('link', { name: /Keeleklikk: Riided/ }) as HTMLAnchorElement;
    expect(link.href).toBe(HOMEWORK_KEELEKLIKK_URL);

    expect(screen.getByText(/Täidetud · Заполнено:/)).toBeTruthy();
    expect(screen.getByLabelText('Lause 1, read')).toBeTruthy();
    expect(screen.getByLabelText("Lause 58, didn't translate")).toBeTruthy();
  });

  it('checks sentence answers including alternatives, filters wrong rows, and toggles verb hints', async () => {
    render(HomeworkPage);

    const blank1a = screen.getByLabelText('Lause 1, read') as HTMLInputElement;
    const blank1b = screen.getByLabelText('Lause 1, went for a walk') as HTMLInputElement;
    await fireEvent.input(blank1a, { target: { value: 'lugesime' } });
    await fireEvent.input(blank1b, { target: { value: 'käisime jalutamas' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Kontrolli lauset 1' }));

    expect(blank1a.classList.contains('right')).toBe(true);
    expect(blank1b.classList.contains('right')).toBe(true);
    expect(screen.getByText('Pühapäeval me lugesime ja jalutasime.')).toBeTruthy();

    const blank2 = screen.getByLabelText('Lause 2, thought') as HTMLInputElement;
    await fireEvent.input(blank2, { target: { value: 'mõtlesin' } });
    await fireEvent.click(screen.getByRole('button', { name: 'Kontrolli lauset 2' }));
    expect(blank2.classList.contains('wrong')).toBe(true);

    await fireEvent.click(screen.getByRole('button', { name: 'Vead (1)' }));
    expect(screen.getByLabelText('Lause 2, thought')).toBeTruthy();
    expect(screen.queryByLabelText('Lause 1, read')).toBeNull();

    await fireEvent.click(screen.getByRole('button', { name: 'Kõik (58)' }));
    await fireEvent.click(screen.getByRole('button', { name: /Verbi vihjed/ }));
    expect(screen.getByText('(lugema)')).toBeTruthy();
  });

  it('persists typed answers in localStorage and resets cleanly', async () => {
    const view = render(HomeworkPage);
    const blank2 = screen.getByLabelText('Lause 2, thought') as HTMLInputElement;
    await fireEvent.input(blank2, { target: { value: 'mõtlesid' } });
    expect(localStorage.getItem(HOMEWORK_STORAGE_KEY)).toContain('mõtlesid');

    view.unmount();
    render(HomeworkPage);
    expect((screen.getByLabelText('Lause 2, thought') as HTMLInputElement).value).toBe('mõtlesid');

    await fireEvent.click(screen.getByRole('button', { name: /Alusta uuesti/ }));
    expect((screen.getByLabelText('Lause 2, thought') as HTMLInputElement).value).toBe('');
    expect(localStorage.getItem(HOMEWORK_STORAGE_KEY)).toBeNull();
  });
});
