use actix_web::dev::Server;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use deadpool_postgres::{Manager, Pool};
use eesti_trainer_core::schema::CREATE_DICTIONARY;
use eesti_trainer_core::{CefrLevel, FormColor, FORMS, N_ONLY, PLAIN};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tokio_postgres::NoTls;

mod dictionary_pdf;

const MAX_WORD_CHARS: usize = 120;
const MAX_ANSWER_CHARS: usize = 256;
const PROGRESS_RATE_WINDOW: Duration = Duration::from_secs(60);
const PROGRESS_RATE_MAX_REQUESTS: usize = 120;
const PROGRESS_RATE_MAX_KEYS: usize = 4096;

/// Ключ ограничения частоты запросов к `/progress`: IPv4, `/64`-префикс IPv6 или неизвестный источник.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ClientRateKey {
    IpV4(Ipv4Addr),
    IpV6Prefix(Ipv6Addr),
    Unknown,
}

impl ClientRateKey {
    fn from_ip(ip: IpAddr) -> Self {
        match ip {
            IpAddr::V4(v4) => Self::IpV4(v4),
            IpAddr::V6(v6) => {
                let seg = v6.segments();
                Self::IpV6Prefix(Ipv6Addr::new(seg[0], seg[1], seg[2], seg[3], 0, 0, 0, 0))
            }
        }
    }
}

impl std::fmt::Display for ClientRateKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IpV4(v4) => write!(f, "{v4}"),
            Self::IpV6Prefix(v6) => write!(f, "{v6}"),
            Self::Unknown => f.write_str("unknown"),
        }
    }
}

static PROGRESS_LIMITER: LazyLock<Mutex<HashMap<ClientRateKey, VecDeque<Instant>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn client_rate_key(req: &actix_web::HttpRequest) -> ClientRateKey {
    let peer_ip = req.peer_addr().map(|addr| addr.ip());
    // Доверяем прокси-заголовкам только от локального reverse proxy (или в тестах без peer_addr).
    let trust_proxy = peer_ip.is_none_or(|ip| ip.is_loopback());
    if trust_proxy {
        let headers = req.headers();
        if let Some(ip) = headers
            .get("x-real-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.trim().parse::<IpAddr>().ok())
        {
            return ClientRateKey::from_ip(ip);
        }
        if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            if let Some(ip) = xff
                .rsplit(',')
                .filter_map(|part| part.trim().parse::<IpAddr>().ok())
                .next()
            {
                return ClientRateKey::from_ip(ip);
            }
        }
    }
    peer_ip
        .map(ClientRateKey::from_ip)
        .unwrap_or(ClientRateKey::Unknown)
}

fn allow_progress_request(key: ClientRateKey) -> bool {
    allow_progress_request_at(
        &PROGRESS_LIMITER,
        key,
        Instant::now(),
        PROGRESS_RATE_MAX_REQUESTS,
    )
}

fn allow_progress_request_at(
    limiter: &Mutex<HashMap<ClientRateKey, VecDeque<Instant>>>,
    key: ClientRateKey,
    now: Instant,
    limit: usize,
) -> bool {
    let mut map = limiter.lock().unwrap_or_else(|poison| poison.into_inner());
    let cutoff = now.checked_sub(PROGRESS_RATE_WINDOW).unwrap_or(now);
    if map.len() >= PROGRESS_RATE_MAX_KEYS && !map.contains_key(&key) {
        map.retain(|_, times| {
            while times.front().is_some_and(|&t| t < cutoff) {
                times.pop_front();
            }
            !times.is_empty()
        });
        if map.len() >= PROGRESS_RATE_MAX_KEYS {
            return false;
        }
    }
    let times = map.entry(key).or_default();
    while times.front().is_some_and(|&t| t < cutoff) {
        times.pop_front();
    }
    if times.len() >= limit {
        return false;
    }
    times.push_back(now);
    true
}

/// Идентификатор слова или цвета в API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
struct WordId(u32);

impl WordId {
    const fn from_db(id: i32) -> Self {
        Self(id as u32)
    }
}

/// Идентификатор глагола.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
struct VerbId(u32);

impl VerbId {
    const fn from_db(id: i32) -> Self {
        Self(id as u32)
    }

    const fn as_i32(self) -> i32 {
        self.0 as i32
    }
}

/// Идентификатор пары чередования ступеней.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(transparent)]
struct GradationId(u32);

impl GradationId {
    const fn from_db(id: i32) -> Self {
        Self(id as u32)
    }
}

/// Идентификатор темы словаря B1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct ThemeId(i32);

/// Перевод на турецкий язык; в JSON сериализуется прозрачно как строка.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
struct TurkishWord(String);

impl TurkishWord {
    fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Serialize)]
struct Word {
    id: WordId,
    word: String,
    translation: String,
    ru: String,
    tr: TurkishWord,
    difficulty: String,
    picture: Option<String>,
}

// (id, слово, английский, русский, уровень)
type WordRow = (u32, &'static str, &'static str, &'static str, &'static str);

