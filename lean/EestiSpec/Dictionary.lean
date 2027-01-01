import EestiSpec.Core

/-!
# Схема словаря, инварианты целостности БД, квоты каталога и allow-list MCP

Соответствует `backend/core/src/schema.rs`, `clean_value` / `dictionary_check`
в `backend/eesti-trainer-mcp/src/main.rs` и BDD-сценариям `dictionary.feature` / `verbs.feature`.
-/

namespace EestiSpec

structure Exercise where
  id         : Nat
  word       : String
  trns       : Translations
  difficulty : String
  deriving Repr, DecidableEq

structure ColorEntry where
  id     : Nat
  word   : String
  trns   : Translations
  swatch : String
  deriving Repr, DecidableEq

structure Verb where
  id        : Nat
  ma        : String
  da        : String
  n         : String
  trns      : Translations
  highlight : Highlight
  picture   : Option String
  maColor   : Option FormColor
  daColor   : Option FormColor
  nColor    : Option FormColor
  level     : Option CefrLevel
  deriving Repr, DecidableEq

structure Gradation where
  id      : Nat
  grp     : String
  sg      : String
  pl      : String
  trns    : Translations
  picture : Option String
  deriving Repr, DecidableEq

structure B1Theme where
  id    : Nat
  theme : String
  trns  : Translations
  deriving Repr, DecidableEq

structure B1Word where
  id      : Nat
  themeId : Nat
  word    : String
  trns    : Translations
  deriving Repr, DecidableEq

/-- Снимок шести словарных таблиц PostgreSQL. -/
structure Dictionary where
  exercises : List Exercise
  colors    : List ColorEntry
  verbs     : List Verb
  gradation : List Gradation
  b1Themes  : List B1Theme
  b1Words   : List B1Word

/-- Уникальность проекции `f` на списке. -/
def UniqueBy {α β : Type} (f : α → β) (xs : List α) : Prop :=
  (xs.map f).Nodup

/-- Контракт целостности словаря (эквивалент `dictionary_check` и правил AGENTS.md). -/
structure Dictionary.WellFormed (norm : Normalizer) (d : Dictionary) : Prop where
  ex_ids_unique     : UniqueBy Exercise.id d.exercises
  col_ids_unique    : UniqueBy ColorEntry.id d.colors
  verb_ids_unique   : UniqueBy Verb.id d.verbs
  grad_ids_unique   : UniqueBy Gradation.id d.gradation
  theme_ids_unique  : UniqueBy B1Theme.id d.b1Themes
  b1word_ids_unique : UniqueBy B1Word.id d.b1Words

  ex_words_unique   : UniqueBy (fun e => norm.fn e.word) d.exercises
  verb_ma_unique    : UniqueBy (fun v => norm.fn v.ma) d.verbs

  ex_nonempty : ∀ e ∈ d.exercises,
    NonEmptyTrimmed e.word ∧ NonEmptyTrimmed e.difficulty ∧ e.trns.NonEmpty
  col_valid : ∀ c ∈ d.colors,
    NonEmptyTrimmed c.word ∧ isHexColor c.swatch = true ∧ c.trns.NonEmpty
  verb_nonempty : ∀ v ∈ d.verbs,
    NonEmptyTrimmed v.ma ∧ NonEmptyTrimmed v.da ∧ NonEmptyTrimmed v.n ∧ v.trns.NonEmpty
  grad_nonempty : ∀ g ∈ d.gradation,
    NonEmptyTrimmed g.grp ∧ NonEmptyTrimmed g.sg ∧ NonEmptyTrimmed g.pl ∧ g.trns.NonEmpty
  theme_nonempty : ∀ t ∈ d.b1Themes,
    NonEmptyTrimmed t.theme ∧ t.trns.NonEmpty
  b1word_nonempty : ∀ w ∈ d.b1Words,
    NonEmptyTrimmed w.word ∧ w.trns.NonEmpty

  b1_fk_valid : ∀ w ∈ d.b1Words, ∃ t ∈ d.b1Themes, t.id = w.themeId
  b1_no_empty_themes : ∀ t ∈ d.b1Themes, ∃ w ∈ d.b1Words, w.themeId = t.id

/-- Количественные квоты сидированного каталога из `dictionary.feature` и `verbs.feature`. -/
structure Dictionary.CatalogQuotas (d : Dictionary) : Prop where
  exercises_min   : d.exercises.length ≥ 68
  colors_exact    : d.colors.length = 12
  verbs_exact     : d.verbs.length = 815
  verbs_a1_exact  : d.verbs.countP (fun v => v.level == some .A1) = 101
  verbs_a2_exact  : d.verbs.countP (fun v => v.level == some .A2) = 158
  verbs_b1_exact  : d.verbs.countP (fun v => v.level == some .B1) = 556
  gradation_exact : d.gradation.length = 10
  themes_exact    : d.b1Themes.length = 15
  theme_words_min : ∀ t ∈ d.b1Themes, d.b1Words.countP (fun w => w.themeId == t.id) ≥ 48

/-- Шесть словарных таблиц, доступных для чтения и правки через MCP allow-list. -/
inductive DictTable where
  | exercises | colors | verbs | gradation | b1_themes | b1_words
  deriving Repr, DecidableEq, BEq

def DictTable.all : List DictTable :=
  [.exercises, .colors, .verbs, .gradation, .b1_themes, .b1_words]

def DictTable.name : DictTable → String
  | .exercises => "exercises"
  | .colors    => "colors"
  | .verbs     => "verbs"
  | .gradation => "gradation"
  | .b1_themes => "b1_themes"
  | .b1_words  => "b1_words"

