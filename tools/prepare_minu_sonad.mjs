import { readdirSync, readFileSync } from 'node:fs';
import vocabulary from '../backend/eesti-trainer-backend/data/b1_vocabulary.json' with { type: 'json' };
import { collectWordCards } from '../frontend/src/lib/wordCards.ts';
import { wordIllustration } from '../frontend/src/lib/wordIllustrations.ts';

const files = new Set(readdirSync(new URL('../frontend/public/word-pictures/', import.meta.url)));

function requirePicture(word, picture) {
  if (!picture || !files.has(picture.icon + '.webp')) {
    throw new Error(`Missing illustration for ${word}`);
  }
  return picture;
}

const themes = Object.fromEntries(vocabulary.themes.map(({ theme, words }) => [
  theme,
  words.map(({ word, en }) => requirePicture(word, wordIllustration(word, en))),
]));

const sheets = Object.fromEntries(['ainsus-mitmus', 'anatoomia', 'transport', 'loodus'].map(name => [
  name,
  readFileSync(new URL(`../content/vocabulary/${name}.csv`, import.meta.url), 'utf8'),
]));
const worksheets = Object.fromEntries(collectWordCards(sheets).filter(card => card.plural).map(card => [
  card.word,
  requirePicture(card.word, card.picture ? { icon: card.picture } : wordIllustration(card.word, card.en)),
]));

process.stdout.write(JSON.stringify({ themes, worksheets }) + '\n');
