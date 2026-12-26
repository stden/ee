// Схема словаря: команда seed заполняет эти таблицы, сервер читает их, MCP-сервер правит их по allow-list ниже.
pub const CREATE_DICTIONARY: &str = "CREATE TABLE IF NOT EXISTS exercises (
    id INTEGER PRIMARY KEY,
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    tr TEXT NOT NULL DEFAULT '',
    difficulty TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS colors (
    id INTEGER PRIMARY KEY,
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    tr TEXT NOT NULL DEFAULT '',
    swatch TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS verbs (
    id INTEGER PRIMARY KEY,
    ma TEXT NOT NULL,
    da TEXT NOT NULL,
    n TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    tr TEXT NOT NULL DEFAULT '',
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
    tr TEXT NOT NULL DEFAULT '',
    picture TEXT
);
CREATE TABLE IF NOT EXISTS b1_themes (
    id INTEGER PRIMARY KEY,
    theme TEXT NOT NULL,
    ru TEXT NOT NULL,
    tr TEXT NOT NULL DEFAULT '',
    translation TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS b1_words (
    id SERIAL PRIMARY KEY,
    theme_id INTEGER NOT NULL REFERENCES b1_themes (id),
    word TEXT NOT NULL,
    translation TEXT NOT NULL,
    ru TEXT NOT NULL,
    tr TEXT NOT NULL DEFAULT ''
);
ALTER TABLE exercises ADD COLUMN IF NOT EXISTS tr TEXT NOT NULL DEFAULT '';
ALTER TABLE colors ADD COLUMN IF NOT EXISTS tr TEXT NOT NULL DEFAULT '';
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS tr TEXT NOT NULL DEFAULT '';
ALTER TABLE gradation ADD COLUMN IF NOT EXISTS tr TEXT NOT NULL DEFAULT '';
ALTER TABLE b1_themes ADD COLUMN IF NOT EXISTS tr TEXT NOT NULL DEFAULT '';
ALTER TABLE b1_words ADD COLUMN IF NOT EXISTS tr TEXT NOT NULL DEFAULT '';
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS ma_color TEXT;
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS da_color TEXT;
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS n_color TEXT;
ALTER TABLE verbs ADD COLUMN IF NOT EXISTS level TEXT NOT NULL DEFAULT ''";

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
        columns: &["word", "translation", "ru", "tr", "difficulty"],
        nullable: &[],
    },
    Table {
        name: "colors",
        key: "id",
        columns: &["word", "translation", "ru", "tr", "swatch"],
        nullable: &[],
    },
    Table {
        name: "verbs",
        key: "id",
        columns: &[
            "ma",
            "da",
            "n",
            "translation",
            "ru",
            "tr",
            "highlight",
            "picture",
            "ma_color",
            "da_color",
            "n_color",
            "level",
        ],
        nullable: &["picture", "ma_color", "da_color", "n_color"],
    },
    Table {
        name: "gradation",
        key: "id",
        columns: &["grp", "sg", "pl", "translation", "ru", "tr", "picture"],
        nullable: &["picture"],
    },
    Table {
        name: "b1_themes",
        key: "id",
        columns: &["theme", "ru", "tr", "translation"],
        nullable: &[],
    },
    Table {
        name: "b1_words",
        key: "id",
        columns: &["theme_id", "word", "translation", "ru", "tr"],
        nullable: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_is_editable_and_required_when_supplied_for_every_dictionary_table() {
        for table in TABLES {
            assert!(
                table.columns.contains(&"tr"),
                "нет турецкого поля в {}",
                table.name
            );
            assert!(
                !table.nullable.contains(&"tr"),
                "турецкое поле не принимает NULL"
            );
        }
    }

    // Allow-list MCP-сервера должен описывать ровно то, что создаёт CREATE_DICTIONARY.
    #[test]
    fn editable_tables_and_columns_exist_in_schema() {
        for table in TABLES {
            assert!(
                CREATE_DICTIONARY.contains(&format!("CREATE TABLE IF NOT EXISTS {} (", table.name)),
                "таблицы {} нет в схеме",
                table.name
            );
            for column in table
                .columns
                .iter()
                .copied()
                .chain(std::iter::once(table.key))
            {
                let defined = CREATE_DICTIONARY.contains(&format!("    {column} "))
                    || CREATE_DICTIONARY.contains(&format!("EXISTS {column} "));
                assert!(defined, "колонки {}.{column} нет в схеме", table.name);
            }
        }
    }

    #[test]
    fn nullable_columns_are_subsets_of_editable_columns() {
        for table in TABLES {
            for col in table.nullable {
                assert!(
                    table.columns.contains(col),
                    "nullable колонка {}.{col} отсутствует в columns",
                    table.name
                );
            }
        }
    }
}
