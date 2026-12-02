//! Удалённый MCP-сервер (Streamable HTTP + OAuth 2.1 с PKCE S256 и динамической регистрацией RFC 7591).
//! Позволяет подключать `eesti-trainer-mcp` из ChatGPT и других внешних клиентов по HTTPS.

use crate::TrainerTools;
use axum::{
    extract::{ConnectInfo, DefaultBodyLimit, Form, FromRequestParts, Query, State},
    http::{header, request::Parts, HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use base64::{
    engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD},
    Engine,
};
use deadpool_postgres::Pool;
use rmcp::transport::streamable_http_server::{
    session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::convert::Infallible;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use subtle::ConstantTimeEq;
use url::Url;

const CODE_TTL_SECS: i64 = 300;
const ACCESS_TTL_SECS: i64 = 3600;
const REFRESH_TTL_SECS: i64 = 30 * 86_400;
const MAX_REDIRECT_URIS: usize = 10;
const MAX_CLIENT_NAME_CHARS: usize = 100;
const MIN_TOKEN_BYTES: usize = 32;
const MAX_HTTP_BODY_BYTES: usize = 256 * 1024;
const MAX_OAUTH_BODY_BYTES: usize = 32 * 1024;
const MAX_DCR_CLIENTS: i64 = 200;
const OAUTH_RATE_WINDOW: Duration = Duration::from_secs(60);
const OAUTH_RATE_MAX_KEYS: usize = 4096;

static OAUTH_LIMITER: LazyLock<Mutex<HashMap<String, VecDeque<Instant>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub(crate) fn normalize_ip_key(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(v4) => v4.to_string(),
        IpAddr::V6(v6) => {
            let seg = v6.segments();
            Ipv6Addr::new(seg[0], seg[1], seg[2], seg[3], 0, 0, 0, 0).to_string()
        }
    }
}

pub(crate) struct ClientIp(pub(crate) String);

impl<S: Send + Sync> FromRequestParts<S> for ClientIp {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let headers = &parts.headers;
        if let Some(ip) = headers
            .get("x-real-ip")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.trim().parse::<IpAddr>().ok())
        {
            return Ok(Self(normalize_ip_key(ip)));
        }
        if let Some(xff) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            if let Some(ip) = xff
                .rsplit(',')
                .filter_map(|part| part.trim().parse::<IpAddr>().ok())
                .next()
            {
                return Ok(Self(normalize_ip_key(ip)));
            }
        }
        let key = parts
            .extensions
            .get::<ConnectInfo<SocketAddr>>()
            .map(|ConnectInfo(addr)| normalize_ip_key(addr.ip()))
            .unwrap_or_else(|| "unknown".to_string());
        Ok(Self(key))
    }
}

fn check_oauth_rate(bucket: &str, client_ip: &str, limit: usize) -> bool {
    check_oauth_rate_at(
        &OAUTH_LIMITER,
        &format!("{bucket}:{client_ip}"),
        Instant::now(),
        limit,
    )
}

pub(crate) fn check_oauth_rate_at(
    limiter: &Mutex<HashMap<String, VecDeque<Instant>>>,
    key: &str,
    now: Instant,
    limit: usize,
) -> bool {
    let mut map = limiter.lock().unwrap_or_else(|poison| poison.into_inner());
    let cutoff = now.checked_sub(OAUTH_RATE_WINDOW).unwrap_or(now);
    if map.len() >= OAUTH_RATE_MAX_KEYS && !map.contains_key(key) {
        map.retain(|_, times| {
            while times.front().is_some_and(|&t| t < cutoff) {
                times.pop_front();
            }
            !times.is_empty()
        });
        if map.len() >= OAUTH_RATE_MAX_KEYS {
            return false;
        }
    }
    let times = map.entry(key.to_string()).or_default();
    while times.front().is_some_and(|&t| t < cutoff) {
        times.pop_front();
    }
    if times.len() >= limit {
        return false;
    }
    times.push_back(now);
    true
}

