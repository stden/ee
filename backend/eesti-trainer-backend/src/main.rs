use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use deadpool_postgres::{Manager, Pool};
use serde::{Deserialize, Serialize};
use tokio_postgres::NoTls;

#[derive(Serialize)]
struct Word {
    id: u32,
    word: String,
    translation: String,
    ru: String,
    difficulty: String,
    picture: Option<String>,
}

// (id, слово, английский, русский, уровень)
type WordRow = (u32, &'static str, &'static str, &'static str, &'static str);

const EXERCISES: &[WordRow] = &[
    (1, "Tere", "Hello", "Привет", "Beginner"),
    (2, "Aitäh", "Thank you", "Спасибо", "Beginner"),
    (3, "Palun", "Please", "Пожалуйста", "Beginner"),
    (4, "ma läksin", "I went (minema)", "я пошёл (minema)", "Elementary"),
    (5, "ma sõin", "I ate (sööma)", "я ел (sööma)", "Elementary"),
    (6, "ma ostsin", "I bought (ostma)", "я купил (ostma)", "Elementary"),
    (7, "ma nägin", "I saw (nägema)", "я видел (nägema)", "Elementary"),
    (8, "sa rääkisid", "you spoke (rääkima)", "ты говорил (rääkima)", "Elementary"),
    (9, "ta luges", "he/she read (lugema)", "он/она читал(а) (lugema)", "Elementary"),
    (10, "ta tuli", "he/she came (tulema)", "он/она пришёл (-ла) (tulema)", "Elementary"),
    (11, "ta oli", "he/she was (olema)", "он/она был(а) (olema)", "Elementary"),
    (12, "me tegime", "we did (tegema)", "мы делали (tegema)", "Elementary"),
    (13, "me jõime", "we drank (jooma)", "мы пили (jooma)", "Elementary"),
    (14, "me olime", "we were (olema)", "мы были (olema)", "Elementary"),
    (15, "nad elasid", "they lived (elama)", "они жили (elama)", "Elementary"),
    (16, "minu", "my", "мой", "Beginner"),
    (17, "nimi", "name", "имя", "Beginner"),
    (18, "ja", "and", "и", "Beginner"),
    (19, "ma", "I", "я", "Beginner"),
    (20, "elan", "I live (elama)", "я живу (elama)", "Beginner"),
    (21, "räägin", "I talk (rääkima)", "я говорю (rääkima)", "Beginner"),
    (22, "teile", "to you (polite or plural)", "вам", "Beginner"),
    (23, "oma", "own", "свой", "Beginner"),
    (24, "perest", "about family (pere)", "о семье (pere)", "Beginner"),
    (25, "mul on", "I have", "у меня есть", "Beginner"),
    (26, "on", "is", "есть (является)", "Beginner"),
    (27, "ema", "mother", "мама", "Beginner"),
    (28, "isa", "father", "папа", "Beginner"),
    (29, "üks", "one", "один", "Beginner"),
    (30, "õde", "sister", "сестра", "Beginner"),
    (31, "töötab", "works (töötama)", "работает (töötama)", "Beginner"),
    (32, "gümnaasiumis", "at the gymnasium (high school)", "в гимназии", "Beginner"),
    (33, "inglise", "English", "английский", "Beginner"),
    (34, "keele", "language (keel, genitive)", "языка (keel, род. п.)", "Beginner"),
    (35, "õpetaja", "teacher", "учитель", "Beginner"),
    (36, "tema", "his / her", "его / её", "Beginner"),
    (37, "lossis", "in the castle (loss)", "в замке (loss)", "Beginner"),
    (38, "seal", "there", "там", "Beginner"),
    (39, "asub", "is located (asuma)", "находится (asuma)", "Beginner"),
    (40, "muuseum", "museum", "музей", "Beginner"),
    (41, "mu", "my (informal)", "мой (разг.)", "Beginner"),
    (42, "töötanud", "worked (töötama)", "работал (töötama)", "Beginner"),
    (43, "juba", "already", "уже", "Beginner"),
    (44, "aastat", "years (aasta)", "лет (aasta)", "Beginner"),
    (45, "nii et", "so", "так что", "Beginner"),
    (46, "ta", "he / she", "он / она", "Beginner"),
    (47, "ise", "himself / herself", "сам / сама", "Beginner"),
    (48, "ka", "also", "тоже", "Beginner"),
    (49, "nagu", "like", "как", "Beginner"),
    (50, "muuseumieksponaat", "museum exhibit", "музейный экспонат", "Beginner"),
    (51, "õe", "sister's (õde)", "сестры (õde, род. п.)", "Beginner"),
    (52, "õppinud", "studied (õppima)", "учился (õppima)", "Beginner"),
    (53, "psühholoogiat", "psychology", "психологию", "Beginner"),
    (54, "aga", "but", "но", "Beginner"),
    (55, "praegu", "now", "сейчас", "Beginner"),
    (56, "joogaõpetaja", "yoga teacher", "учитель йоги", "Beginner"),
    (57, "olen", "I am (olema)", "я есть (olema)", "Beginner"),
    (58, "abielus", "married", "женат / замужем", "Beginner"),
    (59, "kes", "who", "кто", "Beginner"),
    (60, "on pärit", "is from", "родом из", "Beginner"),
    (61, "meil on", "we have", "у нас есть", "Beginner"),
    (62, "väike", "small", "маленький", "Beginner"),
    (63, "armas", "dear / lovely", "милый", "Beginner"),
    (64, "tütar", "daughter", "дочь", "Beginner"),
    (65, "ei ole", "is not", "не является / нет", "Beginner"),
    (66, "autot", "car (auto)", "машину (auto)", "Beginner"),
    (67, "muidugi", "of course", "конечно", "Beginner"),
    (68, "jalgrattad", "bicycles (jalgratas)", "велосипеды (jalgratas)", "Beginner"),

    // Слова и выражения из диалогов о знакомстве, гостях и угощении.
    (69, "nojah", "well, yes", "ну да", "Beginner"),
    (70, "eks", "surely; isn't it? (particle)", "ведь; не так ли? (частица)", "Beginner"),
    (71, "ole", "be (form used in ei ole and eks ta ole)", "быть, есть (форма в ei ole и eks ta ole)", "Beginner"),
    (72, "kuule", "listen!; hear (after ei)", "слушай!; слышать (после ei)", "Beginner"),
    (73, "tunnen", "I know; I recognise", "я знаю; я узнаю", "Beginner"),
    (74, "sind", "you (object)", "тебя", "Beginner"),
    (75, "sa", "you (singular, short form)", "ты (краткая форма)", "Beginner"),
    (76, "töötad", "you work", "ты работаешь", "Beginner"),
    (77, "selles", "in this; in that", "в этом; в том", "Beginner"),
    (78, "kõrges", "in a tall, high (building)", "в высоком (доме)", "Beginner"),
    (79, "hallis", "in a grey (building)", "в сером (доме)", "Beginner"),
    (80, "majas", "in a house; in a building", "в доме; в здании", "Beginner"),
    (81, "mina", "I (full, emphatic form)", "я (полная, ударная форма)", "Beginner"),
    (82, "küll", "indeed; certainly (emphasis)", "уж; действительно (усилительная частица)", "Beginner"),
    (83, "ei", "not (verb negator)", "не (отрицание глагола)", "Beginner"),
    (84, "tunne", "know (a person); feel (after ei, from tundma)", "знать (кого-то); чувствовать (после ei, от tundma)", "Beginner"),
    (85, "tööta", "work (after ei)", "работать (после ei)", "Beginner"),
    (86, "puhkusel", "on holiday; on leave", "в отпуске", "Beginner"),
    (87, "saame", "we get; we become", "мы получаем; мы становимся", "Beginner"),
    (88, "siis", "then; in that case", "тогда; в таком случае", "Beginner"),
    (89, "tuttavaks", "acquainted (in saame tuttavaks)", "знакомыми (в saame tuttavaks)", "Beginner"),
    (90, "Mart", "Mart (male given name)", "Март (мужское имя)", "Beginner"),
    (91, "oo", "oh!", "о!", "Beginner"),
    (92, "keda", "whom; who (object)", "кого", "Beginner"),
    (93, "näen", "I see", "я вижу", "Beginner"),
    (94, "kas", "whether; yes/no question particle", "ли; вопросительная частица", "Beginner"),
    (95, "see", "this; that", "это; этот; тот", "Beginner"),
    (96, "oled", "you are", "ты есть; ты являешься", "Beginner"),
    (97, "sina", "you (singular, full form)", "ты (полная форма)", "Beginner"),
    (98, "tea", "know (after ei)", "знать (после ei)", "Beginner"),
    (99, "me", "we", "мы", "Beginner"),
    (100, "oleme", "we are", "мы есть; мы являемся", "Beginner"),
    (101, "tuttavad", "acquainted; familiar (plural)", "знакомые; знакомы", "Beginner"),
    (102, "oi", "oh!; oops!", "ой!", "Beginner"),
    (103, "vabandust", "sorry; excuse me", "извините; прошу прощения", "Beginner"),
    (104, "nüüd", "now", "теперь; сейчас", "Beginner"),
    (105, "et", "that (conjunction)", "что (союз)", "Beginner"),
    (106, "pole", "am/is/are not (ei ole)", "не является; нет (сокращённое ei ole)", "Beginner"),
    (107, "tõesti", "really; indeed", "действительно; правда", "Beginner"),
    (108, "tule", "come!", "приходи!", "Beginner"),
    (109, "mulle", "to me", "мне", "Beginner"),
    (110, "külla", "for a visit", "в гости", "Beginner"),
    (111, "mis", "what", "что", "Beginner"),
    (112, "räägid", "you speak; you are saying", "ты говоришь", "Beginner"),
    (113, "ikka", "still; nevertheless", "всё ещё; по-прежнему; всё равно", "Beginner"),
    (114, "sul", "you (in sul on: you have)", "у тебя (краткая форма sinul)", "Beginner"),
    (115, "vana", "old", "старый", "Beginner"),
    (116, "telefon", "telephone; phone", "телефон", "Beginner"),
    (117, "mul", "I (in mul on: I have)", "у меня (краткая форма minul)", "Beginner"),
    (118, "tutt-uus", "brand-new (source spelling; standard: tuttuus)", "совершенно новый (в тексте с дефисом; нормативно: tuttuus)", "Beginner"),
    (119, "sinu", "your; yours", "твой; твоего", "Beginner"),
    (120, "kõrvad", "ears", "уши", "Beginner"),
    (121, "vist", "probably; apparently", "наверное; видимо", "Beginner"),
    (122, "vanad", "old (plural)", "старые", "Beginner"),
    (123, "pakun", "I offer", "я предлагаю", "Beginner"),
    (124, "sulle", "to you (singular)", "тебе", "Beginner"),
    (125, "natuke", "a little; a bit", "немного; чуть-чуть", "Beginner"),
    (126, "kooki", "some cake (partitive of kook)", "торта; пирога (часть; форма kook)", "Beginner"),
    (127, "kui", "how (in kui palju); when; if", "как (в kui palju); когда; если", "Beginner"),
    (128, "palju", "much; many; a lot", "много", "Beginner"),
    (129, "noh", "well (interjection)", "ну (междометие)", "Beginner"),
    (130, "mitte", "not (before non-verbs: mitte kunagi, mitte mina)", "не (не при глаголе: mitte kunagi, mitte mina)", "Beginner"),
    (131, "liiga", "too; excessively", "слишком", "Beginner"),
    (132, "vähe", "little; few; not much", "мало", "Beginner"),
    (133, "ära", "do not (prohibitive particle)", "не (запрет)", "Beginner"),
    (134, "parem", "better", "лучше", "Beginner"),
    (135, "paku", "offer!; in ära paku: do not offer", "предлагай!; в ära paku: не предлагай", "Beginner"),
    (136, "suur", "big; large; great", "большой", "Beginner"),
    (137, "koogisõber", "cake lover; fan of cake", "любитель торта; любитель пирогов", "Beginner"),
    (138, "pakkuma", "to offer (MA form)", "предлагать (форма MA)", "Beginner"),
    (139, "pakkuda", "to offer (DA form)", "предлагать (форма DA)", "Beginner"),
    (140, "tahad", "you want", "ты хочешь", "Beginner"),
    (141, "eks ta ole", "that's how it is; indeed", "так оно и есть; ну да", "Elementary"),
    (142, "saame tuttavaks", "let's get acquainted", "давай(те) познакомимся", "Elementary"),
    (143, "ei tunne", "do not know; do not recognise", "не знаю; не узнаю", "Elementary"),
    (144, "ei tööta", "do not work", "не работаю", "Elementary"),
    (145, "olen puhkusel", "I am on holiday; I am on leave", "я в отпуске", "Elementary"),
    (146, "ei tea", "do not know", "не знаю", "Elementary"),
    (147, "tule külla", "come and visit", "приходи в гости", "Elementary"),
    (148, "tule mulle külla", "come and visit me", "приходи ко мне в гости", "Elementary"),
    (149, "ei kuule", "cannot hear", "не слышу", "Elementary"),
    (150, "kui palju", "how much; how many", "сколько", "Elementary"),
    (151, "liiga palju", "too much; too many", "слишком много", "Elementary"),
    (152, "liiga vähe", "too little; too few", "слишком мало", "Elementary"),
    (153, "ära paku", "do not offer", "не предлагай", "Elementary"),
    (154, "ära parem paku", "you'd better not offer", "лучше не предлагай", "Elementary"),
    // Слова из одних гласных: родительный падеж и au.
    (155, "äia", "father-in-law's (äi)", "тестя / свёкра (äi, род. п.)", "Beginner"),
    (156, "oa", "bean (uba, genitive)", "боба / фасоли (uba, род. п.)", "Beginner"),
    (157, "aia", "garden's (aed)", "сада (aed, род. п.)", "Beginner"),
    (158, "õie", "flower's (õis)", "цветка (õis, род. п.)", "Beginner"),
    (159, "au", "honour", "честь", "Beginner"),
];

