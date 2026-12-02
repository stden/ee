import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, expect, it } from 'vitest';
import { wordIllustration } from '../src/lib/wordIllustrations';
import { words } from '../src/lib/wordCards';
import { verbForms } from '../src/lib/verbForms';

const root = resolve(process.cwd(), '..');
const vocabulary = JSON.parse(readFileSync(resolve(root, 'backend/eesti-trainer-backend/data/b1_vocabulary.json'), 'utf8'));
const b1Verbs = JSON.parse(readFileSync(resolve(root, 'backend/eesti-trainer-backend/data/b1_verbs.json'), 'utf8'));

describe('смысловые рисунки словаря', () => {
  it('покрывает каждое слово B1, карточки и локальные формы глаголов', () => {
    const entries = vocabulary.themes.flatMap((theme: { words: { word: string; en: string }[] }) => theme.words);
    for (const entry of [...entries, ...words]) {
      expect(wordIllustration(entry.word, entry.en), entry.word).toBeDefined();
    }
    for (const verb of verbForms) {
      for (const word of [verb.ma, verb.da, verb.present, verb.pastMa, verb.pastTa]) {
        expect(wordIllustration(word, verb.en), word).toBeDefined();
      }
    }
  });

  it('сохраняет диакритику, принимает регистр и метки чередования', () => {
    expect(wordIllustration('  ÕUN  ')?.icon).toBe('apple');
    expect(wordIllustration('KUR[K]', 'cucumber')?.icon).toBe('cucumber');
    expect(wordIllustration('oun')).toBeUndefined();
    expect(wordIllustration('')).toBeUndefined();
  });

  it('покрывает исходные упражнения, все MA/DA/N и оба числа чередования', () => {
    const source = readFileSync(resolve(root, 'backend/eesti-trainer-backend/src/main.rs'), 'utf8');
    const block = (name: string) => source.split(`const ${name}:`)[1].split('\n];')[0];
    // rustfmt разносит поля кортежа по строкам, поэтому между полями допускаем пробелы и переносы.
    const exercises = [...block('EXERCISES').matchAll(/\(\s*\d+,\s*"([^"]+)",\s*"([^"]+)"/g)];
    const verbs = [...block('VERBS').matchAll(/\(\s*\d+,\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)"/g)];
    const pairs = [...block('GRADATION').matchAll(/\(\s*\d+,\s*[^,\s]+,\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)"/g)];
    expect(exercises.length).toBeGreaterThan(0);
    expect(verbs.length).toBeGreaterThan(0);
    expect(pairs.length).toBeGreaterThan(0);
    for (const [, word, hint] of exercises) expect(wordIllustration(word, hint), word).toBeDefined();
    for (const [, ma, da, n, hint] of verbs) {
      for (const word of [ma, da, n]) expect(wordIllustration(word, hint), word).toBeDefined();
    }
    for (const [, sg, pl, hint] of pairs) {
      for (const word of [sg, pl]) expect(wordIllustration(word, hint), word).toBeDefined();
    }
  });

  it('различает значения омонимов по переводу', () => {
    expect(wordIllustration('kurk', 'cucumber · огурец')?.icon).toBe('cucumber');
    expect(wordIllustration('kurk', 'throat · горло')?.icon).toBe('throat');
    expect(wordIllustration('vastuvõtt', "doctor's appointment · приём врача")?.icon).toBe('doctor');
    expect(wordIllustration('vastuvõtt', 'reception · ресепшен')?.icon).toBe('building');
  });

  it('использует одну сценку для разных форм глагола и отмечает отрицание', () => {
    expect(wordIllustration('lugeda')).toEqual(wordIllustration('lugema'));
    expect(wordIllustration('ta luges')?.icon).toBe('read');
    expect(wordIllustration('ei kuule')).toEqual({ icon: 'ear', badge: '×' });
    expect(wordIllustration('nutsin')?.icon).toBe('cry');
  });

  it('каждая выбранная сцена существует в SVG-наборе', () => {
    const svg = readFileSync(resolve(root, 'frontend/public/word-illustrations.svg'), 'utf8');
    const ids = [...svg.matchAll(/<symbol\s+id="([^"]+)"/g)].map((match) => match[1]);
    expect(new Set(ids).size).toBe(ids.length);
    const entries = vocabulary.themes.flatMap((theme: { words: { word: string; en: string }[] }) => theme.words);
    for (const entry of [...entries, ...words]) {
      expect(ids, entry.word).toContain(wordIllustration(entry.word, entry.en)?.icon);
    }
    for (const verb of b1Verbs.verbs as { ma: string; da: string; n: string; en: string }[]) {
      for (const word of [verb.ma, verb.da, verb.n]) {
        expect(ids, word).toContain(wordIllustration(word, verb.en)?.icon);
      }
    }
    for (const verb of verbForms) {
      for (const word of [verb.ma, verb.da, verb.present, verb.pastMa, verb.pastTa]) {
        expect(ids, word).toContain(wordIllustration(word, verb.en)?.icon);
      }
    }
  });
});
