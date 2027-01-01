import EestiSpec.Traceability

/-!
# Метрики Lean-спецификации и матрицы трассировки

Считает формальные метрики покрытия требований, распределение ссылок на тесты
по наборам (`TestSuite`), доменам (`SpecDomain`) и модулям Lean, а также
доказывает законы сохранения (суммы разбиений строго равны итоговым значениям).
-/

namespace EestiSpec

/-- Высокоуровневый домен спецификации для агрегированных метрик. -/
inductive SpecDomain where
  | core | dictionary | progress | api | mcp | oauth | grammar | ui | ops
  deriving Repr, DecidableEq, BEq

def SpecDomain.all : List SpecDomain :=
  [.core, .dictionary, .progress, .api, .mcp, .oauth, .grammar, .ui, .ops]

def SpecDomain.asStr : SpecDomain → String
  | .core       => "core"
  | .dictionary => "dictionary"
  | .progress   => "progress"
  | .api        => "api"
  | .mcp        => "mcp"
  | .oauth      => "oauth"
  | .grammar    => "grammar"
  | .ui         => "ui"
  | .ops        => "ops"

theorem every_specDomain_in_all : ∀ d : SpecDomain, d ∈ SpecDomain.all := by
  intro d
  cases d <;> simp [SpecDomain.all]

/-- Привязка каждого требования к домену метрик. -/
def ReqId.domain : ReqId → SpecDomain
  | .coreLearnedStreak               => .core
  | .coreNormalize                   => .core
  | .coreCefrLevel                   => .core
  | .coreFormColor                   => .core
  | .coreHexColor                    => .core
  | .dictSchemaTurkish               => .dictionary
  | .dictSchemaNullable              => .dictionary
  | .dictCleanValue                  => .dictionary
  | .dictCatalogQuotas               => .dictionary
  | .dictDialogueCoverage            => .dictionary
  | .progressUpsert                  => .progress
  | .progressLearned                 => .progress
  | .progressEmptyRejected           => .progress
  | .progressLimitClamp              => .progress
  | .progressOriginAndRate           => .api
  | .pdfCachingAndSafety             => .api
  | .mcpToolsAndVocabNext            => .mcp
  | .mcpOAuthMetadata                => .oauth
  | .mcpOAuthPkceSingleUse           => .oauth
  | .mcpOAuthRotation                => .oauth
  | .grammarCasesAndNinataga         => .grammar
  | .grammarPluralAndIPural          => .grammar
  | .grammarPhonologicalGradation    => .grammar
  | .grammarPronouns                 => .grammar
  | .grammarVerbOlevik               => .grammar
  | .grammarVerbLihtminevik          => .grammar
  | .grammarAlphabetAndStress        => .grammar
  | .grammarAdjectiveComparison      => .grammar
  | .grammarNumeralsAndAgreement     => .grammar
  | .grammarMoodsAndVoices           => .grammar
  | .grammarInfinitiveRection        => .grammar
  | .grammarSyntaxObjectAndQuestions => .grammar
  | .uiOfflineCardsAndNav            => .ui
  | .uiSeoGuides                     => .ui
  | .opsSafeTestDb                   => .ops
  | .opsSpecTraceability             => .ops
  | .opsSpecMetrics                  => .ops

/-- Удаление дубликатов строк с сохранением порядка первого вхождения. -/
def uniqueStringsAux (seen : List String) : List String → List String
  | [] => seen.reverse
  | x :: xs =>
      if seen.contains x then uniqueStringsAux seen xs
      else uniqueStringsAux (x :: seen) xs

def uniqueStrings (xs : List String) : List String :=
  uniqueStringsAux [] xs

/-- Целочисленный процент покрытия (0..100). -/
def coveragePct (covered total : Nat) : Nat :=
  if total = 0 then 0 else (100 * covered) / total

theorem coveragePct_le_100 (c t : Nat) (h : c ≤ t) : coveragePct c t ≤ 100 := by
  unfold coveragePct
  by_cases ht : t = 0
  · simp [ht]
  · simp [ht]
    exact Nat.div_le_of_le_mul (by
      have hm : 100 * c ≤ 100 * t := Nat.mul_le_mul_left 100 h
      simpa [Nat.mul_comm] using hm)

