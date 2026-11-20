// Четырёхъязычный словарь для печати. Вывод JSON можно перенаправить в файл.
import { readdirSync, readFileSync } from 'node:fs';
import catalog from '../backend/eesti-trainer-backend/data/turkish_translations.json' with { type: 'json' };
import vocabulary from '../backend/eesti-trainer-backend/data/b1_vocabulary.json' with { type: 'json' };
import { words } from '../frontend/src/lib/wordCards.ts';
import { wordIllustration } from '../frontend/src/lib/wordIllustrations.ts';

const contextKey = (word, en, ru) => JSON.stringify([word, en, ru]);
const headings = new Set(vocabulary.themes.map(({ theme, en, ru }) => contextKey(theme, en, ru)));
const entries = catalog.filter(({ word, en, ru }) => !headings.has(contextKey(word, en, ru)));
const cards = words.map(({ word, en, translation, tr }) => ({ word, en, ru: translation, tr }));

const artworkPath = '/frontend/public/word-pictures/';
const artworkFiles = new Set(readdirSync(new URL('..' + artworkPath, import.meta.url)));

// Тот же образец, который используется в упражнении «Цвета».
const seed = readFileSync(new URL('../backend/eesti-trainer-backend/src/main.rs', import.meta.url), 'utf8');
const colorRows = seed.match(/const COLORS\s*:[\s\S]*?=\s*&\[([\s\S]*?)\];/)?.[1];
if (!colorRows) throw new Error('Не найдена палитра COLORS');
const swatches = new Map();
const colorTuple = /\(\s*\d+\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"([^"]+)"\s*,\s*"(#[\da-fA-F]{6})"\s*,?\s*\)/g;
for (const [, word, en, ru, hex] of colorRows.matchAll(colorTuple)) {
  swatches.set(contextKey(word, en, ru), hex);
}
if (!swatches.size) throw new Error('Не найдены образцы цветов в COLORS');

// Некоторые рисунки в тематическом тренажёре показывают лишь соседнее понятие.
// В отдельной словарной строке божья коровка легко запоминается как «клещ».
const indirectScenes = {
  bandage: ['salv'],
  basket: ['hääletama', 'valimised'],
  carry: ['ettekandja'],
  cheese: ['kohupiim'],
  deer: ['põder'],
  game: ['lauamäng'],
  hospital: ['kiirabi'],
  insect: ['puuk'],
  meat: ['hakkliha'],
  milk: ['hapukoor'],
  mountain: ['küngas'],
  palette: ['vikerkaar'],
  tree: ['põõsas'],
  washing: ['nõudepesumasin', 'nõusid pesema'],
};

function pictureFields(word, en) {
  // Для совмещённой статьи выбираем сцену, только когда она подходит всем значениям.
  const scenes = en.split(';').map(meaning => {
    if (word === 'avar' && meaning.includes('loose')) return { icon: 'clothes', badge: '↔' };
    if (word === 'kohus') return { icon: 'building' };
    return wordIllustration(word, meaning);
  });
  const scene = scenes[0];
  if (!scene || !scenes.every(other => other?.icon === scene.icon && other.badge === scene.badge)) return {};
  if (indirectScenes[scene.icon]?.includes(word)) return {};
  const filename = scene.icon + '.webp';
  if (!artworkFiles.has(filename)) return {};
  return { picture: artworkPath + filename, ...(scene.badge && { badge: scene.badge }) };
}

const unique = new Map();
for (let { word, en, ru, tr } of [...entries, ...cards]) {
  // Форма из учебного источника сохранена вместе с нормативным инфинитивом.
  if (word === 'võtama' && en === 'to take') {
    en += ' (source spelling, standard form: võtma)';
    ru += ' (написание в источнике, нормативная форма: võtma)';
    tr += ' (kaynak yazımı, standart biçim: võtma)';
  }
  const row = { word, en, ru, tr };
  const swatch = swatches.get(contextKey(word, en, ru));
  unique.set(JSON.stringify(row), { ...row, ...(swatch ? { swatch } : pictureFields(word, en)) });
}

const estonian = new Intl.Collator('et');
const sorted = [...unique.values()].sort((a, b) => estonian.compare(a.word, b.word));
process.stdout.write(JSON.stringify(sorted) + '\n');
