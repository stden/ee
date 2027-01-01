//! BDD-тесты удалённого MCP-сервера (`--http`): OAuth 2.1, PKCE, Streamable HTTP и инструменты.
//! Адрес базы: `EESTI_TEST_DATABASE_URL` или `EESTI_DATABASE_URL` с заменой на `*_test`.

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
    Json, Router,
};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use cucumber::{given, then, when, writer::Stats, World};
use deadpool_postgres::{Config as PgConfig, ManagerConfig, Pool, RecyclingMethod, Runtime};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicU64, Ordering},
        OnceLock,
    },
    time::{Duration, Instant},
};
use tokio::net::TcpListener;
use tokio_postgres::NoTls;
use url::Url;

const API_BIND: &str = "127.0.0.1:18018";
const MCP_BIND: &str = "127.0.0.1:18019";
const MCP_PUBLIC_URL: &str = "http://127.0.0.1:18019";
const MCP_TOKEN: &str = "bdd-mcp-test-secret-token-0123456789abcdef";
const REDIRECT_URI: &str = "https://chatgpt.com/connector_platform_oauth_redirect";
const FEATURES: &str = "tests/features";
const DB_ADVISORY_LOCK_KEY: i64 = 73_819_201;

static PKCE_COUNTER: AtomicU64 = AtomicU64::new(0);
static RPC_COUNTER: AtomicU64 = AtomicU64::new(1);
static TEST_POOL: OnceLock<Pool> = OnceLock::new();

#[derive(Debug, Default, World)]
pub struct McpWorld {
    status: u16,
    headers: HashMap<String, String>,
    body_text: String,
    body_json: Value,
    client_id: String,
    code_verifier: String,
    code_challenge: String,
    state_param: String,
    auth_code: String,
    access_token: String,
    prev_refresh_token: String,
    refresh_token: String,
    session_id: Option<String>,
    session_token: String,
    tool_names: Vec<String>,
    tool_json: Value,
    tool_error: Option<Value>,
    challenge_id: Option<i64>,
    checked_word: String,
}

fn no_redirect_client() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("HTTP-клиент")
}

fn mcp_url(path: &str) -> String {
    format!("{MCP_PUBLIC_URL}{path}")
}

fn store_response(
    world: &mut McpWorld,
    status: u16,
    headers: &reqwest::header::HeaderMap,
    text: String,
) {
    world.status = status;
    world.headers = headers
        .iter()
        .filter_map(|(k, v)| {
            v.to_str()
                .ok()
                .map(|s| (k.as_str().to_ascii_lowercase(), s.to_string()))
        })
        .collect();
    world.body_text = text.clone();
    world.body_json = serde_json::from_str(&text).unwrap_or(Value::Null);
}

fn parse_mcp_payload(text: &str) -> Value {
    for line in text.lines() {
        if let Some(data) = line.strip_prefix("data:") {
            let trimmed = data.trim();
            if !trimmed.is_empty() {
                if let Ok(parsed) = serde_json::from_str::<Value>(trimmed) {
                    return parsed;
                }
            }
        }
    }
    serde_json::from_str(text).unwrap_or(Value::Null)
}

async fn post_mcp(
    world: &mut McpWorld,
    token: Option<&str>,
    session: Option<&str>,
    payload: Value,
) -> Value {
    let client = no_redirect_client();
    let mut req = client
        .post(mcp_url("/mcp"))
        .header("Accept", "application/json, text/event-stream")
        .json(&payload);
    if let Some(bearer) = token {
        req = req.bearer_auth(bearer);
    }
    if let Some(sid) = session {
        req = req.header("Mcp-Session-Id", sid);
    }
    let resp = req.send().await.expect("POST /mcp");
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let text = resp.text().await.expect("тело ответа /mcp");
    store_response(world, status, &headers, text.clone());
    parse_mcp_payload(&text)
}

async fn open_session_with(world: &mut McpWorld, token: &str) {
    let id = RPC_COUNTER.fetch_add(1, Ordering::Relaxed);
    let init = post_mcp(
        world,
        Some(token),
        None,
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "bdd-test", "version": "1.0" }
            }
        }),
    )
    .await;
    assert_eq!(world.status, 200, "initialize failed: {}", world.body_text);
    assert!(
        init.get("result").is_some(),
        "initialize JSON-RPC result missing: {init}"
    );
    let sid = world.headers.get("mcp-session-id").cloned();
    if let Some(ref s) = sid {
        post_mcp(
            world,
            Some(token),
            Some(s),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        )
        .await;
        assert!(
            matches!(world.status, 200 | 202 | 204),
            "notifications/initialized status {}",
            world.status
        );
    }
    world.session_id = sid;
    world.session_token = token.to_string();
}