// (id, слово, английский, русский, цвет образца)
const COLORS: &[(u32, &str, &str, &str, &str)] = &[
    (1, "punane", "red", "красный", "#e53935"),
    (2, "sinine", "blue", "синий", "#1e88e5"),
    (3, "kollane", "yellow", "жёлтый", "#fdd835"),
    (4, "roheline", "green", "зелёный", "#43a047"),
    (5, "must", "black", "чёрный", "#000000"),
    (6, "valge", "white", "белый", "#ffffff"),
    (7, "hall", "grey", "серый", "#9e9e9e"),
    (8, "pruun", "brown", "коричневый", "#795548"),
    (9, "oranž", "orange", "оранжевый", "#fb8c00"),
    (10, "roosa", "pink", "розовый", "#f48fb1"),
    (11, "lilla", "purple", "фиолетовый", "#8e24aa"),
    (12, "helesinine", "light blue", "голубой", "#81d4fa"),
];

#[derive(Serialize)]
struct Verb {
    id: u32,
    ma: String,
    da: String,
    n: String,
    en: String,
    ru: String,
    // Выделение как на листе учителя: "forms" — даны все три формы, "n" — выделена только форма N, "" — без выделения.
    highlight: String,
    picture: Option<String>,
}

const FORMS: &str = "forms";
const N_ONLY: &str = "n";
const PLAIN: &str = "";

