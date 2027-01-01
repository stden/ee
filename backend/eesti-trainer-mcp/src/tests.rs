use super::*;
use eesti_trainer_core::schema::CREATE_DICTIONARY;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::io::AsyncReadExt;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

// Тесты с базой идут по одному и работают с id от 9000: остальной словарь не трогают.
static DB_LOCK: Mutex<()> = Mutex::new(());

// ---------- фейковый API: отвечает по путям и запоминает запросы ----------

#[derive(Clone)]
struct Api {
    url: String,
    // (метод, путь с query, тело запроса)
    requests: Arc<Mutex<Vec<(String, String, String)>>>,
}

impl Api {
    fn requests(&self) -> Vec<(String, String, String)> {
        self.requests.lock().unwrap().clone()
    }
}

// Читает запрос целиком: заголовки до пустой строки и тело по Content-Length.
async fn read_request(socket: &mut TcpStream) -> (String, String, String) {
    let mut buffer = Vec::new();
    let head_end = loop {
        if let Some(position) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
            break position + 4;
        }
        let mut chunk = [0u8; 1024];
        let read = socket.read(&mut chunk).await.unwrap();
        if read == 0 {
            break buffer.len();
        }
        buffer.extend_from_slice(&chunk[..read]);
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).into_owned();
    let mut request_line = head.lines().next().unwrap_or_default().split_whitespace();
    let method = request_line.next().unwrap_or_default().to_string();
    let path = request_line.next().unwrap_or_default().to_string();
    let length: usize = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            name.trim()
                .eq_ignore_ascii_case("content-length")
                .then(|| value.trim().parse().unwrap_or(0))
        })
        .unwrap_or(0);
    while buffer.len() < head_end + length {
        let mut chunk = [0u8; 1024];
        let read = socket.read(&mut chunk).await.unwrap();
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
    }
    let end = (head_end + length).min(buffer.len());
    (
        method,
        path,
        String::from_utf8_lossy(&buffer[head_end..end]).into_owned(),
    )
}

// Ответ по пути без query; POST /progress принимается, а слово "broken" получает 500.
fn answer(
    method: &str,
    path: &str,
    body: &str,
    routes: &[(String, String)],
) -> (&'static str, String) {
    if method == "POST" && path == "/progress" {
        if body.contains("\"broken\"") {
            return (
                "500 Internal Server Error",
                r#"{"error":"сбой"}"#.to_string(),
            );
        }
        return ("200 OK", r#"{"ok":true}"#.to_string());
    }
    let bare = path.split('?').next().unwrap_or_default();
    match routes.iter().find(|(route, _)| route == bare) {
        Some((_, response)) => ("200 OK", response.clone()),
        None => (
            "404 Not Found",
            r#"{"error":"нет такого пути"}"#.to_string(),
        ),
    }
}

async fn fake_api(routes: &[(&str, &str)]) -> Api {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let routes: Vec<(String, String)> = routes
        .iter()
        .map(|(path, body)| (path.to_string(), body.to_string()))
        .collect();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let api = Api {
        url,
        requests: requests.clone(),
    };
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let routes = routes.clone();
            let requests = requests.clone();
            tokio::spawn(async move {
                let (method, path, body) = read_request(&mut socket).await;
                let (status, response) = answer(&method, &path, &body, &routes);
                requests.lock().unwrap().push((method, path, body));
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
                    response.len()
                );
                socket.write_all(reply.as_bytes()).await.unwrap();
                socket.shutdown().await.unwrap();
            });
        }
    });
    api
}

fn tools_for(api_url: &str, db_url: Option<&str>) -> TrainerTools {
    TrainerTools::new(api_url.to_string(), db_url.map(str::to_string))
}

// Текст результата инструмента как JSON: инструменты отдают его одним текстовым блоком.
fn text_of(result: CallToolResult) -> Value {
    let json = serde_json::to_value(&result).unwrap();
    serde_json::from_str(json["content"][0]["text"].as_str().unwrap()).unwrap()
}

// Словарь B1 для тестов: две темы, в первой — выученное слово.
const VOCABULARY: &str = r#"{"themes":[
    {"theme":"A","ru":"а","en":"a","words":[{"word":"Kass","en":"cat","ru":"кот"},{"word":"koer","en":"dog","ru":"собака","tr":"köpek"}]},
    {"theme":"B","ru":"б","en":"b","words":[{"word":"auto","en":"car","ru":"машина"},{"word":"broken","en":"broken","ru":"сломан"}]}
]}"#;

// ---------- чистые функции ----------

#[test]
fn url_encoding_escapes_everything_but_plain_characters() {
    assert_eq!(urlencoding("lugema-1_x.~"), "lugema-1_x.~");
    assert_eq!(urlencoding("lugema x/ü"), "lugema%20x%2F%C3%BC");
}

#[test]
fn text_reads_strings_and_ignores_other_values() {
    assert_eq!(text(&json!("tere")), "tere");
    assert_eq!(text(&json!(7)), "");
}

#[test]
fn vocabulary_entries_keep_theme_order_and_tolerate_gaps() {
    let vocabulary = json!({"themes": [
        {"theme": "A", "words": [{"word": "Kass", "en": "cat", "ru": "кот"}]},
        {"theme": "B", "words": [{"word": "auto"}]},
        {"theme": "C"}
    ]});
    let entries = vocabulary_entries(&vocabulary);
    assert_eq!(entries.len(), 2);
    assert_eq!(
        (
            entries[0].theme.as_str(),
            entries[0].word.as_str(),
            entries[0].en.as_str()
        ),
        ("A", "Kass", "cat")
    );
    assert_eq!(
        (
            entries[1].theme.as_str(),
            entries[1].en.as_str(),
            entries[1].ru.as_str()
        ),
        ("B", "", "")
    );
    assert!(vocabulary_entries(&json!({})).is_empty());
}

#[test]
fn learned_words_need_the_streak_threshold() {
    let progress = json!([
        {"word": " Kass ", "streak": 3},
        {"word": "koer", "streak": 2},
        {"streak": 9}
    ]);
    let learned = learned_words(&progress);
    assert!(learned.contains("kass"));
    assert!(!learned.contains("koer"));
    assert_eq!(
        learned.len(),
        2,
        "строка без слова тоже попадает, как пустое слово"
    );
    assert!(learned_words(&json!({})).is_empty());
}

#[test]
fn random_index_stays_inside_the_list() {
    assert_eq!(random_index(1), 0);
    for len in 2..50 {
        assert!(random_index(len) < len);
    }
    let mut saw_nonzero = false;
    for _ in 0..64 {
        let idx = random_index(1_000_000);
        assert!(idx < 1_000_000);
        if idx > 0 {
            saw_nonzero = true;
            break;
        }
        std::thread::yield_now();
    }
    assert!(saw_nonzero, "random_index must not always return 0");
}

#[test]
fn tables_and_columns_are_checked_by_name() {
    assert_eq!(find_table("verbs").unwrap().name, "verbs");
    let missing_err = find_table("progress").err().expect("expected error");
    assert_eq!(missing_err.code, rmcp::model::ErrorCode::INVALID_PARAMS);
    assert!(missing_err.message.contains("таблицы progress нет"));
    assert_eq!(sql_type("id"), SqlType::Integer);
    assert_eq!(sql_type("theme_id"), SqlType::Integer);
    assert_eq!(sql_type("word"), SqlType::Text);
    assert_eq!(SqlType::Integer.as_str(), "integer");
    assert_eq!(SqlType::Text.as_str(), "text");
}

#[test]
fn field_values_are_checked_before_writing() {
    let verbs = find_table("verbs").unwrap();
    let exercises = find_table("exercises").unwrap();
    let gradation = find_table("gradation").unwrap();
    let b1_words = find_table("b1_words").unwrap();

    assert_eq!(
        clean_value(verbs, "picture", Some("  ")).unwrap(),
        None,
        "пустое nullable-поле очищается"
    );
    assert!(
        clean_value(exercises, "word", Some(" ")).is_err(),
        "пустое обязательное поле не принимается"
    );
    assert!(clean_value(exercises, "word", None).is_err());
    assert_eq!(
        clean_value(verbs, "highlight", Some(" ")).unwrap(),
        Some(String::new()),
        "пустая подсветка допустима"
    );
    assert_eq!(
        clean_value(verbs, "ma_color", Some("cyan")).unwrap(),
        Some("cyan".to_string())
    );
    assert!(clean_value(verbs, "ma_color", Some("pink"))
        .unwrap_err()
        .contains("допустимы green"));
    assert!(clean_value(verbs, "highlight", Some("bogus")).is_err());
    assert_eq!(
        clean_value(verbs, "highlight", Some("forms")).unwrap(),
        Some("forms".to_string())
    );
    assert!(clean_value(b1_words, "theme_id", Some("abc")).is_err());
    assert_eq!(
        clean_value(b1_words, "theme_id", Some("7")).unwrap(),
        Some("7".to_string())
    );
    assert_eq!(clean_value(gradation, "picture", None).unwrap(), None);
    assert_eq!(
        clean_value(exercises, "word", Some(" Tere ")).unwrap(),
        Some("Tere".to_string())
    );
}

#[test]
fn results_are_pretty_json_text() {
    let result = json_result(&json!({"a": 1})).unwrap();
    assert_eq!(text_of(result), json!({"a": 1}));
}

#[test]
fn tools_can_be_cloned_and_printed() {
    let tools = tools_for("http://127.0.0.1:1", None);
    let copy = tools.clone();
    assert_eq!(copy.api_url, tools.api_url);
    assert!(format!("{:?}", FormColor::Green).contains("Green"));
}

// ---------- инструменты поверх фейкового API ----------

