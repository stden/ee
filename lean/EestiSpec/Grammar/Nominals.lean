import EestiSpec.Core
import EestiSpec.Grammar.Phonology

/-!
# Именная система: 14 падежей, множественное число, краткий иллатив и степени сравнения

Содержит:
- все 14 падежей эстонского языка и их разбиение на 4 группы (3 + 3 + 3 + 5 = 14);
- единственное число с поддержкой краткого иллатива (`majja`, `koju`, `tuppa`, `kätte`);
- множественное число: `de/te`-плюраль, `i`-плюраль (с откатом на `ni-na-ta-ga`), партитив мн. ч.;
- правило последнего слова (*ni-na-ta-ga*) в именной группе `NounPhrase`;
- степени сравнения прилагательных (`algvõrre`, `keskvõrre`, `ülivõrre`: аналитический и `i`-превосходный).
-/

namespace EestiSpec

/-- В эстонском языке нет грамматического рода. -/
abbrev Gender := Unit

inductive Number where
  | sg | pl
  deriving Repr, DecidableEq, BEq

/-- Все 14 падежей эстонского языка. -/
inductive Case where
  -- 3 грамматических падежа
  | nominatiiv | genitiiv | partitiiv
  -- 3 внутренне-местных падежа
  | illatiiv | inessiiv | elatiiv
  -- 3 внешне-местных падежа
  | allatiiv | adessiiv | ablatiiv
  -- 5 прочих семантических падежей
  | translatiiv | terminatiiv | essiiv | abessiiv | komitatiiv
  deriving Repr, DecidableEq, BEq

def Case.all : List Case :=
  [ .nominatiiv, .genitiiv, .partitiiv
  , .illatiiv, .inessiiv, .elatiiv
  , .allatiiv, .adessiiv, .ablatiiv
  , .translatiiv, .terminatiiv, .essiiv, .abessiiv, .komitatiiv ]

theorem case_count_is_fourteen : Case.all.length = 14 := by decide

/-- Классификация 14 падежей эстонского языка. -/
inductive CaseGroup where
  | grammatical | internalLocal | externalLocal | otherSemantic
  deriving Repr, DecidableEq, BEq

def Case.group : Case → CaseGroup
  | .nominatiiv | .genitiiv | .partitiiv => .grammatical
  | .illatiiv   | .inessiiv | .elatiiv   => .internalLocal
  | .allatiiv   | .adessiiv | .ablatiiv  => .externalLocal
  | .translatiiv | .terminatiiv | .essiiv | .abessiiv | .komitatiiv => .otherSemantic

theorem case_groups_partition :
    Case.all.countP (fun c => c.group == .grammatical) = 3 ∧
    Case.all.countP (fun c => c.group == .internalLocal) = 3 ∧
    Case.all.countP (fun c => c.group == .externalLocal) = 3 ∧
    Case.all.countP (fun c => c.group == .otherSemantic) = 5 := by
  decide

/-- Суффикс семантического падежа, присоединяемый к основе генитива (или i-основе). -/
def Case.suffix : Case → Option String
  | .nominatiiv  => none
  | .genitiiv    => none
  | .partitiiv   => none
  | .illatiiv    => some "sse"
  | .inessiiv    => some "s"
  | .elatiiv     => some "st"
  | .allatiiv    => some "le"
  | .adessiiv    => some "l"
  | .ablatiiv    => some "lt"
  | .translatiiv => some "ks"
  | .terminatiiv => some "ni"
  | .essiiv      => some "na"
  | .abessiiv    => some "ta"
  | .komitatiiv  => some "ga"

/-- Правило последнего слова (*ni-na-ta-ga*): определение остаётся в генитиве. -/
def Case.isLastWordOnly : Case → Bool
  | .terminatiiv | .essiiv | .abessiiv | .komitatiiv => true
  | _ => false

/-- Падежи мн. ч., допускающие краткий `i`-плюраль (остальные — только `de/te`-основа). -/
def Case.supportsIPlural : Case → Bool
  | .illatiiv | .inessiiv | .elatiiv
  | .allatiiv | .adessiiv | .ablatiiv
  | .translatiiv => true
  | _ => false

/-- Способ образования генитива множественного числа (`de`/`te`/`e`). -/
inductive PluralGenKind where
  | deSuffix   -- majade, sõprade
  | teSuffix   -- raamatute, uute
  | eSuffix    -- короткая форма (напр. keelte, meeste)
  deriving Repr, DecidableEq, BEq