const EXERCISES: &[WordRow] = &[
    (1, "Tere", "Hello", "Привет", "Beginner"),
    (2, "Aitäh", "Thank you", "Спасибо", "Beginner"),
    (3, "Palun", "Please", "Пожалуйста", "Beginner"),
    (
        4,
        "ma läksin",
        "I went (minema)",
        "я пошёл (minema)",
        "Elementary",
    ),
    (5, "ma sõin", "I ate (sööma)", "я ел (sööma)", "Elementary"),
    (
        6,
        "ma ostsin",
        "I bought (ostma)",
        "я купил (ostma)",
        "Elementary",
    ),
    (
        7,
        "ma nägin",
        "I saw (nägema)",
        "я видел (nägema)",
        "Elementary",
    ),
    (
        8,
        "sa rääkisid",
        "you spoke (rääkima)",
        "ты говорил (rääkima)",
        "Elementary",
    ),
    (
        9,
        "ta luges",
        "he/she read (lugema)",
        "он/она читал(а) (lugema)",
        "Elementary",
    ),
    (
        10,
        "ta tuli",
        "he/she came (tulema)",
        "он/она пришёл (-ла) (tulema)",
        "Elementary",
    ),
    (
        11,
        "ta oli",
        "he/she was (olema)",
        "он/она был(а) (olema)",
        "Elementary",
    ),
    (
        12,
        "me tegime",
        "we did (tegema)",
        "мы делали (tegema)",
        "Elementary",
    ),
    (
        13,
        "me jõime",
        "we drank (jooma)",
        "мы пили (jooma)",
        "Elementary",
    ),
    (
        14,
        "me olime",
        "we were (olema)",
        "мы были (olema)",
        "Elementary",
    ),
    (
        15,
        "nad elasid",
        "they lived (elama)",
        "они жили (elama)",
        "Elementary",
    ),
    (16, "minu", "my", "мой", "Beginner"),
    (17, "nimi", "name", "имя", "Beginner"),
    (18, "ja", "and", "и", "Beginner"),
    (19, "ma", "I", "я", "Beginner"),
    (20, "elan", "I live (elama)", "я живу (elama)", "Beginner"),
    (
        21,
        "räägin",
        "I talk (rääkima)",
        "я говорю (rääkima)",
        "Beginner",
    ),
    (22, "teile", "to you (polite or plural)", "вам", "Beginner"),
    (23, "oma", "own", "свой", "Beginner"),
    (
        24,
        "perest",
        "about family (pere)",
        "о семье (pere)",
        "Beginner",
    ),
    (25, "mul on", "I have", "у меня есть", "Beginner"),
    (26, "on", "is", "есть (является)", "Beginner"),
    (27, "ema", "mother", "мама", "Beginner"),
    (28, "isa", "father", "папа", "Beginner"),
    (29, "üks", "one", "один", "Beginner"),
    (30, "õde", "sister", "сестра", "Beginner"),
    (
        31,
        "töötab",
        "works (töötama)",
        "работает (töötama)",
        "Beginner",
    ),
    (
        32,
        "gümnaasiumis",
        "at the gymnasium (high school)",
        "в гимназии",
        "Beginner",
    ),
    (33, "inglise", "English", "английский", "Beginner"),
    (
        34,
        "keele",
        "language (keel, genitive)",
        "языка (keel, род. п.)",
        "Beginner",
    ),
    (35, "õpetaja", "teacher", "учитель", "Beginner"),
    (36, "tema", "his / her", "его / её", "Beginner"),
    (
        37,
        "lossis",
        "in the castle (loss)",
        "в замке (loss)",
        "Beginner",
    ),
    (38, "seal", "there", "там", "Beginner"),
    (
        39,
        "asub",
        "is located (asuma)",
        "находится (asuma)",
        "Beginner",
    ),
    (40, "muuseum", "museum", "музей", "Beginner"),
    (41, "mu", "my (informal)", "мой (разг.)", "Beginner"),
    (
        42,
        "töötanud",
        "worked (töötama)",
        "работал (töötama)",
        "Beginner",
    ),
    (43, "juba", "already", "уже", "Beginner"),
    (44, "aastat", "years (aasta)", "лет (aasta)", "Beginner"),
    (45, "nii et", "so", "так что", "Beginner"),
    (46, "ta", "he / she", "он / она", "Beginner"),
    (47, "ise", "himself / herself", "сам / сама", "Beginner"),
    (48, "ka", "also", "тоже", "Beginner"),
    (49, "nagu", "like", "как", "Beginner"),
    (
        50,
        "muuseumieksponaat",
        "museum exhibit",
        "музейный экспонат",
        "Beginner",
    ),
    (
        51,
        "õe",
        "sister's (õde)",
        "сестры (õde, род. п.)",
        "Beginner",
    ),
    (
        52,
        "õppinud",
        "studied (õppima)",
        "учился (õppima)",
        "Beginner",
    ),
    (53, "psühholoogiat", "psychology", "психологию", "Beginner"),
    (54, "aga", "but", "но", "Beginner"),
    (55, "praegu", "now", "сейчас", "Beginner"),
    (
        56,
        "joogaõpetaja",
        "yoga teacher",
        "учитель йоги",
        "Beginner",
    ),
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
    (
        68,
        "jalgrattad",
        "bicycles (jalgratas)",
        "велосипеды (jalgratas)",
        "Beginner",
    ),
    // Слова и выражения из диалогов о знакомстве, гостях и угощении.
    (69, "nojah", "well, yes", "ну да", "Beginner"),
    (
        70,
        "eks",
        "surely; isn't it? (particle)",
        "ведь; не так ли? (частица)",
        "Beginner",
    ),
    (
        71,
        "ole",
        "be (form used in ei ole and eks ta ole)",
        "быть, есть (форма в ei ole и eks ta ole)",
        "Beginner",
    ),
    (
        72,
        "kuule",
        "listen!; hear (after ei)",
        "слушай!; слышать (после ei)",
        "Beginner",
    ),
    (
        73,
        "tunnen",
        "I know; I recognise",
        "я знаю; я узнаю",
        "Beginner",
    ),
    (74, "sind", "you (object)", "тебя", "Beginner"),
    (
        75,
        "sa",
        "you (singular, short form)",
        "ты (краткая форма)",
        "Beginner",
    ),
    (76, "töötad", "you work", "ты работаешь", "Beginner"),
    (
        77,
        "selles",
        "in this; in that",
        "в этом; в том",
        "Beginner",
    ),
    (
        78,
        "kõrges",
        "in a tall, high (building)",
        "в высоком (доме)",
        "Beginner",
    ),
    (
        79,
        "hallis",
        "in a grey (building)",
        "в сером (доме)",
        "Beginner",
    ),
    (
        80,
        "majas",
        "in a house; in a building",
        "в доме; в здании",
        "Beginner",
    ),
    (
        81,
        "mina",
        "I (full, emphatic form)",
        "я (полная, ударная форма)",
        "Beginner",
    ),
    (
        82,
        "küll",
        "indeed; certainly (emphasis)",
        "уж; действительно (усилительная частица)",
        "Beginner",
    ),
    (
        83,
        "ei",
        "not (verb negator)",
        "не (отрицание глагола)",
        "Beginner",
    ),
    (
        84,
        "tunne",
        "know (a person); feel (after ei, from tundma)",
        "знать (кого-то); чувствовать (после ei, от tundma)",
        "Beginner",
    ),
    (
        85,
        "tööta",
        "work (after ei)",
        "работать (после ei)",
        "Beginner",
    ),
    (
        86,
        "puhkusel",
        "on holiday; on leave",
        "в отпуске",
        "Beginner",
    ),
    (
        87,
        "saame",
        "we get; we become",
        "мы получаем; мы становимся",
        "Beginner",
    ),
    (
        88,
        "siis",
        "then; in that case",
        "тогда; в таком случае",
        "Beginner",
    ),
    (
        89,
        "tuttavaks",
        "acquainted (in saame tuttavaks)",
        "знакомыми (в saame tuttavaks)",
        "Beginner",
    ),
    (
        90,
        "Mart",
        "Mart (male given name)",
        "Март (мужское имя)",
        "Beginner",
    ),
    (91, "oo", "oh!", "о!", "Beginner"),
    (92, "keda", "whom; who (object)", "кого", "Beginner"),
    (93, "näen", "I see", "я вижу", "Beginner"),
    (
        94,
        "kas",
        "whether; yes/no question particle",
        "ли; вопросительная частица",
        "Beginner",
    ),
    (95, "see", "this; that", "это; этот; тот", "Beginner"),
    (96, "oled", "you are", "ты есть; ты являешься", "Beginner"),
    (
        97,
        "sina",
        "you (singular, full form)",
        "ты (полная форма)",
        "Beginner",
    ),
    (98, "tea", "know (after ei)", "знать (после ei)", "Beginner"),
    (99, "me", "we", "мы", "Beginner"),
    (100, "oleme", "we are", "мы есть; мы являемся", "Beginner"),
    (
        101,
        "tuttavad",
        "acquainted; familiar (plural)",
        "знакомые; знакомы",
        "Beginner",
    ),
    (102, "oi", "oh!; oops!", "ой!", "Beginner"),
    (
        103,
        "vabandust",
        "sorry; excuse me",
        "извините; прошу прощения",
        "Beginner",
    ),
    (104, "nüüd", "now", "теперь; сейчас", "Beginner"),
    (105, "et", "that (conjunction)", "что (союз)", "Beginner"),
    (
        106,
        "pole",
        "am/is/are not (ei ole)",
        "не является; нет (сокращённое ei ole)",
        "Beginner",
    ),
    (
        107,
        "tõesti",
        "really; indeed",
        "действительно; правда",
        "Beginner",
    ),
    (108, "tule", "come!", "приходи!", "Beginner"),
    (109, "mulle", "to me", "мне", "Beginner"),
    (110, "külla", "for a visit", "в гости", "Beginner"),
    (111, "mis", "what", "что", "Beginner"),
    (
        112,
        "räägid",
        "you speak; you are saying",
        "ты говоришь",
        "Beginner",
    ),
    (
        113,
        "ikka",
        "still; nevertheless",
        "всё ещё; по-прежнему; всё равно",
        "Beginner",
    ),
    (
        114,
        "sul",
        "you (in sul on: you have)",
        "у тебя (краткая форма sinul)",
        "Beginner",
    ),
    (115, "vana", "old", "старый", "Beginner"),
    (116, "telefon", "telephone; phone", "телефон", "Beginner"),
    (
        117,
        "mul",
        "I (in mul on: I have)",
        "у меня (краткая форма minul)",
        "Beginner",
    ),
    (
        118,
        "tutt-uus",
        "brand-new (source spelling; standard: tuttuus)",
        "совершенно новый (в тексте с дефисом; нормативно: tuttuus)",
        "Beginner",
    ),
    (119, "sinu", "your; yours", "твой; твоего", "Beginner"),
    (120, "kõrvad", "ears", "уши", "Beginner"),
    (
        121,
        "vist",
        "probably; apparently",
        "наверное; видимо",
        "Beginner",
    ),
    (122, "vanad", "old (plural)", "старые", "Beginner"),
    (123, "pakun", "I offer", "я предлагаю", "Beginner"),
    (124, "sulle", "to you (singular)", "тебе", "Beginner"),
    (
        125,
        "natuke",
        "a little; a bit",
        "немного; чуть-чуть",
        "Beginner",
    ),
    (
        126,
        "kooki",
        "some cake (partitive of kook)",
        "торта; пирога (часть; форма kook)",
        "Beginner",
    ),
    (
        127,
        "kui",
        "how (in kui palju); when; if",
        "как (в kui palju); когда; если",
        "Beginner",
    ),
    (128, "palju", "much; many; a lot", "много", "Beginner"),
    (
        129,
        "noh",
        "well (interjection)",
        "ну (междометие)",
        "Beginner",
    ),
    (
        130,
        "mitte",
        "not (before non-verbs: mitte kunagi, mitte mina)",
        "не (не при глаголе: mitte kunagi, mitte mina)",
        "Beginner",
    ),
    (131, "liiga", "too; excessively", "слишком", "Beginner"),
    (132, "vähe", "little; few; not much", "мало", "Beginner"),
    (
        133,
        "ära",
        "do not (prohibitive particle)",
        "не (запрет)",
        "Beginner",
    ),
    (134, "parem", "better", "лучше", "Beginner"),
    (
        135,
        "paku",
        "offer!; in ära paku: do not offer",
        "предлагай!; в ära paku: не предлагай",
        "Beginner",
    ),
    (136, "suur", "big; large; great", "большой", "Beginner"),
    (
        137,
        "koogisõber",
        "cake lover; fan of cake",
        "любитель торта; любитель пирогов",
        "Beginner",
    ),
    (
        138,
        "pakkuma",
        "to offer (MA form)",
        "предлагать (форма MA)",
        "Beginner",
    ),
    (
        139,
        "pakkuda",
        "to offer (DA form)",
        "предлагать (форма DA)",
        "Beginner",
    ),
    (140, "tahad", "you want", "ты хочешь", "Beginner"),
    (
        141,
        "eks ta ole",
        "that's how it is; indeed",
        "так оно и есть; ну да",
        "Elementary",
    ),
    (
        142,
        "saame tuttavaks",
        "let's get acquainted",
        "давай(те) познакомимся",
        "Elementary",
    ),
    (
        143,
        "ei tunne",
        "do not know; do not recognise",
        "не знаю; не узнаю",
        "Elementary",
    ),
    (144, "ei tööta", "do not work", "не работаю", "Elementary"),
    (
        145,
        "olen puhkusel",
        "I am on holiday; I am on leave",
        "я в отпуске",
        "Elementary",
    ),
    (146, "ei tea", "do not know", "не знаю", "Elementary"),
    (
        147,
        "tule külla",
        "come and visit",
        "приходи в гости",
        "Elementary",
    ),
    (
        148,
        "tule mulle külla",
        "come and visit me",
        "приходи ко мне в гости",
        "Elementary",
    ),
    (149, "ei kuule", "cannot hear", "не слышу", "Elementary"),
    (
        150,
        "kui palju",
        "how much; how many",
        "сколько",
        "Elementary",
    ),
    (
        151,
        "liiga palju",
        "too much; too many",
        "слишком много",
        "Elementary",
    ),
    (
        152,
        "liiga vähe",
        "too little; too few",
        "слишком мало",
        "Elementary",
    ),
    (
        153,
        "ära paku",
        "do not offer",
        "не предлагай",
        "Elementary",
    ),
    (
        154,
        "ära parem paku",
        "you'd better not offer",
        "лучше не предлагай",
        "Elementary",
    ),
    // Слова из одних гласных: родительный падеж и au.
    (
        155,
        "äia",
        "father-in-law's (äi)",
        "тестя / свёкра (äi, род. п.)",
        "Beginner",
    ),
    (
        156,
        "oa",
        "bean (uba, genitive)",
        "боба / фасоли (uba, род. п.)",
        "Beginner",
    ),
    (
        157,
        "aia",
        "garden's (aed)",
        "сада (aed, род. п.)",
        "Beginner",
    ),
    (
        158,
        "õie",
        "flower's (õis)",
        "цветка (õis, род. п.)",
        "Beginner",
    ),
    (159, "au", "honour", "честь", "Beginner"),
    (
        160,
        "aita",
        "help! (imperative of aitama)",
        "помоги! (aitama)",
        "Elementary",
    ),
    (
        161,
        "aitad",
        "you help (aitama)",
        "ты помогаешь (aitama)",
        "Elementary",
    ),
    (
        162,
        "aitan",
        "I help (aitama)",
        "я помогаю (aitama)",
        "Elementary",
    ),
    (163, "jälle", "again", "снова, опять", "Beginner"),
    (
        164,
        "kassa",
        "cash desk, cashier",
        "касса, кассир",
        "Beginner",
    ),
    (165, "selline", "such, like this", "такой", "Beginner"),
    (166, "Ain", "Ain (given name)", "Аин (имя)", "Beginner"),
    (167, "arvuti", "computer", "компьютер", "Beginner"),
    (
        168,
        "arvutimängu",
        "computer game (arvutimäng, partitive)",
        "компьютерную игру (arvutimäng, партитив)",
        "Elementary",
    ),
    (169, "eesti", "Estonian", "эстонский", "Beginner"),
    (
        170,
        "jooksen",
        "I run (jooksma)",
        "я бегаю (jooksma)",
        "Elementary",
    ),
    (171, "kellele", "to whom (kes)", "кому (kes)", "Beginner"),
    (
        172,
        "klassikaaslastelt",
        "from classmates (klassikaaslane, ablative plural)",
        "от одноклассников (klassikaaslane, аблатив мн. ч.)",
        "Elementary",
    ),
    (
        173,
        "klassis",
        "in class (klass, inessive)",
        "в классе (klass, инессив)",
        "Elementary",
    ),
    (
        174,
        "kunagi",
        "ever, once (ma ei ole kunagi = I have never)",
        "когда-либо (ma ei ole kunagi = я никогда не)",
        "Beginner",
    ),
    (
        175,
        "küsisin",
        "I asked (küsima)",
        "я спросил(а) (küsima)",
        "Elementary",
    ),
    (
        176,
        "lumes",
        "in snow (lumi, inessive)",
        "в снегу (lumi, инессив)",
        "Elementary",
    ),
    (
        177,
        "meeldib",
        "likes, is pleasing (meeldima)",
        "нравится (meeldima)",
        "Elementary",
    ),
    (
        178,
        "Minecraft",
        "Minecraft (video game)",
        "Minecraft (компьютерная игра)",
        "Beginner",
    ),
    (
        179,
        "mängida",
        "to play (mängima)",
        "играть (mängima)",
        "Elementary",
    ),
    (
        180,
        "müüsid",
        "you sold (müüma)",
        "ты продал(а) (müüma)",
        "Elementary",
    ),
    (181, "nad", "they", "они", "Beginner"),
    (
        182,
        "naisele",
        "to a woman (naine, allative)",
        "женщине (naine, аллатив)",
        "Elementary",
    ),
    (183, "online", "online", "онлайн", "Beginner"),
    (
        184,
        "proovinud",
        "tried (proovima, -nud form)",
        "пробовал(а) (proovima)",
        "Elementary",
    ),
    (
        185,
        "tahavad",
        "they want (tahtma)",
        "они хотят (tahtma)",
        "Elementary",
    ),
    (
        186,
        "talvel",
        "in winter (talv, adessive)",
        "зимой (talv, адессив)",
        "Elementary",
    ),
    (
        187,
        "tanavad",
        "they want (source typo for tahavad; tänav = street)",
        "они хотят (опечатка в источнике от tahavad)",
        "Elementary",
    ),
    (
        188,
        "Tarmo",
        "Tarmo (male given name)",
        "Тармо (мужское имя)",
        "Beginner",
    ),
    (
        189,
        "umbes",
        "about, approximately",
        "около, примерно",
        "Beginner",
    ),
    (
        190,
        "unistan",
        "I dream (unistama)",
        "я мечтаю (unistama)",
        "Elementary",
    ),
    (191, "või", "or", "или", "Beginner"),
    (
        192,
        "ühtegi",
        "any, not a single (partitive of ükski)",
        "никакой, ни одной (партитив ükski)",
        "Elementary",
    ),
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
    id: VerbId,
    ma: String,
    da: String,
    n: String,
    en: String,
    ru: String,
    tr: TurkishWord,
    // Выделение как на листе учителя: "forms" — даны все три формы, "n" — выделена только форма N, "" — без выделения.
    highlight: String,
    picture: Option<String>,
    // Цвет подсветки каждой формы: green, yellow, cyan, magenta или null — без подсветки.
    ma_color: Option<FormColor>,
    da_color: Option<FormColor>,
    n_color: Option<FormColor>,
    #[serde(serialize_with = "serialize_verb_level")]
    level: Option<CefrLevel>,
}

