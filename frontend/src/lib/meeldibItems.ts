// Предложения «Mulle meeldib / ei meeldi + DA-инфинитив»: английская подсказка,
// допустимые эстонские инфинитивы (первый — правильный ответ) и продолжение фразы.

export type MeeldibItem = {
  en: string;
  answers: string[];
  rest: string;
};

export const meeldibItems: MeeldibItem[] = [
  { en: 'read', answers: ['lugeda'], rest: 'paksu romaani' },
  { en: 'wake up', answers: ['ärgata'], rest: 'vara/hilja' },
  { en: 'work', answers: ['töötada'], rest: 'kodukontoris' },
  { en: 'drink', answers: ['juua'], rest: 'kanget kohvi' },
  { en: 'wait', answers: ['oodata'], rest: 'kedagi' },
  { en: 'meet', answers: ['kohtuda'], rest: 'töökaaslastega' },
  { en: 'sit', answers: ['istuda'], rest: 'öösel netis' },
  { en: 'eat', answers: ['süüa'], rest: 'midagi eksootilist' },
  { en: 'go, visit', answers: ['käia'], rest: 'turul' },
  { en: 'clean', answers: ['koristada'], rest: 'kodu' },
  { en: 'watch', answers: ['vaadata'], rest: 'seebiseriaale' },
  { en: 'exercise', answers: ['treenida'], rest: 'jõusaalis' },
  { en: 'walk', answers: ['jalutada'], rest: 'surnuaias' },
  { en: 'show', answers: ['näidata'], rest: 'sõbrale oma puhkuse fotosid' },
  { en: 'go, visit', answers: ['käia'], rest: 'poodides' },
  { en: 'call', answers: ['helistada'], rest: 'sõpradele' },
  { en: 'get', answers: ['saada'], rest: 'kingitusi' },
  { en: 'travel', answers: ['reisida'], rest: 'suure pagasiga' },
  { en: 'drink', answers: ['juua'], rest: 'igal õhtul klaas veini' },
  { en: 'talk', answers: ['rääkida'], rest: 'palju ülemusega' },
  { en: 'listen', answers: ['kuulata'], rest: 'muusikat' },
  { en: 'eat', answers: ['süüa'], rest: 'uhkes restoranis' },
  { en: 'say', answers: ['öelda'], rest: 'midagi eesti keeles' },
  { en: 'think', answers: ['mõelda'], rest: 'elust' },
  { en: 'dream', answers: ['unistada'], rest: 'suurest rahast' },
  { en: 'study', answers: ['õppida'], rest: 'XXX keelt' },
  { en: 'help', answers: ['aidata'], rest: 'kedagi' },
  { en: 'be late', answers: ['hilineda'], rest: 'tööle' },
  { en: 'take pictures', answers: ['teha'], rest: 'pilte telefoniga' },
  { en: 'swim', answers: ['ujuda'], rest: 'külmas vees' },
  { en: 'go', answers: ['minna'], rest: 'vara magama' },
];