/-- Способ образования партитива множественного числа (`sid`, `id`, краткий гласный). -/
inductive PluralPartKind where
  | sid        -- majasid (долгий вариант)
  | id         -- raamatuid
  | shortVowel -- maju, uusi, raamatuid (вокальный / i-плюраль)
  deriving Repr, DecidableEq, BEq

/-- Стиль косвенных падежей множественного числа. -/
inductive PluralStyle where
  | deTe     -- продуктивный `de/te`-плюраль от `plGen`
  | iPlural  -- краткий `i`-плюраль (где допустим `Case.supportsIPlural`)
  deriving Repr, DecidableEq, BEq

/-- Существительное с полным набором основ для ед. ч., `de/te`- и `i`-плюраля. -/
structure Noun where
  nomSg       : String
  genSg       : String
  partSg      : String
  plGen       : String
  plGenKind   : PluralGenKind := .deSuffix
  partPl      : String
  partPlKind  : PluralPartKind := .sid
  iPluralStem : Option String := none
  shortIllSg  : Option String := none
  gradation   : GradationKind := .none
  deriving Repr, DecidableEq

/-- Прилагательное с основами ед. и мн. числа. -/
structure Adjective where
  nomSg         : String
  genSg         : String
  partSg        : String
  plGen         : String
  partPl        : String
  iPluralStem   : Option String := none
  nomPlOverride : Option String := none
  deriving Repr, DecidableEq

/-- Склонение существительного в единственном числе (14 падежей). -/
def Noun.declineSg (n : Noun) (c : Case) : String :=
  match c, c.suffix with
  | .nominatiiv, _      => n.nomSg
  | .genitiiv,   _      => n.genSg
  | .partitiiv,  _      => n.partSg
  | _,           some s => n.genSg ++ s
  | _,           none   => n.nomSg

/-- Склонение в ед. ч. с выбором краткого иллатива (`lühike sisseütlev`), если он задан. -/
def Noun.declineSgWithIllative (n : Noun) (preferShortIll : Bool) (c : Case) : String :=
  match c, preferShortIll, n.shortIllSg with
  | .illatiiv, true, some shortForm => shortForm
  | _,         _,    _              => n.declineSg c

/-- Склонение существительного во множественном числе (`de/te` или `i`-плюраль). -/
def Noun.declinePl (n : Noun) (style : PluralStyle) (c : Case) : String :=
  match c, c.suffix with
  | .nominatiiv, _ => n.genSg ++ "d"
  | .genitiiv,   _ => n.plGen
  | .partitiiv,  _ => n.partPl
  | _, some s =>
      match style, c.supportsIPlural, n.iPluralStem with
      | .iPlural, true, some iStem => iStem ++ s
      | _,        _,    _          => n.plGen ++ s
  | _, none => n.genSg ++ "d"

/-- Обобщённое склонение существительного по числу, стилю плюраля и падежу. -/
def Noun.decline (n : Noun) (num : Number) (style : PluralStyle) (c : Case) : String :=
  match num with
  | .sg => n.declineSg c
  | .pl => n.declinePl style c

/-- Склонение прилагательного в единственном числе. -/
def Adjective.declineSg (a : Adjective) (c : Case) : String :=
  match c, c.suffix with
  | .nominatiiv, _      => a.nomSg
  | .genitiiv,   _      => a.genSg
  | .partitiiv,  _      => a.partSg
  | _,           some s => a.genSg ++ s
  | _,           none   => a.nomSg

/-- Склонение прилагательного во множественном числе (`de/te` или `i`-плюраль). -/
def Adjective.declinePl (a : Adjective) (style : PluralStyle) (c : Case) : String :=
  match c, c.suffix with
  | .nominatiiv, _ => a.nomPlOverride.getD (a.genSg ++ "d")
  | .genitiiv,   _ => a.plGen
  | .partitiiv,  _ => a.partPl
  | _, some s =>
      match style, c.supportsIPlural, a.iPluralStem with
      | .iPlural, true, some iStem => iStem ++ s
      | _,        _,    _          => a.plGen ++ s
  | _, none => a.nomPlOverride.getD (a.genSg ++ "d")