fn serialize_verb_level<S: serde::Serializer>(
    level: &Option<CefrLevel>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(level.map_or("", CefrLevel::as_str))
}

fn parse_verb_level(
    raw: &str,
) -> Result<Option<CefrLevel>, eesti_trainer_core::ParseCefrLevelError> {
    if raw.is_empty() {
        Ok(None)
    } else {
        raw.parse::<CefrLevel>().map(Some)
    }
}

fn parse_optional_color(
    raw: Option<String>,
) -> Result<Option<FormColor>, eesti_trainer_core::ParseFormColorError> {
    raw.map(|value| value.parse::<FormColor>()).transpose()
}

// (id, MA, DA, N, английский, русский, выделение, картинка)
type VerbRow = (
    u32,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
);

const VERBS: &[VerbRow] = &[
    (1, "olema", "olla", "olen", "to be", "быть", PLAIN, None),
    (
        2,
        "elama",
        "elada",
        "elan",
        "to live",
        "жить",
        FORMS,
        Some("🏠"),
    ),
    (
        3,
        "rääkima",
        "rääkida",
        "räägin",
        "to speak",
        "говорить",
        PLAIN,
        Some("🗣️"),
    ),
    (
        4,
        "ütlema",
        "öelda",
        "ütlen",
        "to say",
        "сказать",
        PLAIN,
        Some("💬"),
    ),
    (
        5,
        "sööma",
        "süüa",
        "söön",
        "to eat",
        "есть",
        PLAIN,
        Some("🍽️"),
    ),
    (
        6,
        "jooma",
        "juua",
        "joon",
        "to drink",
        "пить",
        PLAIN,
        Some("🥤"),
    ),
    (
        7,
        "kirjutama",
        "kirjutada",
        "kirjutan",
        "to write",
        "писать",
        FORMS,
        Some("✍️"),
    ),
    (
        8,
        "lugema",
        "lugeda",
        "loen",
        "to read",
        "читать",
        PLAIN,
        Some("📖"),
    ),
    (
        9,
        "töötama",
        "töötada",
        "töötan",
        "to work",
        "работать",
        FORMS,
        Some("💼"),
    ),
    (
        10,
        "mängima",
        "mängida",
        "mängin",
        "to play",
        "играть",
        FORMS,
        Some("🎲"),
    ),
    (
        11,
        "puhkama",
        "puhata",
        "puhkan",
        "to rest",
        "отдыхать",
        PLAIN,
        Some("🛋️"),
    ),
    (
        12,
        "minema",
        "minna",
        "lähen",
        "to go",
        "идти",
        PLAIN,
        Some("🚶"),
    ),
    (
        13,
        "tulema",
        "tulla",
        "tulen",
        "to come",
        "приходить",
        PLAIN,
        Some("🚪"),
    ),
    (
        14,
        "käima",
        "käia",
        "käin",
        "to go (regularly), to visit",
        "ходить",
        PLAIN,
        Some("👣"),
    ),
    (
        15,
        "ostma",
        "osta",
        "ostan",
        "to buy",
        "покупать",
        PLAIN,
        Some("🛒"),
    ),
    (
        16,
        "müüma",
        "müüa",
        "müün",
        "to sell",
        "продавать",
        PLAIN,
        Some("💰"),
    ),
    (
        17,
        "jooksma",
        "joosta",
        "jooksen",
        "to run",
        "бегать",
        PLAIN,
        Some("🏃"),
    ),
    (
        18,
        "nägema",
        "näha",
        "näen",
        "to see",
        "видеть",
        PLAIN,
        Some("👁️"),
    ),
    (
        19,
        "vaatama",
        "vaadata",
        "vaatan",
        "to watch, to look",
        "смотреть",
        FORMS,
        Some("👀"),
    ),
    (
        20,
        "mõtlema",
        "mõelda",
        "mõtlen",
        "to think",
        "думать",
        FORMS,
        Some("🤔"),
    ),
    (
        21,
        "istuma",
        "istuda",
        "istun",
        "to sit",
        "сидеть",
        N_ONLY,
        Some("🪑"),
    ),
    (
        22,
        "sõitma",
        "sõita",
        "sõidan",
        "to drive, to ride",
        "ехать",
        PLAIN,
        Some("🚗"),
    ),
    (
        23,
        "jalutama",
        "jalutada",
        "jalutan",
        "to walk, to stroll",
        "гулять",
        N_ONLY,
        Some("🌳"),
    ),
    (
        24,
        "magama",
        "magada",
        "magan",
        "to sleep",
        "спать",
        N_ONLY,
        Some("😴"),
    ),
    (
        25,
        "tantsima",
        "tantsida",
        "tantsin",
        "to dance",
        "танцевать",
        N_ONLY,
        Some("💃"),
    ),
    (
        26,
        "laulma",
        "laulda",
        "laulan",
        "to sing",
        "петь",
        PLAIN,
        Some("🎤"),
    ),
    (
        27,
        "aitama",
        "aidata",
        "aitan",
        "to help",
        "помогать",
        FORMS,
        Some("🤝"),
    ),
    (
        28,
        "otsima",
        "otsida",
        "otsin",
        "to look for, to search",
        "искать",
        N_ONLY,
        Some("🔍"),
    ),
    (
        29,
        "armastama",
        "armastada",
        "armastan",
        "to love",
        "любить",
        N_ONLY,
        Some("❤️"),
    ),
    (
        30,
        "koristama",
        "koristada",
        "koristan",
        "to clean, to tidy up",
        "убирать",
        N_ONLY,
        Some("🧹"),
    ),
    (
        31,
        "küsima",
        "küsida",
        "küsin",
        "to ask (a question)",
        "спрашивать",
        N_ONLY,
        Some("❓"),
    ),
    (
        32,
        "vastama",
        "vastata",
        "vastan",
        "to answer",
        "отвечать",
        PLAIN,
        Some("🗨️"),
    ),
    (
        33,
        "õpetama",
        "õpetada",
        "õpetan",
        "to teach",
        "учить (преподавать)",
        N_ONLY,
        Some("👩‍🏫"),
    ),
    (
        34,
        "õppima",
        "õppida",
        "õpin",
        "to learn, to study",
        "учиться, изучать",
        FORMS,
        Some("📚"),
    ),
    (
        35,
        "ootama",
        "oodata",
        "ootan",
        "to wait",
        "ждать",
        FORMS,
        Some("⏳"),
    ),
    (
        36,
        "kuulma",
        "kuulda",
        "kuulen",
        "to hear",
        "слышать",
        PLAIN,
        Some("👂"),
    ),
    (
        37,
        "kuulama",
        "kuulata",
        "kuulan",
        "to listen",
        "слушать",
        PLAIN,
        Some("🎧"),
    ),
    (
        38,
        "unustama",
        "unustada",
        "unustan",
        "to forget",
        "забывать",
        N_ONLY,
        Some("🤷"),
    ),
    (
        39,
        "unistama",
        "unistada",
        "unistan",
        "to dream (of), to daydream",
        "мечтать",
        N_ONLY,
        Some("💭"),
    ),
    (
        40,
        "ujuma",
        "ujuda",
        "ujun",
        "to swim",
        "плавать",
        N_ONLY,
        Some("🏊"),
    ),
    (
        41,
        "pildistama",
        "pildistada",
        "pildistan",
        "to take pictures",
        "фотографировать",
        N_ONLY,
        Some("📷"),
    ),
    (
        42,
        "kohtuma",
        "kohtuda",
        "kohtun",
        "to meet",
        "встречаться",
        N_ONLY,
        Some("👥"),
    ),
    (
        43,
        "jääma",
        "jääda",
        "jään",
        "to stay, to remain",
        "оставаться",
        PLAIN,
        Some("🧍"),
    ),
    (
        44,
        "jätma",
        "jätta",
        "jätan",
        "to leave (something)",
        "оставлять",
        PLAIN,
        None,
    ),
    (
        45,
        "viima",
        "viia",
        "viin",
        "to take (somewhere), to carry",
        "относить, отвозить",
        PLAIN,
        Some("🚚"),
    ),
    (
        46,
        "tooma",
        "tuua",
        "toon",
        "to bring",
        "приносить",
        PLAIN,
        Some("📥"),
    ),
    (
        47,
        "oskama",
        "osata",
        "oskan",
        "to know how, to be skilled at",
        "уметь",
        FORMS,
        Some("🎓"),
    ),
    (
        48,
        "tahtma",
        "tahta",
        "tahan",
        "to want",
        "хотеть",
        PLAIN,
        Some("🙋"),
    ),
    (
        49,
        "kinkima",
        "kinkida",
        "kingin",
        "to give as a present",
        "дарить",
        FORMS,
        Some("🎁"),
    ),
    (
        50,
        "tundma",
        "tunda",
        "tunnen",
        "to feel; to know (a person)",
        "чувствовать; знать (кого-то)",
        PLAIN,
        Some("💓"),
    ),
    (
        51,
        "ärkama",
        "ärgata",
        "ärkan",
        "to wake up",
        "просыпаться",
        FORMS,
        Some("⏰"),
    ),
    (
        52,
        "pakkuma",
        "pakkuda",
        "pakun",
        "to offer",
        "предлагать",
        FORMS,
        Some("🍰"),
    ),
    (
        53,
        "võtama",
        "võtta",
        "võtan",
        "to take",
        "брать",
        PLAIN,
        None,
    ),
    (
        54,
        "panema",
        "panna",
        "panen",
        "to put",
        "класть",
        PLAIN,
        None,
    ),
    (
        55,
        "andma",
        "anda",
        "annan",
        "to give",
        "давать",
        PLAIN,
        None,
    ),
    (
        56,
        "saama",
        "saada",
        "saan",
        "to get, to receive",
        "получать",
        N_ONLY,
        None,
    ),
    (
        57,
        "saatma",
        "saata",
        "saadan",
        "to send",
        "отправлять",
        PLAIN,
        None,
    ),
    (
        58,
        "naerma",
        "naerda",
        "naeran",
        "to laugh",
        "смеяться",
        PLAIN,
        None,
    ),
    (
        59,
        "nutma",
        "nutta",
        "nutan",
        "to cry",
        "плакать",
        PLAIN,
        None,
    ),
    (
        60,
        "maksma",
        "maksta",
        "maksan",
        "to pay",
        "платить",
        PLAIN,
        None,
    ),
    (
        61, "pesema", "pesta", "pesen", "to wash", "мыть", PLAIN, None,
    ),
    (
        62,
        "reisima",
        "reisida",
        "reisin",
        "to travel",
        "путешествовать",
        N_ONLY,
        None,
    ),
    (
        63,
        "tõlkima",
        "tõlkida",
        "tõlgin",
        "to translate",
        "переводить",
        FORMS,
        None,
    ),
    (
        64,
        "hilinema",
        "hilineda",
        "hilinen",
        "to be late",
        "опаздывать",
        N_ONLY,
        None,
    ),
    (
        65,
        "helistama",
        "helistada",
        "helistan",
        "to call (by phone)",
        "звонить",
        N_ONLY,
        None,
    ),
    (
        66,
        "tegema",
        "teha",
        "teen",
        "to do, to make",
        "делать",
        PLAIN,
        None,
    ),
    (
        67,
        "teadma",
        "teada",
        "tean",
        "to know (a fact)",
        "знать",
        PLAIN,
        None,
    ),
];

