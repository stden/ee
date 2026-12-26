// Общее для сервера и MCP-сервера: цвета подсветки, уровни CEFR, значения highlight, схема словаря и нормализация ответов.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

pub mod schema;

// Порог серии, с которого слово считается выученным; то же значение, что LEARNED_STREAK во фронтенде (quiz.ts).
pub const LEARNED_STREAK: i64 = 3;

// Сравнение ответа с эталоном: регистр и лишние пробелы не важны.
pub fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Уровень владения языком по шкале CEFR, используемый в каталоге глаголов и API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CefrLevel {
    A1,
    A2,
    B1,
}

impl CefrLevel {
    pub const ALL: [CefrLevel; 3] = [CefrLevel::A1, CefrLevel::A2, CefrLevel::B1];

    /// Строковое представление уровня в JSON API и базе данных.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::A1 => "A1",
            Self::A2 => "A2",
            Self::B1 => "B1",
        }
    }
}

impl fmt::Display for CefrLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Ошибка разбора строки в `CefrLevel`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseCefrLevelError(String);

impl fmt::Display for ParseCefrLevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "неизвестный уровень CEFR: {}", self.0)
    }
}

impl std::error::Error for ParseCefrLevelError {}

impl FromStr for CefrLevel {
    type Err = ParseCefrLevelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "A1" => Ok(Self::A1),
            "A2" => Ok(Self::A2),
            "B1" => Ok(Self::B1),
            _ => Err(ParseCefrLevelError(s.to_string())),
        }
    }
}

// Цвета подсветки форм глаголов, как на листе учителя; в таблице verbs хранятся их имена (as_str).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormColor {
    Green,
    Yellow,
    Cyan,
    Magenta,
}

impl FormColor {
    pub const ALL: [FormColor; 4] = [
        FormColor::Green,
        FormColor::Yellow,
        FormColor::Cyan,
        FormColor::Magenta,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Cyan => "cyan",
            Self::Magenta => "magenta",
        }
    }
}

impl fmt::Display for FormColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Ошибка разбора строки в `FormColor`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseFormColorError(String);

impl fmt::Display for ParseFormColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "неизвестный цвет формы: {}", self.0)
    }
}

impl std::error::Error for ParseFormColorError {}

impl FromStr for FormColor {
    type Err = ParseFormColorError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "green" => Ok(Self::Green),
            "yellow" => Ok(Self::Yellow),
            "cyan" => Ok(Self::Cyan),
            "magenta" => Ok(Self::Magenta),
            _ => Err(ParseFormColorError(s.to_string())),
        }
    }
}

// Значения поля highlight: "forms" — даны все три формы, "n" — выделена только форма N, "" — без выделения.
pub const FORMS: &str = "forms";
pub const N_ONLY: &str = "n";
pub const PLAIN: &str = "";
pub const HIGHLIGHTS: &[&str] = &[FORMS, N_ONLY, PLAIN];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_names_are_the_ones_the_frontend_expects() {
        let names = FormColor::ALL.map(FormColor::as_str);
        assert_eq!(names, ["green", "yellow", "cyan", "magenta"]);
    }

    #[test]
    fn form_color_parses_and_displays_exact_names() {
        for color in FormColor::ALL {
            let text = color.to_string();
            assert_eq!(text, color.as_str());
            assert_eq!(text.parse::<FormColor>(), Ok(color));
        }
        let err = "pink".parse::<FormColor>().unwrap_err();
        assert_eq!(err.clone(), err);
        assert!(format!("{err:?}").contains("pink"));
        assert!(err.to_string().contains("pink"));
        let _: &dyn std::error::Error = &err;
    }

    #[test]
    fn cefr_level_parses_displays_and_orders_exact_levels() {
        let names = CefrLevel::ALL.map(CefrLevel::as_str);
        assert_eq!(names, ["A1", "A2", "B1"]);
        for level in CefrLevel::ALL {
            let text = level.to_string();
            assert_eq!(text, level.as_str());
            assert_eq!(text.parse::<CefrLevel>(), Ok(level));
        }
        assert!(CefrLevel::A1 < CefrLevel::A2 && CefrLevel::A2 < CefrLevel::B1);
        for invalid in ["", "a1", "B2", "C1", "C2"] {
            let err = invalid.parse::<CefrLevel>().unwrap_err();
            assert_eq!(err.clone(), err);
            assert!(format!("{err:?}").contains(invalid));
            assert!(err.to_string().contains(invalid));
            let _: &dyn std::error::Error = &err;
        }
    }

    #[test]
    fn normalize_ignores_case_and_extra_spaces() {
        assert_eq!(normalize("  Lugeda   PAKSU  "), "lugeda paksu");
        assert_eq!(normalize(""), "");
    }

    #[test]
    fn form_color_is_copied_compared_and_printed() {
        let green = FormColor::Green;
        assert_eq!(green.clone(), green);
        assert_ne!(green, FormColor::Magenta);
        assert!(format!("{green:?}").contains("Green"));
    }

    #[test]
    fn learned_streak_is_three() {
        assert_eq!(LEARNED_STREAK, 3);
    }

    #[test]
    fn normalize_collapses_tabs_newlines_and_unicode_case() {
        assert_eq!(normalize("\tÕUN\n\tJA   põõsas\r\n"), "õun ja põõsas");
        assert_eq!(HIGHLIGHTS, [FORMS, N_ONLY, PLAIN]);
    }
}