/-- Обобщённое склонение прилагательного. -/
def Adjective.decline (a : Adjective) (num : Number) (style : PluralStyle) (c : Case) : String :=
  match num with
  | .sg => a.declineSg c
  | .pl => a.declinePl style c

/-- Именная группа: определения + главное существительное. -/
structure NounPhrase where
  modifiers : List Adjective
  head      : Noun

/-- Склонение именной группы:
    - в падежах *ni-na-ta-ga* определения остаются в генитиве соответствующего числа;
    - в остальных падежах согласуются число, стиль плюраля и падеж. -/
def NounPhrase.decline (np : NounPhrase) (num : Number) (style : PluralStyle) (c : Case) : String :=
  let modCase := if c.isLastWordOnly then Case.genitiiv else c
  let words := np.modifiers.map (fun a => a.decline num style modCase) ++ [np.head.decline num style c]
  String.intercalate " " words

/-! ### Степени сравнения прилагательных (`võrdlusastmed`) -/

inductive ComparisonDegree where
  | algvorre   -- положительная степень
  | keskvorre  -- сравнительная степень (`-m`)
  | ulivorre   -- превосходная степень (`kõige ...` / `-im`)
  deriving Repr, DecidableEq, BEq

/-- Замена конечного `a`/`u` на `e` при образовании сравнительной степени (`vana → vanem`, `pikk → pikem`). -/
def replaceFinalAUWithERev : List Char → List Char
  | 'a' :: rest => 'e' :: rest
  | 'u' :: rest => 'e' :: rest
  | cs          => cs

structure AdjectiveComparison where
  posNom       : String
  posGen       : String
  compOverride : Option String := none
  iSuperlative : Option String := none
  stemVowelToE : Bool := false
  deriving Repr, DecidableEq

def AdjectiveComparison.comparative (a : AdjectiveComparison) : String :=
  match a.compOverride with
  | some override => override
  | none =>
      let stem :=
        if a.stemVowelToE then
          String.ofList (replaceFinalAUWithERev a.posGen.toList.reverse).reverse
        else
          a.posGen
      stem ++ "m"

def AdjectiveComparison.analyticSuperlative (a : AdjectiveComparison) : String :=
  "kõige " ++ a.comparative

def AdjectiveComparison.syntheticSuperlative (a : AdjectiveComparison) : Option String :=
  a.iSuperlative

/-! ### Теоремы именного словоизменения и сравнения -/

theorem semantic_case_from_genitive (n : Noun) (c : Case) (s : String)
    (h : c.suffix = some s) :
    n.declineSg c = n.genSg ++ s := by
  cases c <;> simp [Case.suffix] at h <;> simp [Noun.declineSg, Case.suffix, h]

theorem nomPl_is_genSg_plus_d (n : Noun) (style : PluralStyle) :
    n.declinePl style .nominatiiv = n.genSg ++ "d" := rfl

theorem deTe_semantic_case_from_plGen (n : Noun) (c : Case) (s : String)
    (h : c.suffix = some s) :
    n.declinePl .deTe c = n.plGen ++ s := by
  cases c <;> simp [Case.suffix] at h <;> simp [Noun.declinePl, Case.suffix, h]

theorem iPlural_falls_back_to_plGen_on_ninataga (n : Noun) (c : Case) (s : String)
    (hlast : c.isLastWordOnly = true) (hsuf : c.suffix = some s) :
    n.declinePl .iPlural c = n.plGen ++ s := by
  cases c <;> simp [Case.isLastWordOnly, Case.suffix] at hlast hsuf <;>
    simp [Noun.declinePl, Case.suffix, Case.supportsIPlural, hsuf]

theorem analytic_superlative_uses_comparative (a : AdjectiveComparison) :
    a.analyticSuperlative = "kõige " ++ a.comparative := rfl

theorem regular_comparative_from_genitive (a : AdjectiveComparison)
    (hOv : a.compOverride = none) (hStem : a.stemVowelToE = false) :
    a.comparative = a.posGen ++ "m" := by
  simp [AdjectiveComparison.comparative, hOv, hStem]

-- Лексемы из учебника и тренажёра `#kaanded`
def adjUus : Adjective :=
  { nomSg := "uus", genSg := "uue", partSg := "uut",
    plGen := "uute", partPl := "uusi", iPluralStem := some "uusi" }
def adjVaike : Adjective :=
  { nomSg := "väike", genSg := "väikese", partSg := "väikest",
    plGen := "väikeste", partPl := "väikesi", iPluralStem := some "väikesi" }
