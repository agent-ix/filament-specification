---
id: TC-1767
title: "Timed-product certificate members and keys"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-725
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-475
    type: verifies
---

# TC-1767: Timed-product certificate members and keys

## Description

Checks the members, the digital and region key forms and the carriage of the
timed-product certificate over TC-374's `Retx`. It also specifies canonical
identity for checked-package `clock_predicate` expressions.

## Test Procedure

Run each certificate vector through the real local Rust boundary of the exact
provider and of a checker run without the provider, and compare the complete
typed result (value, cause and payload) with the expected result. The
checked-package shape vectors are V2 schema qualification inputs. The
structural-identity and resolved-target vectors record expected later FSL
reader behavior; this FSpec test case does not claim to execute that reader.
`Retx`, `Deadline` and `Send` are TC-374's.

## Vectors

| Vector | Input | Expected result | AC |
| --- | --- | --- | --- |
| TP-01 | `Deadline` at 0.99 over every scheduler, exact | `proved`, `exact-value{99/100}`; `objective.timed` is `{route: digital, unit: ms, scale: 1, form: deadline}`; `x` takes 0 to 2 and the deadline clock 0 to 5 across the keys; the checker accepts | FR-725-AC-1 |
| TP-02 | TP-01 with `send` guarded `x > 1 ms` | `route: region`; two keys differing only in the fractional order of `x` and the deadline clock stay distinct after a round trip; a region key replaced by the digital key of its integer parts fails the comparison | FR-725-AC-2 |
| TP-03 | TP-01's certificate with an added `components` member; the same with `time_locks`; the checked package of TP-01 | `certificate-rejected`, rule `malformed`, at `components` and at `time_locks`; the package has no certificate node | FR-725-AC-3 |
| TP-04 | `Send` with `reward cost` 1 on `send` and 3 on `reply`, under its workload: `mean of (fraction holds(c.phase = 1) over [0 ms, 5 ms] weighted by cost) <= 0.25`, exact (TC-374 DG-15); the certificate with one key's `w` raised by 1; DG-16's `steps` certificate with one key's phase `complete` replaced by `censored`; the first certificate with `form` set to `deadline` | `refuted`, `exact-value{3/4}`; `objective.timed` is `{route: digital, unit: ms, scale: 1, form: time-window-measure}`; the keys carry `["window", 5, w]` with `w` at most 6 (cap `5 + 1`), the monitor `["fraction", null, phase]` and the accumulator `["weighted-fraction", weight, unit, true_sum, total_sum]`; the initial value is `3/4` (`3/(1 + 3)`) and the checker accepts it. Each tampered key is one the rebuilt product does not reach: `certificate-rejected`, rule `malformed`, at `values` (FR-751-AC-3). The changed form: `invalid_runtime_input`/`invalid-value`, objective mismatch, before any value is read | FR-725-AC-4 |

| CP-01 | Hand-derived package `example/clock` with predicate `P` (operand row 0) and constraints `C1` (slot 1, comparison `ge`, bound `1 s`) and `C2` (slot 2, comparison `lt`, bound `3 s`) | The V2 schema admits the node. Its downstream structural id is `{package: "example/clock", path: ["expression", "clock_predicate", "parts", "predicate", {"operand": 0}, "constraints", {"operand": 1}, {"operand": 2}], ordinal: 0}` | FR-322-AC-554 |
| CP-02 | CP-01 with `C1` bound written as `1000 ms`; then with `C1.comparison` changed from `ge` to `gt`, and bound changed to `1001 ms` | `1 s` and `1000 ms` have one constraint, clock-predicate and dependent claim id; `ge` versus `gt` and `1000 ms` versus `1001 ms` each change those ids | FR-322-AC-556 |
| CP-03 | Two-part DNF: part `P1` has constraints `C1`,`C2`; part `P2` has `C3`,`C4`. Emit either source order and reversed source constraint order, then submit reverse wire order. | Both source permutations produce predicate id `{package: "example/clock", path: ["expression", "clock_predicate", "parts", "predicate", {"operand": 0}, "constraints", {"operand": 1}, {"operand": 2}, "next_part", "predicate", {"operand": 3}, "constraints", {"operand": 4}, {"operand": 5}], ordinal: 0}`. A dependent claim `C` whose `from` references this clock-predicate node at operand 0 and `until` references `Q` at operand 1, with fixed subject operand 6, scheduler operand 7, quantile level `1/2`, `accumulate` horizon 2, integer bound 1, origin activation and no confidence has id `{package: "example/clock", path: ["claim", "probabilistic_claim", "C", "subject", {"operand": 6}, "scheduler", {"operand": 7}, "reward", "distributions", "delays", "form", "kind", "quantile", "level", "rational", "1/2", "measure", "kind", "accumulate", "from", {"operand": 0}, "until", {"operand": 1}, "within", "integer", "2", "bound", "direction", "at_most", "value", "integer", "1", "over", "activation", "kind", "origin", "confidence"], ordinal: 0}` for both. Changing `C1.comparison` from `ge` to `gt`, or its bound from `1 s` to `2 s`, changes the identity-bearing `clock_constraint` operand and therefore the predicate id and dependent claim id; the claim path remains identical but its referenced expression id changes. Source permutations leave both ids unchanged. The semantic reader refuses reverse wire order as `invalid_semantic_graph` with no cause at the first descending constraint or part member. | FR-322-AC-556, FR-640-AC-14 |
| CP-04 | Schema mutations of CP-01: `parts` empty; a part empty; predicate binding missing or duplicated; predicate reference bare or nested; constraints empty or wrapped in a nested aggregate; extra field | Each shape is refused by the V2 schema at the `clock_predicate` body | FR-322-AC-555, FR-475-AC-6 |
| CP-05 | Resolve the `predicate` reference to the same `clock_predicate` node; resolve a constraint reference to a Boolean expression node instead of a `clock_constraint` | The later FSL semantic reader refuses both references at their target loci; the V2 schema accepts the well-formed NodeRefs because it does not resolve node kinds | FR-475-AC-7 |

## Expected Results

Each result is exactly as stated.
