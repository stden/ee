import type { QuizItem } from './quiz';
import { translationText } from './dictionaryTranslations.js';

export type VerbForm = {
  ma: string;
  da: string;
  present: string;
  pastMa: string;
  pastTa: string;
  en: string;
  ru: string;
  tr: string;
};

export const verbForms: VerbForm[] = [
  { ma: 'panema', da: 'panna', present: 'panen', pastMa: 'panin', pastTa: 'pani', en: 'to put', ru: 'класть', tr: 'koymak' },
  { ma: 'andma', da: 'anda', present: 'annan', pastMa: 'andsin', pastTa: 'andis', en: 'to give', ru: 'давать', tr: 'vermek' },
  { ma: 'saama', da: 'saada', present: 'saan', pastMa: 'sain', pastTa: 'sai', en: 'to get', ru: 'получать', tr: 'almak' },
  { ma: 'saatma', da: 'saata', present: 'saadan', pastMa: 'saatsin', pastTa: 'saatis', en: 'to send', ru: 'посылать', tr: 'göndermek' },
  { ma: 'naerma', da: 'naerda', present: 'naeran', pastMa: 'naersin', pastTa: 'naeris', en: 'to laugh', ru: 'смеяться', tr: 'gülmek' },
  { ma: 'nutma', da: 'nutta', present: 'nutan', pastMa: 'nutsin', pastTa: 'nuttis', en: 'to cry', ru: 'плакать', tr: 'ağlamak' },
  { ma: 'maksma', da: 'maksta', present: 'maksan', pastMa: 'maksin', pastTa: 'maksis', en: 'to pay', ru: 'платить', tr: 'ödemek' },
  { ma: 'pesema', da: 'pesta', present: 'pesen', pastMa: 'pesin', pastTa: 'pesi', en: 'to wash', ru: 'мыть', tr: 'yıkamak' },
  { ma: 'reisima', da: 'reisida', present: 'reisin', pastMa: 'reisisin', pastTa: 'reisis', en: 'to travel', ru: 'путешествовать', tr: 'seyahat etmek' },
  { ma: 'tõlkima', da: 'tõlkida', present: 'tõlgin', pastMa: 'tõlkisin', pastTa: 'tõlkis', en: 'to translate', ru: 'переводить', tr: 'çevirmek' },
  { ma: 'hilinema', da: 'hilineda', present: 'hilinen', pastMa: 'hilinesin', pastTa: 'hilines', en: 'to be late', ru: 'опаздывать', tr: 'geç kalmak' },
  { ma: 'helistama', da: 'helistada', present: 'helistan', pastMa: 'helistasin', pastTa: 'helistas', en: 'to call', ru: 'звонить', tr: 'telefon etmek' },
  { ma: 'tegema', da: 'teha', present: 'teen', pastMa: 'tegin', pastTa: 'tegi', en: 'to do', ru: 'делать', tr: 'yapmak' },
];

export type Tense = 'present' | 'pastMa' | 'pastTa';

export const tenseLabels: Record<Tense, string> = {
  present: 'Present · Настоящее (ma)',
  pastMa: 'Past · Прошедшее (ma)',
  pastTa: 'Past · Прошедшее (ta)',
};

export const allTenses: Tense[] = ['present', 'pastMa', 'pastTa'];

export const pastTenses: Tense[] = ['pastMa', 'pastTa'];

export function verbQuizItems(tenses: Tense[]): QuizItem[] {
  return verbForms.map((verb) => ({
    prompt: `${verb.ma} — ${translationText(verb.en, verb.ru, verb.tr)}`,
    blanks: tenses.map((tense) => ({ label: tenseLabels[tense], answer: verb[tense] })),
  }));
}
