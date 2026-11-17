import { afterEach, describe, expect, it } from 'vitest';
import { cleanup, render, screen } from '@testing-library/svelte';
import VocabularyPicture from '../src/lib/VocabularyPicture.svelte';

afterEach(cleanup);

describe('маленькая иллюстрация', () => {
  it('рисует предмет, не раскрывая эстонский ответ в подписи', () => {
    const { container } = render(VocabularyPicture, { word: 'õun', hint: 'apple · яблоко', size: 44 });
    const picture = screen.getByRole('img', { name: 'apple · яблоко' });
    const image = container.querySelector('img');
    expect(image?.getAttribute('src')).toBe('/word-pictures/apple.webp');
    expect(image?.getAttribute('alt')).toBe('');
    expect(image?.getAttribute('width')).toBe('44');
    expect(image?.getAttribute('height')).toBe('44');
    expect(image?.getAttribute('loading')).toBe('lazy');
    expect(image?.getAttribute('decoding')).toBe('async');
    expect(picture.getAttribute('style')).toContain('44px');
    expect(picture.textContent).not.toContain('õun');
    expect(picture.outerHTML).not.toContain('aria-label="õun"');
  });

  it('сохраняет смысловой знак рядом с растровым рисунком', () => {
    const { container } = render(VocabularyPicture, { word: 'minema', hint: 'go' });
    expect(container.querySelector('img')?.getAttribute('src')).toBe('/word-pictures/walk.webp');
    expect(container.querySelector('.badge')?.textContent).toBe('→');
    expect(screen.getAllByRole('img')).toHaveLength(1);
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
    expect(container.querySelector('img')).toBeNull();
    expect(screen.queryByRole('img')).toBeNull();
  });
});