def adjPime : Adjective :=
  { nomSg := "pime", genSg := "pimeda", partSg := "pimedat",
    plGen := "pimedate", partPl := "pimedaid", iPluralStem := some "pimedai" }
def adjImelik : Adjective :=
  { nomSg := "imelik", genSg := "imeliku", partSg := "imelikku",
    plGen := "imelike", partPl := "imelikke", iPluralStem := some "imelike" }
def adjHuvitav : Adjective :=
  { nomSg := "huvitav", genSg := "huvitava", partSg := "huvitavat",
    plGen := "huvitavate", partPl := "huvitavaid", iPluralStem := some "huvitavai" }
def adjSee : Adjective :=
  { nomSg := "see", genSg := "selle", partSg := "seda",
    plGen := "nende", partPl := "neid", iPluralStem := some "nei",
    nomPlOverride := some "need" }
def adjKorge : Adjective :=
  { nomSg := "kõrge", genSg := "kõrge", partSg := "kõrget",
    plGen := "kõrgete", partPl := "kõrgeid", iPluralStem := some "kõrgei" }
def adjValge : Adjective :=
  { nomSg := "valge", genSg := "valge", partSg := "valget",
    plGen := "valgete", partPl := "valgeid", iPluralStem := some "valgei" }

def nounMaja : Noun :=
  { nomSg := "maja", genSg := "maja", partSg := "maja",
    plGen := "majade", plGenKind := .deSuffix,
    partPl := "maju", partPlKind := .shortVowel,
    iPluralStem := some "maju", shortIllSg := some "majja" }
def nounKodu : Noun :=
  { nomSg := "kodu", genSg := "kodu", partSg := "kodu",
    plGen := "kodude", plGenKind := .deSuffix,
    partPl := "kodusid", partPlKind := .sid,
    shortIllSg := some "koju" }
def nounTuba : Noun :=
  { nomSg := "tuba", genSg := "toa", partSg := "tuba",
    plGen := "tubade", plGenKind := .deSuffix,
    partPl := "tubasid", partPlKind := .sid,
    shortIllSg := some "tuppa", gradation := .consonantLoss }
def nounKasi : Noun :=
  { nomSg := "käsi", genSg := "käe", partSg := "kätt",
    plGen := "käte", plGenKind := .teSuffix,
    partPl := "käsi", partPlKind := .shortVowel,
    shortIllSg := some "kätte" }
def nounKohvik : Noun :=
  { nomSg := "kohvik", genSg := "kohviku", partSg := "kohvikut",
    plGen := "kohvikute", plGenKind := .teSuffix,
    partPl := "kohvikuid", partPlKind := .id,
    iPluralStem := some "kohvikui" }
def nounTanav : Noun :=
  { nomSg := "tänav", genSg := "tänava", partSg := "tänavat",
    plGen := "tänavate", plGenKind := .teSuffix,
    partPl := "tänavaid", partPlKind := .id,
    iPluralStem := some "tänavai" }
def nounSugulane : Noun :=
  { nomSg := "sugulane", genSg := "sugulase", partSg := "sugulast",
    plGen := "sugulaste", plGenKind := .teSuffix,
    partPl := "sugulasi", partPlKind := .shortVowel,
    iPluralStem := some "sugulasi" }
def nounRaamat : Noun :=
  { nomSg := "raamat", genSg := "raamatu", partSg := "raamatut",
    plGen := "raamatute", plGenKind := .teSuffix,
    partPl := "raamatuid", partPlKind := .id,
    iPluralStem := some "raamatui" }

theorem short_illative_examples_verified :
    nounMaja.declineSgWithIllative true .illatiiv = "majja" ∧
    nounKodu.declineSgWithIllative true .illatiiv = "koju"  ∧
    nounTuba.declineSgWithIllative true .illatiiv = "tuppa" ∧
    nounKasi.declineSgWithIllative true .illatiiv = "kätte" ∧
    nounMaja.declineSgWithIllative false .illatiiv = "majasse" := by
  decide

