// Схема словаря: команда seed заполняет эти таблицы, сервер читает их, MCP-сервер правит их по allow-list ниже.
pub const CREATE_DICTIONARY: &str = "CREATE TABLE IF NOT EXISTS exercises (
    id INTEGER PRIMARY KEY,
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    difficulty TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS colors (
    id INTEGER PRIMARY KEY,
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    swatch TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS verbs (
    id INTEGER PRIMARY KEY,
    ma TEXT NOT NULL,
    da TEXT NOT NULL,
    n TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    highlight TEXT NOT NULL,
    picture TEXT
);
CREATE TABLE IF NOT EXISTS gradation (
    id INTEGER PRIMARY KEY,
    grp TEXT NOT NULL,
    sg TEXT NOT NULL,
    pl TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    picture TEXT
);
CREATE TABLE IF NOT EXISTS b1_themes (
    id INTEGER PRIMARY KEY,
    theme TEXT NOT NULL,
    ru TEXT NOT NULL,
    translation TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS b1_words (
    id SERIAL PRIMARY KEY,
    theme_id INTEGER NOT NULL REFERENCES b1_themes (id),
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL
);
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS ma_color TEXT;
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS da_color TEXT;
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS n_color TEXT";


// Таблицы словаря, которые можно менять через MCP: имя, колонка-ключ, редактируемые колонки и те, что могут быть пустыми.
pub struct Table {
    pub name: &'static str,
    pub key: &'static str,
    pub columns: &'static [&'static str],
    pub nullable: &'static [&'static str],
}

pub const TABLES: &[Table] = &[
    Table {
        name: "exercises",
        key: "id",
        columns: &["word", "translation", "ru", "difficulty"],
        nullable: &[],
    },
    Table {
        name: "colors",
        key: "id",
        columns: &["word", "translation", "ru", "swatch"],
        nullable: &[],
    },
    Table {
        name: "verbs",
        key: "id",
        columns: &["ma", "da", "n", "translation", "ru", "highlight", "picture", "ma_color", "da_color", "n_color"],
        nullable: &["picture", "ma_color", "da_color", "n_color"],
    },
    Table {
        name: "gradation",
        key: "id",
        columns: &["grp", "sg", "pl", "translation", "ru", "picture"],
        nullable: &["picture"],
    },
    Table {
        name: "b1_themes",
        key: "id",
        columns: &["theme", "ru", "translation"],
        nullable: &[],
    },
    Table {
        name: "b1_words",
        key: "id",
        columns: &["theme_id", "word", "translation", "ru"],
        nullable: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    // Allow-list MCP-сервера должен описывать ровно то, что создаёт CREATE_DICTIONARY.
    #[test]
    fn editable_tables_and_columns_exist_in_schema() {
        for table in TABLES {
            assert!(
                CREATE_DICTIONARY.contains(&format!("CREATE TABLE IF NOT EXISTS {} (", table.name)),
                "таблицы {} нет в схеме",
                table.name
            );
            for column in table.columns.iter().copied().chain(std::iter::once(table.key)) {
                let defined = CREATE_DICTIONARY.contains(&format!("    {column} "))
                    || CREATE_DICTIONARY.contains(&format!("EXISTS {column} "));
                assert!(defined, "колонки {}.{column} нет в схеме", table.name);
            }
        }
    }
}
