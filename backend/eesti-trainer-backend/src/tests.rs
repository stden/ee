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
    let _lock = PDF_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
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
    assert_eq!(form_color("minema"), Some(FormColor::Magenta));
    assert_eq!(form_color("lugeda"), Some(FormColor::Green));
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
        for uri in [
            "/exercises",
            "/colors",
            "/verbs",
            "/gradation",
            "/vocabulary",
            "/progress",
            "/answers",
        ] {
            let (status, _) =
                send(unreachable_pool(), actix_test::TestRequest::get().uri(uri)).await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "uri={uri}");
        }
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

    // Точные границы длины слова и ответа (убивают > -> >= и > -> ==).
    assert!(ProgressSubmission::parse(&Answer {
        word: "a".repeat(MAX_WORD_CHARS),
        answer: "x".into(),
        correct: true,
    })
    .is_ok());
    assert!(ProgressSubmission::parse(&Answer {
        word: "tere".into(),
        answer: "a".repeat(MAX_ANSWER_CHARS),
        correct: true,
    })
    .is_ok());
    for extra in [1, 2] {
        assert!(matches!(
            ProgressSubmission::parse(&Answer {
                word: "tere".into(),
                answer: "a".repeat(MAX_ANSWER_CHARS + extra),
                correct: true,
            }),
            Err(ProgressInputError::TooLong)
        ));
    }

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
    assert_eq!(ClientRateKey::from_ip(a), ClientRateKey::from_ip(b));

    let limiter = Mutex::new(HashMap::new());
    let key = ClientRateKey::from_ip("1.2.3.4".parse().unwrap());
    let now = Instant::now();
    assert!(allow_progress_request_at(&limiter, key, now, 2));
    assert!(allow_progress_request_at(&limiter, key, now, 2));
    assert!(!allow_progress_request_at(&limiter, key, now, 2));
}

#[test]
fn client_rate_key_handles_ipv4_and_ipv6() {
    assert_eq!(
        ClientRateKey::from_ip("192.0.2.10".parse().unwrap()).to_string(),
        "192.0.2.10"
    );
    assert_eq!(
        ClientRateKey::from_ip("2001:db8:1:2:ffff::42".parse().unwrap()).to_string(),
        "2001:db8:1:2::"
    );
    assert_eq!(ClientRateKey::Unknown.to_string(), "unknown");
}

#[actix_web::test]
async fn client_rate_key_checks_headers_peer_addr_and_fallback() {
    let req_real = actix_test::TestRequest::default()
        .insert_header(("x-real-ip", " 203.0.113.5 "))
        .insert_header(("x-forwarded-for", "198.51.100.1"))
        .to_http_request();
    assert_eq!(client_rate_key(&req_real).to_string(), "203.0.113.5");

    let req_xff = actix_test::TestRequest::default()
        .insert_header(("x-real-ip", "not-an-ip"))
        .insert_header(("x-forwarded-for", "198.51.100.1, 203.0.113.9, bogus"))
        .to_http_request();
    assert_eq!(client_rate_key(&req_xff).to_string(), "203.0.113.9");

    let req_peer = actix_test::TestRequest::default()
        .insert_header(("x-forwarded-for", "still-invalid"))
        .peer_addr("192.0.2.77:4321".parse().unwrap())
        .to_http_request();
    assert_eq!(client_rate_key(&req_peer).to_string(), "192.0.2.77");

    // Не-loopback peer не должен подменять IP через X-Real-IP / X-Forwarded-For.
    let req_spoofed = actix_test::TestRequest::default()
        .insert_header(("x-real-ip", "203.0.113.100"))
        .insert_header(("x-forwarded-for", "198.51.100.55"))
        .peer_addr("192.0.2.88:4321".parse().unwrap())
        .to_http_request();
    assert_eq!(client_rate_key(&req_spoofed).to_string(), "192.0.2.88");

    // От loopback-прокси заголовки принимаются; невалидный x-forwarded-for возвращает peer_ip.
    let req_loopback = actix_test::TestRequest::default()
        .insert_header(("x-real-ip", "203.0.113.42"))
        .peer_addr("127.0.0.1:4321".parse().unwrap())
        .to_http_request();
    assert_eq!(client_rate_key(&req_loopback).to_string(), "203.0.113.42");

    let req_loopback_bad_xff = actix_test::TestRequest::default()
        .insert_header(("x-forwarded-for", "not-an-ip, also-bad"))
        .peer_addr("127.0.0.1:4321".parse().unwrap())
        .to_http_request();
    assert_eq!(
        client_rate_key(&req_loopback_bad_xff).to_string(),
        "127.0.0.1"
    );

    let req_unknown = actix_test::TestRequest::default().to_http_request();
    assert_eq!(client_rate_key(&req_unknown), ClientRateKey::Unknown);

    let Ok(parsed) = ProgressSubmission::parse(&Answer {
        word: "  Aru\t  SAAMA  ".to_string(),
        correct: true,
        answer: "  aru saama ".to_string(),
    }) else {
        panic!("expected valid progress submission");
    };
    assert_eq!(parsed.word.0, "aru saama");
}

#[test]
fn progress_rate_limiter_evicts_expired_keys_and_caps_fresh_keys() {
    let limiter = Mutex::new(HashMap::new());
    let start = Instant::now();
    for i in 0..PROGRESS_RATE_MAX_KEYS {
        let key = ClientRateKey::IpV4(Ipv4Addr::from(i as u32));
        assert!(allow_progress_request_at(&limiter, key, start, 5));
    }
    let overflow = ClientRateKey::IpV4(Ipv4Addr::new(10, 0, 0, 1));
    assert!(
        !allow_progress_request_at(&limiter, overflow, start, 5),
        "новая запись при заполненной таблице без просроченных ключей отклоняется"
    );

    let first_key = ClientRateKey::IpV4(Ipv4Addr::from(0u32));
    assert!(
        allow_progress_request_at(&limiter, first_key, start, 5),
        "существующий ключ проходит при заполненной таблице, если свой лимит не исчерпан"
    );

    let exact_edge = start + PROGRESS_RATE_WINDOW;
    assert!(
        !allow_progress_request_at(&limiter, overflow, exact_edge, 5),
        "на точной границе окна ключи ещё не считаются просроченными"
    );

    let single_limiter = Mutex::new(HashMap::new());
    let single_key = ClientRateKey::IpV4(Ipv4Addr::new(192, 0, 2, 77));
    assert!(allow_progress_request_at(&single_limiter, single_key, start, 1));
    assert!(
        !allow_progress_request_at(&single_limiter, single_key, exact_edge, 1),
        "на точной границе окна запись ключа ещё не удаляется"
    );
    assert!(allow_progress_request_at(
        &single_limiter,
        single_key,
        exact_edge + Duration::from_nanos(1),
        1
    ));

    let later = start + PROGRESS_RATE_WINDOW + Duration::from_secs(1);
    assert!(
        allow_progress_request_at(&limiter, first_key, later, 1),
        "просроченная отметка времени для существующего ключа удаляется"
    );
    let after_eviction = ClientRateKey::IpV4(Ipv4Addr::new(10, 0, 0, 2));
    assert!(allow_progress_request_at(
        &limiter,
        after_eviction,
        later,
        5
    ));
}

