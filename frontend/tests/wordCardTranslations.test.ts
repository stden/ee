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
    const card = screen.getByRole('button', { name: 'Показать перевод слова kass, kassid' });
    const translation = card.querySelector('.translation')!;
    expect(translation.textContent).not.toContain('kedi');

    await fireEvent.click(card);
    expect(translation.textContent?.trim()).toBe('cat · кошка · kedi');
    expect([...translation.querySelectorAll('[lang]')].map((node) => [node.getAttribute('lang'), node.textContent]))
      .toEqual([['en', 'cat'], ['ru', 'кошка'], ['tr', 'kedi']]);
    expect(card.getAttribute('aria-label')).toBe('Скрыть перевод слова kass, kassid: cat · кошка · kedi');
    expect(card.querySelector('.estonian')?.getAttribute('lang')).toBe('et');

    await fireEvent.click(card);
    expect(translation.textContent).not.toContain('kedi');
    expect(card.getAttribute('aria-pressed')).toBe('false');
  });

  it('показывает 23 карточки с единственным и множественным числом и переводами из тетради', async () => {
    render(WordCards);
    await fireEvent.click(screen.getByRole('button', { name: /^Ainsus ja mitmus/u }));

    expect(screen.getAllByRole('listitem')).toHaveLength(23);
    const card = screen.getByRole('button', { name: 'Показать перевод слова inimene, inimesed' });
    expect(card.querySelector('.estonian')?.textContent).toMatch(/Ainsus\s*inimene\s*Mitmus\s*inimesed/u);
    expect(card.querySelector('img')?.getAttribute('src')).toMatch(/\/word-pictures\/ainsus-inimene\.webp$/u);

    await fireEvent.click(card);
    expect(card.querySelector('.translation')?.textContent?.trim()).toBe('person · человек · insan');
    const partner = screen.getByRole('button', { name: 'Показать перевод слова elukaaslane, elukaaslased' });
    await fireEvent.click(partner);
    expect(partner.querySelector('.translation')?.textContent?.trim())
      .toBe('life partner · спутник жизни, партнёр · hayat arkadaşı');
  });

  it('показывает новые темы и сохраняет каждое слово один раз в общем списке', async () => {
    render(WordCards);
    expect(screen.getAllByRole('button', { name: 'Показать перевод слова auto, autod' })).toHaveLength(1);

    await fireEvent.click(screen.getByRole('button', { name: /^Transport ·/u }));
    expect(screen.getAllByRole('listitem')).toHaveLength(9);
    const car = screen.getByRole('button', { name: 'Показать перевод слова auto, autod' });
    expect(car.querySelector('img')).toBeNull();
    expect(car.querySelector('[role="img"]')).not.toBeNull();

    await fireEvent.click(screen.getByRole('button', { name: /^Anatoomia ·/u }));
    expect(screen.getAllByRole('listitem')).toHaveLength(14);
    expect(screen.getByRole('button', { name: 'Показать перевод слова silm, silmad' })).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: /^Loodus ja loomad ·/u }));
    expect(screen.getAllByRole('listitem')).toHaveLength(16);
    expect(screen.getByRole('button', { name: 'Показать перевод слова perekond, perekonnad' })).toBeTruthy();

    await fireEvent.click(screen.getByRole('button', { name: /^Loomad ·/u }));
    expect(screen.getAllByRole('listitem')).toHaveLength(4);
    expect(screen.getByRole('button', { name: 'Показать перевод слова kass, kassid' })).toBeTruthy();
  });

  it.each(['write', 'speak'] as const)('тренирует обе формы карточки в режиме %s', async (mode) => {
    render(WordCardPractice, {
      mode,
      words: [{
        word: 'inimene',
        plural: 'inimesed',
        picture: 'person',
        en: 'person',
        translation: 'человек',
        tr: 'insan',
        category: 'Ainsus ja mitmus',
      }],
    });
    const answers = new Map([['Ainsus', 'inimene'], ['Mitmus', 'inimesed']]);

    for (let index = 0; index < answers.size; index += 1) {
      const form = await screen.findByText(/^(Ainsus|Mitmus)$/u);
      const answer = answers.get(form.textContent ?? '');
      expect(answer).toBeTruthy();
      const input = screen.getByRole('textbox');
      await fireEvent.input(input, { target: { value: answer } });
      await fireEvent.submit(input.closest('form')!);
      expect(screen.getByText('Correct · Верно!', { exact: false }).textContent).toContain(answer);
      await fireEvent.click(screen.getByRole('button', { name: /^(Next|See the result)/u }));
    }

    expect(screen.getByText('Correct · Верно: 2 / 2')).toBeTruthy();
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