async fn call_tool(world: &mut McpWorld, name: &str, arguments: Value) {
    let id = RPC_COUNTER.fetch_add(1, Ordering::Relaxed);
    let token = world.session_token.clone();
    let sid = world.session_id.clone();
    let rpc = post_mcp(
        world,
        Some(&token),
        sid.as_deref(),
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": { "name": name, "arguments": arguments }
        }),
    )
    .await;
    assert_eq!(
        world.status, 200,
        "tools/call {name} HTTP {}: {}",
        world.status, world.body_text
    );
    if let Some(err) = rpc.get("error") {
        world.tool_error = Some(err.clone());
        world.tool_json = Value::Null;
        return;
    }
    let result = &rpc["result"];
    if result["isError"] == json!(true) {
        world.tool_error = Some(result.clone());
        world.tool_json = Value::Null;
        return;
    }
    world.tool_error = None;
    let text = result["content"][0]["text"].as_str().unwrap_or("");
    world.tool_json = serde_json::from_str(text).unwrap_or(Value::Null);
}

#[when(regex = r#"^я отправляю GET на MCP "([^"]+)"$"#)]
async fn get_mcp(world: &mut McpWorld, path: String) {
    let resp = no_redirect_client()
        .get(mcp_url(&path))
        .send()
        .await
        .expect("GET на MCP");
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let text = resp.text().await.expect("тело ответа");
    store_response(world, status, &headers, text);
}

