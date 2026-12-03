//! BDD-тесты API: сценарии лежат в tests/features, бэкенд запускается отдельным процессом
//! на тестовой базе. Адрес базы: EESTI_TEST_DATABASE_URL или EESTI_DATABASE_URL с базой
//! eesti_trainer_test. Без адреса тесты пропускаются. Запуск: `cargo test --test bdd`.

use cucumber::{given, then, when, writer::Stats, World};
use serde_json::{json, Value};
use std::{
    collections::HashSet,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

const BIND: &str = "127.0.0.1:18008";
const FEATURES: &str = "tests/features";

static WORD_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Default, World)]
pub struct Api {
    status: u16,
    body: Value,
    word: String,
}

fn url(path: &str) -> String {
    format!("http://{BIND}{path}")
}

async fn get(world: &mut Api, path: &str) {
    let response = reqwest::get(url(path)).await.expect("GET к бэкенду");
    world.status = response.status().as_u16();
    world.body = response.json().await.unwrap_or(Value::Null);
}

async fn post_progress(world: &mut Api, payload: Value) {
    let response = reqwest::Client::new()
        .post(url("/progress"))
        .header(reqwest::header::ORIGIN, "https://ee.hara.center")
        .json(&payload)
        .send()
        .await
        .expect("POST к бэкенду");
    world.status = response.status().as_u16();
    world.body = response.json().await.unwrap_or(Value::Null);
}

fn items(world: &Api) -> &Vec<Value> {
    world.body.as_array().expect("ответ должен быть списком")
}

fn fields(list: &str) -> Vec<String> {
    list.split(',')
        .map(|field| field.trim().to_string())
        .collect()
}

fn filled(item: &Value, field: &str) -> bool {
    item[field]
        .as_str()
        .is_some_and(|text| !text.trim().is_empty())
}

#[when(regex = r"^я запрашиваю GET (\S+)$")]
async fn request_get(world: &mut Api, path: String) {
    get(world, &path).await;
}

#[then(regex = r"^ответ (\d+)$")]
async fn status_is(world: &mut Api, status: u16) {
    assert_eq!(world.status, status, "тело: {}", world.body);
}

#[then(regex = r"^в списке не меньше (\d+) запис(?:ей|и|ь)$")]
async fn at_least(world: &mut Api, count: usize) {
    assert!(
        items(world).len() >= count,
        "записей: {}",
        items(world).len()
    );
}

#[then(regex = r"^в списке ровно (\d+) запис(?:ей|и|ь)$")]
async fn exactly(world: &mut Api, count: usize) {
    assert_eq!(items(world).len(), count);
}

#[then(regex = r#"^у каждой записи заполнены поля "(.+)"$"#)]
async fn fields_filled(world: &mut Api, list: String) {
    for item in items(world) {
        for field in fields(&list) {
            assert!(filled(item, &field), "поле {field} пустое в {item}");
        }
    }
}

#[then(regex = r#"^у каждой записи есть поле "(\S+)"$"#)]
async fn field_present(world: &mut Api, field: String) {
    for item in items(world) {
        assert!(item.get(&field).is_some(), "нет поля {field} в {item}");
    }
}

#[then(regex = r"^в ответе (\d+) тем$")]
async fn themes_count(world: &mut Api, count: usize) {
    assert_eq!(world.body["themes"].as_array().map_or(0, Vec::len), count);
}

#[then(regex = r#"^в каждой теме не меньше (\d+) слов с полями "(.+)"$"#)]
async fn theme_words(world: &mut Api, count: usize, list: String) {
    for theme in world.body["themes"].as_array().expect("themes") {
        let words = theme["words"].as_array().expect("words");
        assert!(
            words.len() >= count,
            "тема {}: {} слов",
            theme["theme"],
            words.len()
        );
        for word in words {
            for field in fields(&list) {
                assert!(filled(word, &field), "поле {field} пустое в {word}");
            }
        }
    }
}

