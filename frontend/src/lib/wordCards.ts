export const categories = ['Все слова', 'Животные', 'Еда', 'Дом', 'Мир вокруг'];

// Подписи тем на двух языках; ключи остаются русскими, по ним помечены слова.
export const categoryLabels: Record<string, string> = {
  'Все слова': 'All words · Все слова',
  Животные: 'Animals · Животные',
  Еда: 'Food · Еда',
  Дом: 'Home · Дом',
  'Мир вокруг': 'World around · Мир вокруг',
};

export const words = [
  { word: 'kass', translation: 'кошка', en: 'cat', category: 'Животные' },
  { word: 'koer', translation: 'собака', en: 'dog', category: 'Животные' },
  { word: 'lind', translation: 'птица', en: 'bird', category: 'Животные' },
  { word: 'kala', translation: 'рыба', en: 'fish', category: 'Животные' },
  { word: 'õun', translation: 'яблоко', en: 'apple', category: 'Еда' },
  { word: 'leib', translation: 'хлеб', en: 'bread', category: 'Еда' },
  { word: 'piim', translation: 'молоко', en: 'milk', category: 'Еда' },
  { word: 'banaan', translation: 'банан', en: 'banana', category: 'Еда' },
  { word: 'maja', translation: 'дом', en: 'house', category: 'Дом' },
  { word: 'raamat', translation: 'книга', en: 'book', category: 'Дом' },
  { word: 'tool', translation: 'стул', en: 'chair', category: 'Дом' },
  { word: 'kell', translation: 'часы', en: 'clock', category: 'Дом' },
  { word: 'auto', translation: 'автомобиль', en: 'car', category: 'Мир вокруг' },
  { word: 'jalgratas', translation: 'велосипед', en: 'bicycle', category: 'Мир вокруг' },
  { word: 'puu', translation: 'дерево', en: 'tree', category: 'Мир вокруг' },
  { word: 'päike', translation: 'солнце', en: 'sun', category: 'Мир вокруг' },
].map((entry, index) => ({ ...entry, index }));

export type WordCard = (typeof words)[number];

export function normalizeEstonianAnswer(answer: string): string {
  return answer.normalize('NFC').trim().toLocaleLowerCase('et-EE').replace(/[.!?,;:]+$/u, '').trim();
}