#[when(regex = r#"^я отправляю POST на "([^"]+)" без токена$"#)]
async fn post_without_token(world: &mut McpWorld, path: String) {
    assert_eq!(path, "/mcp");
    post_mcp(
        world,
        None,
        None,
        json!({"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}),
    )
    .await;
}

#[then(regex = r"^HTTP-ответ MCP равен (\d+)$")]
async fn mcp_status_is(world: &mut McpWorld, expected: u16) {
    assert_eq!(world.status, expected, "тело: {}", world.body_text);
}

#[then(regex = r#"^JSON-ответ MCP содержит непустые поля "(.+)"$"#)]
async fn mcp_json_fields(world: &mut McpWorld, list: String) {
    for raw in list.split(',') {
        let field = raw.trim();
        let val = &world.body_json[field];
        let ok = match val {
            Value::String(s) => !s.trim().is_empty(),
            Value::Array(arr) => !arr.is_empty(),
            Value::Object(map) => !map.is_empty(),
            _ => false,
        };
        assert!(
            ok,
            "поле {field} отсутствует или пустое в {}",
            world.body_json
        );
    }
}

#[then(regex = r#"^сервер авторизации поддерживает PKCE "([^"]+)"$"#)]
async fn pkce_supported(world: &mut McpWorld, method: String) {
    let methods = world.body_json["code_challenge_methods_supported"]
        .as_array()
        .expect("массив code_challenge_methods_supported");
    assert!(
        methods.iter().any(|item| item == &json!(method)),
        "PKCE: {}",
        world.body_json
    );
}

#[then(regex = r#"^заголовок "([^"]+)" содержит "([^"]+)" и "([^"]+)"$"#)]
async fn header_contains_two(world: &mut McpWorld, name: String, first: String, second: String) {
    let value = world
        .headers
        .get(&name.to_ascii_lowercase())
        .unwrap_or_else(|| panic!("заголовок {name} отсутствует: {:?}", world.headers));
    assert!(
        value.contains(&first) && value.contains(&second),
        "{name}: {value}"
    );
}

#[given("зарегистрирован публичный OAuth-клиент")]
async fn register_public_client(world: &mut McpWorld) {
    let seq = PKCE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let verifier = format!("bdd-pkce-code-verifier-{seq}-0123456789abcdefghijklmnopqrstuvwxyz");
    let digest = Sha256::digest(verifier.as_bytes());
    world.code_verifier = verifier;
    world.code_challenge = URL_SAFE_NO_PAD.encode(digest);
    world.state_param = format!("bdd-state-{seq}");

    let resp = no_redirect_client()
        .post(mcp_url("/register"))
        .json(&json!({
            "client_name": "BDD Test Client",
            "redirect_uris": [REDIRECT_URI],
            "token_endpoint_auth_method": "none"
        }))
        .send()
        .await
        .expect("POST /register");
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let text = resp.text().await.expect("тело /register");
    store_response(world, status, &headers, text);
    assert_eq!(
        world.status, 201,
        "ожидался 201 от /register: {}",
        world.body_text
    );
    world.client_id = world.body_json["client_id"]
        .as_str()
        .expect("client_id в /register")
        .to_string();
}

fn encode_form(pairs: &[(&str, &str)]) -> String {
    let mut ser = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in pairs {
        ser.append_pair(k, v);
    }
    ser.finish()
}

async fn post_form(world: &mut McpWorld, path: &str, pairs: &[(&str, &str)]) {
    let body = encode_form(pairs);
    let resp = no_redirect_client()
        .post(mcp_url(path))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(body)
        .send()
        .await
        .expect("POST form");
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let text = resp.text().await.unwrap_or_default();
    store_response(world, status, &headers, text);
}

#[when(regex = r#"^клиент запрашивает страницу согласия "/authorize"$"#)]
async fn request_authorize_page(world: &mut McpWorld) {
    let query = encode_form(&[
        ("client_id", world.client_id.as_str()),
        ("redirect_uri", REDIRECT_URI),
        ("response_type", "code"),
        ("code_challenge", world.code_challenge.as_str()),
        ("code_challenge_method", "S256"),
        ("state", world.state_param.as_str()),
    ]);
    let resp = no_redirect_client()
        .get(format!("{}?{query}", mcp_url("/authorize")))
        .send()
        .await
        .expect("GET /authorize");
    let status = resp.status().as_u16();
    let headers = resp.headers().clone();
    let text = resp.text().await.expect("HTML согласия");
    store_response(world, status, &headers, text);
    assert!(world.body_text.contains("BDD Test Client"));
}

#[when(regex = r#"^клиент отправляет форму "/authorize" с (неверным|верным) ключом(?: и PKCE)?$"#)]
async fn submit_authorize(world: &mut McpWorld, validity: String) {
    let token = if validity == "верным" {
        MCP_TOKEN
    } else {
        "wrong-token"
    };
    let cid = world.client_id.clone();
    let cc = world.code_challenge.clone();
    let st = world.state_param.clone();
    post_form(
        world,
        "/authorize",
        &[
            ("client_id", &cid),
            ("redirect_uri", REDIRECT_URI),
            ("response_type", "code"),
            ("code_challenge", &cc),
            ("code_challenge_method", "S256"),
            ("state", &st),
            ("token", token),
        ],
    )
    .await;
}

#[then("в редиректе есть authorization code и прежний state")]
async fn redirect_has_code_and_state(world: &mut McpWorld) {
    let loc = world.headers.get("location").expect("заголовок location");
    let parsed = Url::parse(loc).expect("корректный Location URL");
    let pairs: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
    assert_eq!(
        pairs.get("state").map(String::as_str),
        Some(world.state_param.as_str())
    );
    world.auth_code = pairs.get("code").cloned().expect("code в redirect");
    assert!(!world.auth_code.is_empty());
}

#[when(regex = r#"^клиент обменивает code на "/token" с (неверным|верным) code_verifier$"#)]
async fn exchange_token(world: &mut McpWorld, validity: String) {
    let verifier = if validity == "верным" {
        world.code_verifier.clone()
    } else {
        "wrong-verifier-does-not-match-challenge".to_string()
    };
    let cid = world.client_id.clone();
    let code = world.auth_code.clone();
    post_form(
        world,
        "/token",
        &[
            ("grant_type", "authorization_code"),
            ("client_id", &cid),
            ("code", &code),
            ("redirect_uri", REDIRECT_URI),
            ("code_verifier", &verifier),
        ],
    )
    .await;
}

#[when("клиент повторно обменивает тот же code с верным code_verifier")]
async fn replay_auth_code(world: &mut McpWorld) {
    exchange_token(world, "верным".to_string()).await;
}

#[then(regex = r#"^ошибка OAuth равна "([^"]+)"$"#)]
async fn oauth_error_is(world: &mut McpWorld, code: String) {
    assert_eq!(
        world.body_json["error"],
        json!(code),
        "тело: {}",
        world.body_text
    );
}

#[then("выданы access_token и refresh_token")]
async fn tokens_issued(world: &mut McpWorld) {
    world.access_token = world.body_json["access_token"]
        .as_str()
        .expect("access_token")
        .to_string();
    world.refresh_token = world.body_json["refresh_token"]
        .as_str()
        .expect("refresh_token")
        .to_string();
    assert!(!world.access_token.is_empty());
    assert!(!world.refresh_token.is_empty());
}

#[when("я открываю MCP-сессию с выданным OAuth-токеном и запрашиваю tools/list")]
async fn open_oauth_session_and_list_tools(world: &mut McpWorld) {
    let token = world.access_token.clone();
    open_session_with(world, &token).await;
    let id = RPC_COUNTER.fetch_add(1, Ordering::Relaxed);
    let sid = world.session_id.clone();
    let rpc = post_mcp(
        world,
        Some(&token),
        sid.as_deref(),
        json!({"jsonrpc":"2.0","id":id,"method":"tools/list","params":{}}),
    )
    .await;
    assert_eq!(world.status, 200);
    world.tool_names = rpc["result"]["tools"]
        .as_array()
        .expect("tools array")
        .iter()
        .filter_map(|t| t["name"].as_str().map(str::to_string))
        .collect();
}

#[then(regex = r#"^в списке инструментов MCP есть "(.+)"$"#)]
async fn mcp_tools_list_contains(world: &mut McpWorld, expected_csv: String) {
    for raw in expected_csv.split(',') {
        let name = raw.trim();
        assert!(
            world.tool_names.iter().any(|t| t == name),
            "нет инструмента {name}: {:?}",
            world.tool_names
        );
    }
}

#[when("клиент обновляет токен по текущему refresh_token")]
async fn refresh_oauth_token(world: &mut McpWorld) {
    world.prev_refresh_token = world.refresh_token.clone();
    let cid = world.client_id.clone();
    let rt = world.prev_refresh_token.clone();
    post_form(
        world,
        "/token",
        &[
            ("grant_type", "refresh_token"),
            ("client_id", &cid),
            ("refresh_token", &rt),
        ],
    )
    .await;
}

#[then("выдана новая пара токенов")]
async fn new_token_pair_issued(world: &mut McpWorld) {
    let new_access = world.body_json["access_token"]
        .as_str()
        .expect("access_token")
        .to_string();
    let new_refresh = world.body_json["refresh_token"]
        .as_str()
        .expect("refresh_token")
        .to_string();
    assert_ne!(new_access, world.access_token);
    assert_ne!(new_refresh, world.prev_refresh_token);
    world.access_token = new_access;
    world.refresh_token = new_refresh;
}

#[when("клиент повторно использует старый refresh_token")]
async fn reuse_old_refresh(world: &mut McpWorld) {
    let cid = world.client_id.clone();
    let rt = world.prev_refresh_token.clone();
    post_form(
        world,
        "/token",
        &[
            ("grant_type", "refresh_token"),
            ("client_id", &cid),
            ("refresh_token", &rt),
        ],
    )
    .await;
}

#[when(regex = r#"^клиент отзывает текущий access_token через "/revoke"$"#)]
async fn revoke_access_token(world: &mut McpWorld) {
    let access = world.access_token.clone();
    post_form(world, "/revoke", &[("token", &access)]).await;
}

#[when("я отправляю MCP-запрос tools/list с отозванным access_token")]
async fn call_with_revoked_token(world: &mut McpWorld) {
    let token = world.access_token.clone();
    let sid = world.session_id.clone();
    post_mcp(
        world,
        Some(&token),
        sid.as_deref(),
        json!({"jsonrpc":"2.0","id":999,"method":"tools/list","params":{}}),
    )
    .await;
}

// ---------- Шаги инструментов MCP ----------

#[given("открыта MCP-сессия со статическим ключом")]
async fn open_static_session(world: &mut McpWorld) {
    open_session_with(world, MCP_TOKEN).await;
}

#[when(regex = r#"^я вызываю MCP-инструмент "([^"]+)" без параметров$"#)]
async fn call_tool_no_args(world: &mut McpWorld, tool_name: String) {
    call_tool(world, &tool_name, json!({})).await;
}

#[then("JSON-результат инструмента имеет ok = true и пустой список problems")]
async fn tool_ok_and_no_problems(world: &mut McpWorld) {
    assert!(
        world.tool_error.is_none(),
        "ошибка инструмента: {:?}",
        world.tool_error
    );
    assert_eq!(
        world.tool_json["ok"],
        json!(true),
        "результат: {}",
        world.tool_json
    );
    assert_eq!(
        world.tool_json["problems"],
        json!([]),
        "problems: {}",
        world.tool_json
    );
}

#[then(regex = r"^инструмент вернул не меньше (\d+) глаголов$")]
async fn verbs_at_least(world: &mut McpWorld, min: usize) {
    assert!(world.tool_error.is_none(), "ошибка: {:?}", world.tool_error);
    let len = world.tool_json.as_array().map_or(0, Vec::len);
    assert!(len >= min, "глаголов: {len}");
}

#[then(regex = r#"^у глагола "([^"]+)" в ответе MCP уровень "([^"]+)"$"#)]
async fn verb_level_in_mcp(world: &mut McpWorld, ma: String, level: String) {
    let row = world
        .tool_json
        .as_array()
        .expect("список глаголов")
        .iter()
        .find(|v| v["ma"] == ma)
        .unwrap_or_else(|| panic!("глагол {ma} не найден"));
    assert_eq!(row["level"], json!(level), "глагол: {row}");
}

#[then("у всех глаголов в ответе MCP заполнены level и tr")]
async fn all_verbs_have_level_and_tr(world: &mut McpWorld) {
    for row in world.tool_json.as_array().expect("список глаголов") {
        let lvl = row["level"].as_str().unwrap_or("");
        let tr = row["tr"].as_str().unwrap_or("");
        assert!(matches!(lvl, "A1" | "A2" | "B1"), "неверный level в {row}");
        assert!(!tr.trim().is_empty(), "пустой tr в {row}");
    }
}

#[when(regex = r#"^я добавляю через MCP глагол id (\d+) с уровнем "([^"]+)"$"#)]
async fn add_verb_via_mcp(world: &mut McpWorld, id: i64, level: String) {
    call_tool(
        world,
        "dictionary_add",
        json!({
            "table": "verbs",
            "fields": {
                "id": id,
                "ma": "bddtestima",
                "da": "bddtestida",
                "n": "bddtestin",
                "translation": "to test via bdd",
                "ru": "тестировать через bdd",
                "tr": "bdd ile test etmek",
                "highlight": "",
                "level": level
            }
        }),
    )
    .await;
}

#[when(regex = r#"^я обновляю через MCP глагол (\d+) поле "([^"]+)" на "([^"]+)"$"#)]
async fn update_verb_via_mcp(world: &mut McpWorld, id: i64, field: String, value: String) {
    call_tool(
        world,
        "dictionary_update",
        json!({
            "table": "verbs",
            "id": id,
            "field": field,
            "value": value
        }),
    )
    .await;
}

#[then(regex = r"^вызов MCP-инструмента завершился (ошибкой|успешно)$")]
async fn tool_call_outcome(world: &mut McpWorld, outcome: String) {
    if outcome == "ошибкой" {
        assert!(
            world.tool_error.is_some(),
            "ожидалась ошибка, получено: {}",
            world.tool_json
        );
    } else {
        assert!(
            world.tool_error.is_none(),
            "неожиданная ошибка: {:?}",
            world.tool_error
        );
    }
}

#[then(regex = r#"^получено задание B1 с переводами "([^"]+)" и без поля "([^"]+)"$"#)]
async fn got_b1_prompt(world: &mut McpWorld, fields: String, forbidden: String) {
    assert!(world.tool_error.is_none(), "ошибка: {:?}", world.tool_error);
    world.challenge_id = Some(world.tool_json["id"].as_i64().expect("id задания B1"));
    assert!(
        world.tool_json.get(&forbidden).is_none(),
        "поле {forbidden} не должно выдаваться: {}",
        world.tool_json
    );
    for raw in fields.split(',') {
        let field = raw.trim();
        assert!(
            world.tool_json[field]
                .as_str()
                .is_some_and(|s| !s.trim().is_empty()),
            "пустое поле {field}: {}",
            world.tool_json
        );
    }
}

#[when(regex = r#"^я проверяю задание B1 через MCP неверным ответом "([^"]+)"$"#)]
async fn check_b1_wrong(world: &mut McpWorld, answer: String) {
    let id = world.challenge_id.expect("id из vocabulary_next");
    call_tool(
        world,
        "vocabulary_check",
        json!({ "id": id, "answer": answer }),
    )
    .await;
}

#[then("проверка B1 вернула correct = false и правильное слово")]
async fn verify_b1_wrong_result(world: &mut McpWorld) {
    assert!(world.tool_error.is_none(), "ошибка: {:?}", world.tool_error);
    assert_eq!(
        world.tool_json["correct"],
        json!(false),
        "результат: {}",
        world.tool_json
    );
    let word = world.tool_json["word"].as_str().expect("word в ответе");
    assert!(!word.trim().is_empty());
    world.checked_word = word.to_string();
}

#[when("я запрашиваю MCP-журнал ответов для этого слова")]
async fn list_answers_for_checked_word(world: &mut McpWorld) {
    let word = world.checked_word.clone();
    call_tool(world, "list_answers", json!({ "word": word, "limit": 20 })).await;
}

#[then(regex = r#"^в журнале MCP есть запись "([^"]+)" с correct = false$"#)]
async fn mcp_answers_contains_wrong(world: &mut McpWorld, answer: String) {
    assert!(world.tool_error.is_none(), "ошибка: {:?}", world.tool_error);
    let expected_word = world.checked_word.trim().to_lowercase();
    let found = world
        .tool_json
        .as_array()
        .expect("массив ответов")
        .iter()
        .any(|row| {
            row["word"] == expected_word
                && row["answer"] == answer
                && row["correct"] == json!(false)
        });
    assert!(
        found,
        "нет записи ({expected_word}, {answer}, false) в {}",
        world.tool_json
    );
}

// ---------- Встроенный API-мост к тестовой базе для автономного запуска MCP ----------

#[derive(Deserialize)]
struct AnswersQuery {
    word: Option<String>,
    limit: Option<i64>,
}

#[derive(Deserialize)]
struct ProgressBody {
    word: String,
    correct: bool,
    answer: String,
}

async fn api_health() -> &'static str {
    "Backend is healthy!"
}

async fn api_verbs(State(pool): State<Pool>) -> impl IntoResponse {
    let client = pool.get().await.expect("db");
    let rows = client
        .query(
            "SELECT id, ma, da, n, translation, ru, tr, highlight, picture, ma_color, da_color, n_color, level
             FROM verbs ORDER BY id",
            &[],
        )
        .await
        .expect("SELECT verbs");
    let out: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "id": r.get::<_, i32>("id") as u32,
                "ma": r.get::<_, String>("ma"),
                "da": r.get::<_, String>("da"),
                "n": r.get::<_, String>("n"),
                "en": r.get::<_, String>("translation"),
                "ru": r.get::<_, String>("ru"),
                "tr": r.get::<_, String>("tr"),
                "highlight": r.get::<_, String>("highlight"),
                "picture": r.get::<_, Option<String>>("picture"),
                "ma_color": r.get::<_, Option<String>>("ma_color"),
                "da_color": r.get::<_, Option<String>>("da_color"),
                "n_color": r.get::<_, Option<String>>("n_color"),
                "level": r.get::<_, String>("level"),
            })
        })
        .collect();
    Json(Value::Array(out))
}

