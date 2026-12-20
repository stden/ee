import { b1Illustrations } from './b1Illustrations.ts';
import { ekiVerbPictures } from './ekiVerbPictures.ts';
import { verbForms } from './verbForms.ts';

export type WordIllustration = { icon: string; badge?: string };

// Варианты одной лексемы используют общую сценку. Это смысловой словарь,
// а не выбор картинки по номеру слова или по теме всего раздела.
const groups: [words: string, icon: string, badge?: string][] = [
  ['tere', 'hand', '♥'],
  ['aitäh', 'gift', '♥'],
  ['palun', 'hand', '?'],
  ['vabandust', 'heart', '!'],
  ['olema|olla|olen|oled|on|ole|oleme|ta oli|me olime|olid', 'person', '✓'],
  ['elama|elada|elan|nad elasid', 'home'],
  ['rääkima|rääkida|räägin|räägid|sa rääkisid', 'speech'],
  ['ütlema|öelda|ütlen', 'speech', '!'],
  ['sööma|süüa|söön|ma sõin', 'eat'],
  ['jooma|juua|joon|me jõime', 'drink'],
  ['kirjutama|kirjutada|kirjutan', 'write'],
  ['lugema|lugeda|loen|ta luges', 'read'],
  ['töötama|töötada|töötan|töötad|töötab|töötanud|tööta', 'briefcase'],
  ['mängima|mängida|mängin|arvutimängu|minecraft', 'game'],
  ['puhkama|puhata|puhkan', 'sofa'],
  ['minema|minna|lähen|ma läksin', 'walk', '→'],
  ['tulema|tulla|tulen|tule|ta tuli', 'door', '←'],
  ['käima|käia|käin', 'walk', '↔'],
  ['ostma|osta|ostan|ma ostsin', 'basket'],
  ['müüma|müüa|müün|müüsid', 'shop', '€'],
  ['jooksma|joosta|jooksen', 'run'],
  ['nägema|näha|näen|ma nägin', 'eye'],
  ['vaatama|vaadata|vaatan', 'eye', '→'],
  ['mõtlema|mõelda|mõtlen', 'thought'],
  ['istuma|istuda|istun', 'sit'],
  ['sõitma|sõita|sõidan', 'car', '→'],
  ['jalutama|jalutada|jalutan|kõndima|kõndida', 'walk'],
  ['magama|magada|magan', 'sleep'],
  ['tantsima|tantsida|tantsin', 'dance'],
  ['laulma|laulda|laulan', 'music'],
  ['aitama|aidata|aitan|aita|aitad', 'help'],
  ['otsima|otsida|otsin', 'search'],
  ['armastama|armastada|armastan|meeldib', 'heart'],
  ['koristama|koristada|koristan', 'broom'],
  ['küsima|küsida|küsin|küsisin', 'question'],
  ['vastama|vastata|vastan', 'speech', '✓'],
  ['õpetama|õpetada|õpetan|õpetaja', 'teach'],
  ['õppima|õppida|õpin|õppinud', 'book', '+'],
  ['ootama|oodata|ootan', 'hourglass'],
  ['kuulma|kuulda|kuulen|kuule|kõrvad', 'ear'],
  ['kuulama|kuulata|kuulan', 'ear', '♪'],
  ['unustama|unustada|unustan', 'thought', '×'],
  ['unistama|unistada|unistan|unistasid|unistasime|unistas', 'thought', '♥'],
  ['ujuma|ujuda|ujun', 'swim'],
  ['pildistama|pildistada|pildistan|näidata', 'camera'],
  ['kohtuma|kohtuda|kohtun|tuttavaks|tuttavad|saame tuttavaks', 'handshake'],
  ['jääma|jääda|jään', 'person', '↓'],
  ['jätma|jätta|jätan', 'bag', '→'],
  ['viima|viia|viin', 'carry', '→'],
  ['tooma|tuua|toon', 'carry', '←'],
  ['oskama|osata|oskan', 'graduation', '✓'],
  // tanavad — написание из исходного упражнения; по смыслу это tahavad.
  ['tahtma|tahta|tahan|tahad|tahavad|tanavad', 'heart', '→'],
  ['kinkima|kinkida|kingin', 'gift'],
  ['tundma|tunda|tunnen|tunne', 'people', '✓'],
  ['ärkama|ärgata|ärkan', 'clock', '!'],
  ['pakkuma|pakkuda|pakun|paku', 'hand', '→'],
  ['võtama|võtma|võtta|võtan', 'hand', '←'],
  ['panema|panna|panen', 'carry', '↓'],
  ['andma|anda|annan', 'gift', '→'],
  ['saama|saada|saan|saame', 'gift', '←'],
  ['saatma|saata|saadan', 'mail', '→'],
  ['naerma|naerda|naeran', 'face', '♥'],
  ['nutma|nutta|nutan', 'cry'],
  ['maksma|maksta|maksan', 'money', '→'],
  ['pesema|pesta|pesen', 'washing'],
  ['reisima|reisida|reisin', 'suitcase'],
  ['tõlkima|tõlkida|tõlgin', 'speech', '↔'],
  ['hilinema|hilineda|hilinen|hilinesime', 'clock', '!'],
  ['helistama|helistada|helistan', 'phone'],
  ['tegema|teha|teen|me tegime', 'tools'],
  ['teadma|teada|tean|tea', 'thought', '✓'],
  ['treenima|treenida', 'sport'],
  ['kutsuma|kutsus|külla|tule külla|tule mulle külla', 'door', '♥'],
  ['minu|mu|oma', 'person', '♥'],
  ['ma|mina|ise|mul|mulle', 'person', '←'],
  ['sa|sina|sind|sinu|sul|sulle|teile', 'person', '→'],
  ['ta|tema|naisele', 'person'],
  ['me', 'people', '←'],
  ['pere|perest', 'family'],
  ['ema', 'family', '♥'],
  ['isa', 'family', '♥'],
  ['õde|õe|tütar', 'child'],
  ['äi|äia', 'elderly'],
  ['nimi|mart|ain|tarmo', 'card'],
  ['ja|ka', 'puzzle', '+'],
  ['mul on|meil on', 'hand', '+'],
  ['gümnaasiumis|klassis', 'school'],
  ['inglise|eesti|keel|keele', 'speech', 'A'],
  ['lossis|muuseum|muuseumieksponaat', 'building'],
  ['seal|asub', 'pin', '→'],
  ['juba', 'clock', '✓'],
  ['aasta|aastat', 'calendar'],
  ['nii et|et', 'arrows', '→'],
  ['nagu', 'scales', '='],
  ['psühholoogiat', 'thought', '♥'],
  ['aga|või', 'arrows', '↔'],
  ['praegu|nüüd', 'clock', '↓'],
  ['joogaõpetaja', 'yoga'],
  ['abielus', 'heart', '2'],
  ['kes|keda|kellele', 'person', '?'],
  ['on pärit', 'map', '←'],
  ['väike|natuke|vähe', 'chart', '−'],
  ['armas', 'heart', '♥'],
  ['autot|auto', 'car'],
  ['muidugi|nojah|eks|küll|tõesti|eks ta ole', 'check'],
  ['jalgrattad|jalgratas', 'bicycle'],
  ['selles|see|selline', 'hand', '↓'],
  ['kõrges', 'apartment', '↑'],
  ['hallis', 'cloud'],
  ['majas|maja', 'home'],
  ['ei|mitte|ära|ei ole|pole', 'cross'],
  ['puhkusel|olen puhkusel', 'beach'],
  ['siis', 'clock', '→'],
  ['oo|oi', 'face', '!'],
  ['kas|mis', 'question'],
  ['ikka|jälle', 'arrows', '↔'],
  ['vana|vanad', 'elderly'],
  ['telefon', 'phone'],
  ['tutt-uus|tuttuus', 'gift', '+'],
  ['vist', 'thought', '?'],
  ['kooki|koogisõber|tort|tordid', 'cake'],
  ['kui|kui palju', 'scales', '?'],
  ['palju|suur', 'chart', '+'],
  ['noh', 'thought', '…'],
  ['liiga|liiga palju', 'chart', '!'],
  ['liiga vähe', 'chart', '−'],
  ['parem', 'chart', '↑'],
  ['ei tunne', 'people', '?'],
  ['ei tööta', 'briefcase', '×'],
  ['ei tea', 'thought', '?'],
  ['ei kuule', 'ear', '×'],
  ['ära paku|ära parem paku', 'hand', '×'],
  ['ei hilinenud', 'clock', '✓'],
  ['ei kutsunud', 'door', '×'],
  ['uba|oa', 'bean'],
  ['aed|aia', 'flower'],
  ['õis|õie', 'flower'],
  ['au', 'medal'],
  ['kurgid', 'cucumber'],
  ['vaip|vaibad', 'rug'],
  ['kapp|kapid', 'wardrobe'],
  ['pott|potid', 'pot'],
  ['tekk|tekid', 'bed'],
  ['kukk|kuked', 'rooster'],
  ['pidu|peod', 'gift', '♪'],
  ['tuba|toad', 'room'],
  ['nuga|noad', 'knife'],
  ['kass', 'cat'],
  ['koer', 'dog'],
  ['lind', 'bird'],
  ['kala', 'fish'],
  ['õun', 'apple'],
  ['leib', 'bread'],
  ['piim', 'milk'],
  ['banaan', 'banana'],
  ['raamat', 'book'],
  ['tool', 'sit'],
  ['kell', 'clock'],
  ['puu', 'tree'],
  ['päike', 'sun'],
  ['üks', 'chart', '1'],
  ['ühtegi', 'chart', '0'],
  ['nad|klassikaaslastelt', 'people'],
  ['arvuti', 'computer'],
  ['online', 'network'],
  ['lumes|talvel', 'snow'],
  ['kunagi', 'clock'],
  ['kassa', 'money'],
  ['proovinud', 'tools', '?'],
];

