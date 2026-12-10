use super::*;
use actix_web::{http::StatusCode, test as actix_test, App};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

// Тесты с базой идут по одному: засев словаря очищает его таблицы.
static DB_LOCK: Mutex<()> = Mutex::new(());

// Адрес тестовой базы из переменной; без неё тесты с базой пропускаются, как BDD-тесты.
fn database_url_for_tests(value: Option<String>) -> Option<String> {
    let url = value?;
    let name = url.rsplit('/').next().unwrap_or_default();
    assert!(
        name.ends_with("_test"),
        "имя тестовой базы должно оканчиваться на _test: {name}"
    );
    Some(url)
}

struct DbGuard {
    _advisory_lock: tokio_postgres::Client,
    _mutex: MutexGuard<'static, ()>,
}

// Пул к тестовой базе с готовой схемой и словарём; None — база не задана.
async fn test_pool() -> Option<(DbGuard, Pool)> {
    let url = database_url_for_tests(std::env::var("EESTI_TEST_DATABASE_URL").ok())?;
    let mutex = DB_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
    let (lock_client, connection) = tokio_postgres::connect(&url, tokio_postgres::NoTls)
        .await
        .expect("блокировка тестовой базы");
    tokio::spawn(async move {
        let _ = connection.await;
    });
    lock_client
        .execute("SELECT pg_advisory_lock(73819201::bigint)", &[])
        .await
        .expect("pg_advisory_lock");
    let pool = pool_for(&url).expect("пул к тестовой базе");
    init_schema(&pool).await.expect("схема");
    seed_dictionary(&pool).await.expect("словарь");
    Some((
        DbGuard {
            _advisory_lock: lock_client,
            _mutex: mutex,
        },
        pool,
    ))
}

// Пул, который не может подключиться: проверяет ответы на ошибки базы.
fn unreachable_pool() -> Pool {
    pool_for("postgres://eesti_trainer@127.0.0.1:1/eesti_trainer").expect("пул")
}

// Выполняет запрос через приложение с маршрутами; возвращает статус и тело текстом.
async fn send(pool: Pool, request: actix_test::TestRequest) -> (StatusCode, String) {
    let app = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(configure),
    )
    .await;
    let response = actix_test::call_service(&app, request.to_request()).await;
    let status = response.status();
    let body = actix_test::read_body(response).await;
    (status, String::from_utf8_lossy(&body).into_owned())
}

#[actix_web::test]
async fn dictionary_pdf_reports_unavailable_database() {
    let app = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(unreachable_pool()))
            .configure(configure),
    )
    .await;
    let request = actix_test::TestRequest::get()
        .uri("/dictionary.pdf")
        .to_request();
    let response = actix_test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
    assert_eq!(
        actix_test::read_body(response).await,
        "Dictionary is unavailable"
    );
}

#[actix_web::test]
async fn dictionary_pdf_supports_inline_and_attachment_responses() {
    let typst = std::env::var_os("EESTI_TYPST_BIN").unwrap_or_else(|| "typst".into());
    if !std::process::Command::new(typst)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
    {
        return;
    }
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let app = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(configure),
    )
    .await;

    for (uri, disposition) in [
        ("/dictionary.pdf", "inline; filename=\"eesti-sonastik.pdf\""),
        (
            "/dictionary.pdf?download=1",
            "attachment; filename=\"eesti-sonastik.pdf\"",
        ),
    ] {
        let request = actix_test::TestRequest::get().uri(uri).to_request();
        let response = actix_test::call_service(&app, request).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers().get("cache-control").unwrap(), "no-store");
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "application/pdf"
        );
        assert_eq!(
            response.headers().get("content-disposition").unwrap(),
            disposition
        );
        assert!(actix_test::read_body(response).await.starts_with(b"%PDF-"));
    }
}

// Слово, которое не повторяется между запусками тестов: база тестовая, но сохраняется.
fn unique_word() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    format!("cov{nanos}")
}