async fn api_vocabulary(State(pool): State<Pool>) -> impl IntoResponse {
    let client = pool.get().await.expect("db");
    let themes = client
        .query(
            "SELECT id, theme, ru, translation, tr FROM b1_themes ORDER BY id",
            &[],
        )
        .await
        .expect("SELECT b1_themes");
    let words = client
        .query(
            "SELECT theme_id, word, translation, ru, tr FROM b1_words ORDER BY id",
            &[],
        )
        .await
        .expect("SELECT b1_words");
    let mut by_theme: HashMap<i32, Vec<Value>> = HashMap::new();
    for r in &words {
        by_theme.entry(r.get("theme_id")).or_default().push(json!({
            "word": r.get::<_, String>("word"),
            "en": r.get::<_, String>("translation"),
            "ru": r.get::<_, String>("ru"),
            "tr": r.get::<_, String>("tr"),
        }));
    }
    let list: Vec<Value> = themes
        .iter()
        .map(|r| {
            let id: i32 = r.get("id");
            json!({
                "theme": r.get::<_, String>("theme"),
                "en": r.get::<_, String>("translation"),
                "ru": r.get::<_, String>("ru"),
                "tr": r.get::<_, String>("tr"),
                "words": by_theme.remove(&id).unwrap_or_default(),
            })
        })
        .collect();
    Json(json!({ "themes": list }))
}

