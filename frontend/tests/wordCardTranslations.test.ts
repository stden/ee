import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import WordCards from '../src/lib/WordCards.svelte';
import WordCardPractice from '../src/lib/WordCardPractice.svelte';
import { words } from '../src/lib/wordCards';

beforeEach(() => {
  vi.stubGlobal('fetch', vi.fn(async () => Response.json([])));
});

afterEach(cleanup);

describe('переводы локальных карточек', () => {
  it('открывает EN, RU, TR после эстонского слова и снова скрывает их', async () => {
    render(WordCards);
    const card = screen.getByRole('button', { name: 'Показать перевод слова kass' });
    const translation = card.querySelector('.translation')!;
    expect(translation.textContent).not.toContain('kedi');

    await fireEvent.click(card);
    expect(translation.textContent?.trim()).toBe('cat · кошка · kedi');
    expect([...translation.querySelectorAll('[lang]')].map((node) => [node.getAttribute('lang'), node.textContent]))
      .toEqual([['en', 'cat'], ['ru', 'кошка'], ['tr', 'kedi']]);
    expect(card.getAttribute('aria-label')).toBe('Скрыть перевод слова kass: cat · кошка · kedi');
    expect(card.querySelector('.estonian')?.getAttribute('lang')).toBe('et');

    await fireEvent.click(card);
    expect(translation.textContent).not.toContain('kedi');
    expect(card.getAttribute('aria-pressed')).toBe('false');
  });

  it.each(['write', 'speak'] as const)('показывает EN, RU, TR в режиме %s и проверяет эстонский ответ', async (mode) => {
    render(WordCardPractice, { words: words.filter((entry) => entry.word === 'õun'), mode });
    const question = await screen.findByRole('heading', { level: 3 });
    expect(question.textContent).toBe('apple · яблоко · elma');
    expect([...question.querySelectorAll('[lang]')].map((node) => node.getAttribute('lang')))
      .toEqual(['en', 'ru', 'tr']);
    expect(screen.getByRole('img', { name: 'apple · яблоко · elma' })).toBeTruthy();

    await fireEvent.input(screen.getByRole('textbox'), { target: { value: 'elma' } });
    await fireEvent.submit(screen.getByRole('textbox').closest('form')!);
    expect(screen.getByText('Correct answer · Правильный ответ:', { exact: false }).textContent).toContain('õun');

    await fireEvent.click(screen.getByRole('button', { name: 'Restart · Начать заново' }));
    await fireEvent.input(screen.getByRole('textbox'), { target: { value: ' ÕUN! ' } });
    await fireEvent.submit(screen.getByRole('textbox').closest('form')!);
    expect(screen.getByText('Correct · Верно!', { exact: false }).textContent).toContain('õun');
  });
});