// Отдельные таблицы с префиксом mcp_oauth_, чтобы `eesti-trainer-backend seed` их не затрагивал.
const CREATE_OAUTH_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS mcp_oauth_clients (
    client_id TEXT PRIMARY KEY,
    client_name TEXT NOT NULL,
    redirect_uris TEXT[] NOT NULL,
    token_endpoint_auth_method TEXT NOT NULL DEFAULT 'none',
    client_secret_hash TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TABLE IF NOT EXISTS mcp_oauth_codes (
    code_hash TEXT PRIMARY KEY,
    client_id TEXT NOT NULL,
    redirect_uri TEXT NOT NULL,
    code_challenge TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL
);
CREATE TABLE IF NOT EXISTS mcp_oauth_tokens (
    token_hash TEXT PRIMARY KEY,
    client_id TEXT NOT NULL,
    kind TEXT NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL
);
";

#[derive(Clone)]
pub(crate) struct HttpConfig {
    pub bind: String,
    pub public_url: String,
    pub public_authority: String,
    pub token: String,
}

impl HttpConfig {
    pub(crate) fn new(
        bind: impl Into<String>,
        public_url: &str,
        token: impl Into<String>,
    ) -> Result<Self, String> {
        let bind = bind.into().trim().to_string();
        if bind.is_empty() {
            return Err("EESTI_MCP_BIND не может быть пустым".to_string());
        }
        let normalized_url = public_url.trim().trim_end_matches('/').to_string();
        let parsed = Url::parse(&normalized_url)
            .map_err(|error| format!("неверный EESTI_MCP_PUBLIC_URL: {error}"))?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
            return Err(
                "EESTI_MCP_PUBLIC_URL должен начинаться с http:// или https:// и содержать хост"
                    .to_string(),
            );
        }
        if !parsed.path().is_empty() && parsed.path() != "/" {
            return Err("EESTI_MCP_PUBLIC_URL не должен содержать путь".to_string());
        }
        let host = parsed.host_str().expect("хост проверен");
        let public_authority = match parsed.port() {
            Some(port) => format!("{host}:{port}"),
            None => host.to_string(),
        };
        let token = token.into();
        if token.len() < MIN_TOKEN_BYTES {
            return Err(format!(
                "EESTI_MCP_TOKEN должен быть не короче {MIN_TOKEN_BYTES} символов"
            ));
        }
        Ok(Self {
            bind,
            public_url: normalized_url,
            public_authority,
            token,
        })
    }

    #[cfg_attr(test, allow(dead_code))]
    pub(crate) fn from_env() -> Result<Self, String> {
        let bind = std::env::var("EESTI_MCP_BIND").unwrap_or_else(|_| "127.0.0.1:8001".to_string());
        let public_url = std::env::var("EESTI_MCP_PUBLIC_URL")
            .unwrap_or_else(|_| "https://ee.hara.center".to_string());
        let token =
            std::env::var("EESTI_MCP_TOKEN").map_err(|_| "EESTI_MCP_TOKEN не задан".to_string())?;
        Self::new(bind, &public_url, token)
    }

    fn allowed_hosts(&self) -> Vec<String> {
        let mut hosts = vec![
            "localhost".to_string(),
            "127.0.0.1".to_string(),
            "::1".to_string(),
        ];
        if !hosts.iter().any(|item| item == &self.public_authority) {
            hosts.push(self.public_authority.clone());
        }
        hosts
    }
}

#[derive(Clone)]
struct AppState {
    pool: Pool,
    config: HttpConfig,
}

pub(crate) async fn init_oauth_schema(pool: &Pool) -> Result<(), String> {
    let client = pool.get().await.map_err(|error| error.to_string())?;
    client
        .batch_execute(CREATE_OAUTH_SCHEMA)
        .await
        .map_err(|error| error.to_string())
}

pub(crate) fn router(tools: TrainerTools, pool: Pool, config: HttpConfig) -> Router {
    let mut mcp_config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(MAX_HTTP_BODY_BYTES);
    mcp_config.allowed_hosts = config.allowed_hosts();

    let mcp_service = StreamableHttpService::new(
        move || Ok(tools.clone()),
        Arc::new(LocalSessionManager::default()),
        mcp_config,
    );

    let state = Arc::new(AppState { pool, config });

    let mcp_routes = Router::new()
        .nest_service("/mcp", mcp_service)
        .layer(middleware::from_fn_with_state(state.clone(), authorize_mcp));

    let oauth_routes = Router::new()
        .route("/health", get(health))
        .route(
            "/.well-known/oauth-protected-resource",
            get(protected_resource),
        )
        .route(
            "/.well-known/oauth-protected-resource/mcp",
            get(protected_resource),
        )
        .route(
            "/.well-known/oauth-authorization-server",
            get(authorization_server),
        )
        .route("/register", post(register))
        .route("/authorize", get(authorize_page).post(authorize_submit))
        .route("/token", post(token))
        .route("/revoke", post(revoke))
        .with_state(state)
        .layer(DefaultBodyLimit::max(MAX_OAUTH_BODY_BYTES));

    oauth_routes
        .merge(mcp_routes)
        .layer(DefaultBodyLimit::max(MAX_HTTP_BODY_BYTES))
}

