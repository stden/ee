// Источники слов для тренажёров: ответы API и локальные списки, приведённые к QuizItem.

import { type QuizItem, normalize, single } from './quiz';
import { NUMBER_POOL, numberToEstonian } from './numbers';
import { pastSentences } from './pastSentences';
import { words as cardWords } from './wordCards';
import { translationText } from './dictionaryTranslations.js';

export type Word = {
  id: number;
  word: string;
  translation: string;
  ru: string;
  tr?: string;
  difficulty: string;
  picture: string | null;
};

// Цвета подсветки форм; имена совпадают с FormColor в eesti-trainer-backend и классами в formColors.css.
export type VerbColor = 'green' | 'yellow' | 'cyan' | 'magenta';

export type Verb = {
  id: number;
  ma: string;
  da: string;
  n: string;
  en: string;
  ru: string;
  tr?: string;
  // "forms" — на листе даны все три формы, "n" — выделена только форма N, "" — без выделения.
  highlight: string;
  picture: string | null;
  ma_color: VerbColor | null;
  da_color: VerbColor | null;
  n_color: VerbColor | null;
  level?: string;
};

export type Pair = {
  id: number;
  group: string;
  sg: string;
  pl: string;
  en: string;
  ru: string;
  tr?: string;
  picture: string | null;
};

export type VocabularyWord = {
  word: string;
  en: string;
  ru: string;
  tr?: string;
};

export type VocabularyTheme = {
  theme: string;
  ru: string;
  en: string;
  tr?: string;
  words: VocabularyWord[];
};

export type Vocabulary = {
  themes: VocabularyTheme[];
};

// Статья слова в Sõnaveeb: формы, значения, произношение.
export function sonaveebUrl(word: string): string {
  return `https://sonaveeb.ee/search/unif/dlall/dsall/${encodeURIComponent(word)}`;
}

export async function fetchJson<T>(url: string): Promise<T> {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(`HTTP error! status: ${response.status}`);
  }
  return response.json();
}

// Квадратные скобки в данных чередования отмечают изменяющуюся часть слова.
export function plainWord(word: string): string {
  return word.replace(/[[\]]/g, '').toLowerCase();
}

export function wordItems(words: Word[]): QuizItem[] {
  return words.map((word) => single(translationText(word.translation, word.ru, word.tr), word.word, word.picture));
}

export function verbItems(verbs: Verb[]): QuizItem[] {
  return verbs.map((verb) => ({
    prompt: translationText(verb.en, verb.ru, verb.tr),
    picture: verb.picture,
    blanks: [
      { label: 'MA', answer: verb.ma },
      { label: 'DA', answer: verb.da },
      { label: 'N (ma ...)', answer: verb.n },
    ],
  }));
}

export function gradationItems(pairs: Pair[]): QuizItem[] {
  return pairs.map((pair) => ({
    prompt: translationText(pair.en, pair.ru, pair.tr),
    picture: pair.picture,
    blanks: [
      { label: '1 · singular · единственное', answer: plainWord(pair.sg) },
      { label: 'K · plural · множественное', answer: plainWord(pair.pl) },
    ],
  }));
}

export function numberItems(): QuizItem[] {
  return NUMBER_POOL.map((n) => single(String(n), numberToEstonian(n)));
}

export function sentenceItems(): QuizItem[] {
  return pastSentences.map((sentence) => ({
    prompt: sentence.template.replace(/\{\d+\}/g, '___'),
    blanks: sentence.blanks.map((blank) => ({ label: `${blank.en} · ${blank.ru}`, answer: blank.answer })),
  }));
}

export function vocabularyItems(themes: VocabularyTheme[]): QuizItem[] {
  return themes.flatMap((theme) => theme.words.map((entry) => single(translationText(entry.en, entry.ru, entry.tr), entry.word)));
}

// Карточки второго раздела используют тот же порядок переводов, что и словарь API.
export function cardItems(): QuizItem[] {
  return cardWords.map((card) => single(translationText(card.en, card.translation, card.tr), card.word));
}

// Одно и то же слово может прийти из нескольких источников (üks — число и слово из текста).
export function dedupe(items: QuizItem[]): QuizItem[] {
  const seen = new Set<string>();
  return items.filter((item) => {
    const key = item.blanks.map((blank) => normalize(blank.answer)).join('|');
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
}
