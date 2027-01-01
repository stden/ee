import EestiSpec.Core
import EestiSpec.Dictionary
import EestiSpec.Progress
import EestiSpec.ApiAndOAuth
import EestiSpec.Grammar
import EestiSpec.FrontendAndOps

/-!
# Матрица трассировки требований Lean ↔ тестам репозитория

Связывает каждое формальное требование `ReqId` с конкретным Lean-символом
и реальными тестами (Rust unit/integration, BDD Gherkin, Vitest, Node).
Полнота матрицы, непустота ссылок и уникальность кодов доказаны в ядре Lean.
-/

namespace EestiSpec

inductive TestSuite where
  | rustUnit | rustBdd | mcpUnit | mcpBdd | vitest | frontendBdd | nodeUnit
  deriving Repr, DecidableEq, BEq

def TestSuite.all : List TestSuite :=
  [.rustUnit, .rustBdd, .mcpUnit, .mcpBdd, .vitest, .frontendBdd, .nodeUnit]

theorem every_testSuite_in_all : ∀ s : TestSuite, s ∈ TestSuite.all := by
  intro s
  cases s <;> simp [TestSuite.all]

def TestSuite.asStr : TestSuite → String
  | .rustUnit    => "rustUnit"
  | .rustBdd     => "rustBdd"
  | .mcpUnit     => "mcpUnit"
  | .mcpBdd      => "mcpBdd"
  | .vitest      => "vitest"
  | .frontendBdd => "frontendBdd"
  | .nodeUnit    => "nodeUnit"

structure TestRef where
  suite  : TestSuite
  file   : String
  anchor : String
  deriving Repr, DecidableEq

inductive ReqId where
  | coreLearnedStreak
  | coreNormalize
  | coreCefrLevel
  | coreFormColor
  | coreHexColor
  | dictSchemaTurkish
  | dictSchemaNullable
  | dictCleanValue
  | dictCatalogQuotas
  | dictDialogueCoverage
  | progressUpsert
  | progressLearned
  | progressEmptyRejected
  | progressLimitClamp
  | progressOriginAndRate
  | pdfCachingAndSafety
  | mcpToolsAndVocabNext
  | mcpOAuthMetadata
  | mcpOAuthPkceSingleUse
  | mcpOAuthRotation
  | grammarCasesAndNinataga
  | grammarPluralAndIPural
  | grammarPhonologicalGradation
  | grammarPronouns
  | grammarVerbOlevik
  | grammarVerbLihtminevik
  | grammarAlphabetAndStress
  | grammarAdjectiveComparison
  | grammarNumeralsAndAgreement
  | grammarMoodsAndVoices
  | grammarInfinitiveRection
  | grammarSyntaxObjectAndQuestions
  | uiOfflineCardsAndNav
  | uiSeoGuides
  | opsSafeTestDb
  | opsSpecTraceability
  | opsSpecMetrics
  deriving Repr, DecidableEq, BEq

def ReqId.all : List ReqId :=
  [ .coreLearnedStreak
  , .coreNormalize
  , .coreCefrLevel
  , .coreFormColor
  , .coreHexColor
  , .dictSchemaTurkish
  , .dictSchemaNullable
  , .dictCleanValue
  , .dictCatalogQuotas
  , .dictDialogueCoverage
  , .progressUpsert
  , .progressLearned
  , .progressEmptyRejected
  , .progressLimitClamp
  , .progressOriginAndRate
  , .pdfCachingAndSafety
  , .mcpToolsAndVocabNext
  , .mcpOAuthMetadata
  , .mcpOAuthPkceSingleUse
  , .mcpOAuthRotation
  , .grammarCasesAndNinataga
  , .grammarPluralAndIPural
  , .grammarPhonologicalGradation
  , .grammarPronouns
  , .grammarVerbOlevik
  , .grammarVerbLihtminevik
  , .grammarAlphabetAndStress
  , .grammarAdjectiveComparison
  , .grammarNumeralsAndAgreement
  , .grammarMoodsAndVoices
  , .grammarInfinitiveRection
  , .grammarSyntaxObjectAndQuestions
  , .uiOfflineCardsAndNav
  , .uiSeoGuides
  , .opsSafeTestDb
  , .opsSpecTraceability
  , .opsSpecMetrics ]

