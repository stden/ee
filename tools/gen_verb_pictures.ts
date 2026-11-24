// Экспорт смысловых иллюстраций для статического справочника /verb/.
import { readFileSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { baseWordIllustration, type WordIllustration } from '../frontend/src/lib/wordIllustrations';

const root = fileURLToPath(new URL('../', import.meta.url));
const sourcePath = resolve(root, 'tools/data/eki_a1_b1_verbs.tsv');
const overridesPath = resolve(root, 'tools/data/verb_picture_overrides.json');
const outputPath = resolve(root, 'tools/data/verb_reference_pictures.json');
const spritePath = resolve(root, 'frontend/public/word-illustrations.svg');

type PictureChoices = Record<string, WordIllustration>;
const directionBadges: Record<string, string> = {
  alla: '↓', edasi: '→', ette: '→', järele: '←', kõrvale: '↗', ligi: '←',
  maha: '↓', peale: '↑', pealt: '↓', püsti: '↑', ringi: '↔', sisse: '→',
  taga: '←', tagasi: '←', välja: '→', ära: '→', ülal: '↑', üle: '↗',
  üles: '↑', üleval: '↑', ümber: '↔',
};

export function resolvePicture(lemma: string, overrides: PictureChoices): WordIllustration {
  const exact = baseWordIllustration(lemma) ?? overrides[lemma];
  if (exact) return { ...exact };

  const words = lemma.split(' ');
  const head = words.pop()!;
  const scene = baseWordIllustration(head) ?? overrides[head];
  if (!scene) throw new Error(`Нет смысловой иллюстрации для ${lemma}`);
  const prefix = words.join(' ');
  const badge = scene.badge ?? directionBadges[prefix];
  return badge ? { ...scene, badge } : { ...scene };
}

export function validatePicture(lemma: string, picture: WordIllustration, symbols: Set<string>): void {
  if (!picture || typeof picture.icon !== 'string' || !symbols.has(picture.icon)) {
    throw new Error(`Неизвестный рисунок ${picture?.icon} для ${lemma}`);
  }
  if (picture.badge !== undefined && typeof picture.badge !== 'string') {
    throw new Error(`Некорректный знак иллюстрации для ${lemma}`);
  }
}

function main(): void {
  const overrides: PictureChoices = JSON.parse(readFileSync(overridesPath, 'utf8'));
  const sprite = readFileSync(spritePath, 'utf8');
  const symbols = new Set([...sprite.matchAll(/<symbol\b[^>]*\bid="([^"]+)"/g)]
    .map((match) => match[1]));
  if (!symbols.size) throw new Error(`В ${spritePath} нет SVG-символов`);
  for (const [lemma, picture] of Object.entries(overrides)) validatePicture(lemma, picture, symbols);

  const lines = readFileSync(sourcePath, 'utf8').trimEnd().split(/\r?\n/);
  if (lines.shift() !== 'LEMMA\tPOS\tSAGEDUS\tTASE') throw new Error('Неизвестный формат списка EKI');
  const pictures: PictureChoices = {};
  for (const line of lines) {
    const [lemma, pos, , level] = line.split('\t');
    if (!lemma || pos !== 'V' || !['A1', 'A2', 'B1'].includes(level)) {
      throw new Error(`Некорректная строка EKI: ${line}`);
    }
    if (Object.hasOwn(pictures, lemma)) throw new Error(`Повтор глагола: ${lemma}`);
    const picture = resolvePicture(lemma, overrides);
    validatePicture(lemma, picture, symbols);
    pictures[lemma] = picture;
  }
  writeFileSync(outputPath, `${JSON.stringify(pictures, null, 2)}\n`);
  console.log(`${Object.keys(pictures).length} смысловых иллюстраций → tools/data/verb_reference_pictures.json`);
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