#[test]
fn turkish_translation_looks_up_and_rejects_missing_or_blank() {
    let mut catalog: TurkishTranslations = HashMap::new();
    catalog.insert(
        TranslationKey {
            word: "tere".into(),
            en: "hello".into(),
            ru: "привет".into(),
        },
        TurkishWord::new("merhaba"),
    );
    catalog.insert(
        TranslationKey {
            word: "tyhi".into(),
            en: "empty".into(),
            ru: "пусто".into(),
        },
        TurkishWord::new("   "),
    );

    assert_eq!(
        turkish_translation(&catalog, "tere", "hello", "привет")
            .unwrap()
            .as_str(),
        "merhaba"
    );
    let missing = turkish_translation(&catalog, "missing", "x", "y").unwrap_err();
    assert_eq!(missing.kind(), std::io::ErrorKind::InvalidData);
    let blank = turkish_translation(&catalog, "tyhi", "empty", "пусто").unwrap_err();
    assert_eq!(blank.kind(), std::io::ErrorKind::InvalidData);
}

#[test]
fn cefr_level_and_verb_types_preserve_wire_and_reject_invalid() {
    assert_eq!(parse_verb_level(""), Ok(None));
    assert_eq!(parse_verb_level("A2"), Ok(Some(CefrLevel::A2)));
    assert!(parse_verb_level("C2").is_err());
    assert_eq!(parse_optional_color(None), Ok(None));
    assert_eq!(
        parse_optional_color(Some("cyan".into())),
        Ok(Some(FormColor::Cyan))
    );
    assert!(parse_optional_color(Some("pink".into())).is_err());

    let catalog_err =
        serde_json::from_str::<B1VerbsCatalog>(r#"{"levels":{"olema":"C2"},"verbs":[]}"#);
    assert!(catalog_err.is_err());

    let empty_level_verb = Verb {
        id: VerbId::from_db(1),
        ma: "olema".into(),
        da: "olla".into(),
        n: "olen".into(),
        en: "to be".into(),
        ru: "быть".into(),
        tr: TurkishWord::new("olmak"),
        highlight: String::new(),
        picture: None,
        ma_color: None,
        da_color: None,
        n_color: None,
        level: None,
    };
    assert_eq!(VerbId::from_db(42).as_i32(), 42);
    assert_eq!(VerbId::from_db(2).as_i32(), 2);

    let json = serde_json::to_value(&empty_level_verb).unwrap();
    assert_eq!(json["id"], 1);
    assert_eq!(json["tr"], "olmak");
    assert_eq!(json["level"], "");
}

// ---------- встроенный мок PostgreSQL v3 для тестов без внешней базы ----------

mod mock_pg {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread::JoinHandle;
    use std::time::Duration;

    #[derive(Clone, Copy)]
    pub enum ColType {
        Int4,
        Bool,
        Text,
    }

    impl ColType {
        fn oid(self) -> u32 {
            match self {
                Self::Int4 => 23,
                Self::Bool => 16,
                Self::Text => 25,
            }
        }

        fn len(self) -> i16 {
            match self {
                Self::Int4 => 4,
                Self::Bool => 1,
                Self::Text => -1,
            }
        }
    }

    #[derive(Clone)]
    pub enum Cell {
        Null,
        Int4(i32),
        Bool(bool),
        Text(String),
    }

    pub type DescResult = Result<(Vec<u32>, Vec<(&'static str, ColType)>), String>;
    pub type ExecResult = Result<(Vec<Vec<Cell>>, String), String>;

    pub trait Handler: Send + Sync + 'static {
        fn simple(&self, _sql: &str) -> Result<String, String> {
            Ok("OK".to_string())
        }
        fn describe(&self, sql: &str) -> DescResult;
        fn execute(&self, sql: &str, params: &[Option<Vec<u8>>]) -> ExecResult;
    }

    pub struct MockPg {
        pub url: String,
        addr: std::net::SocketAddr,
        stop: Arc<AtomicBool>,
        join: Option<JoinHandle<()>>,
    }

    impl Drop for MockPg {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            let _ = TcpStream::connect(self.addr);
            if let Some(join) = self.join.take() {
                let _ = join.join();
            }
        }
    }

    pub fn spawn<H: Handler>(handler: H) -> MockPg {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_loop = stop.clone();
        let handler = Arc::new(handler);
        let join = std::thread::spawn(move || {
            while !stop_loop.load(Ordering::SeqCst) {
                let Ok((stream, _)) = listener.accept() else {
                    break;
                };
                if stop_loop.load(Ordering::SeqCst) {
                    break;
                }
                let handler = handler.clone();
                std::thread::spawn(move || serve_conn(stream, handler));
            }
        });
        MockPg {
            url: format!("postgres://postgres@127.0.0.1:{}/mock_test", addr.port()),
            addr,
            stop,
            join: Some(join),
        }
    }

    fn read_exact_opt(stream: &mut TcpStream, buf: &mut [u8]) -> bool {
        stream.read_exact(buf).is_ok()
    }

    fn read_startup(stream: &mut TcpStream) -> bool {
        loop {
            let mut hdr = [0u8; 4];
            if !read_exact_opt(stream, &mut hdr) {
                return false;
            }
            let len = u32::from_be_bytes(hdr) as usize;
            if len < 8 {
                return false;
            }
            let mut body = vec![0u8; len - 4];
            if !read_exact_opt(stream, &mut body) {
                return false;
            }
            let code = u32::from_be_bytes(body[..4].try_into().unwrap());
            if code == 80_877_103 {
                if stream.write_all(b"N").is_err() {
                    return false;
                }
                continue;
            }
            return true;
        }
    }

    fn send_msg(stream: &mut TcpStream, tag: u8, payload: &[u8]) -> std::io::Result<()> {
        stream.write_all(&[tag])?;
        stream.write_all(&((payload.len() + 4) as u32).to_be_bytes())?;
        stream.write_all(payload)
    }

    fn send_error(stream: &mut TcpStream, message: &str) -> std::io::Result<()> {
        let mut p = Vec::new();
        p.push(b'S');
        p.extend_from_slice(b"ERROR\0");
        p.push(b'C');
        p.extend_from_slice(b"XX000\0");
        p.push(b'M');
        p.extend_from_slice(message.as_bytes());
        p.push(0);
        p.push(0);
        send_msg(stream, b'E', &p)
    }

    fn send_command_complete(stream: &mut TcpStream, tag: &str) -> std::io::Result<()> {
        let mut p = tag.as_bytes().to_vec();
        p.push(0);
        send_msg(stream, b'C', &p)
    }

    fn send_ready(stream: &mut TcpStream, status: u8) -> std::io::Result<()> {
        send_msg(stream, b'Z', &[status])
    }

    fn read_cstr(buf: &[u8], pos: &mut usize) -> String {
        let start = *pos;
        while *pos < buf.len() && buf[*pos] != 0 {
            *pos += 1;
        }
        let s = String::from_utf8_lossy(&buf[start..*pos]).into_owned();
        if *pos < buf.len() {
            *pos += 1;
        }
        s
    }

    fn serve_conn<H: Handler>(mut stream: TcpStream, handler: Arc<H>) {
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
        if !read_startup(&mut stream) {
            return;
        }
        if send_msg(&mut stream, b'R', &0i32.to_be_bytes()).is_err()
            || send_msg(&mut stream, b'K', &[0, 0, 0, 1, 0, 0, 0, 1]).is_err()
            || send_ready(&mut stream, b'I').is_err()
        {
            return;
        }

        let mut prepared = std::collections::HashMap::<String, String>::new();
        let mut portals =
            std::collections::HashMap::<String, (String, Vec<Option<Vec<u8>>>)>::new();
        let mut tx_status = b'I';
        let mut skip_until_sync = false;

        loop {
            let mut tag = [0u8; 1];
            if !read_exact_opt(&mut stream, &mut tag) {
                break;
            }
            let mut len_bytes = [0u8; 4];
            if !read_exact_opt(&mut stream, &mut len_bytes) {
                break;
            }
            let len = u32::from_be_bytes(len_bytes) as usize;
            let mut payload = vec![0u8; len.saturating_sub(4)];
            if !read_exact_opt(&mut stream, &mut payload) {
                break;
            }

            if tag[0] == b'X' {
                break;
            }
            if skip_until_sync && tag[0] != b'S' {
                continue;
            }

            let res: std::io::Result<()> = (|| match tag[0] {
                b'Q' => {
                    let mut pos = 0;
                    let sql = read_cstr(&payload, &mut pos);
                    let trimmed = sql.trim();
                    match handler.simple(trimmed) {
                        Ok(ctag) => {
                            if trimmed.eq_ignore_ascii_case("BEGIN")
                                || trimmed
                                    .to_ascii_uppercase()
                                    .starts_with("START TRANSACTION")
                            {
                                tx_status = b'T';
                                send_command_complete(&mut stream, "BEGIN")?;
                            } else if trimmed.eq_ignore_ascii_case("COMMIT") {
                                tx_status = b'I';
                                send_command_complete(&mut stream, "COMMIT")?;
                            } else if trimmed.eq_ignore_ascii_case("ROLLBACK") {
                                tx_status = b'I';
                                send_command_complete(&mut stream, "ROLLBACK")?;
                            } else {
                                send_command_complete(&mut stream, &ctag)?;
                            }
                        }
                        Err(msg) => {
                            if tx_status == b'T' {
                                tx_status = b'E';
                            }
                            if trimmed.eq_ignore_ascii_case("COMMIT")
                                || trimmed.eq_ignore_ascii_case("ROLLBACK")
                            {
                                tx_status = b'I';
                            }
                            send_error(&mut stream, &msg)?;
                        }
                    }
                    send_ready(&mut stream, tx_status)
                }
                b'P' => {
                    let mut pos = 0;
                    let name = read_cstr(&payload, &mut pos);
                    let sql = read_cstr(&payload, &mut pos);
                    prepared.insert(name, sql);
                    send_msg(&mut stream, b'1', &[])
                }
                b'D' => {
                    let mut pos = 0;
                    let kind = payload[pos];
                    pos += 1;
                    let name = read_cstr(&payload, &mut pos);
                    let sql = if kind == b'S' {
                        prepared.get(&name).cloned().unwrap_or_default()
                    } else {
                        portals
                            .get(&name)
                            .map(|(s, _)| s.clone())
                            .unwrap_or_default()
                    };
                    match handler.describe(&sql) {
                        Ok((param_oids, cols)) => {
                            let mut p = Vec::new();
                            p.extend_from_slice(&(param_oids.len() as i16).to_be_bytes());
                            for oid in param_oids {
                                p.extend_from_slice(&oid.to_be_bytes());
                            }
                            send_msg(&mut stream, b't', &p)?;
                            if cols.is_empty() {
                                send_msg(&mut stream, b'n', &[])?;
                            } else {
                                let mut r = Vec::new();
                                r.extend_from_slice(&(cols.len() as i16).to_be_bytes());
                                for (cname, ctype) in cols {
                                    r.extend_from_slice(cname.as_bytes());
                                    r.push(0);
                                    r.extend_from_slice(&0i32.to_be_bytes());
                                    r.extend_from_slice(&0i16.to_be_bytes());
                                    r.extend_from_slice(&ctype.oid().to_be_bytes());
                                    r.extend_from_slice(&ctype.len().to_be_bytes());
                                    r.extend_from_slice(&(-1i32).to_be_bytes());
                                    r.extend_from_slice(&1i16.to_be_bytes());
                                }
                                send_msg(&mut stream, b'T', &r)?;
                            }
                        }
                        Err(msg) => {
                            skip_until_sync = true;
                            if tx_status == b'T' {
                                tx_status = b'E';
                            }
                            send_error(&mut stream, &msg)?;
                        }
                    }
                    Ok(())
                }
                b'B' => {
                    let mut pos = 0;
                    let portal = read_cstr(&payload, &mut pos);
                    let stmt = read_cstr(&payload, &mut pos);
                    let n_fmts = i16::from_be_bytes(payload[pos..pos + 2].try_into().unwrap());
                    pos += 2 + (n_fmts as usize) * 2;
                    let n_params = i16::from_be_bytes(payload[pos..pos + 2].try_into().unwrap());
                    pos += 2;
                    let mut params = Vec::with_capacity(n_params as usize);
                    for _ in 0..n_params {
                        let plen = i32::from_be_bytes(payload[pos..pos + 4].try_into().unwrap());
                        pos += 4;
                        if plen < 0 {
                            params.push(None);
                        } else {
                            let end = pos + plen as usize;
                            params.push(Some(payload[pos..end].to_vec()));
                            pos = end;
                        }
                    }
                    let sql = prepared.get(&stmt).cloned().unwrap_or_default();
                    portals.insert(portal, (sql, params));
                    send_msg(&mut stream, b'2', &[])
                }
                b'E' => {
                    let mut pos = 0;
                    let portal = read_cstr(&payload, &mut pos);
                    let (sql, params) = portals.get(&portal).cloned().unwrap_or_default();
                    match handler.execute(&sql, &params) {
                        Ok((rows, ctag)) => {
                            for row in rows {
                                let mut d = Vec::new();
                                d.extend_from_slice(&(row.len() as i16).to_be_bytes());
                                for cell in row {
                                    match cell {
                                        Cell::Null => d.extend_from_slice(&(-1i32).to_be_bytes()),
                                        Cell::Int4(v) => {
                                            d.extend_from_slice(&4i32.to_be_bytes());
                                            d.extend_from_slice(&v.to_be_bytes());
                                        }
                                        Cell::Bool(v) => {
                                            d.extend_from_slice(&1i32.to_be_bytes());
                                            d.push(u8::from(v));
                                        }
                                        Cell::Text(s) => {
                                            let bytes = s.as_bytes();
                                            d.extend_from_slice(
                                                &(bytes.len() as i32).to_be_bytes(),
                                            );
                                            d.extend_from_slice(bytes);
                                        }
                                    }
                                }
                                send_msg(&mut stream, b'D', &d)?;
                            }
                            send_command_complete(&mut stream, &ctag)?;
                        }
                        Err(msg) => {
                            skip_until_sync = true;
                            if tx_status == b'T' {
                                tx_status = b'E';
                            }
                            send_error(&mut stream, &msg)?;
                        }
                    }
                    Ok(())
                }
                b'C' => {
                    let mut pos = 0;
                    let kind = payload[pos];
                    pos += 1;
                    let name = read_cstr(&payload, &mut pos);
                    if kind == b'S' {
                        prepared.remove(&name);
                    } else {
                        portals.remove(&name);
                    }
                    send_msg(&mut stream, b'3', &[])
                }
                b'S' => {
                    skip_until_sync = false;
                    send_ready(&mut stream, tx_status)
                }
                _ => Ok(()),
            })();
            if res.is_err() {
                break;
            }
        }
    }
}

struct BackendMock {
    fail_simple_contains: Option<&'static str>,
    fail_exec_contains: Option<&'static str>,
    fail_exec_nth: Option<(&'static str, usize)>,
    bad_verb_color: bool,
    exec_hits: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    theme_ids: std::sync::Arc<Mutex<Vec<i32>>>,
    pat_hits: std::sync::atomic::AtomicUsize,
    snapshot: Mutex<String>,
}

impl Default for BackendMock {
    fn default() -> Self {
        Self {
            fail_simple_contains: None,
            fail_exec_contains: None,
            fail_exec_nth: None,
            bad_verb_color: false,
            exec_hits: std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            theme_ids: std::sync::Arc::new(Mutex::new(Vec::new())),
            pat_hits: std::sync::atomic::AtomicUsize::new(0),
            snapshot: Mutex::new(
                json!({
                    "exercises": [{"id": 1, "word": "tere", "translation": "hello", "ru": "привет", "tr": "merhaba", "difficulty": "Beginner"}],
                    "colors": [{"id": 1, "word": "punane", "translation": "red", "ru": "красный", "tr": "kırmızı", "swatch": "#e53935"}],
                    "verbs": [{"id": 1, "ma": "olema", "da": "olla", "n": "olen", "translation": "to be", "ru": "быть", "tr": "olmak", "highlight": "", "level": "A1"}],
                    "gradation": [{"id": 1, "grp": "T → D", "sg": "TOR[T]", "pl": "TOR[D]ID", "translation": "cake", "ru": "торт", "tr": "pasta"}],
                    "b1_themes": [{"id": 1, "theme": "Aeg", "translation": "Time", "ru": "Время", "tr": "Zaman"}],
                    "b1_words": [{"id": 1, "theme_id": 1, "word": "aeg", "translation": "time", "ru": "время", "tr": "zaman"}]
                })
                .to_string(),
            ),
        }
    }
}

impl mock_pg::Handler for BackendMock {
    fn simple(&self, sql: &str) -> Result<String, String> {
        if let Some(pat) = self.fail_simple_contains {
            if sql.contains(pat) {
                return Err(format!("mock simple error on {pat}"));
            }
        }
        Ok("OK".to_string())
    }

    fn describe(&self, sql: &str) -> mock_pg::DescResult {
        use mock_pg::ColType::*;
        if sql.contains("INSERT INTO exercises") {
            Ok((vec![23, 25, 25, 25, 25, 25], vec![]))
        } else if sql.contains("INSERT INTO colors") {
            Ok((vec![23, 25, 25, 25, 25, 25], vec![]))
        } else if sql.contains("INSERT INTO verbs") {
            Ok((
                vec![23, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 25],
                vec![],
            ))
        } else if sql.contains("INSERT INTO gradation") {
            Ok((vec![23, 25, 25, 25, 25, 25, 25, 25], vec![]))
        } else if sql.contains("INSERT INTO b1_themes") {
            Ok((vec![23, 25, 25, 25, 25], vec![]))
        } else if sql.contains("INSERT INTO b1_words") {
            Ok((vec![23, 25, 25, 25, 25], vec![]))
        } else if sql.contains("json_build_object") {
            Ok((vec![], vec![("json_build_object", Text)]))
        } else if sql.contains("FROM exercises") {
            Ok((
                vec![],
                vec![
                    ("id", Int4),
                    ("word", Text),
                    ("translation", Text),
                    ("ru", Text),
                    ("tr", Text),
                    ("difficulty", Text),
                ],
            ))
        } else if sql.contains("FROM colors") {
            Ok((
                vec![],
                vec![
                    ("id", Int4),
                    ("word", Text),
                    ("translation", Text),
                    ("ru", Text),
                    ("tr", Text),
                    ("swatch", Text),
                ],
            ))
        } else if sql.contains("FROM verbs") {
            Ok((
                vec![],
                vec![
                    ("id", Int4),
                    ("ma", Text),
                    ("da", Text),
                    ("n", Text),
                    ("translation", Text),
                    ("ru", Text),
                    ("tr", Text),
                    ("highlight", Text),
                    ("picture", Text),
                    ("ma_color", Text),
                    ("da_color", Text),
                    ("n_color", Text),
                    ("level", Text),
                ],
            ))
        } else if sql.contains("FROM gradation") {
            Ok((
                vec![],
                vec![
                    ("id", Int4),
                    ("grp", Text),
                    ("sg", Text),
                    ("pl", Text),
                    ("translation", Text),
                    ("ru", Text),
                    ("tr", Text),
                    ("picture", Text),
                ],
            ))
        } else if sql.contains("FROM b1_themes") {
            Ok((
                vec![],
                vec![
                    ("id", Int4),
                    ("theme", Text),
                    ("ru", Text),
                    ("translation", Text),
                    ("tr", Text),
                ],
            ))
        } else if sql.contains("FROM b1_words") {
            Ok((
                vec![],
                vec![
                    ("id", Int4),
                    ("theme_id", Int4),
                    ("word", Text),
                    ("translation", Text),
                    ("ru", Text),
                    ("tr", Text),
                ],
            ))
        } else if sql.contains("INSERT INTO word_progress") {
            Ok((
                vec![25, 23],
                vec![
                    ("word", Text),
                    ("correct_count", Int4),
                    ("wrong_count", Int4),
                    ("streak", Int4),
                    ("last_correct_at", Text),
                    ("last_answered_at", Text),
                ],
            ))
        } else if sql.contains("FROM word_progress") {
            Ok((
                vec![],
                vec![
                    ("word", Text),
                    ("correct_count", Int4),
                    ("wrong_count", Int4),
                    ("streak", Int4),
                    ("last_correct_at", Text),
                    ("last_answered_at", Text),
                ],
            ))
        } else if sql.contains("INSERT INTO answers") {
            Ok((vec![25, 25, 16], vec![]))
        } else if sql.contains("DELETE FROM answers") {
            Ok((vec![], vec![]))
        } else if sql.contains("FROM answers") {
            Ok((
                vec![25, 20],
                vec![
                    ("word", Text),
                    ("answer", Text),
                    ("correct", Bool),
                    ("answered_at", Text),
                ],
            ))
        } else {
            Ok((vec![], vec![]))
        }
    }

    fn execute(&self, sql: &str, params: &[Option<Vec<u8>>]) -> mock_pg::ExecResult {
        use mock_pg::Cell::*;
        self.exec_hits
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if let Some(pat) = self.fail_exec_contains {
            if sql.contains(pat) {
                return Err(format!("mock exec error on {pat}"));
            }
        }
        if let Some((pat, target_nth)) = self.fail_exec_nth {
            if sql.contains(pat) {
                let count = self
                    .pat_hits
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                    + 1;
                if count == target_nth {
                    return Err(format!("mock exec error #{target_nth} on {pat}"));
                }
            }
        }

        if sql.contains("json_build_object") {
            let snap = self.snapshot.lock().unwrap().clone();
            Ok((vec![vec![Text(snap)]], "SELECT 1".into()))
        } else if sql.contains("FROM exercises") {
            Ok((
                vec![vec![
                    Int4(1),
                    Text("Tere".into()),
                    Text("Hello".into()),
                    Text("Привет".into()),
                    Text("Merhaba".into()),
                    Text("Beginner".into()),
                ]],
                "SELECT 1".into(),
            ))
        } else if sql.contains("FROM colors") {
            Ok((
                vec![vec![
                    Int4(1),
                    Text("punane".into()),
                    Text("red".into()),
                    Text("красный".into()),
                    Text("kırmızı".into()),
                    Text("#e53935".into()),
                ]],
                "SELECT 1".into(),
            ))
        } else if sql.contains("FROM verbs") {
            Ok((
                vec![
                    vec![
                        Int4(1),
                        Text("olema".into()),
                        Text("olla".into()),
                        Text("olen".into()),
                        Text("to be".into()),
                        Text("быть".into()),
                        Text("olmak".into()),
                        Text("".into()),
                        Null,
                        Null,
                        Null,
                        Null,
                        Text("A1".into()),
                    ],
                    vec![
                        Int4(2),
                        Text("pakkuma".into()),
                        Text("pakkuda".into()),
                        Text("pakun".into()),
                        Text("to offer".into()),
                        Text("предлагать".into()),
                        Text("teklif etmek".into()),
                        Text("forms".into()),
                        Text("🍰".into()),
                        Text(if self.bad_verb_color { "purple" } else { "green" }.into()),
                        Text("green".into()),
                        Text("green".into()),
                        Text("A1".into()),
                    ],
                ],
                "SELECT 2".into(),
            ))
        } else if sql.contains("FROM gradation") {
            Ok((
                vec![
                    vec![
                        Int4(1),
                        Text(GROUP_CONSONANT.into()),
                        Text("TOR[T]".into()),
                        Text("TOR[D]ID".into()),
                        Text("cake".into()),
                        Text("торт".into()),
                        Text("pasta".into()),
                        Text("🎂".into()),
                    ],
                    vec![
                        Int4(2),
                        Text(GROUP_LOSS.into()),
                        Text("TUBA".into()),
                        Text("TOAD".into()),
                        Text("room".into()),
                        Text("комната".into()),
                        Text("oda".into()),
                        Null,
                    ],
                ],
                "SELECT 2".into(),
            ))
        } else if sql.contains("FROM b1_themes") {
            Ok((
                vec![
                    vec![
                        Int4(1),
                        Text("Aeg".into()),
                        Text("Время".into()),
                        Text("Time".into()),
                        Text("Zaman".into()),
                    ],
                    vec![
                        Int4(2),
                        Text("Tyhi".into()),
                        Text("Пусто".into()),
                        Text("Empty".into()),
                        Text("Boş".into()),
                    ],
                ],
                "SELECT 2".into(),
            ))
        } else if sql.contains("FROM b1_words") {
            Ok((
                vec![vec![
                    Int4(1),
                    Int4(1),
                    Text("aeg".into()),
                    Text("time".into()),
                    Text("время".into()),
                    Text("zaman".into()),
                ]],
                "SELECT 1".into(),
            ))
        } else if sql.contains("INSERT INTO word_progress") {
            let word = params
                .first()
                .and_then(|p| p.as_ref())
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or_default();
            let flag = params
                .get(1)
                .and_then(|p| p.as_ref())
                .and_then(|b| b.get(..4))
                .map(|b| i32::from_be_bytes(b.try_into().unwrap()))
                .unwrap_or(0);
            let last_correct = if flag == 1 {
                Text("2026-01-01T00:00:00Z".into())
            } else {
                Null
            };
            Ok((
                vec![vec![
                    Text(word),
                    Int4(flag),
                    Int4(1 - flag),
                    Int4(flag),
                    last_correct,
                    Text("2026-01-01T00:00:00Z".into()),
                ]],
                "INSERT 0 1".into(),
            ))
        } else if sql.contains("FROM word_progress") {
            Ok((
                vec![vec![
                    Text("tere".into()),
                    Int4(3),
                    Int4(1),
                    Int4(2),
                    Text("2026-01-01T00:00:00Z".into()),
                    Text("2026-01-01T00:01:00Z".into()),
                ]],
                "SELECT 1".into(),
            ))
        } else if sql.contains("FROM answers") {
            let word = params
                .first()
                .and_then(|p| p.as_ref())
                .map(|b| String::from_utf8_lossy(b).into_owned())
                .unwrap_or_else(|| "tere".into());
            Ok((
                vec![vec![
                    Text(word),
                    Text("tere".into()),
                    Bool(true),
                    Text("2026-01-01T00:00:00Z".into()),
                ]],
                "SELECT 1".into(),
            ))
        } else if sql.contains("INSERT") {
            if sql.contains("INSERT INTO b1_themes") {
                if let Some(id_bytes) = params.first().and_then(|p| p.as_ref()).and_then(|b| b.get(..4)) {
                    let id = i32::from_be_bytes(id_bytes.try_into().unwrap());
                    self.theme_ids.lock().unwrap().push(id);
                }
            }
            Ok((vec![], "INSERT 0 1".into()))
        } else if sql.contains("DELETE") {
            Ok((vec![], "DELETE 0".into()))
        } else {
            Ok((vec![], "OK".into()))
        }
    }
}

#[actix_web::test]
async fn init_schema_succeeds_and_reports_second_batch_error() {
    let ok_pg = mock_pg::spawn(BackendMock::default());
    let pool = pool_for(&ok_pg.url).unwrap();
    init_schema(&pool).await.unwrap();

    for pat in [
        "CREATE TABLE IF NOT EXISTS word_progress",
        "CREATE TABLE IF NOT EXISTS exercises",
    ] {
        let fail_pg = mock_pg::spawn(BackendMock {
            fail_simple_contains: Some(pat),
            ..Default::default()
        });
        let pool = pool_for(&fail_pg.url).unwrap();
        assert!(init_schema(&pool).await.is_err());
    }
}

#[actix_web::test]
async fn seed_dictionary_populates_all_tables_and_handles_step_failures() {
    let mock = BackendMock::default();
    let theme_ids = mock.theme_ids.clone();
    let pg = mock_pg::spawn(mock);
    let pool = pool_for(&pg.url).unwrap();
    seed_dictionary(&pool).await.unwrap();
    let inserted_themes = theme_ids.lock().unwrap().clone();
    assert_eq!(inserted_themes.first().copied(), Some(1));
    assert_eq!(inserted_themes.get(1).copied(), Some(2));

    let b1_verbs: B1VerbsCatalog = serde_json::from_str(B1_VERBS_JSON).unwrap();
    let expected_verbs = VERBS.len() + b1_verbs.verbs.len();
    let vocab: B1Vocabulary = serde_json::from_str(B1_VOCABULARY_JSON).unwrap();

    for fail_pat in [
        "START TRANSACTION",
        "TRUNCATE",
        "COMMIT",
        "INSERT INTO exercises",
        "INSERT INTO colors",
        "INSERT INTO gradation",
        "INSERT INTO b1_themes",
        "INSERT INTO b1_words",
    ] {
        let mut mock = BackendMock::default();
        if matches!(fail_pat, "START TRANSACTION" | "TRUNCATE" | "COMMIT") {
            mock.fail_simple_contains = Some(fail_pat);
        } else {
            mock.fail_exec_contains = Some(fail_pat);
        }
        let fail_pg = mock_pg::spawn(mock);
        let pool = pool_for(&fail_pg.url).unwrap();
        assert!(
            seed_dictionary(&pool).await.is_err(),
            "ошибка в {fail_pat} должна возвращаться"
        );
    }

    for nth in [1, VERBS.len() + 1] {
        let mut mock = BackendMock::default();
        mock.fail_exec_nth = Some(("INSERT INTO verbs", nth));
        let fail_pg = mock_pg::spawn(mock);
        let pool = pool_for(&fail_pg.url).unwrap();
        assert!(seed_dictionary(&pool).await.is_err());
    }
    assert!(expected_verbs > VERBS.len());
    assert!(!vocab.themes.is_empty());
}

#[actix_web::test]
async fn dictionary_and_progress_endpoints_work_with_mock_db_and_report_errors() {
    let pg = mock_pg::spawn(BackendMock::default());
    let pool = pool_for(&pg.url).unwrap();

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::get().uri("/exercises"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ex: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(ex[0]["word"], "Tere");

    let (status, body) = send(pool.clone(), actix_test::TestRequest::get().uri("/colors")).await;
    assert_eq!(status, StatusCode::OK);
    let colors: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(colors[0]["picture"], "#e53935");

    let (status, body) = send(pool.clone(), actix_test::TestRequest::get().uri("/verbs")).await;
    assert_eq!(status, StatusCode::OK);
    let verbs: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(verbs.len(), 2);
    assert_eq!(verbs[0]["picture"], Value::Null);
    assert_eq!(verbs[1]["ma_color"], "green");

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::get().uri("/gradation"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let grad: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(grad[0]["picture"], "🎂");
    assert_eq!(grad[1]["picture"], Value::Null);

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::get().uri("/vocabulary"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let vocab: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(vocab["themes"][0]["words"].as_array().unwrap().len(), 1);
    assert_eq!(vocab["themes"][1]["words"].as_array().unwrap().len(), 0);

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::get().uri("/progress"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let prog: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(prog[0]["word"], "tere");

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::get().uri("/answers?word=%20Kass%20&limit=5000"),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ans: Vec<Value> = serde_json::from_str(&body).unwrap();
    assert_eq!(ans[0]["word"], "kass");
    assert_eq!(ans[0]["correct"], true);

    let (status, _) = send(pool, actix_test::TestRequest::get().uri("/answers")).await;
    assert_eq!(status, StatusCode::OK);

    for (uri, fail_pat) in [
        ("/exercises", "FROM exercises"),
        ("/colors", "FROM colors"),
        ("/verbs", "FROM verbs"),
        ("/gradation", "FROM gradation"),
        ("/vocabulary", "FROM b1_themes"),
        ("/vocabulary", "FROM b1_words"),
        ("/progress", "FROM word_progress"),
        ("/answers", "FROM answers"),
    ] {
        let fail_pg = mock_pg::spawn(BackendMock {
            fail_exec_contains: Some(fail_pat),
            ..Default::default()
        });
        let fail_pool = pool_for(&fail_pg.url).unwrap();
        let (status, _) = send(fail_pool, actix_test::TestRequest::get().uri(uri)).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "uri={uri}");
    }

    let bad_color_pg = mock_pg::spawn(BackendMock {
        bad_verb_color: true,
        ..Default::default()
    });
    let bad_color_pool = pool_for(&bad_color_pg.url).unwrap();
    let (status, _) = send(bad_color_pool, actix_test::TestRequest::get().uri("/verbs")).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
}

#[actix_web::test]
async fn record_answer_handles_origin_rate_limit_validation_and_db_paths() {
    let pg = mock_pg::spawn(BackendMock::default());
    let pool = pool_for(&pg.url).unwrap();

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::post()
            .uri("/progress")
            .insert_header(("origin", "https://evil.example"))
            .set_json(json!({"word": "tere", "correct": true})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body, "invalid origin");

    let (status, body) = send(
        pool.clone(),
        actix_test::TestRequest::post()
            .uri("/progress")
            .insert_header(("origin", "https://ee.hara.center"))
            .insert_header(("x-real-ip", "198.51.100.201"))
            .set_json(json!({"word": "   ", "correct": false})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body, "word is empty");

    for (correct, expected_last) in [(true, true), (false, false)] {
        let (status, body) = send(
            pool.clone(),
            actix_test::TestRequest::post()
                .uri("/progress")
                .insert_header(("origin", "https://ee.hara.center"))
                .insert_header(("x-real-ip", "198.51.100.201"))
                .set_json(json!({"word": " Tere ", "correct": correct, "answer": " tere "})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let parsed: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(parsed["word"], "tere");
        assert_eq!(parsed["last_correct_at"].is_string(), expected_last);
    }

    // Игнорируемая ошибка DELETE FROM answers всё равно завершает транзакцию 200 OK.
    let del_fail_pg = mock_pg::spawn(BackendMock {
        fail_exec_contains: Some("DELETE FROM answers"),
        ..Default::default()
    });
    let (status, _) = send(
        pool_for(&del_fail_pg.url).unwrap(),
        actix_test::TestRequest::post()
            .uri("/progress")
            .insert_header(("x-real-ip", "198.51.100.202"))
            .set_json(json!({"word": "tere", "correct": true})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Ошибки START TRANSACTION, UPSERT, INSERT и COMMIT возвращают 500.
    for (simple_fail, exec_fail) in [
        (Some("START TRANSACTION"), None),
        (None, Some("INSERT INTO word_progress")),
        (None, Some("INSERT INTO answers")),
        (Some("COMMIT"), None),
    ] {
        let fail_pg = mock_pg::spawn(BackendMock {
            fail_simple_contains: simple_fail,
            fail_exec_contains: exec_fail,
            ..Default::default()
        });
        let (status, _) = send(
            pool_for(&fail_pg.url).unwrap(),
            actix_test::TestRequest::post()
                .uri("/progress")
                .insert_header(("x-real-ip", "198.51.100.203"))
                .set_json(json!({"word": "tere", "correct": true})),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    }

    // Превышение лимита 120 запросов в минуту возвращает 429.
    for _ in 0..PROGRESS_RATE_MAX_REQUESTS {
        let (status, _) = send(
            pool.clone(),
            actix_test::TestRequest::post()
                .uri("/progress")
                .insert_header(("x-real-ip", "198.51.100.250"))
                .set_json(json!({"word": "tere", "correct": true})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }
    let (status, body) = send(
        pool,
        actix_test::TestRequest::post()
            .uri("/progress")
            .insert_header(("x-real-ip", "198.51.100.250"))
            .set_json(json!({"word": "tere", "correct": true})),
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body, "rate limit exceeded");
}

#[actix_web::test]
async fn run_executes_seed_and_serve_and_rejects_bad_bind() {
    let pg = mock_pg::spawn(BackendMock::default());
    let pool = pool_for(&pg.url).unwrap();

    assert!(matches!(Command::from(None), Command::Serve));
    assert!(matches!(Command::from(Some("seed")), Command::Seed));

    run(pool.clone(), Command::Seed, "127.0.0.1:0")
        .await
        .unwrap();

    assert!(run(pool.clone(), Command::Serve, "invalid-bind-address")
        .await
        .is_err());

    let timed_out = tokio::time::timeout(
        Duration::from_millis(150),
        run(pool, Command::Serve, "127.0.0.1:0"),
    )
    .await;
    assert!(timed_out.is_err());
}

static PDF_TEST_LOCK: Mutex<()> = Mutex::new(());

struct EnvRestore {
    key: &'static str,
    prev: Option<std::ffi::OsString>,
}

impl EnvRestore {
    fn set(key: &'static str, val: Option<&std::ffi::OsStr>) -> Self {
        let prev = std::env::var_os(key);
        match val {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
        Self { key, prev }
    }
}

impl Drop for EnvRestore {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.key, v),
            None => std::env::remove_var(self.key),
        }
    }
}

fn write_executable_script(dir: &std::path::Path, name: &str, body: &str) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    let mut perms = std::fs::metadata(&path).unwrap().permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&path, perms).unwrap();
    path
}

#[actix_web::test]
async fn dictionary_pdf_covers_cache_busy_errors_and_timeout() {
    let _lock = PDF_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let dir = tempfile::tempdir().unwrap();

    // 1. Ошибка snapshot (query_one возвращает PG error) -> 503.
    let fail_pg = mock_pg::spawn(BackendMock {
        fail_exec_contains: Some("json_build_object"),
        ..Default::default()
    });
    let app = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(pool_for(&fail_pg.url).unwrap()))
            .configure(configure),
    )
    .await;
    let resp = actix_test::call_service(
        &app,
        actix_test::TestRequest::get()
            .uri("/dictionary.pdf")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);

    // 2. Реальный typst (если установлен): рендер inline, затем attachment из кэша.
    let mock = BackendMock::default();
    let uniq_snap = json!({
        "exercises": [{"id": 1, "word": "tere-cov", "translation": "hello", "ru": "привет", "tr": "merhaba", "difficulty": "Beginner"}],
        "colors": [{"id": 1, "word": "punane", "translation": "red", "ru": "красный", "tr": "kırmızı", "swatch": "#e53935"}],
        "verbs": [{"id": 1, "ma": "olema", "da": "olla", "n": "olen", "translation": "to be", "ru": "быть", "tr": "olmak", "highlight": "", "level": "A1"}],
        "gradation": [{"id": 1, "grp": "T → D", "sg": "TOR[T]", "pl": "TOR[D]ID", "translation": "cake", "ru": "торт", "tr": "pasta"}],
        "b1_themes": [{"id": 1, "theme": "Aeg", "translation": "Time", "ru": "Время", "tr": "Zaman"}],
        "b1_words": [{"id": 1, "theme_id": 1, "word": "aeg", "translation": "time", "ru": "время", "tr": "zaman"}]
    })
    .to_string();
    *mock.snapshot.lock().unwrap() = uniq_snap.clone();
    let pg = mock_pg::spawn(mock);
    let pool = pool_for(&pg.url).unwrap();

    let typst_ok = std::process::Command::new("typst")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    let fallback_ok = write_executable_script(
        dir.path(),
        "typst_ok.sh",
        "printf '%s\\n' '%PDF-1.4' > dictionary.pdf",
    );
    let _typst_guard = if typst_ok {
        EnvRestore::set("EESTI_TYPST_BIN", None)
    } else {
        EnvRestore::set("EESTI_TYPST_BIN", Some(fallback_ok.as_os_str()))
    };

    let app = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .configure(configure),
    )
    .await;
    let resp = actix_test::call_service(
        &app,
        actix_test::TestRequest::get()
            .uri("/dictionary.pdf")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers().get("content-disposition").unwrap(),
        "inline; filename=\"eesti-sonastik.pdf\""
    );
    assert!(actix_test::read_body(resp).await.starts_with(b"%PDF-"));

    // Кэш-хит: даже при сломанном EESTI_TYPST_BIN второй запрос отдаёт PDF с attachment.
    let _missing = EnvRestore::set(
        "EESTI_TYPST_BIN",
        Some(std::ffi::OsStr::new("/nonexistent/typst-bin")),
    );
    let resp = actix_test::call_service(
        &app,
        actix_test::TestRequest::get()
            .uri("/dictionary.pdf?download=1")
            .to_request(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers().get("content-disposition").unwrap(),
        "attachment; filename=\"eesti-sonastik.pdf\""
    );
    drop(_missing);
    drop(_typst_guard);

    // 3. Несуществующий бинарник -> 500.
    let bad_snap = |tag: &str| {
        format!(
            r#"{{"exercises":[{{"id":1,"word":"{tag}","translation":"t","ru":"r","tr":"x","difficulty":"Beginner"}}],"colors":[],"verbs":[],"gradation":[],"b1_themes":[],"b1_words":[]}}"#
        )
    };
    let mock_err = BackendMock::default();
    *mock_err.snapshot.lock().unwrap() = bad_snap("missing-bin");
    let pg_err = mock_pg::spawn(mock_err);
    let app_err = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(pool_for(&pg_err.url).unwrap()))
            .configure(configure),
    )
    .await;
    {
        let _g = EnvRestore::set(
            "EESTI_TYPST_BIN",
            Some(std::ffi::OsStr::new("/nonexistent/typst-bin")),
        );
        let resp = actix_test::call_service(
            &app_err,
            actix_test::TestRequest::get()
                .uri("/dictionary.pdf")
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    // 4. Ненулевой код возврата typst -> 500.
    let exit_fail = write_executable_script(dir.path(), "exit_fail.sh", "exit 1");
    let mock_exit = BackendMock::default();
    *mock_exit.snapshot.lock().unwrap() = bad_snap("exit-fail");
    let pg_exit = mock_pg::spawn(mock_exit);
    let app_exit = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(pool_for(&pg_exit.url).unwrap()))
            .configure(configure),
    )
    .await;
    {
        let _g = EnvRestore::set("EESTI_TYPST_BIN", Some(exit_fail.as_os_str()));
        let resp = actix_test::call_service(
            &app_exit,
            actix_test::TestRequest::get()
                .uri("/dictionary.pdf")
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    // 5. Некорректный файл (без %PDF-) и отсутствие выходного файла -> 500.
    for (name, script_body, snap_tag) in [
        (
            "bad_pdf.sh",
            "printf 'NOT_A_PDF' > dictionary.pdf",
            "bad-pdf",
        ),
        ("no_pdf.sh", "exit 0", "no-pdf"),
    ] {
        let script = write_executable_script(dir.path(), name, script_body);
        let mock_bad = BackendMock::default();
        *mock_bad.snapshot.lock().unwrap() = bad_snap(snap_tag);
        let pg_bad = mock_pg::spawn(mock_bad);
        let app_bad = actix_test::init_service(
            App::new()
                .app_data(web::Data::new(pool_for(&pg_bad.url).unwrap()))
                .configure(configure),
        )
        .await;
        {
            let _g = EnvRestore::set("EESTI_TYPST_BIN", Some(script.as_os_str()));
            let resp = actix_test::call_service(
                &app_bad,
                actix_test::TestRequest::get()
                    .uri("/dictionary.pdf")
                    .to_request(),
            )
            .await;
            assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        }
    }

    // Отравленный Mutex ограничителя восстанавливается через unwrap_or_else.
    let poisoned = Mutex::new(HashMap::new());
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = poisoned.lock().unwrap();
        panic!("poison");
    }));
    assert!(allow_progress_request_at(
        &poisoned,
        ClientRateKey::from_ip("1.2.3.4".parse().unwrap()),
        Instant::now(),
        2
    ));

    // 6. Занятые слоты (503 Retry-After: 5) и повторная проверка кэша под BUILD_LOCK.
    let gate_file = dir.path().join("release");
    let started_dir = dir.path().join("started");
    std::fs::create_dir(&started_dir).unwrap();
    let gate_script = write_executable_script(
        dir.path(),
        "gate.sh",
        &format!(
            "mktemp \"{}/s.XXXXXX\" >/dev/null\nwhile [ ! -f \"{}\" ]; do sleep 0.02; done\nprintf '%s\\n' '%PDF-1.4' > dictionary.pdf",
            started_dir.display(),
            gate_file.display()
        ),
    );
    let mock_gate = BackendMock::default();
    *mock_gate.snapshot.lock().unwrap() = bad_snap("gate-1");
    let pg_gate = mock_pg::spawn(mock_gate);
    let pool_gate = pool_for(&pg_gate.url).unwrap();
    let spawn_pdf_server = |pool: Pool| {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let addr = format!("127.0.0.1:{port}");
        let srv = server(pool, &addr).unwrap();
        let handle = srv.handle();
        actix_web::rt::spawn(srv);
        (format!("http://{addr}/dictionary.pdf"), handle)
    };
    let http = reqwest::Client::new();
    {
        let _g = EnvRestore::set("EESTI_TYPST_BIN", Some(gate_script.as_os_str()));
        let (url1, h1) = spawn_pdf_server(pool_gate.clone());

        let fut1 = tokio::spawn(http.get(&url1).send());
        while std::fs::read_dir(&started_dir).unwrap().count() < 1 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        // Второй запрос с другим снимком занимает второй слот и ждёт BUILD_LOCK.
        let mock_gate2 = BackendMock::default();
        let hits2 = mock_gate2.exec_hits.clone();
        *mock_gate2.snapshot.lock().unwrap() = bad_snap("gate-2");
        let pg_gate2 = mock_pg::spawn(mock_gate2);
        let (url2, h2) = spawn_pdf_server(pool_for(&pg_gate2.url).unwrap());
        let fut2 = tokio::spawn(http.get(&url2).send());
        while hits2.load(std::sync::atomic::Ordering::SeqCst) < 1 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;

        // Третий запрос видит занятые 2 слота -> 503 Retry-After: 5.
        let mock_gate3 = BackendMock::default();
        *mock_gate3.snapshot.lock().unwrap() = bad_snap("gate-3");
        let pg_gate3 = mock_pg::spawn(mock_gate3);
        let (url3, h3) = spawn_pdf_server(pool_for(&pg_gate3.url).unwrap());
        let resp3 = http.get(&url3).send().await.unwrap();
        assert_eq!(resp3.status(), reqwest::StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(resp3.headers().get("retry-after").unwrap(), "5");

        std::fs::write(&gate_file, "go").unwrap();
        assert_eq!(
            fut1.await.unwrap().unwrap().status(),
            reqwest::StatusCode::OK
        );
        assert_eq!(
            fut2.await.unwrap().unwrap().status(),
            reqwest::StatusCode::OK
        );
        h1.stop(true).await;
        h2.stop(true).await;
        h3.stop(true).await;
    }

    // Двойная проверка кэша внутри BUILD_LOCK при одинаковом снимке.
    std::fs::remove_file(&gate_file).unwrap();
    let started_before = std::fs::read_dir(&started_dir).unwrap().count();
    let mock_dup = BackendMock::default();
    let hits_dup = mock_dup.exec_hits.clone();
    *mock_dup.snapshot.lock().unwrap() = bad_snap("dup-lock");
    let pg_dup = mock_pg::spawn(mock_dup);
    {
        let _g = EnvRestore::set("EESTI_TYPST_BIN", Some(gate_script.as_os_str()));
        let (url_dup, h_dup) = spawn_pdf_server(pool_for(&pg_dup.url).unwrap());
        let fut_a = tokio::spawn(http.get(&url_dup).send());
        while std::fs::read_dir(&started_dir).unwrap().count() <= started_before {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let fut_b = tokio::spawn(http.get(&url_dup).send());
        while hits_dup.load(std::sync::atomic::Ordering::SeqCst) < 2 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        std::fs::write(&gate_file, "go").unwrap();
        assert_eq!(
            fut_a.await.unwrap().unwrap().status(),
            reqwest::StatusCode::OK
        );
        assert_eq!(
            fut_b.await.unwrap().unwrap().status(),
            reqwest::StatusCode::OK
        );
        h_dup.stop(true).await;
    }

    // 7. Таймаут рендера (> 20 с) -> 504 Gateway Timeout.
    let slow_script = write_executable_script(dir.path(), "slow.sh", "exec sleep 25");
    let mock_slow = BackendMock::default();
    *mock_slow.snapshot.lock().unwrap() = bad_snap("timeout-snap");
    let pg_slow = mock_pg::spawn(mock_slow);
    let app_slow = actix_test::init_service(
        App::new()
            .app_data(web::Data::new(pool_for(&pg_slow.url).unwrap()))
            .configure(configure),
    )
    .await;
    {
        let _g = EnvRestore::set("EESTI_TYPST_BIN", Some(slow_script.as_os_str()));
        let resp = actix_test::call_service(
            &app_slow,
            actix_test::TestRequest::get()
                .uri("/dictionary.pdf")
                .to_request(),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::GATEWAY_TIMEOUT);
    }
}
