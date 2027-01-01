# AGENTS.md

Guidance for AI coding agents working in this repository. Update it when commands, layout or deployment change.

## What this is

ee.hara.center is an Estonian-language trainer: word cards, exercises, verb, gradation, colour and number trainers, a B1 vocabulary list, and per-word progress stored on the server. Estonian is the learning target. UI labels are in Estonian; dictionary entries display Estonian, English, Russian and Turkish in that order. Grammar explanations remain in Russian and English.

## Layout

| Path | What it is |
|---|---|
| `frontend/` | Svelte 5 + TypeScript + Vite single-page app. `src/App.svelte` is the shell and hash router (`#kaardid`, `#verbid`, ...). Trainers live in `src/lib/`. |
| `frontend/src/lib/SectionNavigation.svelte` | Shared list of sections: links on desktop, native section picker on phones and other touch devices. |
| `frontend/public/verb/` | Standalone verb reference at `/verb/`; its HTML/CSS are separate from the Svelte app. |
| `backend/` | Cargo workspace (`backend/Cargo.toml`, one `Cargo.lock`) with three members: `core/` (shared colors, highlight values, dictionary schema and allow-list, answer normalization), `eesti-trainer-backend/` (Rust actix-web API on PostgreSQL; dictionaries are Rust constants in `src/main.rs` plus `data/b1_verbs.json` for EKI A1–B1 verbs, and `data/b1_vocabulary.json` for the B1 noun/topic list) and `eesti-trainer-mcp/` (MCP server). |
| `backend/eesti-trainer-mcp/` | Rust MCP server (stdio by default, or Streamable HTTP + OAuth 2.1 with `--http` / `EESTI_MCP_BIND`) with trainer and dictionary tools. Reads and checks through `EESTI_API_URL`, default `http://127.0.0.1:8000`; edits the dictionary and stores OAuth state (`mcp_oauth_*` tables) in PostgreSQL via `EESTI_DATABASE_URL`. `run.sh` loads that address from the configured env file (`EESTI_ENV_FILE`, default `.env`). |
| `content/dialogues/` | Source texts for vocabulary. A backend test checks that every Estonian word in the dialogue exists in `EXERCISES`. |
| `docs/superpowers/plans/` | Dated implementation plans for past features. They describe how a feature was built, not current behaviour. |
| `grammar/` | Textbook of Estonian grammar: one chapter per Markdown file. The entry point is the README. |
| `lean/` | Formal Lean 4 / Lake 5 specification (`EestiSpec.*`): core invariants, dictionary schema and MCP `clean_value`, progress state machine, API/OAuth 2.1, modular Estonian grammar (`EestiSpec/Grammar/{Phonology,Nominals,PronounsAndNumerals,Verbs,Syntax}.lean`: 32-letter alphabet, gradation & assimilation, 14 cases, short illative, `de/te` & `i`-plural, partitive plural, adjective comparison, pronouns, numerals 0–1000 & agreement, 4 moods, impersonal voice, 5 supine cases, phrasal verbs, MA/DA rection, `sihitis`, questions & negative concord), frontend/SEO/ops, and the proven `Traceability` matrix checked by `eesti-spec-check`. |
| `tools/` | Data generators. `gen_b1_verbs.py` generates all 814 EKI A1–B1 verb datasets (`b1_verbs.json`, `verbForms.ts`, `lihtminevik_verbs.txt`, `turkish_translations.json`), `gen_lihtminevik.py` builds `frontend/src/lib/lihtminevikForms.ts`, and `gen_verb_reference.py` builds `frontend/public/verb/index.html`. Needs `estnltk` (see scripts). |
| `.github/workflows/ci.yml` | GitHub Actions: frontend type checks, Node/Vitest tests and coverage/build; Rust workspace tests, BDD on a temporary PostgreSQL service and release build; all generator tests and artwork build. Runs on push, pull request and manually. |

## API contract

