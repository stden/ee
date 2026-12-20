// Вопросы на выбор MA или DA инфинитива по картинке глагола.
// Контекст определяет форму: после tahan (хочу) — DA, после hakkan (начинаю) — MA, как в MaDaInfographic.

import type { QuizItem } from './quiz';
import type { Verb } from './sources';
import { translationText } from './dictionaryTranslations.js';

export function maDaPictureItems(verbs: Verb[]): QuizItem[] {
  return verbs.flatMap((verb) => [
      {
        prompt: `Ma tahan ___ · ${translationText(verb.en, verb.ru, verb.tr)}`,
        picture: verb.picture,
        blanks: [{ label: 'eesti keeles', answer: verb.da }],
      },
      {
        prompt: `Ma hakkan ___ · ${translationText(verb.en, verb.ru, verb.tr)}`,
        picture: verb.picture,
        blanks: [{ label: 'eesti keeles', answer: verb.ma }],
      },
    ]);
}
