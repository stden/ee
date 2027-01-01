import EestiSpec.Core
import EestiSpec.Grammar.Phonology
import EestiSpec.Grammar.PronounsAndNumerals

/-!
# Глагольная парадигма: времена, 4 наклонения, залог, супин, деепричастие и фразовые глаголы

Охватывает главы 3–6 учебника (`grammar/03..06`), `frontend/src/lib/lihtminevik.ts`,
`frontend/src/lib/verbForms.ts` и нормативные категории эстонского глагола:
- `olevik`, `lihtminevik` (`s`- и `i`-типы), `täisminevik`, `enneminevik`;
- 4 наклонения: `kindel`, `käskiv` (все 5 слотов), `tingiv` (`-ks`), `kaudne` (`-vat`);
- личный (`isikuline`) и безличный (`umbisikuline`) залоги;
- 5 падежных форм MA-инфинитива (супин: `-ma, -mas, -mast, -maks, -mata`) и деепричастие (`des`, `tes`);
- фразовые глаголы (`ühendverbid`: `aru saama` → `saan aru`).
-/

namespace EestiSpec

inductive Polarity where
  | pos | neg
  deriving Repr, DecidableEq, BEq

inductive Tense where
  | olevik | lihtminevik | taisminevik | enneminevik
  deriving Repr, DecidableEq, BEq

inductive Mood where
  | kindel | kaskiv | tingiv | kaudne
  deriving Repr, DecidableEq, BEq

inductive Voice where
  | isikuline | umbisikuline
  deriving Repr, DecidableEq, BEq

/-- Тип образования простого прошедшего времени (`-s-`, `-s-` с `-is`, или `-i-`). -/
inductive PastStemKind where
  | sPast    -- lugesin/luges, rääkisin/rääkis, vaatasin/vaatas
  | sIsPast  -- andsin/andis, saatsin/saatis, naersin/naeris
  | iPast    -- panin/pani, sain/sai, tulin/tuli, tegin/tegi
  deriving Repr, DecidableEq, BEq

/-- Все 5 личных слотов повелительного наклонения. -/
inductive ImperativeSlot where
  | sg2 | pl1 | pl2 | sg3 | pl3
  deriving Repr, DecidableEq, BEq

/-- Пять падежных форм MA-инфинитива (супин). -/
inductive SupineCase where
  | maIll   -- -ma   (куда? цель)
  | masIn   -- -mas  (где? в процессе)
  | mastEl  -- -mast (откуда? после завершения)
  | maksTr  -- -maks (для того чтобы)
  | mataAb  -- -mata (не делая, без)
  deriving Repr, DecidableEq, BEq

structure VerbLexeme where
  maInf      : String
  daInf      : String
  presStem   : String
  pastStem   : String
  nudPart    : String
  pastKind   : PastStemKind := .sPast
  maStem     : String := ""
  daStem     : String := ""
  impSuffixK : Bool := false
  impPres         : String := ""
  impPresNeg      : String := ""
  impPast         : String := ""
  tudPart         : String := ""
  gerundOverride  : Option String := none
  deriving Repr, DecidableEq

/-- Возвращает основу перед `-ma`, при необходимости отбрасывая суффикс `ma`. -/
def VerbLexeme.effectiveMaStem (v : VerbLexeme) : String :=
  if v.maStem.isEmpty then
    String.ofList (v.maInf.toList.reverse.drop 2).reverse
  else
    v.maStem

/-- Возвращает основу перед `da` или `ta` для деепричастия (`des`, `tes`) и императива мн. ч. -/
def VerbLexeme.effectiveDaStem (v : VerbLexeme) : String :=
  if v.daStem.isEmpty then
    String.ofList (v.daInf.toList.reverse.drop 2).reverse
  else
    v.daStem

def olevikEnding : PersonNum → String
  | .ma => "n" | .sa => "d" | .ta => "b"
  | .me => "me" | .te => "te" | .nad => "vad"

def lihtminevikEnding : PersonNum → String
  | .ma => "sin" | .sa => "sid" | .ta => "s"
  | .me => "sime" | .te => "site" | .nad => "sid"

def lihtminevikSIsEnding : PersonNum → String
  | .ma => "sin" | .sa => "sid" | .ta => "is"
  | .me => "sime" | .te => "site" | .nad => "sid"

