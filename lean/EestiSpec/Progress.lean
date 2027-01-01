import EestiSpec.Core

/-!
# Автомат прогресса ученика, журнал ответов и приоритизация очереди

Соответствует `UPSERT_ANSWER`, `ProgressSubmission::parse`, `GET /answers`
в `backend/eesti-trainer-backend/src/main.rs` и `frontend/src/lib/quiz.ts`.
-/

namespace EestiSpec

/-- Временная метка в секундах UTC (эпоха Unix). -/
abbrev Timestamp := Nat

/-- Строка таблицы `word_progress`. -/
structure Progress where
  word           : String
  correctCount   : Nat
  wrongCount     : Nat
  streak         : Nat
  lastCorrectAt  : Option Timestamp
  lastAnsweredAt : Timestamp
  deriving Repr, DecidableEq

/-- Строка таблицы `answers`. -/
structure AnswerRecord where
  word       : String
  answer     : String
  correct    : Bool
  answeredAt : Timestamp
  deriving Repr, DecidableEq

/-- Валидированный ввод для `POST /progress`. -/
structure ValidSubmission where
  word          : String
  answer        : String
  correct       : Bool
  word_nonempty : NonEmptyTrimmed word
  word_bounded  : word.length ≤ MAX_WORD_CHARS
  ans_bounded   : answer.length ≤ MAX_ANSWER_CHARS

/-- Чистая модель `UPSERT_ANSWER` из PostgreSQL. -/
def applyAnswer (prev : Option Progress) (sub : ValidSubmission) (now : Timestamp) : Progress :=
  match prev with
  | none =>
      if sub.correct then
        { word := sub.word, correctCount := 1, wrongCount := 0, streak := 1,
          lastCorrectAt := some now, lastAnsweredAt := now }
      else
        { word := sub.word, correctCount := 0, wrongCount := 1, streak := 0,
          lastCorrectAt := none, lastAnsweredAt := now }
  | some p =>
      if sub.correct then
        { word := p.word,
          correctCount := p.correctCount + 1,
          wrongCount := p.wrongCount,
          streak := p.streak + 1,
          lastCorrectAt := some now,
          lastAnsweredAt := now }
      else
        { word := p.word,
          correctCount := p.correctCount,
          wrongCount := p.wrongCount + 1,
          streak := 0,
          lastCorrectAt := p.lastCorrectAt,
          lastAnsweredAt := now }

/-- Критерий выученности слова (общий для backend/core, MCP и frontend). -/
def isLearned (p : Option Progress) : Bool :=
  match p with
  | some row => row.streak ≥ LEARNED_STREAK
  | none     => false

/-- Точность в процентах (округление к ближайшему целому); `none`, если попыток нет. -/
def accuracy (p : Option Progress) : Option Nat :=
  match p with
  | none => none
  | some row =>
      let total := row.correctCount + row.wrongCount
      if total = 0 then none
      else some ((100 * row.correctCount + total / 2) / total)

/-- Ограничение `limit` в `GET /answers`: по умолчанию 200, зажато в `[1, 2000]`. -/
def clampAnswersLimit (raw : Option Nat) : Nat :=
  let v := raw.getD DEFAULT_ANSWERS_LIMIT
  min MAX_ANSWERS_LIMIT (max MIN_ANSWERS_LIMIT v)

/-- Элемент тренажёра с одним или несколькими полями ввода (`QuizItem`). -/
structure QuizItem where
  prompt : String
  blanks : List String
  deriving Repr, DecidableEq

/-- Карточка выучена, если выучен каждый её бланк. -/
def itemLearned (norm : Normalizer) (prog : String → Option Progress) (item : QuizItem) : Bool :=
  item.blanks.all (fun ans => isLearned (prog (norm.fn ans)))

/-- Спецификация приоритизации `orderByPriority`:
    1) перестановка исходного списка;
    2) все невыученные идут строго раньше выученных;
    3) среди выученных — порядок по возрастанию самой старой даты `lastCorrectAt`. -/
def ValidPriorityOrder (norm : Normalizer) (prog : String → Option Progress)
    (input output : List QuizItem) (oldestCorrect : QuizItem → Nat) : Prop :=
  (∀ x, output.countP (· == x) = input.countP (· == x)) ∧
  (∀ i j (hi : i < output.length) (hj : j < output.length), i < j →
    itemLearned norm prog output[i] = true →
    itemLearned norm prog output[j] = true ∧
    oldestCorrect output[i] ≤ oldestCorrect output[j])