async fn count_rows(client: &tokio_postgres::Client, table: &str) -> usize {
    let row = client
        .query_one(format!("SELECT count(*) FROM {table}").as_str(), &[])
        .await
        .unwrap();
    row.get::<_, i64>(0) as usize
}

fn b1_word_count() -> usize {
    let vocabulary: B1Vocabulary = serde_json::from_str(B1_VOCABULARY_JSON).unwrap();
    vocabulary
        .themes
        .iter()
        .map(|theme| theme.words.len())
        .sum()
}

fn total_verb_count() -> usize {
    let catalog: B1VerbsCatalog = serde_json::from_str(B1_VERBS_JSON).unwrap();
    VERBS.len() + catalog.verbs.len()
}

#[test]
fn test_database_must_be_marked_as_test() {
    assert_eq!(database_url_for_tests(None), None);
    let url = "postgres://host/eesti_trainer_test".to_string();
    assert_eq!(database_url_for_tests(Some(url.clone())), Some(url));
}

#[test]
#[should_panic(expected = "оканчиваться на _test")]
fn production_database_is_refused_for_tests() {
    database_url_for_tests(Some("postgres://host/eesti_trainer".to_string()));
}

#[test]
fn pool_from_env_needs_a_valid_url() {
    std::env::remove_var("EESTI_DATABASE_URL");
    assert!(pool_from_env().is_err());
    std::env::set_var("EESTI_DATABASE_URL", "ftp://not-a-database");
    assert!(pool_from_env().is_err());
    std::env::set_var(
        "EESTI_DATABASE_URL",
        "postgres://eesti_trainer@127.0.0.1:1/eesti_trainer",
    );
    assert!(pool_from_env().is_ok());
}

#[test]
fn form_color_is_found_by_form() {
    assert_eq!(form_color("minema"), Some("magenta"));
    assert_eq!(form_color("lugeda"), Some("green"));
    assert_eq!(form_color("unknown-form"), None);
}

#[test]
fn exercises_cover_every_estonian_word_from_dialogue() {
    let rows: Vec<serde_json::Value> = EXERCISES
        .iter()
        .map(|&(id, word, translation, ru, difficulty)| json!({"id": id, "word": word, "translation": translation, "ru": ru, "difficulty": difficulty}))
        .collect();
    let vocabulary: HashSet<String> = rows
        .iter()
        .map(|row| row["word"].as_str().unwrap().to_lowercase())
        .collect();
    let ids: HashSet<u64> = rows.iter().map(|row| row["id"].as_u64().unwrap()).collect();
    assert_eq!(
        vocabulary.len(),
        rows.len(),
        "В словаре не должно быть дублей"
    );
    assert_eq!(
        ids.len(),
        rows.len(),
        "Идентификаторы слов должны быть уникальными"
    );

    let source = include_str!("../../../content/dialogues/2026-10-29-visiting-friends.et.txt");
    let missing: HashSet<String> = source
        .split(|character: char| !character.is_alphabetic() && character != '-')
        .map(|word| word.trim_matches('-').to_lowercase())
        // Английское offer — перевод строки pakkuma/pakkuda/pakun, не эстонское слово.
        .filter(|word| !word.is_empty() && word != "offer" && !vocabulary.contains(word))
        .collect();
    assert!(missing.is_empty(), "Не добавлены слова: {missing:?}");
    assert!(
        rows.iter().all(|row| {
            !row["translation"].as_str().unwrap_or("").is_empty()
                && !row["ru"].as_str().unwrap_or("").is_empty()
        }),
        "Каждому слову нужны английский и русский переводы"
    );
}

#[test]
fn verbs_include_pakkuma_with_all_three_forms() {
    let verb = VERBS
        .iter()
        .find(|row| row.1 == "pakkuma")
        .expect("Нужен глагол pakkuma");
    assert_eq!(verb.2, "pakkuda");
    assert_eq!(verb.3, "pakun");
    assert_eq!(verb.5, "предлагать");
}

