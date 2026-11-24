import { translationText } from './dictionaryTranslations.js';
import { normalize, type QuizItem } from './quiz';

export type PatternKind = 'striped' | 'dotted' | 'floral' | 'checkered' | 'solid' | 'colorful';

export type PatternWord = {
  word: string;
  pattern: PatternKind;
  en: string;
  ru: string;
  tr: string;
  exampleEt: string;
  exampleRu: string;
};

export type ClothingWord = {
  word: string;
  en: string;
  ru: string;
  tr: string;
};

export type HomeworkBlank = {
  en: string;
  ru: string;
  verb: string;
  answer: string;
  alternatives?: string[];
};

export type HomeworkSentence = {
  id: number;
  template: string;
  blanks: HomeworkBlank[];
  estonian: string;
};

export const HOMEWORK_KEELEKLIKK_URL = 'https://www.keeleklikk.ee/en/A/lesson/9/3/17';
export const HOMEWORK_STORAGE_KEY = 'eesti-homework-lihtminevik-v1';

// Новые слова (mustrid): прилагательные для описания узоров одежды из письма Merike.
export const patternWords: PatternWord[] = [
  {
    word: 'triibuline',
    pattern: 'striped',
    en: 'striped',
    ru: 'полосатый',
    tr: 'çizgili',
    exampleEt: 'triibuline särk',
    exampleRu: 'полосатая рубашка',
  },
  {
    word: 'täpiline',
    pattern: 'dotted',
    en: 'polka-dot, spotted',
    ru: 'в горошек',
    tr: 'puantiyeli',
    exampleEt: 'täpiline kleit',
    exampleRu: 'платье в горошек',
  },
  {
    word: 'lilleline',
    pattern: 'floral',
    en: 'floral',
    ru: 'в цветочек, цветочный',
    tr: 'çiçekli',
    exampleEt: 'lilleline seelik',
    exampleRu: 'юбка в цветочек',
  },
  {
    word: 'ruuduline',
    pattern: 'checkered',
    en: 'checkered, plaid',
    ru: 'клетчатый',
    tr: 'kareli, ekose',
    exampleEt: 'ruuduline sall',
    exampleRu: 'клетчатый шарф',
  },
  {
    word: 'ühetooniline',
    pattern: 'solid',
    en: 'solid-colored, plain',
    ru: 'однотонный',
    tr: 'tek renkli, düz',
    exampleEt: 'ühetooniline kampsun',
    exampleRu: 'однотонный свитер',
  },
  {
    word: 'kirju',
    pattern: 'colorful',
    en: 'multicolored, patterned',
    ru: 'пёстрый, разноцветный',
    tr: 'rengârenk, alacalı',
    exampleEt: 'kirju pluus',
    exampleRu: 'пёстрая блузка',
  },
];

// Базовая лексика по теме «Одежда» (KORDASIME: RIIDED) для повторения перед упражнением.
export const clothingReviewWords: ClothingWord[] = [
  { word: 'riided', en: 'clothes', ru: 'одежда', tr: 'kıyafetler, giysiler' },
  { word: 'särk', en: 'shirt', ru: 'рубашка, футболка', tr: 'gömlek' },
  { word: 'pluus', en: 'blouse', ru: 'блузка', tr: 'bluz' },
  { word: 'kleit', en: 'dress', ru: 'платье', tr: 'elbise' },
  { word: 'seelik', en: 'skirt', ru: 'юбка', tr: 'etek' },
  { word: 'püksid', en: 'trousers, pants', ru: 'брюки, штаны', tr: 'pantolon' },
  { word: 'kampsun', en: 'sweater', ru: 'свитер', tr: 'kazak' },
  { word: 'mantel', en: 'coat', ru: 'пальто', tr: 'palto, kaban' },
  { word: 'jope', en: 'jacket', ru: 'куртка', tr: 'mont' },
  { word: 'pintsak', en: 'blazer, suit jacket', ru: 'пиджак', tr: 'ceket' },
  { word: 'ülikond', en: 'suit', ru: 'костюм', tr: 'takım elbise' },
  { word: 'müts', en: 'hat, cap', ru: 'шапка', tr: 'şapka, bere' },
  { word: 'sall', en: 'scarf', ru: 'шарф', tr: 'atkı, şal' },
  { word: 'kindad', en: 'gloves', ru: 'перчатки, варежки', tr: 'eldiven' },
  { word: 'sokid', en: 'socks', ru: 'носки', tr: 'çorap' },
  { word: 'kingad', en: 'shoes', ru: 'туфли', tr: 'ayakkabı' },
];

