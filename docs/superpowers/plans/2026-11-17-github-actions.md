# GitHub Actions Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Запускать все существующие тесты frontend, backend и генераторов на GitHub.

**Architecture:** Один workflow с тремя параллельными заданиями. PostgreSQL запускается только для backend; frontend и генераторы используют свои зависимости и временные папки сборки.

**Tech Stack:** GitHub Actions, Mise, npm/Vitest, Cargo, PostgreSQL 16, Python 3.12, estnltk 1.7.5, tsx 4.23.15, ImageMagick 7.

---

### Task 1: Добавить workflow

**Files:** Create `.github/workflows/ci.yml`, `tools/requirements.txt`.

- [ ] Проверить отсутствие workflow: `find .github -maxdepth 3 -type f`.
- [ ] Добавить события `push`, `pull_request`, `workflow_dispatch`, права `contents: read`, concurrency по ветке/PR и timeout каждого задания.
- [ ] Frontend: `npm ci`, `npm run check`, `npm run test:unit`, `npm run test:coverage`, `mise run frontend:build`; сохранить `frontend/coverage/` и staging-сборку как отдельные артефакты.
- [ ] Backend: PostgreSQL service с базой `_test`; явная проверка test URL; `EESTI_DATABASE_URL="$EESTI_TEST_DATABASE_URL" cargo run --locked --manifest-path backend/Cargo.toml --package eesti-trainer-backend -- seed`; затем `cargo test --locked --manifest-path backend/Cargo.toml --workspace` и `cargo build --release --locked --manifest-path backend/Cargo.toml --workspace`.
- [ ] Генераторы: установить `estnltk==1.7.5` и официальный ImageMagick 7 с проверкой checksum; выполнить `python -m unittest discover -s tools -p 'test_*.py' -v`, `npx --yes tsx@4.23.15 --test tools/test_gen_verb_pictures.ts`, `node --test tools/test_build_word_pictures.mjs`, `node tools/build_word_pictures.mjs "$RUNNER_TEMP/word-pictures"`.
- [ ] Запустить `actionlint .github/workflows/ci.yml` и исправить найденные ошибки. Отдельные тесты, повторяющие текст YAML, не добавлять: проверяется настоящий workflow и его команды.

### Task 2: Обновить документацию

**Files:** Modify `README.md`, `AGENTS.md`, `tools/data/README.md`.

- [ ] Добавить badge CI и ссылку на Actions в README.
- [ ] Описать три задания, реальную область coverage, ручной запуск и артефакты.
- [ ] Добавить расположение workflow и проверку `actionlint` в AGENTS.md.
- [ ] Проверить `git diff --check`.

### Task 3: Проверить и включить CI

**Files:** Review `.github/workflows/ci.yml`, `README.md`, `AGENTS.md`.

- [ ] Параллельно выполнить локальные frontend-, backend- и generator-проверки; зафиксировать недоступные компоненты toolchain, если они есть.
- [ ] Провести независимую проверку соответствия требованиям и затем проверку качества workflow.
- [ ] Создать коммит, включить его в `main` и отправить обычным push.
- [ ] Открыть запуск Actions для нового commit SHA и проверить результат каждого задания. Исправлять ошибки CI до успешного запуска либо подтверждённого внешнего препятствия.
- [ ] Убедиться, что рабочая директория чистая, и дать пользователю ссылку на запуск.
