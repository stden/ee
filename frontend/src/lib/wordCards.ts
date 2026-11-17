export const categories = ['Все слова', 'Животные', 'Еда', 'Дом', 'Мир вокруг'];

// Подписи тем в порядке ET, EN, RU, TR; ключи остаются русскими.
export const categoryLabels: Record<string, string> = {
  'Все слова': 'Kõik sõnad · All words · Все слова · Tüm kelimeler',
  Животные: 'Loomad · Animals · Животные · Hayvanlar',
  Еда: 'Toit · Food · Еда · Yiyecekler',
  Дом: 'Kodu · Home · Дом · Ev',
  'Мир вокруг': 'Maailm meie ümber · World around · Мир вокруг · Çevremizdeki dünya',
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

export type WordCard = (typeof words)[number];

export function normalizeEstonianAnswer(answer: string): string {
  return answer.normalize('NFC').trim().toLocaleLowerCase('et-EE').replace(/[.!?,;:]+$/u, '').trim();
}
