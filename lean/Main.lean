import EestiSpec

def main (args : List String) : IO UInt32 := do
  if args.contains "--json" then
    IO.println EestiSpec.requirementsJson
    return 0
  if args.contains "--metrics-json" then
    IO.println EestiSpec.metricsJson
    return 0
  if args.contains "--metrics" then
    IO.println EestiSpec.metricsReport
    return 0
  let m := EestiSpec.currentMetrics
  IO.println s!"eesti-spec-check: OK ({m.totalRequirements} requirements, {m.totalTestRefs} test references, {m.coveragePercent}% coverage)"
  return 0
