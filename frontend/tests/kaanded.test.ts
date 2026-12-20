import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import KaandedTrainer from '../src/lib/KaandedTrainer.svelte';
import { acceptedAnswers, blankParts, completeSentence, kaandedItems, memoryRules } from '../src/lib/kaanded';

const ENDINGS = {
  inessiiv: 's',
  illatiiv: 'sse',
  adessiiv: 'l',
  allatiiv: 'le',
  ablatiiv: 'lt',
  elatiiv: 'st',
  komitatiiv: 'ga',
  abessiiv: 'ta',
  terminatiiv: 'ni',
} as const;

describe('kaanded data', () => {
  it('has one blank in every sentence', () => {
    for (const item of kaandedItems) {
      expect(item.sentence.split('___')).toHaveLength(2);
      expect(completeSentence(item)).not.toContain('___');
    }
  });

  it('keeps the blank parts around the gap', () => {
    expect(blankParts(kaandedItems[0])).toEqual(['Pere elab ', '.']);
  });

  it('follows the memory rule: the ending depends on the case', () => {
    for (const item of kaandedItems) {
      expect(item.answer.endsWith(ENDINGS[item.case])).toBe(true);
    }
  });

  it('gives one memory rule per case', () => {
    expect(memoryRules.map((rule) => rule.ending)).toEqual(['-s', '-sse', '-l', '-le', '-lt', '-st', '-ga', '-ta', '-ni']);
  });

  it('accepts alternative forms as correct answers', () => {
    const item = kaandedItems.find((entry) => entry.base === 'lõbus pidu');
    expect(acceptedAnswers(item!)).toEqual(['lõbusas peos', 'lõbusal peol']);
  });
});

describe('KaandedTrainer', () => {
  it('shows the memory block', () => {
    render(KaandedTrainer);
    expect(screen.getByText(/Как запомнить/)).toBeTruthy();
  });

  it('accepts the correct form', async () => {
    render(KaandedTrainer);
    await fireEvent.input(screen.getByLabelText('vastus: uus maja'), { target: { value: 'Uues majas' } });
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli/ }));
    expect(screen.getByText(/^Õige!/)).toBeTruthy();
    expect(screen.getByText('Õiged · верно: 1 / 1')).toBeTruthy();
  });

  it('shows the answer after a wrong try', async () => {
    render(KaandedTrainer);
    await fireEvent.input(screen.getByLabelText('vastus: uus maja'), { target: { value: 'uus maja' } });
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli/ }));
    expect(screen.getByText('uues majas', { selector: 'strong' })).toBeTruthy();
    expect(screen.getByText('Õiged · верно: 0 / 1')).toBeTruthy();
  });

  it('lists every completed sentence', async () => {
    render(KaandedTrainer);
    await fireEvent.click(screen.getByRole('button', { name: /Kõik lauseid/ }));
    expect(screen.getByText('Pere elab uues majas.')).toBeTruthy();
    expect(screen.getByText('Aga sina? – Mina olen igavas koosolekus.')).toBeTruthy();
  });

  it('shows progress through all items in order', async () => {
    render(KaandedTrainer);
    expect(screen.getByText(`Пункт 1 из ${kaandedItems.length}`)).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Järgmine/ }));
    expect(screen.getByText(`Пункт 2 из ${kaandedItems.length}`)).toBeTruthy();
  });

  it('goes through every item once and reports the total', async () => {
    render(KaandedTrainer);
    for (const entry of kaandedItems) {
      await fireEvent.input(screen.getByLabelText(`vastus: ${entry.base}`), { target: { value: entry.answer } });
      await fireEvent.click(screen.getByRole('button', { name: /Kontrolli/ }));
      await fireEvent.click(screen.getByRole('button', { name: /Järgmine|Lõpeta/ }));
    }
    expect(screen.getByText(`Готово · итог: ${kaandedItems.length} / ${kaandedItems.length}`)).toBeTruthy();
    expect(screen.getByText('Все верно! · все правильно')).toBeTruthy();
  });
});

describe('KaandedTrainer modes and summary', () => {
  it('switches to random mode and moves on without progress', async () => {
    render(KaandedTrainer);
    await fireEvent.click(screen.getByRole('button', { name: /Случайно/ }));
    expect(screen.queryByText(/Пункт 1 из/)).toBeNull();
    await fireEvent.click(screen.getByRole('button', { name: /Järgmine/ }));
    expect(screen.queryByText(/Пункт/)).toBeNull();
  });

  it('shows mistakes in the summary and restarts from the first item', async () => {
    render(KaandedTrainer);
    for (const [i, entry] of kaandedItems.entries()) {
      const value = i === 0 ? 'vale' : entry.answer;
      await fireEvent.input(screen.getByLabelText(`vastus: ${entry.base}`), { target: { value } });
      await fireEvent.click(screen.getByRole('button', { name: /Kontrolli/ }));
      await fireEvent.click(screen.getByRole('button', { name: /Järgmine|Lõpeta/ }));
    }
    expect(screen.getByText(`Готово · итог: ${kaandedItems.length - 1} / ${kaandedItems.length}`)).toBeTruthy();
    expect(screen.getByText('Pere elab uues majas.')).toBeTruthy();
    await fireEvent.click(screen.getByRole('button', { name: /Начать заново/ }));
    expect(screen.getByText(`Пункт 1 из ${kaandedItems.length}`)).toBeTruthy();
  });
});

describe('KaandedTrainer switching modes back', () => {
  it('returns to sequential progress after random mode', async () => {
    render(KaandedTrainer);
    await fireEvent.click(screen.getByRole('button', { name: /Случайно/ }));
    await fireEvent.click(screen.getByRole('button', { name: /По порядку/ }));
    expect(screen.getByText(`Пункт 1 из ${kaandedItems.length}`)).toBeTruthy();
  });
});