/-! ### Доказанные теоремы прогресса -/

theorem first_correct_sets_counts_and_streak (sub : ValidSubmission) (now : Timestamp)
    (h : sub.correct = true) :
    let p := applyAnswer none sub now
    p.correctCount = 1 ∧ p.wrongCount = 0 ∧ p.streak = 1 ∧ p.lastCorrectAt = some now := by
  simp [applyAnswer, h]

theorem first_wrong_keeps_lastCorrectAt_none (sub : ValidSubmission) (now : Timestamp)
    (h : sub.correct = false) :
    let p := applyAnswer none sub now
    p.correctCount = 0 ∧ p.wrongCount = 1 ∧ p.streak = 0 ∧ p.lastCorrectAt = none := by
  simp [applyAnswer, h]

theorem wrong_after_two_correct_resets_streak
    (s1 s2 s3 : ValidSubmission) (t1 t2 t3 : Timestamp)
    (h1 : s1.correct = true) (h2 : s2.correct = true) (h3 : s3.correct = false) :
    let p1 := applyAnswer none s1 t1
    let p2 := applyAnswer (some p1) s2 t2
    let p3 := applyAnswer (some p2) s3 t3
    p3.correctCount = 2 ∧ p3.wrongCount = 1 ∧ p3.streak = 0 := by
  simp [applyAnswer, h1, h2, h3]

theorem three_correct_makes_learned
    (s1 s2 s3 : ValidSubmission) (t1 t2 t3 : Timestamp)
    (h1 : s1.correct = true) (h2 : s2.correct = true) (h3 : s3.correct = true) :
    let p1 := applyAnswer none s1 t1
    let p2 := applyAnswer (some p1) s2 t2
    let p3 := applyAnswer (some p2) s3 t3
    p3.streak = 3 ∧ isLearned (some p3) = true := by
  simp [applyAnswer, isLearned, LEARNED_STREAK, h1, h2, h3]

theorem streak_le_correct (prev : Option Progress) (sub : ValidSubmission) (now : Timestamp)
    (h : match prev with | none => True | some p => p.streak ≤ p.correctCount) :
    (applyAnswer prev sub now).streak ≤ (applyAnswer prev sub now).correctCount := by
  cases prev with
  | none =>
      cases hc : sub.correct <;> simp [applyAnswer, hc]
  | some p =>
      cases hc : sub.correct <;> simp [applyAnswer, hc] at h ⊢ <;> omega

theorem correct_increments_streak (p : Progress) (sub : ValidSubmission) (now : Timestamp)
    (h : sub.correct = true) :
    (applyAnswer (some p) sub now).streak = p.streak + 1 ∧
    (applyAnswer (some p) sub now).correctCount = p.correctCount + 1 := by
  simp [applyAnswer, h]

theorem wrong_resets_streak (p : Progress) (sub : ValidSubmission) (now : Timestamp)
    (h : sub.correct = false) :
    (applyAnswer (some p) sub now).streak = 0 ∧
    (applyAnswer (some p) sub now).lastCorrectAt = p.lastCorrectAt := by
  simp [applyAnswer, h]

theorem applyAnswer_word_consistent (prev : Option Progress) (sub : ValidSubmission) (now : Timestamp)
    (h : match prev with | none => True | some p => p.word = sub.word) :
    (applyAnswer prev sub now).word = sub.word := by
  cases prev with
  | none =>
      cases hc : sub.correct <;> simp [applyAnswer, hc]
  | some p =>
      cases hc : sub.correct <;> simp [applyAnswer, hc, h]

theorem accuracy_none_when_zero :
    accuracy none = none ∧
    accuracy (some { word := "kass", correctCount := 0, wrongCount := 0,
                     streak := 0, lastCorrectAt := none, lastAnsweredAt := 0 }) = none := by
  decide

theorem clampAnswersLimit_bounds (raw : Option Nat) :
    MIN_ANSWERS_LIMIT ≤ clampAnswersLimit raw ∧
    clampAnswersLimit raw ≤ MAX_ANSWERS_LIMIT := by
  simp [clampAnswersLimit, MIN_ANSWERS_LIMIT, MAX_ANSWERS_LIMIT]
  omega

end EestiSpec