// Цвет подсветки каждой формы; при seed попадает в колонки ma_color, da_color, n_color таблицы verbs.
const FORM_COLORS: &[(&str, FormColor)] = &[
    ("elan", FormColor::Cyan),
    ("rääkima", FormColor::Green),
    ("rääkida", FormColor::Green),
    ("räägin", FormColor::Yellow),
    ("ütlema", FormColor::Green),
    ("öelda", FormColor::Yellow),
    ("ütlen", FormColor::Green),
    ("sööma", FormColor::Green),
    ("süüa", FormColor::Yellow),
    ("söön", FormColor::Green),
    ("jooma", FormColor::Green),
    ("juua", FormColor::Yellow),
    ("joon", FormColor::Green),
    ("kirjutan", FormColor::Cyan),
    ("lugema", FormColor::Green),
    ("lugeda", FormColor::Green),
    ("loen", FormColor::Yellow),
    ("töötan", FormColor::Cyan),
    ("mängin", FormColor::Cyan),
    ("puhkama", FormColor::Green),
    ("puhata", FormColor::Yellow),
    ("puhkan", FormColor::Green),
    ("minema", FormColor::Magenta),
    ("minna", FormColor::Magenta),
    ("lähen", FormColor::Magenta),
    ("vaatama", FormColor::Green),
    ("vaadata", FormColor::Yellow),
    ("vaatan", FormColor::Green),
    ("mõtlema", FormColor::Green),
    ("mõelda", FormColor::Yellow),
    ("mõtlen", FormColor::Green),
    ("istun", FormColor::Cyan),
    ("jalutan", FormColor::Cyan),
    ("magan", FormColor::Cyan),
    ("tantsin", FormColor::Cyan),
    ("aitama", FormColor::Green),
    ("aidata", FormColor::Yellow),
    ("aitan", FormColor::Green),
    ("otsin", FormColor::Cyan),
    ("armastan", FormColor::Cyan),
    ("koristan", FormColor::Cyan),
    ("küsin", FormColor::Cyan),
    ("saan", FormColor::Cyan),
    ("reisin", FormColor::Cyan),
    ("tõlkima", FormColor::Green),
    ("tõlkida", FormColor::Green),
    ("tõlgin", FormColor::Yellow),
    ("hilinen", FormColor::Cyan),
    ("helistan", FormColor::Cyan),
    ("õpetan", FormColor::Cyan),
    ("õppima", FormColor::Green),
    ("õppida", FormColor::Green),
    ("õpin", FormColor::Yellow),
    ("ootama", FormColor::Green),
    ("oodata", FormColor::Yellow),
    ("ootan", FormColor::Green),
    ("unustan", FormColor::Cyan),
    ("unistan", FormColor::Cyan),
    ("ujun", FormColor::Cyan),
    ("pildistan", FormColor::Cyan),
    ("kohtun", FormColor::Cyan),
    ("oskama", FormColor::Green),
    ("osata", FormColor::Yellow),
    ("oskan", FormColor::Green),
    ("kinkima", FormColor::Green),
    ("kinkida", FormColor::Green),
    ("kingin", FormColor::Yellow),
    ("ärkama", FormColor::Green),
    ("ärgata", FormColor::Green),
    ("ärkan", FormColor::Yellow),
    ("pakkuma", FormColor::Green),
    ("pakkuda", FormColor::Green),
    ("pakun", FormColor::Green),
];

