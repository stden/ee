/-!
# Базовые константы, чистые строковые операции и доменные типы проекта

Соответствует `backend/core/src/lib.rs` и `frontend/src/lib/quiz.ts`.
Все строковые предикаты, участвующие в доказательствах `by decide` / `by rfl`,
выражены через `List Char` без `ByteArray`/extern-операций, чтобы редуцироваться
непосредственно в ядре Lean 4.38.
-/

namespace EestiSpec

/-- Порог серии верных ответов подряд, с которого слово считается выученным. -/
def LEARNED_STREAK : Nat := 3

/-- Максимальная длина слова и ответа в `POST /progress`. -/
def MAX_WORD_CHARS : Nat := 120
def MAX_ANSWER_CHARS : Nat := 256

/-- Срок хранения журнала попыток в секундах (90 суток). -/
def ANSWER_RETENTION_SECS : Nat := 90 * 86400

/-- Границы параметра `limit` в `GET /answers`. -/
def DEFAULT_ANSWERS_LIMIT : Nat := 200
def MIN_ANSWERS_LIMIT : Nat := 1
def MAX_ANSWERS_LIMIT : Nat := 2000

/-- Ограничение размера JSON-тела в API. -/
def MAX_JSON_BODY_BYTES : Nat := 4096

/-- Чистая обрезка пробельных символов по краям списка символов. -/
def trimList (cs : List Char) : List Char :=
  (cs.dropWhile Char.isWhitespace).reverse.dropWhile Char.isWhitespace |>.reverse

/-- Чистая обрезка пробельных символов по краям строки. -/
def trimPure (s : String) : String :=
  String.ofList (trimList s.toList)

/-- Чистая проверка суффикса строки (редуцируется в ядре). -/
def endsWithPure (s suf : String) : Bool :=
  suf.toList.reverse.isPrefixOf s.toList.reverse

/-- Перевод ASCII-символа и эстонских букв с диакритикой в нижний регистр. -/
def toLowerCharAscii (c : Char) : Char :=
  if 'A' ≤ c && c ≤ 'Z' then
    Char.ofNat (c.toNat + 32)
  else
    c

def toLowerCharEstonian (c : Char) : Char :=
  match c with
  | 'Õ' => 'õ'
  | 'Ä' => 'ä'
  | 'Ö' => 'ö'
  | 'Ü' => 'ü'
  | 'Š' => 'š'
  | 'Ž' => 'ž'
  | other => toLowerCharAscii other

/-- Схлопывание подряд идущих пробельных символов в один пробел. -/
def collapseSpacesList : List Char → Bool → List Char
  | [], _ => []
  | c :: cs, prevSpace =>
      if c.isWhitespace then
        if prevSpace then collapseSpacesList cs true
        else ' ' :: collapseSpacesList cs true
      else
        toLowerCharEstonian c :: collapseSpacesList cs false

/-- Чистая нормализация ответа (обрезка, схлопывание пробелов, нижний регистр с диакритикой). -/
def normalizeAscii (s : String) : String :=
  String.ofList (collapseSpacesList (trimList s.toList) false)

/-- Разбор неотрицательного десятичного числа из списка ASCII-цифр. -/
def parseDigitsNat : List Char → Nat → Option Nat
  | [], acc => some acc
  | c :: cs, acc =>
      if '0' ≤ c && c ≤ '9' then
        parseDigitsNat cs (acc * 10 + (c.toNat - '0'.toNat))
      else
        none

/-- Чистая проверка целого числа в диапазоне `i32` (`[-2147483648, 2147483647]`),
    соответствующая `str::parse::<i32>()` в Rust (допускает опциональный `+` или `-`). -/
def isI32String (s : String) : Bool :=
  match s.toList with
  | [] => false
  | '-' :: ds =>
      if ds.isEmpty then false
      else
        match parseDigitsNat ds 0 with
        | some n => n ≤ 2147483648
        | none   => false
  | '+' :: ds =>
      if ds.isEmpty then false
      else
        match parseDigitsNat ds 0 with
        | some n => n ≤ 2147483647
        | none   => false
  | ds =>
      match parseDigitsNat ds 0 with
      | some n => n ≤ 2147483647
      | none   => false

/-- Проверка ASCII шестнадцатеричной цифры. -/
def isHexDigit (c : Char) : Bool :=
  ('0' ≤ c && c ≤ '9') || ('a' ≤ c && c ≤ 'f') || ('A' ≤ c && c ≤ 'F')

/-- Цвет плашки строго формата `#rrggbb` (ровно 7 символов). -/
def isHexColor (s : String) : Bool :=
  match s.toList with
  | '#' :: d1 :: d2 :: d3 :: d4 :: d5 :: d6 :: [] =>
      [d1, d2, d3, d4, d5, d6].all isHexDigit
  | _ => false