// (id, MA, DA, N, английский, русский, выделение, картинка)
const VERBS: &[(u32, &str, &str, &str, &str, &str, &str, Option<&str>)] = &[
    (1, "olema", "olla", "olen", "to be", "быть", PLAIN, None),
    (2, "elama", "elada", "elan", "to live", "жить", FORMS, Some("🏠")),
    (3, "rääkima", "rääkida", "räägin", "to speak", "говорить", PLAIN, Some("🗣️")),
    (4, "ütlema", "öelda", "ütlen", "to say", "сказать", PLAIN, Some("💬")),
    (5, "sööma", "süüa", "söön", "to eat", "есть", PLAIN, Some("🍽️")),
    (6, "jooma", "juua", "joon", "to drink", "пить", PLAIN, Some("🥤")),
    (7, "kirjutama", "kirjutada", "kirjutan", "to write", "писать", FORMS, Some("✍️")),
    (8, "lugema", "lugeda", "loen", "to read", "читать", PLAIN, Some("📖")),
    (9, "töötama", "töötada", "töötan", "to work", "работать", FORMS, Some("💼")),
    (10, "mängima", "mängida", "mängin", "to play", "играть", FORMS, Some("🎲")),
    (11, "puhkama", "puhata", "puhkan", "to rest", "отдыхать", PLAIN, Some("🛋️")),
    (12, "minema", "minna", "lähen", "to go", "идти", PLAIN, Some("🚶")),
    (13, "tulema", "tulla", "tulen", "to come", "приходить", PLAIN, Some("🚪")),
    (14, "käima", "käia", "käin", "to go (regularly), to visit", "ходить", PLAIN, Some("👣")),
    (15, "ostma", "osta", "ostan", "to buy", "покупать", PLAIN, Some("🛒")),
    (16, "müüma", "müüa", "müün", "to sell", "продавать", PLAIN, Some("💰")),
    (17, "jooksma", "joosta", "jooksen", "to run", "бегать", PLAIN, Some("🏃")),
    (18, "nägema", "näha", "näen", "to see", "видеть", PLAIN, Some("👁️")),
    (19, "vaatama", "vaadata", "vaatan", "to watch, to look", "смотреть", FORMS, Some("👀")),
    (20, "mõtlema", "mõelda", "mõtlen", "to think", "думать", FORMS, Some("🤔")),
    (21, "istuma", "istuda", "istun", "to sit", "сидеть", N_ONLY, Some("🪑")),
    (22, "sõitma", "sõita", "sõidan", "to drive, to ride", "ехать", PLAIN, Some("🚗")),
    (23, "jalutama", "jalutada", "jalutan", "to walk, to stroll", "гулять", N_ONLY, Some("🌳")),
    (24, "magama", "magada", "magan", "to sleep", "спать", N_ONLY, Some("😴")),
    (25, "tantsima", "tantsida", "tantsin", "to dance", "танцевать", N_ONLY, Some("💃")),
    (26, "laulma", "laulda", "laulan", "to sing", "петь", PLAIN, Some("🎤")),
    (27, "aitama", "aidata", "aitan", "to help", "помогать", FORMS, Some("🤝")),
    (28, "otsima", "otsida", "otsin", "to look for, to search", "искать", N_ONLY, Some("🔍")),
    (29, "armastama", "armastada", "armastan", "to love", "любить", N_ONLY, Some("❤️")),
    (30, "koristama", "koristada", "koristan", "to clean, to tidy up", "убирать", N_ONLY, Some("🧹")),
    (31, "küsima", "küsida", "küsin", "to ask (a question)", "спрашивать", N_ONLY, Some("❓")),
    (32, "vastama", "vastata", "vastan", "to answer", "отвечать", PLAIN, Some("🗨️")),
    (33, "õpetama", "õpetada", "õpetan", "to teach", "учить (преподавать)", N_ONLY, Some("👩‍🏫")),
    (34, "õppima", "õppida", "õpin", "to learn, to study", "учиться, изучать", FORMS, Some("📚")),
    (35, "ootama", "oodata", "ootan", "to wait", "ждать", FORMS, Some("⏳")),
    (36, "kuulma", "kuulda", "kuulen", "to hear", "слышать", PLAIN, Some("👂")),
    (37, "kuulama", "kuulata", "kuulan", "to listen", "слушать", PLAIN, Some("🎧")),
    (38, "unustama", "unustada", "unustan", "to forget", "забывать", N_ONLY, Some("🤷")),
    (39, "unistama", "unistada", "unistan", "to dream (of), to daydream", "мечтать", N_ONLY, Some("💭")),
    (40, "ujuma", "ujuda", "ujun", "to swim", "плавать", N_ONLY, Some("🏊")),
    (41, "pildistama", "pildistada", "pildistan", "to take pictures", "фотографировать", N_ONLY, Some("📷")),
    (42, "kohtuma", "kohtuda", "kohtun", "to meet", "встречаться", N_ONLY, Some("👥")),
    (43, "jääma", "jääda", "jään", "to stay, to remain", "оставаться", PLAIN, Some("🧍")),
    (44, "jätma", "jätta", "jätan", "to leave (something)", "оставлять", PLAIN, None),
    (45, "viima", "viia", "viin", "to take (somewhere), to carry", "относить, отвозить", PLAIN, Some("🚚")),
    (46, "tooma", "tuua", "toon", "to bring", "приносить", PLAIN, Some("📥")),
    (47, "oskama", "osata", "oskan", "to know how, to be skilled at", "уметь", FORMS, Some("🎓")),
    (48, "tahtma", "tahta", "tahan", "to want", "хотеть", PLAIN, Some("🙋")),
    (49, "kinkima", "kinkida", "kingin", "to give as a present", "дарить", FORMS, Some("🎁")),
    (50, "tundma", "tunda", "tunnen", "to feel; to know (a person)", "чувствовать; знать (кого-то)", PLAIN, Some("💓")),
    (51, "ärkama", "ärgata", "ärkan", "to wake up", "просыпаться", FORMS, Some("⏰")),
    (52, "pakkuma", "pakkuda", "pakun", "to offer", "предлагать", FORMS, Some("🍰")),
];