/-- Число ссылок на тесты заданного набора `TestSuite`. -/
def countRefsForSuite (reqs : List RequirementEntry) (s : TestSuite) : Nat :=
  reqs.foldl (fun acc r => acc + r.tests.countP (fun t => t.suite == s)) 0

/-- Число требований и ссылок в заданном домене `SpecDomain`. -/
def countReqsForDomain (reqs : List RequirementEntry) (d : SpecDomain) : Nat :=
  reqs.countP (fun r => r.id.domain == d)

def countRefsForDomain (reqs : List RequirementEntry) (d : SpecDomain) : Nat :=
  reqs.foldl (fun acc r => if r.id.domain == d then acc + r.tests.length else acc) 0

/-- Число требований и ссылок в заданном Lean-модуле. -/
def countReqsForModule (reqs : List RequirementEntry) (mod : String) : Nat :=
  reqs.countP (fun r => r.leanModule == mod)

def countRefsForModule (reqs : List RequirementEntry) (mod : String) : Nat :=
  reqs.foldl (fun acc r => if r.leanModule == mod then acc + r.tests.length else acc) 0

/-- Минимум и максимум числа ссылок на тесты на одно требование. -/
def minTestsPerReq : List RequirementEntry → Nat
  | [] => 0
  | r :: rs => rs.foldl (fun acc x => min acc x.tests.length) r.tests.length

def maxTestsPerReq (reqs : List RequirementEntry) : Nat :=
  reqs.foldl (fun acc x => max acc x.tests.length) 0

/-- Среднее число ссылок на одно требование, умноженное на 100 (с округлением к ближайшему). -/
def avgTestsPerReqX100 (reqs : List RequirementEntry) : Nat :=
  if reqs.isEmpty then 0
  else
    let totalRefs := reqs.foldl (fun acc r => acc + r.tests.length) 0
    (100 * totalRefs + reqs.length / 2) / reqs.length

/-- Полный снимок метрик спецификации и трассировки. -/
structure SpecMetrics where
  totalRequirements         : Nat
  coveredRequirements       : Nat
  coveragePercent           : Nat
  totalTestRefs             : Nat
  uniqueTestFiles           : Nat
  uniqueLeanModules         : Nat
  minTestsPerRequirement    : Nat
  maxTestsPerRequirement    : Nat
  avgTestsPerRequirementX100 : Nat
  bySuite                   : List (TestSuite × Nat)
  byDomain                  : List (SpecDomain × Nat × Nat)
  byModule                  : List (String × Nat × Nat)
  deriving Repr, DecidableEq

/-- Чистый расчёт всех метрик для произвольного списка требований. -/
def computeMetrics (reqs : List RequirementEntry) : SpecMetrics :=
  let totalReqs := reqs.length
  let coveredReqs := reqs.countP (fun r => r.tests.length > 0)
  let totalRefs := reqs.foldl (fun acc r => acc + r.tests.length) 0
  let testFiles := uniqueStrings (reqs.flatMap (fun r => r.tests.map (·.file)))
  let modules := uniqueStrings (reqs.map (·.leanModule))
  { totalRequirements          := totalReqs
  , coveredRequirements        := coveredReqs
  , coveragePercent            := coveragePct coveredReqs totalReqs
  , totalTestRefs              := totalRefs
  , uniqueTestFiles            := testFiles.length
  , uniqueLeanModules          := modules.length
  , minTestsPerRequirement     := minTestsPerReq reqs
  , maxTestsPerRequirement     := maxTestsPerReq reqs
  , avgTestsPerRequirementX100 := avgTestsPerReqX100 reqs
  , bySuite                    := TestSuite.all.map (fun s => (s, countRefsForSuite reqs s))
  , byDomain                   := SpecDomain.all.map (fun d =>
                                    (d, countReqsForDomain reqs d, countRefsForDomain reqs d))
  , byModule                   := modules.map (fun m =>
                                    (m, countReqsForModule reqs m, countRefsForModule reqs m)) }

/-- Актуальные метрики текущей спецификации `allRequirements`. -/
def currentMetrics : SpecMetrics :=
  computeMetrics allRequirements

/-! ### Доказанные законы сохранения и полноты метрик -/

theorem currentMetrics_full_coverage :
    currentMetrics.coveredRequirements = currentMetrics.totalRequirements ∧
    currentMetrics.coveragePercent = 100 := by
  decide

theorem currentMetrics_min_tests_pos :
    currentMetrics.minTestsPerRequirement ≥ 1 := by
  decide

