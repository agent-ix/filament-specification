---
id: TC-2115
title: "Fair long-run certificates carry a progress ranking, bound certificates and weights"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-412
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-411
    type: verifies
---
# TC-2115: Fair long-run certificates carry a progress ranking, bound certificates and weights

## Description

Verify the progress ranking of a long-run certificate under a fairness set, the
bound certificates of an unattained fair optimum, the one-entry-per-component
rule and the weighted `Every` forms. Scope: FR-412-AC-29 to FR-412-AC-33,
FR-412-AC-46, FR-412-AC-47, FR-412-AC-48 and FR-411-AC-18; the schema vectors are `proposals/backend-provider-v1/long-run-component-vectors.json` and `proposals/backend-provider-v1/terminal-long-run-vectors.json`.

## Test Procedure

1. Check the fair `maximum` certificate with the ranking of FR-412-AC-29, then
   the cyclic-ranking, removed-ranking, nonzero-component-rank, no-fairness
   and `workload` variants, and the `minimum` variant.
2. Check the `lower` and `upper` bound certificates of FR-412-AC-30 and their
   defects.
3. Check the component-coverage cases of FR-412-AC-31.
4. Settle the weighted `Every` requests of FR-412-AC-32, and check the mixed
   components of FR-412-AC-33, FR-412-AC-46 and FR-412-AC-47.
5. Check FR-412-AC-48's terminal singleton under minimum and maximum:
   value 1, gain 0, bias 0, with exactly one explicit terminal policy row.
   Independently enumerate its empty source-action set and derive the
   probability-one terminal self-loop. Its reward weight is 0; under reward
   weighting use the main unweighted pair, with no `zero_weight`.
   Refuse a missing row, terminal stutter at the live self-loop fixture, and
   a transition identity at the terminal fixture, each `malformed` at `policy`.
   Separately check the terminal wire shape and malformed bodies, including
   randomized-terminal refusal. The missing-row and enabledness defects
   pass schema shape, so shape qualification alone cannot establish them.

### Finite terminal qualification model

`terminal-long-run-vectors.json` supplies the actual action lists of a
singleton terminal fixture and a singleton live self-loop fixture, with P
true in each. The finite Rust checks derive terminality from those lists,
check policy coverage and membership, and check the supplied terminal pair
against the derived self-loop in exact rationals for both extrema. The
zero-reward induced chain uses the unweighted fallback and has fraction 1.
The wire placeholder `AQ` does not establish complete-key algebra or source
admission. These finite checks establish neither compiler replay nor a
general scheduler theorem; schema shape checks establish none of the
finite-model numerical or enabledness conclusions.

### Finite mixed-weight qualification models

The exact arithmetic qualification in `tests/weighted_long_run.rs` checks
the potentials of `TwoLoop` (FR-412-AC-33) and `SplitZero` (FR-412-AC-46),
including the forged fraction 1/2 and the stationary masses (2/3, 1/3) of
`SplitZero`'s zero-weight component {A, B}. For `TwoLoop` initially at A,
qualify the actual FR-413 refuting scheduler separately from the proof's
positive-attaining pair: the minimum witness stays at A, inducing the
zero-weight bottom class {A} and value 0; the maximum witness takes A to B
then stays at B, inducing zero-weight bottom class {B} and value 1. Those
values strictly refute `>= 1/2` and `<= 1/2`, respectively. The proof's
alternating policy induces value 1/2 and refutes neither inclusive bound.
The following models specify
the attainment and transient-coverage cases completely. All actions are
deterministic, all unlisted actions are absent, and state names below give
the complete-key order in these finite arithmetic examples.

`PositiveCycle` has states U (P), V (not P), W (not P), initially U:

| State | Action | Successor | Weight |
| --- | --- | --- | --- |
| U | u1 | V | 1 |
| U | u0 | W | 0 |
| V | v | U | 2 |
| W | w | U | 0 |

Its sole parent component is {U, V, W}, with zero-weight sub-component
{U, W}. The positive cycle has weighted ratio 1/3 in both directions; the
zero cycle has unweighted fraction 1/2. For either direction the weighted
pair has value 1/3, gain 0, bias (U 0, V −2/3, W 0), and policy
(U u1, V v, W w). The zero pair has value 1/2, gain 0, bias (U 0, W −1/2),
and policy (U u0, W w). The component extrema are minimum 1/3 and maximum
1/2. The forged maximum pair of FR-412-AC-47 has value 9/10, gain 0, bias
(U 0, V −9/5, W 0), and policy (U u0, V v, W w). Its weighted equations
and inequalities hold, but its only recurrent class {U, W} has weight 0;
the positive action at transient V does not establish attainment.

`ViaC` has states A (not P), B (P), C (not P), initially A:

| State | Action | Successor | Weight |
| --- | --- | --- | --- |
| A | a0 | A | 0 |
| A | a1 | C | 1 |
| B | b0 | B | 0 |
| B | b1 | C | 1 |
| C | ca | A | 1 |
| C | cb | B | 1 |

Its sole parent component is {A, B, C}, and its zero-weight sub-components
are {A} and {B}. The minimum weighted pair has value 0, gain 0, bias
(A 0, B 1, C 0), and policy (A a1, B b1, C ca). The maximum weighted pair
has value 1/2, gain 0, bias (A −1/2, B 1/2, C 0), and policy
(A a1, B b1, C cb). Their recurrent classes {A, C} and {B, C},
respectively, take positive-weight actions. Both zero pairs have gain 0
and bias (A 0, B 0); the minimum has value 0 and policy (A a0), and the
maximum has value 1 and policy (B b0). Their combined values are 0 and 1.
Both certificates are accepted; `>= 1/4` and `<= 3/4` are refuted.
A zero-pair bias row at C is `malformed` at `components`; the minimum
zero-pair policy (A a1) is `malformed` at `policy`.

For both `ViaC` directions, validate the supplied sparse zero-pair bias rows
before evaluating any equation: rows A and B are required; adding C,
omitting B, duplicating A or reversing their order is `malformed` at
`components`. A duplicated witness A is `malformed` at `policy` with the
bias unchanged. For `PositiveCycle`, accept the supplied U,W bias without
a placeholder at V; reversing its U,W witness-policy order is `malformed`
at `policy`.

`ZeroExit` supplies the first case of FR-412-AC-47. States S (not P),
X (not P), Y (P), initially S, form one parent component:

| State | Action | Successor | Weight |
| --- | --- | --- | --- |
| S | sx | X | 0 |
| X | xy | Y | 1 |
| Y | ys | S | 1 |
| Y | yy | Y | 0 |

Its sole zero-weight sub-component is {Y}; S has only a weight-0 action,
but that action exits every zero-weight sub-component. The zero-pair value
is 1 with gain 0, the sole bias row (Y 0), and the sole witness-policy row
(Y yy), under both directions. It is accepted; supplying an additional
bias row at S is `malformed` at `components`.

The schema vectors qualify transport shape only. The Rust arithmetic checks
qualify these finite models' equations, stationary fractions and policy
recurrence; they do not establish source-model admission, compiler replay,
or a general theorem for history-dependent schedulers with sparse positive
weight. Fairness and timed delay-weight semantics are not extended by these
mixed named-weight examples.

## Expected Results

- Step 1: accepted; `rank-broken`, `rank-missing` and `malformed` at the stated
  member or state.
- Step 2: accepted; `threshold-missed`, `malformed` and `inequality-fails` as
  stated.
- Step 3: `malformed` at `{"member": "components"}` for each coverage defect.
- Step 4: `proved` or `refuted` with certificates; none `unsupported`.
