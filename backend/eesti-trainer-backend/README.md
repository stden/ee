# eesti-trainer-backend

API тренажёра эстонского языка на actix-web: словари (упражнения, цвета, глаголы, чередование, словарь B1)
и прогресс ученика в PostgreSQL (`word_progress`, `answers`).

## Переменные окружения

- `EESTI_DATABASE_URL` — адрес PostgreSQL (в бою берётся из `/etc/eesti-trainer.env` через `EnvironmentFile`).
- `EESTI_BIND` — адрес и порт, по умолчанию `127.0.0.1:8000`.

## Словарь в базе

`cargo run -- seed` копирует весь словарь (упражнения, цвета, глаголы, чередование, словарь B1) в таблицы
`exercises`, `colors`, `verbs`, `gradation`, `b1_themes`, `b1_words` и завершается, сервер не запускается.
Таблицы словаря очищаются и заполняются заново в одной транзакции; таблицы прогресса не меняются.
API пока отдаёт словарь из констант и `data/b1_vocabulary.json`, а не из базы.

```sh
set -a; . /etc/eesti-trainer.env; set +a
cargo run --manifest-path backend/eesti-trainer-backend/Cargo.toml -- seed
```

## BDD-тесты

Сценарии на Gherkin лежат в `tests/features/*.feature` (на русском), шаги — в `tests/bdd.rs` (крейт `cucumber`).
Тест сам запускает бэкенд на порту 18008 и очищает тестовую базу перед прогоном.

```sh
set -a; . /etc/eesti-trainer.env; set +a   # даёт EESTI_DATABASE_URL, тест подставит базу eesti_trainer_test
cargo test --test bdd
```

Явно задать тестовую базу можно через `EESTI_TEST_DATABASE_URL`; её имя обязано оканчиваться на `_test`,
иначе тест откажется запускаться. Без адреса базы тесты пропускаются.
