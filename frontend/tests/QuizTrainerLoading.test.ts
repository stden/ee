import { afterEach, expect, it, vi } from 'vitest';
import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import QuizTrainer from '../src/lib/QuizTrainer.svelte';
import { single } from '../src/lib/quiz';

afterEach(cleanup);

it('показывает ошибку загрузки прогресса, сохраняя возможность тренироваться', async () => {
  vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('offline')));
  render(QuizTrainer, { items: [single('Ma tahan ___', 'töötada')] });
  await screen.findByText('Progress unavailable · прогресс недоступен: offline');
  const input = screen.getByRole('textbox') as HTMLInputElement;
  expect(input.disabled).toBe(false);
  await fireEvent.input(input, { target: { value: 'töötada' } });
  await fireEvent.submit(screen.getByRole('button', { name: 'Kontrolli' }).closest('form')!);
  await screen.findByText('Progress not saved · прогресс не сохранён: offline');
  expect(screen.getByText('Õige!', { exact: false })).toBeTruthy();
});