#[test]
fn form_colors_name_existing_verb_forms() {
    let forms: HashSet<&str> = VERBS
        .iter()
        .flat_map(|verb| [verb.1, verb.2, verb.3])
        .collect();
    let unknown: Vec<&str> = FORM_COLORS
        .iter()
        .map(|(form, _)| *form)
        .filter(|form| !forms.contains(form))
        .collect();
    assert!(
        unknown.is_empty(),
        "Цвета заданы для несуществующих форм: {unknown:?}"
    );
}

#[test]
fn database_failures_are_reported_as_server_errors() {
    actix_web::rt::System::new().block_on(async {
        let (status, _) = send(
            unreachable_pool(),
            actix_test::TestRequest::get().uri("/exercises"),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let (status, _) = send(
            unreachable_pool(),
            actix_test::TestRequest::get().uri("/progress"),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        let (status, _) = send(
            unreachable_pool(),
            actix_test::TestRequest::post()
                .uri("/progress")
                .set_json(json!({"word": "x", "correct": true})),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    });
}

#[test]
fn schema_and_seed_need_a_reachable_database() {
    actix_web::rt::System::new().block_on(async {
        assert!(init_schema(&unreachable_pool()).await.is_err());
        assert!(seed_dictionary(&unreachable_pool()).await.is_err());
        assert!(run(
            unreachable_pool(),
            Command::from(Some("seed")),
            "127.0.0.1:0"
        )
        .await
        .is_err());
    });
}

#[actix_web::test]
async fn server_answers_health_over_http() {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let address = format!("127.0.0.1:{port}");
    let server = server(unreachable_pool(), &address).unwrap();
    let handle = server.handle();
    actix_web::rt::spawn(server);
    let body = reqwest::get(format!("http://{address}/health"))
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert_eq!(body, "Backend is healthy!");
    handle.stop(true).await;
}

#[actix_web::test]
async fn run_without_command_serves_until_stopped() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let stopped = tokio::time::timeout(
        Duration::from_millis(300),
        run(pool, Command::from(None), "127.0.0.1:0"),
    )
    .await;
    assert!(
        stopped.is_err(),
        "сервер должен работать, пока его не остановят"
    );
}

#[actix_web::test]
async fn seed_command_copies_dictionary_and_keeps_progress() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let client = pool.get().await.unwrap();
    let progress_before: i64 = client
        .query_one("SELECT count(*) FROM word_progress", &[])
        .await
        .unwrap()
        .get(0);
    run(pool.clone(), Command::from(Some("seed")), "127.0.0.1:0")
        .await
        .unwrap();
    let progress_after: i64 = client
        .query_one("SELECT count(*) FROM word_progress", &[])
        .await
        .unwrap()
        .get(0);
    assert_eq!(
        progress_before, progress_after,
        "засев не должен трогать прогресс"
    );

    assert_eq!(count_rows(&client, "exercises").await, EXERCISES.len());
    assert_eq!(count_rows(&client, "colors").await, COLORS.len());
    assert_eq!(count_rows(&client, "verbs").await, total_verb_count());
    assert_eq!(count_rows(&client, "gradation").await, GRADATION.len());
    assert_eq!(count_rows(&client, "b1_words").await, b1_word_count());
}

#[actix_web::test]
async fn exercises_endpoint_returns_dictionary_from_database() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let (status, body) = send(pool, actix_test::TestRequest::get().uri("/exercises")).await;
    assert_eq!(status, StatusCode::OK);
    let rows: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(rows.len(), EXERCISES.len());
    assert!(rows
        .iter()
        .all(|row| row["tr"].as_str().is_some_and(|tr| !tr.trim().is_empty())));
    assert_eq!(rows[0]["word"], EXERCISES[0].1);
    assert_eq!(rows[0]["picture"], Value::Null);
}

