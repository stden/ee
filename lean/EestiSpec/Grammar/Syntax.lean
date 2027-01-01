import EestiSpec.Core
import EestiSpec.Grammar.Nominals
import EestiSpec.Grammar.PronounsAndNumerals
import EestiSpec.Grammar.Verbs

/-!
# Синтаксис эстонского языка

Содержит:
- управление инфинитивами `MA` vs `DA` (`MaDaInfographic.svelte`, `maDaPictureItems.ts`, `meeldibItems.ts`);
- управление внешне-местными падежами `-le / -l / -lt` (`externalCaseQuestions.ts`);
- полное правило падежа прямого дополнения (`sihitis`) с учётом числа, отрицания, аспекта, наклонения и залога;
- конструкции `mulle meeldib`, обладания (`mul on` / `mul ei ole`), экзистенциальное предложение;
- общие вопросы `Kas ...?` без инверсии, отрицательное согласование (`NegativeConcord`), порядок слов V2 и союзы.
-/

namespace EestiSpec

/-! ### 1. Управление инфинитивами (`MA` vs `DA`) -/

inductive InfinitiveKind where
  | maInf | daInf
  deriving Repr, DecidableEq, BEq

def VerbLexeme.infinitive (v : VerbLexeme) : InfinitiveKind → String
  | .maInf => v.maInf
  | .daInf => v.daInf

/-- Глаголы и предикативы, требующие MA- или DA-инфинитив (из `MaDaInfographic.svelte`). -/
inductive InfinitiveTrigger where
  | pidama   -- pean töötama (MA)
  | hakkama  -- hakkan kirjutama (MA)
  | minema   -- lähen mängima (MA)
  | tulema   -- tulen õppima (MA)
  | tahtma   -- tahan töötada (DA)
  | oskama   -- oskan kirjutada (DA)
  | saama    -- saan aidata (DA)
  | voima    -- võin küsida (DA)
  | meeldima -- meeldib lugeda (DA)
  | onVaja   -- mul on vaja minna (DA!)
  | tuleb    -- mul tuleb minna (DA!)
  deriving Repr, DecidableEq, BEq

def requiredInfinitive : InfinitiveTrigger → InfinitiveKind
  | .pidama | .hakkama | .minema | .tulema => .maInf
  | .tahtma | .oskama | .saama | .voima | .meeldima | .onVaja | .tuleb => .daInf

/-- Важное исключение из `MaDaInfographic.svelte`:
    обязанность с `pidama` требует `MA`, а с `on vaja` и `tuleb` — `DA`. -/
theorem obligation_pean_vs_onVaja_tuleb :
    requiredInfinitive .pidama = .maInf ∧
    requiredInfinitive .onVaja = .daInf ∧
    requiredInfinitive .tuleb  = .daInf := by
  decide

theorem ma_da_infographic_examples_verified :
    verbRaakima.infinitive (requiredInfinitive .pidama)   = "rääkima" ∧
    verbLugema.infinitive  (requiredInfinitive .hakkama)  = "lugema"  ∧
    verbVaatama.infinitive (requiredInfinitive .tahtma)   = "vaadata" ∧
    verbLugema.infinitive  (requiredInfinitive .meeldima) = "lugeda"  ∧
    verbRaakima.infinitive (requiredInfinitive .oskama)   = "rääkida" := by
  decide

/-! ### 2. Управление внешне-местными падежами (`-le / -l / -lt`) -/

inductive ExternalCaseRole where
  | recipientOrTarget  -- кому? куда? (kellele? → -le)
  | possessorOrSurface -- у кого? на чём? (kellel? → -l)
  | sourceOrAskedFrom  -- от кого? у кого спросить? (kellelt? → -lt)
  deriving Repr, DecidableEq, BEq

def externalCaseForRole : ExternalCaseRole → Case
  | .recipientOrTarget  => .allatiiv
  | .possessorOrSurface => .adessiiv
  | .sourceOrAskedFrom  => .ablatiiv

theorem external_case_roles_distinct :
    externalCaseForRole .recipientOrTarget ≠ externalCaseForRole .possessorOrSurface ∧
    externalCaseForRole .possessorOrSurface ≠ externalCaseForRole .sourceOrAskedFrom ∧
    externalCaseForRole .recipientOrTarget ≠ externalCaseForRole .sourceOrAskedFrom := by
  decide

/-! ### 3. Падеж прямого дополнения (`sihitis`) -/

inductive Aspect where
  | partialAction | totalAction
  deriving Repr, DecidableEq, BEq

/-- Полное правило выбора падежа прямого дополнения в эстонском языке. -/
def objectCase (num : Number) (pol : Polarity) (mood : Mood) (asp : Aspect) (voice : Voice) : Case :=
  match pol, asp, num, mood, voice with
  | .neg, _,              _,   _,       _             => .partitiiv
  | .pos, .partialAction, _,   _,       _             => .partitiiv
  | .pos, .totalAction,   .pl, _,       _             => .nominatiiv
  | .pos, .totalAction,   .sg, .kaskiv, _             => .nominatiiv
  | .pos, .totalAction,   .sg, _,       .umbisikuline => .nominatiiv
  | .pos, .totalAction,   .sg, _,       .isikuline    => .genitiiv

/-- Совместимая проекция для единственного числа в личном залоге. -/
def objectCaseSg (pol : Polarity) (mood : Mood) (asp : Aspect) : Case :=
  objectCase .sg pol mood asp .isikuline

theorem negation_forces_partitive (mood : Mood) (asp : Aspect) :
    objectCaseSg .neg mood asp = .partitiiv := rfl

