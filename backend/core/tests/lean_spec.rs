use eesti_trainer_core::{schema, CefrLevel, FormColor, HIGHLIGHTS, LEARNED_STREAK};
use std::fs;
use std::path::PathBuf;

fn lean_file(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../lean/EestiSpec")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|err| {
        panic!("не удалось прочитать {}: {err}", path.display());
    })
}

#[test]
fn lean_core_constants_and_enums_match() {
    let core = lean_file("Core.lean");
    let expected_streak = format!("def LEARNED_STREAK : Nat := {LEARNED_STREAK}");
    assert!(
        core.contains(&expected_streak),
        "в Core.lean отсутствует строка `{expected_streak}`"
    );

    for level in CefrLevel::ALL {
        let token = format!("=> \"{}\"", level.as_str());
        assert!(
            core.contains(&token),
            "уровень CEFR `{}` не найден в Core.lean",
            level.as_str()
        );
    }

    for color in FormColor::ALL {
        let token = format!("=> \"{}\"", color.as_str());
        assert!(
            core.contains(&token),
            "цвет `{}` не найден в Core.lean",
            color.as_str()
        );
    }

    for highlight in HIGHLIGHTS {
        let token = format!("=> \"{highlight}\"");
        assert!(
            core.contains(&token),
            "значение highlight `{highlight}` не найдено в Core.lean"
        );
    }
}

fn parse_arm_columns(section: &str, arm_prefix: &str) -> Vec<String> {
    let mut lines = section.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(arm_prefix) {
            if let Some(after_arrow) = rest.trim_start().strip_prefix("=>") {
                let mut collected = after_arrow.to_string();
                while !collected.contains(']') {
                    let Some(next_line) = lines.next() else {
                        break;
                    };
                    collected.push(' ');
                    collected.push_str(next_line.trim());
                }
                let start = collected
                    .find('[')
                    .unwrap_or_else(|| panic!("нет `[` в ветке {arm_prefix}: {collected}"));
                let end = collected[start..]
                    .find(']')
                    .map(|idx| start + idx)
                    .unwrap_or_else(|| panic!("нет `]` в ветке {arm_prefix}: {collected}"));
                let inner = collected[start + 1..end].trim();
                if inner.is_empty() {
                    return Vec::new();
                }
                return inner
                    .split(',')
                    .map(|item| item.trim().trim_matches('"').to_string())
                    .collect();
            }
        }
    }
    panic!("ветка `{arm_prefix} =>` не найдена в секции");
}

#[test]
fn lean_dictionary_schema_matches_tables() {
    let dict = lean_file("Dictionary.lean");
    assert_eq!(schema::TABLES.len(), 6);

    let name_section = dict
        .split("def DictTable.name")
        .nth(1)
        .and_then(|s| s.split("def editableColumns").next())
        .expect("раздел DictTable.name не найден в Dictionary.lean");
    let editable_section = dict
        .split("def editableColumns")
        .nth(1)
        .and_then(|s| s.split("def nullableColumns").next())
        .expect("раздел editableColumns не найден в Dictionary.lean");
    let nullable_section = dict
        .split("def nullableColumns")
        .nth(1)
        .and_then(|s| s.split("inductive SqlType").next())
        .expect("раздел nullableColumns не найден в Dictionary.lean");

    let has_name_arm = |table: &str| {
        name_section.lines().any(|line| {
            let trimmed = line.trim_start();
            trimmed
                .strip_prefix(&format!("| .{table}"))
                .and_then(|rest| rest.trim_start().strip_prefix("=>"))
                .is_some_and(|rhs| rhs.trim() == format!("\"{table}\""))
        })
    };

    for table in schema::TABLES {
        assert!(
            has_name_arm(table.name),
            "таблица `{}` отсутствует или неверна в DictTable.name в Dictionary.lean",
            table.name
        );

        let expected_editable: Vec<String> = table.columns.iter().map(|c| (*c).to_string()).collect();
        let actual_editable = parse_arm_columns(editable_section, &format!("| .{}", table.name));
        assert_eq!(
            actual_editable, expected_editable,
            "колонки editableColumns для `{}` расходятся с schema.rs",
            table.name
        );

        let expected_nullable: Vec<String> =
            table.nullable.iter().map(|c| (*c).to_string()).collect();
        let actual_nullable = match table.name {
            "verbs" | "gradation" => {
                parse_arm_columns(nullable_section, &format!("| .{}", table.name))
            }
            _ => {
                assert!(
                    !nullable_section.contains(&format!("| .{}", table.name)),
                    "таблица `{}` не должна иметь отдельной nullable-ветки",
                    table.name
                );
                parse_arm_columns(nullable_section, "| _")
            }
        };
        assert_eq!(
            actual_nullable, expected_nullable,
            "колонки nullableColumns для `{}` расходятся с schema.rs",
            table.name
        );
    }
}
