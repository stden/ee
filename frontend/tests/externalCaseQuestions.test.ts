import { existsSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { describe, expect, it } from 'vitest';
import { externalCaseQuestions } from '../src/lib/externalCaseQuestions';

const pictures = resolve(dirname(fileURLToPath(import.meta.url)), '../public/word-pictures');

describe('задания на окончания -le, -l и -lt', () => {
  it('сохраняют все 25 строк листа, в том числе строку с двумя пропусками', () => {
    expect(externalCaseQuestions.map(({ id }) => id)).toEqual(Array.from({ length: 25 }, (_, index) => index + 1));
    expect(externalCaseQuestions.flatMap(({ answers }) => answers)).toHaveLength(26);
    expect(externalCaseQuestions[8]).toMatchObject({
      parts: ['Koera', ' ei meeldi kassid, aga kassi', ' ei meeldi koerad.'],
      answers: ['le', 'le'],
    });
    expect(externalCaseQuestions[24].answers).toEqual(['le']);
  });

  it('дают окончание для каждого пропуска, два перевода и существующую иллюстрацию', () => {
    for (const { parts, answers, en, ru, picture } of externalCaseQuestions) {
      expect(parts).toHaveLength(answers.length + 1);
      expect(answers.length).toBeGreaterThan(0);
      expect(parts.slice(0, -1).every((part) => /\p{L}$/u.test(part))).toBe(true);
      expect(answers.every((answer) => ['le', 'l', 'lt'].includes(answer))).toBe(true);
      expect(en.trim()).not.toBe('');
      expect(ru.trim()).not.toBe('');
      expect(existsSync(resolve(pictures, `${picture}.webp`)), picture).toBe(true);
    }
  });
});
