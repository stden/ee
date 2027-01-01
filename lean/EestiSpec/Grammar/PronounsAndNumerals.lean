import EestiSpec.Core
import EestiSpec.Grammar.Nominals

/-!
# Местоимения (личные, указательные, вопросительные) и числительные (`arvsõnad`)

Соответствует `frontend/src/lib/externalCasePronouns.ts` и `frontend/src/lib/numbers.ts`,
а также включает правила порядковых числительных и согласования числительных с существительным.
-/

namespace EestiSpec

/-! ### 1. Личные местоимения -/

inductive PersonNum where
  | ma | sa | ta | me | te | nad
  deriving Repr, DecidableEq, BEq

def PersonNum.all : List PersonNum := [.ma, .sa, .ta, .me, .te, .nad]

def PersonNum.shortNom : PersonNum → String
  | .ma => "ma" | .sa => "sa" | .ta => "ta"
  | .me => "me" | .te => "te" | .nad => "nad"

def PersonNum.longNom : PersonNum → String
  | .ma => "mina" | .sa => "sina" | .ta => "tema"
  | .me => "meie" | .te => "teie" | .nad => "nemad"

def PersonNum.genitiiv : PersonNum → String
  | .ma => "minu" | .sa => "sinu" | .ta => "tema"
  | .me => "meie" | .te => "teie" | .nad => "nende"

def PersonNum.partitiiv : PersonNum → String
  | .ma => "mind" | .sa => "sind" | .ta => "teda"
  | .me => "meid" | .te => "teid" | .nad => "neid"

def PersonNum.allatiiv : PersonNum → String
  | .ma => "mulle" | .sa => "sulle" | .ta => "talle"
  | .me => "meile" | .te => "teile" | .nad => "neile"

def PersonNum.adessiiv : PersonNum → String
  | .ma => "mul" | .sa => "sul" | .ta => "tal"
  | .me => "meil" | .te => "teil" | .nad => "neil"

def PersonNum.ablatiiv : PersonNum → String
  | .ma => "minult" | .sa => "sinult" | .ta => "temalt"
  | .me => "meilt" | .te => "teilt" | .nad => "nendelt"

def PersonNum.komitatiiv : PersonNum → String
  | .ma => "minuga" | .sa => "sinuga" | .ta => "temaga"
  | .me => "meiega" | .te => "teiega" | .nad => "nendega"

def PersonNum.abessiiv : PersonNum → String
  | .ma => "minuta" | .sa => "sinuta" | .ta => "temata"
  | .me => "meieta" | .te => "teieta" | .nad => "nendeta"

/-- Все нормативные варианты (краткие и полные) из `externalCasePronouns.ts`. -/
def PersonNum.acceptedExternalForms (p : PersonNum) : Case → List String
  | .allatiiv =>
      match p with
      | .ma => ["mulle", "minule"] | .sa => ["sulle", "sinule"] | .ta => ["talle", "temale"]
      | .me => ["meile"] | .te => ["teile"] | .nad => ["neile", "nendele"]
  | .adessiiv =>
      match p with
      | .ma => ["mul", "minul"] | .sa => ["sul", "sinul"] | .ta => ["tal", "temal"]
      | .me => ["meil"] | .te => ["teil"] | .nad => ["neil", "nendel"]
  | .ablatiiv =>
      match p with
      | .ma => ["minult", "mult"] | .sa => ["sinult", "sult"] | .ta => ["temalt", "talt"]
      | .me => ["meilt"] | .te => ["teilt"] | .nad => ["nendelt", "neilt"]
  | .komitatiiv =>
      match p with
      | .ma => ["minuga", "muga"] | .sa => ["sinuga", "suga"] | .ta => ["temaga", "taga"]
      | .me => ["meiega"] | .te => ["teiega"] | .nad => ["nendega"]
  | .abessiiv => [p.abessiiv]
  | _ => []

/-! ### 2. Указательные и вопросительные местоимения -/