#[actix_web::test]
async fn colors_endpoint_returns_swatches_from_database() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let (status, body) = send(pool, actix_test::TestRequest::get().uri("/colors")).await;
    assert_eq!(status, StatusCode::OK);
    let rows: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(rows.len(), COLORS.len());
    assert!(rows
        .iter()
        .all(|row| row["tr"].as_str().is_some_and(|tr| !tr.trim().is_empty())));
    assert_eq!(rows[0]["picture"], COLORS[0].4);
    assert_eq!(rows[0]["difficulty"], "Beginner");
}

#[actix_web::test]
async fn verbs_endpoint_returns_form_colors_from_database() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let (status, body) = send(pool, actix_test::TestRequest::get().uri("/verbs")).await;
    assert_eq!(status, StatusCode::OK);
    let rows: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(rows.len(), total_verb_count());
    assert!(rows.iter().all(|row| {
        row["tr"].as_str().is_some_and(|tr| !tr.trim().is_empty())
            && matches!(row["level"].as_str(), Some("A1" | "A2" | "B1"))
    }));
    let pakkuma = rows
        .iter()
        .find(|row| row["ma"] == "pakkuma")
        .expect("pakkuma");
    assert_eq!(pakkuma["ma_color"], "green");
    assert_eq!(pakkuma["picture"], "🍰");
    assert_eq!(pakkuma["level"], "A1");
    let alandama = rows
        .iter()
        .find(|row| row["ma"] == "alandama")
        .expect("alandama");
    assert_eq!(alandama["level"], "B1");
    let aru_saama = rows
        .iter()
        .find(|row| row["ma"] == "aru saama")
        .expect("aru saama");
    assert_eq!(aru_saama["level"], "A1");
    let olema = rows.iter().find(|row| row["ma"] == "olema").expect("olema");
    assert_eq!(olema["picture"], Value::Null);
    assert_eq!(olema["ma_color"], Value::Null);
}

#[actix_web::test]
async fn gradation_endpoint_returns_pairs_from_database() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let (status, body) = send(pool, actix_test::TestRequest::get().uri("/gradation")).await;
    assert_eq!(status, StatusCode::OK);
    let rows: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(rows.len(), GRADATION.len());
    assert!(rows
        .iter()
        .all(|row| row["tr"].as_str().is_some_and(|tr| !tr.trim().is_empty())));
    assert_eq!(rows[0]["group"], GROUP_CONSONANT);
    assert_eq!(rows[0]["sg"], "TOR[T]");
}

#[actix_web::test]
async fn vocabulary_endpoint_returns_themes_with_words_from_database() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let (status, body) = send(pool, actix_test::TestRequest::get().uri("/vocabulary")).await;
    assert_eq!(status, StatusCode::OK);
    let response: Value = serde_json::from_str(&body).unwrap();
    for theme in response["themes"].as_array().unwrap() {
        assert!(theme["tr"].as_str().is_some_and(|tr| !tr.trim().is_empty()));
        assert!(theme["words"]
            .as_array()
            .unwrap()
            .iter()
            .all(|word| word["tr"].as_str().is_some_and(|tr| !tr.trim().is_empty())));
    }
    let vocabulary: B1Vocabulary = serde_json::from_str(&body).unwrap();
    let expected: B1Vocabulary = serde_json::from_str(B1_VOCABULARY_JSON).unwrap();
    assert_eq!(vocabulary.themes.len(), expected.themes.len());
    assert_eq!(vocabulary.themes[0].theme, expected.themes[0].theme);
    assert_eq!(
        vocabulary.themes[0].words[0].word,
        expected.themes[0].words[0].word
    );
    assert_eq!(
        vocabulary
            .themes
            .iter()
            .map(|theme| theme.words.len())
            .sum::<usize>(),
        b1_word_count()
    );
}