#[derive(Serialize)]
struct Gradation {
    id: GradationId,
    group: String,
    sg: String,
    pl: String,
    en: String,
    ru: String,
    tr: TurkishWord,
    picture: Option<String>,
}

const GROUP_CONSONANT: &str = "T → D, K → G, P → B";
const GROUP_GEMINATE: &str = "PP → P, TT → T, KK → K";
const GROUP_LOSS: &str =
    "D, B or G drops, the vowel changes · Выпадает D, B или G, меняется гласный";

// Квадратные скобки отмечают часть слова, которая меняется при чередовании ступеней.
// (id, группа, единственное, множественное, английский, русский, картинка)
type GradationRow = (
    u32,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
);

const GRADATION: &[GradationRow] = &[
    (
        1,
        GROUP_CONSONANT,
        "TOR[T]",
        "TOR[D]ID",
        "cake",
        "торт",
        Some("🎂"),
    ),
    (
        2,
        GROUP_CONSONANT,
        "KUR[K]",
        "KUR[G]ID",
        "cucumber",
        "огурец",
        Some("🥒"),
    ),
    (
        3,
        GROUP_CONSONANT,
        "VAI[P]",
        "VAI[B]AD",
        "carpet",
        "ковёр",
        None,
    ),
    (
        4,
        GROUP_GEMINATE,
        "KA[PP]",
        "KA[P]ID",
        "cupboard",
        "шкаф",
        Some("🗄️"),
    ),
    (
        5,
        GROUP_GEMINATE,
        "PO[TT]",
        "PO[T]ID",
        "pot",
        "горшок",
        Some("🪴"),
    ),
    (
        6,
        GROUP_GEMINATE,
        "TE[KK]",
        "TE[K]ID",
        "blanket",
        "одеяло",
        Some("🛏️"),
    ),
    (
        7,
        GROUP_GEMINATE,
        "KU[KK]",
        "KU[K]ED",
        "rooster",
        "петух",
        Some("🐓"),
    ),
    (
        8,
        GROUP_LOSS,
        "[PIDU]",
        "[PEOD]",
        "party",
        "праздник",
        Some("🎉"),
    ),
    (
        9,
        GROUP_LOSS,
        "[TUBA]",
        "[TOAD]",
        "room",
        "комната",
        Some("🚪"),
    ),
    (
        10,
        GROUP_LOSS,
        "[NUGA]",
        "[NOAD]",
        "knife",
        "нож",
        Some("🔪"),
    ),
];