#[cfg_attr(test, allow(dead_code))]
pub(crate) async fn serve_http(
    tools: TrainerTools,
    pool: Pool,
    config: HttpConfig,
) -> Result<(), Box<dyn std::error::Error>> {
    let bind = config.bind.clone();
    let app = router(tools, pool, config);
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}

#[cfg_attr(test, allow(dead_code))]
async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}

fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

pub(crate) fn hash_token(value: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(value.as_bytes()))
}

fn constant_time_eq(left: &str, right: &str) -> bool {
    left.as_bytes().ct_eq(right.as_bytes()).into()
}

pub(crate) fn pkce_matches(verifier: &str, challenge: &str) -> bool {
    !verifier.is_empty() && constant_time_eq(&hash_token(verifier), challenge)
}

pub(crate) fn redirect_allowed(uri: &str) -> bool {
    let Ok(url) = Url::parse(uri) else {
        return false;
    };
    let loopback = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && (url.scheme() == "https" || (url.scheme() == "http" && loopback))
}

fn resource_matches(public_url: &str, resource: &str) -> bool {
    let trimmed = resource.trim().trim_end_matches('/');
    trimmed == public_url || trimmed == format!("{public_url}/mcp")
}

pub(crate) fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    let header = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, token) = header.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer")
        || token.is_empty()
        || token.contains(char::is_whitespace)
    {
        return None;
    }
    Some(token)
}

fn percent_decode_component(raw: &str) -> String {
    url::form_urlencoded::parse(format!("v={raw}").as_bytes())
        .next()
        .map(|(_, value)| value.into_owned())
        .unwrap_or_else(|| raw.to_string())
}

pub(crate) fn basic_client_credentials(headers: &HeaderMap) -> Option<(String, String)> {
    let header = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, encoded) = header.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("basic") {
        return None;
    }
    let decoded = STANDARD.decode(encoded.trim()).ok()?;
    let text = String::from_utf8(decoded).ok()?;
    let (raw_id, raw_secret) = text.split_once(':')?;
    Some((
        percent_decode_component(raw_id),
        percent_decode_component(raw_secret),
    ))
}

pub(crate) fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn no_store_json(status: StatusCode, body: Value) -> Response {
    (
        status,
        [
            (header::CACHE_CONTROL, "no-store"),
            (header::PRAGMA, "no-cache"),
        ],
        Json(body),
    )
        .into_response()
}

fn oauth_error(status: StatusCode, code: &str, description: &str) -> Response {
    no_store_json(
        status,
        json!({"error": code, "error_description": description}),
    )
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, "ok\n")
}

pub(crate) fn protected_resource_metadata(public_url: &str) -> Value {
    json!({
        "resource": format!("{public_url}/mcp"),
        "authorization_servers": [public_url],
        "scopes_supported": ["mcp"],
        "bearer_methods_supported": ["header"],
        "resource_documentation": format!("{public_url}/"),
    })
}

pub(crate) fn authorization_server_metadata(public_url: &str) -> Value {
    json!({
        "issuer": public_url,
        "authorization_endpoint": format!("{public_url}/authorize"),
        "token_endpoint": format!("{public_url}/token"),
        "registration_endpoint": format!("{public_url}/register"),
        "revocation_endpoint": format!("{public_url}/revoke"),
        "scopes_supported": ["mcp"],
        "response_types_supported": ["code"],
        "grant_types_supported": ["authorization_code", "refresh_token"],
        "code_challenge_methods_supported": ["S256"],
        "token_endpoint_auth_methods_supported": ["none", "client_secret_post", "client_secret_basic"],
        "revocation_endpoint_auth_methods_supported": ["none", "client_secret_post", "client_secret_basic"],
        "service_documentation": format!("{public_url}/"),
    })
}

async fn protected_resource(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(protected_resource_metadata(&state.config.public_url))
}

async fn authorization_server(State(state): State<Arc<AppState>>) -> Json<Value> {
    Json(authorization_server_metadata(&state.config.public_url))
}