theorem negation_always_forces_partitive (num : Number) (mood : Mood) (asp : Aspect) (voice : Voice) :
    objectCase num .neg mood asp voice = .partitiiv := rfl

theorem plural_total_object_is_nominative (mood : Mood) (voice : Voice) :
    objectCase .pl .pos mood .totalAction voice = .nominatiiv := rfl

theorem impersonal_total_object_is_nominative (num : Number) (mood : Mood) :
    objectCase num .pos mood .totalAction .umbisikuline = .nominatiiv := by
  cases num <;> cases mood <;> rfl

/-! ### 4. Конструкции предложения, вопросы, отрицательное согласование и союзы -/

def meeldibClause (p : PersonNum) (pol : Polarity) (v : VerbLexeme) : String :=
  let verb := match pol with | .pos => "meeldib" | .neg => "ei meeldi"
  p.allatiiv ++ " " ++ verb ++ " " ++ v.infinitive .daInf

def possessionClause (owner : PersonNum) (pol : Polarity) (thing : Noun) : String :=
  match pol with
  | .pos => owner.adessiiv ++ " on " ++ thing.declineSg .nominatiiv
  | .neg => owner.adessiiv ++ " ei ole " ++ thing.declineSg .partitiiv

/-- Обладание неисчисляемым существительным (`Mul on raha / aega`). -/
def possessionClauseMass (owner : PersonNum) (pol : Polarity) (thing : Noun) : String :=
  match pol with
  | .pos => owner.adessiiv ++ " on " ++ thing.declineSg .partitiiv
  | .neg => owner.adessiiv ++ " ei ole " ++ thing.declineSg .partitiiv

def existentialClause (location : String) (pol : Polarity) (thing : Noun) : String :=
  match pol with
  | .pos => location ++ " on " ++ thing.declineSg .nominatiiv
  | .neg => location ++ " ei ole " ++ thing.declineSg .partitiiv

/-- Экзистенциальное предложение с неисчисляемым существительным (`Laual on vett`). -/
def existentialClauseMass (location : String) (pol : Polarity) (thing : Noun) : String :=
  match pol with
  | .pos => location ++ " on " ++ thing.declineSg .partitiiv
  | .neg => location ++ " ei ole " ++ thing.declineSg .partitiiv

/-- Тотальный объект с числительным `n ≥ 2` (`Ma ostsin kaks raamatut`):
    числительное стоит в номинативе, существительное — в партитиве ед. ч. -/
def numeralTotalObjectCase (n : Nat) : Case × Case :=
  if n == 1 then (.genitiiv, .genitiiv) else (.nominatiiv, .partitiiv)

/-- Тотальный объект ед. ч. при безличном предикативе (`Mul on vaja osta raamat`). -/
def impersonalModalObjectCase (pol : Polarity) (asp : Aspect) : Case :=
  match pol, asp with
  | .neg, _              => .partitiiv
  | .pos, .partialAction => .partitiiv
  | .pos, .totalAction   => .nominatiiv

/-- Понижает регистр первой буквы предложения для корректного `Kas ...?`. -/
def decapitalizeFirst (s : String) : String :=
  match s.toList with
  | [] => ""
  | c :: cs => String.ofList (toLowerCharEstonian c :: cs)

/-- Общий вопрос `Kas ...?`: сохраняет прямой порядок слов без инверсии и понижает 1-ю букву. -/
def yesNoQuestion (statement : String) : String :=
  "Kas " ++ decapitalizeFirst statement ++ "?"

theorem yesNoQuestion_normalizes_initial_cap :
    yesNoQuestion "Sa loed" = "Kas sa loed?" ∧
    yesNoQuestion "Õpilane loeb" = "Kas õpilane loeb?" := by
  decide

/-- Отрицательное согласование: слова `kunagi`, `keegi`, `miski`, `kusagil` требуют `ei`. -/
inductive NegativePolarityWord where
  | kunagi | keegi | miski | kusagil
  deriving Repr, DecidableEq, BEq

structure NegativeConcord where
  verbPolarity : Polarity
  negWord      : NegativePolarityWord
  must_be_neg  : verbPolarity = .neg

/-- Порядок слов V2 в простом повествовательном главном предложении. -/
structure V2Clause where
  prefield    : String
  finiteVerb  : String
  rest        : List String
  v2_nonempty : NonEmptyTrimmed prefield ∧ NonEmptyTrimmed finiteVerb

inductive SubordinateConjunction where
  | kui | et | sest | kuigi | kuna
  deriving Repr, DecidableEq, BEq

inductive CoordinateConjunction where
  | ja | ning | ega | voi | aga
  deriving Repr, DecidableEq, BEq

structure SubordinateClause where
  conjunction : SubordinateConjunction
  body        : String
  nonempty    : NonEmptyTrimmed body

theorem syntax_examples :
    meeldibClause .ma .pos verbLugema = "mulle meeldib lugeda" ∧
    possessionClause .ma .pos nounRaamat = "mul on raamat" ∧
    possessionClause .ma .neg nounRaamat = "mul ei ole raamatut" ∧
    possessionClauseMass .ma .pos nounRaamat = "mul on raamatut" ∧
    existentialClause "Laual" .pos nounRaamat = "Laual on raamat" ∧
    existentialClause "Laual" .neg nounRaamat = "Laual ei ole raamatut" ∧
    existentialClauseMass "Laual" .pos nounRaamat = "Laual on raamatut" ∧
    numeralTotalObjectCase 2 = (.nominatiiv, .partitiiv) ∧
    impersonalModalObjectCase .pos .totalAction = .nominatiiv ∧
    yesNoQuestion "Sa loed" = "Kas sa loed?" := by
  decide

end EestiSpec
