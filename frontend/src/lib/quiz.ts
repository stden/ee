// Общие типы и помощники тренажёров: вопрос с одним или несколькими полями ответа
// и прогресс по словам, который хранит бэкенд (/api/progress).

import { writable } from 'svelte/store';

export type Blank = {
  label: string;
  answer: string;
};

export type QuizItem = {
  prompt: string;
  // Эмодзи или цвет вида #rrggbb для образца.
  picture?: string | null;
  blanks: Blank[];
};

export type Progress = {
  word: string;
  correct_count: number;
  wrong_count: number;
  streak: number;
  last_correct_at: string | null;
  last_answered_at: string;
};

export type ProgressMap = Map<string, Progress>;

// Одна попытка: что было написано и верно ли.
export type AnswerRow = {
  word: string;
  answer: string;
  correct: boolean;
  answered_at: string;
};

// Слово считается выученным после стольких верных ответов подряд.
export const LEARNED_STREAK = 3;

export function normalize(text: string): string {
  return text.normalize('NFC').trim().replace(/\s+/g, ' ').toLowerCase();
}

export function shuffle<T>(items: T[]): T[] {
  const copy = [...items];
  for (let i = copy.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [copy[i], copy[j]] = [copy[j], copy[i]];
  }
  return copy;
}

export function single(prompt: string, answer: string, picture?: string | null): QuizItem {
  return { prompt, picture, blanks: [{ label: 'eesti keeles', answer }] };
}

export function isLearned(progress: Progress | undefined): boolean {
  return progress !== undefined && progress.streak >= LEARNED_STREAK;
}

export function itemLearned(item: QuizItem, progress: ProgressMap): boolean {
  return item.blanks.every((blank) => isLearned(progress.get(normalize(blank.answer))));
}

function oldestCorrect(item: QuizItem, progress: ProgressMap): string {
  const dates = item.blanks.map((blank) => progress.get(normalize(blank.answer))?.last_correct_at ?? '');
  return dates.sort()[0] ?? '';
}

// Сначала невыученные в случайном порядке, потом выученные, начиная с давно не повторявшихся.
export function orderByPriority(items: QuizItem[], progress: ProgressMap): QuizItem[] {
  const pending = shuffle(items.filter((item) => !itemLearned(item, progress)));
  const learned = items
    .filter((item) => itemLearned(item, progress))
    .sort((a, b) => oldestCorrect(a, progress).localeCompare(oldestCorrect(b, progress)));
  return [...pending, ...learned];
}

export async function fetchProgress(): Promise<ProgressMap> {
  const response = await fetch('/api/progress');
  if (!response.ok) {
    throw new Error(`HTTP error! status: ${response.status}`);
  }
  const rows: Progress[] = await response.json();
  return new Map(rows.map((row) => [row.word, row]));
}

export async function recordAnswer(word: string, correct: boolean, answer: string): Promise<Progress> {
  const response = await fetch('/api/progress', {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ word: normalize(word), correct, answer: answer.trim() }),
  });
  if (!response.ok) {
    throw new Error(`HTTP error! status: ${response.status}`);
  }
  return response.json();
}

export async function fetchAnswers(word?: string, limit = 200): Promise<AnswerRow[]> {
  const params = new URLSearchParams({ limit: String(limit) });
  if (word) params.set('word', normalize(word));
  const response = await fetch(`/api/answers?${params}`);
  if (!response.ok) {
    throw new Error(`HTTP error! status: ${response.status}`);
  }
  return response.json();
}

// Прогресс один на страницу: списки слов и тренажёры читают его отсюда.
export const progressStore = writable<ProgressMap>(new Map());

let progressLoading: Promise<ProgressMap> | null = null;

export function loadProgress(): Promise<ProgressMap> {
  if (!progressLoading) {
    progressLoading = fetchProgress()
      .then((map) => {
        progressStore.set(map);
        return map;
      })
      .catch((error) => {
        progressLoading = null;
        throw error;
      });
  }
  return progressLoading;
}

export function rememberProgress(row: Progress): void {
  progressStore.update((map) => {
    map.set(row.word, row);
    return new Map(map);
  });
}

// Доля верных ответов в процентах; null, если слово ещё не спрашивали.
export function accuracy(row: Progress | undefined): number | null {
  if (!row) return null;
  const total = row.correct_count + row.wrong_count;
  return total ? Math.round((100 * row.correct_count) / total) : null;
}

export function formatDate(iso: string | null): string {
  if (!iso) return '—';
  return new Date(iso).toLocaleString('ru-RU', { dateStyle: 'short', timeStyle: 'short' });
}