async fn authorize_mcp(
    State(state): State<Arc<AppState>>,
    request: axum::extract::Request,
    next: Next,
) -> Response {
    if let Some(token) = bearer_token(request.headers()) {
        if constant_time_eq(token, &state.config.token) {
            return next.run(request).await;
        }
        if is_valid_access_token(&state.pool, token).await {
            return next.run(request).await;
        }
    }
    let challenge = format!(
        r#"Bearer resource_metadata="{}/.well-known/oauth-protected-resource/mcp""#,
        state.config.public_url
    );
    (
        StatusCode::UNAUTHORIZED,
        [
            (header::WWW_AUTHENTICATE, challenge),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        Json(json!({"error": "unauthorized"})),
    )
        .into_response()
}

async fn is_valid_access_token(pool: &Pool, token: &str) -> bool {
    let Ok(client) = pool.get().await else {
        return false;
    };
    let hash = hash_token(token);
    client
        .query_opt(
            "SELECT 1 FROM mcp_oauth_tokens WHERE token_hash = $1 AND kind = 'access' AND expires_at > now()",
            &[&hash],
        )
        .await
        .ok()
        .flatten()
        .is_some()
}

async fn prune_expired_oauth(db: &tokio_postgres::Client) {
    let _ = db
        .execute("DELETE FROM mcp_oauth_codes WHERE expires_at <= now()", &[])
        .await;
    let _ = db
        .execute(
            "DELETE FROM mcp_oauth_tokens WHERE expires_at <= now()",
            &[],
        )
        .await;
}

async fn register(
    State(state): State<Arc<AppState>>,
    ClientIp(ip): ClientIp,
    Json(body): Json<Value>,
) -> Response {
    if !check_oauth_rate("register", &ip, 10) {
        return oauth_error(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limit_exceeded",
            "слишком много запросов",
        );
    }
    let Some(object) = body.as_object() else {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_client_metadata",
            "ожидался JSON-объект",
        );
    };
    let Some(raw_uris) = object.get("redirect_uris").and_then(Value::as_array) else {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_redirect_uri",
            "требуется redirect_uris",
        );
    };
    let mut redirect_uris = Vec::with_capacity(raw_uris.len());
    for entry in raw_uris {
        let Some(uri) = entry.as_str() else {
            return oauth_error(
                StatusCode::BAD_REQUEST,
                "invalid_redirect_uri",
                "некорректный redirect_uri",
            );
        };
        if !redirect_allowed(uri) {
            return oauth_error(
                StatusCode::BAD_REQUEST,
                "invalid_redirect_uri",
                "разрешены только HTTPS и loopback HTTP без фрагмента",
            );
        }
        redirect_uris.push(uri.to_string());
    }
    if redirect_uris.is_empty() || redirect_uris.len() > MAX_REDIRECT_URIS {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_redirect_uri",
            "допустимо от 1 до 10 redirect_uris",
        );
    }

    let auth_method = object
        .get("token_endpoint_auth_method")
        .and_then(Value::as_str)
        .unwrap_or("none");
    if !matches!(
        auth_method,
        "none" | "client_secret_post" | "client_secret_basic"
    ) {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_client_metadata",
            "неподдерживаемый token_endpoint_auth_method",
        );
    }

    let client_name: String = object
        .get("client_name")
        .and_then(Value::as_str)
        .unwrap_or("MCP-клиент")
        .chars()
        .filter(|ch| !ch.is_control())
        .take(MAX_CLIENT_NAME_CHARS)
        .collect();

    let client_id = random_token();
    let client_secret = (auth_method != "none").then(random_token);
    let client_secret_hash = client_secret.as_deref().map(hash_token);

    let Ok(db) = state.pool.get().await else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        );
    };
    prune_expired_oauth(&db).await;
    let client_count: i64 = match db
        .query_one("SELECT count(*) FROM mcp_oauth_clients", &[])
        .await
    {
        Ok(row) => row.get(0),
        Err(_) => {
            return oauth_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "server_error",
                "ошибка проверки лимита клиентов",
            );
        }
    };
    if client_count >= MAX_DCR_CLIENTS {
        let _ = db
            .execute(
                "DELETE FROM mcp_oauth_clients c
                 WHERE c.created_at < now() - interval '24 hours'
                   AND NOT EXISTS (SELECT 1 FROM mcp_oauth_tokens t WHERE t.client_id = c.client_id AND t.expires_at > now())
                   AND NOT EXISTS (SELECT 1 FROM mcp_oauth_codes k WHERE k.client_id = c.client_id AND k.expires_at > now())",
                &[],
            )
            .await;
        let remaining: i64 = db
            .query_one("SELECT count(*) FROM mcp_oauth_clients", &[])
            .await
            .map(|r| r.get(0))
            .unwrap_or(MAX_DCR_CLIENTS);
        if remaining >= MAX_DCR_CLIENTS {
            return oauth_error(
                StatusCode::TOO_MANY_REQUESTS,
                "too_many_clients",
                "превышен лимит зарегистрированных клиентов",
            );
        }
    }
    if db
        .execute(
            "INSERT INTO mcp_oauth_clients (client_id, client_name, redirect_uris, token_endpoint_auth_method, client_secret_hash)
             VALUES ($1, $2, $3, $4, $5)",
            &[&client_id, &client_name, &redirect_uris, &auth_method, &client_secret_hash],
        )
        .await
        .is_err()
    {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error", "не удалось сохранить клиента");
    }

    let mut response = json!({
        "client_id": client_id,
        "client_name": client_name,
        "redirect_uris": redirect_uris,
        "token_endpoint_auth_method": auth_method,
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
    });
    if let Some(secret) = client_secret {
        response["client_secret"] = json!(secret);
        response["client_secret_expires_at"] = json!(0);
    }
    no_store_json(StatusCode::CREATED, response)
}