theorem np_sg_and_pl_examples :
    -- единственное число (`#kaanded` и `grammar/02-prilagatelnoe.md`)
    ({ modifiers := [adjUus], head := nounMaja } : NounPhrase).decline .sg .deTe .inessiiv = "uues majas" ∧
    ({ modifiers := [adjVaike], head := nounKohvik } : NounPhrase).decline .sg .deTe .illatiiv = "väikesesse kohvikusse" ∧
    ({ modifiers := [adjPime], head := nounTanav } : NounPhrase).decline .sg .deTe .adessiiv = "pimedal tänaval" ∧
    ({ modifiers := [adjImelik], head := nounSugulane } : NounPhrase).decline .sg .deTe .komitatiiv = "imeliku sugulasega" ∧
    ({ modifiers := [adjHuvitav], head := nounRaamat } : NounPhrase).decline .sg .deTe .abessiiv = "huvitava raamatuta" ∧
    ({ modifiers := [adjSee, adjKorge, adjValge], head := nounMaja } : NounPhrase).decline .sg .deTe .terminatiiv
      = "selle kõrge valge majani" ∧
    -- множественное число: `de/te`-плюраль, супплетивный `see → need` и правило последнего слова
    adjSee.declinePl .deTe .nominatiiv = "need" ∧
    ({ modifiers := [adjSee], head := nounMaja } : NounPhrase).decline .pl .deTe .nominatiiv = "need majad" ∧
    ({ modifiers := [adjUus], head := nounMaja } : NounPhrase).decline .pl .deTe .nominatiiv = "uued majad" ∧
    ({ modifiers := [adjUus], head := nounMaja } : NounPhrase).decline .pl .deTe .inessiiv = "uutes majades" ∧
    ({ modifiers := [adjUus], head := nounMaja } : NounPhrase).decline .pl .deTe .komitatiiv = "uute majadega" ∧
    ({ modifiers := [adjHuvitav], head := nounRaamat } : NounPhrase).decline .pl .deTe .abessiiv = "huvitavate raamatuteta" ∧
    -- `i`-плюраль и откат к `plGen` на *ni-na-ta-ga*
    ({ modifiers := [adjUus], head := nounMaja } : NounPhrase).decline .pl .iPlural .inessiiv = "uusis majus" ∧
    nounRaamat.declinePl .iPlural .inessiiv = "raamatuis" ∧
    nounRaamat.declinePl .iPlural .elatiiv = "raamatuist" ∧
    nounMaja.declinePl .iPlural .allatiiv = "majule" ∧
    nounMaja.declinePl .iPlural .komitatiiv = "majadega" ∧
    -- партитив множественного числа
    nounMaja.declinePl .deTe .partitiiv = "maju" ∧
    nounRaamat.declinePl .deTe .partitiiv = "raamatuid" ∧
    adjUus.declinePl .deTe .partitiiv = "uusi" := by
  decide

-- Степени сравнения
def cmpUus  : AdjectiveComparison := { posNom := "uus",  posGen := "uue",   iSuperlative := some "uusim" }
def cmpIlus : AdjectiveComparison := { posNom := "ilus", posGen := "ilusa", iSuperlative := some "ilusaim" }
def cmpVana : AdjectiveComparison := { posNom := "vana", posGen := "vana",  iSuperlative := some "vanim", stemVowelToE := true }
def cmpSuur : AdjectiveComparison := { posNom := "suur", posGen := "suure", iSuperlative := some "suurim" }
def cmpHea  : AdjectiveComparison := { posNom := "hea",  posGen := "hea",   compOverride := some "parem", iSuperlative := some "parim" }

theorem comparison_examples_verified :
    cmpUus.comparative = "uuem" ∧ cmpUus.analyticSuperlative = "kõige uuem" ∧ cmpUus.syntheticSuperlative = some "uusim" ∧
    cmpIlus.comparative = "ilusam" ∧ cmpIlus.analyticSuperlative = "kõige ilusam" ∧ cmpIlus.syntheticSuperlative = some "ilusaim" ∧
    cmpVana.comparative = "vanem" ∧ cmpVana.analyticSuperlative = "kõige vanem" ∧ cmpVana.syntheticSuperlative = some "vanim" ∧
    cmpSuur.comparative = "suurem" ∧ cmpSuur.analyticSuperlative = "kõige suurem" ∧ cmpSuur.syntheticSuperlative = some "suurim" ∧
    cmpHea.comparative = "parem" ∧ cmpHea.analyticSuperlative = "kõige parem" ∧ cmpHea.syntheticSuperlative = some "parim" := by
  decide

end EestiSpec
