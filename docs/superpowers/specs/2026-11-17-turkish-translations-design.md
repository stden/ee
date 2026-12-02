# Turkish dictionary translations

The user approved Turkish across all dictionary sections. Dictionary entries display Estonian, English, Russian, Turkish in that order. Quiz prompts keep the Estonian answer hidden and show English, Russian, Turkish hints in order. Existing styling and grammar explanations stay consistent with the current application.

Add a `tr` string to exercises, colors, verbs, gradation, B1 words and B1 theme labels. Existing PostgreSQL tables receive `tr TEXT NOT NULL DEFAULT ''` through repeatable schema initialization. API responses expose `tr`; legacy MCP add payloads may omit it and use the database default. Explicit Turkish values are validated like other nonempty translations.

Keep Turkish source translations in one context-aware catalog at `backend/eesti-trainer-backend/data/turkish_translations.json`, with records `{word,en,ru,tr}`. Matching all three existing language fields preserves distinct meanings of repeated Estonian words. Seed operations look translations up in this catalog without duplicating translations in Rust tuples or B1 JSON. Local word cards include their own Turkish field alongside their existing English/Russian data.

The live dictionary has 844 exercise rows, including the previously imported B1 words. Deployment adds columns and updates only `tr` within a guarded transaction. It never invokes destructive seed, changes identifiers, or alters progress/history. Existing dictionary fields and row counts are checked before and after.

Verification covers schema repeatability, API Turkish fields, complete source translation coverage, legacy MCP compatibility, rendered language order, legacy responses without Turkish, desktop/mobile/dark layouts, full frontend checks and offline Rust tests with the dedicated test database. The known unrelated `aita` illustration test failure is recorded separately.