def lihtminevikIEnding : PersonNum → String
  | .ma => "in" | .sa => "id" | .ta => "i"
  | .me => "ime" | .te => "ite" | .nad => "id"

def tingivEnding : PersonNum → String
  | .ma => "ksin" | .sa => "ksid" | .ta => "ks"
  | .me => "ksime" | .te => "ksite" | .nad => "ksid"

def olemaPresent : Polarity → PersonNum → String
  | .neg, _    => "ei ole"
  | .pos, .ma  => "olen"
  | .pos, .sa  => "oled"
  | .pos, .ta  => "on"
  | .pos, .me  => "oleme"
  | .pos, .te  => "olete"
  | .pos, .nad => "on"

def olemaPast : Polarity → PersonNum → String
  | .neg, _    => "ei olnud"
  | .pos, .ma  => "olin"
  | .pos, .sa  => "olid"
  | .pos, .ta  => "oli"
  | .pos, .me  => "olime"
  | .pos, .te  => "olite"
  | .pos, .nad => "olid"

def olemaConditional : Polarity → PersonNum → String
  | .neg, _    => "ei oleks"
  | .pos, .ma  => "oleksin"
  | .pos, .sa  => "oleksid"
  | .pos, .ta  => "oleks"
  | .pos, .me  => "oleksime"
  | .pos, .te  => "oleksite"
  | .pos, .nad => "oleksid"

/-- Спряжение в изъявительном наклонении (`kindel kõneviis`). -/
def VerbLexeme.conjugate (v : VerbLexeme) (t : Tense) (pol : Polarity) (p : PersonNum) : String :=
  match t, pol with
  | .olevik,      .pos => v.presStem ++ olevikEnding p
  | .olevik,      .neg => "ei " ++ v.presStem
  | .lihtminevik, .pos =>
      match v.pastKind with
      | .sPast   => v.pastStem ++ lihtminevikEnding p
      | .sIsPast => v.pastStem ++ lihtminevikSIsEnding p
      | .iPast   => v.pastStem ++ lihtminevikIEnding p
  | .lihtminevik, .neg => "ei " ++ v.nudPart
  | .taisminevik, pol  => olemaPresent pol p ++ " " ++ v.nudPart
  | .enneminevik, pol  => olemaPast pol p ++ " " ++ v.nudPart

/-- Повелительное наклонение 2-го лица ед. ч. и запрет. -/
def VerbLexeme.imperative2Sg (v : VerbLexeme) (pol : Polarity) : String :=
  match pol with
  | .pos => v.presStem
  | .neg => "ära " ++ v.presStem

/-- Полная парадигма повелительного наклонения (5 слотов). -/
def VerbLexeme.imperative (v : VerbLexeme) (slot : ImperativeSlot) (pol : Polarity) : String :=
  let stem := v.effectiveDaStem
  let g := if v.impSuffixK then "k" else "g"
  match slot, pol with
  | .sg2, .pos => v.presStem
  | .sg2, .neg => "ära " ++ v.presStem
  | .pl1, .pos => stem ++ g ++ "em"
  | .pl1, .neg => "ärgem " ++ stem ++ g ++ "em"
  | .pl2, .pos => stem ++ g ++ "e"
  | .pl2, .neg => "ärge " ++ stem ++ g ++ "e"
  | .sg3, .pos => stem ++ g ++ "u"
  | .sg3, .neg => "ärgu " ++ stem ++ g ++ "u"
  | .pl3, .pos => stem ++ g ++ "u"
  | .pl3, .neg => "ärgu " ++ stem ++ g ++ "u"

/-- Условное наклонение (`tingiv kõneviis`, `-ks`). -/
def VerbLexeme.conjugateTingiv (v : VerbLexeme) (past : Bool) (pol : Polarity) (p : PersonNum) : String :=
  match past, pol with
  | false, .pos => v.presStem ++ tingivEnding p
  | false, .neg => "ei " ++ v.presStem ++ "ks"
  | true,  pol  => olemaConditional pol p ++ " " ++ v.nudPart