#[derive(Serialize)]
struct Gradation {
    id: u32,
    group: String,
    sg: String,
    pl: String,
    en: String,
    ru: String,
    picture: Option<String>,
}

const GROUP_CONSONANT: &str = "T → D, K → G, P → B";
const GROUP_GEMINATE: &str = "PP → P, TT → T, KK → K";
const GROUP_LOSS: &str = "D, B or G drops, the vowel changes · Выпадает D, B или G, меняется гласный";

// Квадратные скобки отмечают часть слова, которая меняется при чередовании ступеней.
// (id, группа, единственное, множественное, английский, русский, картинка)
const GRADATION: &[(u32, &str, &str, &str, &str, &str, Option<&str>)] = &[
    (1, GROUP_CONSONANT, "TOR[T]", "TOR[D]ID", "cake", "торт", Some("🎂")),
    (2, GROUP_CONSONANT, "KUR[K]", "KUR[G]ID", "cucumber", "огурец", Some("🥒")),
    (3, GROUP_CONSONANT, "VAI[P]", "VAI[B]AD", "carpet", "ковёр", None),
    (4, GROUP_GEMINATE, "KA[PP]", "KA[P]ID", "cupboard", "шкаф", Some("🗄️")),
    (5, GROUP_GEMINATE, "PO[TT]", "PO[T]ID", "pot", "горшок", Some("🪴")),
    (6, GROUP_GEMINATE, "TE[KK]", "TE[K]ID", "blanket", "одеяло", Some("🛏️")),
    (7, GROUP_GEMINATE, "KU[KK]", "KU[K]ED", "rooster", "петух", Some("🐓")),
    (8, GROUP_LOSS, "[PIDU]", "[PEOD]", "party", "праздник", Some("🎉")),
    (9, GROUP_LOSS, "[TUBA]", "[TOAD]", "room", "комната", Some("🚪")),
    (10, GROUP_LOSS, "[NUGA]", "[NOAD]", "knife", "нож", Some("🔪")),
];

