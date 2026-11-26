// Общее для сервера и MCP-сервера: цвета подсветки, значения highlight, схема словаря и нормализация ответов.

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

// Цвета подсветки форм глаголов, как на листе учителя; в таблице verbs хранятся их имена (as_str).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Green => "green",
            Self::Yellow => "yellow",
            Self::Cyan => "cyan",
            Self::Magenta => "magenta",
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
}