// Словарь B1 по темам: {"themes": [{"theme", "ru", "en", "words": [{"word", "en", "ru"}]}]}.
// Файл встроен в бинарник; турецкие переводы для засева берутся из общего каталога.
const B1_VOCABULARY_JSON: &str = include_str!("../data/b1_vocabulary.json");
const B1_VERBS_JSON: &str = include_str!("../data/b1_verbs.json");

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
    let url = std::env::var("EESTI_DATABASE_URL")
        .map_err(|_| "EESTI_DATABASE_URL is not set".to_string())?;
    pool_for(&url)
}

fn pool_for(url: &str) -> Result<Pool, String> {
    let config: tokio_postgres::Config = url
        .parse()
        .map_err(|error| format!("адрес базы: {error}"))?;
    Ok(Pool::builder(Manager::new(config, NoTls))
        .max_size(4)
        .build()
        .expect("фиксированный max_size(4) без runtime-таймаутов безошибочен"))
}

async fn init_schema(pool: &Pool) -> Result<(), String> {
    let client = pool.get().await.map_err(|error| error.to_string())?;
    client
        .batch_execute(CREATE_PROGRESS)
        .await
        .map_err(|error| error.to_string())?;
    client
        .batch_execute(CREATE_DICTIONARY)
        .await
        .map_err(|error| error.to_string())
}

// Формат файла data/b1_vocabulary.json; тот же формат отдаёт /vocabulary из таблиц b1_themes и b1_words.
#[derive(Serialize, Deserialize)]
struct B1Vocabulary {
    themes: Vec<B1Theme>,
}

#[derive(Serialize, Deserialize)]
struct B1Theme {
    theme: String,
    en: String,
    ru: String,
    #[serde(default)]
    tr: TurkishWord,
    words: Vec<B1Word>,
}

#[derive(Serialize, Deserialize)]
struct B1Word {
    word: String,
    en: String,
    ru: String,
    #[serde(default)]
    tr: TurkishWord,
}

#[derive(Deserialize)]
struct B1VerbsCatalog {
    levels: HashMap<String, CefrLevel>,
    verbs: Vec<B1VerbSeed>,
}

#[derive(Deserialize)]
struct B1VerbSeed {
    id: VerbId,
    ma: String,
    da: String,
    n: String,
    en: String,
    ru: String,
    level: CefrLevel,
}

#[derive(Deserialize)]
struct TurkishTranslation {
    word: String,
    en: String,
    ru: String,
    tr: TurkishWord,
}

/// Контекстный ключ турецкого перевода: одинаковое эстонское слово может переводиться по-разному.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct TranslationKey {
    word: String,
    en: String,
    ru: String,
}

type TurkishTranslations = HashMap<TranslationKey, TurkishWord>;

fn turkish_translations() -> Result<TurkishTranslations, serde_json::Error> {
    let entries: Vec<TurkishTranslation> =
        serde_json::from_str(include_str!("../data/turkish_translations.json"))?;
    Ok(entries
        .into_iter()
        .map(|entry| {
            (
                TranslationKey {
                    word: entry.word,
                    en: entry.en,
                    ru: entry.ru,
                },
                entry.tr,
            )
        })
        .collect())
}

fn turkish_translation<'a>(
    catalog: &'a TurkishTranslations,
    word: &str,
    en: &str,
    ru: &str,
) -> Result<&'a TurkishWord, std::io::Error> {
    catalog
        .get(&TranslationKey {
            word: word.into(),
            en: en.into(),
            ru: ru.into(),
        })
        .filter(|translation| !translation.as_str().trim().is_empty())
        .ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("нет турецкого перевода: {word} / {en} / {ru}"),
            )
        })
}

fn form_color(form: &str) -> Option<FormColor> {
    FORM_COLORS
        .iter()
        .find(|(word, _)| *word == form)
        .map(|(_, color)| *color)
}

// Копирует весь словарь в базу одной транзакцией. Таблицы очищаются и заполняются заново,
// поэтому повторный запуск даёт тот же результат. Таблицы прогресса не трогаются.
// Вставки словаря: по одной строке на запись, чтобы каждая ошибка базы возвращалась тем же вызовом.
const INSERT_EXERCISE: &str = "INSERT INTO exercises (id, word, translation, ru, difficulty, tr) VALUES ($1, $2, $3, $4, $5, $6)";
const INSERT_COLOR: &str =
    "INSERT INTO colors (id, word, translation, ru, swatch, tr) VALUES ($1, $2, $3, $4, $5, $6)";
const INSERT_VERB: &str = "INSERT INTO verbs (id, ma, da, n, translation, ru, highlight, picture, ma_color, da_color, n_color, tr, level) \
    VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)";
const INSERT_GRADATION: &str = "INSERT INTO gradation (id, grp, sg, pl, translation, ru, picture, tr) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)";
const INSERT_B1_THEME: &str =
    "INSERT INTO b1_themes (id, theme, ru, translation, tr) VALUES ($1, $2, $3, $4, $5)";
const INSERT_B1_WORD: &str =
    "INSERT INTO b1_words (theme_id, word, translation, ru, tr) VALUES ($1, $2, $3, $4, $5)";