#[derive(Deserialize)]
struct AuthorizeParams {
    client_id: String,
    redirect_uri: Option<String>,
    response_type: String,
    code_challenge: String,
    code_challenge_method: String,
    state: Option<String>,
    scope: Option<String>,
    resource: Option<String>,
}

#[derive(Deserialize)]
struct AuthorizeForm {
    #[serde(flatten)]
    params: AuthorizeParams,
    token: String,
}

struct VerifiedAuthorize {
    client_name: String,
    redirect_uri: String,
}

struct OAuthFailure(StatusCode, &'static str, &'static str);

impl IntoResponse for OAuthFailure {
    fn into_response(self) -> Response {
        oauth_error(self.0, self.1, self.2)
    }
}

async fn verify_authorize(
    state: &AppState,
    params: &AuthorizeParams,
) -> Result<VerifiedAuthorize, OAuthFailure> {
    if params.response_type != "code"
        || params.code_challenge_method != "S256"
        || params.code_challenge.is_empty()
        || !params
            .code_challenge
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(OAuthFailure(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "требуется response_type=code и PKCE S256",
        ));
    }
    if let Some(resource) = params.resource.as_deref() {
        if !resource_matches(&state.config.public_url, resource) {
            return Err(OAuthFailure(
                StatusCode::BAD_REQUEST,
                "invalid_target",
                "недопустимый параметр resource",
            ));
        }
    }

    let Ok(db) = state.pool.get().await else {
        return Err(OAuthFailure(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        ));
    };
    let row = db
        .query_opt(
            "SELECT client_name, redirect_uris FROM mcp_oauth_clients WHERE client_id = $1",
            &[&params.client_id],
        )
        .await
        .map_err(|_| {
            OAuthFailure(
                StatusCode::INTERNAL_SERVER_ERROR,
                "server_error",
                "ошибка чтения клиента",
            )
        })?;
    let Some(row) = row else {
        return Err(OAuthFailure(
            StatusCode::BAD_REQUEST,
            "invalid_client",
            "клиент не найден",
        ));
    };
    let client_name: String = row.get(0);
    let uris: Vec<String> = row.get(1);
    let resolved_redirect = match params.redirect_uri.as_deref() {
        Some(uri) if uris.iter().any(|registered| registered == uri) => uri.to_string(),
        None if uris.len() == 1 => uris[0].clone(),
        _ => {
            return Err(OAuthFailure(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "неизвестный redirect_uri",
            ));
        }
    };
    Ok(VerifiedAuthorize {
        client_name,
        redirect_uri: resolved_redirect,
    })
}

