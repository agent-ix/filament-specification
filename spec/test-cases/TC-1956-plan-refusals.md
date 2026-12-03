---
id: TC-1956
title: "Located plan refusals"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-806
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-805
    type: verifies
---

# TC-1956: Located plan refusals

## Description

Verify check-time, request-time and plan-admission refusals and the outcomes
that are not refusals. Scope: FR-806-AC-1 to FR-806-AC-5 and FR-806-AC-7 to
FR-806-AC-9 and FR-805-AC-12.

## Test Procedure

1. Check an unbounded `domain` and an unbounded parameter.
2. Check a goal reading `elapsed` over an untimed model and a negative `domain`.
3. Request a value-type synthesis and a foreign policy.
4. Request with an initial snapshot that violates the model's population bound.
5. Request an unreachable goal.
6. Request the policies `["NotFour", "Nowhere"]` with `counters` listed
   `complete: false`, then with `counters` omitted from the snapshot.
7. Omit `counters` from the snapshot and request the policies `["NotFour"]`.
8. Request a plan whose `choose` operation returns unbounded `Integer` and
   whose only result constraint is `result >= 0`. Retain the source map for
   the result-bearing predicate and selected profile.

## Expected Results

- Step 1: each `unsupported_projection` refusal with its cause and locus,
  exit 21, no plan.
- Steps 2 to 4: each refusal with its code, cause and locus, exit 20, no plan.
- Step 5: `infeasible`, exit 10.
- Step 6: `incomplete_population`/`incomplete-scope` at `/initial`, exit 22,
  then `missing_declaration`/`missing-name` at `/policy/1`, exit 20; no plan
  outcome.
- Step 7: `incomplete_population`/`missing-required-artifact` at `/initial`,
  exit 22, no plan.
- Step 8: `unsupported_construct`/`not-yet-implemented`, exit 21, at the
  authored source span of `result >= 0`. The FR-272 cause retains feature
  `finite native plan result-set generation for non-enumerable result types`,
  the owning selected synthesis and its exact selected profile. No search or
  plan-outcome document is produced.
