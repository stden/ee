const sheetCategories = {
  'ainsus-mitmus': 'Единственное и множественное число',
  anatoomia: 'Анатомия',
  transport: 'Транспорт',
  loodus: 'Природа и животные',
};

export const categories = ['Все слова', 'Животные', 'Еда', 'Дом', 'Мир вокруг', ...Object.values(sheetCategories)];

// Подписи тем в порядке ET, EN, RU, TR; ключи остаются русскими.
export const categoryLabels: Record<string, string> = {
  'Все слова': 'Kõik sõnad · All words · Все слова · Tüm kelimeler',
  Животные: 'Loomad · Animals · Животные · Hayvanlar',
  Еда: 'Toit · Food · Еда · Yiyecekler',
  Дом: 'Kodu · Home · Дом · Ev',
  'Мир вокруг': 'Maailm meie ümber · World around · Мир вокруг · Çevremizdeki dünya',
  [sheetCategories['ainsus-mitmus']]: 'Ainsus ja mitmus · Singular and plural · Единственное и множественное число · Tekil ve çoğul',
  [sheetCategories.anatoomia]: 'Anatoomia · Anatomy · Анатомия · Anatomi',
  [sheetCategories.transport]: 'Transport · Transport · Транспорт · Ulaşım',
  [sheetCategories.loodus]: 'Loodus ja loomad · Nature and animals · Природа и животные · Doğa ve hayvanlar',
};

export const words = [
  { word: 'kass', translation: 'кошка', en: 'cat', tr: 'kedi', category: 'Животные' },
  { word: 'koer', translation: 'собака', en: 'dog', tr: 'köpek', category: 'Животные' },
  { word: 'lind', translation: 'птица', en: 'bird', tr: 'kuş', category: 'Животные' },
  { word: 'kala', translation: 'рыба', en: 'fish', tr: 'balık', category: 'Животные' },
  { word: 'õun', translation: 'яблоко', en: 'apple', tr: 'elma', category: 'Еда' },
  { word: 'leib', translation: 'хлеб', en: 'bread', tr: 'ekmek', category: 'Еда' },
  { word: 'piim', translation: 'молоко', en: 'milk', tr: 'süt', category: 'Еда' },
  { word: 'banaan', translation: 'банан', en: 'banana', tr: 'muz', category: 'Еда' },
  { word: 'maja', translation: 'дом', en: 'house', tr: 'ev', category: 'Дом' },
  { word: 'raamat', translation: 'книга', en: 'book', tr: 'kitap', category: 'Дом' },
  { word: 'tool', translation: 'стул', en: 'chair', tr: 'sandalye', category: 'Дом' },
  { word: 'kell', translation: 'часы', en: 'clock', tr: 'saat', category: 'Дом' },
  { word: 'auto', translation: 'автомобиль', en: 'car', tr: 'araba', category: 'Мир вокруг' },
  { word: 'jalgratas', translation: 'велосипед', en: 'bicycle', tr: 'bisiklet', category: 'Мир вокруг' },
  { word: 'puu', translation: 'дерево', en: 'tree', tr: 'ağaç', category: 'Мир вокруг' },
  { word: 'päike', translation: 'солнце', en: 'sun', tr: 'güneş', category: 'Мир вокруг' },
].map((entry, index) => ({ ...entry, index }));

export type WordCard = Omit<(typeof words)[number], 'index'> & {
  index?: number;
  picture?: string;
  plural?: string;
};

type CollectedWordCard = WordCard & { categories: string[] };
type VocabularySheet = keyof typeof sheetCategories;

const pairedPictures: Record<string, string> = {
  inimene: 'ainsus-inimene',
  mees: 'ainsus-mees',
  naine: 'ainsus-naine',
  härra: 'ainsus-harra',
  proua: 'ainsus-proua',
  laps: 'ainsus-laps',
  jõuluvana: 'ainsus-jouluvana',
  tüdruk: 'ainsus-tudruk',
  poiss: 'ainsus-poiss',
  sõber: 'ainsus-sober',
  sõbranna: 'ainsus-sobranna',
  naaber: 'ainsus-naaber',
  ülemus: 'ainsus-ulemus',
  töökaaslane: 'ainsus-tookaaslane',
  elukaaslane: 'ainsus-elukaaslane',
  sugulane: 'elderly',
  tuttav: 'ainsus-tuttav',
  perekond: 'family',
  külaline: 'door',
  hommik: 'rooster',
  päev: 'sun',
  õhtu: 'ainsus-ohtu',
  öö: 'moon',
  pea: 'face',
  silm: 'eye',
  suu: 'ainsus-suu',
  nina: 'nose',
  kael: 'ainsus-kael',
  kõrv: 'ear',
  keha: 'ainsus-keha',
  kõht: 'stomach',
  selg: 'back',
  käsi: 'hand',
  jalg: 'ainsus-jalg',
  süda: 'heart',
  juus: 'hair',
  hammas: 'tooth',
  buss: 'bus',
  tramm: 'ainsus-tramm',
  lennuk: 'plane',
  laev: 'ainsus-laev',
  rong: 'train',
  takso: 'ainsus-takso',
  lift: 'ainsus-lift',
  loodus: 'ainsus-loodus',
  kuu: 'moon',
  lill: 'flower',
  loom: 'ainsus-loom',
  kana: 'ainsus-kana',
  siga: 'ainsus-siga',
  hobune: 'ainsus-hobune',
  lammas: 'ainsus-lammas',
  taevas: 'ainsus-taevas',
};

function pairedCards(csv: string, category: string): WordCard[] {
  // Запятые и кавычки внутри перевода могут быть экранированы по правилам CSV.
  const source = csv.trimEnd() + '\n';
  const field = /("(?:[^"]|"")*"|[^,"\r\n]*)(,|\r?\n)/y;
  const rows: string[][] = [];
  let row: string[] = [];
  for (let offset = 0; offset < source.length; offset = field.lastIndex) {
    const match = field.exec(source);
    if (!match) throw new Error('Не удалось прочитать CSV с формами слов');
    const [, value, separator] = match;
    row.push(value.startsWith('"') ? value.slice(1, -1).replaceAll('""', '"') : value);
    if (separator !== ',') {
      rows.push(row);
      row = [];
    }
  }

  return rows.slice(1).map(([word, plural, en, translation, tr]) => ({
    word,
    plural,
    en,
    translation,
    tr,
    category,
    picture: pairedPictures[word] ?? 'person',
  }));
}

export function collectWordCards(sheets: Record<VocabularySheet, string>): CollectedWordCard[] {
  const byWord = new Map<string, CollectedWordCard>();
  for (const card of words) {
    byWord.set(card.word, { ...card, categories: [card.category] });
  }
  for (const sheet of Object.keys(sheetCategories) as VocabularySheet[]) {
    for (const card of pairedCards(sheets[sheet], sheetCategories[sheet])) {
      const existing = byWord.get(card.word);
      if (existing) {
        existing.plural ??= card.plural;
        existing.categories.push(card.category);
      } else {
        byWord.set(card.word, { ...card, categories: [card.category] });
      }
    }
  }
  return [...byWord.values()];
}

export function normalizeEstonianAnswer(answer: string): string {
  return answer.normalize('NFC').trim().toLocaleLowerCase('et-EE').replace(/[.!?,;:]+$/u, '').trim();
}