/-- Косвенное наклонение (`kaudne kõneviis`, `-vat`). -/
def VerbLexeme.conjugateKaudne (v : VerbLexeme) (past : Bool) (pol : Polarity) (_p : PersonNum) : String :=
  match past, pol with
  | false, .pos => v.effectiveMaStem ++ "vat"
  | false, .neg => "ei " ++ v.effectiveMaStem ++ "vat"
  | true,  .pos => "olevat " ++ v.nudPart
  | true,  .neg => "ei olevat " ++ v.nudPart

/-- Безличный залог (`umbisikuline tegumood`, не меняется по лицам). -/
def VerbLexeme.conjugateImpersonal (v : VerbLexeme) (t : Tense) (pol : Polarity) (_p : PersonNum) : String :=
  match t, pol with
  | .olevik,      .pos => v.impPres
  | .olevik,      .neg => "ei " ++ v.impPresNeg
  | .lihtminevik, .pos => v.impPast
  | .lihtminevik, .neg => "ei " ++ v.tudPart
  | .taisminevik, .pos => "on " ++ v.tudPart
  | .taisminevik, .neg => "ei ole " ++ v.tudPart
  | .enneminevik, .pos => "oli " ++ v.tudPart
  | .enneminevik, .neg => "ei olnud " ++ v.tudPart

/-- Пять падежных форм MA-инфинитива (супина). -/
def VerbLexeme.supine (v : VerbLexeme) : SupineCase → String
  | .maIll  => v.effectiveMaStem ++ "ma"
  | .masIn  => v.effectiveMaStem ++ "mas"
  | .mastEl => v.effectiveMaStem ++ "mast"
  | .maksTr => v.effectiveMaStem ++ "maks"
  | .mataAb => v.effectiveMaStem ++ "mata"

/-- Деепричастие (`des`-форма: `lugedes`, `vaadates`, `pannes`, `tulles`). -/
def VerbLexeme.gerundDes (v : VerbLexeme) : String :=
  match v.gerundOverride with
  | some override => override
  | none =>
      match v.daInf.toList.reverse with
      | 'a' :: 'n' :: 'n' :: rest => String.ofList ('n' :: 'n' :: rest).reverse ++ "es"
      | 'a' :: 'l' :: 'l' :: rest => String.ofList ('l' :: 'l' :: rest).reverse ++ "es"
      | _ => v.effectiveDaStem ++ (if v.impSuffixK then "tes" else "des")

/-- Фразовый глагол (`ühendverb`: `aru saama` → `aru saada` / `saan aru`). -/
structure PhrasalVerb where
  particle : String
  base     : VerbLexeme
  deriving Repr, DecidableEq

def PhrasalVerb.maInf (pv : PhrasalVerb) : String :=
  pv.particle ++ " " ++ pv.base.maInf

def PhrasalVerb.daInf (pv : PhrasalVerb) : String :=
  pv.particle ++ " " ++ pv.base.daInf

def PhrasalVerb.presentMainClause (pv : PhrasalVerb) (p : PersonNum) : String :=
  pv.base.conjugate .olevik .pos p ++ " " ++ pv.particle

/-! ### Структурные теоремы глагольной морфологии -/

theorem negation_is_person_invariant (v : VerbLexeme) (t : Tense) (p₁ p₂ : PersonNum) :
    v.conjugate t .neg p₁ = v.conjugate t .neg p₂ := by
  cases t <;> rfl

theorem shared_imperative_negation_stem (v : VerbLexeme) (p : PersonNum) :
    v.conjugate .olevik .neg p = "ei " ++ v.imperative2Sg .pos ∧
    v.imperative2Sg .neg = "ära " ++ v.imperative2Sg .pos := by
  exact ⟨rfl, rfl⟩

theorem lihtminevik_sa_equals_nad (v : VerbLexeme) :
    v.conjugate .lihtminevik .pos .sa = v.conjugate .lihtminevik .pos .nad := by
  cases v.pastKind <;> rfl

theorem olema_third_person_syncretism :
    olemaPresent .pos .ta = olemaPresent .pos .nad := rfl

theorem kaudne_is_person_invariant (v : VerbLexeme) (past : Bool) (pol : Polarity) (p₁ p₂ : PersonNum) :
    v.conjugateKaudne past pol p₁ = v.conjugateKaudne past pol p₂ := by
  cases past <;> cases pol <;> rfl