fn consent_page(
    params: &AuthorizeParams,
    verified: &VerifiedAuthorize,
    error: Option<&str>,
) -> String {
    let mut hidden_fields = vec![
        ("client_id", params.client_id.as_str()),
        ("redirect_uri", verified.redirect_uri.as_str()),
        ("response_type", params.response_type.as_str()),
        ("code_challenge", params.code_challenge.as_str()),
        (
            "code_challenge_method",
            params.code_challenge_method.as_str(),
        ),
    ];
    if let Some(value) = params.state.as_deref() {
        hidden_fields.push(("state", value));
    }
    if let Some(value) = params.scope.as_deref() {
        hidden_fields.push(("scope", value));
    }
    if let Some(value) = params.resource.as_deref() {
        hidden_fields.push(("resource", value));
    }
    let hidden: String = hidden_fields
        .iter()
        .map(|(name, value)| {
            format!(
                r#"<input type="hidden" name="{name}" value="{}">"#,
                escape_html(value)
            )
        })
        .collect();
    let error_line = error
        .map(|message| format!(r#"<p class="error">{}</p>"#, escape_html(message)))
        .unwrap_or_default();
    let redirect_host = Url::parse(&verified.redirect_uri)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned))
        .unwrap_or_default();
    let client_label = escape_html(&verified.client_name);
    let host_label = escape_html(&redirect_host);

    format!(
        r#"<!doctype html>
<html lang="ru"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Доступ к Eesti keele treener</title>
<style>body{{font-family:system-ui,sans-serif;max-width:28rem;margin:2rem auto;padding:0 1rem;line-height:1.5}}input{{width:100%;padding:.6rem;font-size:1rem;box-sizing:border-box;margin-top:.3rem}}button{{padding:.65rem 1.1rem;font-size:1rem;margin-top:.9rem;cursor:pointer}}.error{{color:#b00020;font-weight:600}}</style>
</head><body>
<h1>Eesti keele treener · MCP</h1>
<p>Клиент <strong>{client_label}</strong> (<code>{host_label}</code>) запрашивает доступ к словарю, тренировке слов B1 и журналу прогресса.</p>
<p>Введите ключ <code>EESTI_MCP_TOKEN</code>, чтобы разрешить подключение.</p>
{error_line}
<form method="post" action="/authorize">{hidden}
<label>Ключ доступа<input type="password" name="token" autocomplete="off" required></label>
<button type="submit">Разрешить</button>
</form></body></html>"#
    )
}

async fn authorize_page(
    State(state): State<Arc<AppState>>,
    ClientIp(ip): ClientIp,
    Query(params): Query<AuthorizeParams>,
) -> Response {
    if !check_oauth_rate("authorize_get", &ip, 60) {
        return oauth_error(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limit_exceeded",
            "слишком много запросов",
        );
    }
    let verified = match verify_authorize(&state, &params).await {
        Ok(verified) => verified,
        Err(failure) => return failure.into_response(),
    };
    (
        StatusCode::OK,
        [
            (header::CACHE_CONTROL, "no-store"),
            (header::PRAGMA, "no-cache"),
        ],
        Html(consent_page(&params, &verified, None)),
    )
        .into_response()
}

async fn authorize_submit(
    State(state): State<Arc<AppState>>,
    ClientIp(ip): ClientIp,
    Form(form): Form<AuthorizeForm>,
) -> Response {
    if !check_oauth_rate("authorize_post", &ip, 30) {
        return oauth_error(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limit_exceeded",
            "слишком много запросов",
        );
    }
    let verified = match verify_authorize(&state, &form.params).await {
        Ok(verified) => verified,
        Err(failure) => return failure.into_response(),
    };
    if !constant_time_eq(form.token.trim(), &state.config.token) {
        let html = consent_page(&form.params, &verified, Some("Неверный ключ доступа"));
        return (
            StatusCode::UNAUTHORIZED,
            [
                (header::CACHE_CONTROL, "no-store"),
                (header::PRAGMA, "no-cache"),
            ],
            Html(html),
        )
            .into_response();
    }

    let code = random_token();
    let code_hash = hash_token(&code);
    let Ok(db) = state.pool.get().await else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        );
    };
    let _ = db
        .execute("DELETE FROM mcp_oauth_codes WHERE expires_at <= now()", &[])
        .await;
    if db
        .execute(
            "INSERT INTO mcp_oauth_codes (code_hash, client_id, redirect_uri, code_challenge, expires_at)
             VALUES ($1, $2, $3, $4, now() + ($5::bigint * interval '1 second'))",
            &[
                &code_hash,
                &form.params.client_id,
                &verified.redirect_uri,
                &form.params.code_challenge,
                &CODE_TTL_SECS,
            ],
        )
        .await
        .is_err()
    {
        return oauth_error(StatusCode::INTERNAL_SERVER_ERROR, "server_error", "не удалось выдать код");
    }

    let Ok(mut target) = Url::parse(&verified.redirect_uri) else {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "некорректный redirect_uri",
        );
    };
    {
        let mut pairs = target.query_pairs_mut();
        pairs.append_pair("code", &code);
        if let Some(state_value) = form.params.state.as_deref() {
            pairs.append_pair("state", state_value);
        }
    }
    (
        StatusCode::FOUND,
        [
            (header::LOCATION, target.to_string()),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
    )
        .into_response()
}