/-- Предикат непустой строки после обрезки пробелов. -/
def NonEmptyTrimmed (s : String) : Prop :=
  (trimList s.toList).length > 0

/-- Вычислимый вариант предиката непустой строки. -/
def isNonEmptyTrimmed (s : String) : Bool :=
  (trimList s.toList).length > 0

/-- Уровень владения языком CEFR в каталоге глаголов и API. -/
inductive CefrLevel where
  | A1 | A2 | B1
  deriving Repr, DecidableEq, BEq

def CefrLevel.all : List CefrLevel := [.A1, .A2, .B1]

def CefrLevel.asStr : CefrLevel → String
  | .A1 => "A1"
  | .A2 => "A2"
  | .B1 => "B1"

def CefrLevel.parse? : String → Option CefrLevel
  | "A1" => some .A1
  | "A2" => some .A2
  | "B1" => some .B1
  | _    => none

def CefrLevel.rank : CefrLevel → Nat
  | .A1 => 1
  | .A2 => 2
  | .B1 => 3

/-- Цвета подсветки форм глаголов MA / DA / N. -/
inductive FormColor where
  | green | yellow | cyan | magenta
  deriving Repr, DecidableEq, BEq

def FormColor.all : List FormColor := [.green, .yellow, .cyan, .magenta]

def FormColor.asStr : FormColor → String
  | .green   => "green"
  | .yellow  => "yellow"
  | .cyan    => "cyan"
  | .magenta => "magenta"

def FormColor.parse? : String → Option FormColor
  | "green"   => some .green
  | "yellow"  => some .yellow
  | "cyan"    => some .cyan
  | "magenta" => some .magenta
  | _         => none

/-- Режим выделения строки глагола (`verbs.highlight`). -/
inductive Highlight where
  | forms  -- "forms": выделены все три формы
  | nOnly  -- "n": выделена только форма N
  | plain  -- "": без выделения
  deriving Repr, DecidableEq, BEq

def Highlight.all : List Highlight := [.forms, .nOnly, .plain]

def Highlight.asStr : Highlight → String
  | .forms => "forms"
  | .nOnly => "n"
  | .plain => ""

def Highlight.parse? : String → Option Highlight
  | "forms" => some .forms
  | "n"     => some .nOnly
  | ""      => some .plain
  | _       => none

/-- Обязательный набор переводов словарной статьи в порядке EN, RU, TR. -/
structure Translations where
  en : String
  ru : String
  tr : String
  deriving Repr, DecidableEq, BEq

def Translations.NonEmpty (t : Translations) : Prop :=
  NonEmptyTrimmed t.en ∧ NonEmptyTrimmed t.ru ∧ NonEmptyTrimmed t.tr

/-- Аксиоматика нормализации ответов (`normalize` в core и quiz.ts). -/
structure Normalizer where
  fn         : String → String
  idempotent : ∀ s, fn (fn s) = fn s
  trim_inv   : ∀ s, fn (trimPure s) = fn s
  empty_pres : fn "" = ""

/-! ### Проверенные теоремы базового модуля -/

theorem cefr_roundtrip (l : CefrLevel) : CefrLevel.parse? l.asStr = some l := by
  cases l <;> rfl

theorem cefr_parse_rejects_invalid :
    CefrLevel.parse? "C2" = none ∧ CefrLevel.parse? "a1" = none ∧ CefrLevel.parse? "" = none := by
  decide

theorem formColor_roundtrip (c : FormColor) : FormColor.parse? c.asStr = some c := by
  cases c <;> rfl

theorem formColor_parse_rejects_invalid :
    FormColor.parse? "pink" = none ∧ FormColor.parse? "GREEN" = none ∧ FormColor.parse? "" = none := by
  decide

theorem highlight_roundtrip (h : Highlight) : Highlight.parse? h.asStr = some h := by
  cases h <;> rfl

theorem hexColor_valid_and_invalid :
    isHexColor "#00aAff" = true ∧
    isHexColor "#123456" = true ∧
    isHexColor "123456" = false ∧
    isHexColor "#12345" = false ∧
    isHexColor "#12345g" = false := by
  decide

theorem normalizeAscii_examples :
    normalizeAscii "  Tere   Maailm  " = "tere maailm" ∧
    normalizeAscii "  ÕPPIMA  ÄRA  " = "õppima ära" ∧
    normalizeAscii "\tKASS\n" = "kass" ∧
    normalizeAscii "   " = "" := by
  decide

theorem isI32String_bounds_verified :
    isI32String "+5" = true ∧
    isI32String "-2147483648" = true ∧
    isI32String "2147483647" = true ∧
    isI32String "2147483648" = false ∧
    isI32String "-2147483649" = false ∧
    isI32String "9999999999999999999" = false ∧
    isI32String "" = false := by
  decide

end EestiSpec