async fn api_progress(State(pool): State<Pool>) -> impl IntoResponse {
    let client = pool.get().await.expect("db");
    let rows = client
        .query(
            "SELECT word, correct_count, wrong_count, streak,
                    to_char(last_correct_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS last_correct_at,
                    to_char(last_answered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS last_answered_at
             FROM word_progress ORDER BY last_answered_at DESC",
            &[],
        )
        .await
        .expect("SELECT word_progress");
    let out: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "word": r.get::<_, String>("word"),
                "correct_count": r.get::<_, i32>("correct_count"),
                "wrong_count": r.get::<_, i32>("wrong_count"),
                "streak": r.get::<_, i32>("streak"),
                "last_correct_at": r.get::<_, Option<String>>("last_correct_at"),
                "last_answered_at": r.get::<_, String>("last_answered_at"),
            })
        })
        .collect();
    Json(Value::Array(out))
}

async fn api_record_progress(
    State(pool): State<Pool>,
    Json(body): Json<ProgressBody>,
) -> impl IntoResponse {
    let word = body.word.trim().to_lowercase();
    if word.is_empty() {
        return (StatusCode::BAD_REQUEST, "word is empty").into_response();
    }
    let mut client = pool.get().await.expect("db");
    let tx = client.transaction().await.expect("tx");
    let row = tx
        .query_one(
            "INSERT INTO word_progress (word, correct_count, wrong_count, streak, last_correct_at, last_answered_at)
             VALUES ($1, $2, 1 - $2, $2, CASE WHEN $2 = 1 THEN now() END, now())
             ON CONFLICT (word) DO UPDATE SET
               correct_count = word_progress.correct_count + EXCLUDED.correct_count,
               wrong_count = word_progress.wrong_count + EXCLUDED.wrong_count,
               streak = CASE WHEN EXCLUDED.correct_count = 1 THEN word_progress.streak + 1 ELSE 0 END,
               last_correct_at = CASE WHEN EXCLUDED.correct_count = 1 THEN now() ELSE word_progress.last_correct_at END,
               last_answered_at = now()
             RETURNING word, correct_count, wrong_count, streak,
               to_char(last_correct_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS last_correct_at,
               to_char(last_answered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS last_answered_at",
            &[&word, &(body.correct as i32)],
        )
        .await
        .expect("UPSERT word_progress");
    tx.execute(
        "INSERT INTO answers (word, answer, correct) VALUES ($1, $2, $3)",
        &[&word, &body.answer.trim(), &body.correct],
    )
    .await
    .expect("INSERT answer");
    tx.commit().await.expect("commit");
    Json(json!({
        "word": row.get::<_, String>("word"),
        "correct_count": row.get::<_, i32>("correct_count"),
        "wrong_count": row.get::<_, i32>("wrong_count"),
        "streak": row.get::<_, i32>("streak"),
        "last_correct_at": row.get::<_, Option<String>>("last_correct_at"),
        "last_answered_at": row.get::<_, String>("last_answered_at"),
    }))
    .into_response()
}

async fn api_answers(State(pool): State<Pool>, Query(q): Query<AnswersQuery>) -> impl IntoResponse {
    let client = pool.get().await.expect("db");
    let word = q.word.map(|w| w.trim().to_lowercase());
    let limit = q.limit.unwrap_or(200).clamp(1, 2000);
    let rows = client
        .query(
            "SELECT word, answer, correct,
                    to_char(answered_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS answered_at
             FROM answers WHERE ($1::text IS NULL OR word = $1) ORDER BY answered_at DESC, id DESC LIMIT $2",
            &[&word, &limit],
        )
        .await
        .expect("SELECT answers");
    let out: Vec<Value> = rows
        .iter()
        .map(|r| {
            json!({
                "word": r.get::<_, String>("word"),
                "answer": r.get::<_, String>("answer"),
                "correct": r.get::<_, bool>("correct"),
                "answered_at": r.get::<_, String>("answered_at"),
            })
        })
        .collect();
    Json(Value::Array(out))
}

fn build_pool(db_url: &str) -> Pool {
    let mut cfg = PgConfig::new();
    cfg.url = Some(db_url.to_string());
    cfg.manager = Some(ManagerConfig {
        recycling_method: RecyclingMethod::Fast,
    });
    cfg.create_pool(Some(Runtime::Tokio1), NoTls)
        .expect("пул БД для MCP BDD")
}

async fn ensure_progress_tables(pool: &Pool) {
    let client = pool.get().await.expect("подключение к тестовой базе");
    client
        .batch_execute(
            "CREATE TABLE IF NOT EXISTS word_progress (
                word TEXT PRIMARY KEY,
                correct_count INTEGER NOT NULL DEFAULT 0,
                wrong_count INTEGER NOT NULL DEFAULT 0,
                streak INTEGER NOT NULL DEFAULT 0,
                last_correct_at TIMESTAMPTZ,
                last_answered_at TIMESTAMPTZ NOT NULL DEFAULT now()
            );
            CREATE TABLE IF NOT EXISTS answers (
                id BIGSERIAL PRIMARY KEY,
                word TEXT NOT NULL,
                answer TEXT NOT NULL,
                correct BOOLEAN NOT NULL DEFAULT TRUE,
                answered_at TIMESTAMPTZ NOT NULL DEFAULT now()
            );",
        )
        .await
        .expect("таблицы прогресса");
}

async fn cleanup_test_state(pool: &Pool) {
    let client = pool.get().await.expect("db cleanup");
    client
        .batch_execute(
            "DELETE FROM verbs WHERE id >= 90000;
             TRUNCATE word_progress, answers;
             DELETE FROM mcp_oauth_codes;
             DELETE FROM mcp_oauth_tokens;
             DELETE FROM mcp_oauth_clients;",
        )
        .await
        .expect("очистка тестовой базы MCP BDD");
}

fn test_database_url() -> Option<String> {
    if let Ok(url) = std::env::var("EESTI_TEST_DATABASE_URL") {
        return Some(url);
    }
    let url = std::env::var("EESTI_DATABASE_URL").ok()?;
    url.strip_suffix("/eesti_trainer")
        .map(|base| format!("{base}/eesti_trainer_test"))
}

async fn acquire_advisory_lock(db_url: &str) -> tokio_postgres::Client {
    let (client, connection) = tokio_postgres::connect(db_url, NoTls)
        .await
        .expect("подключение для блокировки тестовой базы");
    tokio::spawn(async move {
        let _ = connection.await;
    });
    client
        .execute("SELECT pg_advisory_lock($1)", &[&DB_ADVISORY_LOCK_KEY])
        .await
        .expect("pg_advisory_lock");
    client
}

async fn wait_for_mcp_health() {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if let Ok(resp) = no_redirect_client().get(mcp_url("/health")).send().await {
            if resp.status().is_success() {
                return;
            }
        }
        assert!(Instant::now() < deadline, "MCP-сервер не поднялся за 15 с");
        tokio::time::sleep(Duration::from_millis(150)).await;
    }
}

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[tokio::main]
async fn main() {
    let Some(db_url) = test_database_url() else {
        eprintln!("EESTI_TEST_DATABASE_URL не задан, MCP BDD-тесты пропущены");
        return;
    };
    assert!(
        db_url
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .ends_with("_test"),
        "тестовая база должна оканчиваться на _test, чтобы не трогать рабочую"
    );

    let _db_lock = acquire_advisory_lock(&db_url).await;
    let pool = build_pool(&db_url);
    let _ = TEST_POOL.set(pool.clone());
    ensure_progress_tables(&pool).await;

    // Поднимаем лёгкий HTTP API-мост в том же процессе, чтобы MCP BDD работал автономно.
    let api_router = Router::new()
        .route("/health", get(api_health))
        .route("/verbs", get(api_verbs))
        .route("/vocabulary", get(api_vocabulary))
        .route("/progress", get(api_progress).post(api_record_progress))
        .route("/answers", get(api_answers))
        .with_state(pool.clone());
    let listener = TcpListener::bind(API_BIND).await.expect("bind API bridge");
    let api_task = tokio::spawn(async move {
        axum::serve(listener, api_router)
            .await
            .expect("serve API bridge");
    });

    let mcp_server = ChildGuard(
        Command::new(env!("CARGO_BIN_EXE_eesti-trainer-mcp"))
            .arg("--http")
            .env("EESTI_DATABASE_URL", &db_url)
            .env("EESTI_API_URL", format!("http://{API_BIND}"))
            .env("EESTI_MCP_BIND", MCP_BIND)
            .env("EESTI_MCP_PUBLIC_URL", MCP_PUBLIC_URL)
            .env("EESTI_MCP_TOKEN", MCP_TOKEN)
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("запуск eesti-trainer-mcp --http"),
    );

    wait_for_mcp_health().await;
    cleanup_test_state(&pool).await;

    let failed = McpWorld::cucumber()
        .max_concurrent_scenarios(1)
        .fail_on_skipped()
        .after(|_feature, _rule, _scenario, _ev, _world| {
            Box::pin(async {
                if let Some(p) = TEST_POOL.get() {
                    cleanup_test_state(p).await;
                }
            })
        })
        .run(FEATURES)
        .await
        .execution_has_failed();

    cleanup_test_state(&pool).await;
    drop(mcp_server);
    api_task.abort();
    if failed {
        std::process::exit(1);
    }
}