#[derive(Deserialize)]
struct TokenForm {
    grant_type: String,
    client_id: Option<String>,
    client_secret: Option<String>,
    code: Option<String>,
    redirect_uri: Option<String>,
    code_verifier: Option<String>,
    refresh_token: Option<String>,
}

async fn authenticate_client(
    state: &AppState,
    headers: &HeaderMap,
    form_client_id: Option<&str>,
    form_client_secret: Option<&str>,
) -> Result<String, OAuthFailure> {
    let basic = basic_client_credentials(headers);
    let client_id = match (basic.as_ref().map(|(id, _)| id.as_str()), form_client_id) {
        (Some(basic_id), Some(form_id)) if basic_id != form_id => {
            return Err(OAuthFailure(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "несовпадающий client_id",
            ));
        }
        (Some(basic_id), _) => basic_id.to_string(),
        (None, Some(form_id)) if !form_id.is_empty() => form_id.to_string(),
        _ => {
            return Err(OAuthFailure(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "не передан client_id",
            ));
        }
    };

    let Ok(db) = state.pool.get().await else {
        return Err(OAuthFailure(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        ));
    };
    let row = db
        .query_opt(
            "SELECT token_endpoint_auth_method, client_secret_hash FROM mcp_oauth_clients WHERE client_id = $1",
            &[&client_id],
        )
        .await
        .map_err(|_| OAuthFailure(StatusCode::INTERNAL_SERVER_ERROR, "server_error", "ошибка проверки клиента"))?;
    let Some(row) = row else {
        return Err(OAuthFailure(
            StatusCode::UNAUTHORIZED,
            "invalid_client",
            "неизвестный клиент",
        ));
    };

    let auth_method: String = row.get(0);
    let expected_secret_hash: Option<String> = row.get(1);
    match auth_method.as_str() {
        "none" => {
            if basic.is_some() || form_client_secret.is_some_and(|secret| !secret.is_empty()) {
                return Err(OAuthFailure(
                    StatusCode::UNAUTHORIZED,
                    "invalid_client",
                    "публичный клиент не использует секрет",
                ));
            }
        }
        "client_secret_basic" | "client_secret_post" => {
            let presented =
                match auth_method.as_str() {
                    "client_secret_basic" => basic
                        .as_ref()
                        .map(|(_, secret)| secret.as_str())
                        .ok_or(OAuthFailure(
                            StatusCode::UNAUTHORIZED,
                            "invalid_client",
                            "требуется HTTP Basic авторизация клиента",
                        ))?,
                    _ => form_client_secret.ok_or(OAuthFailure(
                        StatusCode::UNAUTHORIZED,
                        "invalid_client",
                        "требуется client_secret",
                    ))?,
                };
            let matches = expected_secret_hash
                .as_deref()
                .is_some_and(|expected| constant_time_eq(&hash_token(presented), expected));
            if !matches {
                return Err(OAuthFailure(
                    StatusCode::UNAUTHORIZED,
                    "invalid_client",
                    "неверный секрет клиента",
                ));
            }
        }
        _ => {
            return Err(OAuthFailure(
                StatusCode::UNAUTHORIZED,
                "invalid_client",
                "неподдерживаемый клиент",
            ));
        }
    }

    Ok(client_id)
}

async fn token(
    State(state): State<Arc<AppState>>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Form(form): Form<TokenForm>,
) -> Response {
    if !check_oauth_rate("token", &ip, 60) {
        return oauth_error(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limit_exceeded",
            "слишком много запросов",
        );
    }
    let client_id = match authenticate_client(
        &state,
        &headers,
        form.client_id.as_deref(),
        form.client_secret.as_deref(),
    )
    .await
    {
        Ok(id) => id,
        Err(failure) => return failure.into_response(),
    };

    match form.grant_type.as_str() {
        "authorization_code" => exchange_code(&state.pool, &client_id, &form).await,
        "refresh_token" => rotate_refresh_token(&state.pool, &client_id, &form).await,
        _ => oauth_error(
            StatusCode::BAD_REQUEST,
            "unsupported_grant_type",
            "поддерживаются только authorization_code и refresh_token",
        ),
    }
}

