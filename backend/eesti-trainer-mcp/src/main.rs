use deadpool_postgres::{Manager, Pool};
use eesti_trainer_core::schema::{Table, TABLES};
use eesti_trainer_core::{normalize, CefrLevel, FormColor, HIGHLIGHTS, LEARNED_STREAK};
use rmcp::{
    handler::server::wrapper::Parameters,
    model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router, ErrorData, ServerHandler, ServiceExt,
};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use tokio_postgres::{types::ToSql, NoTls};

mod http;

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

#[derive(Deserialize, JsonSchema)]
struct CheckArgs {
    /// Номер слова, который вернул vocabulary_next.
    id: u64,
    /// Эстонское слово, которое написал ученик.
    answer: String,
}

#[derive(Deserialize, JsonSchema)]
struct UpdateArgs {
    /// Таблица словаря: exercises, colors, verbs, gradation, b1_themes или b1_words.
    table: String,
    /// Номер записи (поле id).
    id: i64,
    /// Имя поля, например "translation" или "ma_color".
    field: String,
    /// Новое значение. Пустая строка или null очищают поле, если оно может быть пустым.
    value: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
struct AddArgs {
    /// Таблица словаря: exercises, colors, verbs, gradation, b1_themes или b1_words.
    table: String,
    /// Значения полей: имя колонки → значение, например {"id": 68, "ma": "...", "da": "...", "n": "..."}.
    fields: Value,
}

// Слово из словаря B1; его номер (id) — позиция в списке по всем темам.
struct VocabularyEntry {
    theme: String,
    word: String,
    en: String,
    ru: String,
    tr: String,
}

#[derive(Clone)]
struct TrainerTools {
    api_url: String,
    http: reqwest::Client,
    // Адрес базы для записи в словарь; задаётся EESTI_DATABASE_URL.
    db_url: Option<String>,
}

fn internal(error: reqwest::Error) -> ErrorData {
    ErrorData::internal_error(format!("eesti-trainer API: {error}"), None)
}

fn db_error(error: tokio_postgres::Error) -> ErrorData {
    ErrorData::internal_error(format!("база словаря: {error}"), None)
}

fn invalid(message: String) -> ErrorData {
    ErrorData::invalid_params(message, None)
}

// Кодирует слово для query-строки без лишних зависимостей: латиница и цифры как есть, остальное байтами %XX.
fn urlencoding(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

fn json_result(value: &Value) -> Result<CallToolResult, ErrorData> {
    let json = serde_json::to_string_pretty(value)
        .expect("сериализация serde_json::Value в строку безошибочна");
    Ok(CallToolResult::success(vec![ContentBlock::text(json)]))
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

// Все слова B1 одним списком в порядке тем; тот же порядок, что у номеров в vocabulary_next и vocabulary_check.
fn vocabulary_entries(vocabulary: &Value) -> Vec<VocabularyEntry> {
    let mut entries = Vec::new();
    for theme in vocabulary["themes"].as_array().into_iter().flatten() {
        for entry in theme["words"].as_array().into_iter().flatten() {
            entries.push(VocabularyEntry {
                theme: text(&theme["theme"]),
                word: text(&entry["word"]),
                en: text(&entry["en"]),
                ru: text(&entry["ru"]),
                tr: text(&entry["tr"]),
            });
        }
    }
    entries
}

// Имена цветов подсветки из core: те же, что пишет seed в таблицу verbs.
fn color_names() -> [&'static str; 4] {
    FormColor::ALL.map(FormColor::as_str)
}

// Слова, которые уже выучены по серии верных ответов из /progress.
fn learned_words(progress: &Value) -> HashSet<String> {
    progress
        .as_array()
        .into_iter()
        .flatten()
        .filter(|row| row["streak"].as_i64().unwrap_or(0) >= LEARNED_STREAK)
        .map(|row| normalize(&text(&row["word"])))
        .collect()
}

// Случайный индекс без внешних зависимостей: для выбора слова на тренировке достаточно наносекунд.
fn random_index(len: usize) -> usize {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |time| time.subsec_nanos() as usize);
    nanos % len
}

fn find_table(name: &str) -> Result<&'static Table, ErrorData> {
    TABLES
        .iter()
        .find(|table| table.name == name)
        .ok_or_else(|| invalid(format!("таблицы {name} нет в словаре; есть: exercises, colors, verbs, gradation, b1_themes, b1_words")))
}

// SQL-тип колонки: ключи и theme_id — целые числа, остальные — текст.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SqlType {
    Integer,
    Text,
}

