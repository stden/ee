import { fireEvent, render, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import LihtminevikTrainer from '../src/lib/LihtminevikTrainer.svelte';
import { lihtminevikVerbs } from '../src/lib/lihtminevikForms';
import { verbForms } from '../src/lib/verbForms';
import {
  countCorrect,
  emptyAnswers,
  expectedAnswers,
  isCorrect,
  normalizeAnswer,
  pickOtherIndex,
} from '../src/lib/lihtminevik';

const raakima = lihtminevikVerbs.find((verb) => verb.ma === 'rääkima');

describe('lihtminevik logic', () => {
  it('ignores case and extra spaces', () => {
    expect(normalizeAnswer('  Rääkisin   ')).toBe('rääkisin');
    expect(isCorrect('rääkisin', ' RÄÄKISIN ')).toBe(true);
    expect(isCorrect('rääkisin', 'rääkisid')).toBe(false);
  });

  it('expects the negative participle without the fixed «ei»', () => {
    const verb = { ma: 'x', forms: emptyAnswers(), negative: 'ei rääkinud' };
    expect(expectedAnswers(verb).negative).toBe('rääkinud');
  });

  it('counts correct fields out of all seven', () => {
    const expected = { ma: 'a', sa: 'b', ta: 'c', me: 'd', te: 'e', nad: 'f', negative: 'g' };
    const typed = { ...expected, ta: 'wrong', negative: '' };
    expect(countCorrect(expected, typed)).toBe(5);
  });

  it('picks a different verb index', () => {
    expect(pickOtherIndex(5, 2, () => 0)).toBe(3);
    expect(pickOtherIndex(5, 4, () => 0.999)).toBe(3);
    expect(pickOtherIndex(1, 0)).toBe(0);
  });
});

describe('generated lihtminevik data', () => {
  it('matches the worksheet for rääkima', () => {
    expect(raakima).toEqual({
      ma: 'rääkima',
      forms: {
        ma: 'rääkisin',
        sa: 'rääkisid',
        ta: 'rääkis',
        me: 'rääkisime',
        te: 'rääkisite',
        nad: 'rääkisid',
      },
      negative: 'ei rääkinud',
    });
  });

  it('gives every verb six forms and a negative starting with «ei»', () => {
    const knownVerbs = new Set(verbForms.map((item) => item.ma));
    expect(lihtminevikVerbs).toHaveLength(814);
    for (const verb of lihtminevikVerbs) {
      expect(knownVerbs.has(verb.ma)).toBe(true);
      expect(Object.values(verb.forms)).toHaveLength(6);
      expect(verb.negative.startsWith('ei ')).toBe(true);
    }
  });
});

describe('LihtminevikTrainer', () => {
  it('shows all correct answers and the score', async () => {
    render(LihtminevikTrainer);
    const select = screen.getByRole('combobox') as HTMLSelectElement;
    const index = lihtminevikVerbs.findIndex((verb) => verb.ma === 'rääkima');
    await fireEvent.change(select, { target: { selectedIndex: index } });

    const expected = expectedAnswers(raakima!);
    for (const [key, label] of [
      ['ma', 'ma: rääkima, lihtminevik'],
      ['sa', 'sa: rääkima, lihtminevik'],
      ['ta', 'ta: rääkima, lihtminevik'],
      ['me', 'me: rääkima, lihtminevik'],
      ['te', 'te: rääkima, lihtminevik'],
      ['nad', 'nad: rääkima, lihtminevik'],
    ] as const) {
      await fireEvent.input(screen.getByLabelText(label), { target: { value: raakima!.forms[key] } });
    }
    await fireEvent.input(screen.getByLabelText('ei, eitus: rääkima'), { target: { value: expected.negative } });
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli/ }));

    expect(screen.getByText('Õiged · верно: 7 / 7')).toBeTruthy();
  });

  it('shows the correct form next to a wrong answer', async () => {
    render(LihtminevikTrainer);
    const select = screen.getByRole('combobox') as HTMLSelectElement;
    const index = lihtminevikVerbs.findIndex((verb) => verb.ma === 'rääkima');
    await fireEvent.change(select, { target: { selectedIndex: index } });

    await fireEvent.input(screen.getByLabelText('ma: rääkima, lihtminevik'), { target: { value: 'rääkisi' } });
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli/ }));

    expect(screen.getByText('rääkisin')).toBeTruthy();
    expect(screen.getByText('Õiged · верно: 0 / 7')).toBeTruthy();
  });
});