theorem currentMetrics_suite_sum_matches :
    (currentMetrics.bySuite.foldl (fun acc p => acc + p.2) 0) = currentMetrics.totalTestRefs := by
  decide

theorem currentMetrics_domain_sum_matches :
    (currentMetrics.byDomain.foldl (fun acc p => acc + p.2.1) 0) = currentMetrics.totalRequirements ∧
    (currentMetrics.byDomain.foldl (fun acc p => acc + p.2.2) 0) = currentMetrics.totalTestRefs := by
  decide

theorem currentMetrics_module_sum_matches :
    (currentMetrics.byModule.foldl (fun acc p => acc + p.2.1) 0) = currentMetrics.totalRequirements ∧
    (currentMetrics.byModule.foldl (fun acc p => acc + p.2.2) 0) = currentMetrics.totalTestRefs := by
  decide

/-! ### Сериализация метрик в JSON и читаемый отчёт -/

def suiteCountsToJson (items : List (TestSuite × Nat)) : String :=
  "{" ++ String.intercalate "," (items.map (fun (s, n) => jsonStr s.asStr ++ ":" ++ toString n)) ++ "}"

def domainCountsToJson (items : List (SpecDomain × Nat × Nat)) : String :=
  "{" ++ String.intercalate "," (items.map (fun (d, r, t) =>
    jsonStr d.asStr ++ ":{\"requirements\":" ++ toString r ++ ",\"testRefs\":" ++ toString t ++ "}")) ++ "}"

def moduleCountsToJson (items : List (String × Nat × Nat)) : String :=
  "{" ++ String.intercalate "," (items.map (fun (m, r, t) =>
    jsonStr m ++ ":{\"requirements\":" ++ toString r ++ ",\"testRefs\":" ++ toString t ++ "}")) ++ "}"

def metricsJson : String :=
  let m := currentMetrics
  "{\"totalRequirements\":" ++ toString m.totalRequirements ++
  ",\"coveredRequirements\":" ++ toString m.coveredRequirements ++
  ",\"coveragePercent\":" ++ toString m.coveragePercent ++
  ",\"totalTestRefs\":" ++ toString m.totalTestRefs ++
  ",\"uniqueTestFiles\":" ++ toString m.uniqueTestFiles ++
  ",\"uniqueLeanModules\":" ++ toString m.uniqueLeanModules ++
  ",\"minTestsPerRequirement\":" ++ toString m.minTestsPerRequirement ++
  ",\"maxTestsPerRequirement\":" ++ toString m.maxTestsPerRequirement ++
  ",\"avgTestsPerRequirementX100\":" ++ toString m.avgTestsPerRequirementX100 ++
  ",\"bySuite\":" ++ suiteCountsToJson m.bySuite ++
  ",\"byDomain\":" ++ domainCountsToJson m.byDomain ++
  ",\"byModule\":" ++ moduleCountsToJson m.byModule ++ "}"

def formatAvgX100 (x : Nat) : String :=
  let whole := x / 100
  let frac := x % 100
  let fracStr := if frac < 10 then "0" ++ toString frac else toString frac
  toString whole ++ "." ++ fracStr

def metricsReport : String :=
  let m := currentMetrics
  let header := [
    s!"eesti-spec-check: OK ({m.totalRequirements} requirements, {m.totalTestRefs} test references, {m.coveragePercent}% coverage)",
    s!"  covered: {m.coveredRequirements}/{m.totalRequirements} | unique test files: {m.uniqueTestFiles} | unique Lean modules: {m.uniqueLeanModules}",
    s!"  tests per requirement: min={m.minTestsPerRequirement}, avg={formatAvgX100 m.avgTestsPerRequirementX100}, max={m.maxTestsPerRequirement}",
    "  by suite:"
  ]
  let suites := m.bySuite.map (fun (s, n) => s!"    - {s.asStr}: {n}")
  let domHeader := ["  by domain (reqs / test refs):"]
  let domains := m.byDomain.map (fun (d, r, t) => s!"    - {d.asStr}: {r} / {t}")
  let modHeader := ["  by Lean module (reqs / test refs):"]
  let modules := m.byModule.map (fun (mod, r, t) => s!"    - {mod}: {r} / {t}")
  String.intercalate "\n" (header ++ suites ++ domHeader ++ domains ++ modHeader ++ modules)

end EestiSpec
