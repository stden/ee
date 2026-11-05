import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen } from '@testing-library/svelte';
import VocabularyPicture from '../src/lib/VocabularyPicture.svelte';

afterEach(cleanup);

describe('маленькая иллюстрация', () => {
  it('рисует предмет, не раскрывая эстонский ответ в подписи', () => {
    const { container } = render(VocabularyPicture, { word: 'õun', hint: 'apple · яблоко', size: 44 });
    const picture = screen.getByRole('img', { name: 'apple · яблоко' });
    expect(container.querySelector('use')?.getAttribute('href')).toContain('#apple');
    expect(picture.getAttribute('style')).toContain('44px');
    expect(picture.textContent).not.toContain('õun');
    expect(picture.outerHTML).not.toContain('aria-label="õun"');
  });

  it('сохраняет образцы цветов', () => {
    const { container } = render(VocabularyPicture, { word: 'roheline', hint: 'green', picture: '#00ff00' });
    expect(screen.getByRole('img', { name: 'green' })).toBeTruthy();
    expect((container.querySelector('.swatch') as HTMLElement).style.background).toBe('rgb(0, 255, 0)');
  });

  it('оставляет предоставленную картинку для нового неизвестного слова', () => {
    render(VocabularyPicture, { word: 'uus-tundmatu', hint: 'new word', picture: '🧩' });
    expect(screen.getByRole('img', { name: 'new word' }).textContent).toContain('🧩');
  });

  it('не подставляет случайный рисунок незнакомому слову', () => {
    const { container } = render(VocabularyPicture, { word: 'uus-tundmatu' });
    expect(container.querySelector('svg')).toBeNull();
    expect(screen.queryByRole('img')).toBeNull();
  });
});