impl SqlType {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Integer => "integer",
            Self::Text => "text",
        }
    }
}

fn sql_type(column: &str) -> SqlType {
    if column == "id" || column == "theme_id" {
        SqlType::Integer
    } else {
        SqlType::Text
    }
}

fn is_hex_color(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(u8::is_ascii_hexdigit)
}

// Проверяет значение поля и приводит его к виду для записи; None — поле очищается (NULL).
fn clean_value(table: &Table, column: &str, value: Option<&str>) -> Result<Option<String>, String> {
    let nullable = table.nullable.contains(&column);
    let text = value
        .map(str::trim)
        .filter(|text| !text.is_empty() || column == "highlight" || column == "level");
    let Some(text) = text else {
        return if nullable {
            Ok(None)
        } else {
            Err(format!("поле {column} не может быть пустым"))
        };
    };
    match column {
        "ma_color" | "da_color" | "n_color" if text.parse::<FormColor>().is_err() => Err(format!(
            "цвет {column}: допустимы {}",
            color_names().join(", ")
        )),
        "highlight" if !HIGHLIGHTS.contains(&text) => {
            Err("highlight: допустимы forms, n или пустая строка".to_string())
        }
        "level" if !text.is_empty() && text.parse::<CefrLevel>().is_err() => {
            Err("level: допустимы A1, A2, B1 или пустая строка".to_string())
        }
        "swatch" if !is_hex_color(text) => {
            Err("swatch: цвет плашки должен быть вида #rrggbb".to_string())
        }
        "id" | "theme_id" if text.parse::<i32>().is_err() => {
            Err(format!("поле {column} должно быть целым числом"))
        }
        _ => Ok(Some(text.to_string())),
    }
}

// Добавляет в список problems строки из запроса: первая колонка — номер записи (или список номеров), problem — текст проблемы.
async fn collect_problems(
    client: &tokio_postgres::Client,
    sql: &str,
    table: &str,
    problem: &str,
    problems: &mut Vec<Value>,
) -> Result<(), ErrorData> {
    for row in client.query(sql, &[]).await.map_err(db_error)? {
        let id: String = row.get("id");
        problems.push(json!({"table": table, "id": id, "problem": problem}));
    }
    Ok(())
}

// Инструменты отдают ответ бэкенда как есть: словарь описан в одном месте, в eesti-trainer-backend.
#[tool_router]
impl TrainerTools {
    fn new(api_url: String, db_url: Option<String>) -> Self {
        Self {
            api_url,
            http: reqwest::Client::new(),
            db_url,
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

    async fn post(&self, path: &str, body: Value) -> Result<Value, ErrorData> {
        let url = format!("{}/{}", self.api_url, path);
        self.http
            .post(url)
            .json(&body)
            .send()
            .await
            .and_then(|response| response.error_for_status())
            .map_err(internal)?
            .json()
            .await
            .map_err(internal)
    }

    // Подключение к базе словаря на один вызов; без EESTI_DATABASE_URL запись недоступна.
    async fn db(&self) -> Result<tokio_postgres::Client, ErrorData> {
        let url = self.db_url.as_deref().ok_or_else(|| {
            ErrorData::internal_error("EESTI_DATABASE_URL не задан: словарь нельзя менять", None)
        })?;
        let (client, connection) = tokio_postgres::connect(url, NoTls)
            .await
            .map_err(db_error)?;
        tokio::spawn(async move {
            let _ = connection.await;
        });
        Ok(client)
    }

    #[tool(
        description = "Упражнения: слово, переводы на английский (translation), русский (ru) и турецкий (tr), уровень; можно отфильтровать по уровню"
    )]
    async fn list_exercises(
        &self,
        Parameters(args): Parameters<ListArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut exercises = self.fetch("exercises").await?;
        if let (Some(difficulty), Some(list)) = (args.difficulty, exercises.as_array_mut()) {
            list.retain(|exercise| exercise["difficulty"] == difficulty);
        }
        json_result(&exercises)
    }