/-- Редактируемые колонки каждой таблицы (точно повторяет `backend/core/src/schema.rs`). -/
def editableColumns : DictTable → List String
  | .exercises => ["word", "translation", "ru", "tr", "difficulty"]
  | .colors    => ["word", "translation", "ru", "tr", "swatch"]
  | .verbs     => ["ma", "da", "n", "translation", "ru", "tr", "highlight",
                   "picture", "ma_color", "da_color", "n_color", "level"]
  | .gradation => ["grp", "sg", "pl", "translation", "ru", "tr", "picture"]
  | .b1_themes => ["theme", "ru", "tr", "translation"]
  | .b1_words  => ["theme_id", "word", "translation", "ru", "tr"]

/-- Колонки, допускающие значение NULL. -/
def nullableColumns : DictTable → List String
  | .verbs     => ["picture", "ma_color", "da_color", "n_color"]
  | .gradation => ["picture"]
  | _          => []

/-- SQL-тип колонки словаря. -/
inductive SqlType where
  | integer | text
  deriving Repr, DecidableEq, BEq

def sqlType (column : String) : SqlType :=
  if column == "id" || column == "theme_id" then .integer else .text

/-- Чистая модель `clean_value` из `backend/eesti-trainer-mcp/src/main.rs`:
    отклоняет неизвестные колонки и возвращает `Except String (Option String)` (`none` = SQL NULL). -/
def cleanValue (t : DictTable) (column : String) (raw : Option String) :
    Except String (Option String) :=
  if column != "id" && !(editableColumns t).contains column then
    .error ("в таблице " ++ t.name ++ " нет поля " ++ column)
  else
    let nullable := (nullableColumns t).contains column
    let trimmed? := match raw with
      | none => none
      | some s =>
          let ts := trimPure s
          if !ts.isEmpty || column == "highlight" || column == "level" then some ts else none
    match trimmed? with
    | none =>
        if nullable then .ok none
        else .error ("поле " ++ column ++ " не может быть пустым")
    | some text =>
        if (column == "ma_color" || column == "da_color" || column == "n_color") &&
            (FormColor.parse? text).isNone then
          .error ("недопустимый цвет: " ++ column)
        else if column == "highlight" && (Highlight.parse? text).isNone then
          .error "highlight: допустимы forms, n или пустая строка"
        else if column == "level" && !text.isEmpty && (CefrLevel.parse? text).isNone then
          .error "level: допустимы A1, A2, B1 или пустая строка"
        else if column == "swatch" && !isHexColor text then
          .error "swatch: цвет плашки должен быть вида #rrggbb"
        else if (column == "id" || column == "theme_id") && !isI32String text then
          .error ("поле " ++ column ++ " должно быть целым числом i32")
        else
          .ok (some text)

/-! ### Доказанные инварианты схемы и валидации MCP -/

theorem schema_turkish_required_everywhere (t : DictTable) :
    "tr" ∈ editableColumns t ∧ "tr" ∉ nullableColumns t := by
  cases t <;> decide

theorem schema_nullable_subset (t : DictTable) :
    ∀ c ∈ nullableColumns t, c ∈ editableColumns t := by
  cases t <;> decide

theorem cleanValue_rejects_empty_required :
    (match cleanValue .exercises "word" none with | .error _ => true | .ok _ => false) = true ∧
    (match cleanValue .exercises "word" (some "   ") with | .error _ => true | .ok _ => false) = true := by
  decide

theorem cleanValue_allows_null_for_nullable :
    cleanValue .verbs "picture" (some "  ") = .ok none ∧
    cleanValue .verbs "ma_color" none = .ok none ∧
    cleanValue .gradation "picture" (some "") = .ok none := by
  exact ⟨by rfl, by rfl, by rfl⟩

theorem cleanValue_enforces_hex_swatch :
    cleanValue .colors "swatch" (some "#11aaFF") = .ok (some "#11aaFF") ∧
    (match cleanValue .colors "swatch" (some "red") with | .error _ => true | .ok _ => false) = true := by
  exact ⟨by rfl, by decide⟩

theorem cleanValue_enforces_cefr_level :
    cleanValue .verbs "level" (some "B1") = .ok (some "B1") ∧
    cleanValue .verbs "level" (some "") = .ok (some "") ∧
    (match cleanValue .verbs "level" (some "C2") with | .error _ => true | .ok _ => false) = true := by
  exact ⟨by rfl, by rfl, by decide⟩

theorem cleanValue_enforces_form_color :
    cleanValue .verbs "ma_color" (some "cyan") = .ok (some "cyan") ∧
    (match cleanValue .verbs "ma_color" (some "pink") with | .error _ => true | .ok _ => false) = true := by
  exact ⟨by rfl, by decide⟩

theorem cleanValue_enforces_highlight :
    cleanValue .verbs "highlight" (some "forms") = .ok (some "forms") ∧
    cleanValue .verbs "highlight" (some "n") = .ok (some "n") ∧
    cleanValue .verbs "highlight" (some "") = .ok (some "") ∧
    (match cleanValue .verbs "highlight" (some "bogus") with | .error _ => true | .ok _ => false) = true := by
  exact ⟨by rfl, by rfl, by rfl, by decide⟩

theorem cleanValue_rejects_unknown_column :
    (match cleanValue .exercises "unknown_col" (some "x") with | .error _ => true | .ok _ => false) = true := by
  decide

theorem cleanValue_enforces_i32_bounds :
    cleanValue .b1_words "theme_id" (some "+7") = .ok (some "+7") ∧
    (match cleanValue .b1_words "theme_id" (some "9999999999999999999") with | .error _ => true | .ok _ => false) = true := by
  exact ⟨by rfl, by decide⟩

end EestiSpec