#[actix_web::test]
async fn answers_are_recorded_in_progress_and_journal() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let word = unique_word();

    let post = |correct: bool, answer: &str| {
        actix_test::TestRequest::post()
            .uri("/progress")
            .set_json(json!({"word": format!("  {word}  "), "correct": correct, "answer": answer}))
    };
    let (status, body) = send(pool.clone(), post(true, " Right ")).await;
    assert_eq!(status, StatusCode::OK);
    let row: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(row["word"], word);
    assert_eq!(row["correct_count"], 1);
    assert_eq!(row["streak"], 1);

    let (status, body) = send(pool.clone(), post(false, "wrong")).await;
    assert_eq!(status, StatusCode::OK);
    let row: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(row["wrong_count"], 1);
    assert_eq!(row["streak"], 0);

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::get().uri("/progress"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let rows: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert!(rows.iter().any(|row| row["word"] == word));

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::get().uri(&format!("/answers?word={word}")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let journal: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(journal.len(), 2);
    assert_eq!(journal[0]["answer"], "wrong");
    assert_eq!(journal[1]["answer"], "Right");

    let (status, _) = send(pool, actix_test::TestRequest::get().uri("/answers?limit=0")).await;
    assert_eq!(status, StatusCode::OK);
}

#[actix_web::test]
async fn empty_word_is_rejected() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let request = actix_test::TestRequest::post()
        .uri("/progress")
        .set_json(json!({"word": "   ", "correct": false}));
    let (status, body) = send(pool, request).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, "word is empty");
}

#[test]
fn bind_address_comes_from_environment_or_defaults() {
    std::env::remove_var("EESTI_BIND");
    assert_eq!(bind_address(), "127.0.0.1:8000");
    std::env::set_var("EESTI_BIND", "127.0.0.1:18008");
    assert_eq!(bind_address(), "127.0.0.1:18008");
    std::env::remove_var("EESTI_BIND");
}

#[test]
fn older_b1_json_defaults_turkish_to_empty_text() {
    let vocabulary: B1Vocabulary = serde_json::from_str(B1_VOCABULARY_JSON).unwrap();
    let value = serde_json::to_value(vocabulary).unwrap();
    assert_eq!(value["themes"][0]["tr"], "");
    assert_eq!(value["themes"][0]["words"][0]["tr"], "");
}

