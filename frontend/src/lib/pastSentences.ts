// Лист «прошедшее время»: английские подсказки стоят на месте эстонских форм.
// В шаблоне {0}, {1} — пропуски по порядку blanks.

export type SentenceBlank = {
  en: string;
  ru: string;
  answer: string;
};

export type Sentence = {
  template: string;
  blanks: SentenceBlank[];
  estonian: string;
};

export const pastSentences: Sentence[] = [
  {
    template: 'Millest sa {0}, kui sa {1} väike?',
    blanks: [
      { en: 'dreamed', ru: 'мечтал(а)', answer: 'unistasid' },
      { en: 'were', ru: 'был(а)', answer: 'olid' },
    ],
    estonian: 'Millest sa unistasid, kui sa olid väike?',
  },
  {
    template: 'Me {0} sellest ammu.',
    blanks: [{ en: 'dreamed', ru: 'мечтали', answer: 'unistasime' }],
    estonian: 'Me unistasime sellest ammu.',
  },
  {
    template: 'Naine {0} uuest tööst.',
    blanks: [{ en: 'dreamed', ru: 'мечтала', answer: 'unistas' }],
    estonian: 'Naine unistas uuest tööst.',
  },
  {
    template: 'Me {0} tööle.',
    blanks: [{ en: 'were late', ru: 'опоздали', answer: 'hilinesime' }],
    estonian: 'Me hilinesime tööle.',
  },
  {
    template: 'Nad {0} kunagi.',
    blanks: [{ en: "weren't late", ru: 'не опаздывали', answer: 'ei hilinenud' }],
    estonian: 'Nad ei hilinenud kunagi.',
  },
  {
    template: 'Sugulane {0} mind teatrisse.',
    blanks: [{ en: 'invited', ru: 'пригласил(а)', answer: 'kutsus' }],
    estonian: 'Sugulane kutsus mind teatrisse.',
  },
  {
    template: 'Miks sa {0} teda sünnipäevale?',
    blanks: [{ en: "didn't invite", ru: 'не пригласил(а)', answer: 'ei kutsunud' }],
    estonian: 'Miks sa ei kutsunud teda sünnipäevale?',
  },
];

export type TemplatePart = { text: string; blank?: undefined } | { text?: undefined; blank: number };

export function templateParts(template: string): TemplatePart[] {
  return template
    .split(/(\{\d+\})/)
    .filter((part) => part !== '')
    .map((part) => {
      const match = part.match(/^\{(\d+)\}$/);
      return match ? { blank: Number(match[1]) } : { text: part };
    });
}
