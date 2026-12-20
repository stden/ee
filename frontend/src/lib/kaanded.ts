// Упражнение «Omadussõna ja nimisõna käänded»: прилагательное + существительное в разных падежах.
// Пропуск в предложении обозначен как ___.

export type CaseName = 'inessiiv' | 'illatiiv' | 'adessiiv' | 'allatiiv' | 'ablatiiv' | 'elatiiv' | 'komitatiiv' | 'abessiiv' | 'terminatiiv';

export type KaandedItem = {
  sentence: string;
  base: string;
  case: CaseName;
  answer: string;
  // Другие правильные формы (например, адессив вместо инессива); принимаются наравне с answer.
  alternatives?: string[];
  ru: string;
};

export const caseHints: Record<CaseName, string> = {
  inessiiv: 'inessiiv · где? (в)',
  illatiiv: 'illatiiv · куда? (в)',
  adessiiv: 'adessiiv · на чём? (на)',
  allatiiv: 'allatiiv · кому? (к)',
  ablatiiv: 'ablatiiv · от кого? (от)',
  elatiiv: 'elatiiv · откуда? (из, о чём)',
  komitatiiv: 'komitatiiv · с кем? (с)',
  abessiiv: 'abessiiv · без чего? (без)',
  terminatiiv: 'terminatiiv · до куда? (до)',
};

export const kaandedItems: KaandedItem[] = [
  { sentence: 'Pere elab ___.', base: 'uus maja', case: 'inessiiv', answer: 'uues majas', ru: 'Семья живёт в новом доме.' },
  { sentence: 'Istume mõnikord ___.', base: 'väike kohvik', case: 'inessiiv', answer: 'väikeses kohvikus', ru: 'Иногда мы сидим в маленьком кафе.' },
  { sentence: 'Lähme koos ___.', base: 'väike kohvik', case: 'illatiiv', answer: 'väikesesse kohvikusse', ru: 'Мы вместе идём в маленькое кафе.' },
  { sentence: 'Kohver on ___.', base: 'suur tuba', case: 'inessiiv', answer: 'suures toas', ru: 'Чемодан в большой комнате.' },
  { sentence: 'Sõber ootab sind ___.', base: 'pime tänav', case: 'adessiiv', answer: 'pimedal tänaval', ru: 'Друг ждёт тебя на тёмной улице.' },
  { sentence: 'Kes on sellel ___?', base: 'vana foto', case: 'adessiiv', answer: 'vanal fotol', ru: 'Кто на этом старом фото?' },
  { sentence: 'Jalutame tihti ___.', base: 'roheline park', case: 'inessiiv', answer: 'rohelises pargis', ru: 'Мы часто гуляем в зелёном парке.' },
  { sentence: 'Need õunad on meie ___.', base: 'ilus aed', case: 'inessiiv', answer: 'ilusas aias', ru: 'Эти яблоки в нашем красивом саду.' },
  { sentence: 'Selles ___ on hea toit.', base: 'odav restoran', case: 'inessiiv', answer: 'odavas restoranis', ru: 'В этом дешёвом ресторане хорошая еда.' },
  { sentence: 'Kus sa oled? – Ma olen ___.', base: 'lõbus pidu', case: 'inessiiv', answer: 'lõbusas peos', alternatives: ['lõbusal peol'], ru: 'Где ты? — Я на весёлой вечеринке.' },
  { sentence: 'Aga sina? – Mina olen ___.', base: 'igav koosolek', case: 'inessiiv', answer: 'igavas koosolekus', alternatives: ['igaval koosolekul'], ru: 'А ты? — Я на скучном собрании.' },
  { sentence: '___ istume kodus.', base: 'külm päev', case: 'adessiiv', answer: 'külmal päeval', ru: 'В холодный день мы сидим дома.' },
  { sentence: 'Saadan need fotod ___.', base: 'hea tuttav', case: 'allatiiv', answer: 'heale tuttavale', ru: 'Я отправляю эти фото хорошему знакомому.' },
  { sentence: '___ sõidan Aafrikasse.', base: 'järgmine aasta', case: 'adessiiv', answer: 'järgmisel aastal', ru: 'В следующем году я поеду в Африку.' },
  { sentence: '___ on vähe raha.', base: 'vaene sugulane', case: 'adessiiv', answer: 'vaesel sugulasel', ru: 'У бедного родственника мало денег.' },
  { sentence: 'Küsi ___, kus on parkla.', base: 'see mees', case: 'ablatiiv', answer: 'sellelt mehelt', ru: 'Спроси у этого мужчины, где парковка.' },
  { sentence: 'Räägi mulle oma ___.', base: 'tähtis töö', case: 'elatiiv', answer: 'tähtsast tööst', ru: 'Расскажи мне о своей важной работе.' },
  { sentence: 'Lähen sõbraga ___.', base: 'pikk reis', case: 'allatiiv', answer: 'pikale reisile', ru: 'Я еду с другом в долгое путешествие.' },
  { sentence: 'Kas sa tuled peole koos oma ___?', base: 'imelik sugulane', case: 'komitatiiv', answer: 'imeliku sugulasega', ru: 'Ты придёшь на вечеринку со своим странным родственником?' },
  { sentence: 'Kas need koogid on ___?', base: 'magus kreem', case: 'komitatiiv', answer: 'magusa kreemiga', ru: 'Эти торты со сладким кремом?' },
  { sentence: 'Ma sõidan ___.', base: 'aeglane rong', case: 'komitatiiv', answer: 'aeglase rongiga', ru: 'Я еду на медленном поезде.' },
  { sentence: 'Ta sõidab ___.', base: 'punane kallis auto', case: 'komitatiiv', answer: 'punase kalli autoga', ru: 'Он едет на дорогой красной машине.' },
  { sentence: 'Ma reisin ___.', base: 'huvitav raamat', case: 'abessiiv', answer: 'huvitava raamatuta', ru: 'Я путешествую без интересной книги.' },
  { sentence: 'Ta tuli ___.', base: 'kerge kohver', case: 'komitatiiv', answer: 'kerge kohvriga', ru: 'Он пришёл с лёгким чемоданом.' },
  { sentence: 'Kuhu sa sõidad selle ___?', base: 'aeglane rong', case: 'komitatiiv', answer: 'aeglase rongiga', ru: 'Куда ты едешь на этом медленном поезде?' },
  { sentence: 'Mees sõidab ___.', base: 'punane kallis auto', case: 'komitatiiv', answer: 'punase kalli autoga', ru: 'Мужчина едет на дорогой красной машине.' },
  { sentence: 'Ma ei reisi ilma ___.', base: 'huvitav raamat', case: 'abessiiv', answer: 'huvitava raamatuta', ru: 'Я не путешествую без интересной книги.' },
  { sentence: 'Reisime alati ___.', base: 'kerge kohver', case: 'komitatiiv', answer: 'kerge kohvriga', ru: 'Мы всегда путешествуем с лёгким чемоданом.' },
  { sentence: 'Elu on rahulik ilma ___.', base: 'suur kuri koer', case: 'abessiiv', answer: 'suure kurja koerata', ru: 'Жизнь спокойна без большой злой собаки.' },
  { sentence: 'Sõida ___.', base: 'see kõrge valge maja', case: 'terminatiiv', answer: 'selle kõrge valge majani', ru: 'Езжай до этого высокого белого дома.' },
];