#[given("новое слово")]
async fn fresh_word(world: &mut Api) {
    world.word = format!(
        "bdd-{}-{}",
        std::process::id(),
        WORD_COUNTER.fetch_add(1, Ordering::Relaxed)
    );
}

#[when(regex = r#"^я отвечаю (верно|неверно) и пишу "(.*)"$"#)]
async fn answer(world: &mut Api, verdict: String, typed: String) {
    let payload = json!({ "word": world.word, "correct": verdict == "верно", "answer": typed });
    post_progress(world, payload).await;
}

#[when("я отправляю ответ без слова")]
async fn answer_without_word(world: &mut Api) {
    post_progress(
        world,
        json!({ "word": "  ", "correct": true, "answer": "" }),
    )
    .await;
}

#[then(regex = r"^счётчик верных равен (\d+)$")]
async fn correct_count(world: &mut Api, count: i64) {
    assert_eq!(
        world.body["correct_count"],
        json!(count),
        "тело: {}",
        world.body
    );
}

#[then(regex = r"^счётчик неверных равен (\d+)$")]
async fn wrong_count(world: &mut Api, count: i64) {
    assert_eq!(
        world.body["wrong_count"],
        json!(count),
        "тело: {}",
        world.body
    );
}

#[then(regex = r"^серия равна (\d+)$")]
async fn streak(world: &mut Api, count: i64) {
    assert_eq!(world.body["streak"], json!(count), "тело: {}", world.body);
}

#[then(regex = r"^время последнего верного ответа (заполнено|пусто)$")]
async fn last_correct(world: &mut Api, state: String) {
    assert_eq!(
        world.body["last_correct_at"].is_string(),
        state == "заполнено",
        "тело: {}",
        world.body
    );
}

#[then("в прогрессе есть это слово")]
async fn in_progress(world: &mut Api) {
    let word = world.word.clone();
    get(world, "/progress").await;
    assert!(
        items(world).iter().any(|row| row["word"] == word),
        "нет слова {word}"
    );
}

#[when("я запрашиваю журнал этого слова")]
async fn answers_log(world: &mut Api) {
    let path = format!("/answers?word={}&limit=10", world.word);
    get(world, &path).await;
}

#[then(regex = r"^в журнале (\d+) запис(?:ей|и|ь)$")]
async fn log_count(world: &mut Api, count: usize) {
    assert_eq!(items(world).len(), count, "тело: {}", world.body);
}

#[then(regex = r#"^(первая|последняя) запись журнала: написано "(.*)", (верно|неверно)$"#)]
async fn log_entry(world: &mut Api, which: String, typed: String, verdict: String) {
    let rows = items(world);
    let row = if which == "первая" {
        rows.first()
    } else {
        rows.last()
    }
    .expect("журнал пуст");
    assert_eq!(row["answer"], json!(typed), "запись: {row}");
    assert_eq!(row["correct"], json!(verdict == "верно"), "запись: {row}");
}

#[then(regex = r#"^в списке ровно (\d+) глаголов уровня "(A1|A2|B1)"$"#)]
async fn count_by_level(world: &mut Api, count: usize, level: String) {
    let actual = items(world)
        .iter()
        .filter(|item| item["level"] == level)
        .count();
    assert_eq!(actual, count, "глаголов уровня {level}: {actual}");
}

#[then(regex = r#"^глагол "(.+)" имеет уровень "(A1|A2|B1)", DA "(.+)" и N "(.+)"$"#)]
async fn verb_has_forms(world: &mut Api, ma: String, level: String, da: String, n: String) {
    let verb = items(world)
        .iter()
        .find(|item| item["ma"] == ma)
        .unwrap_or_else(|| panic!("глагол {ma} не найден"));
    assert_eq!(verb["level"], json!(level), "глагол: {verb}");
    assert_eq!(verb["da"], json!(da), "глагол: {verb}");
    assert_eq!(verb["n"], json!(n), "глагол: {verb}");
    for field in ["en", "ru", "tr"] {
        assert!(filled(verb, field), "поле {field} пустое в {verb}");
    }
}

