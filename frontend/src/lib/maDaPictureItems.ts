// Вопросы на выбор MA или DA инфинитива по картинке глагола.
// Контекст определяет форму: после tahan (хочу) — DA, после hakkan (начинаю) — MA, как в MaDaInfographic.

import type { QuizItem } from './quiz';
import type { Verb } from './sources';

export function maDaPictureItems(verbs: Verb[]): QuizItem[] {
  return verbs
    .filter((verb) => verb.picture)
    .flatMap((verb) => [
      {
        prompt: `Ma tahan ___ · ${verb.en}`,
        picture: verb.picture,
        blanks: [{ label: 'eesti keeles', answer: verb.da }],
      },
      {
        prompt: `Ma hakkan ___ · ${verb.en}`,
        picture: verb.picture,
        blanks: [{ label: 'eesti keeles', answer: verb.ma }],
      },
    ]);
}