#[actix_web::test]
async fn dictionary_schema_adds_turkish_without_changing_existing_entries() {
    let Some((_guard, pool)) = test_pool().await else {
        return;
    };
    let mut client = pool.get().await.unwrap();
    let tx = client.transaction().await.unwrap();
    tx.batch_execute("CREATE SCHEMA turkish_migration_test; SET LOCAL search_path = turkish_migration_test;
        CREATE TABLE exercises (id INTEGER PRIMARY KEY, word TEXT NOT NULL, translation TEXT NOT NULL, ru TEXT NOT NULL, difficulty TEXT NOT NULL);
        INSERT INTO exercises VALUES (1, 'vana', 'old', 'старый', 'Beginner')").await.unwrap();
    tx.batch_execute(CREATE_DICTIONARY).await.unwrap();
    tx.batch_execute(CREATE_DICTIONARY).await.unwrap();
    let columns: i64 = tx.query_one("SELECT count(*) FROM information_schema.columns
        WHERE table_schema = 'turkish_migration_test' AND column_name = 'tr' AND is_nullable = 'NO'", &[]).await.unwrap().get(0);
    assert_eq!(
        columns, 6,
        "все таблицы должны получить обязательное поле tr"
    );
    let row = tx
        .query_one(
            "SELECT word, translation, ru, difficulty, tr FROM exercises WHERE id = 1",
            &[],
        )
        .await
        .unwrap();
    assert_eq!(
        (
            row.get::<_, String>(0),
            row.get::<_, String>(1),
            row.get::<_, String>(2),
            row.get::<_, String>(3),
            row.get::<_, String>(4)
        ),
        (
            "vana".into(),
            "old".into(),
            "старый".into(),
            "Beginner".into(),
            "".into()
        )
    );
    let level_nullable: String = tx.query_one("SELECT is_nullable FROM information_schema.columns
        WHERE table_schema = 'turkish_migration_test' AND table_name = 'verbs' AND column_name = 'level'", &[]).await.unwrap().get(0);
    assert_eq!(level_nullable, "NO");
    tx.rollback().await.unwrap();
}

#[test]
fn turkish_catalog_covers_every_seed_context() {
    let catalog = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/data/turkish_translations.json"
    ))
    .expect("турецкий каталог");
    let entries: Vec<Value> = serde_json::from_str(&catalog).unwrap();
    let translations: std::collections::HashMap<(&str, &str, &str), &str> = entries
        .iter()
        .map(|entry| {
            (
                (
                    entry["word"].as_str().unwrap(),
                    entry["en"].as_str().unwrap(),
                    entry["ru"].as_str().unwrap(),
                ),
                entry["tr"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        translations.len(),
        entries.len(),
        "контекстные ключи каталога должны быть уникальными"
    );
    let mut contexts: Vec<(String, &str, &str)> = EXERCISES
        .iter()
        .chain(COLORS.iter())
        .map(|row| (row.1.into(), row.2, row.3))
        .collect();
    contexts.extend(VERBS.iter().map(|row| (row.1.into(), row.4, row.5)));
    let b1_verbs: B1VerbsCatalog = serde_json::from_str(B1_VERBS_JSON).unwrap();
    contexts.extend(
        b1_verbs
            .verbs
            .iter()
            .map(|verb| (verb.ma.clone(), verb.en.as_str(), verb.ru.as_str())),
    );
    contexts.extend(
        GRADATION
            .iter()
            .map(|row| (row.2.replace(['[', ']'], "").to_lowercase(), row.4, row.5)),
    );
    let vocabulary: B1Vocabulary = serde_json::from_str(B1_VOCABULARY_JSON).unwrap();
    for theme in &vocabulary.themes {
        contexts.push((theme.theme.clone(), &theme.en, &theme.ru));
        contexts.extend(
            theme
                .words
                .iter()
                .map(|word| (word.word.clone(), word.en.as_str(), word.ru.as_str())),
        );
    }
    for (word, en, ru) in contexts {
        assert!(
            translations
                .get(&(word.as_str(), en, ru))
                .is_some_and(|tr| !tr.trim().is_empty()),
            "нет турецкого перевода: {word} / {en} / {ru}"
        );
    }
}

#[actix_web::test]
async fn oversized_progress_inputs_are_rejected() {
    let long_word = "a".repeat(MAX_WORD_CHARS + 1);
    let request = actix_test::TestRequest::post()
        .uri("/progress")
        .set_json(json!({"word": long_word, "correct": false, "answer": "x"}));
    let (status, body) = send(unreachable_pool(), request).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, "input too long");

    let big_body = "x".repeat(5000);
    let request = actix_test::TestRequest::post()
        .uri("/progress")
        .insert_header(("content-type", "application/json"))
        .set_payload(format!(
            r#"{{"word":"tere","correct":true,"answer":"{big_body}"}}"#
        ));
    let (status, _) = send(unreachable_pool(), request).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[test]
fn progress_rate_limiter_masks_ipv6_and_enforces_limit() {
    let a: IpAddr = "2001:db8:1:2:aaaa::1".parse().unwrap();
    let b: IpAddr = "2001:db8:1:2:bbbb::9".parse().unwrap();
    assert_eq!(normalize_ip_key(a), normalize_ip_key(b));

    let limiter = Mutex::new(HashMap::new());
    let now = Instant::now();
    assert!(allow_progress_request_at(&limiter, "1.2.3.4", now, 2));
    assert!(allow_progress_request_at(&limiter, "1.2.3.4", now, 2));
    assert!(!allow_progress_request_at(&limiter, "1.2.3.4", now, 2));
}