theorem tingiv_neg_is_person_invariant (v : VerbLexeme) (past : Bool) (p₁ p₂ : PersonNum) :
    v.conjugateTingiv past .neg p₁ = v.conjugateTingiv past .neg p₂ := by
  cases past <;> rfl

theorem impersonal_is_person_invariant (v : VerbLexeme) (t : Tense) (pol : Polarity) (p₁ p₂ : PersonNum) :
    v.conjugateImpersonal t pol p₁ = v.conjugateImpersonal t pol p₂ := by
  cases t <;> cases pol <;> rfl

-- Шесть глаголов из учебника (`grammar/03..06`), `sIsPast` (`andma`, `naerma`) и `iPast` (`panema`, `saama`)
def verbLugema : VerbLexeme :=
  { maInf := "lugema", daInf := "lugeda", presStem := "loe", pastStem := "luge", nudPart := "lugenud",
    impPres := "loetakse", impPresNeg := "loeta", impPast := "loeti", tudPart := "loetud" }
def verbRaakima : VerbLexeme :=
  { maInf := "rääkima", daInf := "rääkida", presStem := "räägi", pastStem := "rääki", nudPart := "rääkinud",
    impPres := "räägitakse", impPresNeg := "räägita", impPast := "räägiti", tudPart := "räägitud" }
def verbVaatama : VerbLexeme :=
  { maInf := "vaatama", daInf := "vaadata", presStem := "vaata", pastStem := "vaata", nudPart := "vaadanud",
    impSuffixK := true,
    impPres := "vaadatakse", impPresNeg := "vaadata", impPast := "vaadati", tudPart := "vaadatud" }
def verbPuhkama : VerbLexeme :=
  { maInf := "puhkama", daInf := "puhata", presStem := "puhka", pastStem := "puhka", nudPart := "puhanud",
    impSuffixK := true,
    impPres := "puhatakse", impPresNeg := "puhata", impPast := "puhati", tudPart := "puhatud" }
def verbOppima : VerbLexeme :=
  { maInf := "õppima", daInf := "õppida", presStem := "õpi", pastStem := "õppi", nudPart := "õppinud",
    impPres := "õpitakse", impPresNeg := "õpita", impPast := "õpiti", tudPart := "õpitud" }
def verbKinkima : VerbLexeme :=
  { maInf := "kinkima", daInf := "kinkida", presStem := "kingi", pastStem := "kinki", nudPart := "kinkinud",
    impPres := "kingitakse", impPresNeg := "kingita", impPast := "kingiti", tudPart := "kingitud" }
def verbPanema : VerbLexeme :=
  { maInf := "panema", daInf := "panna", presStem := "pane", pastStem := "pan", nudPart := "pannud",
    pastKind := .iPast,
    impPres := "pannakse", impPresNeg := "panda", impPast := "pandi", tudPart := "pandud" }
def verbSaama : VerbLexeme :=
  { maInf := "saama", daInf := "saada", presStem := "saa", pastStem := "sa", nudPart := "saanud",
    pastKind := .iPast,
    impPres := "saadakse", impPresNeg := "saada", impPast := "saadi", tudPart := "saadud" }
def verbAndma : VerbLexeme :=
  { maInf := "andma", daInf := "anda", presStem := "anna", pastStem := "and", nudPart := "andnud",
    pastKind := .sIsPast,
    impPres := "antakse", impPresNeg := "anta", impPast := "anti", tudPart := "antud" }
def verbNaerma : VerbLexeme :=
  { maInf := "naerma", daInf := "naerda", presStem := "naera", pastStem := "naer", nudPart := "naernud",
    pastKind := .sIsPast,
    impPres := "naerdakse", impPresNeg := "naerda", impPast := "naerdi", tudPart := "naerdud" }

def pvAruSaama : PhrasalVerb := { particle := "aru", base := verbSaama }

theorem phrasal_verb_aru_saama_verified :
    pvAruSaama.maInf = "aru saama" ∧
    pvAruSaama.daInf = "aru saada" ∧
    pvAruSaama.presentMainClause .ma = "saan aru" := by
  decide