export function patternQuizItems(): QuizItem[] {
  return patternWords.map((item) => ({
    prompt: translationText(item.en, item.ru, item.tr),
    blanks: [{ label: '', answer: item.word }],
  }));
}

export function isHomeworkBlankCorrect(typed: string, blank: HomeworkBlank): boolean {
  const value = normalize(typed);
  if (!value) return false;
  const accepted = [blank.answer, ...(blank.alternatives ?? [])];
  return accepted.some((candidate) => normalize(candidate) === value);
}

// Все 58 предложений (71 пропуск) из домашнего задания HARJUTUS по lihtminevik.
export const homeworkSentences: HomeworkSentence[] = [
  {
    id: 1,
    template: 'Pühapäeval me {0} ja {1}.',
    blanks: [
      { en: 'read', ru: 'читали', verb: 'lugema', answer: 'lugesime' },
      {
        en: 'went for a walk',
        ru: 'гуляли',
        verb: 'jalutama',
        answer: 'jalutasime',
        alternatives: ['käisime jalutamas'],
      },
    ],
    estonian: 'Pühapäeval me lugesime ja jalutasime.',
  },
  {
    id: 2,
    template: 'Millest sa {0}?',
    blanks: [{ en: 'thought', ru: 'думал(а)', verb: 'mõtlema', answer: 'mõtlesid' }],
    estonian: 'Millest sa mõtlesid?',
  },
  {
    id: 3,
    template: 'Ma {0}, ma {1}.',
    blanks: [
      { en: "didn't think", ru: 'не думал(а)', verb: 'mõtlema', answer: 'ei mõelnud' },
      { en: 'slept', ru: 'спал(а)', verb: 'magama', answer: 'magasin' },
    ],
    estonian: 'Ma ei mõelnud, ma magasin.',
  },
  {
    id: 4,
    template: 'Kas ma {0} sulle juba minu uuest tööst?',
    blanks: [
      {
        en: 'told',
        ru: 'рассказал(а)',
        verb: 'rääkima',
        answer: 'rääkisin',
        alternatives: ['jutustasin'],
      },
    ],
    estonian: 'Kas ma rääkisin sulle juba minu uuest tööst?',
  },
  {
    id: 5,
    template: 'Sõber {0} mulle sinust.',
    blanks: [
      {
        en: 'told',
        ru: 'рассказал(а)',
        verb: 'rääkima',
        answer: 'rääkis',
        alternatives: ['jutustas'],
      },
    ],
    estonian: 'Sõber rääkis mulle sinust.',
  },
  {
    id: 6,
    template: 'Miks te {0} meile midagi?',
    blanks: [
      {
        en: "didn't tell",
        ru: 'не рассказали',
        verb: 'rääkima',
        answer: 'ei rääkinud',
        alternatives: ['ei öelnud', 'ei jutustanud'],
      },
    ],
    estonian: 'Miks te ei rääkinud meile midagi?',
  },
  {
    id: 7,
    template: 'Eile öösel ma {0}.',
    blanks: [{ en: "didn't sleep", ru: 'не спал(а)', verb: 'magama', answer: 'ei maganud' }],
    estonian: 'Eile öösel ma ei maganud.',
  },
  {
    id: 8,
    template: 'Napoleon {0} väga vähe.',
    blanks: [{ en: 'slept', ru: 'спал', verb: 'magama', answer: 'magas' }],
    estonian: 'Napoleon magas väga vähe.',
  },
  {
    id: 9,
    template: 'Kas te {0} kinos filmi või {1}?',
    blanks: [
      { en: 'watched', ru: 'смотрели', verb: 'vaatama', answer: 'vaatasite' },
      { en: 'slept', ru: 'спали', verb: 'magama', answer: 'magasite' },
    ],
    estonian: 'Kas te vaatasite kinos filmi või magasite?',
  },
  {
    id: 10,
    template: 'Me {0} filmi, sest me {1}.',
    blanks: [
      { en: "didn't watch", ru: 'не смотрели', verb: 'vaatama', answer: 'ei vaadanud' },
      { en: 'slept', ru: 'спали', verb: 'magama', answer: 'magasime' },
    ],
    estonian: 'Me ei vaadanud filmi, sest me magasime.',
  },
  {
    id: 11,
    template: 'Kes {0} eile televiisorit?',
    blanks: [{ en: 'watched', ru: 'смотрел', verb: 'vaatama', answer: 'vaatas' }],
    estonian: 'Kes vaatas eile televiisorit?',
  },
  {
    id: 12,
    template: 'Mis sa {0} talle sünnipäevaks?',
    blanks: [{ en: 'gave', ru: 'дал(а)', verb: 'andma', answer: 'andsid' }],
    estonian: 'Mis sa andsid talle sünnipäevaks?',
  },
  {
    id: 13,
    template: 'Kas te {0} talle midagi?',
    blanks: [{ en: 'gave', ru: 'дали', verb: 'andma', answer: 'andsite' }],
    estonian: 'Kas te andsite talle midagi?',
  },
  {
    id: 14,
    template: 'Nad {0} mulle midagi.',
    blanks: [{ en: "didn't give", ru: 'не дали', verb: 'andma', answer: 'ei andnud' }],
    estonian: 'Nad ei andnud mulle midagi.',
  },
  {
    id: 15,
    template: 'Kas te {0} teda?',
    blanks: [{ en: 'helped', ru: 'помогли', verb: 'aitama', answer: 'aitasite' }],
    estonian: 'Kas te aitasite teda?',
  },
  {
    id: 16,
    template: 'Me {0} neid alati.',
    blanks: [{ en: 'helped', ru: 'помогали', verb: 'aitama', answer: 'aitasime' }],
    estonian: 'Me aitasime neid alati.',
  },
  {
    id: 17,
    template: 'Miks keegi {0} neid?',
    blanks: [{ en: "didn't help", ru: 'не помог', verb: 'aitama', answer: 'ei aidanud' }],
    estonian: 'Miks keegi ei aidanud neid?',
  },
  {
    id: 18,
    template: 'Kus sa {0}?',
    blanks: [{ en: 'studied', ru: 'учился / училась', verb: 'õppima', answer: 'õppisid' }],
    estonian: 'Kus sa õppisid?',
  },
  {
    id: 19,
    template: 'Keda te {0}?',
    blanks: [{ en: 'taught', ru: 'учили / преподавали', verb: 'õpetama', answer: 'õpetasite' }],
    estonian: 'Keda te õpetasite?',
  },
  {
    id: 20,
    template: 'Kas sa {0} ise või {1} neid?',
    blanks: [
      { en: 'studied', ru: 'учился / училась', verb: 'õppima', answer: 'õppisid' },
      { en: 'taught', ru: 'учил(а)', verb: 'õpetama', answer: 'õpetasid' },
    ],
    estonian: 'Kas sa õppisid ise või õpetasid neid?',
  },
  {
    id: 21,
    template: 'Ma {0} seal midagi.',
    blanks: [{ en: "didn't learn", ru: 'не выучил(а)', verb: 'õppima', answer: 'ei õppinud' }],
    estonian: 'Ma ei õppinud seal midagi.',
  },
  {
    id: 22,
    template: 'Miks te {0} meid?',
    blanks: [{ en: "didn't wait", ru: 'не ждали', verb: 'ootama', answer: 'ei oodanud' }],
    estonian: 'Miks te ei oodanud meid?',
  },
  {
    id: 23,
    template: 'Me {0} teid 2 tundi!',
    blanks: [{ en: 'waited', ru: 'ждали', verb: 'ootama', answer: 'ootasime' }],
    estonian: 'Me ootasime teid 2 tundi!',
  },
  {
    id: 24,
    template: 'Keda ta {0}?',
    blanks: [{ en: 'waited for', ru: 'ждал(а)', verb: 'ootama', answer: 'ootas' }],
    estonian: 'Keda ta ootas?',
  },
  {
    id: 25,
    template: 'Kas keegi {0} sulle midagi?',
    blanks: [{ en: 'said', ru: 'сказал', verb: 'ütlema', answer: 'ütles' }],
    estonian: 'Kas keegi ütles sulle midagi?',
  },
  {
    id: 26,
    template: 'Mis nad teile {0}?',
    blanks: [{ en: 'said', ru: 'сказали', verb: 'ütlema', answer: 'ütlesid' }],
    estonian: 'Mis nad teile ütlesid?',
  },
  {
    id: 27,
    template: 'Miks keegi {0} mulle midagi?',
    blanks: [
      {
        en: "didn't say",
        ru: 'не сказал',
        verb: 'ütlema',
        answer: 'ei öelnud',
        alternatives: ['ei ütelnud'],
      },
    ],
    estonian: 'Miks keegi ei öelnud mulle midagi?',
  },
  {
    id: 28,
    template: 'Kui sa {0}, ma {1}.',
    blanks: [
      { en: 'asked', ru: 'спросил(а)', verb: 'küsima', answer: 'küsisid' },
      { en: 'answered', ru: 'ответил(а)', verb: 'vastama', answer: 'vastasin' },
    ],
    estonian: 'Kui sa küsisid, ma vastasin.',
  },
  {
    id: 29,
    template: 'Me {0}, aga nad {1}.',
    blanks: [
      { en: 'asked', ru: 'спросили', verb: 'küsima', answer: 'küsisime' },
      { en: "didn't answer", ru: 'не ответили', verb: 'vastama', answer: 'ei vastanud' },
    ],
    estonian: 'Me küsisime, aga nad ei vastanud.',
  },
  {
    id: 30,
    template: 'Ma {0} midagi ja sellepärast ta {1}.',
    blanks: [
      { en: "didn't answer", ru: 'не ответил(а)', verb: 'vastama', answer: 'ei vastanud' },
      { en: "didn't ask", ru: 'не спросил(а)', verb: 'küsima', answer: 'ei küsinud' },
    ],
    estonian: 'Ma ei vastanud midagi ja sellepärast ta ei küsinud.',
  },
  {
    id: 31,
    template: 'Nad {0} meile, kus nad tol ajal {1}.',
    blanks: [
      { en: 'showed', ru: 'показали', verb: 'näitama', answer: 'näitasid' },
      { en: 'lived', ru: 'жили', verb: 'elama', answer: 'elasid' },
    ],
    estonian: 'Nad näitasid meile, kus nad tol ajal elasid.',
  },
  {
    id: 32,
    template: 'Mees {0} piletit.',
    blanks: [{ en: "didn't show", ru: 'не показал', verb: 'näitama', answer: 'ei näidanud' }],
    estonian: 'Mees ei näidanud piletit.',
  },
  {
    id: 33,
    template: 'Keegi {0} vene keelt.',
    blanks: [
      {
        en: "couldn't (speak)",
        ru: 'не умел(а) / не знал(а)',
        verb: 'oskama',
        answer: 'ei osanud',
        alternatives: ['ei osanud rääkida'],
      },
    ],
    estonian: 'Keegi ei osanud vene keelt.',
  },
  {
    id: 34,
    template: 'Kas sa {0} mängida jalgpalli?',
    blanks: [
      {
        en: 'could',
        ru: 'умел(а) / мог(ла)',
        verb: 'oskama',
        answer: 'oskasid',
        alternatives: ['said'],
      },
    ],
    estonian: 'Kas sa oskasid mängida jalgpalli?',
  },
  {
    id: 35,
    template: 'Me {0} sellest ammu.',
    blanks: [{ en: 'dreamed', ru: 'мечтали', verb: 'unistama', answer: 'unistasime' }],
    estonian: 'Me unistasime sellest ammu.',
  },
  {
    id: 36,
    template: 'Tüdruk {0} ilusast majast.',
    blanks: [{ en: 'dreamed', ru: 'мечтала', verb: 'unistama', answer: 'unistas' }],
    estonian: 'Tüdruk unistas ilusast majast.',
  },
  {
    id: 37,
    template: 'Me {0} tööle.',
    blanks: [{ en: 'were late', ru: 'опоздали', verb: 'hilinema', answer: 'hilinesime' }],
    estonian: 'Me hilinesime tööle.',
  },
  {
    id: 38,
    template: 'Nad {0} kunagi.',
    blanks: [{ en: "weren't late", ru: 'не опаздывали', verb: 'hilinema', answer: 'ei hilinenud' }],
    estonian: 'Nad ei hilinenud kunagi.',
  },
  {
    id: 39,
    template: 'Keegi {0} teda.',
    blanks: [{ en: "didn't believe", ru: 'не верил', verb: 'uskuma', answer: 'ei uskunud' }],
    estonian: 'Keegi ei uskunud teda.',
  },
  {
    id: 40,
    template: 'Kas sa {0} teda või ei?',
    blanks: [{ en: 'believed', ru: 'верил(а)', verb: 'uskuma', answer: 'uskusid' }],
    estonian: 'Kas sa uskusid teda või ei?',
  },
  {
    id: 41,
    template: 'Isa {0} kunagi, {1} kogu aeg.',
    blanks: [
      { en: "didn't rest", ru: 'не отдыхал', verb: 'puhkama', answer: 'ei puhanud' },
      { en: 'worked', ru: 'работал', verb: 'töötama', answer: 'töötas' },
    ],
    estonian: 'Isa ei puhanud kunagi, töötas kogu aeg.',
  },
  {
    id: 42,
    template: 'Kas sa {0} Saaremaal?',
    blanks: [{ en: 'rested', ru: 'отдыхал(а)', verb: 'puhkama', answer: 'puhkasid' }],
    estonian: 'Kas sa puhkasid Saaremaal?',
  },
  {
    id: 43,
    template: 'Sina {0} ja mina {1}.',
    blanks: [
      { en: 'spoke', ru: 'говорил(а)', verb: 'rääkima', answer: 'rääkisid' },
      { en: 'listened', ru: 'слушал(а)', verb: 'kuulama', answer: 'kuulasin' },
    ],
    estonian: 'Sina rääkisid ja mina kuulasin.',
  },
  {
    id: 44,
    template: 'Mina {0}, aga sina {1}.',
    blanks: [
      { en: 'spoke', ru: 'говорил(а)', verb: 'rääkima', answer: 'rääkisin' },
      { en: "didn't listen", ru: 'не слушал(а)', verb: 'kuulama', answer: 'ei kuulanud' },
    ],
    estonian: 'Mina rääkisin, aga sina ei kuulanud.',
  },
  {
    id: 45,
    template: 'Ma {0}, sest kõik {1}.',
    blanks: [
      { en: 'spoke', ru: 'говорил(а)', verb: 'rääkima', answer: 'rääkisin' },
      { en: 'listened', ru: 'слушали', verb: 'kuulama', answer: 'kuulasid' },
    ],
    estonian: 'Ma rääkisin, sest kõik kuulasid.',
  },
  {
    id: 46,
    template: 'Me {0}, et te olete siin.',
    blanks: [{ en: 'forgot', ru: 'забыли', verb: 'unustama', answer: 'unustasime' }],
    estonian: 'Me unustasime, et te olete siin.',
  },
  {
    id: 47,
    template: 'Kas ta {0}, kus sa elad?',
    blanks: [{ en: 'forgot', ru: 'забыл(а)', verb: 'unustama', answer: 'unustas' }],
    estonian: 'Kas ta unustas, kus sa elad?',
  },
  {
    id: 48,
    template: 'Kell helises, aga ma {0}.',
    blanks: [
      { en: "didn't wake up", ru: 'не проснулся / не проснулась', verb: 'ärkama', answer: 'ei ärganud' },
    ],
    estonian: 'Kell helises, aga ma ei ärganud.',
  },
  {
    id: 49,
    template: 'Mis kell sa täna {0}?',
    blanks: [{ en: 'woke up', ru: 'проснулся / проснулась', verb: 'ärkama', answer: 'ärkasid' }],
    estonian: 'Mis kell sa täna ärkasid?',
  },
  {
    id: 50,
    template: 'Ta {0} alati hilja.',
    blanks: [{ en: 'woke up', ru: 'просыпался / просыпалась', verb: 'ärkama', answer: 'ärkas' }],
    estonian: 'Ta ärkas alati hilja.',
  },
  {
    id: 51,
    template: 'Sekretär {0} meile kohvi.',
    blanks: [{ en: 'offered', ru: 'предложил(а)', verb: 'pakkuma', answer: 'pakkus' }],
    estonian: 'Sekretär pakkus meile kohvi.',
  },
  {
    id: 52,
    template: 'Nad {0} mulle midagi.',
    blanks: [{ en: "didn't offer", ru: 'не предложили', verb: 'pakkuma', answer: 'ei pakkunud' }],
    estonian: 'Nad ei pakkunud mulle midagi.',
  },
  {
    id: 53,
    template: 'Ülemus {0} sind.',
    blanks: [{ en: 'searched', ru: 'искал(а)', verb: 'otsima', answer: 'otsis' }],
    estonian: 'Ülemus otsis sind.',
  },
  {
    id: 54,
    template: 'Me {0} seda.',
    blanks: [{ en: 'searched', ru: 'искали', verb: 'otsima', answer: 'otsisime' }],
    estonian: 'Me otsisime seda.',
  },
  {
    id: 55,
    template: 'Kas te {0} mind?',
    blanks: [{ en: 'searched', ru: 'искали', verb: 'otsima', answer: 'otsisite' }],
    estonian: 'Kas te otsisite mind?',
  },
  {
    id: 56,
    template: 'Keegi {0} teda.',
    blanks: [{ en: "didn't search", ru: 'не искал', verb: 'otsima', answer: 'ei otsinud' }],
    estonian: 'Keegi ei otsinud teda.',
  },
  {
    id: 57,
    template: 'Kes {0} sulle?',
    blanks: [{ en: 'translated', ru: 'переводил / перевёл', verb: 'tõlkima', answer: 'tõlkis' }],
    estonian: 'Kes tõlkis sulle?',
  },
  {
    id: 58,
    template: 'Keegi {0} mulle.',
    blanks: [{ en: "didn't translate", ru: 'не переводил / не перевёл', verb: 'tõlkima', answer: 'ei tõlkinud' }],
    estonian: 'Keegi ei tõlkinud mulle.',
  },
];
