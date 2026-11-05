// Диалог с листа для тренировки чтения вслух. Реплики записаны с картинки, без тире в начале.
// Выделение повторяет разметку на листе: жёлтым и розовым — слова, синим — вся реплика.

export type MarkColor = 'yellow' | 'magenta' | 'blue';

export type DialogueLine = {
  et: string;
  mark?: { text: string; color: MarkColor };
};

export type LineSegment = { text: string; color?: MarkColor };

export const dialogueLines: DialogueLine[] = [
  { et: 'Ma aitan sind iga päev!' },
  { et: 'Aga mina aitan sind ka alati.' },
  { et: 'Kas tõesti?' },
  { et: 'Ära siis aita, kui sa selline oled...', mark: { text: 'selline', color: 'yellow' } },
  { et: 'Mis sa homme teed?' },
  { et: 'Kust ma tean, mis ma homme teen?', mark: { text: 'Kust ma tean', color: 'magenta' } },
  { et: 'Ma ei tea isegi seda, mis ma täna teen.' },
  { et: 'Sul on siis huvitav elu.' },
  { et: 'Jah, igav mul ei ole.' },
  { et: 'Keda te ootate, kas mind?' },
  { et: 'Ma ei oota, ma lihtsalt istun siin.', mark: { text: 'lihtsalt', color: 'magenta' } },
  { et: 'Mida sa otsid?' },
  { et: 'Oma pastakat.' },
  { et: 'Aga võta see sealt, kuhu sa selle tavaliselt paned.', mark: { text: 'tavaliselt', color: 'magenta' } },
  { et: 'Ma ei mäleta, kuhu ma oma asjad panen.', mark: { text: 'Ma ei mäleta, kuhu ma oma asjad panen.', color: 'blue' } },
  { et: 'Osta siis uus!' },
  { et: 'Aga see oligi uus. Ostan neid iga päev.' },
  { et: 'Olgu, ma annan sulle oma pastaka.' },
];

// Сравнение ответа с текстом: регистр, знаки препинания и лишние пробелы не важны.
export function normalizeSentence(text: string): string {
  return text
    .normalize('NFC')
    .toLocaleLowerCase('et-EE')
    .replace(/[.,!?;:…"«»„“”'-]+/gu, ' ')
    .replace(/\s+/gu, ' ')
    .trim();
}

// Реплика, разбитая на обычный текст и выделенный фрагмент.
export function segments(line: DialogueLine): LineSegment[] {
  if (!line.mark) return [{ text: line.et }];
  const start = line.et.indexOf(line.mark.text);
  if (start < 0) return [{ text: line.et }];
  const end = start + line.mark.text.length;
  return [
    { text: line.et.slice(0, start) },
    { text: line.et.slice(start, end), color: line.mark.color },
    { text: line.et.slice(end) },
  ];
}