inductive DemonstrativePronoun where
  | see | need
  deriving Repr, DecidableEq, BEq

def DemonstrativePronoun.acceptedExternalForms (d : DemonstrativePronoun) : Case → List String
  | .allatiiv   => match d with | .see => ["sellele"]        | .need => ["nendele", "neile"]
  | .adessiiv   => match d with | .see => ["sellel", "sel"]  | .need => ["nendel", "neil"]
  | .ablatiiv   => match d with | .see => ["sellelt", "selt"] | .need => ["nendelt", "neilt"]
  | .komitatiiv => match d with | .see => ["sellega", "seega"] | .need => ["nendega"]
  | .abessiiv   => match d with | .see => ["selleta"]        | .need => ["nendeta"]
  | _           => []

inductive InterrogativeWord where
  | kes | mis | kus | kuhu | kust | kellele | kellel | kellelt | kellega | kelleta | miks | millal | kuidas
  deriving Repr, DecidableEq, BEq

def InterrogativeWord.targetCase : InterrogativeWord → Option Case
  | .kes     => some .nominatiiv
  | .mis     => some .nominatiiv
  | .kus     => some .inessiiv
  | .kuhu    => some .illatiiv
  | .kust    => some .elatiiv
  | .kellele => some .allatiiv
  | .kellel  => some .adessiiv
  | .kellelt => some .ablatiiv
  | .kellega => some .komitatiiv
  | .kelleta => some .abessiiv
  | .miks | .millal | .kuidas => none

/-- Все целевые падежи вопросительного слова (местные вопросы покрывают обе серии: внутреннюю и внешнюю). -/
def InterrogativeWord.targetCases : InterrogativeWord → List Case
  | .kus     => [.inessiiv, .adessiiv]
  | .kuhu    => [.illatiiv, .allatiiv]
  | .kust    => [.elatiiv, .ablatiiv]
  | other    => match other.targetCase with | some c => [c] | none => []

theorem local_interrogatives_cover_both_series :
    InterrogativeWord.kus.targetCases = [.inessiiv, .adessiiv] ∧
    InterrogativeWord.kuhu.targetCases = [.illatiiv, .allatiiv] ∧
    InterrogativeWord.kust.targetCases = [.elatiiv, .ablatiiv] := by
  decide

/-! ### 3. Числительные (`0..1000`, без рекурсии — совпадает с `numbers.ts`) -/

def onesWord : Nat → Option String
  | 0 => some "null"
  | 1 => some "üks"
  | 2 => some "kaks"
  | 3 => some "kolm"
  | 4 => some "neli"
  | 5 => some "viis"
  | 6 => some "kuus"
  | 7 => some "seitse"
  | 8 => some "kaheksa"
  | 9 => some "üheksa"
  | _ => none

def teensWord : Nat → Option String
  | 10 => some "kümme"
  | 11 => some "üksteist"
  | 12 => some "kaksteist"
  | 13 => some "kolmteist"
  | 14 => some "neliteist"
  | 15 => some "viisteist"
  | 16 => some "kuusteist"
  | 17 => some "seitseteist"
  | 18 => some "kaheksateist"
  | 19 => some "üheksateist"
  | _  => none

def under100 (n : Nat) : Option String :=
  if n < 10 then onesWord n
  else if n < 20 then teensWord n
  else if n < 100 then
    match onesWord (n / 10) with
    | none => none
    | some t =>
        let tens := t ++ "kümmend"
        let rem := n % 10
        if rem == 0 then some tens
        else
          match onesWord rem with
          | none => none
          | some o => some (tens ++ " " ++ o)
  else none

def numberToEstonian (n : Nat) : Option String :=
  if n > 1000 then none
  else if n == 1000 then some "tuhat"
  else if n < 100 then under100 n
  else
    let h := n / 100
    let prefix? :=
      if h == 1 then some "sada"
      else
        match onesWord h with
        | none => none
        | some hw => some (hw ++ "sada")
    match prefix? with
    | none => none
    | some p =>
        let rem := n % 100
        if rem == 0 then some p
        else
          match under100 rem with
          | none => none
          | some r => some (p ++ " " ++ r)

