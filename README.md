# Eesti keele treener

[![CI](https://github.com/stden/ee/actions/workflows/ci.yml/badge.svg)](https://github.com/stden/ee/actions/workflows/ci.yml)

Тренажёр эстонского языка: карточки слов, таблицы глаголов MA / DA / N, тренировка
инфинитивов, чередование ступеней, словарь B1, чтение диалогов вслух и прогресс ученика
на сервере. Интерфейс на эстонском, пояснения на русском и английском.

Сайт: https://ee.hara.center/

В печатном словаре есть карты понятий по 15 темам B1, задания на запоминание и алфавитный указатель с переводами на английский, русский и турецкий. Нажатие на карточку в схеме открывает соответствующую статью. Чтобы получить `eesti-sonastik.pdf` в корне проекта, запустите `./build-books.sh eesti-sonastik` с версией Node.js из `mise.toml` и установленным Typst.

## Учебник эстонской грамматики

Учебник начинается прямо здесь. Главы — отдельные Markdown-файлы в папке [`grammar/`](grammar/).

**Что нужно знать заранее.** Эстонский — финно-угорский язык. Он пишется латиницей с буквами õ, ä, ö, ü, š, ž. Ударение падает на первый слог. Рода у существительных нет, зато много падежей: окончание показывает, на какой вопрос отвечает слово — где? куда? откуда?

**Как читать.** Каждая глава даёт правило, таблицу и примеры. Эстонская фраза идёт первой, перевод — после тире. Для отработки в каждой главе есть ссылка на тренировку на сайте.

**Содержание**

1. [Падежи существительных](grammar/01-padezhi.md) — девять падежей, которые есть в тренажёре.
2. [Прилагательное в падеже](grammar/02-prilagatelnoe.md) — как прилагательное согласуется с существительным.
3. [Инфинитивы MA и DA](grammar/03-infinitivy.md) — две основы каждого глагола.
4. [Настоящее время](grammar/04-olevik.md) — окончания для ma, sa, ta, me, te, nad.
5. [Простое прошедшее время](grammar/05-lihtminevik.md) — окончания `-sin`, `-sid`, `-s` и отрицание `ei … -nud`.
6. [Отрицание и повелительное](grammar/06-eitus-ja-kaskiv.md) — `ei` и `ära` с основой повелительного.

## Структура

| Путь | Что там |
|---|---|
| `frontend/` | Интерфейс: Svelte 5 + TypeScript + Vite. Тренажёры лежат в `src/lib/`, маршруты по хэшу — в `src/App.svelte`. |
| `backend/` | Cargo workspace: общий крейт `core`, API-сервер `eesti-trainer-backend` (actix-web + PostgreSQL) и MCP-сервер `eesti-trainer-mcp`. |
| `content/dialogues/` | Исходные тексты диалогов, из которых берутся слова. |
| `grammar/` | Учебник эстонской грамматики: одна глава в одном Markdown-файле. Начало учебника — в этом README. |
| `tools/` | Генераторы данных для тренажёров: `gen_b1_verbs.py` разворачивает 814 глаголов EKI A1–B1 (`eki_a1_b1_verbs.tsv`, `eki_verb_translations.json`), `gen_lihtminevik.py` строит формы простого прошедшего времени по `lihtminevik_verbs.txt` (нужен `estnltk`), `gen_verb_reference.py` собирает `/verb/`. |
| `docs/superpowers/plans/` | Планы прошлых изменений: как была сделана та или иная функция. |
| `AGENTS.md` | Инструкция для ИИ-агентов, которые работают в репозитории: команды, соглашения, правила выкладки. |
| `estonian-trainer.typ` | Презентация для распечатки: исходник в Typst. PDF собирается из него (`typst compile estonian-trainer.typ estonian-trainer.pdf`) и в репозитории не хранится. |

## Разделы сайта

Разделы открываются по хэшу в адресе, например `https://ee.hara.center/#ma-da`:

- `#kaardid` — карточки: картинка → эстонское слово, печатью или голосом;
- `#sonastik` — словарь из рабочей базы, просмотр по страницам и скачивание свежего PDF, собранного сервером через Typst. Там же доступны книга «Minu sõnad» и анкета «Küsitlus»;
- `#verbid` — таблица всех 814 глаголов A1–B1 (+ legacy `võtama`) MA / DA / N с цветами форм, уровнями `A1/A2/B1`, фильтрацией, поиском и тренировкой;
- `#ma-da` — схема MA и DA, вопросы с картинками, поиск формы по введённому слову (с поиском, фильтром уровней и пагинацией);
- `#meeldib` — фразы «Mulle meeldib / ei meeldi»;
- `#lihtminevik` — простое прошедшее время: таблица по лицам (ma, sa, ta, me, te, nad) и отрицание «ei …» для всех 814 глаголов из `tools/lihtminevik_verbs.txt` с поиском и фильтром уровней;
- `#kodutoo` (также `/kodutoo/`) — отдельная страница домашнего задания по уроку: новые слова (узоры одежды `triibuline`, `täpiline`, `lilleline`, `ruuduline`, `ühetooniline`, `kirju`), повторение лексики «Riided» со ссылкой на Keeleklikk и 58 предложений на *lihtminevik*;
- `#ajavormid`, `#minevik`, `#astmevaheldus` — формы всех 814 глаголов, прошедшее время по уровням, чередование ступеней;
- `/verb/` — статический справочник всех 814 глаголов A1–B1 с переводами EN/RU/TR, формами, поиском и фильтром уровней;
- `#kirjutamine`, `#varvid`, `#arvud`, `#koik`, `#fraasid` — письмо слов, цвета, числа, все слова и фразы;
- `#varvid` — также скачивание одностраничной шпаргалки «Värvid ja mustrid». После изменения источника пересоберите файл командой `typst compile --root . books/varvid-ja-mustrid.typ frontend/public/downloads/varvid-ja-mustrid.pdf`.
- `#b1` — словарь B1 по темам;
- `#lugemine` — чтение диалога вслух или письменно;
- `#promptid` — промпты для ChatGPT: страница собирает текст упражнения из выбранного материала, его копируют в чат; сам сайт в ChatGPT не обращается;
- `#edusammud` — прогресс: что выучено и где ошибки.

Слово считается выученным после трёх верных ответов подряд; ошибка сбрасывает серию.

В словарях и упражнениях рядом со словами показаны маленькие цветные рисунки.
Акварельный набор — `frontend/public/word-pictures/*.webp`, соответствия значениям —
`frontend/src/lib/wordIllustrations.ts` и `b1Illustrations.ts`. При добавлении слова
подберите сценку по смыслу; формы одного глагола используют общий рисунок.
Перевод помогает различать омонимы, например `kurk` — огурец или горло.
Исходные листы и полные промпты — `tools/data/watercolor_artwork.json`;
`node tools/build_word_pictures.mjs` подготавливает все 164 рисунка. Большие
карточки сохраняют исходный `wordcards-atlas.png`, который служит образцом стиля.

На телефоне раздел выбирается в компактном меню над упражнением. Таблицы глаголов,
времён и чередования показываются вертикальными карточками. Кнопки и поля увеличены
для нажатия пальцем; справки и настройки источников можно раскрыть при необходимости.

## Сборка

Версии Node.js 26 и Rust 1.100.0 закреплены в `mise.toml`; перед первым запуском
установите их через `mise install` и установите зависимости в `frontend/`.
Из корня репозитория:

```sh
mise run build
```

Mise собирает фронтенд и release-бинарники Rust параллельно. Результаты сохраняются
в постоянной папке сборки:

| Результат | Путь по умолчанию |
|---|---|
| Фронтенд | `$HOME/.cache/eesti-trainer/build/frontend/` |
| API-сервер | `$HOME/.cache/eesti-trainer/build/cargo/release/eesti-trainer-backend` |
| MCP-сервер | `$HOME/.cache/eesti-trainer/build/cargo/release/eesti-trainer-mcp` |

Cargo повторно использует зависимости и промежуточные файлы из этой папки;
сохраняйте её между запусками и используйте те же версии инструментов через Mise.
Корень сборки можно изменить: `EESTI_BUILD_DIR=/tmp/eesti-build mise run build`.
Папка вывода фронтенда должна находиться вне его исходников и не содержать их;
проверка защищает и текущую рабочую копию, и основной checkout при работе в worktree.
Оптимизация Rust `--release` и минификация Vite сохраняются. Команда готовит
сборку для проверки, публикация выполняется отдельно.

## Автоматические проверки в GitHub

[GitHub Actions](https://github.com/stden/ee/actions/workflows/ci.yml) запускает
все существующие наборы тестов при каждом push и pull request. Проверку можно
запустить вручную: **Actions → CI → Run workflow**.

| Задание | Проверки |
|---|---|
| Frontend | Типы Svelte/TypeScript, Node-тесты, все Vitest- и BDD-тесты (`tests/features/`), покрытие и production-сборка. |
| Backend | Все тесты Rust workspace, документация, API и MCP BDD-тесты с отдельной PostgreSQL и release-сборка API/MCP. |
| Generators | Python/estnltk, TypeScript-соответствия рисунков, нарезка атласов и сборка всех иллюстраций. |

Существующий порог покрытия frontend — 100% строк, веток, функций и выражений
для файлов, перечисленных в `frontend/vitest.config.ts`. Он не означает
100% покрытия всего приложения. Отчёт `frontend-coverage` и готовая сборка
`frontend-build` доступны в разделе **Artifacts** конкретного запуска 14 дней.

Версии Node и Rust берутся из `mise.toml`; зависимости frontend — из lockfile,
Python — из `tools/requirements.txt`. Тесты базы выполняются на временной базе
`eesti_trainer_test`, созданной внутри GitHub Actions. Перед тестами словарь
заполняется явно: отсутствие соединения останавливает задание, а не скрывает
пропущенные проверки. Workflow не требует секретов рабочего сервера и не
публикует сборку на сайт.

## Запуск для разработки

Нужны Node.js 26, Rust 1.100.0 (cargo) и PostgreSQL.

### Фронтенд

```sh
cd frontend
npm install
npm run dev        # режим разработки; /api в нём не проксируется, см. ниже
mise run frontend:build # сборка в постоянную папку сборки, см. выше
npm run check      # проверка типов, должна выводить 0 ошибок
npm test           # тесты: Node-тесты, Vitest и Gherkin BDD (frontend/tests/features/)
```

### Бэкенд

Адрес базы задаётся переменной `EESTI_DATABASE_URL`. Сервер слушает `EESTI_BIND`
(по умолчанию `127.0.0.1:8000`).

```sh
# из корня репозитория
cargo test --locked --offline --manifest-path backend/Cargo.toml --workspace --lib --bins --tests
EESTI_DATABASE_URL=postgres://... cargo run --manifest-path backend/eesti-trainer-backend/Cargo.toml
```

Тесты с базой запускаются только если задана `EESTI_TEST_DATABASE_URL`, а имя базы оканчивается на `_test`.
Без неё они пропускаются. Схема таблиц создаётся при запуске сервера.

Команда `seed` заполняет таблицы словаря из констант в коде:

```sh
cargo run --manifest-path backend/eesti-trainer-backend/Cargo.toml -- seed
```

Она перезаписывает словарь в базе целиком, включая правки, сделанные через MCP. Не запускайте её на базе,
где есть правки, которые нужно сохранить.

### Локальный запуск с фронтендом

`npm run dev` не проксирует `/api`. Чтобы страницы с данными работали локально, поднимите бэкенд и
добавьте в `vite.config.ts` прокси `/api` на `127.0.0.1:8000` (с удалением префикса `/api`).

## MCP-сервер

`eesti-trainer-mcp` поддерживает два режима:
- **stdio** (по умолчанию) — локальный запуск для Claude по `run.sh`;
- **Streamable HTTP + OAuth 2.1** (`--http` или задан `EESTI_MCP_BIND`) — удалённый сервер для ChatGPT и внешних MCP-клиентов (`https://ee.hara.center/mcp`).

Сервер читает API через `EESTI_API_URL` (по умолчанию `http://127.0.0.1:8000`) и работает с PostgreSQL через `EESTI_DATABASE_URL` (словарь и таблицы OAuth `mcp_oauth_clients`, `mcp_oauth_codes`, `mcp_oauth_tokens`). Скрипт `backend/eesti-trainer-mcp/run.sh` берёт адрес базы из `/etc/eesti-trainer.env`, поэтому пароль не попадает в конфиг Claude.

В HTTP-режиме используются переменные `EESTI_MCP_BIND` (по умолчанию `127.0.0.1:8001`), `EESTI_MCP_PUBLIC_URL` (по умолчанию `https://ee.hara.center`) и секрет `EESTI_MCP_TOKEN` (минимум 32 символа, хранится в `/etc/eesti-trainer-mcp.env`). Поддерживаются динамическая регистрация клиентов (RFC 7591), PKCE S256 на `/authorize`, `/token`, `/revoke`, метаданные `/.well-known/oauth-authorization-server` и `/.well-known/oauth-protected-resource/mcp`, а также прямой заголовок `Authorization: Bearer`.

## Выкладка

- Веб-сервер Caddy отдаёт `frontend/dist` как сайт. На сервере HELS репозиторий лежит в `/srv/ee`, значит Caddy отдаёт `/srv/ee/frontend/dist`; проверенную сборку из папки сборки публикуют туда отдельно.
- Caddy проксирует `/api/*` на бэкенд `127.0.0.1:8000` и убирает префикс `/api`, а `/mcp`, `/.well-known/oauth-*`, `/register`, `/authorize`, `/token` и `/revoke` — на `eesti-trainer-mcp` (`127.0.0.1:8001`).
- Для обновления скачиваемых учебных материалов выполните `typst compile --root . books/minu-sonad.typ frontend/public/downloads/minu-sonad.pdf` и `typst compile --root . books/kusitlus-print.typ frontend/public/downloads/kusitlus.pdf`. Для сборки шпаргалки «Värvid ja mustrid» нужен установленный шрифт Verdana.
- Бэкенд работает как systemd-сервис `eesti-trainer-backend`, а удалённый MCP — как `eesti-trainer-mcp` (`WorkingDirectory=/srv/ee/backend/eesti-trainer-mcp`, флаг `--http`). Переменные окружения берутся из
  `/etc/eesti-trainer.env` и `/etc/eesti-trainer-mcp.env`; их содержимое не должно попадать в репозиторий и логи.
- Перед публикацией сборку проверяют во временной папке, а живой `dist` перезаписывают целиком.

## Документация

- Общие правила для разработки и проверки — в `AGENTS.md`.
- README бэкенда (`backend/eesti-trainer-backend/README.md`) описывает переменные окружения, словарь в базе и тесты BDD (API и MCP в `backend/eesti-trainer-mcp/tests/features/`).
