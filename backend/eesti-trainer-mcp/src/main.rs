use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
    transport::stdio,
    ErrorData, ServerHandler, ServiceExt,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, JsonSchema)]
struct ListArgs {
    /// Точное значение уровня, например "Beginner" или "Elementary". Без него вернутся все упражнения.
    difficulty: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct GetArgs {
    /// Идентификатор упражнения.
    id: u64,
}

#[derive(Deserialize, JsonSchema)]
struct AnswersArgs {
    /// Эстонское слово; без него вернутся последние ответы по всем словам.
    word: Option<String>,
    /// Сколько последних ответов вернуть (по умолчанию 100, максимум 2000).
    limit: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
struct ThemeArgs {
    /// Название темы по-эстонски, как в списке тем (например "Isik ja perekond"). Без него вернутся все темы.
    theme: Option<String>,
}

#[derive(Clone)]
struct TrainerTools {
    api_url: String,
    http: reqwest::Client,
}

fn internal(error: reqwest::Error) -> ErrorData {
    ErrorData::internal_error(format!("eesti-trainer API: {error}"), None)
}

// Кодирует слово для query-строки без лишних зависимостей: латиница и цифры как есть, остальное байтами %XX.
fn urlencoding(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn json_result(value: &Value) -> Result<CallToolResult, ErrorData> {
    let json = serde_json::to_string_pretty(value).map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
    Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
}

// Инструменты отдают ответ бэкенда как есть: словарь описан в одном месте, в eesti-trainer-backend.
#[tool_router]
impl TrainerTools {
    fn new(api_url: String) -> Self {
        Self {
            api_url,
            http: reqwest::Client::new(),
        }
    }

    async fn fetch(&self, path: &str) -> Result<Value, ErrorData> {
        let url = format!("{}/{}", self.api_url, path);
        self.http
            .get(url)
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(internal)?
            .json()
            .await
            .map_err(internal)
    }

    #[tool(description = "Упражнения: слово, перевод на английский (translation) и русский (ru), уровень; можно отфильтровать по уровню")]
    async fn list_exercises(&self, Parameters(args): Parameters<ListArgs>) -> Result<CallToolResult, ErrorData> {
        let mut exercises = self.fetch("exercises").await?;
        if let (Some(difficulty), Some(list)) = (args.difficulty, exercises.as_array_mut()) {
            list.retain(|exercise| exercise["difficulty"] == difficulty);
        }
        json_result(&exercises)
    }

    #[tool(description = "Одно упражнение по идентификатору")]
    async fn get_exercise(&self, Parameters(args): Parameters<GetArgs>) -> Result<CallToolResult, ErrorData> {
        let exercises = self.fetch("exercises").await?;
        let exercise = exercises
            .as_array()
            .and_then(|list| list.iter().find(|exercise| exercise["id"] == args.id))
            .ok_or_else(|| ErrorData::invalid_params(format!("упражнение {} не найдено", args.id), None))?;
        json_result(exercise)
    }

    #[tool(description = "Цвета: слово, переводы на английский и русский, образец цвета (picture)")]
    async fn list_colors(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("colors").await?)
    }

    #[tool(description = "Глаголы: формы MA, DA и N (1 лицо ед. ч.), переводы на английский и русский, выделение как в тетради, картинка")]
    async fn list_verbs(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("verbs").await?)
    }

    #[tool(description = "Чередование ступеней существительных: единственное (sg) и множественное (pl) число, группа, переводы; квадратные скобки отмечают изменяющуюся часть")]
    async fn list_gradation(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("gradation").await?)
    }

    #[tool(description = "Словарь уровня B1 по темам: theme (эстонское название), ru, en и words со словом и переводами; можно выбрать одну тему")]
    async fn list_vocabulary(&self, Parameters(args): Parameters<ThemeArgs>) -> Result<CallToolResult, ErrorData> {
        let mut vocabulary = self.fetch("vocabulary").await?;
        if let (Some(theme), Some(themes)) = (args.theme, vocabulary["themes"].as_array_mut()) {
            themes.retain(|entry| entry["theme"] == theme);
        }
        json_result(&vocabulary)
    }

    #[tool(description = "Прогресс по словам: сколько раз отвечено верно и неверно, серия подряд, время последнего верного ответа (UTC)")]
    async fn list_progress(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("progress").await?)
    }

    #[tool(description = "Журнал попыток: слово, что было написано, верно или нет, время (UTC); можно выбрать одно слово")]
    async fn list_answers(&self, Parameters(args): Parameters<AnswersArgs>) -> Result<CallToolResult, ErrorData> {
        let mut path = format!("answers?limit={}", args.limit.unwrap_or(100));
        if let Some(word) = args.word {
            path.push_str(&format!("&word={}", urlencoding(&word)));
        }
        json_result(&self.fetch(&path).await?)
    }
}

#[tool_handler]
impl ServerHandler for TrainerTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("eesti-trainer", env!("CARGO_PKG_VERSION")))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_url = std::env::var("EESTI_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());
    let service = TrainerTools::new(api_url).serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
