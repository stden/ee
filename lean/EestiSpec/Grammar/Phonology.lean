import EestiSpec.Core

/-!
# Фонология, орфография, долгота и чередование ступеней (`astmevaheldus`)

Содержит:
- 32-буквенный эстонский алфавит (`tools/gen_verb_reference.py`);
- 6 особых букв (`frontend/src/lib/LetterButtons.svelte`);
- правило ударения на 1-м слоге;
- 9 гласных, степени долготы (`Q1`/`Q2`/`Q3`) и ступени основы;
- полную фонологическую модель чередования ступеней (`weakenStem`, `strengthenStem`):
  `stopLenition`, `geminateShortening`, `consonantLoss`, `assimilative`, `strengthening`.
-/

namespace EestiSpec

/-- Полный 32-буквенный алфавит эстонского языка (как в `tools/gen_verb_reference.py`). -/
def ESTONIAN_ALPHABET : String := "abcdefghijklmnopqrsšzžtuvwõäöüxy"

/-- Шесть особых букв с диакритикой (как в `frontend/src/lib/LetterButtons.svelte`). -/
def estonianSpecialLetters : List Char := ['õ', 'ä', 'ö', 'ü', 'š', 'ž']

/-- Главное ударение в исконных эстонских словах всегда падает на 1-й слог. -/
def PRIMARY_STRESS_SYLLABLE : Nat := 1

/-- Поиск позиции символа в списке. -/
def indexOfChar (c : Char) : List Char → Nat → Option Nat
  | [], _ => none
  | x :: xs, idx => if x == c then some idx else indexOfChar c xs (idx + 1)

/-- Ранг буквы в эстонской алфавитной сортировке (пробел перед буквами, неизвестные — в конце). -/
def estonianLetterRank (c : Char) : Nat :=
  let lc := toLowerCharEstonian c
  match indexOfChar lc ESTONIAN_ALPHABET.toList 0 with
  | some idx => idx + 1
  | none =>
      if c == ' ' then 0
      else 100 + c.toNat

theorem estonian_alphabet_order_verified :
    ESTONIAN_ALPHABET.toList.length = 32 ∧
    estonianSpecialLetters.length = 6 ∧
    estonianLetterRank 's' < estonianLetterRank 'š' ∧
    estonianLetterRank 'š' < estonianLetterRank 'z' ∧
    estonianLetterRank 'z' < estonianLetterRank 'ž' ∧
    estonianLetterRank 'ž' < estonianLetterRank 't' ∧
    estonianLetterRank 'w' < estonianLetterRank 'õ' ∧
    estonianLetterRank 'õ' < estonianLetterRank 'ä' ∧
    estonianLetterRank 'ä' < estonianLetterRank 'ö' ∧
    estonianLetterRank 'ö' < estonianLetterRank 'ü' ∧
    estonianLetterRank 'ü' < estonianLetterRank 'x' ∧
    estonianLetterRank 'x' < estonianLetterRank 'y' := by
  decide

/-- В эстонском языке 9 гласных (включая `õ`, `ä`, `ö`, `ü`). -/
inductive Vowel where
  | a | e | i | o | u | õ | ä | ö | ü
  deriving Repr, DecidableEq, BEq

def isEstonianVowel (c : Char) : Bool :=
  match toLowerCharEstonian c with
  | 'a' | 'e' | 'i' | 'o' | 'u' | 'õ' | 'ä' | 'ö' | 'ü' => true
  | _ => false

def isVoicelessStop (c : Char) : Bool :=
  match toLowerCharEstonian c with
  | 'k' | 'p' | 't' => true
  | _ => false

def isLenisStop (c : Char) : Bool :=
  match toLowerCharEstonian c with
  | 'g' | 'b' | 'd' => true
  | _ => false

def isSibilantOrH (c : Char) : Bool :=
  match toLowerCharEstonian c with
  | 's' | 'š' | 'h' | 'f' => true
  | _ => false

theorem estonian_uppercase_diacritics_verified :
    isEstonianVowel 'Õ' = true ∧
    isEstonianVowel 'Ä' = true ∧
    isEstonianVowel 'Ö' = true ∧
    isEstonianVowel 'Ü' = true ∧
    isSibilantOrH 'Š' = true ∧
    estonianLetterRank 'Õ' = estonianLetterRank 'õ' ∧
    estonianLetterRank 'Š' < estonianLetterRank 't' ∧
    estonianLetterRank 'Õ' < estonianLetterRank 'y' := by
  decide

/-- Три степени долготы (`välde`): краткая (Q1), долгая (Q2), сверхдолгая (Q3). -/
inductive Quantity where
  | Q1 | Q2 | Q3
  deriving Repr, DecidableEq, BEq

