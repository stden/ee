import { cleanup, fireEvent, render, within } from '@testing-library/svelte';
import { afterEach, expect, it } from 'vitest';
import ExternalCaseTrainer from '../src/lib/ExternalCaseTrainer.svelte';
import { externalCaseQuestions } from '../src/lib/externalCaseQuestions';

afterEach(cleanup);

it('checks both endings of a two-gap sentence independently', async () => {
  const view = render(ExternalCaseTrainer);
  const check = () => view.getByRole('button', { name: /Kontrolli/ }) as HTMLButtonElement;
  for (const item of externalCaseQuestions.slice(0, 8)) {
    await fireEvent.click(view.getByRole('radio', { name: '-' + item.answers[0], exact: true }));
    await fireEvent.click(check());
    await fireEvent.click(view.getByRole('button', { name: /Edasi/ }));
  }

  const groups = view.getAllByRole('group', { name: /^Lõpp/ });
  expect(groups).toHaveLength(2);
  expect(check().disabled).toBe(true);
  await fireEvent.click(within(groups[0]).getByRole('radio', { name: '-le', exact: true }));
  expect(check().disabled).toBe(true);
  await fireEvent.click(within(groups[1]).getByRole('radio', { name: '-lt', exact: true }));
  expect(check().disabled).toBe(false);
  await fireEvent.click(check());
  expect(view.getByRole('status').textContent).toContain('Koerale ei meeldi kassid, aga kassile ei meeldi koerad.');
});

it('scores 25 sentences and can repeat only the missed exercises', async () => {
  const view = render(ExternalCaseTrainer);

  for (const [index, item] of externalCaseQuestions.entries()) {
    const groups = view.getAllByRole('group', { name: /^Lõpp/ });
    for (const [gap, answer] of item.answers.entries()) {
      const choice = index === 0 ? '-le' : '-' + answer;
      await fireEvent.click(within(groups[gap]).getByRole('radio', { name: choice, exact: true }));
    }
    await fireEvent.click(view.getByRole('button', { name: /Kontrolli/ }));
    await fireEvent.click(view.getByRole('button', { name: /Edasi|Tulemus/ }));
  }

  expect(view.getByRole('heading', { name: /24 \/ 25/ })).toBeTruthy();
  await fireEvent.click(view.getByRole('button', { name: /Korda vigu/ }));
  expect(view.getByText('1 / 1')).toBeTruthy();
  const check = view.getByRole('button', { name: /Kontrolli/ }) as HTMLButtonElement;
  expect(check.disabled).toBe(true);
  await fireEvent.click(view.getByRole('radio', { name: '-lt', exact: true }));
  await fireEvent.click(check);
  expect(view.getByRole('status').textContent).toContain('Õige');
  await fireEvent.click(view.getByRole('button', { name: /Tulemus/ }));
  await fireEvent.click(view.getByRole('button', { name: /Alusta uuesti/ }));
  expect(view.getByText('1 / 25')).toBeTruthy();
});

it('accepts a long pronoun form and shows the alternative forms', async () => {
  const view = render(ExternalCaseTrainer);
  await fireEvent.click(view.getByRole('button', { name: /Asesõnad/ }));
  expect(view.getByText('1 / 35')).toBeTruthy();

  const input = view.getByRole('textbox', { name: /Vastus/ });
  await fireEvent.input(input, { target: { value: ' Minule ' } });
  await fireEvent.click(view.getByRole('button', { name: /Kontrolli/ }));
  expect(view.getByRole('status').textContent).toContain('Õige!');
  expect(view.getByRole('status').textContent).toContain('mulle / minule');

  await fireEvent.click(view.getByRole('button', { name: /Edasi/ }));
  expect(view.getByText('2 / 35')).toBeTruthy();
  expect((input as HTMLInputElement).value).toBe('');
});
