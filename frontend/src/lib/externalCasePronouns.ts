export type PronounCaseId = 'le' | 'l' | 'lt' | 'ga' | 'ta';

export const pronounCases: { id: PronounCaseId; question: string; en: string; ru: string }[] = [
  { id: 'le', question: 'Kellele?', en: 'To whom?', ru: 'Кому?' },
  { id: 'l', question: 'Kellel?', en: 'Who has …?', ru: 'У кого …?' },
  { id: 'lt', question: 'Kellelt?', en: 'From whom?', ru: 'От кого?' },
  { id: 'ga', question: 'Kellega?', en: 'With whom?', ru: 'С кем?' },
  { id: 'ta', question: 'Kelleta?', en: 'Without whom?', ru: 'Без кого?' },
];

// Первый вариант соответствует таблице урока. Дополнительные формы сверены со справочником EKI.
export const pronounRows: { pronoun: string; en: string; ru: string; forms: Record<PronounCaseId, string[]> }[] = [
  {
    pronoun: 'mina',
    en: 'I',
    ru: 'я',
    forms: { le: ['mulle', 'minule'], l: ['mul', 'minul'], lt: ['minult', 'mult'], ga: ['minuga', 'muga'], ta: ['minuta'] },
  },
  {
    pronoun: 'sina',
    en: 'you (singular)',
    ru: 'ты',
    forms: { le: ['sulle', 'sinule'], l: ['sul', 'sinul'], lt: ['sinult', 'sult'], ga: ['sinuga', 'suga'], ta: ['sinuta'] },
  },
  {
    pronoun: 'tema',
    en: 'he / she',
    ru: 'он / она',
    forms: { le: ['talle', 'temale'], l: ['tal', 'temal'], lt: ['temalt', 'talt'], ga: ['temaga', 'taga'], ta: ['temata'] },
  },
  {
    pronoun: 'see',
    en: 'this / that',
    ru: 'это / то',
    forms: { le: ['sellele'], l: ['sellel', 'sel'], lt: ['sellelt', 'selt'], ga: ['sellega', 'seega'], ta: ['selleta'] },
  },
  {
    pronoun: 'meie',
    en: 'we',
    ru: 'мы',
    forms: { le: ['meile'], l: ['meil'], lt: ['meilt'], ga: ['meiega'], ta: ['meieta'] },
  },
  {
    pronoun: 'teie',
    en: 'you (plural or formal)',
    ru: 'вы',
    forms: { le: ['teile'], l: ['teil'], lt: ['teilt'], ga: ['teiega'], ta: ['teieta'] },
  },
  {
    pronoun: 'nemad',
    en: 'they',
    ru: 'они',
    forms: { le: ['neile', 'nendele'], l: ['neil', 'nendel'], lt: ['nendelt', 'neilt'], ga: ['nendega'], ta: ['nendeta'] },
  },
];