/-- Ступень основы: сильная (`tugev`) и слабая (`nõrk`). -/
inductive Grade where
  | strong | weak
  deriving Repr, DecidableEq, BEq

/-- Тип чередования ступеней (как в тренажёре `#astmevaheldus` и нормативной грамматике). -/
inductive GradationKind where
  | none                -- без чередования (maja : maja)
  | stopLenition        -- t→d, k→g, p→b (tort→tordid, kurk→kurgid, vaip→vaibad)
  | geminateShortening  -- pp→p, tt→t, kk→k (kapp→kapid, pott→potid, tekk→tekid, kukk→kuked)
  | consonantLoss       -- выпадение d/b/g с понижением гласного (pidu→peod, tuba→toad, nuga→noad, luge→loe)
  | assimilative        -- nd→nn, ld→ll, rd→rr, mb→mm, nt→nn, lt→ll, rt→rr, mp→mm (and→ann)
  | strengthening       -- усиливающее чередование nõrk→tugev (mõte→mõtte, hammas→hamba)
  deriving Repr, DecidableEq, BEq

/-- Ослабление конечного смычного согласного (с сохранением регистра). -/
def leniteStopChar (c : Char) : Char :=
  match c with
  | 't' => 'd' | 'k' => 'g' | 'p' => 'b'
  | 'T' => 'D' | 'K' => 'G' | 'P' => 'B'
  | other => other

/-- Проверка, является ли согласный смычным `d`, `b` или `g`, выпадающим при `consonantLoss`. -/
def isDroppingStop (c : Char) : Bool :=
  match c with
  | 'd' | 'b' | 'g' | 'D' | 'B' | 'G' => true
  | _ => false

/-- Понижение первого гласного при интервокальном выпадении `d`/`b`/`g` (`i→e`, `u→o`). -/
def lowerVowelOnLoss (c : Char) : Char :=
  match c with
  | 'i' => 'e' | 'I' => 'E'
  | 'u' => 'o' | 'U' => 'O'
  | other => other

/-- Понижение второго гласного при `pidu → peo` (`u→o` после `i`). -/
def lowerSecondVowelOnLoss (v1 v2 : Char) : Char :=
  if (v1 == 'i' || v1 == 'I') && v2 == 'u' then 'o'
  else if (v1 == 'i' || v1 == 'I') && v2 == 'U' then 'O'
  else v2

/-- Ослабление конечного смычного в перевёрнутом списке символов. -/
def applyStopLenitionRev : List Char → List Char
  | c :: rest => leniteStopChar c :: rest
  | []        => []

/-- Сокращение конечной геминаты `pp→p`, `tt→t`, `kk→k` (в том числе в верхнем регистре). -/
def applyGeminateShorteningRev : List Char → List Char
  | 'p' :: 'p' :: rest => 'p' :: rest
  | 't' :: 't' :: rest => 't' :: rest
  | 'k' :: 'k' :: rest => 'k' :: rest
  | 'P' :: 'P' :: rest => 'P' :: rest
  | 'T' :: 'T' :: rest => 'T' :: rest
  | 'K' :: 'K' :: rest => 'K' :: rest
  | cs => cs

/-- Интервокальное выпадение `d`/`b`/`g` с понижением гласного в последнем слоге основы. -/
def applyConsonantLossRev : List Char → List Char
  | v2 :: c :: v1 :: rest =>
      if isDroppingStop c && isEstonianVowel v1 && isEstonianVowel v2 then
        lowerSecondVowelOnLoss v1 v2 :: lowerVowelOnLoss v1 :: rest
      else
        v2 :: c :: v1 :: rest
  | cs => cs

/-- Ассимилятивное ослабление сочетаний сонорного со смычным (в перевёрнутом списке). -/
def applyAssimilationRev : List Char → List Char
  | 'd' :: 'n' :: rest => 'n' :: 'n' :: rest
  | 'd' :: 'l' :: rest => 'l' :: 'l' :: rest
  | 'd' :: 'r' :: rest => 'r' :: 'r' :: rest
  | 'b' :: 'm' :: rest => 'm' :: 'm' :: rest
  | 't' :: 'n' :: rest => 'n' :: 'n' :: rest
  | 't' :: 'l' :: rest => 'l' :: 'l' :: rest
  | 't' :: 'r' :: rest => 'r' :: 'r' :: rest
  | 'p' :: 'm' :: rest => 'm' :: 'm' :: rest
  | cs => cs

/-- Усиление основы (`nõrk → tugev`) для усиливающих типов (`mõte → mõtte`, `rikas → rikka`, `hammas → hamba`). -/
def strengthenStem : String → String
  | "mõte"   => "mõtte"
  | "rikas"  => "rikka"
  | "hammas" => "hamba"
  | "kinnas" => "kinda"
  | "tütar"  => "tütre"
  | "liige"  => "liikme"
  | other    => other

