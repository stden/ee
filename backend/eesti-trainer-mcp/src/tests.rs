use super::*;
use eesti_trainer_core::schema::CREATE_DICTIONARY;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::io::AsyncReadExt;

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
            name.trim().eq_ignore_ascii_case("content-length").then(|| value.trim().parse().unwrap_or(0))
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
    (method, path, String::from_utf8_lossy(&buffer[head_end..end]).into_owned())
}

// Ответ по пути без query; POST /progress принимается, а слово "broken" получает 500.
fn answer(method: &str, path: &str, body: &str, routes: &[(String, String)]) -> (&'static str, String) {
    if method == "POST" && path == "/progress" {
        if body.contains("\"broken\"") {
            return ("500 Internal Server Error", r#"{"error":"сбой"}"#.to_string());
        }
        return ("200 OK", r#"{"ok":true}"#.to_string());
    }
    let bare = path.split('?').next().unwrap_or_default();
    match routes.iter().find(|(route, _)| route == bare) {
        Some((_, response)) => ("200 OK", response.clone()),
        None => ("404 Not Found", r#"{"error":"нет такого пути"}"#.to_string()),
    }
}

async fn fake_api(routes: &[(&str, &str)]) -> Api {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let routes: Vec<(String, String)> = routes.iter().map(|(path, body)| (path.to_string(), body.to_string())).collect();
    let requests = Arc::new(Mutex::new(Vec::new()));
    let api = Api { url, requests: requests.clone() };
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
    assert_eq!((entries[0].theme.as_str(), entries[0].word.as_str(), entries[0].en.as_str()), ("A", "Kass", "cat"));
    assert_eq!((entries[1].theme.as_str(), entries[1].en.as_str(), entries[1].ru.as_str()), ("B", "", ""));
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
    assert_eq!(learned.len(), 2, "строка без слова тоже попадает, как пустое слово");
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

    assert_eq!(clean_value(verbs, "picture", Some("  ")).unwrap(), None, "пустое nullable-поле очищается");
    assert!(clean_value(exercises, "word", Some(" ")).is_err(), "пустое обязательное поле не принимается");
    assert!(clean_value(exercises, "word", None).is_err());
    assert_eq!(clean_value(verbs, "highlight", Some(" ")).unwrap(), Some(String::new()), "пустая подсветка допустима");
    assert_eq!(clean_value(verbs, "ma_color", Some("cyan")).unwrap(), Some("cyan".to_string()));
    assert!(clean_value(verbs, "ma_color", Some("pink")).unwrap_err().contains("допустимы green"));
    assert!(clean_value(verbs, "highlight", Some("bogus")).is_err());
    assert_eq!(clean_value(verbs, "highlight", Some("forms")).unwrap(), Some("forms".to_string()));
    assert!(clean_value(b1_words, "theme_id", Some("abc")).is_err());
    assert_eq!(clean_value(b1_words, "theme_id", Some("7")).unwrap(), Some("7".to_string()));
    assert_eq!(clean_value(gradation, "picture", None).unwrap(), None);
    assert_eq!(clean_value(exercises, "word", Some(" Tere ")).unwrap(), Some("Tere".to_string()));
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

    let all = text_of(tools.list_exercises(Parameters(ListArgs { difficulty: None })).await.unwrap());
    assert_eq!(all.as_array().unwrap().len(), 2);
    let beginner = text_of(tools.list_exercises(Parameters(ListArgs { difficulty: Some("Beginner".into()) })).await.unwrap());
    assert_eq!(beginner.as_array().unwrap().len(), 1);
    let one = text_of(tools.get_exercise(Parameters(GetArgs { id: 2 })).await.unwrap());
    assert_eq!(one["word"], "ma sõin");
    assert!(tools.get_exercise(Parameters(GetArgs { id: 99 })).await.is_err());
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
    assert_eq!(text_of(tools.list_verbs().await.unwrap())[0]["ma"], "lugema");
    assert_eq!(text_of(tools.list_gradation().await.unwrap())[0]["id"], 2);
    assert_eq!(text_of(tools.list_progress().await.unwrap())[0]["word"], "tere");
}

#[tokio::test]
async fn vocabulary_list_filters_by_theme() {
    let api = fake_api(&[("/vocabulary", VOCABULARY)]).await;
    let tools = tools_for(&api.url, None);
    let all = text_of(tools.list_vocabulary(Parameters(ThemeArgs { theme: None })).await.unwrap());
    assert_eq!(all["themes"].as_array().unwrap().len(), 2);
    let only_b = text_of(tools.list_vocabulary(Parameters(ThemeArgs { theme: Some("B".into()) })).await.unwrap());
    assert_eq!(only_b["themes"].as_array().unwrap().len(), 1);
    assert_eq!(only_b["themes"][0]["theme"], "B");
}

#[tokio::test]
async fn answer_journal_builds_its_query() {
    let api = fake_api(&[("/answers", "[]")]).await;
    let tools = tools_for(&api.url, None);
    tools.list_answers(Parameters(AnswersArgs { word: Some("lugema x/ü".into()), limit: Some(7) })).await.unwrap();
    tools.list_answers(Parameters(AnswersArgs { word: None, limit: None })).await.unwrap();
    let paths: Vec<String> = api.requests().into_iter().map(|(_, path, _)| path).collect();
    assert_eq!(paths, ["/answers?limit=7&word=lugema%20x%2F%C3%BC", "/answers?limit=100"]);
}

#[tokio::test]
async fn vocabulary_next_skips_learned_words_and_respects_theme() {
    let api = fake_api(&[("/vocabulary", VOCABULARY), ("/progress", r#"[{"word":"kass","streak":3}]"#)]).await;
    let tools = tools_for(&api.url, None);

    // В теме A выучено "Kass", остаётся "koer" с номером 1.
    let theme_a = text_of(tools.vocabulary_next(Parameters(ThemeArgs { theme: Some("A".into()) })).await.unwrap());
    assert_eq!((theme_a["id"].as_u64(), theme_a["en"].as_str()), (Some(1), Some("dog")));

    assert_eq!(theme_a["tr"], "köpek");

    // Без темы кандидаты — "koer", "auto" и "broken".
    let any = text_of(tools.vocabulary_next(Parameters(ThemeArgs { theme: None })).await.unwrap());
    assert!([1, 2, 3].contains(&any["id"].as_u64().unwrap()));

    let empty = text_of(tools.vocabulary_next(Parameters(ThemeArgs { theme: Some("C".into()) })).await.unwrap());
    assert_eq!(empty["message"], "Все слова выбранной темы уже выучены");
}

#[tokio::test]
async fn vocabulary_check_grades_and_records_answers() {
    let api = fake_api(&[("/vocabulary", VOCABULARY)]).await;
    let tools = tools_for(&api.url, None);

    let right = text_of(tools.vocabulary_check(Parameters(CheckArgs { id: 1, answer: "  KOER  ".into() })).await.unwrap());
    assert_eq!(right["correct"], true);
    assert_eq!(right["word"], "koer");
    assert_eq!(right["tr"], "köpek");
    let wrong = text_of(tools.vocabulary_check(Parameters(CheckArgs { id: 1, answer: "kass".into() })).await.unwrap());
    assert_eq!(wrong["correct"], false);

    let posted: Vec<String> = api.requests().into_iter().filter(|(method, _, _)| method == "POST").map(|(_, _, body)| body).collect();
    assert_eq!(posted.len(), 2);
    assert!(posted[0].contains("\"correct\":true") && posted[1].contains("\"correct\":false"));

    assert!(tools.vocabulary_check(Parameters(CheckArgs { id: 99, answer: "x".into() })).await.is_err());
}

#[tokio::test]
async fn failed_recording_is_reported_as_error() {
    let api = fake_api(&[("/vocabulary", VOCABULARY)]).await;
    let tools = tools_for(&api.url, None);
    // Слово "broken" (id 3) заставляет фейковый API ответить 500 на запись.
    assert!(tools.vocabulary_check(Parameters(CheckArgs { id: 3, answer: "broken".into() })).await.is_err());
}

#[tokio::test]
async fn api_errors_and_missing_routes_are_reported() {
    let api = fake_api(&[]).await;
    let tools = tools_for(&api.url, None);
    assert!(tools.list_colors().await.is_err(), "404 от API — ошибка инструмента");
    let unreachable = tools_for("http://127.0.0.1:1", None);
    assert!(unreachable.list_colors().await.is_err(), "недоступный API — ошибка инструмента");
}

#[tokio::test]
async fn dictionary_tools_need_a_database_address() {
    let tools = tools_for("http://127.0.0.1:1", None);
    let error = tools.dictionary_check().await.unwrap_err();
    assert!(error.message.contains("EESTI_DATABASE_URL не задан"));
    assert!(tools.dictionary_add(Parameters(AddArgs { table: "verbs".into(), fields: json!({}) })).await.is_err());
    assert!(tools
        .dictionary_update(Parameters(UpdateArgs { table: "verbs".into(), id: 1, field: "ru".into(), value: Some("x".into()) }))
        .await
        .is_err());
}

#[tokio::test]
async fn unreachable_database_is_reported() {
    let tools = tools_for("http://127.0.0.1:1", Some("postgres://eesti_trainer@127.0.0.1:1/eesti_trainer_test"));
    assert!(tools.dictionary_check().await.is_err());
}

// ---------- протокол поверх потоков ----------

#[tokio::test]
async fn server_speaks_mcp_over_a_stream() {
    let api = fake_api(&[("/colors", r#"[{"word":"punane"}]"#)]).await;
    let (client_side, server_side) = tokio::io::duplex(64 * 1024);
    let (server_read, server_write) = tokio::io::split(server_side);
    let server = tokio::spawn(async move {
        serve(tools_for(&api.url, None), server_read, server_write).await.map_err(|error| error.to_string())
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
        client_write.write_all(format!("{message}\n").as_bytes()).await.unwrap();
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
    assert!(url.rsplit('/').next().unwrap_or_default().ends_with("_test"), "тестовая база должна оканчиваться на _test");
    Some(url)
}

async fn db_lock_and_client(url: &str) -> (MutexGuard<'static, ()>, tokio_postgres::Client) {
    let guard = DB_LOCK.lock().unwrap_or_else(|poison| poison.into_inner());
    let (client, connection) = tokio_postgres::connect(url, NoTls).await.unwrap();
    tokio::spawn(async move {
        connection.await.unwrap();
    });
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
    let Some(url) = test_database_url() else { return };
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

    let result = text_of(tools_for("http://127.0.0.1:1", Some(&url)).dictionary_check().await.unwrap());
    assert_eq!(result["ok"], false);
    let problems: Vec<String> = result["problems"].as_array().unwrap().iter().map(|problem| problem["problem"].as_str().unwrap().to_string()).collect();
    for expected in [
        "пустое поле word",
        "неизвестный цвет в ma_color",
        "неизвестное значение highlight",
        "цвет плашки должен быть вида #rrggbb",
        "повтор слова",
        "одна форма у нескольких глаголов",
        "тема без слов",
    ] {
        assert!(problems.iter().any(|problem| problem.contains(expected)), "нет проблемы: {expected}");
    }
    cleanup(&client).await;
}

#[tokio::test]
async fn dictionary_update_checks_and_writes_fields() {
    let Some(url) = test_database_url() else { return };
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
    assert_eq!(client.query_one("SELECT tr FROM verbs WHERE id = 9001", &[]).await.unwrap().get::<_, String>(0), "denemek");
    assert!(update("verbs", 9001, "tr", Some(" ")).await.is_err());
    assert!(update("verbs", 9001, "tr", None).await.is_err());
    text_of(update("verbs", 9001, "translation", Some("to check")).await.unwrap());
    let translation: String = client.query_one("SELECT translation FROM verbs WHERE id = 9001", &[]).await.unwrap().get(0);
    assert_eq!(translation, "to check");

    text_of(update("verbs", 9001, "ma_color", Some("cyan")).await.unwrap());
    text_of(update("verbs", 9001, "ma_color", None).await.unwrap());
    let color: Option<String> = client.query_one("SELECT ma_color FROM verbs WHERE id = 9001", &[]).await.unwrap().get(0);
    assert_eq!(color, None, "nullable-поле очищается");
    text_of(update("verbs", 9001, "highlight", Some("")).await.unwrap());
    text_of(update("verbs", 9001, "highlight", Some("n")).await.unwrap());

    assert!(update("verbs", 9001, "ma_color", Some("pink")).await.is_err());
    assert!(update("verbs", 9001, "highlight", Some("bogus")).await.is_err());
    assert!(update("verbs", 9001, "translation", None).await.is_err(), "обязательное поле не очищается");
    assert!(update("verbs", 9001, "id", Some("5")).await.is_err(), "ключ не редактируется");
    assert!(update("nope", 9001, "ru", Some("x")).await.is_err(), "неизвестная таблица");
    assert!(update("verbs", 999_999, "ru", Some("x")).await.is_err(), "нет такой записи");
    assert!(update("b1_words", 1, "theme_id", Some("abc")).await.is_err(), "целое число");
    cleanup(&client).await;
}

#[tokio::test]
async fn dictionary_add_inserts_rows_and_checks_fields() {
    let Some(url) = test_database_url() else { return };
    let (_guard, client) = db_lock_and_client(&url).await;
    let tools = tools_for("http://127.0.0.1:1", Some(&url));
    let add = |table: &str, fields: Value| tools.dictionary_add(Parameters(AddArgs { table: table.into(), fields }));

    assert!(add("verbs", json!("не объект")).await.is_err());
    assert!(add("verbs", json!({"nope": "x"})).await.is_err(), "неизвестная колонка");
    assert!(add("verbs", json!({"id": 9001, "ma": "x"})).await.is_err(), "не хватает обязательных полей");
    assert!(add("exercises", json!({"id": 9001, "word": "x", "translation": "x", "ru": "x", "difficulty": null})).await.is_err());
    assert!(add("verbs", json!({"id": 9001, "ma": "a", "da": "b", "n": "c", "translation": "t", "ru": "р", "highlight": "", "ma_color": "pink"})).await.is_err());

    let verb = add(
        "verbs",
        json!({"id": 9001, "ma": "addma", "da": "addda", "n": "addn", "translation": "t", "ru": "р", "highlight": "", "ma_color": "green"}),
    )
    .await
    .unwrap();
    assert_eq!(text_of(verb)["id"], 9001);
    assert_eq!(client.query_one("SELECT tr FROM verbs WHERE id = 9001", &[]).await.unwrap().get::<_, String>(0), "", "старые клиенты могут не передавать tr");
    let fields = json!({"id": 9002, "ma": "newma", "da": "newda", "n": "newn", "translation": "new", "ru": "новый", "tr": "yeni", "highlight": ""});
    assert!(add("verbs", fields.clone()).await.is_ok());
    assert_eq!(client.query_one("SELECT tr FROM verbs WHERE id = 9002", &[]).await.unwrap().get::<_, String>(0), "yeni");
    for blank in [Value::Null, json!(" ")] {
        let mut invalid = fields.clone();
        invalid["id"] = json!(9003);
        invalid["tr"] = blank;
        assert!(add("verbs", invalid).await.is_err(), "переданное поле tr не может быть пустым");
    }

    client.batch_execute("INSERT INTO b1_themes (id, theme, ru, translation) VALUES (9001, 'added', 'x', 'x')").await.unwrap();
    assert!(add("b1_words", json!({"word": "x", "translation": "x", "ru": "x"})).await.is_err(), "нет theme_id");
    let word = text_of(add("b1_words", json!({"theme_id": 9001, "word": "x", "translation": "x", "ru": "x"})).await.unwrap());
    assert!(word["id"].as_i64().unwrap() > 0, "id присваивает база");
    cleanup(&client).await;
}

#[tokio::test]
async fn dictionary_add_reports_database_failure() {
    let tools = tools_for("http://127.0.0.1:1", Some("postgres://eesti_trainer@127.0.0.1:1/eesti_trainer_test"));
    let result = tools
        .dictionary_add(Parameters(AddArgs {
            table: "verbs".into(),
            fields: json!({"id": 9001, "ma": "a", "da": "b", "n": "c", "translation": "t", "ru": "р", "highlight": ""}),
        }))
        .await;
    assert!(result.is_err());
}