// Копирует весь словарь в базу одной транзакцией. Таблицы очищаются и заполняются заново,
// поэтому повторный запуск даёт тот же результат. Таблицы прогресса не трогаются.
async fn seed_dictionary(pool: &Pool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let turkish = turkish_translations()?;
    let vocabulary: B1Vocabulary = serde_json::from_str(B1_VOCABULARY_JSON)?;
    let verb_catalog: B1VerbsCatalog = serde_json::from_str(B1_VERBS_JSON)?;
    let mut client = pool.get().await?;
    let tx = client.transaction().await?;
    tx.batch_execute(
        "TRUNCATE exercises, colors, verbs, gradation, b1_themes, b1_words RESTART IDENTITY",
    )
    .await?;
    for &(id, word, translation, ru, difficulty) in EXERCISES {
        let tr = turkish_translation(&turkish, word, translation, ru)?.as_str();
        tx.execute(
            INSERT_EXERCISE,
            &[&(id as i32), &word, &translation, &ru, &difficulty, &tr],
        )
        .await?;
    }
    for &(id, word, translation, ru, swatch) in COLORS {
        let tr = turkish_translation(&turkish, word, translation, ru)?.as_str();
        tx.execute(
            INSERT_COLOR,
            &[&(id as i32), &word, &translation, &ru, &swatch, &tr],
        )
        .await?;
    }
    for &(id, ma, da, n, translation, ru, highlight, picture) in VERBS {
        let tr = turkish_translation(&turkish, ma, translation, ru)?.as_str();
        let (ma_color, da_color, n_color) = (
            form_color(ma).map(FormColor::as_str),
            form_color(da).map(FormColor::as_str),
            form_color(n).map(FormColor::as_str),
        );
        let level = verb_catalog
            .levels
            .get(ma)
            .copied()
            .map(CefrLevel::as_str)
            .unwrap_or("");
        tx.execute(
            INSERT_VERB,
            &[
                &(id as i32),
                &ma,
                &da,
                &n,
                &translation,
                &ru,
                &highlight,
                &picture,
                &ma_color,
                &da_color,
                &n_color,
                &tr,
                &level,
            ],
        )
        .await?;
    }
    for verb in &verb_catalog.verbs {
        let tr = turkish_translation(&turkish, &verb.ma, &verb.en, &verb.ru)?.as_str();
        let empty = "";
        let none: Option<&str> = None;
        let level = verb.level.as_str();
        tx.execute(
            INSERT_VERB,
            &[
                &verb.id.as_i32(),
                &verb.ma,
                &verb.da,
                &verb.n,
                &verb.en,
                &verb.ru,
                &empty,
                &none,
                &none,
                &none,
                &none,
                &tr,
                &level,
            ],
        )
        .await?;
    }
    for &(id, group, sg, pl, translation, ru, picture) in GRADATION {
        let word = sg.replace(['[', ']'], "").to_lowercase();
        let tr = turkish_translation(&turkish, &word, translation, ru)?.as_str();
        tx.execute(
            INSERT_GRADATION,
            &[
                &(id as i32),
                &group,
                &sg,
                &pl,
                &translation,
                &ru,
                &picture,
                &tr,
            ],
        )
        .await?;
    }
    for (index, theme) in vocabulary.themes.iter().enumerate() {
        let theme_id = index as i32 + 1;
        let tr = turkish_translation(&turkish, &theme.theme, &theme.en, &theme.ru)?.as_str();
        tx.execute(
            INSERT_B1_THEME,
            &[&theme_id, &theme.theme, &theme.ru, &theme.en, &tr],
        )
        .await?;
        for word in &theme.words {
            let tr = turkish_translation(&turkish, &word.word, &word.en, &word.ru)?.as_str();
            tx.execute(
                INSERT_B1_WORD,
                &[&theme_id, &word.word, &word.en, &word.ru, &tr],
            )
            .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}

fn db_error(error: impl std::fmt::Display) -> actix_web::Error {
    eprintln!("Database error: {error}");
    actix_web::error::ErrorInternalServerError("Internal server error")
}

#[get("/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().body("Backend is healthy!")
}

// Словарь отдаётся из базы: исправления в таблицах сразу видны на сайте.
const SELECT_EXERCISES: &str =
    "SELECT id, word, translation, ru, tr, difficulty FROM exercises ORDER BY id";
const SELECT_COLORS: &str = "SELECT id, word, translation, ru, tr, swatch FROM colors ORDER BY id";
const SELECT_VERBS: &str = "SELECT id, ma, da, n, translation, ru, tr, highlight, picture, ma_color, da_color, n_color, level
    FROM verbs ORDER BY id";
const SELECT_GRADATION: &str =
    "SELECT id, grp, sg, pl, translation, ru, tr, picture FROM gradation ORDER BY id";
const SELECT_THEMES: &str = "SELECT id, theme, ru, translation, tr FROM b1_themes ORDER BY id";
const SELECT_THEME_WORDS: &str =
    "SELECT id, theme_id, word, translation, ru, tr FROM b1_words ORDER BY id";

#[get("/exercises")]
async fn get_exercises(pool: web::Data<Pool>) -> Result<HttpResponse, actix_web::Error> {
    let client = pool.get().await.map_err(db_error)?;
    let rows = client
        .query(SELECT_EXERCISES, &[])
        .await
        .map_err(db_error)?;
    let words: Vec<Word> = rows
        .iter()
        .map(|row| Word {
            id: WordId::from_db(row.get("id")),
            word: row.get("word"),
            translation: row.get("translation"),
            ru: row.get("ru"),
            tr: TurkishWord::new(row.get::<_, String>("tr")),
            difficulty: row.get("difficulty"),
            picture: None,
        })
        .collect();
    Ok(HttpResponse::Ok().json(words))
}

#[get("/colors")]
async fn get_colors(pool: web::Data<Pool>) -> Result<HttpResponse, actix_web::Error> {
    let client = pool.get().await.map_err(db_error)?;
    let rows = client.query(SELECT_COLORS, &[]).await.map_err(db_error)?;
    let colors: Vec<Word> = rows
        .iter()
        .map(|row| Word {
            id: WordId::from_db(row.get("id")),
            word: row.get("word"),
            translation: row.get("translation"),
            ru: row.get("ru"),
            tr: TurkishWord::new(row.get::<_, String>("tr")),
            difficulty: "Beginner".into(),
            picture: Some(row.get("swatch")),
        })
        .collect();
    Ok(HttpResponse::Ok().json(colors))
}

#[get("/verbs")]
async fn get_verbs(pool: web::Data<Pool>) -> Result<HttpResponse, actix_web::Error> {
    let client = pool.get().await.map_err(db_error)?;
    let rows = client.query(SELECT_VERBS, &[]).await.map_err(db_error)?;
    let verbs = rows
        .iter()
        .map(|row| {
            let raw_level: String = row.get("level");
            Ok(Verb {
                id: VerbId::from_db(row.get("id")),
                ma: row.get("ma"),
                da: row.get("da"),
                n: row.get("n"),
                en: row.get("translation"),
                ru: row.get("ru"),
                tr: TurkishWord::new(row.get::<_, String>("tr")),
                highlight: row.get("highlight"),
                picture: row.get("picture"),
                ma_color: parse_optional_color(row.get("ma_color")).map_err(db_error)?,
                da_color: parse_optional_color(row.get("da_color")).map_err(db_error)?,
                n_color: parse_optional_color(row.get("n_color")).map_err(db_error)?,
                level: parse_verb_level(&raw_level).map_err(db_error)?,
            })
        })
        .collect::<Result<Vec<Verb>, actix_web::Error>>()?;
    Ok(HttpResponse::Ok().json(verbs))
}

#[get("/gradation")]
async fn get_gradation(pool: web::Data<Pool>) -> Result<HttpResponse, actix_web::Error> {
    let client = pool.get().await.map_err(db_error)?;
    let rows = client
        .query(SELECT_GRADATION, &[])
        .await
        .map_err(db_error)?;
    let pairs: Vec<Gradation> = rows
        .iter()
        .map(|row| Gradation {
            id: GradationId::from_db(row.get("id")),
            group: row.get("grp"),
            sg: row.get("sg"),
            pl: row.get("pl"),
            en: row.get("translation"),
            ru: row.get("ru"),
            tr: TurkishWord::new(row.get::<_, String>("tr")),
            picture: row.get("picture"),
        })
        .collect();
    Ok(HttpResponse::Ok().json(pairs))
}

#[get("/vocabulary")]
async fn get_vocabulary(pool: web::Data<Pool>) -> Result<HttpResponse, actix_web::Error> {
    let client = pool.get().await.map_err(db_error)?;
    let theme_rows = client.query(SELECT_THEMES, &[]).await.map_err(db_error)?;
    let word_rows = client
        .query(SELECT_THEME_WORDS, &[])
        .await
        .map_err(db_error)?;
    let mut words_by_theme: HashMap<ThemeId, Vec<B1Word>> = HashMap::new();
    for row in &word_rows {
        let word = B1Word {
            word: row.get("word"),
            en: row.get("translation"),
            ru: row.get("ru"),
            tr: TurkishWord::new(row.get::<_, String>("tr")),
        };
        words_by_theme
            .entry(ThemeId(row.get("theme_id")))
            .or_default()
            .push(word);
    }
    let themes = theme_rows
        .iter()
        .map(|row| B1Theme {
            theme: row.get("theme"),
            ru: row.get("ru"),
            tr: TurkishWord::new(row.get::<_, String>("tr")),
            en: row.get("translation"),
            words: words_by_theme
                .remove(&ThemeId(row.get("id")))
                .unwrap_or_default(),
        })
        .collect();
    Ok(HttpResponse::Ok().json(B1Vocabulary { themes }))
}

struct NormalizedWord(String);
struct StudentAnswer(String);

enum ProgressInputError {
    EmptyWord,
    TooLong,
}

impl ProgressInputError {
    const fn message(self) -> &'static str {
        match self {
            Self::EmptyWord => "word is empty",
            Self::TooLong => "input too long",
        }
    }
}