const baseIllustrations: Record<string, WordIllustration> = { ...b1Illustrations };
for (const [words, icon, badge] of groups) {
  for (const word of words.split('|')) {
    baseIllustrations[word] = badge ? { icon, badge } : { icon };
  }
}

// Первые 13 глаголов таблицы времён входят в базовый словарь сцен.
for (const verb of verbForms.slice(0, 13)) {
  for (const word of [verb.da, verb.present, verb.pastMa, verb.pastTa]) {
    baseIllustrations[word] = baseIllustrations[verb.ma];
  }
}

const ekiVerbFormIllustrations: Record<string, WordIllustration> = { ...ekiVerbPictures };
for (const verb of verbForms) {
  const picture = baseIllustrations[verb.ma] ?? ekiVerbPictures[verb.ma];
  if (picture) {
    for (const word of [verb.ma, verb.da, verb.present, verb.pastMa, verb.pastTa]) {
      ekiVerbFormIllustrations[word] ??= picture;
    }
  }
}

function normalizeWordKey(word: string): string {
  return word.normalize('NFC').trim().toLocaleLowerCase('et-EE').replace(/[\[\]]/g, '').replace(/\s+/g, ' ');
}

export function baseWordIllustration(word: string, hint = ''): WordIllustration | undefined {
  const key = normalizeWordKey(word);
  const meaning = hint.toLocaleLowerCase();
  if (key === 'kurk') return { icon: /cucumber|огур/.test(meaning) ? 'cucumber' : 'throat' };
  if (key === 'vastuvõtt' && /doctor|appointment|врач/.test(meaning)) return { icon: 'doctor' };
  if (key === 'teha' && /picture|photo|фотограф/.test(meaning)) return { icon: 'camera' };
  const sentence = key.match(/^mulle (meeldib|ei meeldi) (\S+)/);
  if (sentence) {
    const scene = baseIllustrations[sentence[2]];
    return scene && sentence[1] === 'ei meeldi' ? { ...scene, badge: '×' } : scene;
  }
  return baseIllustrations[key];
}

export function wordIllustration(word: string, hint = ''): WordIllustration | undefined {
  return baseWordIllustration(word, hint) ?? ekiVerbFormIllustrations[normalizeWordKey(word)];
}