async fn exchange_code(pool: &Pool, client_id: &str, form: &TokenForm) -> Response {
    let (Some(code), Some(verifier)) = (&form.code, &form.code_verifier) else {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "требуются code и code_verifier",
        );
    };
    let Ok(db) = pool.get().await else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        );
    };
    let code_hash = hash_token(code);
    let row = db
        .query_opt(
            "DELETE FROM mcp_oauth_codes
             WHERE code_hash = $1 AND expires_at > now()
             RETURNING client_id, redirect_uri, code_challenge",
            &[&code_hash],
        )
        .await;
    let Ok(row) = row else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "ошибка обмена кода",
        );
    };
    let Some(row) = row else {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_grant",
            "код недействителен или истёк",
        );
    };

    let bound_client: String = row.get(0);
    let bound_uri: String = row.get(1);
    let challenge: String = row.get(2);
    let uri_matches = form.redirect_uri.as_deref() == Some(bound_uri.as_str());
    if bound_client != client_id || !uri_matches || !pkce_matches(verifier, &challenge) {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_grant",
            "проверка кода не пройдена",
        );
    }

    issue_tokens(pool, client_id).await
}

async fn rotate_refresh_token(pool: &Pool, client_id: &str, form: &TokenForm) -> Response {
    let Some(refresh) = &form.refresh_token else {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "требуется refresh_token",
        );
    };
    let Ok(db) = pool.get().await else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        );
    };
    let refresh_hash = hash_token(refresh);
    let row = db
        .query_opt(
            "DELETE FROM mcp_oauth_tokens
             WHERE token_hash = $1 AND kind = 'refresh' AND client_id = $2 AND expires_at > now()
             RETURNING client_id",
            &[&refresh_hash, &client_id],
        )
        .await;
    let Ok(row) = row else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "ошибка обновления токена",
        );
    };
    if row.is_none() {
        return oauth_error(
            StatusCode::BAD_REQUEST,
            "invalid_grant",
            "refresh_token недействителен",
        );
    }

    issue_tokens(pool, client_id).await
}

async fn issue_tokens(pool: &Pool, client_id: &str) -> Response {
    let access = random_token();
    let refresh = random_token();
    let Ok(mut db) = pool.get().await else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        );
    };
    let Ok(tx) = db.transaction().await else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "не удалось начать транзакцию",
        );
    };

    for (raw, kind, ttl) in [
        (&access, "access", ACCESS_TTL_SECS),
        (&refresh, "refresh", REFRESH_TTL_SECS),
    ] {
        let hash = hash_token(raw);
        if tx
            .execute(
                "INSERT INTO mcp_oauth_tokens (token_hash, client_id, kind, expires_at)
                 VALUES ($1, $2, $3, now() + ($4::bigint * interval '1 second'))",
                &[&hash, &client_id, &kind, &ttl],
            )
            .await
            .is_err()
        {
            return oauth_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "server_error",
                "не удалось выдать токены",
            );
        }
    }
    if tx.commit().await.is_err() {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "не удалось сохранить токены",
        );
    }

    no_store_json(
        StatusCode::OK,
        json!({
            "access_token": access,
            "token_type": "Bearer",
            "expires_in": ACCESS_TTL_SECS,
            "refresh_token": refresh,
            "scope": "mcp",
        }),
    )
}

#[derive(Deserialize)]
struct RevokeForm {
    token: String,
    #[allow(dead_code)]
    token_type_hint: Option<String>,
}

async fn revoke(
    State(state): State<Arc<AppState>>,
    ClientIp(ip): ClientIp,
    Form(form): Form<RevokeForm>,
) -> Response {
    if !check_oauth_rate("revoke", &ip, 60) {
        return oauth_error(
            StatusCode::TOO_MANY_REQUESTS,
            "rate_limit_exceeded",
            "слишком много запросов",
        );
    }
    let Ok(db) = state.pool.get().await else {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "база OAuth недоступна",
        );
    };
    prune_expired_oauth(&db).await;
    let hash = hash_token(&form.token);
    if db
        .execute(
            "DELETE FROM mcp_oauth_tokens WHERE token_hash = $1",
            &[&hash],
        )
        .await
        .is_err()
    {
        return oauth_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "server_error",
            "не удалось отозвать токен",
        );
    }
    no_store_json(StatusCode::OK, json!({}))
}