// Как запомнить: сначала вопрос, потом окончание.
export const memoryRules: { question: string; meaning: string; ending: string; example: string }[] = [
  { question: 'kus? · где?', meaning: 'в, внутри', ending: '-s', example: 'uues majas' },
  { question: 'kuhu? · куда?', meaning: 'в, внутрь', ending: '-sse', example: 'väikesesse kohvikusse' },
  { question: 'millel? · на чём?', meaning: 'на', ending: '-l', example: 'pimedal tänaval' },
  { question: 'kellele? · кому?', meaning: 'к, для', ending: '-le', example: 'heale tuttavale' },
  { question: 'kellelt? · от кого?', meaning: 'от, с поверхности', ending: '-lt', example: 'sellelt mehelt' },
  { question: 'kust? · откуда?', meaning: 'из, о чём', ending: '-st', example: 'tähtsast tööst' },
  { question: 'kellega? · с кем?', meaning: 'с, вместе', ending: '-ga', example: 'magusa kreemiga' },
  { question: 'millest ilma? · без чего?', meaning: 'без', ending: '-ta', example: 'huvitava raamatuta' },
  { question: 'kuni kuhuni? · до куда?', meaning: 'до', ending: '-ni', example: 'selle kõrge valge majani' },
];

// Все правильные формы пропуска: основная и альтернативные.
export function acceptedAnswers(item: KaandedItem): string[] {
  return [item.answer, ...(item.alternatives ?? [])];
}

// Предложение с готовой формой вместо пропуска.
export function completeSentence(item: KaandedItem): string {
  return item.sentence.replace('___', item.answer);
}

// Части предложения вокруг пропуска: [до, после].
export function blankParts(item: KaandedItem): [string, string] {
  const [before, after] = item.sentence.split('___');
  return [before, after];
}