describe('LihtminevikTrainer extra flows', () => {
  it('moves to another verb and clears the answers', async () => {
    render(LihtminevikTrainer);
    const select = screen.getByRole('combobox') as HTMLSelectElement;
    const index = lihtminevikVerbs.findIndex((verb) => verb.ma === 'rääkima');
    await fireEvent.change(select, { target: { selectedIndex: index } });
    await fireEvent.input(screen.getByLabelText('ma: rääkima, lihtminevik'), { target: { value: 'rääkisin' } });
    const before = select.value;
    await fireEvent.click(screen.getByRole('button', { name: /Järgmine verb/ }));
    expect(select.value).not.toBe(before);
    expect((screen.getByLabelText(/^ma: .*lihtminevik$/) as HTMLInputElement).value).toBe('');
  });

  it('shows the correct negative word when only the negative is wrong', async () => {
    render(LihtminevikTrainer);
    const select = screen.getByRole('combobox') as HTMLSelectElement;
    const index = lihtminevikVerbs.findIndex((verb) => verb.ma === 'rääkima');
    await fireEvent.change(select, { target: { selectedIndex: index } });
    for (const [key, label] of [
      ['ma', 'ma: rääkima, lihtminevik'],
      ['sa', 'sa: rääkima, lihtminevik'],
      ['ta', 'ta: rääkima, lihtminevik'],
      ['me', 'me: rääkima, lihtminevik'],
      ['te', 'te: rääkima, lihtminevik'],
      ['nad', 'nad: rääkima, lihtminevik'],
    ] as const) {
      await fireEvent.input(screen.getByLabelText(label), { target: { value: raakima!.forms[key] } });
    }
    await fireEvent.click(screen.getByRole('button', { name: /Kontrolli/ }));
    expect(screen.getByText('Õiged · верно: 6 / 7')).toBeTruthy();
    expect(screen.getByText('rääkinud')).toBeTruthy();
  });

  it('filters by level and search query and resets answers when the active verb is filtered out', async () => {
    render(LihtminevikTrainer);
    const select = screen.getByRole('combobox') as HTMLSelectElement;
    const raakimaIndex = lihtminevikVerbs.findIndex((verb) => verb.ma === 'rääkima');
    await fireEvent.change(select, { target: { selectedIndex: raakimaIndex } });
    await fireEvent.input(screen.getByLabelText('ma: rääkima, lihtminevik'), { target: { value: 'rääkisin' } });

    await fireEvent.click(screen.getByRole('button', { name: 'B1' }));
    expect(select.value).not.toBe('rääkima');
    expect(screen.getByText('B1', { selector: '.level' })).toBeTruthy();
    expect((screen.getByLabelText(/^ma: .*lihtminevik$/) as HTMLInputElement).value).toBe('');

    await fireEvent.click(screen.getByRole('button', { name: 'Kõik' }));
    const search = screen.getByRole('searchbox', { name: /Otsi verbi/ });
    await fireEvent.input(search, { target: { value: 'понимать' } });
    expect((screen.getByRole('combobox') as HTMLSelectElement).value).toBe('aru saama');

    await fireEvent.input(search, { target: { value: 'zzzzzz' } });
    expect(screen.getByText('Ühtegi sobivat verbi ei leitud.')).toBeTruthy();

    await fireEvent.input(search, { target: { value: '' } });
    expect((screen.getByRole('combobox') as HTMLSelectElement).options).toHaveLength(814);
  });
});