#[tokio::test]
async fn exercise_tools_filter_and_look_up_by_id() {
    let api = fake_api(&[(
        "/exercises",
        r#"[{"id":1,"word":"Tere","difficulty":"Beginner"},{"id":2,"word":"ma sõin","difficulty":"Elementary"}]"#,
    )])
    .await;
    let tools = tools_for(&api.url, None);

    let all = text_of(
        tools
            .list_exercises(Parameters(ListArgs { difficulty: None }))
            .await
            .unwrap(),
    );
    assert_eq!(all.as_array().unwrap().len(), 2);
    let beginner = text_of(
        tools
            .list_exercises(Parameters(ListArgs {
                difficulty: Some("Beginner".into()),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(beginner.as_array().unwrap().len(), 1);
    assert_eq!(beginner[0]["difficulty"], "Beginner");
    let one = text_of(
        tools
            .get_exercise(Parameters(GetArgs { id: 2 }))
            .await
            .unwrap(),
    );
    assert_eq!(one["word"], "ma sõin");
    assert!(tools
        .get_exercise(Parameters(GetArgs { id: 99 }))
        .await
        .is_err());
}

#[tokio::test]
async fn reference_tools_pass_api_answers_through() {
    let api = fake_api(&[
        ("/colors", r#"[{"id":1}]"#),
        ("/verbs", r#"[{"ma":"lugema"}]"#),
        ("/gradation", r#"[{"id":2}]"#),
        ("/progress", r#"[{"word":"tere"}]"#),
    ])
    .await;
    let tools = tools_for(&api.url, None);
    assert_eq!(text_of(tools.list_colors().await.unwrap())[0]["id"], 1);
    assert_eq!(
        text_of(tools.list_verbs().await.unwrap())[0]["ma"],
        "lugema"
    );
    assert_eq!(text_of(tools.list_gradation().await.unwrap())[0]["id"], 2);
    assert_eq!(
        text_of(tools.list_progress().await.unwrap())[0]["word"],
        "tere"
    );
}

#[tokio::test]
async fn vocabulary_list_filters_by_theme() {
    let api = fake_api(&[("/vocabulary", VOCABULARY)]).await;
    let tools = tools_for(&api.url, None);
    let all = text_of(
        tools
            .list_vocabulary(Parameters(ThemeArgs { theme: None }))
            .await
            .unwrap(),
    );
    assert_eq!(all["themes"].as_array().unwrap().len(), 2);
    let only_b = text_of(
        tools
            .list_vocabulary(Parameters(ThemeArgs {
                theme: Some("B".into()),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(only_b["themes"].as_array().unwrap().len(), 1);
    assert_eq!(only_b["themes"][0]["theme"], "B");
}

#[tokio::test]
async fn answer_journal_builds_its_query() {
    let api = fake_api(&[("/answers", "[]")]).await;
    let tools = tools_for(&api.url, None);
    tools
        .list_answers(Parameters(AnswersArgs {
            word: Some("lugema x/ü".into()),
            limit: Some(7),
        }))
        .await
        .unwrap();
    tools
        .list_answers(Parameters(AnswersArgs {
            word: None,
            limit: None,
        }))
        .await
        .unwrap();
    let paths: Vec<String> = api
        .requests()
        .into_iter()
        .map(|(_, path, _)| path)
        .collect();
    assert_eq!(
        paths,
        [
            "/answers?limit=7&word=lugema%20x%2F%C3%BC",
            "/answers?limit=100"
        ]
    );
}

#[tokio::test]
async fn vocabulary_next_skips_learned_words_and_respects_theme() {
    let api = fake_api(&[
        ("/vocabulary", VOCABULARY),
        ("/progress", r#"[{"word":"kass","streak":3}]"#),
    ])
    .await;
    let tools = tools_for(&api.url, None);

    // В теме A выучено "Kass", остаётся "koer" с номером 1.
    let theme_a = text_of(
        tools
            .vocabulary_next(Parameters(ThemeArgs {
                theme: Some("A".into()),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(
        (theme_a["id"].as_u64(), theme_a["en"].as_str()),
        (Some(1), Some("dog"))
    );

    assert_eq!(theme_a["tr"], "köpek");

    // Без темы кандидаты — "koer", "auto" и "broken".
    let any = text_of(
        tools
            .vocabulary_next(Parameters(ThemeArgs { theme: None }))
            .await
            .unwrap(),
    );
    assert!([1, 2, 3].contains(&any["id"].as_u64().unwrap()));

    let empty = text_of(
        tools
            .vocabulary_next(Parameters(ThemeArgs {
                theme: Some("C".into()),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(empty["message"], "Все слова выбранной темы уже выучены");
}

#[tokio::test]
async fn vocabulary_check_grades_and_records_answers() {
    let api = fake_api(&[("/vocabulary", VOCABULARY)]).await;
    let tools = tools_for(&api.url, None);

    let right = text_of(
        tools
            .vocabulary_check(Parameters(CheckArgs {
                id: 1,
                answer: "  KOER  ".into(),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(right["correct"], true);
    assert_eq!(right["word"], "koer");
    assert_eq!(right["tr"], "köpek");
    let wrong = text_of(
        tools
            .vocabulary_check(Parameters(CheckArgs {
                id: 1,
                answer: "kass".into(),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(wrong["correct"], false);

    let posted: Vec<String> = api
        .requests()
        .into_iter()
        .filter(|(method, _, _)| method == "POST")
        .map(|(_, _, body)| body)
        .collect();
    assert_eq!(posted.len(), 2);
    assert!(posted[0].contains("\"correct\":true") && posted[1].contains("\"correct\":false"));

    assert!(tools
        .vocabulary_check(Parameters(CheckArgs {
            id: 99,
            answer: "x".into()
        }))
        .await
        .is_err());
}

#[tokio::test]
async fn failed_recording_is_reported_as_error() {
    let api = fake_api(&[("/vocabulary", VOCABULARY)]).await;
    let tools = tools_for(&api.url, None);
    // Слово "broken" (id 3) заставляет фейковый API ответить 500 на запись.
    assert!(tools
        .vocabulary_check(Parameters(CheckArgs {
            id: 3,
            answer: "broken".into()
        }))
        .await
        .is_err());
}

#[tokio::test]
async fn api_errors_and_missing_routes_are_reported() {
    let api = fake_api(&[]).await;
    let tools = tools_for(&api.url, None);
    assert!(
        tools.list_colors().await.is_err(),
        "404 от API — ошибка инструмента"
    );
    let unreachable = tools_for("http://127.0.0.1:1", None);
    let api_err = unreachable.list_colors().await.unwrap_err();
    assert_eq!(api_err.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
    assert!(
        api_err.message.starts_with("eesti-trainer API:"),
        "unexpected api_err: {:?}",
        api_err
    );
}

#[tokio::test]
async fn dictionary_tools_need_a_database_address() {
    let tools = tools_for("http://127.0.0.1:1", None);
    let error = tools.dictionary_check().await.unwrap_err();
    assert!(error.message.contains("EESTI_DATABASE_URL не задан"));
    assert!(tools
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!({})
        }))
        .await
        .is_err());
    assert!(tools
        .dictionary_update(Parameters(UpdateArgs {
            table: "verbs".into(),
            id: 1,
            field: "ru".into(),
            value: Some("x".into())
        }))
        .await
        .is_err());
}

#[tokio::test]
async fn unreachable_database_is_reported() {
    let tools = tools_for(
        "http://127.0.0.1:1",
        Some("postgres://eesti_trainer@127.0.0.1:1/eesti_trainer_test"),
    );
    let err = tools.dictionary_check().await.unwrap_err();
    assert_eq!(err.code, rmcp::model::ErrorCode::INTERNAL_ERROR);
    assert!(
        err.message.starts_with("база словаря:"),
        "unexpected db_error: {:?}",
        err
    );
}

// ---------- протокол поверх потоков ----------

#[tokio::test]
async fn server_speaks_mcp_over_a_stream() {
    let api = fake_api(&[("/colors", r#"[{"word":"punane"}]"#)]).await;
    let (client_side, server_side) = tokio::io::duplex(64 * 1024);
    let (server_read, server_write) = tokio::io::split(server_side);
    let server = tokio::spawn(async move {
        serve(tools_for(&api.url, None), server_read, server_write)
            .await
            .map_err(|error| error.to_string())
    });

    let (client_read, mut client_write) = tokio::io::split(client_side);
    let mut replies = tokio::io::BufReader::new(client_read).lines();
    let messages = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"0"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"list_colors","arguments":{}}}"#,
    ];
    for message in messages {
        client_write
            .write_all(format!("{message}\n").as_bytes())
            .await
            .unwrap();
    }
    let init = replies.next_line().await.unwrap().unwrap();
    assert!(init.contains("eesti-trainer"));
    let list = replies.next_line().await.unwrap().unwrap();
    assert!(list.contains("dictionary_update") && list.contains("vocabulary_next"));
    let call = replies.next_line().await.unwrap().unwrap();
    assert!(call.contains("punane"));

    client_write.shutdown().await.unwrap();
    server.await.unwrap().unwrap();
}

// ---------- инструменты словаря в тестовой базе ----------

// Тестовая база из переменной; имя обязано оканчиваться на _test, как в тестах сервера.
fn test_database_url() -> Option<String> {
    let url = std::env::var("EESTI_TEST_DATABASE_URL").ok()?;
    assert!(
        url.rsplit('/')
            .next()
            .unwrap_or_default()
            .ends_with("_test"),
        "тестовая база должна оканчиваться на _test"
    );
    Some(url)
}

async fn db_lock_and_client(url: &str) -> (MutexGuard<'static, ()>, tokio_postgres::Client) {
    let guard = DB_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
    let (client, connection) = tokio_postgres::connect(url, NoTls).await.unwrap();
    tokio::spawn(async move {
        connection.await.unwrap();
    });
    client
        .execute("SELECT pg_advisory_lock(73819201::bigint)", &[])
        .await
        .unwrap();
    client.batch_execute(CREATE_DICTIONARY).await.unwrap();
    cleanup(&client).await;
    (guard, client)
}

// Удаляет всё, что тесты добавили (id от 9000).
async fn cleanup(client: &tokio_postgres::Client) {
    client
        .batch_execute(
            "DELETE FROM b1_words WHERE theme_id >= 9000;
             DELETE FROM b1_themes WHERE id >= 9000;
             DELETE FROM verbs WHERE id >= 9000;
             DELETE FROM colors WHERE id >= 9000;
             DELETE FROM exercises WHERE id >= 9000;
             DELETE FROM gradation WHERE id >= 9000;",
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn dictionary_check_reports_planted_problems() {
    let Some(url) = test_database_url() else {
        return;
    };
    let (_guard, client) = db_lock_and_client(&url).await;
    client
        .batch_execute(
            "INSERT INTO exercises (id, word, translation, ru, difficulty) VALUES
                (9001, '', 'x', 'x', 'Beginner'), (9002, 'DUP', 'x', 'x', 'Beginner'), (9003, 'dup', 'x', 'x', 'Beginner');
             INSERT INTO colors (id, word, translation, ru, swatch) VALUES (9001, 'x', 'x', 'x', 'red');
             INSERT INTO verbs (id, ma, da, n, translation, ru, highlight, picture, ma_color, da_color, n_color) VALUES
                (9001, 'formA', 'formB', 'formC', 'x', 'x', 'bogus', NULL, 'pink', NULL, NULL),
                (9002, 'dupform', 'b2', 'c2', 'x', 'x', '', NULL, NULL, NULL, NULL),
                (9003, 'dupform', 'b3', 'c3', 'x', 'x', '', NULL, NULL, NULL, NULL);
             INSERT INTO b1_themes (id, theme, ru, translation) VALUES (9001, 'empty', 'x', 'x');",
        )
        .await
        .unwrap();

    let result = text_of(
        tools_for("http://127.0.0.1:1", Some(&url))
            .dictionary_check()
            .await
            .unwrap(),
    );
    assert_eq!(result["ok"], false);
    let problems: Vec<String> = result["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|problem| problem["problem"].as_str().unwrap().to_string())
        .collect();
    for expected in [
        "пустое поле word",
        "неизвестный цвет в ma_color",
        "неизвестное значение highlight",
        "цвет плашки должен быть вида #rrggbb",
        "повтор слова",
        "одна форма у нескольких глаголов",
        "тема без слов",
    ] {
        assert!(
            problems.iter().any(|problem| problem.contains(expected)),
            "нет проблемы: {expected}"
        );
    }
    cleanup(&client).await;
}

#[tokio::test]
async fn dictionary_update_checks_and_writes_fields() {
    let Some(url) = test_database_url() else {
        return;
    };
    let (_guard, client) = db_lock_and_client(&url).await;
    client
        .batch_execute("INSERT INTO verbs (id, ma, da, n, translation, ru, highlight) VALUES (9001, 'upda', 'updb', 'updc', 'to test', 'тест', '')")
        .await
        .unwrap();
    let tools = tools_for("http://127.0.0.1:1", Some(&url));
    let update = |table: &str, id: i64, field: &str, value: Option<&str>| {
        tools.dictionary_update(Parameters(UpdateArgs {
            table: table.into(),
            id,
            field: field.into(),
            value: value.map(str::to_string),
        }))
    };

    text_of(update("verbs", 9001, "tr", Some("denemek")).await.unwrap());
    assert_eq!(
        client
            .query_one("SELECT tr FROM verbs WHERE id = 9001", &[])
            .await
            .unwrap()
            .get::<_, String>(0),
        "denemek"
    );
    assert!(update("verbs", 9001, "tr", Some(" ")).await.is_err());
    assert!(update("verbs", 9001, "tr", None).await.is_err());
    text_of(
        update("verbs", 9001, "translation", Some("to check"))
            .await
            .unwrap(),
    );
    let translation: String = client
        .query_one("SELECT translation FROM verbs WHERE id = 9001", &[])
        .await
        .unwrap()
        .get(0);
    assert_eq!(translation, "to check");

    text_of(
        update("verbs", 9001, "ma_color", Some("cyan"))
            .await
            .unwrap(),
    );
    text_of(update("verbs", 9001, "ma_color", None).await.unwrap());
    let color: Option<String> = client
        .query_one("SELECT ma_color FROM verbs WHERE id = 9001", &[])
        .await
        .unwrap()
        .get(0);
    assert_eq!(color, None, "nullable-поле очищается");
    text_of(update("verbs", 9001, "highlight", Some("")).await.unwrap());
    text_of(update("verbs", 9001, "highlight", Some("n")).await.unwrap());
    text_of(update("verbs", 9001, "level", Some("B1")).await.unwrap());
    text_of(update("verbs", 9001, "level", Some("")).await.unwrap());

    assert!(update("verbs", 9001, "ma_color", Some("pink"))
        .await
        .is_err());
    assert!(update("verbs", 9001, "highlight", Some("bogus"))
        .await
        .is_err());
    assert!(update("verbs", 9001, "level", Some("C2")).await.is_err());
    assert!(update("verbs", 9001, "level", None).await.is_err());
    assert!(
        update("verbs", 9001, "translation", None).await.is_err(),
        "обязательное поле не очищается"
    );
    assert!(
        update("verbs", 9001, "id", Some("5")).await.is_err(),
        "ключ не редактируется"
    );
    assert!(
        update("nope", 9001, "ru", Some("x")).await.is_err(),
        "неизвестная таблица"
    );
    assert!(
        update("verbs", 999_999, "ru", Some("x")).await.is_err(),
        "нет такой записи"
    );
    assert!(
        update("b1_words", 1, "theme_id", Some("abc"))
            .await
            .is_err(),
        "целое число"
    );
    cleanup(&client).await;
}

#[tokio::test]
async fn dictionary_add_inserts_rows_and_checks_fields() {
    let Some(url) = test_database_url() else {
        return;
    };
    let (_guard, client) = db_lock_and_client(&url).await;
    let tools = tools_for("http://127.0.0.1:1", Some(&url));
    let add = |table: &str, fields: Value| {
        tools.dictionary_add(Parameters(AddArgs {
            table: table.into(),
            fields,
        }))
    };

    assert!(add("verbs", json!("не объект")).await.is_err());
    assert!(
        add("verbs", json!({"nope": "x"})).await.is_err(),
        "неизвестная колонка"
    );
    assert!(
        add("verbs", json!({"id": 9001, "ma": "x"})).await.is_err(),
        "не хватает обязательных полей"
    );
    assert!(add(
        "exercises",
        json!({"id": 9001, "word": "x", "translation": "x", "ru": "x", "difficulty": null})
    )
    .await
    .is_err());
    assert!(add("verbs", json!({"id": 9001, "ma": "a", "da": "b", "n": "c", "translation": "t", "ru": "р", "highlight": "", "ma_color": "pink"})).await.is_err());

    let verb = add(
        "verbs",
        json!({"id": 9001, "ma": "addma", "da": "addda", "n": "addn", "translation": "t", "ru": "р", "highlight": "", "ma_color": "green"}),
    )
    .await
    .unwrap();
    assert_eq!(text_of(verb)["id"], 9001);
    assert_eq!(
        client
            .query_one("SELECT tr FROM verbs WHERE id = 9001", &[])
            .await
            .unwrap()
            .get::<_, String>(0),
        "",
        "старые клиенты могут не передавать tr"
    );
    let fields = json!({"id": 9002, "ma": "newma", "da": "newda", "n": "newn", "translation": "new", "ru": "новый", "tr": "yeni", "highlight": ""});
    assert!(add("verbs", fields.clone()).await.is_ok());
    assert_eq!(
        client
            .query_one("SELECT tr FROM verbs WHERE id = 9002", &[])
            .await
            .unwrap()
            .get::<_, String>(0),
        "yeni"
    );
    for blank in [Value::Null, json!(" ")] {
        let mut invalid = fields.clone();
        invalid["id"] = json!(9003);
        invalid["tr"] = blank;
        assert!(
            add("verbs", invalid).await.is_err(),
            "переданное поле tr не может быть пустым"
        );
    }

    client
        .batch_execute(
            "INSERT INTO b1_themes (id, theme, ru, translation) VALUES (9001, 'added', 'x', 'x')",
        )
        .await
        .unwrap();
    assert!(
        add(
            "b1_words",
            json!({"word": "x", "translation": "x", "ru": "x"})
        )
        .await
        .is_err(),
        "нет theme_id"
    );
    let word = text_of(
        add(
            "b1_words",
            json!({"theme_id": 9001, "word": "x", "translation": "x", "ru": "x"}),
        )
        .await
        .unwrap(),
    );
    assert!(word["id"].as_i64().unwrap() > 0, "id присваивает база");
    cleanup(&client).await;
}

#[tokio::test]
async fn dictionary_add_reports_database_failure() {
    let tools = tools_for(
        "http://127.0.0.1:1",
        Some("postgres://eesti_trainer@127.0.0.1:1/eesti_trainer_test"),
    );
    let result = tools
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!({"id": 9001, "ma": "a", "da": "b", "n": "c", "translation": "t", "ru": "р", "highlight": ""}),
        }))
        .await;
    assert!(result.is_err());
}

// ---------- удалённый Streamable HTTP + OAuth 2.1 ----------

const TEST_MCP_TOKEN: &str = "test-mcp-secret-token-with-at-least-32-chars";

async fn cleanup_oauth(client: &tokio_postgres::Client) {
    client
        .batch_execute("DELETE FROM mcp_oauth_codes; DELETE FROM mcp_oauth_tokens; DELETE FROM mcp_oauth_clients;")
        .await
        .unwrap();
}

async fn send_http(
    app: &axum::Router,
    request: axum::http::Request<axum::body::Body>,
) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    use axum::body::to_bytes;
    use tower::ServiceExt;

    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (
        status,
        headers,
        String::from_utf8_lossy(&bytes).into_owned(),
    )
}

async fn post_mcp_json(
    app: &axum::Router,
    host: &str,
    bearer: Option<&str>,
    body: Value,
) -> (axum::http::StatusCode, axum::http::HeaderMap, String) {
    let mut builder = axum::http::Request::builder()
        .method("POST")
        .uri("/mcp")
        .header(axum::http::header::HOST, host)
        .header(axum::http::header::CONTENT_TYPE, "application/json")
        .header(
            axum::http::header::ACCEPT,
            "application/json, text/event-stream",
        );
    if let Some(token) = bearer {
        builder = builder.header(axum::http::header::AUTHORIZATION, format!("Bearer {token}"));
    }
    send_http(
        app,
        builder
            .body(axum::body::Body::from(body.to_string()))
            .unwrap(),
    )
    .await
}

fn s256_challenge(verifier: &str) -> String {
    http::hash_token(verifier)
}

#[test]
fn http_helpers_validate_config_pkce_redirects_and_auth_headers() {
    assert!(http::HttpConfig::new("", "https://ee.hara.center", TEST_MCP_TOKEN).is_err());
    assert!(
        http::HttpConfig::new("127.0.0.1:8001", "ftp://ee.hara.center", TEST_MCP_TOKEN).is_err()
    );
    assert!(http::HttpConfig::new(
        "127.0.0.1:8001",
        "https://ee.hara.center/sub",
        TEST_MCP_TOKEN
    )
    .is_err());
    assert!(http::HttpConfig::new("127.0.0.1:8001", "https://ee.hara.center", "short").is_err());
    let cfg =
        http::HttpConfig::new("127.0.0.1:8001", "https://ee.hara.center/", TEST_MCP_TOKEN).unwrap();
    assert_eq!(cfg.public_url, "https://ee.hara.center");
    assert_eq!(cfg.public_authority, "ee.hara.center");

    let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    let challenge = s256_challenge(verifier);
    assert!(http::pkce_matches(verifier, &challenge));
    assert!(!http::pkce_matches("wrong-verifier", &challenge));
    assert!(!http::pkce_matches("", &http::hash_token("")));

    assert!(http::redirect_allowed(
        "https://chatgpt.com/connector_platform_oauth_redirect"
    ));
    assert!(http::redirect_allowed("http://localhost:8080/callback"));
    assert!(http::redirect_allowed("http://127.0.0.1:9000/cb"));
    assert!(!http::redirect_allowed("http://example.com/callback"));
    assert!(!http::redirect_allowed("https://chatgpt.com/cb#frag"));
    assert!(!http::redirect_allowed("https://user:pass@chatgpt.com/cb"));

    assert_eq!(
        http::escape_html("<a \"x\" & 'y'>"),
        "&lt;a &quot;x&quot; &amp; &#39;y&#39;&gt;"
    );

    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "bearer abc-123".parse().unwrap(),
    );
    assert_eq!(
        http::bearer_token(&headers),
        Some(http::AccessToken::new("abc-123"))
    );
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Bearer two words".parse().unwrap(),
    );
    assert_eq!(http::bearer_token(&headers), None);
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Bearer ".parse().unwrap(),
    );
    assert_eq!(http::bearer_token(&headers), None);
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Basic abc".parse().unwrap(),
    );
    assert_eq!(http::bearer_token(&headers), None);

    use base64::{engine::general_purpose::STANDARD, Engine};
    let basic_val = format!("Basic {}", STANDARD.encode("id%3A1:sec%2Bret"));
    headers.insert(
        axum::http::header::AUTHORIZATION,
        basic_val.parse().unwrap(),
    );
    assert_eq!(
        http::basic_client_credentials(&headers),
        Some((
            http::ClientId::new("id:1"),
            http::ClientSecret::new("sec+ret")
        ))
    );

    let resource = http::protected_resource_metadata("https://ee.hara.center");
    assert_eq!(resource["resource"], "https://ee.hara.center/mcp");
    assert_eq!(
        resource["authorization_servers"][0],
        "https://ee.hara.center"
    );

    let authz = http::authorization_server_metadata("https://ee.hara.center");
    assert_eq!(authz["issuer"], "https://ee.hara.center");
    assert_eq!(authz["code_challenge_methods_supported"], json!(["S256"]));
    let methods = authz["token_endpoint_auth_methods_supported"]
        .as_array()
        .unwrap();
    assert!(methods.iter().any(|v| v == "none"));
    assert!(methods.iter().any(|v| v == "client_secret_post"));
    assert!(methods.iter().any(|v| v == "client_secret_basic"));
}

#[tokio::test]
async fn http_oauth_and_streamable_mcp_end_to_end() {
    let Some(url) = test_database_url() else {
        return;
    };
    let (_guard, client) = db_lock_and_client(&url).await;
    let pool = pool_for(&url).unwrap();
    http::init_oauth_schema(&pool).await.unwrap();
    cleanup_oauth(&client).await;

    let api = fake_api(&[("/colors", r#"[{"word":"punane"}]"#)]).await;
    let config =
        http::HttpConfig::new("127.0.0.1:0", "https://ee.hara.center", TEST_MCP_TOKEN).unwrap();
    let app = http::router(tools_for(&api.url, Some(&url)), pool, config);

    // 1. Health и OAuth discovery открыты
    let (status, _, body) = send_http(
        &app,
        axum::http::Request::builder()
            .uri("/health")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body, "ok\n");

    for path in [
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-protected-resource/mcp",
    ] {
        let (status, _, body) = send_http(
            &app,
            axum::http::Request::builder()
                .uri(path)
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
        let doc: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(doc["resource"], "https://ee.hara.center/mcp");
    }

    let (status, _, body) = send_http(
        &app,
        axum::http::Request::builder()
            .uri("/.well-known/oauth-authorization-server")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let as_doc: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        as_doc["registration_endpoint"],
        "https://ee.hara.center/register"
    );

    // 2. Без токена /mcp возвращает 401 с WWW-Authenticate
    let (status, headers, _) = post_mcp_json(&app, "ee.hara.center", None, json!({})).await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);
    let www = headers
        .get(axum::http::header::WWW_AUTHENTICATE)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(www.contains("https://ee.hara.center/.well-known/oauth-protected-resource/mcp"));

    // 3. Динамическая регистрация публичного клиента (PKCE, auth_method=none)
    let redirect_uri = "https://chatgpt.com/connector_platform_oauth_redirect";
    let (status, _, body) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/register")
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                json!({
                    "client_name": "ChatGPT <Test>",
                    "redirect_uris": [redirect_uri],
                    "token_endpoint_auth_method": "none"
                })
                .to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CREATED);
    let reg: Value = serde_json::from_str(&body).unwrap();
    let client_id = reg["client_id"].as_str().unwrap().to_string();
    assert!(reg.get("client_secret").is_none());

    // 4. Страница согласия /authorize
    let verifier = "eesti-trainer-pkce-verifier-string-1234567890";
    let challenge = s256_challenge(verifier);
    let auth_query: String = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", "st-1")
        .append_pair("resource", "https://ee.hara.center/mcp")
        .finish();

    let (status, headers, html) = send_http(
        &app,
        axum::http::Request::builder()
            .uri(format!("/authorize?{auth_query}"))
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(
        headers.get(axum::http::header::CACHE_CONTROL).unwrap(),
        "no-store"
    );
    assert!(html.contains("ChatGPT &lt;Test&gt;"));

    // Неверный ключ отклоняется 401
    let bad_form = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("response_type", "code")
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256")
        .append_pair("state", "st-1")
        .append_pair("token", "wrong-token")
        .finish();
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/authorize")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(bad_form))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // Верный ключ выдаёт 302 с code и state; неверный code_verifier тратит код одноразово
    let submit_auth = |token_val: &str| {
        url::form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", &client_id)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", "st-1")
            .append_pair("token", token_val)
            .finish()
    };

    let (status, headers, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/authorize")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(submit_auth(TEST_MCP_TOKEN)))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::FOUND);
    let loc = url::Url::parse(
        headers
            .get(axum::http::header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap(),
    )
    .unwrap();
    let bad_code = loc
        .query_pairs()
        .find(|(k, _)| k == "code")
        .unwrap()
        .1
        .into_owned();
    assert_eq!(
        loc.query_pairs().find(|(k, _)| k == "state").unwrap().1,
        "st-1"
    );

    let token_form = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("grant_type", "authorization_code")
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("code", &bad_code)
        .append_pair("code_verifier", "wrong-verifier")
        .finish();
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(token_form))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // Повторное использование того же кода даже с верным verifier отклоняется
    let reuse_form = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("grant_type", "authorization_code")
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("code", &bad_code)
        .append_pair("code_verifier", verifier)
        .finish();
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(reuse_form))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // 5. Полный успешный обмен кода на токены и вызовы MCP по Streamable HTTP
    let (status, headers, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/authorize")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(submit_auth(TEST_MCP_TOKEN)))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::FOUND);
    let loc = url::Url::parse(
        headers
            .get(axum::http::header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap(),
    )
    .unwrap();
    let code = loc
        .query_pairs()
        .find(|(k, _)| k == "code")
        .unwrap()
        .1
        .into_owned();

    let ok_token_form = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("grant_type", "authorization_code")
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", redirect_uri)
        .append_pair("code", &code)
        .append_pair("code_verifier", verifier)
        .finish();
    let (status, _, body) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(ok_token_form))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let tokens: Value = serde_json::from_str(&body).unwrap();
    let access_token = tokens["access_token"].as_str().unwrap().to_string();
    let refresh_token = tokens["refresh_token"].as_str().unwrap().to_string();

    // MCP initialize, tools/list, tools/call с Host: ee.hara.center
    let (status, _, body) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(&access_token),
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "chatgpt", "version": "1"}}
        }),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "body: {body}");
    assert!(body.contains("eesti-trainer"));

    let (status, _, body) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(&access_token),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "body: {body}");
    assert!(
        body.contains("list_colors")
            && body.contains("vocabulary_next")
            && body.contains("dictionary_update")
    );

    let (status, _, body) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(&access_token),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "list_colors", "arguments": {}}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK, "body: {body}");
    assert!(body.contains("punane"));

    // Чужой Host отвергается
    let (status, _, _) = post_mcp_json(
        &app,
        "evil.example",
        Some(&access_token),
        json!({"jsonrpc": "2.0", "id": 4, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::FORBIDDEN);

    // 6. Ротация refresh_token и отзыв токена
    let refresh_form = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("grant_type", "refresh_token")
        .append_pair("client_id", &client_id)
        .append_pair("refresh_token", &refresh_token)
        .finish();
    let (status, _, body) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(refresh_form.clone()))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let rotated: Value = serde_json::from_str(&body).unwrap();
    let access_2 = rotated["access_token"].as_str().unwrap().to_string();

    // Повторный старый refresh_token не работает
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(refresh_form))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // Отзыв нового токена делает его недействительным
    let revoke_form = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("token", &access_2)
        .finish();
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/revoke")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(revoke_form))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (status, _, _) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(&access_2),
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // 7. Конфиденциальные клиенты (client_secret_basic / client_secret_post) и прямой Bearer EESTI_MCP_TOKEN
    use base64::{engine::general_purpose::STANDARD, Engine};
    for auth_method in ["client_secret_basic", "client_secret_post"] {
        let (status, _, body) = send_http(
            &app,
            axum::http::Request::builder()
                .method("POST")
                .uri("/register")
                .header(axum::http::header::CONTENT_TYPE, "application/json")
                .body(axum::body::Body::from(
                    json!({
                        "client_name": auth_method,
                        "redirect_uris": [redirect_uri],
                        "token_endpoint_auth_method": auth_method
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::CREATED);
        let reg: Value = serde_json::from_str(&body).unwrap();
        let cid = reg["client_id"].as_str().unwrap();
        let csec = reg["client_secret"].as_str().unwrap();

        let form = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("client_id", cid)
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("response_type", "code")
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("token", TEST_MCP_TOKEN)
            .finish();
        let (status, headers, _) = send_http(
            &app,
            axum::http::Request::builder()
                .method("POST")
                .uri("/authorize")
                .header(
                    axum::http::header::CONTENT_TYPE,
                    "application/x-www-form-urlencoded",
                )
                .body(axum::body::Body::from(form))
                .unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::FOUND);
        let loc = url::Url::parse(
            headers
                .get(axum::http::header::LOCATION)
                .unwrap()
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let ccode = loc
            .query_pairs()
            .find(|(k, _)| k == "code")
            .unwrap()
            .1
            .into_owned();

        let mut bad_req = axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            );
        let mut bad_ser = url::form_urlencoded::Serializer::new(String::new());
        bad_ser
            .append_pair("grant_type", "authorization_code")
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("code", &ccode)
            .append_pair("code_verifier", verifier);
        if auth_method == "client_secret_basic" {
            let bad_basic = STANDARD.encode(format!("{cid}:wrong-secret"));
            bad_req = bad_req.header(
                axum::http::header::AUTHORIZATION,
                format!("Basic {bad_basic}"),
            );
        } else {
            bad_ser
                .append_pair("client_id", cid)
                .append_pair("client_secret", "wrong-secret");
        }
        let (bad_status, _, _) = send_http(
            &app,
            bad_req
                .body(axum::body::Body::from(bad_ser.finish()))
                .unwrap(),
        )
        .await;
        assert_eq!(bad_status, axum::http::StatusCode::UNAUTHORIZED);

        let mut req_builder = axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            );
        let mut ser = url::form_urlencoded::Serializer::new(String::new());
        ser.append_pair("grant_type", "authorization_code")
            .append_pair("redirect_uri", redirect_uri)
            .append_pair("code", &ccode)
            .append_pair("code_verifier", verifier);
        if auth_method == "client_secret_basic" {
            let basic = STANDARD.encode(format!("{cid}:{csec}"));
            req_builder =
                req_builder.header(axum::http::header::AUTHORIZATION, format!("Basic {basic}"));
        } else {
            ser.append_pair("client_id", cid)
                .append_pair("client_secret", csec);
        }
        let (status, _, _) = send_http(
            &app,
            req_builder
                .body(axum::body::Body::from(ser.finish()))
                .unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
    }

    // Статический Bearer EESTI_MCP_TOKEN работает на /mcp
    let (status, _, body) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(TEST_MCP_TOKEN),
        json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "list_colors", "arguments": {}}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(body.contains("punane"));

    cleanup_oauth(&client).await;
}

#[test]
fn clean_value_enforces_hex_swatch() {
    let colors = find_table("colors").unwrap();
    assert_eq!(
        clean_value(colors, "swatch", Some("#1a2B3c")).unwrap(),
        Some("#1a2B3c".to_string())
    );
    assert!(clean_value(colors, "swatch", Some("expression(alert(1))")).is_err());
    assert!(clean_value(colors, "swatch", Some("#12345")).is_err());
}

#[test]
fn oauth_rate_limiter_masks_ipv6_and_enforces_limit() {
    let a: std::net::IpAddr = "2001:db8:abcd:1::10".parse().unwrap();
    let b: std::net::IpAddr = "2001:db8:abcd:1:9999::20".parse().unwrap();
    assert_eq!(http::normalize_ip_key(a), http::normalize_ip_key(b));

    let limiter = std::sync::Mutex::new(std::collections::HashMap::new());
    let now = std::time::Instant::now();
    assert!(http::check_oauth_rate_at(
        &limiter,
        "register:1.2.3.4",
        now,
        2
    ));
    assert!(http::check_oauth_rate_at(
        &limiter,
        "register:1.2.3.4",
        now,
        2
    ));
    assert!(!http::check_oauth_rate_at(
        &limiter,
        "register:1.2.3.4",
        now,
        2
    ));
}

// ---------- встроенный мок PostgreSQL v3 и полное покрытие MCP/OAuth ----------

#[test]
fn clean_value_covers_level_and_validation_edges() {
    let verbs = find_table("verbs").unwrap();
    for lvl in ["A1", "A2", "B1", " "] {
        assert_eq!(
            clean_value(verbs, "level", Some(lvl)).unwrap(),
            Some(lvl.trim().to_string())
        );
    }
    assert!(clean_value(verbs, "level", Some("C2")).is_err());
    assert!(clean_value(verbs, "level", None).is_err());
}

#[test]
fn pool_for_validates_database_url() {
    assert!(pool_for("postgres://postgres@127.0.0.1:5432/test").is_ok());
    assert!(pool_for("ftp://invalid").is_err());
}

#[tokio::test]
async fn serve_reports_transport_error_on_closed_stream() {
    let (client_side, server_side) = tokio::io::duplex(64);
    drop(client_side);
    let (r, w) = tokio::io::split(server_side);
    assert!(serve(tools_for("http://127.0.0.1:1", None), r, w)
        .await
        .is_err());
}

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
        Int8,
        Text,
        TextArray,
    }

    impl ColType {
        fn oid(self) -> u32 {
            match self {
                Self::Int4 => 23,
                Self::Int8 => 20,
                Self::Text => 25,
                Self::TextArray => 1009,
            }
        }

        fn len(self) -> i16 {
            match self {
                Self::Int4 => 4,
                Self::Int8 => 8,
                Self::Text | Self::TextArray => -1,
            }
        }
    }

    #[derive(Clone)]
    pub enum Cell {
        Null,
        Int4(i32),
        Int8(i64),
        Text(String),
        TextArray(Vec<String>),
    }

    pub type DescResult = Result<(Vec<u32>, Vec<(&'static str, ColType)>), String>;
    pub type ExecResult = Result<(Vec<Vec<Cell>>, String), String>;

    pub trait Handler: Send + Sync + 'static {
        fn simple(&self, _sql: &str) -> Result<String, String> {
            Ok("OK".to_string())
        }
        fn describe(&self, sql: &str) -> DescResult;
        fn execute(&self, sql: &str, params: &[Option<Vec<u8>>]) -> ExecResult;
        fn should_drop_after(&self, _sql: &str) -> bool {
            false
        }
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
                let stop_conn = stop_loop.clone();
                std::thread::spawn(move || serve_conn(stream, handler, stop_conn));
            }
        });
        MockPg {
            url: format!("postgres://postgres@127.0.0.1:{}/mock_test", addr.port()),
            addr,
            stop,
            join: Some(join),
        }
    }

    pub fn decode_text_array(bytes: &[u8]) -> Vec<String> {
        if bytes.len() < 20 {
            return Vec::new();
        }
        let ndim = i32::from_be_bytes(bytes[0..4].try_into().unwrap());
        if ndim <= 0 {
            return Vec::new();
        }
        let dim = i32::from_be_bytes(bytes[12..16].try_into().unwrap()) as usize;
        let mut pos = 20;
        let mut out = Vec::with_capacity(dim);
        for _ in 0..dim {
            if pos + 4 > bytes.len() {
                break;
            }
            let slen = i32::from_be_bytes(bytes[pos..pos + 4].try_into().unwrap());
            pos += 4;
            if slen >= 0 && pos + slen as usize <= bytes.len() {
                out.push(String::from_utf8_lossy(&bytes[pos..pos + slen as usize]).into_owned());
                pos += slen as usize;
            }
        }
        out
    }

    fn read_startup(stream: &mut TcpStream) -> bool {
        loop {
            let mut hdr = [0u8; 4];
            if stream.read_exact(&mut hdr).is_err() {
                return false;
            }
            let len = u32::from_be_bytes(hdr) as usize;
            if len < 8 {
                return false;
            }
            let mut body = vec![0u8; len - 4];
            if stream.read_exact(&mut body).is_err() {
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

    fn serve_conn<H: Handler>(mut stream: TcpStream, handler: Arc<H>, stop: Arc<AtomicBool>) {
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
        let mut drop_after_sync = false;

        loop {
            let mut tag = [0u8; 1];
            if stream.read_exact(&mut tag).is_err() {
                break;
            }
            let mut len_bytes = [0u8; 4];
            if stream.read_exact(&mut len_bytes).is_err() {
                break;
            }
            let len = u32::from_be_bytes(len_bytes) as usize;
            let mut payload = vec![0u8; len.saturating_sub(4)];
            if stream.read_exact(&mut payload).is_err() {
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
                    if handler.should_drop_after(&sql) {
                        drop_after_sync = true;
                    }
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
                                        Cell::Int8(v) => {
                                            d.extend_from_slice(&8i32.to_be_bytes());
                                            d.extend_from_slice(&v.to_be_bytes());
                                        }
                                        Cell::Text(s) => {
                                            let bytes = s.as_bytes();
                                            d.extend_from_slice(
                                                &(bytes.len() as i32).to_be_bytes(),
                                            );
                                            d.extend_from_slice(bytes);
                                        }
                                        Cell::TextArray(items) => {
                                            let mut a = Vec::new();
                                            a.extend_from_slice(&1i32.to_be_bytes());
                                            a.extend_from_slice(&0i32.to_be_bytes());
                                            a.extend_from_slice(&25u32.to_be_bytes());
                                            a.extend_from_slice(
                                                &(items.len() as i32).to_be_bytes(),
                                            );
                                            a.extend_from_slice(&1i32.to_be_bytes());
                                            for s in items {
                                                let b = s.as_bytes();
                                                a.extend_from_slice(
                                                    &(b.len() as i32).to_be_bytes(),
                                                );
                                                a.extend_from_slice(b);
                                            }
                                            d.extend_from_slice(&(a.len() as i32).to_be_bytes());
                                            d.extend_from_slice(&a);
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
                    // Ставим stop ДО send_ready, чтобы следующее подключение гарантированно увидело остановку.
                    if drop_after_sync {
                        stop.store(true, Ordering::SeqCst);
                    }
                    send_ready(&mut stream, tx_status)?;
                    if drop_after_sync {
                        return Err(std::io::Error::other("drop conn"));
                    }
                    Ok(())
                }
                _ => Ok(()),
            })();
            if res.is_err() {
                break;
            }
        }
    }
}

#[derive(Clone)]
struct OAuthClientRec {
    name: String,
    uris: Vec<String>,
    auth_method: String,
    secret_hash: Option<String>,
}

#[derive(Clone)]
struct OAuthCodeRec {
    client_id: String,
    redirect_uri: String,
    challenge: String,
}

#[derive(Clone)]
struct OAuthTokenRec {
    client_id: String,
    kind: String,
}

struct McpPgMock {
    clients: Mutex<std::collections::HashMap<String, OAuthClientRec>>,
    codes: Mutex<std::collections::HashMap<String, OAuthCodeRec>>,
    tokens: Mutex<std::collections::HashMap<String, OAuthTokenRec>>,
    planted_problems: bool,
    update_affected: u64,
    add_returning_id: i32,
    fail_simple_contains: Option<&'static str>,
    fail_exec_contains: Option<&'static str>,
    client_count_override: Mutex<std::collections::VecDeque<i64>>,
    drop_after_contains: Option<&'static str>,
    executed: std::sync::Arc<Mutex<Vec<(String, Vec<Option<String>>)>>>,
    token_ttls: std::sync::Arc<Mutex<Vec<(String, i64)>>>,
}

impl Default for McpPgMock {
    fn default() -> Self {
        Self {
            clients: Mutex::new(std::collections::HashMap::new()),
            codes: Mutex::new(std::collections::HashMap::new()),
            tokens: Mutex::new(std::collections::HashMap::new()),
            planted_problems: false,
            update_affected: 1,
            add_returning_id: 9001,
            fail_simple_contains: None,
            fail_exec_contains: None,
            client_count_override: Mutex::new(std::collections::VecDeque::new()),
            drop_after_contains: None,
            executed: std::sync::Arc::new(Mutex::new(Vec::new())),
            token_ttls: std::sync::Arc::new(Mutex::new(Vec::new())),
        }
    }
}

fn param_str(params: &[Option<Vec<u8>>], idx: usize) -> Option<String> {
    params
        .get(idx)?
        .as_ref()
        .map(|b| String::from_utf8_lossy(b).into_owned())
}

impl mock_pg::Handler for McpPgMock {
    fn simple(&self, sql: &str) -> Result<String, String> {
        if let Some(pat) = self.fail_simple_contains {
            if sql.contains(pat) {
                return Err(format!("mock simple error on {pat}"));
            }
        }
        Ok("OK".to_string())
    }

    fn should_drop_after(&self, sql: &str) -> bool {
        self.drop_after_contains.is_some_and(|p| sql.contains(p))
    }

    fn describe(&self, sql: &str) -> mock_pg::DescResult {
        use mock_pg::ColType::*;
        if sql.contains("DELETE FROM mcp_oauth_clients") {
            Ok((vec![], vec![]))
        } else if sql.contains("SELECT 1 FROM mcp_oauth_tokens") {
            Ok((vec![25], vec![("?column?", Int4)]))
        } else if sql.contains("SELECT count(*) FROM mcp_oauth_clients") {
            Ok((vec![], vec![("count", Int8)]))
        } else if sql.contains("INSERT INTO mcp_oauth_clients") {
            Ok((vec![25, 25, 1009, 25, 25], vec![]))
        } else if sql.contains("SELECT client_name, redirect_uris FROM mcp_oauth_clients") {
            Ok((
                vec![25],
                vec![("client_name", Text), ("redirect_uris", TextArray)],
            ))
        } else if sql.contains("INSERT INTO mcp_oauth_codes") {
            Ok((vec![25, 25, 25, 25, 20], vec![]))
        } else if sql.contains(
            "SELECT token_endpoint_auth_method, client_secret_hash FROM mcp_oauth_clients",
        ) {
            Ok((
                vec![25],
                vec![
                    ("token_endpoint_auth_method", Text),
                    ("client_secret_hash", Text),
                ],
            ))
        } else if sql.contains("DELETE FROM mcp_oauth_codes") && sql.contains("RETURNING") {
            Ok((
                vec![25],
                vec![
                    ("client_id", Text),
                    ("redirect_uri", Text),
                    ("code_challenge", Text),
                ],
            ))
        } else if sql.contains("DELETE FROM mcp_oauth_tokens") && sql.contains("RETURNING") {
            Ok((vec![25, 25], vec![("client_id", Text)]))
        } else if sql.contains("INSERT INTO mcp_oauth_tokens") {
            Ok((vec![25, 25, 25, 20], vec![]))
        } else if sql.contains("SELECT c.token_endpoint_auth_method") {
            Ok((vec![25], vec![("token_endpoint_auth_method", Text)]))
        } else if sql.contains("DELETE FROM mcp_oauth_tokens WHERE token_hash = $1 AND client_id = $2") {
            Ok((vec![25, 25], vec![]))
        } else if sql.contains("DELETE FROM mcp_oauth_tokens WHERE token_hash") {
            Ok((vec![25], vec![]))
        } else if sql.contains("SELECT 1 FROM exercises WHERE lower(word)")
            || sql.contains("SELECT 1 FROM verbs WHERE lower(ma)")
        {
            Ok((vec![25], vec![("?column?", Int4)]))
        } else if sql.contains("SELECT setval(") {
            Ok((vec![], vec![]))
        } else if sql.starts_with("UPDATE ") {
            Ok((vec![25, 20], vec![]))
        } else if sql.starts_with("INSERT INTO ") {
            let max_p = (1..=20)
                .filter(|i| sql.contains(&format!("${i}")))
                .max()
                .unwrap_or(0);
            Ok((vec![25; max_p], vec![("id", Int4)]))
        } else if sql.contains(" AS id FROM ") {
            Ok((vec![], vec![("id", Text)]))
        } else {
            Ok((vec![], vec![]))
        }
    }

    fn execute(&self, sql: &str, params: &[Option<Vec<u8>>]) -> mock_pg::ExecResult {
        use mock_pg::Cell::*;
        self.executed.lock().unwrap().push((
            sql.to_string(),
            (0..params.len()).map(|i| param_str(params, i)).collect(),
        ));
        if let Some(pat) = self.fail_exec_contains {
            if sql.contains(pat) {
                return Err(format!("mock exec error on {pat}"));
            }
        }

        if sql.contains("SELECT 1 FROM mcp_oauth_tokens") {
            let hash = param_str(params, 0).unwrap_or_default();
            let valid = self
                .tokens
                .lock()
                .unwrap()
                .get(&hash)
                .is_some_and(|t| t.kind == "access");
            let rows = if valid { vec![vec![Int4(1)]] } else { vec![] };
            Ok((rows, "SELECT 1".into()))
        } else if sql.contains("SELECT count(*) FROM mcp_oauth_clients") {
            let count = self
                .client_count_override
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| self.clients.lock().unwrap().len() as i64);
            Ok((vec![vec![Int8(count)]], "SELECT 1".into()))
        } else if sql.contains("INSERT INTO mcp_oauth_clients") {
            let id = param_str(params, 0).unwrap_or_default();
            let name = param_str(params, 1).unwrap_or_default();
            let uris = params
                .get(2)
                .and_then(|p| p.as_ref())
                .map(|b| mock_pg::decode_text_array(b))
                .unwrap_or_default();
            let auth_method = param_str(params, 3).unwrap_or_default();
            let secret_hash = param_str(params, 4);
            self.clients.lock().unwrap().insert(
                id,
                OAuthClientRec {
                    name,
                    uris,
                    auth_method,
                    secret_hash,
                },
            );
            Ok((vec![], "INSERT 0 1".into()))
        } else if sql.contains("SELECT client_name, redirect_uris FROM mcp_oauth_clients") {
            let id = param_str(params, 0).unwrap_or_default();
            let rows = self
                .clients
                .lock()
                .unwrap()
                .get(&id)
                .map(|c| vec![vec![Text(c.name.clone()), TextArray(c.uris.clone())]])
                .unwrap_or_default();
            Ok((rows, "SELECT 1".into()))
        } else if sql.contains("INSERT INTO mcp_oauth_codes") {
            let hash = param_str(params, 0).unwrap_or_default();
            let client_id = param_str(params, 1).unwrap_or_default();
            let redirect_uri = param_str(params, 2).unwrap_or_default();
            let challenge = param_str(params, 3).unwrap_or_default();
            self.codes.lock().unwrap().insert(
                hash,
                OAuthCodeRec {
                    client_id,
                    redirect_uri,
                    challenge,
                },
            );
            Ok((vec![], "INSERT 0 1".into()))
        } else if sql.contains(
            "SELECT token_endpoint_auth_method, client_secret_hash FROM mcp_oauth_clients",
        ) {
            let id = param_str(params, 0).unwrap_or_default();
            let rows = self
                .clients
                .lock()
                .unwrap()
                .get(&id)
                .map(|c| {
                    vec![vec![
                        Text(c.auth_method.clone()),
                        c.secret_hash.clone().map(Text).unwrap_or(Null),
                    ]]
                })
                .unwrap_or_default();
            Ok((rows, "SELECT 1".into()))
        } else if sql.contains("DELETE FROM mcp_oauth_codes") && sql.contains("RETURNING") {
            let hash = param_str(params, 0).unwrap_or_default();
            let rows = self
                .codes
                .lock()
                .unwrap()
                .remove(&hash)
                .map(|c| {
                    vec![vec![
                        Text(c.client_id),
                        Text(c.redirect_uri),
                        Text(c.challenge),
                    ]]
                })
                .unwrap_or_default();
            Ok((rows, "DELETE 1".into()))
        } else if sql.contains("DELETE FROM mcp_oauth_tokens") && sql.contains("RETURNING") {
            let hash = param_str(params, 0).unwrap_or_default();
            let cid = param_str(params, 1).unwrap_or_default();
            let mut guard = self.tokens.lock().unwrap();
            let matches = guard
                .get(&hash)
                .is_some_and(|t| t.kind == "refresh" && t.client_id == cid);
            let rows = if matches {
                guard.remove(&hash);
                vec![vec![Text(cid)]]
            } else {
                vec![]
            };
            Ok((rows, "DELETE 1".into()))
        } else if sql.contains("INSERT INTO mcp_oauth_tokens") {
            let hash = param_str(params, 0).unwrap_or_default();
            let client_id = param_str(params, 1).unwrap_or_default();
            let kind = param_str(params, 2).unwrap_or_default();
            if let Some(ttl_bytes) = params.get(3).and_then(|p| p.as_ref()).and_then(|b| b.get(..8)) {
                let ttl = i64::from_be_bytes(ttl_bytes.try_into().unwrap());
                self.token_ttls.lock().unwrap().push((kind.clone(), ttl));
            }
            self.tokens
                .lock()
                .unwrap()
                .insert(hash, OAuthTokenRec { client_id, kind });
            Ok((vec![], "INSERT 0 1".into()))
        } else if sql.contains("SELECT c.token_endpoint_auth_method") {
            let hash = param_str(params, 0).unwrap_or_default();
            let method = self
                .tokens
                .lock()
                .unwrap()
                .get(&hash)
                .and_then(|tok| {
                    self.clients
                        .lock()
                        .unwrap()
                        .get(&tok.client_id)
                        .map(|c| c.auth_method.clone())
                });
            let rows = method
                .map(|m| vec![vec![Text(m)]])
                .unwrap_or_default();
            Ok((rows, "SELECT 1".into()))
        } else if sql.contains("DELETE FROM mcp_oauth_tokens WHERE token_hash = $1 AND client_id = $2") {
            let hash = param_str(params, 0).unwrap_or_default();
            let cid = param_str(params, 1).unwrap_or_default();
            let mut guard = self.tokens.lock().unwrap();
            let removed = if guard.get(&hash).is_some_and(|t| t.client_id == cid) {
                guard.remove(&hash);
                1
            } else {
                0
            };
            Ok((vec![], format!("DELETE {removed}")))
        } else if sql.contains("DELETE FROM mcp_oauth_tokens WHERE token_hash") {
            let hash = param_str(params, 0).unwrap_or_default();
            self.tokens.lock().unwrap().remove(&hash);
            Ok((vec![], "DELETE 1".into()))
        } else if sql.contains("SELECT 1 FROM exercises WHERE lower(word)")
            || sql.contains("SELECT 1 FROM verbs WHERE lower(ma)")
        {
            let (rows, tag) = if self.planted_problems {
                (vec![vec![Int4(1)]], "SELECT 1")
            } else {
                (vec![], "SELECT 0")
            };
            Ok((rows, tag.into()))
        } else if sql.contains("SELECT setval(") {
            Ok((vec![], "SELECT 1".into()))
        } else if sql.starts_with("UPDATE ") {
            Ok((vec![], format!("UPDATE {}", self.update_affected)))
        } else if sql.starts_with("INSERT INTO ") {
            let id_col_idx = sql
                .split_once('(')
                .and_then(|(_, rest)| rest.split_once(')'))
                .and_then(|(cols, _)| cols.split(',').map(str::trim).position(|c| c == "id"));
            let id = id_col_idx
                .and_then(|idx| param_str(params, idx))
                .and_then(|s| s.parse::<i32>().ok())
                .unwrap_or(self.add_returning_id);
            Ok((vec![vec![Int4(id)]], "INSERT 0 1".into()))
        } else if sql.contains(" AS id FROM ") {
            let rows = if self.planted_problems {
                vec![vec![Text("9001".into())]]
            } else {
                vec![]
            };
            Ok((rows, "SELECT 1".into()))
        } else {
            Ok((vec![], "OK".into()))
        }
    }
}

#[tokio::test]
async fn dictionary_tools_work_with_mock_pg_and_report_errors() {
    let clean_mock = McpPgMock::default();
    let clean_exec = clean_mock.executed.clone();
    let clean_pg = mock_pg::spawn(clean_mock);
    let clean_tools = tools_for("http://127.0.0.1:1", Some(&clean_pg.url));
    let clean = text_of(clean_tools.dictionary_check().await.unwrap());
    assert_eq!(clean["ok"], true);
    assert_eq!(clean["problems"].as_array().unwrap().len(), 0);
    {
        let sqls: Vec<String> = clean_exec.lock().unwrap().iter().map(|(s, _)| s.clone()).collect();
        assert!(sqls.iter().any(|s| s.contains("WHERE trim(word) = ''")));
        assert!(sqls.iter().any(|s| s.contains("WHERE trim(translation) = ''")));
        assert!(!sqls.iter().any(|s| s.contains("WHERE trim(highlight) = ''")));
        assert!(!sqls.iter().any(|s| s.contains("WHERE trim(level) = ''")));
        assert!(!sqls.iter().any(|s| s.contains("WHERE trim(id) = ''")));
        assert!(!sqls.iter().any(|s| s.contains("WHERE trim(picture) = ''")));
    }

    let bad_pg = mock_pg::spawn(McpPgMock {
        planted_problems: true,
        ..Default::default()
    });
    let bad_tools = tools_for("http://127.0.0.1:1", Some(&bad_pg.url));
    let dirty = text_of(bad_tools.dictionary_check().await.unwrap());
    assert_eq!(dirty["ok"], false);
    assert!(dirty["problems"].as_array().unwrap().len() >= 8);

    // Ошибка SQL на любом шаге dictionary_check отдаёт ErrorData.
    for pat in [
        "WHERE trim(word)",
        "ma_color IS NOT NULL",
        "highlight NOT IN",
        "level NOT IN",
        "swatch !~",
        "GROUP BY lower(word)",
        "GROUP BY lower(ma)",
        "NOT EXISTS (SELECT 1 FROM b1_words",
    ] {
        let err_pg = mock_pg::spawn(McpPgMock {
            fail_exec_contains: Some(pat),
            ..Default::default()
        });
        assert!(
            tools_for("http://127.0.0.1:1", Some(&err_pg.url))
                .dictionary_check()
                .await
                .is_err(),
            "pat={pat}"
        );
    }

    // dictionary_update: неизвестная колонка, успех, 0 строк и ошибка SQL.
    assert!(clean_tools
        .dictionary_update(Parameters(UpdateArgs {
            table: "verbs".into(),
            id: 1,
            field: "nope".into(),
            value: Some("x".into()),
        }))
        .await
        .is_err());

    let updated = text_of(
        clean_tools
            .dictionary_update(Parameters(UpdateArgs {
                table: "verbs".into(),
                id: 1,
                field: "tr".into(),
                value: Some("denemek".into()),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(updated["value"], "denemek");

    let zero_pg = mock_pg::spawn(McpPgMock {
        update_affected: 0,
        ..Default::default()
    });
    assert!(tools_for("http://127.0.0.1:1", Some(&zero_pg.url))
        .dictionary_update(Parameters(UpdateArgs {
            table: "verbs".into(),
            id: 999,
            field: "tr".into(),
            value: Some("x".into()),
        }))
        .await
        .is_err());

    let err_upd_pg = mock_pg::spawn(McpPgMock {
        fail_exec_contains: Some("UPDATE verbs"),
        ..Default::default()
    });
    assert!(tools_for("http://127.0.0.1:1", Some(&err_upd_pg.url))
        .dictionary_update(Parameters(UpdateArgs {
            table: "verbs".into(),
            id: 1,
            field: "tr".into(),
            value: Some("x".into()),
        }))
        .await
        .is_err());

    // dictionary_add: проверка полей, Null, числовые поля, b1_words без id и ошибка SQL.
    assert!(clean_tools
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!(123),
        }))
        .await
        .is_err());
    assert!(clean_tools
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!({"unknown": "x"}),
        }))
        .await
        .is_err());
    assert!(clean_tools
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!({"ma": "a", "da": "b", "n": "c", "translation": "t", "ru": "r", "highlight": ""}),
        }))
        .await
        .is_err());

    let added_verb = text_of(
        clean_tools
            .dictionary_add(Parameters(AddArgs {
                table: "verbs".into(),
                fields: json!({
                    "id": 9005,
                    "ma": "a",
                    "da": "b",
                    "n": "c",
                    "translation": "t",
                    "ru": "r",
                    "highlight": "",
                    "picture": null
                }),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(added_verb["id"], 9005);

    clean_exec.lock().unwrap().clear();
    let added_exercise = text_of(
        clean_tools
            .dictionary_add(Parameters(AddArgs {
                table: "exercises".into(),
                fields: json!({
                    "id": 9009,
                    "word": "uus",
                    "translation": "new",
                    "ru": "новый",
                    "difficulty": "Beginner"
                }),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(added_exercise["id"], 9009);
    {
        let log = clean_exec.lock().unwrap();
        let dup_call = log
            .iter()
            .find(|(s, _)| s.contains("SELECT 1 FROM exercises WHERE lower(word)"))
            .expect("dup check on exercises must run");
        assert_eq!(dup_call.1.first().and_then(|v| v.as_deref()), Some("uus"));
        assert!(!log.iter().any(|(s, _)| s.contains("SELECT setval(")));
    }

    assert!(bad_tools
        .dictionary_add(Parameters(AddArgs {
            table: "exercises".into(),
            fields: json!({
                "id": 9010,
                "word": "dupword",
                "translation": "dup",
                "ru": "дубль",
                "difficulty": "Beginner"
            }),
        }))
        .await
        .is_err());

    clean_exec.lock().unwrap().clear();
    let added_word = text_of(
        clean_tools
            .dictionary_add(Parameters(AddArgs {
                table: "b1_words".into(),
                fields: json!({"theme_id": 1, "word": "tere", "translation": "hi", "ru": "привет"}),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(added_word["id"], 9001);
    assert!(
        !clean_exec
            .lock()
            .unwrap()
            .iter()
            .any(|(s, _)| s.contains("SELECT setval(")),
        "b1_words without explicit id must not call setval"
    );

    // Явный id для b1_words вызывает setval и возвращает этот id.
    clean_exec.lock().unwrap().clear();
    let added_explicit_word = text_of(
        clean_tools
            .dictionary_add(Parameters(AddArgs {
                table: "b1_words".into(),
                fields: json!({"id": 9007, "theme_id": 1, "word": "hea", "translation": "good", "ru": "хороший"}),
            }))
            .await
            .unwrap(),
    );
    assert_eq!(added_explicit_word["id"], 9007);
    assert!(
        clean_exec
            .lock()
            .unwrap()
            .iter()
            .any(|(s, _)| s.contains("SELECT setval(")),
        "b1_words with explicit id must call setval"
    );

    // Повтор существующего глагола (без учёта регистра) отклоняется до INSERT.
    assert!(bad_tools
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!({"id": 9008, "ma": "DUPFORM", "da": "b", "n": "c", "translation": "t", "ru": "r", "highlight": ""}),
        }))
        .await
        .is_err());

    let err_add_pg = mock_pg::spawn(McpPgMock {
        fail_exec_contains: Some("INSERT INTO verbs"),
        ..Default::default()
    });
    assert!(tools_for("http://127.0.0.1:1", Some(&err_add_pg.url))
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!({"id": 9006, "ma": "a", "da": "b", "n": "c", "translation": "t", "ru": "r", "highlight": ""}),
        }))
        .await
        .is_err());
}

static ENV_LOCK: Mutex<()> = Mutex::new(());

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

#[tokio::test]
async fn http_config_helpers_and_rate_limiter_cover_all_branches() {
    assert_eq!(
        http::normalize_ip_key("192.0.2.10".parse().unwrap()),
        "192.0.2.10"
    );

    assert!(http::HttpConfig::new("127.0.0.1:0", "://not-a-url", TEST_MCP_TOKEN).is_err());
    let with_port =
        http::HttpConfig::new("127.0.0.1:0", "http://127.0.0.1:8080/", TEST_MCP_TOKEN).unwrap();
    assert_eq!(with_port.public_authority, "127.0.0.1:8080");
    let loopback =
        http::HttpConfig::new("127.0.0.1:0", "http://127.0.0.1", TEST_MCP_TOKEN).unwrap();
    assert_eq!(loopback.public_authority, "127.0.0.1");

    {
        let _lock = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let _t = EnvRestore::set("EESTI_MCP_TOKEN", None);
        assert!(http::HttpConfig::from_env().is_err());
        let _b = EnvRestore::set(
            "EESTI_MCP_BIND",
            Some(std::ffi::OsStr::new("127.0.0.1:9999")),
        );
        let _u = EnvRestore::set(
            "EESTI_MCP_PUBLIC_URL",
            Some(std::ffi::OsStr::new("http://127.0.0.1")),
        );
        let _t2 = EnvRestore::set(
            "EESTI_MCP_TOKEN",
            Some(std::ffi::OsStr::new(TEST_MCP_TOKEN)),
        );
        let cfg = http::HttpConfig::from_env().unwrap();
        assert_eq!(cfg.bind, "127.0.0.1:9999");
        assert_eq!(cfg.public_url, "http://127.0.0.1");
    }

    assert!(!http::redirect_allowed("not a url"));
    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Bearer xyz".parse().unwrap(),
    );
    assert_eq!(http::basic_client_credentials(&headers), None);
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Basic !!!".parse().unwrap(),
    );
    assert_eq!(http::basic_client_credentials(&headers), None);
    use base64::{engine::general_purpose::STANDARD, Engine};
    headers.insert(
        axum::http::header::AUTHORIZATION,
        format!("Basic {}", STANDARD.encode("no-colon"))
            .parse()
            .unwrap(),
    );
    assert_eq!(http::basic_client_credentials(&headers), None);

    // check_oauth_rate_at: переполнение без просрочки, удаление просрочки, отравленный mutex.
    let limiter = std::sync::Mutex::new(std::collections::HashMap::new());
    let t0 = std::time::Instant::now();
    for i in 0..4096 {
        assert!(http::check_oauth_rate_at(&limiter, &format!("k{i}"), t0, 5));
    }
    assert!(!http::check_oauth_rate_at(
        &limiter,
        "fresh-overflow",
        t0,
        5
    ));
    assert!(
        http::check_oauth_rate_at(&limiter, "k0", t0, 5),
        "существующий ключ проходит при заполненной таблице, если лимит не исчерпан"
    );
    let exact_edge = t0 + std::time::Duration::from_secs(60);
    assert!(
        !http::check_oauth_rate_at(&limiter, "boundary-overflow", exact_edge, 5),
        "на точной границе окна ключи ещё не удаляются"
    );
    let single_limiter = std::sync::Mutex::new(std::collections::HashMap::new());
    assert!(http::check_oauth_rate_at(&single_limiter, "s0", t0, 1));
    assert!(
        !http::check_oauth_rate_at(&single_limiter, "s0", exact_edge, 1),
        "на точной границе окна запись ключа ещё не истекает"
    );
    assert!(http::check_oauth_rate_at(
        &single_limiter,
        "s0",
        exact_edge + std::time::Duration::from_nanos(1),
        1
    ));
    let t1 = t0 + std::time::Duration::from_secs(61);
    assert!(http::check_oauth_rate_at(&limiter, "k0", t1, 1));
    assert!(http::check_oauth_rate_at(&limiter, "after-prune", t1, 5));

    let poisoned = std::sync::Mutex::new(std::collections::HashMap::new());
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _g = poisoned.lock().unwrap();
        panic!("poison");
    }));
    assert!(http::check_oauth_rate_at(&poisoned, "k", t0, 1));

    // ClientIp extractor: x-real-ip, x-forwarded-for, ConnectInfo и fallback.
    use axum::extract::FromRequestParts;
    let extract_ip = |req: axum::http::Request<()>| async move {
        let (mut parts, _) = req.into_parts();
        http::ClientIp::from_request_parts(&mut parts, &())
            .await
            .unwrap()
            .0
    };
    let req_real = axum::http::Request::builder()
        .header("x-real-ip", " 203.0.113.10 ")
        .body(())
        .unwrap();
    assert_eq!(extract_ip(req_real).await, "203.0.113.10");

    let req_xff = axum::http::Request::builder()
        .header("x-forwarded-for", "198.51.100.2, 203.0.113.11, bogus")
        .body(())
        .unwrap();
    assert_eq!(extract_ip(req_xff).await, "203.0.113.11");

    let req_bad_xff = axum::http::Request::builder()
        .header("x-forwarded-for", "not-an-ip")
        .body(())
        .unwrap();
    assert_eq!(extract_ip(req_bad_xff).await, "unknown");

    let mut req_ci = axum::http::Request::builder().body(()).unwrap();
    req_ci.extensions_mut().insert(axum::extract::ConnectInfo(
        "192.0.2.99:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    assert_eq!(extract_ip(req_ci).await, "192.0.2.99");

    // Не-loopback ConnectInfo не должен доверять X-Real-IP / X-Forwarded-For.
    let mut req_spoof = axum::http::Request::builder()
        .header("x-real-ip", "203.0.113.200")
        .header("x-forwarded-for", "198.51.100.77")
        .body(())
        .unwrap();
    req_spoof.extensions_mut().insert(axum::extract::ConnectInfo(
        "192.0.2.99:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    assert_eq!(extract_ip(req_spoof).await, "192.0.2.99");

    // Loopback ConnectInfo (локальный Caddy) доверяет X-Real-IP.
    let mut req_lb = axum::http::Request::builder()
        .header("x-real-ip", "203.0.113.44")
        .body(())
        .unwrap();
    req_lb.extensions_mut().insert(axum::extract::ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    assert_eq!(extract_ip(req_lb).await, "203.0.113.44");

    let req_none = axum::http::Request::builder().body(()).unwrap();
    assert_eq!(extract_ip(req_none).await, "unknown");

    // init_oauth_schema и serve_http error.
    let bad_pool = pool_for("postgres://postgres@127.0.0.1:1/bad").unwrap();
    assert!(http::init_oauth_schema(&bad_pool).await.is_err());

    let fail_schema_pg = mock_pg::spawn(McpPgMock {
        fail_simple_contains: Some("CREATE TABLE"),
        ..Default::default()
    });
    assert!(
        http::init_oauth_schema(&pool_for(&fail_schema_pg.url).unwrap())
            .await
            .is_err()
    );

    let cfg_bad_bind =
        http::HttpConfig::new("invalid-bind-addr", "http://127.0.0.1", TEST_MCP_TOKEN).unwrap();
    assert!(http::serve_http(
        tools_for("http://127.0.0.1:1", None),
        bad_pool,
        cfg_bad_bind
    )
    .await
    .is_err());
}

#[tokio::test]
async fn http_oauth_end_to_end_and_error_paths_with_mock_pg() {
    let main_mock = McpPgMock::default();
    let main_exec = main_mock.executed.clone();
    let main_ttls = main_mock.token_ttls.clone();
    let pg = mock_pg::spawn(main_mock);
    let pool = pool_for(&pg.url).unwrap();
    http::init_oauth_schema(&pool).await.unwrap();

    let api = fake_api(&[("/colors", r#"[{"word":"punane"}]"#)]).await;
    let config =
        http::HttpConfig::new("127.0.0.1:0", "https://ee.hara.center", TEST_MCP_TOKEN).unwrap();
    let app = http::router(
        tools_for(&api.url, Some(&pg.url)),
        pool.clone(),
        config.clone(),
    );

    // Discovery & 401 без токена (и с неизвестным/недоступным токеном).
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .uri("/health")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);

    for path in [
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-protected-resource/mcp",
        "/.well-known/oauth-authorization-server",
    ] {
        let (status, _, _) = send_http(
            &app,
            axum::http::Request::builder()
                .uri(path)
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK);
    }

    let (status, _, _) = post_mcp_json(&app, "ee.hara.center", None, json!({})).await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);
    let (status, _, _) =
        post_mcp_json(&app, "ee.hara.center", Some("unknown-token"), json!({})).await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // Чужой Host отвергается проверкой HttpConfig::allowed_hosts (DNS rebinding).
    let (status, _, _) = post_mcp_json(
        &app,
        "evil.example",
        Some(TEST_MCP_TOKEN),
        json!({"jsonrpc": "2.0", "id": 99, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::FORBIDDEN);

    // Недоступная база в is_valid_access_token -> 401.
    let bad_app = http::router(
        tools_for(&api.url, None),
        pool_for("postgres://postgres@127.0.0.1:1/bad").unwrap(),
        config.clone(),
    );
    let (status, _, _) =
        post_mcp_json(&bad_app, "ee.hara.center", Some("some-access"), json!({})).await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // /register: проверки ошибок и успешная регистрация none / basic / post.
    let reg_req = |ip: &str, body: String| {
        axum::http::Request::builder()
            .method("POST")
            .uri("/register")
            .header("x-real-ip", ip)
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(body))
            .unwrap()
    };
    let redirect_uri = "https://chatgpt.com/connector_platform_oauth_redirect";
    for bad_body in [
        json!("not-an-object"),
        json!({}),
        json!({"redirect_uris": [123]}),
        json!({"redirect_uris": ["http://example.com/cb"]}),
        json!({"redirect_uris": []}),
        json!({"redirect_uris": (0..11).map(|i| format!("https://example.com/{i}")).collect::<Vec<_>>()}),
        json!({"redirect_uris": [redirect_uri], "token_endpoint_auth_method": "magic"}),
    ] {
        let (status, _, _) = send_http(&app, reg_req("198.51.100.10", bad_body.to_string())).await;
        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    }

    // Ошибки базы в /register: недоступный пул, ошибка count, переполнение клиентов и ошибка INSERT.
    let (status, _, _) = send_http(
        &bad_app,
        reg_req(
            "198.51.100.11",
            json!({"redirect_uris": [redirect_uri]}).to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    for (fail_pat, expected_status) in [
        (
            "SELECT count(*)",
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        ),
        (
            "INSERT INTO mcp_oauth_clients",
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        ),
    ] {
        let fpg = mock_pg::spawn(McpPgMock {
            fail_exec_contains: Some(fail_pat),
            ..Default::default()
        });
        let fapp = http::router(
            tools_for(&api.url, None),
            pool_for(&fpg.url).unwrap(),
            config.clone(),
        );
        let (status, _, _) = send_http(
            &fapp,
            reg_req(
                "198.51.100.12",
                json!({"redirect_uris": [redirect_uri]}).to_string(),
            ),
        )
        .await;
        assert_eq!(status, expected_status);
    }

    // Host allow-list принимает localhost, 127.0.0.1 и ::1.
    let (status, _, _) = post_mcp_json(&app, "localhost", None, json!({})).await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);
    let (status, _, _) = post_mcp_json(&app, "127.0.0.1", None, json!({})).await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);
    let (status, _, _) = post_mcp_json(&app, "[::1]", None, json!({})).await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // Точные границы тел запросов (MAX_OAUTH_BODY_BYTES = 32 KiB, MAX_HTTP_BODY_BYTES = 256 KiB).
    let (status, _, _) = send_http(&app, reg_req("198.51.100.8", " ".repeat(32 * 1024 + 1))).await;
    assert_eq!(status, axum::http::StatusCode::PAYLOAD_TOO_LARGE);
    let (status, _, _) = send_http(&app, reg_req("198.51.100.8", " ".repeat(32 * 1024))).await;
    assert_ne!(status, axum::http::StatusCode::PAYLOAD_TOO_LARGE);
    let mcp_body_req = |size: usize| {
        axum::http::Request::builder()
            .method("POST")
            .uri("/mcp")
            .header(axum::http::header::HOST, "ee.hara.center")
            .header(
                axum::http::header::AUTHORIZATION,
                format!("Bearer {TEST_MCP_TOKEN}"),
            )
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .header("Accept", "application/json, text/event-stream")
            .body(axum::body::Body::from(vec![b' '; size]))
            .unwrap()
    };
    let (status, _, _) = send_http(&app, mcp_body_req(256 * 1024 + 1)).await;
    assert_eq!(status, axum::http::StatusCode::PAYLOAD_TOO_LARGE);
    let (status, _, _) = send_http(&app, mcp_body_req(256 * 1024)).await;
    assert_ne!(status, axum::http::StatusCode::PAYLOAD_TOO_LARGE);

    // Ровно MAX_REDIRECT_URIS = 10 допустимо (201) и при count=0 очистка клиентов не вызывается.
    let ten_uris: Vec<String> = (0..10).map(|i| format!("https://example.com/{i}")).collect();
    main_exec.lock().unwrap().clear();
    let (status, _, _) = send_http(
        &app,
        reg_req(
            "198.51.100.9",
            json!({"redirect_uris": ten_uris}).to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CREATED);
    {
        let log = main_exec.lock().unwrap();
        assert!(log
            .iter()
            .any(|(s, _)| s.contains("DELETE FROM mcp_oauth_codes WHERE expires_at <= now()")));
        assert!(log
            .iter()
            .any(|(s, _)| s.contains("DELETE FROM mcp_oauth_tokens WHERE expires_at <= now()")));
        assert!(!log
            .iter()
            .any(|(s, _)| s.contains("DELETE FROM mcp_oauth_clients")));
    }

    // Лимит MAX_DCR_CLIENTS = 200: сначала очистка освобождает место (201), затем всё занято (429).
    let dcr_mock = McpPgMock {
        client_count_override: Mutex::new([200, 199, 200, 200].into_iter().collect()),
        ..Default::default()
    };
    let dcr_exec = dcr_mock.executed.clone();
    let dcr_pg = mock_pg::spawn(dcr_mock);
    let dcr_app = http::router(
        tools_for(&api.url, None),
        pool_for(&dcr_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &dcr_app,
        reg_req(
            "198.51.100.13",
            json!({"redirect_uris": [redirect_uri]}).to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CREATED);
    assert!(dcr_exec
        .lock()
        .unwrap()
        .iter()
        .any(|(s, _)| s.contains("DELETE FROM mcp_oauth_clients")));
    let (status, _, body) = send_http(
        &dcr_app,
        reg_req(
            "198.51.100.13",
            json!({"redirect_uris": [redirect_uri]}).to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);
    assert!(body.contains("too_many_clients"));

    // При count=200 сразу после первого SELECT клиент отклоняется (429) на первом же запросе.
    let dcr_full_pg = mock_pg::spawn(McpPgMock {
        client_count_override: Mutex::new([200, 200].into_iter().collect()),
        ..Default::default()
    });
    let dcr_full_app = http::router(
        tools_for(&api.url, None),
        pool_for(&dcr_full_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, body) = send_http(
        &dcr_full_app,
        reg_req(
            "198.51.100.13",
            json!({"redirect_uris": [redirect_uri]}).to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);
    assert!(body.contains("too_many_clients"));

    // Rate limit на /register (10 запросов -> 11-й 429).
    for _ in 0..10 {
        let (status, _, _) =
            send_http(&app, reg_req("198.51.100.14", json!("x").to_string())).await;
        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    }
    let (status, _, _) = send_http(&app, reg_req("198.51.100.14", json!("x").to_string())).await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);
    // Разделение OAuthRateBucket: исчерпание /token (60 запросов) не блокирует /register (лимит 10) с того же IP.
    for _ in 0..60 {
        let (status, _, _) = send_http(
            &app,
            axum::http::Request::builder()
                .method("POST")
                .uri("/token")
                .header("x-real-ip", "198.51.100.41")
                .header(
                    axum::http::header::CONTENT_TYPE,
                    "application/x-www-form-urlencoded",
                )
                .body(axum::body::Body::from("grant_type=x"))
                .unwrap(),
        )
        .await;
        assert_ne!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);
    }
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header("x-real-ip", "198.51.100.41")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from("grant_type=x"))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);
    let (status, _, _) = send_http(&app, reg_req("198.51.100.41", json!("x").to_string())).await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // Регистрация публичного и конфиденциальных клиентов + клиент с 2 redirect_uris.
    let (status, _, body) = send_http(
        &app,
        reg_req(
            "198.51.100.15",
            json!({
                "client_name": "ChatGPT <Test>",
                "redirect_uris": [redirect_uri],
                "token_endpoint_auth_method": "none"
            })
            .to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CREATED);
    let client_id = serde_json::from_str::<Value>(&body).unwrap()["client_id"]
        .as_str()
        .unwrap()
        .to_string();

    let (status, _, body_two) = send_http(
        &app,
        reg_req(
            "198.51.100.16",
            json!({
                "redirect_uris": [redirect_uri, "http://127.0.0.1:9000/cb"],
                "token_endpoint_auth_method": "client_secret_basic"
            })
            .to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CREATED);
    let reg_two: Value = serde_json::from_str(&body_two).unwrap();
    let cid_basic = reg_two["client_id"].as_str().unwrap().to_string();
    let csec_basic = reg_two["client_secret"].as_str().unwrap().to_string();

    let (status, _, body_post) = send_http(
        &app,
        reg_req(
            "198.51.100.17",
            json!({
                "redirect_uris": [redirect_uri],
                "token_endpoint_auth_method": "client_secret_post"
            })
            .to_string(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::CREATED);
    let reg_post: Value = serde_json::from_str(&body_post).unwrap();
    let cid_post = reg_post["client_id"].as_str().unwrap().to_string();
    let csec_post = reg_post["client_secret"].as_str().unwrap().to_string();

    // /authorize GET & POST: ошибки параметров, resource, client, redirect_uri, базы и rate limit.
    let verifier = "eesti-trainer-pkce-verifier-string-1234567890";
    let challenge = s256_challenge(verifier);
    let make_auth_qs = |cid: &str,
                        ruri: Option<&str>,
                        rtype: &str,
                        meth: &str,
                        chal: &str,
                        res: Option<&str>,
                        scope: Option<&str>,
                        st: Option<&str>| {
        let mut ser = url::form_urlencoded::Serializer::new(String::new());
        ser.append_pair("client_id", cid)
            .append_pair("response_type", rtype)
            .append_pair("code_challenge", chal)
            .append_pair("code_challenge_method", meth);
        if let Some(u) = ruri {
            ser.append_pair("redirect_uri", u);
        }
        if let Some(r) = res {
            ser.append_pair("resource", r);
        }
        if let Some(s) = scope {
            ser.append_pair("scope", s);
        }
        if let Some(v) = st {
            ser.append_pair("state", v);
        }
        ser.finish()
    };

    for bad_qs in [
        make_auth_qs(
            &client_id,
            Some(redirect_uri),
            "token",
            "S256",
            &challenge,
            None,
            None,
            None,
        ),
        make_auth_qs(
            &client_id,
            Some(redirect_uri),
            "code",
            "plain",
            &challenge,
            None,
            None,
            None,
        ),
        make_auth_qs(
            &client_id,
            Some(redirect_uri),
            "code",
            "S256",
            "",
            None,
            None,
            None,
        ),
        make_auth_qs(
            &client_id,
            Some(redirect_uri),
            "code",
            "S256",
            "bad!char",
            None,
            None,
            None,
        ),
        make_auth_qs(
            &client_id,
            Some(redirect_uri),
            "code",
            "S256",
            &challenge,
            Some("https://evil.example"),
            None,
            None,
        ),
        make_auth_qs(
            "missing-client",
            Some(redirect_uri),
            "code",
            "S256",
            &challenge,
            None,
            None,
            None,
        ),
        make_auth_qs(
            &cid_basic, None, "code", "S256", &challenge, None, None, None,
        ),
        make_auth_qs(
            &client_id,
            Some("https://other.example/cb"),
            "code",
            "S256",
            &challenge,
            None,
            None,
            None,
        ),
    ] {
        let (status, _, _) = send_http(
            &app,
            axum::http::Request::builder()
                .uri(format!("/authorize?{bad_qs}"))
                .header("x-real-ip", "198.51.100.20")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    }

    // Опущенный redirect_uri у клиента с 1 URI + scope + state + resource.
    let qs_implicit_uri = make_auth_qs(
        &client_id,
        None,
        "code",
        "S256",
        &challenge,
        Some("https://ee.hara.center/mcp"),
        Some("mcp"),
        Some("st-1"),
    );
    let (status, _, html) = send_http(
        &app,
        axum::http::Request::builder()
            .uri(format!("/authorize?{qs_implicit_uri}"))
            .header("x-real-ip", "198.51.100.20")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(html.contains("ChatGPT &lt;Test&gt;") && html.contains(r#"name="scope""#));

    // Страница согласия без state.
    let qs_no_state = make_auth_qs(
        &client_id,
        Some(redirect_uri),
        "code",
        "S256",
        &challenge,
        None,
        None,
        None,
    );
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .uri(format!("/authorize?{qs_no_state}"))
            .header("x-real-ip", "198.51.100.20")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);

    // Ошибки базы на /authorize GET.
    let ok_qs = make_auth_qs(
        &client_id,
        Some(redirect_uri),
        "code",
        "S256",
        &challenge,
        None,
        None,
        Some("s"),
    );
    let (status, _, _) = send_http(
        &bad_app,
        axum::http::Request::builder()
            .uri(format!("/authorize?{ok_qs}"))
            .header("x-real-ip", "198.51.100.21")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let sel_err_pg = mock_pg::spawn(McpPgMock {
        fail_exec_contains: Some("SELECT client_name, redirect_uris"),
        ..Default::default()
    });
    let sel_err_app = http::router(
        tools_for(&api.url, None),
        pool_for(&sel_err_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &sel_err_app,
        axum::http::Request::builder()
            .uri(format!("/authorize?{ok_qs}"))
            .header("x-real-ip", "198.51.100.21")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    // Rate limit на /authorize GET (60 -> 61-й 429).
    for _ in 0..60 {
        let _ = send_http(
            &app,
            axum::http::Request::builder()
                .uri("/authorize?client_id=x&response_type=bad&code_challenge=c&code_challenge_method=S256")
                .header("x-real-ip", "198.51.100.22")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await;
    }
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .uri("/authorize?client_id=x&response_type=bad&code_challenge=c&code_challenge_method=S256")
            .header("x-real-ip", "198.51.100.22")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);

    // POST /authorize: неверные параметры, неверный токен (401), ошибки базы и успех без state и со state.
    let post_form = |uri: &str, ip: &str, body: String| {
        axum::http::Request::builder()
            .method("POST")
            .uri(uri)
            .header("x-real-ip", ip)
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(axum::body::Body::from(body))
            .unwrap()
    };
    let (status, _, _) = send_http(
        &app,
        post_form(
            "/authorize",
            "198.51.100.23",
            format!("{ok_qs}&token=wrong-token"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/authorize",
            "198.51.100.23",
            "client_id=x&response_type=bad&code_challenge=c&code_challenge_method=S256&token=t"
                .into(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // Ошибка INSERT INTO mcp_oauth_codes -> 500.
    let code_err_mock = McpPgMock {
        fail_exec_contains: Some("INSERT INTO mcp_oauth_codes"),
        ..Default::default()
    };
    code_err_mock.clients.lock().unwrap().insert(
        client_id.clone(),
        OAuthClientRec {
            name: "C".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "none".into(),
            secret_hash: None,
        },
    );
    let code_err_pg = mock_pg::spawn(code_err_mock);
    let code_err_app = http::router(
        tools_for(&api.url, None),
        pool_for(&code_err_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &code_err_app,
        post_form(
            "/authorize",
            "198.51.100.23",
            format!("{ok_qs}&token={TEST_MCP_TOKEN}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let verified_pool_for = |url: &str| -> Pool {
        let cfg: tokio_postgres::Config = url.parse().unwrap();
        let mgr = deadpool_postgres::Manager::from_config(
            cfg,
            NoTls,
            deadpool_postgres::ManagerConfig {
                recycling_method: deadpool_postgres::RecyclingMethod::Verified,
            },
        );
        Pool::builder(mgr).max_size(4).build().unwrap()
    };

    // Потеря базы между verify_authorize и INSERT INTO mcp_oauth_codes -> 500.
    let drop_pg_mock = McpPgMock {
        drop_after_contains: Some("SELECT client_name, redirect_uris"),
        ..Default::default()
    };
    drop_pg_mock.clients.lock().unwrap().insert(
        client_id.clone(),
        OAuthClientRec {
            name: "C".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "none".into(),
            secret_hash: None,
        },
    );
    let drop_pg = mock_pg::spawn(drop_pg_mock);
    let drop_app = http::router(
        tools_for(&api.url, None),
        verified_pool_for(&drop_pg.url),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &drop_app,
        post_form(
            "/authorize",
            "198.51.100.24",
            format!("{ok_qs}&token={TEST_MCP_TOKEN}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    // Некорректный redirect_uri, уже лежащий в базе -> 400.
    let bad_uri_mock = McpPgMock::default();
    bad_uri_mock.clients.lock().unwrap().insert(
        "bad-uri-client".into(),
        OAuthClientRec {
            name: "Bad".into(),
            uris: vec!["not a url".into()],
            auth_method: "none".into(),
            secret_hash: None,
        },
    );
    let bad_uri_pg = mock_pg::spawn(bad_uri_mock);
    let bad_uri_app = http::router(
        tools_for(&api.url, None),
        pool_for(&bad_uri_pg.url).unwrap(),
        config.clone(),
    );
    let bad_uri_qs = make_auth_qs(
        "bad-uri-client",
        None,
        "code",
        "S256",
        &challenge,
        None,
        None,
        None,
    );
    let (status, _, _) = send_http(
        &bad_uri_app,
        post_form(
            "/authorize",
            "198.51.100.24",
            format!("{bad_uri_qs}&token={TEST_MCP_TOKEN}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // Rate limit на /authorize POST (30 -> 31-й 429).
    for _ in 0..30 {
        let _ = send_http(
            &app,
            post_form(
                "/authorize",
                "198.51.100.25",
                "client_id=x&response_type=bad&code_challenge=c&code_challenge_method=S256&token=t"
                    .into(),
            ),
        )
        .await;
    }
    let (status, _, _) = send_http(
        &app,
        post_form(
            "/authorize",
            "198.51.100.25",
            "client_id=x&response_type=bad&code_challenge=c&code_challenge_method=S256&token=t"
                .into(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);

    // Успешная авторизация без state и со state -> получение code.
    let no_state_qs = make_auth_qs(
        &client_id,
        Some(redirect_uri),
        "code",
        "S256",
        &challenge,
        None,
        None,
        None,
    );
    let (status, headers, _) = send_http(
        &app,
        post_form(
            "/authorize",
            "198.51.100.26",
            format!("{no_state_qs}&token={TEST_MCP_TOKEN}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::FOUND);
    let loc_no_state = url::Url::parse(
        headers
            .get(axum::http::header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap(),
    )
    .unwrap();
    let code_no_state = loc_no_state
        .query_pairs()
        .find(|(k, _)| k == "code")
        .unwrap()
        .1
        .into_owned();
    assert!(loc_no_state.query_pairs().all(|(k, _)| k != "state"));

    let (status, headers, _) = send_http(
        &app,
        post_form(
            "/authorize",
            "198.51.100.26",
            format!("{ok_qs}&token={TEST_MCP_TOKEN}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::FOUND);
    let loc = url::Url::parse(
        headers
            .get(axum::http::header::LOCATION)
            .unwrap()
            .to_str()
            .unwrap(),
    )
    .unwrap();
    let code_ok = loc
        .query_pairs()
        .find(|(k, _)| k == "code")
        .unwrap()
        .1
        .into_owned();

    // /token: проверки authenticate_client, grant_type, exchange_code, rotate_refresh_token, issue_tokens и rate limit.
    use base64::{engine::general_purpose::STANDARD, Engine};
    // 1) Несовпадающий Basic client_id vs form client_id, и отсутствие client_id -> 400.
    let (status, _, _) = send_http(
        &app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header("x-real-ip", "198.51.100.30")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .header(
                axum::http::header::AUTHORIZATION,
                format!("Basic {}", STANDARD.encode("other:sec")),
            )
            .body(axum::body::Body::from(format!(
                "grant_type=authorization_code&client_id={client_id}"
            )))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            "grant_type=authorization_code&client_id=".into(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // 2) База недоступна / ошибка SELECT клиента -> 500, неизвестный клиент -> 401.
    let (status, _, _) = send_http(
        &bad_app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={client_id}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let auth_sel_err_pg = mock_pg::spawn(McpPgMock {
        fail_exec_contains: Some("SELECT token_endpoint_auth_method"),
        ..Default::default()
    });
    let auth_sel_err_app = http::router(
        tools_for(&api.url, None),
        pool_for(&auth_sel_err_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &auth_sel_err_app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={client_id}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            "grant_type=authorization_code&client_id=unknown".into(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // 3) Публичный клиент с секретом, basic без Basic, post без secret, неподдерживаемый метод в БД -> 401.
    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={client_id}&client_secret=extra"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={cid_basic}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={cid_post}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    let weird_method_mock = McpPgMock::default();
    weird_method_mock.clients.lock().unwrap().insert(
        "weird".into(),
        OAuthClientRec {
            name: "W".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "private_key_jwt".into(),
            secret_hash: None,
        },
    );
    let weird_pg = mock_pg::spawn(weird_method_mock);
    let weird_app = http::router(
        tools_for(&api.url, None),
        pool_for(&weird_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &weird_app,
        post_form(
            "/token",
            "198.51.100.30",
            "grant_type=authorization_code&client_id=weird".into(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // 4) Unsupported grant_type, missing code/verifier, wrong redirect_uri / client / verifier, missing refresh_token.
    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=client_credentials&client_id={client_id}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={client_id}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={client_id}&redirect_uri=https://wrong.example&code={code_no_state}&code_verifier={verifier}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // Повторный code после неудачи уже удалён -> invalid_grant.
    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=authorization_code&client_id={client_id}&redirect_uri={redirect_uri}&code={code_no_state}&code_verifier={verifier}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.30",
            format!("grant_type=refresh_token&client_id={client_id}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    // 5) Успешный обмен code_ok -> access & refresh, вызов /mcp, rotate_refresh_token, повтор старого refresh, revoke -> 401.
    let (status, _, body) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.31",
            format!("grant_type=authorization_code&client_id={client_id}&redirect_uri={redirect_uri}&code={code_ok}&code_verifier={verifier}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let tokens: Value = serde_json::from_str(&body).unwrap();
    let access_token = tokens["access_token"].as_str().unwrap().to_string();
    let refresh_token = tokens["refresh_token"].as_str().unwrap().to_string();

    let (status, _, mcp_body) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(&access_token),
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "list_colors", "arguments": {}}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(mcp_body.contains("punane"));

    let (status, _, body) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.31",
            format!("grant_type=refresh_token&client_id={client_id}&refresh_token={refresh_token}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let rotated: Value = serde_json::from_str(&body).unwrap();
    let access_2 = rotated["access_token"].as_str().unwrap().to_string();

    let (status, _, _) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.31",
            format!("grant_type=refresh_token&client_id={client_id}&refresh_token={refresh_token}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);

    let (status, _, _) = send_http(
        &app,
        post_form("/revoke", "198.51.100.31", format!("token={access_2}")),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (status, _, _) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(&access_2),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // 6) Basic и Post клиенты проходят проверку секрета и обменивают код.
    for (cid, csec, is_basic) in [
        (&cid_basic, &csec_basic, true),
        (&cid_post, &csec_post, false),
    ] {
        let qs = make_auth_qs(
            cid,
            Some(redirect_uri),
            "code",
            "S256",
            &challenge,
            None,
            None,
            None,
        );
        let (status, headers, _) = send_http(
            &app,
            post_form(
                "/authorize",
                "198.51.100.32",
                format!("{qs}&token={TEST_MCP_TOKEN}"),
            ),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::FOUND);
        let loc = url::Url::parse(
            headers
                .get(axum::http::header::LOCATION)
                .unwrap()
                .to_str()
                .unwrap(),
        )
        .unwrap();
        let ccode = loc
            .query_pairs()
            .find(|(k, _)| k == "code")
            .unwrap()
            .1
            .into_owned();

        let mut bad_req = axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header("x-real-ip", "198.51.100.32")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            );
        let bad_body = if is_basic {
            bad_req = bad_req.header(
                axum::http::header::AUTHORIZATION,
                format!("Basic {}", STANDARD.encode(format!("{cid}:wrong"))),
            );
            format!("grant_type=authorization_code&redirect_uri={redirect_uri}&code={ccode}&code_verifier={verifier}")
        } else {
            format!("grant_type=authorization_code&client_id={cid}&client_secret=wrong&redirect_uri={redirect_uri}&code={ccode}&code_verifier={verifier}")
        };
        let (status, _, _) = send_http(
            &app,
            bad_req.body(axum::body::Body::from(bad_body)).unwrap(),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

        let mut ok_req = axum::http::Request::builder()
            .method("POST")
            .uri("/token")
            .header("x-real-ip", "198.51.100.32")
            .header(
                axum::http::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            );
        let ok_body = if is_basic {
            ok_req = ok_req.header(
                axum::http::header::AUTHORIZATION,
                format!("Basic {}", STANDARD.encode(format!("{cid}:{csec}"))),
            );
            format!("grant_type=authorization_code&redirect_uri={redirect_uri}&code={ccode}&code_verifier={verifier}")
        } else {
            format!("grant_type=authorization_code&client_id={cid}&client_secret={csec}&redirect_uri={redirect_uri}&code={ccode}&code_verifier={verifier}")
        };
        let (status, _, _) =
            send_http(&app, ok_req.body(axum::body::Body::from(ok_body)).unwrap()).await;
        assert_eq!(status, axum::http::StatusCode::OK);
    }

    // 7) Ошибки БД в exchange_code, rotate_refresh_token, issue_tokens и revoke.
    for (simple_fail, exec_fail) in [
        (None, Some("DELETE FROM mcp_oauth_codes")),
        (Some("START TRANSACTION"), None),
        (None, Some("INSERT INTO mcp_oauth_tokens")),
        (Some("COMMIT"), None),
    ] {
        let fmock = McpPgMock {
            fail_simple_contains: simple_fail,
            fail_exec_contains: exec_fail,
            ..Default::default()
        };
        fmock.clients.lock().unwrap().insert(
            "c1".into(),
            OAuthClientRec {
                name: "C1".into(),
                uris: vec![redirect_uri.into()],
                auth_method: "none".into(),
                secret_hash: None,
            },
        );
        fmock.codes.lock().unwrap().insert(
            http::hash_token("raw-code"),
            OAuthCodeRec {
                client_id: "c1".into(),
                redirect_uri: redirect_uri.into(),
                challenge: challenge.clone(),
            },
        );
        let fpg = mock_pg::spawn(fmock);
        let fapp = http::router(
            tools_for(&api.url, None),
            pool_for(&fpg.url).unwrap(),
            config.clone(),
        );
        let (status, _, _) = send_http(
            &fapp,
            post_form(
                "/token",
                "198.51.100.33",
                format!("grant_type=authorization_code&client_id=c1&redirect_uri={redirect_uri}&code=raw-code&code_verifier={verifier}"),
            ),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    }

    let ref_err_mock = McpPgMock {
        fail_exec_contains: Some("DELETE FROM mcp_oauth_tokens"),
        ..Default::default()
    };
    ref_err_mock.clients.lock().unwrap().insert(
        "c1".into(),
        OAuthClientRec {
            name: "C1".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "none".into(),
            secret_hash: None,
        },
    );
    let ref_err_pg = mock_pg::spawn(ref_err_mock);
    let ref_err_app = http::router(
        tools_for(&api.url, None),
        pool_for(&ref_err_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &ref_err_app,
        post_form(
            "/token",
            "198.51.100.33",
            "grant_type=refresh_token&client_id=c1&refresh_token=rt".into(),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let (status, _, _) = send_http(
        &bad_app,
        post_form("/revoke", "198.51.100.33", "token=abc".into()),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    let (status, _, _) = send_http(
        &ref_err_app,
        post_form("/revoke", "198.51.100.33", "token=abc&client_id=c1".into()),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    // Потеря базы сразу после SELECT в authenticate_client (для exchange_code, rotate_refresh_token и issue_tokens).
    for (grant_qs, drop_pat) in [
        (
            format!("grant_type=authorization_code&client_id=c1&redirect_uri={redirect_uri}&code=c&code_verifier={verifier}"),
            "SELECT token_endpoint_auth_method",
        ),
        (
            "grant_type=refresh_token&client_id=c1&refresh_token=rt".to_string(),
            "SELECT token_endpoint_auth_method",
        ),
        (
            format!("grant_type=authorization_code&client_id=c1&redirect_uri={redirect_uri}&code=raw-code&code_verifier={verifier}"),
            "DELETE FROM mcp_oauth_codes",
        ),
    ] {
        let dmock = McpPgMock {
            drop_after_contains: Some(drop_pat),
            ..Default::default()
        };
        dmock.clients.lock().unwrap().insert(
            "c1".into(),
            OAuthClientRec {
                name: "C1".into(),
                uris: vec![redirect_uri.into()],
                auth_method: "none".into(),
                secret_hash: None,
            },
        );
        dmock.codes.lock().unwrap().insert(
            http::hash_token("raw-code"),
            OAuthCodeRec {
                client_id: "c1".into(),
                redirect_uri: redirect_uri.into(),
                challenge: challenge.clone(),
            },
        );
        let dpg = mock_pg::spawn(dmock);
        let dapp = http::router(
            tools_for(&api.url, None),
            verified_pool_for(&dpg.url),
            config.clone(),
        );
        let (status, _, _) = send_http(&dapp, post_form("/token", "198.51.100.34", grant_qs)).await;
        assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
    }

    // Rate limit на /token и /revoke (60 -> 61-й 429).
    for _ in 0..60 {
        let _ = send_http(
            &app,
            post_form("/token", "198.51.100.35", "grant_type=x".into()),
        )
        .await;
        let _ = send_http(
            &app,
            post_form("/revoke", "198.51.100.35", "token=x".into()),
        )
        .await;
    }
    let (status, _, _) = send_http(
        &app,
        post_form("/token", "198.51.100.35", "grant_type=x".into()),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);
    let (status, _, _) = send_http(
        &app,
        post_form("/revoke", "198.51.100.35", "token=x".into()),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::TOO_MANY_REQUESTS);

    // Статический Bearer EESTI_MCP_TOKEN работает на /mcp.
    let (status, _, body) = post_mcp_json(
        &app,
        "ee.hara.center",
        Some(TEST_MCP_TOKEN),
        json!({"jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": {"name": "list_colors", "arguments": {}}}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert!(body.contains("punane"));

    // Проверка OAuth RFC ошибок на неподдерживаемые code_challenge_method / grant_type.
    let (status, _, body) = send_http(
        &app,
        axum::http::Request::builder()
            .uri("/authorize?client_id=x&response_type=code&code_challenge=c&code_challenge_method=plain")
            .header("x-real-ip", "198.51.100.36")
            .body(axum::body::Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    let err: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(err["error"], "invalid_request");

    let (status, _, body) = send_http(
        &app,
        post_form(
            "/token",
            "198.51.100.36",
            format!("grant_type=client_credentials&client_id={client_id}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::BAD_REQUEST);
    let err: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(err["error"], "unsupported_grant_type");

    // /revoke для конфиденциального клиента: без авторизации 401, чужой клиент не удаляет, владелец удаляет.
    let rev_mock = McpPgMock::default();
    let conf_secret = "conf-secret-value-for-revoke-test";
    let tok_raw = "conf-access-token-value-for-revoke-test";
    rev_mock.clients.lock().unwrap().insert(
        "conf".into(),
        OAuthClientRec {
            name: "Conf".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "client_secret_post".into(),
            secret_hash: Some(http::hash_token(conf_secret)),
        },
    );
    rev_mock.clients.lock().unwrap().insert(
        "conf_basic".into(),
        OAuthClientRec {
            name: "ConfBasic".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "client_secret_basic".into(),
            secret_hash: Some(http::hash_token(conf_secret)),
        },
    );
    rev_mock.clients.lock().unwrap().insert(
        "other".into(),
        OAuthClientRec {
            name: "Other".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "none".into(),
            secret_hash: None,
        },
    );
    let tok_hash = http::hash_token(tok_raw);
    rev_mock.tokens.lock().unwrap().insert(
        tok_hash.clone(),
        OAuthTokenRec {
            client_id: "conf".into(),
            kind: "access".into(),
        },
    );
    let rev_pg = mock_pg::spawn(rev_mock);
    let rev_app = http::router(
        tools_for(&api.url, None),
        pool_for(&rev_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, body) = send_http(
        &rev_app,
        post_form("/revoke", "198.51.100.37", format!("token={tok_raw}")),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);
    let err: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(err["error"], "invalid_client");
    let (status, _, _) = post_mcp_json(
        &rev_app,
        "ee.hara.center",
        Some(tok_raw),
        json!({"jsonrpc": "2.0", "id": 7, "method": "tools/list"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);

    let (status, _, _) = send_http(
        &rev_app,
        post_form(
            "/revoke",
            "198.51.100.37",
            format!("token={tok_raw}&client_id=other"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (status, _, _) = post_mcp_json(
        &rev_app,
        "ee.hara.center",
        Some(tok_raw),
        json!({"jsonrpc": "2.0", "id": 8, "method": "tools/list"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);

    let (status, _, _) = send_http(
        &rev_app,
        post_form(
            "/revoke",
            "198.51.100.37",
            format!("token={tok_raw}&client_id=conf&client_secret={conf_secret}"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);
    let (status, _, _) = post_mcp_json(
        &rev_app,
        "ee.hara.center",
        Some(tok_raw),
        json!({"jsonrpc": "2.0", "id": 9, "method": "tools/list"}),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);

    // Проверка REFRESH_TTL_SECS (30 * 86_400) в параметрах INSERT INTO mcp_oauth_tokens.
    {
        let ttls = main_ttls.lock().unwrap();
        assert!(
            ttls.iter().any(|(kind, ttl)| kind == "refresh" && *ttl == 30 * 86_400),
            "expected refresh TTL 30*86400 in {ttls:?}"
        );
    }

    // Basic Auth с совпадающим form client_id проходит успешно (не invalid_request).
    let (status, _, _) = send_http(
        &rev_app,
        axum::http::Request::builder()
            .method("POST")
            .uri("/revoke")
            .header("x-real-ip", "198.51.100.39")
            .header(axum::http::header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .header(
                axum::http::header::AUTHORIZATION,
                format!(
                    "Basic {}",
                    base64::Engine::encode(
                        &base64::engine::general_purpose::STANDARD,
                        format!("conf_basic:{conf_secret}")
                    )
                ),
            )
            .body(axum::body::Body::from(format!("token={tok_raw}&client_id=conf_basic")))
            .unwrap(),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::OK);

    // /revoke: неверный секрет клиента (401), ошибка SELECT владельца (500) и ошибка DELETE публичного токена (500).
    let (status, _, body) = send_http(
        &rev_app,
        post_form(
            "/revoke",
            "198.51.100.38",
            format!("token={tok_raw}&client_id=conf&client_secret=wrong-secret"),
        ),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::UNAUTHORIZED);
    let err: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(err["error"], "invalid_client");

    let sel_err_pg = mock_pg::spawn(McpPgMock {
        fail_exec_contains: Some("SELECT c.token_endpoint_auth_method"),
        ..Default::default()
    });
    let sel_err_app = http::router(
        tools_for(&api.url, None),
        pool_for(&sel_err_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &sel_err_app,
        post_form("/revoke", "198.51.100.39", "token=abc".into()),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);

    let pub_del_err_mock = McpPgMock {
        fail_exec_contains: Some("DELETE FROM mcp_oauth_tokens WHERE token_hash = $1"),
        ..Default::default()
    };
    pub_del_err_mock.clients.lock().unwrap().insert(
        "pub".into(),
        OAuthClientRec {
            name: "Pub".into(),
            uris: vec![redirect_uri.into()],
            auth_method: "none".into(),
            secret_hash: None,
        },
    );
    let pub_tok = "public-token-delete-error";
    pub_del_err_mock.tokens.lock().unwrap().insert(
        http::hash_token(pub_tok),
        OAuthTokenRec {
            client_id: "pub".into(),
            kind: "access".into(),
        },
    );
    let pub_del_err_pg = mock_pg::spawn(pub_del_err_mock);
    let pub_del_err_app = http::router(
        tools_for(&api.url, None),
        pool_for(&pub_del_err_pg.url).unwrap(),
        config.clone(),
    );
    let (status, _, _) = send_http(
        &pub_del_err_app,
        post_form("/revoke", "198.51.100.40", format!("token={pub_tok}")),
    )
    .await;
    assert_eq!(status, axum::http::StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
fn oauth_enums_and_redacted_token_newtypes_work_safely() {
    use http::{
        AccessToken, AuthorizationCode, ClientId, ClientSecret, CodeChallengeMethod, HttpConfig,
        OAuthGrantType, OAuthResponseType, RefreshToken,
    };

    assert_eq!(OAuthResponseType::Code.to_string(), "code");
    assert_eq!(
        "code".parse::<OAuthResponseType>(),
        Ok(OAuthResponseType::Code)
    );
    assert!("token".parse::<OAuthResponseType>().is_err());

    assert_eq!(
        OAuthGrantType::AuthorizationCode.to_string(),
        "authorization_code"
    );
    assert_eq!(OAuthGrantType::RefreshToken.to_string(), "refresh_token");
    assert_eq!(
        "authorization_code".parse::<OAuthGrantType>(),
        Ok(OAuthGrantType::AuthorizationCode)
    );
    assert_eq!(
        "refresh_token".parse::<OAuthGrantType>(),
        Ok(OAuthGrantType::RefreshToken)
    );
    assert!("client_credentials".parse::<OAuthGrantType>().is_err());

    assert_eq!(CodeChallengeMethod::S256.to_string(), "S256");
    assert_eq!(
        "S256".parse::<CodeChallengeMethod>(),
        Ok(CodeChallengeMethod::S256)
    );
    assert!("plain".parse::<CodeChallengeMethod>().is_err());

    let client_id = ClientId::new("client-123");
    assert!(format!("{client_id:?}").contains("client-123"));

    let access = AccessToken::new("super-secret-access-value");
    let refresh = RefreshToken::new("super-secret-refresh-value");
    let secret = ClientSecret::new("super-secret-client-value");
    let code = AuthorizationCode::generate();
    assert_eq!(format!("{access:?}"), "[REDACTED]");
    assert_eq!(format!("{refresh:?}"), "[REDACTED]");
    assert_eq!(format!("{secret:?}"), "[REDACTED]");
    assert_eq!(format!("{code:?}"), "[REDACTED]");
    assert!(!format!("{access:?}").contains("super-secret"));
    assert!(!format!("{refresh:?}").contains("super-secret"));
    assert!(!format!("{secret:?}").contains("super-secret"));

    let cfg = HttpConfig::new("127.0.0.1:0", "https://ee.hara.center", TEST_MCP_TOKEN).unwrap();
    let cfg_dbg = format!("{cfg:?}");
    assert!(cfg_dbg.contains("[REDACTED]"));
    assert!(!cfg_dbg.contains(TEST_MCP_TOKEN));
}