structure RequirementEntry where
  id         : ReqId
  code       : String
  leanModule : String
  leanSymbol : String
  summary    : String
  tests      : List TestRef
  deriving Repr, DecidableEq

def requirementFor : ReqId → RequirementEntry
  | .coreLearnedStreak =>
      { id := .coreLearnedStreak, code := "CORE-01",
        leanModule := "Core", leanSymbol := "LEARNED_STREAK",
        summary := "Порог серии выученного слова равен 3 во всех слоях",
        tests := [
          { suite := .rustUnit, file := "backend/core/src/lib.rs", anchor := "fn learned_streak_is_three" },
          { suite := .rustUnit, file := "backend/core/tests/lean_spec.rs", anchor := "fn lean_core_constants_and_enums_match" },
          { suite := .vitest,   file := "frontend/tests/quiz.test.ts", anchor := "requires the complete learned streak" },
          { suite := .vitest,   file := "frontend/tests/leanSpec.test.ts", anchor := "matches LEARNED_STREAK and core enum definitions in Lean" }
        ] }
  | .coreNormalize =>
      { id := .coreNormalize, code := "CORE-02",
        leanModule := "Core", leanSymbol := "normalizeAscii_examples",
        summary := "Нормализация ответов игнорирует регистр и лишние пробелы",
        tests := [
          { suite := .rustUnit, file := "backend/core/src/lib.rs", anchor := "fn normalize_ignores_case_and_extra_spaces" },
          { suite := .vitest,   file := "frontend/tests/quiz.test.ts", anchor := "normalizes case and surrounding or repeated Unicode whitespace" }
        ] }
  | .coreCefrLevel =>
      { id := .coreCefrLevel, code := "CORE-03",
        leanModule := "Core", leanSymbol := "cefr_roundtrip",
        summary := "Допустимые уровни CEFR: A1, A2, B1",
        tests := [
          { suite := .rustUnit, file := "backend/core/src/lib.rs", anchor := "fn cefr_level_parses_displays_and_orders_exact_levels" },
          { suite := .rustUnit, file := "backend/core/tests/lean_spec.rs", anchor := "fn lean_core_constants_and_enums_match" }
        ] }
  | .coreFormColor =>
      { id := .coreFormColor, code := "CORE-04",
        leanModule := "Core", leanSymbol := "formColor_roundtrip",
        summary := "Цвета подсветки форм глаголов: green, yellow, cyan, magenta",
        tests := [
          { suite := .rustUnit, file := "backend/core/src/lib.rs", anchor := "fn form_color_parses_and_displays_exact_names" },
          { suite := .rustBdd,  file := "backend/eesti-trainer-backend/tests/features/verbs.feature", anchor := "Сценарий: Подсветка форм использует допустимые цвета и глаголы не дублируются" }
        ] }
  | .coreHexColor =>
      { id := .coreHexColor, code := "CORE-05",
        leanModule := "Core", leanSymbol := "hexColor_valid_and_invalid",
        summary := "Цвета плашек строго соответствуют формату #rrggbb",
        tests := [
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn clean_value_enforces_hex_swatch" }
        ] }
  | .dictSchemaTurkish =>
      { id := .dictSchemaTurkish, code := "DICT-01",
        leanModule := "Dictionary", leanSymbol := "schema_turkish_required_everywhere",
        summary := "Поле tr редактируемо и NOT NULL во всех 6 таблицах словаря",
        tests := [
          { suite := .rustUnit, file := "backend/core/src/schema.rs", anchor := "fn turkish_is_editable_and_required_when_supplied_for_every_dictionary_table" },
          { suite := .rustUnit, file := "backend/core/tests/lean_spec.rs", anchor := "fn lean_dictionary_schema_matches_tables" }
        ] }
  | .dictSchemaNullable =>
      { id := .dictSchemaNullable, code := "DICT-02",
        leanModule := "Dictionary", leanSymbol := "schema_nullable_subset",
        summary := "Nullable-колонки словаря — подмножество редактируемых колонок",
        tests := [
          { suite := .rustUnit, file := "backend/core/src/schema.rs", anchor := "fn nullable_columns_are_subsets_of_editable_columns" },
          { suite := .rustUnit, file := "backend/core/src/schema.rs", anchor := "fn editable_tables_and_columns_exist_in_schema" }
        ] }
  | .dictCleanValue =>
      { id := .dictCleanValue, code := "DICT-03",
        leanModule := "Dictionary", leanSymbol := "cleanValue",
        summary := "MCP clean_value проверяет пустые, nullable, hex, level, color и highlight",
        tests := [
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn field_values_are_checked_before_writing" },
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn clean_value_covers_level_and_validation_edges" }
        ] }
  | .dictCatalogQuotas =>
      { id := .dictCatalogQuotas, code := "DICT-04",
        leanModule := "Dictionary", leanSymbol := "Dictionary.CatalogQuotas",
        summary := "Квоты словаря: ≥68 упражнений, 12 цветов, 815 глаголов (101/158/556), 10 чередований, 15 тем B1",
        tests := [
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/dictionary.feature", anchor := "Сценарий: Упражнения с переводами на три языка" },
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/dictionary.feature", anchor := "Сценарий: Цвета с образцом цвета" },
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/dictionary.feature", anchor := "Сценарий: Чередование ступеней по группам" },
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/dictionary.feature", anchor := "Сценарий: Словарь B1 по темам" },
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/verbs.feature", anchor := "Сценарий: Все уровни A1, A2 и B1 представлены с точным количеством глаголов" }
        ] }
  | .dictDialogueCoverage =>
      { id := .dictDialogueCoverage, code := "DICT-05",
        leanModule := "Dictionary", leanSymbol := "Dictionary.WellFormed",
        summary := "Целостность словаря и покрытие эстонских слов диалога в EXERCISES",
        tests := [
          { suite := .rustUnit, file := "backend/eesti-trainer-backend/src/tests.rs", anchor := "fn exercises_cover_every_estonian_word_from_dialogue" },
          { suite := .mcpBdd,   file := "backend/eesti-trainer-mcp/tests/features/mcp_tools.feature", anchor := "Сценарий: Проверка словаря через MCP не находит ошибок на заполненной базе" }
        ] }
  | .progressUpsert =>
      { id := .progressUpsert, code := "PROG-01",
        leanModule := "Progress", leanSymbol := "applyAnswer",
        summary := "Автомат UPSERT_ANSWER обновляет счётчики, серию и lastCorrectAt",
        tests := [
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/progress.feature", anchor := "Сценарий: Верный ответ увеличивает счётчик и серию" },
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/progress.feature", anchor := "Сценарий: Неверный ответ сбрасывает серию" },
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/progress.feature", anchor := "Сценарий: Неверный ответ без предыдущих верных оставляет время пустым" }
        ] }
  | .progressLearned =>
      { id := .progressLearned, code := "PROG-02",
        leanModule := "Progress", leanSymbol := "three_correct_makes_learned",
        summary := "Три верных ответа подряд помечают слово выученным",
        tests := [
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/progress.feature", anchor := "Сценарий: Три верных ответа подряд дают серию для выученного слова" },
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn learned_words_need_the_streak_threshold" }
        ] }
  | .progressEmptyRejected =>
      { id := .progressEmptyRejected, code := "PROG-03",
        leanModule := "Progress", leanSymbol := "ValidSubmission",
        summary := "Пустое слово в POST /progress отклоняется со статусом 400",
        tests := [
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/progress.feature", anchor := "Сценарий: Пустое слово отклоняется" }
        ] }
  | .progressLimitClamp =>
      { id := .progressLimitClamp, code := "PROG-04",
        leanModule := "Progress", leanSymbol := "clampAnswersLimit_bounds",
        summary := "Параметр limit в GET /answers ограничивается диапазоном [1, 2000]",
        tests := [
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/progress.feature", anchor := "Сценарий: Параметр limit ограничивает число записей в журнале" }
        ] }
  | .progressOriginAndRate =>
      { id := .progressOriginAndRate, code := "API-01",
        leanModule := "ApiAndOAuth", leanSymbol := "evaluateProgressGuard",
        summary := "Защита POST /progress по Origin и ограничению частоты запросов",
        tests := [
          { suite := .rustUnit, file := "backend/eesti-trainer-backend/src/tests.rs", anchor := "fn progress_rate_limiter_masks_ipv6_and_enforces_limit" }
        ] }
  | .pdfCachingAndSafety =>
      { id := .pdfCachingAndSafety, code := "API-02",
        leanModule := "ApiAndOAuth", leanSymbol := "DictionaryPdfSpec",
        summary := "GET /dictionary.pdf поддерживает inline/attachment и обрабатывает недоступность БД",
        tests := [
          { suite := .rustUnit, file := "backend/eesti-trainer-backend/src/tests.rs", anchor := "fn dictionary_pdf_supports_inline_and_attachment_responses" },
          { suite := .rustUnit, file := "backend/eesti-trainer-backend/src/tests.rs", anchor := "fn dictionary_pdf_reports_unavailable_database" }
        ] }
  | .mcpToolsAndVocabNext =>
      { id := .mcpToolsAndVocabNext, code := "MCP-01",
        leanModule := "ApiAndOAuth", leanSymbol := "VocabNextPayload",
        summary := "MCP vocabulary_next скрывает поле word, vocabulary_check записывает попытку",
        tests := [
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn vocabulary_next_skips_learned_words_and_respects_theme" },
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn vocabulary_check_grades_and_records_answers" },
          { suite := .mcpBdd,  file := "backend/eesti-trainer-mcp/tests/features/mcp_tools.feature", anchor := "Сценарий: Тренировка слова B1 через MCP проверяет ответ и записывает попытку в журнал" },
          { suite := .mcpBdd,  file := "backend/eesti-trainer-mcp/tests/features/mcp_tools.feature", anchor := "Сценарий: Добавление и исправление глагола проверяют допустимый уровень" }
        ] }
  | .mcpOAuthMetadata =>
      { id := .mcpOAuthMetadata, code := "OAUTH-01",
        leanModule := "ApiAndOAuth", leanSymbol := "PkceMethod",
        summary := "OAuth 2.1 discovery-метаданные, PKCE S256 и защита /mcp заголовком WWW-Authenticate",
        tests := [
          { suite := .mcpBdd,  file := "backend/eesti-trainer-mcp/tests/features/mcp_oauth.feature", anchor := "Сценарий: Служба отвечает на health и отдаёт метаданные OAuth 2.1" },
          { suite := .mcpBdd,  file := "backend/eesti-trainer-mcp/tests/features/mcp_oauth.feature", anchor := "Сценарий: Запрос к /mcp без токена отклоняется с WWW-Authenticate" },
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn http_helpers_validate_config_pkce_redirects_and_auth_headers" }
        ] }
  | .mcpOAuthPkceSingleUse =>
      { id := .mcpOAuthPkceSingleUse, code := "OAUTH-02",
        leanModule := "ApiAndOAuth", leanSymbol := "auth_code_single_use_after_failure",
        summary := "Authorization code одноразовый: сгорает даже при неверном PKCE code_verifier",
        tests := [
          { suite := .mcpBdd,  file := "backend/eesti-trainer-mcp/tests/features/mcp_oauth.feature", anchor := "Сценарий: Неверный ключ доступа и неверный PKCE code_verifier отклоняются" },
          { suite := .mcpUnit, file := "backend/eesti-trainer-mcp/src/tests.rs", anchor := "fn oauth_rate_limiter_masks_ipv6_and_enforces_limit" }
        ] }
  | .mcpOAuthRotation =>
      { id := .mcpOAuthRotation, code := "OAUTH-03",
        leanModule := "ApiAndOAuth", leanSymbol := "refresh_rotation_invalidates_old",
        summary := "Ротация refresh token отзывает старый токен; отозванный access отвергается",
        tests := [
          { suite := .mcpBdd, file := "backend/eesti-trainer-mcp/tests/features/mcp_oauth.feature", anchor := "Сценарий: Полный поток OAuth 2.1 с регистрацией, PKCE, обновлением и отзывом токена" }
        ] }
  | .grammarCasesAndNinataga =>
      { id := .grammarCasesAndNinataga, code := "GRAM-01",
        leanModule := "Grammar/Nominals", leanSymbol := "semantic_case_from_genitive",
        summary := "14 падежей ед. ч. и правило последнего слова ni-na-ta-ga",
        tests := [
          { suite := .vitest, file := "frontend/tests/kaanded.test.ts", anchor := "follows the memory rule: the ending depends on the case" },
          { suite := .vitest, file := "frontend/tests/kaanded.test.ts", anchor := "gives one memory rule per case" },
          { suite := .vitest, file := "frontend/tests/leanSpec.test.ts", anchor := "covers all 9 kaanded cases and ni-na-ta-ga noun-phrase examples in Lean" }
        ] }
  | .grammarPluralAndIPural =>
      { id := .grammarPluralAndIPural, code := "GRAM-02",
        leanModule := "Grammar/Nominals", leanSymbol := "np_sg_and_pl_examples",
        summary := "Множественное число: de/te-плюраль, i-плюраль и партитив мн. ч. с откатом на ni-na-ta-ga",
        tests := [
          { suite := .vitest,   file := "frontend/tests/leanSpec.test.ts", anchor := "verifies plural rules (de/te, i-plural, partitive plural) and phonological gradation in Lean" },
          { suite := .nodeUnit, file := "tools/test_lean_traceability.mjs", anchor := "verifies every requirement maps to existing Lean symbols and real test anchors" }
        ] }
  | .grammarPhonologicalGradation =>
      { id := .grammarPhonologicalGradation, code := "GRAM-03",
        leanModule := "Grammar/Phonology", leanSymbol := "gradation_catalog_verified",
        summary := "Фонологическая модель weakenStem для stopLenition, geminateShortening, consonantLoss и assimilative",
        tests := [
          { suite := .rustBdd,  file := "backend/eesti-trainer-backend/tests/features/dictionary.feature", anchor := "Сценарий: Чередование ступеней по группам" },
          { suite := .vitest,   file := "frontend/tests/leanSpec.test.ts", anchor := "verifies plural rules (de/te, i-plural, partitive plural) and phonological gradation in Lean" },
          { suite := .nodeUnit, file := "tools/test_lean_traceability.mjs", anchor := "verifies all 10 gradation catalog pairs match Phonology.lean" }
        ] }
  | .grammarPronouns =>
      { id := .grammarPronouns, code := "GRAM-04",
        leanModule := "Grammar/PronounsAndNumerals", leanSymbol := "PersonNum",
        summary := "Личные, указательные и вопросительные местоимения и внешне-местные падежи",
        tests := [
          { suite := .frontendBdd, file := "frontend/tests/features/external_cases.feature", anchor := "Сценарий: Режим местоимений принимает длинную форму и показывает варианты" },
          { suite := .frontendBdd, file := "frontend/tests/features/external_cases.feature", anchor := "Сценарий: Неоднозначная фраза сразу показывает перевод, а фраза с двумя пропусками проверяет оба" },
          { suite := .vitest,      file := "frontend/tests/leanSpec.test.ts", anchor := "matches external case pronoun forms with Lean specification" }
        ] }
  | .grammarVerbOlevik =>
      { id := .grammarVerbOlevik, code := "GRAM-05",
        leanModule := "Grammar/Verbs", leanSymbol := "textbook_verbs_verified",
        summary := "Настоящее время, MA/DA, отрицание и повелительное наклонение на одной основе",
        tests := [
          { suite := .frontendBdd, file := "frontend/tests/features/verbs_b1.feature", anchor := "Сценарий: Таблица форм ajavormid показывает счётчики уровней и ищет по переводу" },
          { suite := .frontendBdd, file := "frontend/tests/features/verbs_b1.feature", anchor := "Сценарий: Статический справочник /verb/ фильтрует по уровню и отменяет отправку формы" }
        ] }
  | .grammarVerbLihtminevik =>
      { id := .grammarVerbLihtminevik, code := "GRAM-06",
        leanModule := "Grammar/Verbs", leanSymbol := "lihtminevik_sa_equals_nad",
        summary := "Простое прошедшее (s- и i-типы): синкретизм sa=nad и отрицание ei + -nud",
        tests := [
          { suite := .vitest,      file := "frontend/tests/lihtminevik.test.ts", anchor := "expects the negative participle without the fixed «ei»" },
          { suite := .vitest,      file := "frontend/tests/lihtminevik.test.ts", anchor := "matches the worksheet for rääkima" },
          { suite := .frontendBdd, file := "frontend/tests/features/kodutoo.feature", anchor := "Сценарий: Страница домашнего задания показывает 6 узоров, ссылку на Keeleklikk и 58 предложений" },
          { suite := .vitest,      file := "frontend/tests/leanSpec.test.ts", anchor := "verifies lihtminevik person set, sa === nad syncretism, and ei negation invariant" }
        ] }
  | .grammarAlphabetAndStress =>
      { id := .grammarAlphabetAndStress, code := "GRAM-07",
        leanModule := "Grammar/Phonology", leanSymbol := "estonian_alphabet_order_verified",
        summary := "32-буквенный алфавит, 6 особых букв (õ, ä, ö, ü, š, ž) и ударение на 1-м слоге",
        tests := [
          { suite := .vitest,   file := "frontend/tests/letterButtons.test.ts", anchor := "renders all six letters and safely ignores clicks without a target" },
          { suite := .vitest,   file := "frontend/tests/leanSpec.test.ts", anchor := "verifies Estonian 32-letter alphabet, 6 special letters, and assimilative gradation in Lean" },
          { suite := .nodeUnit, file := "tools/test_lean_traceability.mjs", anchor := "keeps Lean constants synchronized with Rust and TypeScript code" }
        ] }
  | .grammarAdjectiveComparison =>
      { id := .grammarAdjectiveComparison, code := "GRAM-08",
        leanModule := "Grammar/Nominals", leanSymbol := "comparison_examples_verified",
        summary := "Степени сравнения прилагательных (algvõrre, keskvõrre, ülivõrre) и краткий иллатив",
        tests := [
          { suite := .vitest, file := "frontend/tests/leanSpec.test.ts", anchor := "verifies adjective comparison degrees and short illative rules in Lean" }
        ] }
  | .grammarNumeralsAndAgreement =>
      { id := .grammarNumeralsAndAgreement, code := "GRAM-09",
        leanModule := "Grammar/PronounsAndNumerals", leanSymbol := "numeral_other_governs_partitive_sg",
        summary := "Числительные 0..1000, порядковые и согласование (1 → nom, ≠1 → part sg)",
        tests := [
          { suite := .vitest, file := "frontend/tests/extraModules.test.ts", anchor := "converts numbers 0..1000 to Estonian and validates range errors" },
          { suite := .vitest, file := "frontend/tests/leanSpec.test.ts", anchor := "verifies Estonian numerals 0..1000 and numeral case agreement against numbers.ts" }
        ] }
  | .grammarMoodsAndVoices =>
      { id := .grammarMoodsAndVoices, code := "GRAM-10",
        leanModule := "Grammar/Verbs", leanSymbol := "impersonal_is_person_invariant",
        summary := "4 наклонения (kindel, käskiv, tingiv, kaudne), безличный залог, супин и фразовые глаголы",
        tests := [
          { suite := .vitest,  file := "frontend/tests/leanSpec.test.ts", anchor := "verifies all 4 moods, impersonal voice, 5 supine cases, i-past, and phrasal verbs in Lean" },
          { suite := .rustBdd, file := "backend/eesti-trainer-backend/tests/features/verbs.feature", anchor := "Сценарий: Многословный и добавленный глаголы приходят с формами и переводами" }
        ] }
  | .grammarInfinitiveRection =>
      { id := .grammarInfinitiveRection, code := "GRAM-11",
        leanModule := "Grammar/Syntax", leanSymbol := "obligation_pean_vs_onVaja_tuleb",
        summary := "Управление MA vs DA инфинитивами, включая исключение pean (MA) vs on vaja / tuleb (DA)",
        tests := [
          { suite := .vitest, file := "frontend/tests/maDaComponents.test.ts", anchor := "preserves all 31 meeldib prompts, DA answers and sentence endings" },
          { suite := .vitest, file := "frontend/tests/maDaComponents.test.ts", anchor := "accepts the prescribed form for all five rules and all 31 meeldib sentences" },
          { suite := .vitest, file := "frontend/tests/leanSpec.test.ts", anchor := "verifies MA/DA infinitive triggers, sihitis object case, questions, and negative concord in Lean" }
        ] }
  | .grammarSyntaxObjectAndQuestions =>
      { id := .grammarSyntaxObjectAndQuestions, code := "GRAM-12",
        leanModule := "Grammar/Syntax", leanSymbol := "negation_always_forces_partitive",
        summary := "Падеж прямого дополнения (sihitis), вопросы Kas...?, отрицательное согласование и союзы",
        tests := [
          { suite := .vitest, file := "frontend/tests/leanSpec.test.ts", anchor := "verifies MA/DA infinitive triggers, sihitis object case, questions, and negative concord in Lean" },
          { suite := .vitest, file := "frontend/tests/extraModules.test.ts", anchor := "provides external case pronoun table and past sentence template parts" }
        ] }
  | .uiOfflineCardsAndNav =>
      { id := .uiOfflineCardsAndNav, code := "UI-01",
        leanModule := "FrontendAndOps", leanSymbol := "kaardid_is_offline",
        summary := "Автономные карточки слов #kaardid и навигация SectionNavigation",
        tests := [
          { suite := .nodeUnit, file := "frontend/tests/wordCards.test.mjs", anchor := "набор содержит 16 уникальных слов и по четыре слова в теме" },
          { suite := .vitest,   file := "frontend/tests/extraModules.test.ts", anchor := "renders SectionNavigation active state and fallback" },
          { suite := .vitest,   file := "frontend/tests/extraModules.test.ts", anchor := "renders Accuracy thresholds (good, mid, bad, none) and handles load error" }
        ] }
  | .uiSeoGuides =>
      { id := .uiSeoGuides, code := "UI-02",
        leanModule := "FrontendAndOps", leanSymbol := "seoGuides",
        summary := "Четыре статических SEO-гайда, sitemap.xml, robots.txt, llms.txt и IndexNow",
        tests := [
          { suite := .frontendBdd, file := "frontend/tests/features/seo_guides.feature", anchor := "Сценарий: Статические гайды содержат canonical, OG/Twitter, JSON-LD и глубокие ссылки в тренажёр" },
          { suite := .frontendBdd, file := "frontend/tests/features/seo_guides.feature", anchor := "Сценарий: Sitemap, robots.txt, llms.txt, IndexNow и fallback-ссылки в index.html согласованы" }
        ] }
  | .opsSafeTestDb =>
      { id := .opsSafeTestDb, code := "OPS-01",
        leanModule := "FrontendAndOps", leanSymbol := "safe_test_db_examples",
        summary := "Тестовые БД обязаны оканчиваться на _test",
        tests := [
          { suite := .rustUnit, file := "backend/eesti-trainer-backend/src/tests.rs", anchor := "fn test_database_must_be_marked_as_test" }
        ] }
  | .opsSpecTraceability =>
      { id := .opsSpecTraceability, code := "OPS-02",
        leanModule := "Traceability", leanSymbol := "every_requirement_has_tests",
        summary := "Полная матрица Lean-требований, отсутствие sorry/axiom/native_decide и сверка констант",
        tests := [
          { suite := .nodeUnit, file := "tools/test_lean_traceability.mjs", anchor := "rejects sorry, axiom, and native_decide in all Lean files" },
          { suite := .nodeUnit, file := "tools/test_lean_traceability.mjs", anchor := "keeps Lean constants synchronized with Rust and TypeScript code" }
        ] }
  | .opsSpecMetrics =>
      { id := .opsSpecMetrics, code := "OPS-03",
        leanModule := "Metrics", leanSymbol := "currentMetrics_suite_sum_matches",
        summary := "Подсчёт и законы сохранения метрик спецификации, трассировки и покрытия тестами",
        tests := [
          { suite := .nodeUnit, file := "tools/test_lean_metrics.mjs", anchor := "matches Lean eesti-spec-check --metrics-json totals and breakdowns" },
          { suite := .nodeUnit, file := "tools/test_lean_metrics.mjs", anchor := "enforces metric conservation laws and 100% anchor/symbol verification" }
        ] }

