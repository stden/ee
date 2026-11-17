// Простое прошедшее время (lihtminevik): таблица по лицам и отрицание «ei + nud».
// Данные для глаголов генерирует tools/gen_lihtminevik.py в lihtminevikForms.ts.

export const persons = ['ma', 'sa', 'ta', 'me', 'te', 'nad'] as const;

export type Person = (typeof persons)[number];

// Поле «отрицание» вводится без «ei»: его пишут перед полем, поэтому ответ — только причастие.
export const answerKeys = [...persons, 'negative'] as const;

export type AnswerKey = (typeof answerKeys)[number];

export type Answers = Record<AnswerKey, string>;

export type LihtminevikVerb = {
  ma: string;
  forms: Record<Person, string>;
  negative: string;
};

export function emptyAnswers(): Answers {
  return { ma: '', sa: '', ta: '', me: '', te: '', nad: '', negative: '' };
}

// Регистр, лишние пробелы по краям и между словами не важны.
export function normalizeAnswer(text: string): string {
  return text.trim().replace(/\s+/g, ' ').toLowerCase();
}

export function isCorrect(expected: string, typed: string): boolean {
  return normalizeAnswer(typed) === normalizeAnswer(expected);
}

// Правильные ответы для полей: формы по лицам и причастие без «ei».
export function expectedAnswers(verb: LihtminevikVerb): Answers {
  return { ...verb.forms, negative: verb.negative.replace(/^ei /, '') };
}

export function countCorrect(expected: Answers, typed: Answers): number {
  return answerKeys.filter((key) => isCorrect(expected[key], typed[key])).length;
}

// Случайный индекс, отличный от текущего (для списка из count глаголов).
export function pickOtherIndex(count: number, current: number, random: () => number = Math.random): number {
  if (count < 2) return 0;
  const offset = 1 + Math.floor(random() * (count - 1));
  return (current + offset) % count;
}