#[then("все идентификаторы и формы MA глаголов уникальны")]
async fn unique_verb_ids_and_ma(world: &mut Api) {
    let mut ids = HashSet::new();
    let mut forms = HashSet::new();
    for item in items(world) {
        let id = item["id"].as_i64().expect("числовой id глагола");
        assert!(ids.insert(id), "повтор id глагола: {id}");
        let ma = item["ma"].as_str().expect("строка ma").to_lowercase();
        assert!(forms.insert(ma.clone()), "повтор формы ma: {ma}");
    }
}

#[then("цвета подсветки форм глаголов допустимы")]
async fn valid_form_colors(world: &mut Api) {
    let allowed = ["green", "yellow", "cyan", "magenta"];
    let mut has_colored = false;
    for item in items(world) {
        for field in ["ma_color", "da_color", "n_color"] {
            match &item[field] {
                Value::Null => {}
                Value::String(color) => {
                    assert!(
                        allowed.contains(&color.as_str()),
                        "неизвестный цвет {color} в {item}"
                    );
                    has_colored = true;
                }
                other => panic!("некорректный тип {field}: {other}"),
            }
        }
    }
    assert!(
        has_colored,
        "должен быть хотя бы один глагол с подсветкой форм"
    );
}

#[when(regex = r"^я запрашиваю журнал этого слова с лимитом (\d+)$")]
async fn answers_log_with_limit(world: &mut Api, limit: usize) {
    let path = format!("/answers?word={}&limit={limit}", world.word);
    get(world, &path).await;
}

fn test_database_url() -> Option<String> {
    if let Ok(url) = std::env::var("EESTI_TEST_DATABASE_URL") {
        return Some(url);
    }
    let url = std::env::var("EESTI_DATABASE_URL").ok()?;
    url.strip_suffix("/eesti_trainer")
        .map(|base| format!("{base}/eesti_trainer_test"))
}

async fn wait_for_health() {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Ok(response) = reqwest::get(url("/health")).await {
            if response.status().is_success() {
                return;
            }
        }
        assert!(Instant::now() < deadline, "бэкенд не поднялся за 15 с");
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

async fn acquire_advisory_lock(db_url: &str) -> tokio_postgres::Client {
    let (client, connection) = tokio_postgres::connect(db_url, tokio_postgres::NoTls)
        .await
        .expect("подключение для блокировки тестовой базы");
    tokio::spawn(async move {
        let _ = connection.await;
    });
    client
        .execute("SELECT pg_advisory_lock(73819201::bigint)", &[])
        .await
        .expect("pg_advisory_lock");
    client
}

// Таблицы создаёт сам бэкенд при старте, поэтому очистка идёт после его запуска.
async fn reset_database(db_url: &str) {
    let (client, connection) = tokio_postgres::connect(db_url, tokio_postgres::NoTls)
        .await
        .expect("подключение к тестовой базе");
    tokio::spawn(connection);
    client
        .batch_execute("TRUNCATE word_progress, answers")
        .await
        .expect("очистка тестовой базы");
}

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[tokio::main]
async fn main() {
    let Some(db_url) = test_database_url() else {
        eprintln!("EESTI_TEST_DATABASE_URL не задан, BDD-тесты пропущены");
        return;
    };
    assert!(
        db_url.ends_with("_test"),
        "тестовая база должна оканчиваться на _test, чтобы не трогать рабочую"
    );
    let _db_lock = acquire_advisory_lock(&db_url).await;
    let server = Server(
        Command::new(env!("CARGO_BIN_EXE_eesti-trainer-backend"))
            .env("EESTI_DATABASE_URL", &db_url)
            .env("EESTI_BIND", BIND)
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("запуск бэкенда"),
    );
    wait_for_health().await;
    reset_database(&db_url).await;
    let failed = Api::cucumber()
        .fail_on_skipped()
        .run(FEATURES)
        .await
        .execution_has_failed();
    drop(server);
    if failed {
        std::process::exit(1);
    }
}