def allRequirements : List RequirementEntry :=
  ReqId.all.map requirementFor

/-! ### Мета-теоремы полноты матрицы трассировки -/

theorem every_reqId_in_all : ∀ r : ReqId, r ∈ ReqId.all := by
  intro r
  cases r <;> simp [ReqId.all]

theorem reqId_all_nodup : ReqId.all.Nodup := by
  decide

theorem requirementFor_id_matches : ∀ r : ReqId, (requirementFor r).id = r := by
  intro r
  cases r <;> rfl

theorem every_requirement_mapped (r : ReqId) : ∃ e ∈ allRequirements, e.id = r := by
  refine ⟨requirementFor r, ?_, requirementFor_id_matches r⟩
  exact List.mem_map_of_mem (every_reqId_in_all r)

theorem every_requirement_has_tests : ∀ r ∈ allRequirements, r.tests.length > 0 := by
  decide

theorem all_requirement_codes_unique : (allRequirements.map (·.code)).Nodup := by
  decide

theorem all_lean_symbols_nonempty :
    ∀ r ∈ allRequirements,
      (trimList r.leanModule.toList).length > 0 ∧
      (trimList r.leanSymbol.toList).length > 0 := by
  decide

/-! ### JSON-экспорт для автоматической проверки в `tools/test_lean_traceability.mjs` -/