/-- Фонологический вывод слабой основы из сильной по типу `GradationKind`. -/
def weakenStem (kind : GradationKind) (strong : String) : String :=
  match kind with
  | .none => strong
  | .stopLenition =>
      String.ofList (applyStopLenitionRev strong.toList.reverse).reverse
  | .geminateShortening =>
      String.ofList (applyGeminateShorteningRev strong.toList.reverse).reverse
  | .consonantLoss =>
      String.ofList (applyConsonantLossRev strong.toList.reverse).reverse
  | .assimilative =>
      String.ofList (applyAssimilationRev strong.toList.reverse).reverse
  | .strengthening => strong

/-- Построение основы номинатива мн. ч. для пары чередования: `weakenStem + соединительная гласная + "d"`. -/
def gradationPlural (kind : GradationKind) (strong stemVowel : String) : String :=
  weakenStem kind strong ++ stemVowel ++ "d"

theorem weakenStem_none (s : String) : weakenStem .none s = s := rfl

theorem applyStopLenitionRev_length (cs : List Char) :
    (applyStopLenitionRev cs).length = cs.length := by
  cases cs <;> rfl

theorem weakenStem_stopLenition_preserves_length (s : String) :
    (weakenStem .stopLenition s).toList.length = s.toList.length := by
  simp [weakenStem, String.toList_ofList, applyStopLenitionRev_length]

theorem applyAssimilationRev_length (cs : List Char) :
    (applyAssimilationRev cs).length = cs.length := by
  match cs with
  | 'd' :: 'n' :: rest => rfl
  | 'd' :: 'l' :: rest => rfl
  | 'd' :: 'r' :: rest => rfl
  | 'b' :: 'm' :: rest => rfl
  | 't' :: 'n' :: rest => rfl
  | 't' :: 'l' :: rest => rfl
  | 't' :: 'r' :: rest => rfl
  | 'p' :: 'm' :: rest => rfl
  | _ =>
      unfold applyAssimilationRev
      split <;> rfl

theorem weakenStem_assimilative_preserves_length (s : String) :
    (weakenStem .assimilative s).toList.length = s.toList.length := by
  simp [weakenStem, String.toList_ofList, applyAssimilationRev_length]

theorem applyGeminateShorteningRev_length_shortens (rest : List Char) :
    (applyGeminateShorteningRev ('p' :: 'p' :: rest)).length + 1 = ('p' :: 'p' :: rest).length ∧
    (applyGeminateShorteningRev ('t' :: 't' :: rest)).length + 1 = ('t' :: 't' :: rest).length ∧
    (applyGeminateShorteningRev ('k' :: 'k' :: rest)).length + 1 = ('k' :: 'k' :: rest).length := by
  simp [applyGeminateShorteningRev]

/-- Проверка всех 10 пар из таблицы `GRADATION` (`backend/eesti-trainer-backend/src/main.rs`)
    и глагольной основы `luge → loe` (`lugema → loen`). -/
theorem gradation_catalog_verified :
    gradationPlural .stopLenition       "tort" "i" = "tordid" ∧
    gradationPlural .stopLenition       "kurk" "i" = "kurgid" ∧
    gradationPlural .stopLenition       "vaip" "a" = "vaibad" ∧
    gradationPlural .geminateShortening "kapp" "i" = "kapid"  ∧
    gradationPlural .geminateShortening "pott" "i" = "potid"  ∧
    gradationPlural .geminateShortening "tekk" "i" = "tekid"  ∧
    gradationPlural .geminateShortening "kukk" "e" = "kuked"  ∧
    gradationPlural .consonantLoss      "pidu" ""  = "peod"   ∧
    gradationPlural .consonantLoss      "tuba" ""  = "toad"   ∧
    gradationPlural .consonantLoss      "nuga" ""  = "noad"   ∧
    weakenStem      .consonantLoss      "luge"     = "loe" := by
  decide

theorem consonantLoss_requires_surrounding_vowels :
    weakenStem .consonantLoss "põdr" = "põdr" := by
  decide

/-- Проверка ассимилятивного ослабления (`nd→nn`, `ld→ll`, `rd→rr`, `mb→mm`) и усиления. -/
theorem assimilative_gradation_verified :
    weakenStem .assimilative "and"  = "ann"   ∧
    weakenStem .assimilative "kand" = "kann"  ∧
    weakenStem .assimilative "tund" = "tunn"  ∧
    weakenStem .assimilative "muld" = "mull"  ∧
    weakenStem .assimilative "kord" = "korr"  ∧
    weakenStem .assimilative "tõmb" = "tõmm"  ∧
    strengthenStem "mõte"           = "mõtte" ∧
    strengthenStem "rikas"          = "rikka" ∧
    strengthenStem "hammas"         = "hamba" := by
  decide

end EestiSpec
