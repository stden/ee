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
}

#[test]
fn tables_and_columns_are_checked_by_name() {
    assert_eq!(find_table("verbs").unwrap().name, "verbs");
    assert!(find_table("progress").is_err());
    assert_eq!(sql_type("id"), "integer");
    assert_eq!(sql_type("theme_id"), "integer");
    assert_eq!(sql_type("word"), "text");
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
    assert!(
        unreachable.list_colors().await.is_err(),
        "недоступный API — ошибка инструмента"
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
    assert!(tools.dictionary_check().await.is_err());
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
    assert_eq!(http::bearer_token(&headers), Some("abc-123"));
    headers.insert(
        axum::http::header::AUTHORIZATION,
        "Bearer two words".parse().unwrap(),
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
        Some(("id:1".to_string(), "sec+ret".to_string()))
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