- The frontend calls relative `/api/...` paths. In production Caddy serves the static build and proxies `/api/*` to the backend on `127.0.0.1:8000`. Backend routes have no `/api` prefix, so the proxy strips it. Comments in `App.svelte`, `WordTrainer.svelte` and `VerbTable.svelte` describe the same setup.
- `frontend/vite.config.ts` has no `/api` proxy. `npm run dev` on its own cannot reach the backend. Run the backend locally and add a proxy, or work only on sections that need no API.
- Backend endpoints: `GET /health`, `/exercises`, `/colors`, `/verbs`, `/gradation`, `/vocabulary`, `/progress`, `/answers`; `POST /progress`.
- Progress is stored only in PostgreSQL (`word_progress`, `answers`). `init_schema` creates missing tables and adds missing dictionary columns at startup. Turkish uses `tr TEXT NOT NULL DEFAULT ''` on all six dictionary tables, and `verbs` additionally carries `level TEXT NOT NULL DEFAULT ''` (`"" | "A1" | "A2" | "B1"`), preserving older inserts. Change the schema deliberately and say so in your summary.
- The dictionary is served from PostgreSQL tables (`exercises`, `colors`, `verbs`, `gradation`, `b1_themes`, `b1_words`). Rust constants are only the seed source: `eesti-trainer-backend seed` overwrites the tables with them, including any edits made through the MCP dictionary tools, so do not run it on a database that has edits you want to keep.
- API dictionary entities expose Turkish as `tr`. Seed translations come from `backend/eesti-trainer-backend/data/turkish_translations.json`, matched by the existing Estonian, English and Russian fields so repeated words retain their contextual meanings. Apply live translation changes additively, without reseeding or changing identifiers and progress. Older MCP add payloads may omit `tr`; new entries should supply it.
- Verb highlight colors are stored per form in `verbs.ma_color`, `da_color`, `n_color` (`green`, `yellow`, `cyan`, `magenta`, or null). The shared enum `FormColor` (crate `backend/core`) and the frontend type `VerbColor` mirror these names; the CSS classes `form-*` live in `frontend/src/lib/formColors.css`.
- Word cards (`#kaardid`) use local data from `frontend/src/lib/wordCards.ts` and need no API.

## Commands

All 8 books and handouts build offline with `./build-books.sh` (runs `node tools/build_word_pictures.mjs`, prepares dictionary/workbook JSON and grammar `.typ` chapters, and compiles `eesti-sonastik.pdf`, `minu-sonad.pdf`, `minu-grammatika-1.pdf`, `minu-tekstid.pdf`, `kusitlus.pdf`, `varvid-ja-mustrid.pdf`, `omadussonad-ja-varvid.pdf`, and `estonian-trainer.pdf` into the repository root, or a staging dir via `--out-dir` / `mise run books:build`). Rebuild only the 256×256 WebP scenes with `mise run pictures:build`. The dictionary B1 map groups and recall prompts live in `tools/data/dictionary_mnemonics.json`.

Build the application from the repository root with `mise run build`. It uses the pinned Node/Rust toolchains and runs `frontend:build` and `backend:release` in parallel. Both stage outputs under `$HOME/.cache/eesti-trainer/build/` (override with `EESTI_BUILD_DIR`); Cargo's `cargo/` target cache must survive between builds. The frontend task rejects output paths that overlap the current or primary checkout's frontend source. These tasks build artifacts for review and do not publish them.

Frontend (run inside `frontend/`):