def escapeJsonChars : List Char → List Char
  | [] => []
  | '"'  :: cs => '\\' :: '"'  :: escapeJsonChars cs
  | '\\' :: cs => '\\' :: '\\' :: escapeJsonChars cs
  | '\n' :: cs => '\\' :: 'n'  :: escapeJsonChars cs
  | '\r' :: cs => '\\' :: 'r'  :: escapeJsonChars cs
  | '\t' :: cs => '\\' :: 't'  :: escapeJsonChars cs
  | c    :: cs => c :: escapeJsonChars cs

def jsonStr (s : String) : String :=
  "\"" ++ String.ofList (escapeJsonChars s.toList) ++ "\""

def testRefToJson (t : TestRef) : String :=
  "{\"suite\":" ++ jsonStr t.suite.asStr ++
  ",\"file\":" ++ jsonStr t.file ++
  ",\"anchor\":" ++ jsonStr t.anchor ++ "}"

def requirementToJson (r : RequirementEntry) : String :=
  "{\"code\":" ++ jsonStr r.code ++
  ",\"leanModule\":" ++ jsonStr r.leanModule ++
  ",\"leanSymbol\":" ++ jsonStr r.leanSymbol ++
  ",\"summary\":" ++ jsonStr r.summary ++
  ",\"tests\":[" ++ String.intercalate "," (r.tests.map testRefToJson) ++ "]}"

def requirementsJson : String :=
  "[" ++ String.intercalate "," (allRequirements.map requirementToJson) ++ "]"

end EestiSpec