// Словарь B1 по темам: {"themes": [{"theme", "ru", "en", "words": [{"word", "en", "ru"}]}]}.
// Файл встроен в бинарник и отдаётся как есть; проверяется при сборке данных, а не здесь.
const B1_VOCABULARY_JSON: &str = include_str!("../data/b1_vocabulary.json");

#[derive(Serialize)]
struct Progress {
    word: String,
    correct_count: i32,
    wrong_count: i32,
    streak: i32,
    last_correct_at: Option<String>,
    last_answered_at: String,
}

#[derive(Deserialize)]
struct Answer {
    word: String,
    correct: bool,
    // Что именно написал ученик; старые клиенты поле не присылают.
    #[serde(default)]
    answer: String,
}

#[derive(Serialize)]
struct AnswerRow {
    word: String,
    answer: String,
    correct: bool,
    answered_at: String,
}

#[derive(Deserialize)]
struct AnswersQuery {
    word: Option<String>,
    limit: Option<i64>,
}

const CREATE_PROGRESS: &str = "CREATE TABLE IF NOT EXISTS word_progress (
    word TEXT PRIMARY KEY,
    correct_count INTEGER NOT NULL DEFAULT 0,
    wrong_count INTEGER NOT NULL DEFAULT 0,
    streak INTEGER NOT NULL DEFAULT 0,
    last_correct_at TIMESTAMPTZ,
    last_answered_at TIMESTAMPTZ NOT NULL
);
CREATE TABLE IF NOT EXISTS answers (
    id BIGSERIAL PRIMARY KEY,
    word TEXT NOT NULL,
    answer TEXT NOT NULL,
    correct BOOLEAN NOT NULL,
    answered_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS answers_word_idx ON answers (word, answered_at DESC)";

const INSERT_ANSWER: &str = "INSERT INTO answers (word, answer, correct) VALUES ($1, $2, $3)";

const SELECT_ANSWERS: &str = "SELECT word, answer, correct,
    to_char(answered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS answered_at
    FROM answers WHERE ($1::text IS NULL OR word = $1) ORDER BY answered_at DESC, id DESC LIMIT $2";

// Даты отдаём строкой ISO 8601 в UTC, чтобы не тянуть chrono.
const PROGRESS_COLUMNS: &str = "word, correct_count, wrong_count, streak,
    to_char(last_correct_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS last_correct_at,
    to_char(last_answered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS last_answered_at";

// $1 — слово, $2 — 1 при верном ответе и 0 при неверном.
const UPSERT_ANSWER: &str = "INSERT INTO word_progress (word, correct_count, wrong_count, streak, last_correct_at, last_answered_at)
    VALUES ($1, $2, 1 - $2, $2, CASE WHEN $2 = 1 THEN now() END, now())
    ON CONFLICT (word) DO UPDATE SET
        correct_count = word_progress.correct_count + EXCLUDED.correct_count,
        wrong_count = word_progress.wrong_count + EXCLUDED.wrong_count,
        streak = CASE WHEN EXCLUDED.correct_count = 1 THEN word_progress.streak + 1 ELSE 0 END,
        last_correct_at = CASE WHEN EXCLUDED.correct_count = 1 THEN now() ELSE word_progress.last_correct_at END,
        last_answered_at = now()";

fn words(rows: &[WordRow]) -> Vec<Word> {
    rows.iter()
        .map(|&(id, word, en, ru, difficulty)| Word {
            id,
            word: word.into(),
            translation: en.into(),
            ru: ru.into(),
            difficulty: difficulty.into(),
            picture: None,
        })
        .collect()
}

fn progress_row(row: &tokio_postgres::Row) -> Progress {
    Progress {
        word: row.get("word"),
        correct_count: row.get("correct_count"),
        wrong_count: row.get("wrong_count"),
        streak: row.get("streak"),
        last_correct_at: row.get("last_correct_at"),
        last_answered_at: row.get("last_answered_at"),
    }
}

// Адрес базы приходит из EnvironmentFile юнита (EESTI_DATABASE_URL), в коде пароля нет.
fn pool_from_env() -> Result<Pool, String> {
    let url = std::env::var("EESTI_DATABASE_URL").map_err(|_| "EESTI_DATABASE_URL is not set".to_string())?;
    let config: tokio_postgres::Config = url.parse().map_err(|error| format!("EESTI_DATABASE_URL: {error}"))?;
    Pool::builder(Manager::new(config, NoTls))
        .max_size(4)
        .build()
        .map_err(|error| error.to_string())
}

// Таблицы словаря; их заполняет команда `seed`, API пока отдаёт словарь из констант.
const CREATE_DICTIONARY: &str = "CREATE TABLE IF NOT EXISTS exercises (
    id INTEGER PRIMARY KEY,
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    difficulty TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS colors (
    id INTEGER PRIMARY KEY,
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    swatch TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS verbs (
    id INTEGER PRIMARY KEY,
    ma TEXT NOT NULL,
    da TEXT NOT NULL,
    n TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    highlight TEXT NOT NULL,
    picture TEXT
);
CREATE TABLE IF NOT EXISTS gradation (
    id INTEGER PRIMARY KEY,
    grp TEXT NOT NULL,
    sg TEXT NOT NULL,
    pl TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    picture TEXT
);
CREATE TABLE IF NOT EXISTS b1_themes (
    id INTEGER PRIMARY KEY,
    theme TEXT NOT NULL,
    ru TEXT NOT NULL,
    translation TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS b1_words (
    id SERIAL PRIMARY KEY,
    theme_id INTEGER NOT NULL REFERENCES b1_themes (id),
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL
)";

async fn init_schema(pool: &Pool) -> Result<(), String> {
    let client = pool.get().await.map_err(|error| error.to_string())?;
    client.batch_execute(CREATE_PROGRESS).await.map_err(|error| error.to_string())?;
    client.batch_execute(CREATE_DICTIONARY).await.map_err(|error| error.to_string())
}

#[derive(Deserialize)]
struct B1Vocabulary {
    themes: Vec<B1Theme>,
}

#[derive(Deserialize)]
struct B1Theme {
    theme: String,
    ru: String,
    en: String,
    words: Vec<B1Word>,
}

#[derive(Deserialize)]
struct B1Word {
    word: String,
    en: String,
    ru: String,
}

// Копирует весь словарь в базу одной транзакцией. Таблицы очищаются и заполняются заново,
// поэтому повторный запуск даёт тот же результат. Таблицы прогресса не трогаются.
async fn seed_dictionary(pool: &Pool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let vocabulary: B1Vocabulary = serde_json::from_str(B1_VOCABULARY_JSON)?;
    let mut client = pool.get().await?;
    let tx = client.transaction().await?;
    tx.batch_execute("TRUNCATE exercises, colors, verbs, gradation, b1_themes, b1_words RESTART IDENTITY").await?;
    for &(id, word, translation, ru, difficulty) in EXERCISES {
        let id = id as i32;
        tx.execute(
            "INSERT INTO exercises (id, word, translation, ru, difficulty) VALUES ($1, $2, $3, $4, $5)",
            &[&id, &word, &translation, &ru, &difficulty],
        )
        .await?;
    }
    for &(id, word, translation, ru, swatch) in COLORS {
        let id = id as i32;
        tx.execute(
            "INSERT INTO colors (id, word, translation, ru, swatch) VALUES ($1, $2, $3, $4, $5)",
            &[&id, &word, &translation, &ru, &swatch],
        )
        .await?;
    }
    for &(id, ma, da, n, translation, ru, highlight, picture) in VERBS {
        let id = id as i32;
        tx.execute(
            "INSERT INTO verbs (id, ma, da, n, translation, ru, highlight, picture) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
            &[&id, &ma, &da, &n, &translation, &ru, &highlight, &picture],
        )
        .await?;
    }
    for &(id, group, sg, pl, translation, ru, picture) in GRADATION {
        let id = id as i32;
        tx.execute(
            "INSERT INTO gradation (id, grp, sg, pl, translation, ru, picture) VALUES ($1, $2, $3, $4, $5, $6, $7)",
            &[&id, &group, &sg, &pl, &translation, &ru, &picture],
        )
        .await?;
    }
    for (index, theme) in vocabulary.themes.iter().enumerate() {
        let theme_id = index as i32 + 1;
        tx.execute(
            "INSERT INTO b1_themes (id, theme, ru, translation) VALUES ($1, $2, $3, $4)",
            &[&theme_id, &theme.theme, &theme.ru, &theme.en],
        )
        .await?;
        for word in &theme.words {
            tx.execute(
                "INSERT INTO b1_words (theme_id, word, translation, ru) VALUES ($1, $2, $3, $4)",
                &[&theme_id, &word.word, &word.en, &word.ru],
            )
            .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

fn db_error(error: impl std::fmt::Display) -> actix_web::Error {
    actix_web::error::ErrorInternalServerError(error.to_string())
}

#[get("/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().body("Backend is healthy!")
}

#[get("/exercises")]
async fn get_exercises() -> impl Responder {
    HttpResponse::Ok().json(words(EXERCISES))
}

#[get("/colors")]
async fn get_colors() -> impl Responder {
    let colors: Vec<Word> = COLORS
        .iter()
        .map(|&(id, word, en, ru, swatch)| Word {
            id,
            word: word.into(),
            translation: en.into(),
            ru: ru.into(),
            difficulty: "Beginner".into(),
            picture: Some(swatch.into()),
        })
        .collect();
    HttpResponse::Ok().json(colors)
}

#[get("/verbs")]
async fn get_verbs() -> impl Responder {
    let verbs: Vec<Verb> = VERBS
        .iter()
        .map(|&(id, ma, da, n, en, ru, highlight, picture)| Verb {
            id,
            ma: ma.into(),
            da: da.into(),
            n: n.into(),
            en: en.into(),
            ru: ru.into(),
            highlight: highlight.into(),
            picture: picture.map(String::from),
        })
        .collect();
    HttpResponse::Ok().json(verbs)
}

#[get("/gradation")]
async fn get_gradation() -> impl Responder {
    let pairs: Vec<Gradation> = GRADATION
        .iter()
        .map(|&(id, group, sg, pl, en, ru, picture)| Gradation {
            id,
            group: group.into(),
            sg: sg.into(),
            pl: pl.into(),
            en: en.into(),
            ru: ru.into(),
            picture: picture.map(String::from),
        })
        .collect();
    HttpResponse::Ok().json(pairs)
}

#[get("/vocabulary")]
async fn get_vocabulary() -> impl Responder {
    HttpResponse::Ok().content_type("application/json").body(B1_VOCABULARY_JSON)
}

#[get("/progress")]
async fn list_progress(pool: web::Data<Pool>) -> Result<HttpResponse, actix_web::Error> {
    let client = pool.get().await.map_err(db_error)?;
    let sql = format!("SELECT {PROGRESS_COLUMNS} FROM word_progress ORDER BY last_answered_at DESC");
    let rows = client.query(sql.as_str(), &[]).await.map_err(db_error)?;
    Ok(HttpResponse::Ok().json(rows.iter().map(progress_row).collect::<Vec<_>>()))
}

#[post("/progress")]
async fn record_answer(pool: web::Data<Pool>, answer: web::Json<Answer>) -> Result<HttpResponse, actix_web::Error> {
    let word = answer.word.trim().to_lowercase();
    if word.is_empty() {
        return Ok(HttpResponse::BadRequest().body("word is empty"));
    }
    let mut client = pool.get().await.map_err(db_error)?;
    let transaction = client.transaction().await.map_err(db_error)?;
    let sql = format!("{UPSERT_ANSWER} RETURNING {PROGRESS_COLUMNS}");
    let row = transaction
        .query_one(sql.as_str(), &[&word, &(answer.correct as i32)])
        .await
        .map_err(db_error)?;
    transaction
        .execute(INSERT_ANSWER, &[&word, &answer.answer.trim(), &answer.correct])
        .await
        .map_err(db_error)?;
    transaction.commit().await.map_err(db_error)?;
    Ok(HttpResponse::Ok().json(progress_row(&row)))
}

#[get("/answers")]
async fn list_answers(pool: web::Data<Pool>, query: web::Query<AnswersQuery>) -> Result<HttpResponse, actix_web::Error> {
    let word = query.word.as_ref().map(|word| word.trim().to_lowercase());
    let limit = query.limit.unwrap_or(200).clamp(1, 2000);
    let client = pool.get().await.map_err(db_error)?;
    let rows = client.query(SELECT_ANSWERS, &[&word, &limit]).await.map_err(db_error)?;
    let answers: Vec<AnswerRow> = rows
        .iter()
        .map(|row| AnswerRow {
            word: row.get("word"),
            answer: row.get("answer"),
            correct: row.get("correct"),
            answered_at: row.get("answered_at"),
        })
        .collect();
    Ok(HttpResponse::Ok().json(answers))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = pool_from_env().map_err(std::io::Error::other)?;
    init_schema(&pool).await.map_err(std::io::Error::other)?;
    // `eesti-trainer-backend seed` копирует словарь в базу и завершается, сервер не запускается.
    if std::env::args().nth(1).as_deref() == Some("seed") {
        return seed_dictionary(&pool).await.map_err(std::io::Error::other);
    }
    let pool = web::Data::new(pool);
    HttpServer::new(move || {
        App::new()
            .app_data(pool.clone())
            .service(health_check)
            .service(get_exercises)
            .service(get_colors)
            .service(get_verbs)
            .service(get_gradation)
            .service(get_vocabulary)
            .service(list_progress)
            .service(record_answer)
            .service(list_answers)
    })
    .bind(std::env::var("EESTI_BIND").unwrap_or_else(|_| "127.0.0.1:8000".to_string()))?
    .run()
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[actix_web::test]
    async fn exercises_cover_every_estonian_word_from_dialogue() {
        let app = actix_web::test::init_service(App::new().service(get_exercises)).await;
        let request = actix_web::test::TestRequest::get().uri("/exercises").to_request();
        let rows: Vec<serde_json::Value> = actix_web::test::call_and_read_body_json(&app, request).await;
        let vocabulary: HashSet<String> = rows.iter()
            .map(|row| row["word"].as_str().unwrap().to_lowercase())
            .collect();
        let ids: HashSet<u64> = rows.iter().map(|row| row["id"].as_u64().unwrap()).collect();
        assert_eq!(vocabulary.len(), rows.len(), "В словаре не должно быть дублей");
        assert_eq!(ids.len(), rows.len(), "Идентификаторы слов должны быть уникальными");

        let source = include_str!("../../../content/dialogues/2026-10-29-visiting-friends.et.txt");
        let missing: HashSet<String> = source
            .split(|character: char| !character.is_alphabetic() && character != '-')
            .map(|word| word.trim_matches('-').to_lowercase())
            // Английское offer — перевод строки pakkuma/pakkuda/pakun, не эстонское слово.
            .filter(|word| !word.is_empty() && word != "offer" && !vocabulary.contains(word))
            .collect();
        assert!(missing.is_empty(), "Не добавлены слова: {missing:?}");
        assert!(rows.iter().all(|row| {
            !row["translation"].as_str().unwrap_or("").is_empty()
                && !row["ru"].as_str().unwrap_or("").is_empty()
        }), "Каждому слову нужны английский и русский переводы");
    }

    #[actix_web::test]
    async fn verbs_include_pakkuma_with_all_three_forms() {
        let app = actix_web::test::init_service(App::new().service(get_verbs)).await;
        let request = actix_web::test::TestRequest::get().uri("/verbs").to_request();
        let rows: Vec<serde_json::Value> = actix_web::test::call_and_read_body_json(&app, request).await;
        let verb = rows.iter().find(|row| row["ma"] == "pakkuma").expect("Нужен глагол pakkuma");
        assert_eq!(verb["da"], "pakkuda");
        assert_eq!(verb["n"], "pakun");
        assert_eq!(verb["ru"], "предлагать");
    }
}
