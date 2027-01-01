import EestiSpec.Core

/-!
# Фронтенд (маршруты, мобильный UX, SEO-гайды) и безопасность деплоя / CI

Соответствует `frontend/src/lib/SectionNavigation.svelte`, `AGENTS.md`,
`frontend/tests/features/seo_guides.feature` и `mise.toml`.
-/

namespace EestiSpec

/-- Все 23 раздела навигации `SectionNavigation.svelte`. -/
inductive Section where
  | kaardid | harjutused | verbid | meeldib | ajavormid | minevik
  | lihtminevik | kodutoo | kaanded | le_l_lt | astmevaheldus | ma_da
  | kirjutamine | varvid | arvud | edusammud | koik | fraasid
  | b1 | sonastik | lugemine | promptid | verbRef
  deriving Repr, DecidableEq, BEq

def Section.all : List Section :=
  [ .kaardid, .harjutused, .verbid, .meeldib, .ajavormid, .minevik
  , .lihtminevik, .kodutoo, .kaanded, .le_l_lt, .astmevaheldus, .ma_da
  , .kirjutamine, .varvid, .arvud, .edusammud, .koik, .fraasid
  , .b1, .sonastik, .lugemine, .promptid, .verbRef ]

/-- Автономные разделы, которые работают на локальных данных без обязательного чтения словарей из `/api/*`. -/
def requiresApi : Section → Bool
  | .kaardid | .meeldib | .ajavormid | .minevik | .lihtminevik
  | .kodutoo | .kaanded | .le_l_lt | .arvud | .lugemine
  | .promptid | .verbRef => false
  | _                    => true

theorem kaardid_is_offline : requiresApi .kaardid = false ∧ requiresApi .verbRef = false := by
  decide

inductive PointerKind where
  | fine | coarse
  deriving Repr, DecidableEq, BEq

/-- Требования доступности и мобильного UX из AGENTS.md. -/
structure UiInvariants where
  touchTargetMinPx   : Nat
  mobileInputFontPx  : Nat
  autoFocusEnabled   : PointerKind → Bool
  touch_height_ok    : touchTargetMinPx ≥ 44
  no_ios_zoom        : mobileInputFontPx ≥ 16
  no_touch_autofocus : autoFocusEnabled .coarse = false
  desktop_autofocus  : autoFocusEnabled .fine = true

/-- Статический SEO-гайд и его глубокий якорь в тренажёр. -/
structure SeoGuide where
  slug   : String
  anchor : String
  deriving Repr, DecidableEq

def seoGuides : List SeoGuide :=
  [ { slug := "14-kaanet",           anchor := "#kaanded" }
  , { slug := "a2-b1-eksam",         anchor := "#b1" }
  , { slug := "tegusona-vormid",     anchor := "#ma-da" }
  , { slug := "igapaevased-fraasid", anchor := "#fraasid" } ]

/-- Имя тестовой БД обязано оканчиваться на `_test`, чтобы не задеть живую БД. -/
def isSafeTestDbName (dbName : String) : Bool :=
  endsWithPure dbName "_test"

theorem safe_test_db_examples :
    isSafeTestDbName "eesti_trainer_test" = true ∧
    isSafeTestDbName "eesti_trainer" = false ∧
    isSafeTestDbName "" = false := by
  decide

/-- Инварианты сборки, тестирования и безопасности деплоя из AGENTS.md. -/
structure DeploymentSafety where
  frontendOutOverlapsSource : Bool
  testDbName                : String
  typecheckErrors           : Nat
  targetCoveragePct         : Nat
  secretsCommitted          : Bool
  out_of_tree_build : frontendOutOverlapsSource = false
  safe_test_db      : isSafeTestDbName testDbName = true
  zero_type_errors  : typecheckErrors = 0
  full_core_cov     : targetCoveragePct = 100
  no_leaked_secrets : secretsCommitted = false

end EestiSpec