struct ProgressSubmission {
    word: NormalizedWord,
    answer: StudentAnswer,
    correct: bool,
}

impl ProgressSubmission {
    fn parse(raw: &Answer) -> Result<Self, ProgressInputError> {
        let word = eesti_trainer_core::normalize(&raw.word);
        let answer = raw.answer.trim();
        if word.is_empty() {
            return Err(ProgressInputError::EmptyWord);
        }
        if word.chars().count() > MAX_WORD_CHARS || answer.chars().count() > MAX_ANSWER_CHARS {
            return Err(ProgressInputError::TooLong);
        }
        Ok(Self {
            word: NormalizedWord(word),
            answer: StudentAnswer(answer.to_string()),
            correct: raw.correct,
        })
    }
}

#[get("/progress")]
async fn list_progress(pool: web::Data<Pool>) -> Result<HttpResponse, actix_web::Error> {
    let client = pool.get().await.map_err(db_error)?;
    let sql =
        format!("SELECT {PROGRESS_COLUMNS} FROM word_progress ORDER BY last_answered_at DESC");
    let rows = client.query(sql.as_str(), &[]).await.map_err(db_error)?;
    Ok(HttpResponse::Ok().json(rows.iter().map(progress_row).collect::<Vec<_>>()))
}

#[post("/progress")]
async fn record_answer(
    req: actix_web::HttpRequest,
    pool: web::Data<Pool>,
    answer: web::Json<Answer>,
) -> Result<HttpResponse, actix_web::Error> {
    let origin = req
        .headers()
        .get(actix_web::http::header::ORIGIN)
        .and_then(|v| v.to_str().ok());
    if let Some(orig) = origin {
        if orig != "https://ee.hara.center" {
            return Ok(HttpResponse::Forbidden().body("invalid origin"));
        }
    } else {
        #[cfg(not(test))]
        return Ok(HttpResponse::Forbidden().body("origin required"));
    }
    let key = client_rate_key(&req);
    if !allow_progress_request(key) {
        return Ok(HttpResponse::TooManyRequests().body("rate limit exceeded"));
    }
    let submission = match ProgressSubmission::parse(&answer) {
        Ok(submission) => submission,
        Err(error) => return Ok(HttpResponse::BadRequest().body(error.message())),
    };
    let mut client = pool.get().await.map_err(db_error)?;
    let transaction = client.transaction().await.map_err(db_error)?;
    let sql = format!("{UPSERT_ANSWER} RETURNING {PROGRESS_COLUMNS}");
    let row = transaction
        .query_one(
            sql.as_str(),
            &[&submission.word.0, &(submission.correct as i32)],
        )
        .await
        .map_err(db_error)?;
    transaction
        .execute(
            INSERT_ANSWER,
            &[
                &submission.word.0,
                &submission.answer.0,
                &submission.correct,
            ],
        )
        .await
        .map_err(db_error)?;
    let _ = transaction
        .execute(
            "DELETE FROM answers WHERE answered_at < now() - interval '90 days'",
            &[],
        )
        .await;
    transaction.commit().await.map_err(db_error)?;
    Ok(HttpResponse::Ok().json(progress_row(&row)))
}

#[get("/answers")]
async fn list_answers(
    pool: web::Data<Pool>,
    query: web::Query<AnswersQuery>,
) -> Result<HttpResponse, actix_web::Error> {
    let word = query
        .word
        .as_ref()
        .map(|word| eesti_trainer_core::normalize(word));
    let limit = query.limit.unwrap_or(200).clamp(1, 2000);
    let client = pool.get().await.map_err(db_error)?;
    let rows = client
        .query(SELECT_ANSWERS, &[&word, &limit])
        .await
        .map_err(db_error)?;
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

fn server(pool: Pool, bind: &str) -> std::io::Result<Server> {
    let pool = web::Data::new(pool);
    Ok(
        HttpServer::new(move || App::new().app_data(pool.clone()).configure(configure))
            .bind(bind)?
            .run(),
    )
}

// Маршруты отдельно от запуска сервера, чтобы их можно было проверить в тестах.
fn configure(cfg: &mut web::ServiceConfig) {
    cfg.app_data(web::JsonConfig::default().limit(4096))
        .service(health_check)
        .service(get_exercises)
        .service(get_colors)
        .service(get_verbs)
        .service(get_gradation)
        .service(get_vocabulary)
        .service(dictionary_pdf::get_dictionary_pdf)
        .service(list_progress)
        .service(record_answer)
        .service(list_answers);
}

enum Command {
    Seed,
    Serve,
}

impl From<Option<&str>> for Command {
    fn from(argument: Option<&str>) -> Self {
        match argument {
            Some("seed") => Self::Seed,
            _ => Self::Serve,
        }
    }
}

// Схема создаётся при каждом запуске. Команда `seed` копирует словарь в базу и завершается, сервер не запускается.
async fn run(pool: Pool, command: Command, bind: &str) -> std::io::Result<()> {
    init_schema(&pool).await.map_err(std::io::Error::other)?;
    match command {
        Command::Seed => seed_dictionary(&pool).await.map_err(std::io::Error::other),
        Command::Serve => server(pool, bind)?.await,
    }
}

// Точка входа не попадает в тесты: её строки только читают окружение и вызывают run.
#[cfg(not(test))]
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = pool_from_env().map_err(std::io::Error::other)?;
    let command = Command::from(std::env::args().nth(1).as_deref());
    run(pool, command, &bind_address()).await
}

// Адрес сервера из EESTI_BIND; по умолчанию — локальный порт, за которым смотрит Caddy.
fn bind_address() -> String {
    std::env::var("EESTI_BIND").unwrap_or_else(|_| "127.0.0.1:8000".to_string())
}

#[cfg(test)]
mod tests;
