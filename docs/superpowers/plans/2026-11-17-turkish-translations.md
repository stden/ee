# Turkish Translations Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox syntax for tracking.

**Goal:** Add Turkish translations throughout the dictionary and its vocabulary trainers, keeping Estonian → English → Russian → Turkish order.

**Architecture:** Add backward-compatible `tr` columns and response fields. Author a context-aware translation catalog and use it for seed data and a guarded additive live update. Preserve existing UI design and quiz behavior.

**Tech Stack:** PostgreSQL, Rust/Actix, Svelte/TypeScript, Node tests, Vitest.

### Task 1: Translation catalog

**Create:** `backend/eesti-trainer-backend/data/turkish_translations.json`.

- [x] Translate every record in the exported corpus using Estonian, English and Russian context; combine independently authored B1 and other-record translations.
- [x] Store only `{word,en,ru,tr}` records. Require unique context triples and nonempty Turkish for all 1024 captured records.
- [x] Check Turkish Unicode and distinct senses of `vastuvõtt`.

```json
{"word":"punane","en":"red","ru":"красный","tr":"kırmızı"}
```

### Task 2: Backend and MCP

**Modify:** `backend/core/src/schema.rs`, `backend/eesti-trainer-backend/src/main.rs`, `backend/eesti-trainer-backend/src/tests.rs`, `backend/eesti-trainer-mcp/src/main.rs`, `backend/eesti-trainer-mcp/src/tests.rs`, backend dictionary BDD feature.

- [x] First add failing tests for populated Turkish in API results, repeatable schema changes that preserve old rows, catalog source coverage, and legacy MCP add payloads without `tr`.
- [x] Add the following statement for each of the six dictionary tables:

```sql
ALTER TABLE exercises ADD COLUMN IF NOT EXISTS tr TEXT NOT NULL DEFAULT '';
```

- [x] Add `tr: String` after English/Russian fields in API entities. B1 deserialization uses `#[serde(default)]` so old source JSON still parses.
- [x] Parse the Turkish catalog once per seed operation, keyed by `(word, en, ru)`, and populate Turkish through existing seed inserts; preserve existing tuple formats.
- [x] Include `tr` in SELECT/INSERT SQL and row mappings, MCP editable fields and B1 practice output. Omitted MCP `tr` uses the database default; explicitly blank values remain invalid.
- [x] Run `RUSTC_WRAPPER= cargo test --locked --offline --manifest-path backend/Cargo.toml --workspace --lib --bins --tests` with the guarded dedicated `eesti_trainer_test` URL; expect no newly failing Rust or BDD tests.

### Task 3: Frontend

**Modify:** `frontend/src/App.svelte`, `frontend/src/lib/sources.ts`, B1/color/verb/gradation dictionary components, vocabulary prompt builders, local word card data and card displays, relevant frontend tests.

- [x] First add failing render tests for the fixed language order and Turkish quiz hints.
- [x] Extend dictionary types with backward-compatible `tr?: string`. Reuse a small formatter when it removes repeated English/Russian/Turkish ordering logic.
- [x] Display Estonian first, then English, Russian, Turkish; do not reveal hidden Estonian quiz answers.
- [x] Populate all sixteen local word cards with natural Turkish translations and update their practice prompts.
- [x] Test legacy responses without `tr`; no `undefined` or trailing separator appears.
- [x] Run `npm run check`, `npm test`, `npm run test:coverage -- --coverage.reportOnFailure`; separate the pre-existing illustration failure from new regressions.
- [x] Build to an external staging directory and check dictionary pages on desktop, phone and dark mode.

### Task 4: Review and rollout

**Modify:** `AGENTS.md` and backend documentation for the `tr` field and schema change.

- [x] Review spec compliance before code quality; fix material findings.
- [x] Preserve the five pre-existing dirty dependency files while transferring completed feature changes to the main checkout.
- [x] Back up the existing live binary, build entry and dictionary data before applying the additive schema/translation transaction.
- [x] Dry-run the transaction, verifying complete Turkish coverage and identical non-Turkish columns, row counts, progress and history; then commit it.
- [x] Build the backend release outside the live target, publish the verified binary, restart only the backend service and verify API health/Turkish coverage.
- [x] Publish staged frontend assets followed by an atomic index update, retaining old referenced assets during the switch.
- [x] Verify public endpoints, rendered language order and unchanged learning data; report actual checks and the separate completed worksheet.

## Verified result

### Build-speed follow-up

- [x] Profile frontend and optimized backend builds without overwriting live artifacts.
- [x] Add `mise run build` with parallel frontend/release tasks, a persistent shared staging root, and consistent pinned toolchains.
- [x] Keep optimization/minification and all pre-existing dependency changes intact.
- [x] Reject staging outputs that could erase the current or primary frontend checkout; verify normal, nested, ancestor, symlink and filesystem-root cases.
- [x] Verify the completed command from the repository root and record warm timings.

- Backend: 53 Rust tests and 11 BDD scenarios / 52 steps passed against the dedicated test database.
- Frontend: type check found 0 errors and 0 warnings; 37 Node tests passed; Vitest had 128 passed, 6 expected failures and the one pre-existing missing `aita` illustration failure. All 16 scoped coverage files reached 100%.
- Browser: 30 checks passed on the staged build and another 30 on the public site, covering eight dictionary sections, card writing/speaking hints, desktop and mobile with light/dark preferences. No browser exceptions or horizontal page overflow.
- The final browser regression also checks that every Estonian form appears before the English/Russian/Turkish meanings in mobile table cards.
- Live update: all 1,693 rows across six dictionary tables have Turkish; all previous dictionary fields, row counts, IDs and learning records were preserved. The main dictionary retains all 844 entries.
- Backend and MCP release binaries were built outside the live target. The service is active, public API responses match the catalog, and the published frontend entry matches the tested build.

- Build follow-up: reviewed `mise run build` passed twice from the repository root in 3.41 s and 2.71 s, using pinned tools and the permanent staging cache. Both optimized binaries and the frontend artifact were generated without changing the published files.
