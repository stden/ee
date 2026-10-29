use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
    transport::stdio,
    ErrorData, ServerHandler, ServiceExt,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// Тот же контракт, что отдаёт eesti-trainer-backend на /exercises.
#[derive(Deserialize, Serialize)]
struct Exercise {
    id: u32,
    word: String,
    translation: String,
    difficulty: String,
}

#[derive(Deserialize, JsonSchema)]
struct ListArgs {
    /// Точное значение уровня, например "Beginner" или "Elementary". Без него вернутся все упражнения.
    difficulty: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct GetArgs {
    /// Идентификатор упражнения.
    id: u32,
}

#[derive(Clone)]
struct TrainerTools {
    api_url: String,
    http: reqwest::Client,
}

fn internal(error: reqwest::Error) -> ErrorData {
    ErrorData::internal_error(format!("eesti-trainer API: {error}"), None)
}

#[tool_router]
impl TrainerTools {
    fn new(api_url: String) -> Self {
        Self {
            api_url,
            http: reqwest::Client::new(),
        }
    }

    async fn exercises(&self) -> Result<Vec<Exercise>, ErrorData> {
        let url = format!("{}/exercises", self.api_url);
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

    #[tool(description = "Список упражнений эстонского тренажёра, можно отфильтровать по уровню")]
    async fn list_exercises(
        &self,
        Parameters(args): Parameters<ListArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut exercises = self.exercises().await?;
        if let Some(difficulty) = args.difficulty {
            exercises.retain(|exercise| exercise.difficulty == difficulty);
        }
        let json = serde_json::to_string_pretty(&exercises)
            .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
    }

    #[tool(description = "Одно упражнение эстонского тренажёра по идентификатору")]
    async fn get_exercise(
        &self,
        Parameters(args): Parameters<GetArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let exercise = self
            .exercises()
            .await?
            .into_iter()
            .find(|exercise| exercise.id == args.id)
            .ok_or_else(|| {
                ErrorData::invalid_params(format!("упражнение {} не найдено", args.id), None)
            })?;
        let json = serde_json::to_string_pretty(&exercise)
            .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
        Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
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