theorem numberToEstonian_out_of_range (n : Nat) (h : n > 1000) :
    numberToEstonian n = none := by
  simp [numberToEstonian, h]

theorem numberToEstonian_pool_examples :
    numberToEstonian 0    = some "null" ∧
    numberToEstonian 1    = some "üks" ∧
    numberToEstonian 2    = some "kaks" ∧
    numberToEstonian 10   = some "kümme" ∧
    numberToEstonian 11   = some "üksteist" ∧
    numberToEstonian 19   = some "üheksateist" ∧
    numberToEstonian 20   = some "kakskümmend" ∧
    numberToEstonian 21   = some "kakskümmend üks" ∧
    numberToEstonian 34   = some "kolmkümmend neli" ∧
    numberToEstonian 42   = some "nelikümmend kaks" ∧
    numberToEstonian 99   = some "üheksakümmend üheksa" ∧
    numberToEstonian 100  = some "sada" ∧
    numberToEstonian 101  = some "sada üks" ∧
    numberToEstonian 150  = some "sada viiskümmend" ∧
    numberToEstonian 200  = some "kakssada" ∧
    numberToEstonian 365  = some "kolmsada kuuskümmend viis" ∧
    numberToEstonian 999  = some "üheksasada üheksakümmend üheksa" ∧
    numberToEstonian 1000 = some "tuhat" := by
  decide

/-- Порядковые числительные `1..10` в именительном падеже ед. ч. -/
def ordinalSg : Nat → Option String
  | 1  => some "esimene"
  | 2  => some "teine"
  | 3  => some "kolmas"
  | 4  => some "neljas"
  | 5  => some "viies"
  | 6  => some "kuues"
  | 7  => some "seitsmes"
  | 8  => some "kaheksas"
  | 9  => some "üheksas"
  | 10 => some "kümnes"
  | _  => none

/-- Падеж существительного при количественном числительном:
    в номинативе после `1` стоит номинатив ед. ч., после любого другого числа — партитив ед. ч.! -/
def numeralNounCase (n : Nat) (phraseCase : Case) : Case :=
  match phraseCase with
  | .nominatiiv => if n == 1 then .nominatiiv else .partitiiv
  | other       => other

/-- Падеж самого числительного: в *ni-na-ta-ga* оно стоит в генитиве (последнее слово). -/
def numeralModifierCase (phraseCase : Case) : Case :=
  if phraseCase.isLastWordOnly then .genitiiv else phraseCase

theorem numeral_one_governs_nominative_sg :
    numeralNounCase 1 .nominatiiv = .nominatiiv := rfl

theorem numeral_other_governs_partitive_sg (n : Nat) (h : n ≠ 1) :
    numeralNounCase n .nominatiiv = .partitiiv := by
  simp [numeralNounCase, h]

theorem numeralModifierCase_ninataga (c : Case) (h : c.isLastWordOnly = true) :
    numeralModifierCase c = .genitiiv := by
  simp [numeralModifierCase, h]

theorem numeral_agreement_examples :
    ("üks" ++ " " ++ nounRaamat.declineSg (numeralNounCase 1 .nominatiiv)) = "üks raamat" ∧
    ("kaks" ++ " " ++ nounRaamat.declineSg (numeralNounCase 2 .nominatiiv)) = "kaks raamatut" ∧
    ("viis" ++ " " ++ nounMaja.declineSg (numeralNounCase 5 .nominatiiv)) = "viis maja" ∧
    numeralModifierCase .komitatiiv = .genitiiv ∧
    ("kahe" ++ " " ++ nounRaamat.declineSg (numeralNounCase 2 .komitatiiv)) = "kahe raamatuga" := by
  decide

end EestiSpec