- `npm install`: only when `node_modules` is missing or `package-lock.json` changed.
- `npm run dev`, `npm run build`, `npm run preview`.
- Prefer `mise run frontend:build` for the cached, guarded staging build. A direct `npm run build` uses `frontend/dist`, so always pass an external `--outDir` when working in the live checkout. The `seo-pages` plugin in `vite.config.ts` runs `scripts/generate-seo-pages.mjs` on the real `outDir` (SEO guides, sitemap, robots.txt, llms.txt, IndexNow key); the BDD test `seo_guides.feature` runs a real `vite build --outDir <tmp>` into a temporary directory (so it also fails if the plugin is removed) and needs no prior build.
- `npm run check`: svelte-check plus `tsc` for the Node config. It must report 0 errors.
- `node --test tests/wordCards.test.mjs tests/estonianSpeech.test.mjs`: list the files. `node --test tests/` fails on Node 24 because it treats the directory as a file.
- `npm test`: all existing Node test files plus Vitest helper/component tests (including Russian Gherkin BDD scenarios in `frontend/tests/features/*.feature` run via `frontend/tests/bdd.test.ts`). `npm run test:unit` and `npm run test:components` run them separately.
- `npm run test:coverage`: V8 coverage with 100% thresholds across all frontend files (`src/**/*.{ts,js,svelte}`) listed in `frontend/vitest.config.ts`. Reports are gitignored under `frontend/coverage/`. See `frontend/tests/README.md` for source-aware filtering of Svelte-generated branches, raw coverage diagnostics and expected-failure regressions.

Data generators (from the repository root):

- `python3 tools/gen_lihtminevik.py`: rebuilds the lihtminevik forms (simple past, six persons, negative) for the verbs in `tools/lihtminevik_verbs.txt`. Needs `estnltk==1.7.5`; the browser cannot run vabamorf, so the forms are generated ahead of time and committed. Regenerate after editing the verb list.
- The standalone `/verb/` reference is generated by `tools/gen_verb_reference.py` from the official 814-verb EKI list (`tools/data/eki_a1_b1_verbs.tsv`), `tools/data/eki_verb_translations.json`, and `tools/verb_reference.html`, while `tools/gen_b1_verbs.py` keeps `/api/verbs`, `#ajavormid`, `#minevik`, and `#lihtminevik` synchronized on the same 814 A1–B1 verb set. `tools/gen_verb_pictures.ts` preserves the semantic scene mappings. All shared educational illustrations use `frontend/public/word-pictures/*.webp`; `node tools/build_word_pictures.mjs` prepares them from the watercolor source sheets and `tools/data/watercolor_artwork.json` (full image-generation prompts included). The original large word-card atlas stays unchanged. See `tools/data/README.md` for dependencies, attribution, regeneration and tests; edit the template and data rather than generated HTML.

Backend (from the repository root):

- `mise run backend:release`: optimized workspace binaries in the persistent staging cache. Use the same pinned compiler for repeat builds; changing toolchains invalidates Cargo artifacts. The task bypasses this host's unreliable sccache wrapper only for its Cargo invocation.
- `cargo test --locked --offline --manifest-path backend/Cargo.toml --workspace --lib --bins --tests`: unit tests of all workspace members. Doc tests are excluded: the toolchain here has no `rustdoc`. Database tests run only with `EESTI_TEST_DATABASE_URL` set and skip otherwise.
- Line coverage of the Rust workspace: `cargo llvm-cov --locked --offline --manifest-path backend/Cargo.toml --workspace --lib --bins --tests --summary-only`, with `EESTI_TEST_DATABASE_URL` set so the database tests run.
- BDD tests (`cargo test --workspace` runs both `eesti-trainer-backend` `tests/features/{dictionary,verbs,progress}.feature` and `eesti-trainer-mcp` `tests/features/{mcp_oauth,mcp_tools}.feature`): they need `EESTI_DATABASE_URL` (or `EESTI_TEST_DATABASE_URL`). The database name must end in `_test` (`eesti_trainer_test` by default, or set `EESTI_TEST_DATABASE_URL`), clears ephemeral test state before running, and serializes across workspace crates with a PostgreSQL advisory lock. Without a URL the tests skip.
- Run the API locally: `EESTI_DATABASE_URL=... EESTI_BIND=127.0.0.1:8000 cargo run --manifest-path backend/eesti-trainer-backend/Cargo.toml`. `EESTI_BIND` defaults to `127.0.0.1:8000`.

Lean specification (from the repository root):