theorem supine_suffixes_verified :
    verbLugema.supine .maIll  = "lugema"   ∧
    verbLugema.supine .masIn  = "lugemas"  ∧
    verbLugema.supine .mastEl = "lugemast" ∧
    verbLugema.supine .maksTr = "lugemaks" ∧
    verbLugema.supine .mataAb = "lugemata" ∧
    verbLugema.gerundDes      = "lugedes"  ∧
    verbVaatama.gerundDes     = "vaadates" ∧
    verbPanema.gerundDes      = "pannes" := by
  decide

theorem all_textbook_verbs_have_impersonal :
    let all := [verbLugema, verbRaakima, verbVaatama, verbPuhkama,
                verbOppima, verbKinkima, verbPanema, verbSaama, verbAndma, verbNaerma]
    all.all (fun v =>
      !v.impPres.isEmpty && !v.impPresNeg.isEmpty && !v.impPast.isEmpty && !v.tudPart.isEmpty) = true := by
  decide

theorem textbook_verbs_verified :
    verbLugema.conjugate  .olevik .pos .ma      = "loen"        ∧
    verbLugema.conjugate  .olevik .neg .ta      = "ei loe"      ∧
    verbLugema.conjugate  .lihtminevik .pos .ma = "lugesin"     ∧
    verbLugema.conjugate  .lihtminevik .neg .me = "ei lugenud"  ∧
    verbLugema.imperative2Sg .neg               = "ära loe"     ∧
    verbLugema.imperative .pl1 .pos             = "lugegem"     ∧
    verbLugema.imperative .pl2 .pos             = "lugege"      ∧
    verbLugema.imperative .sg3 .pos             = "lugegu"      ∧
    verbVaatama.imperative .pl2 .pos            = "vaadake"     ∧
    verbLugema.conjugateTingiv false .pos .ma   = "loeksin"     ∧
    verbLugema.conjugateTingiv false .neg .nad  = "ei loeks"    ∧
    verbLugema.conjugateKaudne false .pos .ta   = "lugevat"     ∧
    verbLugema.conjugateImpersonal .olevik .pos .ma      = "loetakse"   ∧
    verbLugema.conjugateImpersonal .olevik .neg .me      = "ei loeta"   ∧
    verbLugema.conjugateImpersonal .lihtminevik .pos .ta = "loeti"      ∧
    verbLugema.conjugateImpersonal .taisminevik .neg .sa = "ei ole loetud" ∧
    verbRaakima.conjugate .olevik .pos .ma      = "räägin"      ∧
    verbRaakima.conjugate .lihtminevik .pos .ta = "rääkis"      ∧
    verbRaakima.conjugate .lihtminevik .neg .sa = "ei rääkinud" ∧
    verbVaatama.conjugate .olevik .pos .nad     = "vaatavad"    ∧
    verbVaatama.conjugate .lihtminevik .neg .ma = "ei vaadanud" ∧
    verbPuhkama.conjugate .olevik .pos .me      = "puhkame"     ∧
    verbPuhkama.conjugate .lihtminevik .neg .te = "ei puhanud"  ∧
    verbOppima.conjugate  .olevik .pos .sa      = "õpid"        ∧
    verbOppima.conjugate  .lihtminevik .pos .me = "õppisime"    ∧
    verbKinkima.conjugate .olevik .pos .ma      = "kingin"      ∧
    verbKinkima.imperative2Sg .pos              = "kingi"       ∧
    verbPanema.conjugate  .lihtminevik .pos .ma = "panin"       ∧
    verbPanema.conjugate  .lihtminevik .pos .ta = "pani"        ∧
    verbSaama.conjugate   .lihtminevik .pos .ma = "sain"        ∧
    verbSaama.conjugate   .lihtminevik .pos .ta = "sai"         ∧
    verbAndma.conjugate   .lihtminevik .pos .ma = "andsin"      ∧
    verbAndma.conjugate   .lihtminevik .pos .sa = "andsid"      ∧
    verbAndma.conjugate   .lihtminevik .pos .ta = "andis"       ∧
    verbNaerma.conjugate  .lihtminevik .pos .ma = "naersin"     ∧
    verbNaerma.conjugate  .lihtminevik .pos .ta = "naeris" := by
  decide

end EestiSpec
