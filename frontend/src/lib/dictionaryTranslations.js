// Переводы идут в одном порядке; старый API может ещё не присылать турецкий.
/** @param {string} [en] @param {string} [ru] @param {string} [tr] */
export function translationText(en, ru, tr) {
  return [en, ru, tr].filter(Boolean).join(' · ');
}