- `mise run lean:check`: compiles `lean/` (`EestiSpec` and `eesti-spec-check`) with the pinned toolchain in `lean/lean-toolchain`, prints specification metrics (`--metrics` / `--metrics-json` supported), and verifies zero `sorry`/`axiom`/`native_decide` invariants.
- `node --test tools/test_lean_traceability.mjs tools/test_lean_metrics.mjs` (or `mise run spec:test`): verifies every requirement in `lean/EestiSpec/Traceability.lean` maps to existing Lean declarations and test anchors, checks constants against Rust and TypeScript sources, and validates `EestiSpec/Metrics.lean` totals and conservation laws.
- `mise run spec:metrics` (or `node tools/lean_metrics.mjs [--json|--markdown]`): counts Lean declarations, line counts, anchor/symbol verification rates, and repository test totals.

## Conventions

- Code comments, READMEs and the Gherkin features are in Russian. Match the language of the file you edit. Gherkin files start with `# language: ru`.
- A vocabulary entry needs an Estonian word, an English `translation` (or `en` in B1 source data), a Russian `ru` and a Turkish `tr`. Turkish seed text lives in the contextual translation catalog; keep its matching English/Russian fields synchronized when editing source glosses. Words must be unique (case-insensitive) and IDs must be unique.
- Keep the spelling from the source material. When the dictionary form differs, keep the source spelling in the entry and give the dictionary form in the translation, as the dialogue notes do for `tutt-uus` / `tuttuus`.
- Add verbs to `VERBS` with their MA, DA and N forms when the source uses them.
- Frontend components are PascalCase `.svelte` files; helpers are camelCase `.ts` modules in `src/lib/`.
- UI controls are real `button`s or links with visible focus. Check layouts at mobile and desktop widths and in dark theme.
- Mobile controls have at least 44 px touch height; text inputs/selects use at least 16 px fonts to avoid browser zoom. Shared rules are in `frontend/src/app.css`. Wide dictionary tables become labelled row cards on phones; keep their table headers available to assistive technology.
- `QuizTrainer.svelte` focuses answers automatically only with a fine pointer. On touch devices, opening a section must not jump to the input or open the keyboard before the student taps it.

## Verification before reporting done

- CI change: run `actionlint .github/workflows/ci.yml` and the affected job commands; inspect the actual GitHub Actions run after pushing. CI installs Node/Rust from `mise.toml`, Python dependencies from `tools/requirements.txt` and a pinned ImageMagick 7. Never use a live database in CI; its `_test` PostgreSQL service must be seeded explicitly before tests so BDD cannot depend on test execution order.
- Frontend change: `npm run check`, `npm test`, and `npm run test:coverage`. Run `npm run build` if you touch the shell, CSS or build config.
- Backend change: the offline `cargo test` command. Run the BDD suite when you change endpoints or progress logic and a test database is available.
- UI change: check it in a browser at mobile and desktop widths and in dark theme. The plans use Playwright, which is not a project dependency.
- Report what you ran and what you could not run. For example, say so if the BDD suite was skipped for lack of a database.

## Deployment and safety

- Do not overwrite the live build. Build to a temporary directory outside the live `dist`, verify it, then publish to the Caddy webroot. See the plans in `docs/superpowers/plans/`.
- Reverse proxy setup: Caddy serves `frontend/dist`, proxies `/api/*` to `127.0.0.1:8000` (`eesti-trainer-backend`), and proxies `/mcp` plus OAuth routes (`/register`, `/authorize`, `/token`, `/revoke`, `/.well-known/oauth-*`) to `127.0.0.1:8001` (`eesti-trainer-mcp --http`).
- Supply `EESTI_DATABASE_URL`, `EESTI_MCP_BIND`, `EESTI_MCP_PUBLIC_URL`, `EESTI_API_URL`, and `EESTI_MCP_TOKEN` via environment files outside the repository. Never copy secrets into the repository, logs or replies. `.env*` files are gitignored.
- Build output (`frontend/dist/`, `target/`, `node_modules/`) is gitignored. Do not commit it.
- Commit only the files for your task. Leave untracked files you did not create alone.