    #[tool(description = "Одно упражнение по идентификатору")]
    async fn get_exercise(
        &self,
        Parameters(args): Parameters<GetArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let exercises = self.fetch("exercises").await?;
        let exercise = exercises
            .as_array()
            .and_then(|list| list.iter().find(|exercise| exercise["id"] == args.id))
            .ok_or_else(|| {
                ErrorData::invalid_params(format!("упражнение {} не найдено", args.id), None)
            })?;
        json_result(exercise)
    }

    #[tool(
        description = "Цвета: слово, переводы на английский, русский и турецкий (tr), образец цвета (picture)"
    )]
    async fn list_colors(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("colors").await?)
    }

    #[tool(
        description = "Глаголы: формы MA, DA и N (1 лицо ед. ч.), переводы на английский, русский и турецкий (tr), выделение как в тетради, цвет подсветки каждой формы (ma_color, da_color, n_color), картинка"
    )]
    async fn list_verbs(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("verbs").await?)
    }

    #[tool(
        description = "Чередование ступеней существительных: единственное (sg) и множественное (pl) число, группа, переводы en, ru, tr; квадратные скобки отмечают изменяющуюся часть"
    )]
    async fn list_gradation(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("gradation").await?)
    }

    #[tool(
        description = "Словарь уровня B1 по темам: theme (эстонское название), en, ru, tr и words со словом и переводами; можно выбрать одну тему"
    )]
    async fn list_vocabulary(
        &self,
        Parameters(args): Parameters<ThemeArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut vocabulary = self.fetch("vocabulary").await?;
        if let (Some(theme), Some(themes)) = (args.theme, vocabulary["themes"].as_array_mut()) {
            themes.retain(|entry| entry["theme"] == theme);
        }
        json_result(&vocabulary)
    }

    #[tool(
        description = "Прогресс по словам: сколько раз отвечено верно и неверно, серия подряд, время последнего верного ответа (UTC)"
    )]
    async fn list_progress(&self) -> Result<CallToolResult, ErrorData> {
        json_result(&self.fetch("progress").await?)
    }

    #[tool(
        description = "Журнал попыток: слово, что было написано, верно или нет, время (UTC); можно выбрать одно слово"
    )]
    async fn list_answers(
        &self,
        Parameters(args): Parameters<AnswersArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let mut path = format!("answers?limit={}", args.limit.unwrap_or(100));
        if let Some(word) = args.word {
            path.push_str(&format!("&word={}", urlencoding(&word)));
        }
        json_result(&self.fetch(&path).await?)
    }

    #[tool(
        description = "Слово для тренировки из словаря B1: случайное невыученное (серия верных ответов меньше 3), можно выбрать тему. Возвращает id, тему, английский, русский и турецкий перевод; эстонское слово не показывает, его нужно угадать — ответ проверяет vocabulary_check"
    )]
    async fn vocabulary_next(
        &self,
        Parameters(args): Parameters<ThemeArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let entries = vocabulary_entries(&self.fetch("vocabulary").await?);
        let learned = learned_words(&self.fetch("progress").await?);
        let candidates: Vec<usize> = (0..entries.len())
            .filter(|&id| {
                args.theme
                    .as_ref()
                    .is_none_or(|theme| entries[id].theme == *theme)
            })
            .filter(|&id| !learned.contains(&normalize(&entries[id].word)))
            .collect();
        if candidates.is_empty() {
            return json_result(&json!({"message": "Все слова выбранной темы уже выучены"}));
        }
        let id = candidates[random_index(candidates.len())];
        let entry = &entries[id];
        json_result(
            &json!({"id": id, "theme": entry.theme, "en": entry.en, "ru": entry.ru, "tr": entry.tr}),
        )
    }

    #[tool(
        description = "Проверка ответа на слово из vocabulary_next: сравнивает написанное с эстонским словом, записывает ответ в прогресс и возвращает верно ли, правильное слово и переводы"
    )]
    async fn vocabulary_check(
        &self,
        Parameters(args): Parameters<CheckArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let entries = vocabulary_entries(&self.fetch("vocabulary").await?);
        let entry = entries.get(args.id as usize).ok_or_else(|| {
            ErrorData::invalid_params(format!("слово с номером {} не найдено", args.id), None)
        })?;
        let correct = normalize(&args.answer) == normalize(&entry.word);
        self.post(
            "progress",
            json!({"word": entry.word, "correct": correct, "answer": args.answer}),
        )
        .await?;
        json_result(
            &json!({"correct": correct, "word": entry.word, "en": entry.en, "ru": entry.ru, "tr": entry.tr, "theme": entry.theme}),
        )
    }

    #[tool(
        description = "Проверка словаря в базе, ничего не меняет: пустые поля, неизвестные цвета и подсветка, цвета плашек не в виде #rrggbb, повторы слов упражнений и форм глаголов, темы B1 без слов"
    )]
    async fn dictionary_check(&self) -> Result<CallToolResult, ErrorData> {
        let client = self.db().await?;
        let mut problems = Vec::new();
        for table in TABLES {
            for column in table.columns {
                let skipped = table.nullable.contains(column)
                    || *column == "highlight"
                    || *column == "level"
                    || sql_type(column) == SqlType::Integer;
                if skipped {
                    continue;
                }
                let sql = format!(
                    "SELECT {key}::text AS id FROM {name} WHERE trim({column}) = ''",
                    key = table.key,
                    name = table.name
                );
                collect_problems(
                    &client,
                    &sql,
                    table.name,
                    &format!("пустое поле {column}"),
                    &mut problems,
                )
                .await?;
            }
        }
        let color_list = color_names()
            .iter()
            .map(|color| format!("'{color}'"))
            .collect::<Vec<_>>()
            .join(", ");
        for column in ["ma_color", "da_color", "n_color"] {
            let sql = format!("SELECT id::text AS id FROM verbs WHERE {column} IS NOT NULL AND {column} NOT IN ({color_list})");
            collect_problems(
                &client,
                &sql,
                "verbs",
                &format!("неизвестный цвет в {column}"),
                &mut problems,
            )
            .await?;
        }
        let highlight_list = HIGHLIGHTS
            .iter()
            .map(|value| format!("'{value}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let sql =
            format!("SELECT id::text AS id FROM verbs WHERE highlight NOT IN ({highlight_list})");
        collect_problems(
            &client,
            &sql,
            "verbs",
            "неизвестное значение highlight",
            &mut problems,
        )
        .await?;
        let level_list = std::iter::once("''".to_string())
            .chain(CefrLevel::ALL.iter().map(|level| format!("'{level}'")))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!("SELECT id::text AS id FROM verbs WHERE level NOT IN ({level_list})");
        collect_problems(
            &client,
            &sql,
            "verbs",
            "неизвестное значение level",
            &mut problems,
        )
        .await?;
        let sql = "SELECT id::text AS id FROM colors WHERE swatch !~ '^#[0-9A-Fa-f]{6}$'";
        collect_problems(
            &client,
            sql,
            "colors",
            "цвет плашки должен быть вида #rrggbb",
            &mut problems,
        )
        .await?;
        let sql = "SELECT string_agg(id::text, ', ') AS id FROM exercises GROUP BY lower(word) HAVING count(*) > 1";
        collect_problems(
            &client,
            sql,
            "exercises",
            "повтор слова (без учёта регистра)",
            &mut problems,
        )
        .await?;
        let sql = "SELECT string_agg(id::text, ', ') AS id FROM verbs GROUP BY lower(ma) HAVING count(*) > 1";
        collect_problems(
            &client,
            sql,
            "verbs",
            "одна форма у нескольких глаголов",
            &mut problems,
        )
        .await?;
        let sql = "SELECT id::text AS id FROM b1_themes t WHERE NOT EXISTS (SELECT 1 FROM b1_words w WHERE w.theme_id = t.id)";
        collect_problems(&client, sql, "b1_themes", "тема без слов", &mut problems).await?;
        json_result(&json!({"ok": problems.is_empty(), "problems": problems}))
    }

    #[tool(
        description = "Исправить одно поле записи словаря в базе: таблица, номер записи (id), имя поля и новое значение. Проверяет допустимые значения: цвета, подсветку, пустые поля"
    )]
    async fn dictionary_update(
        &self,
        Parameters(args): Parameters<UpdateArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let table = find_table(&args.table)?;
        if !table.columns.contains(&args.field.as_str()) {
            return Err(invalid(format!(
                "в таблице {} нет поля {}",
                table.name, args.field
            )));
        }
        let value = clean_value(table, &args.field, args.value.as_deref()).map_err(invalid)?;
        let sql = format!(
            "UPDATE {table} SET {field} = ($1::text)::{ty} WHERE {key} = $2::bigint",
            table = table.name,
            field = args.field,
            ty = sql_type(&args.field).as_str(),
            key = table.key,
        );
        let changed = self
            .db()
            .await?
            .execute(sql.as_str(), &[&value, &args.id])
            .await
            .map_err(db_error)?;
        if changed == 0 {
            return Err(invalid(format!(
                "в таблице {} нет записи с id {}",
                table.name, args.id
            )));
        }
        json_result(
            &json!({"table": table.name, "id": args.id, "field": args.field, "value": value}),
        )
    }

    #[tool(
        description = "Добавить запись в словарь в базе. Поля задаются объектом fields (имя колонки → значение); для таблиц с id поле id обязательно, у b1_words id присваивается само. Обязательные поля проверяются; tr можно опустить для старых клиентов, переданный tr должен быть непустым"
    )]
    async fn dictionary_add(
        &self,
        Parameters(args): Parameters<AddArgs>,
    ) -> Result<CallToolResult, ErrorData> {
        let table = find_table(&args.table)?;
        let object = args
            .fields
            .as_object()
            .ok_or_else(|| invalid("fields должен быть объектом".to_string()))?;
        let mut names: Vec<String> = Vec::new();
        let mut values: Vec<Option<String>> = Vec::new();
        for (column, value) in object {
            if column != table.key && !table.columns.contains(&column.as_str()) {
                return Err(invalid(format!(
                    "в таблице {} нет поля {column}",
                    table.name
                )));
            }
            let raw = match value {
                Value::Null => None,
                Value::String(text) => Some(text.clone()),
                other => Some(other.to_string()),
            };
            values.push(clean_value(table, column, raw.as_deref()).map_err(invalid)?);
            names.push(column.clone());
        }
        let mut required: Vec<&str> = table
            .columns
            .iter()
            .copied()
            .filter(|column| {
                !table.nullable.contains(column) && *column != "tr" && *column != "level"
            })
            .collect();
        if table.name != "b1_words" {
            required.push(table.key);
        }
        let missing = required
            .iter()
            .copied()
            .find(|column| !names.iter().any(|name| name.as_str() == *column));
        if let Some(missing) = missing {
            return Err(invalid(format!("не задано обязательное поле {missing}")));
        }
        let client = self.db().await?;
        // Проверяем уникальность слов (без учёта регистра) перед вставкой в exercises и verbs.
        if let Some((dup_col, dup_sql)) = match table.name {
            "exercises" => Some((
                "word",
                "SELECT 1 FROM exercises WHERE lower(word) = lower($1) LIMIT 1",
            )),
            "verbs" => Some((
                "ma",
                "SELECT 1 FROM verbs WHERE lower(ma) = lower($1) LIMIT 1",
            )),
            _ => None,
        } {
            let candidate = names
                .iter()
                .zip(values.iter())
                .find(|(name, _)| name.as_str() == dup_col)
                .and_then(|(_, val)| val.as_deref())
                .expect("обязательная непустая колонка проверена выше");
            let exists = client
                .query_opt(dup_sql, &[&candidate])
                .await
                .map_err(db_error)?;
            if exists.is_some() {
                return Err(invalid(format!(
                    "в таблице {} уже есть запись с {dup_col} = {candidate}",
                    table.name
                )));
            }
        }
        let placeholders: Vec<String> = names
            .iter()
            .enumerate()
            .map(|(index, column)| format!("(${}::text)::{}", index + 1, sql_type(column).as_str()))
            .collect();
        let sql = format!(
            "INSERT INTO {} ({}) VALUES ({}) RETURNING {}",
            table.name,
            names.join(", "),
            placeholders.join(", "),
            table.key,
        );
        let params: Vec<&(dyn ToSql + Sync)> = values
            .iter()
            .map(|value| value as &(dyn ToSql + Sync))
            .collect();
        let row = client
            .query_one(sql.as_str(), &params)
            .await
            .map_err(db_error)?;
        if table.name == "b1_words" && names.iter().any(|name| name == table.key) {
            client
                .execute(
                    "SELECT setval(pg_get_serial_sequence('b1_words', 'id'), COALESCE((SELECT MAX(id) FROM b1_words), 1), true)",
                    &[],
                )
                .await
                .map_err(db_error)?;
        }
        let id: i32 = row.get(0);
        json_result(&json!({"table": table.name, "id": id}))
    }
}

