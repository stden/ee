// Сборка промптов для ChatGPT: по выбранному материалу и типу упражнения получается текст,
// который ученик копирует в чат. Модуль можно проверить в Node.

import { translationText } from './dictionaryTranslations.js';

export type SourceKind = 'verbs' | 'words' | 'dialogue';
export type ExerciseKind = 'gap' | 'translate' | 'ma-da' | 'dialogue';

export type VerbSource = { ma: string; da: string; n: string; en: string; ru?: string; tr?: string };
export type WordSource = { word: string; en: string; ru: string; tr?: string };

export type PromptData = {
  verbs: VerbSource[];
  words: WordSource[];
  dialogue: string[];
};

export type PromptOptions = {
  source: SourceKind;
  exercise: ExerciseKind;
  count: number;
};

export const MAX_COUNT = 20;

// Какие упражнения возможны для материала: ma-da нужен только для глаголов, диалог — только реплики.
const EXERCISES: Record<SourceKind, ExerciseKind[]> = {
  verbs: ['gap', 'translate', 'ma-da'],
  words: ['gap', 'translate'],
  dialogue: ['dialogue'],
};

const TASKS: Record<ExerciseKind, string> = {
  gap: 'для каждой строки материала составь предложение на эстонском, в котором нужное слово заменено на ____. Английский перевод слова укажи в скобках после предложения.',
  translate: 'для каждой строки материала составь фразу на русском, в которой использовано это слово. Ученик переведёт фразу на эстонский; эстонский вариант дай в ключе.',
  'ma-da': 'для каждого глагола составь два задания: предложение «Ma tahan ____» (нужна DA-форма) и предложение «Ma hakkan ____» (нужна MA-форма). Бери формы только из строки своего глагола.',
  dialogue: 'для каждой реплики диалога придумай ответ на эстонском с переводом на русский. Ответ должен подходить к реплике по смыслу.',
};

export function exercisesFor(source: SourceKind): ExerciseKind[] {
  return EXERCISES[source];
}

// Строки материала: одна строка на глагол, слово или реплику.
export function sourceLines(source: SourceKind, data: PromptData): string[] {
  if (source === 'verbs') {
    return data.verbs.map((verb) => `- MA ${verb.ma}, DA ${verb.da}, N ${verb.n} — ${translationText(verb.en, verb.ru, verb.tr)}`);
  }
  if (source === 'words') {
    return data.words.map((word) => `- ${word.word} — ${translationText(word.en, word.ru, word.tr)}`);
  }
  return data.dialogue.map((line) => `- ${line}`);
}

// Перемешивает материал и берёт не больше count строк; повторов не бывает.
export function pickSample<T>(items: T[], count: number, random: () => number = Math.random): T[] {
  const copy = [...items];
  for (let index = copy.length - 1; index > 0; index -= 1) {
    const other = Math.floor(random() * (index + 1));
    [copy[index], copy[other]] = [copy[other], copy[index]];
  }
  return copy.slice(0, Math.min(count, MAX_COUNT));
}

// Существительное «упражнение» после числа: 1 упражнение, 2–4 упражнения, 5 упражнений.
export function exercisesWord(count: number): string {
  const last = count % 10;
  const tens = count % 100;
  if (last === 1 && tens !== 11) return 'упражнение';
  if (last >= 2 && last <= 4 && (tens < 12 || tens > 14)) return 'упражнения';
  return 'упражнений';
}

export function buildPrompt(options: PromptOptions, data: PromptData, random: () => number = Math.random): string {
  if (!exercisesFor(options.source).includes(options.exercise)) {
    throw new Error('Этот тип упражнения не подходит к выбранному материалу');
  }
  const size = Math.min(Math.max(1, Math.floor(options.count)), MAX_COUNT);
  const lines = pickSample(sourceLines(options.source, data), size, random);
  if (lines.length === 0) {
    throw new Error('В выбранном материале пока нет строк: попробуйте другой материал');
  }
  return [
    `Ты — преподаватель эстонского языка. Составь ${lines.length} ${exercisesWord(lines.length)} для ученика.`,
    'Инструкции и объяснения пиши по-русски, эстонский текст должен быть грамматически правильным.',
    'Не повторяй одно и то же предложение.',
    '',
    `Задание: ${TASKS[options.exercise]}`,
    '',
    'Материал:',
    ...lines,
    '',
    'Формат ответа: пронумерованные упражнения, затем отдельный блок «Ключ» с правильными ответами.',
  ].join('\n');
}
