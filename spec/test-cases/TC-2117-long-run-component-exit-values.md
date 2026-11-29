---
id: TC-2117
title: "Long-run values compare components with their exits"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-412
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-411
    type: verifies
---
# TC-2117: Long-run values compare components with their exits

## Description

Check that a long-run certificate solves the component quotient: a component
value must satisfy the optimizer's comparisons with both its staying value and
the expected values of actions that leave it. Scope: FR-412-AC-42. This
counterexample is the `test/longrun-leave` model and pinned certificates from
the FSL checker regression test.

## Model

An unweighted, two-state MDP has initial state `phase=0` and predicate
`P := phase=1`. At phase 0, action `stay0` returns to phase 0 and action `go`
transitions to phase 1, both with probability 1. At phase 1, the only action
`park` returns to phase 1 with probability 1. The claims are
`long_run_fraction holds(P) <= 1/2` under `maximum` and
`long_run_fraction holds(P) >= 1/2` under `minimum`, both with `Every`.
The maximal end components are `{phase=0}` with `ρ_C=0` and `{phase=1}` with
`ρ_C=1`.

## Test Procedure

1. Check the maximum certificate with values 0 at phase 0 and 1 at phase 1,
   and component entries carrying the stated `ρ_C`, gain `ρ_C` and bias 0 at
   the singleton state, with policies `stay0` and `park`. Thus the phase-0
   entry has `value=0`, `gain=0`, `bias(phase=0)=0`, and `policy=stay0`; the
   phase-1 entry has `value=1`, `gain=1`, `bias(phase=1)=0`, and
   `policy=park`.
2. Check the minimum certificate with values 1 at both states and the same
   component entries.
3. Compare with the analyzer's exact quotient result for both objectives.

## Expected Results

- Step 1: reject the certificate as `inconclusive`,
  `certificate-rejected{rule: inequality-fails, at: phase=0}`. Its component
  value 0 satisfies the maximum comparison with `ρ_C=0`, but the exiting
  action `go` has expected successor value 1, so 0 is not at least that
  expectation. The analyzer returns maximum value 1 and refutes `<= 1/2`.
- Step 2: reject the certificate as `inconclusive`,
  `certificate-rejected{rule: inequality-fails, at: phase=0}`. Its component
  value 1 exceeds `ρ_C=0`; `stay0` is internal to the phase-0 component, so it
  is not an exiting-action comparison. The analyzer returns minimum value 0
  and refutes `>= 1/2`.
- Step 3: exact values are 1 under `maximum` and 0 under `minimum`; both
  claims settle `refuted`.