#[tool_handler]
impl ServerHandler for TrainerTools {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("eesti-trainer", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Инструменты тренажёра эстонского языка (ee.hara.center): чтение словарей (упражнения, цвета, глаголы MA/DA/N, чередование ступеней, словарь B1), тренировка слов B1 (vocabulary_next, vocabulary_check), журнал ответов и прогресс, а также проверка и редактирование записей словаря в базе.",
            )
    }
}

// Обслуживает MCP по паре потоков: в работе это stdin и stdout, в тестах — память.
async fn serve<R, W>(
    tools: TrainerTools,
    reader: R,
    writer: W,
) -> Result<(), Box<dyn std::error::Error>>
where
    R: tokio::io::AsyncRead + Send + Unpin + 'static,
    W: tokio::io::AsyncWrite + Send + Unpin + 'static,
{
    let service = tools.serve((reader, writer)).await?;
    service.waiting().await?;
    Ok(())
}

#[cfg_attr(test, allow(dead_code))]
fn pool_for(url: &str) -> Result<Pool, String> {
    let config: tokio_postgres::Config = url
        .parse()
        .map_err(|error| format!("адрес базы: {error}"))?;
    Ok(Pool::builder(Manager::new(config, NoTls))
        .max_size(4)
        .build()
        .expect("фиксированный max_size(4) без runtime-таймаутов безошибочен"))
}

// Точка входа не попадает в тесты: её строки только читают окружение и запускают нужный транспорт.
#[cfg(not(test))]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_url =
        std::env::var("EESTI_API_URL").unwrap_or_else(|_| "http://127.0.0.1:8000".to_string());
    let db_url = std::env::var("EESTI_DATABASE_URL").ok();
    let tools = TrainerTools::new(api_url, db_url.clone());

    let http_mode =
        std::env::args().any(|arg| arg == "--http") || std::env::var("EESTI_MCP_BIND").is_ok();
    if http_mode {
        let config = http::HttpConfig::from_env().map_err(std::io::Error::other)?;
        let db_url = db_url
            .ok_or_else(|| std::io::Error::other("EESTI_DATABASE_URL не задан для HTTP-режима"))?;
        let pool = pool_for(&db_url).map_err(std::io::Error::other)?;
        http::init_oauth_schema(&pool)
            .await
            .map_err(std::io::Error::other)?;
        http::serve_http(tools, pool, config).await
    } else {
        serve(tools, tokio::io::stdin(), tokio::io::stdout()).await
    }
}

#[cfg(test)]
mod tests;
