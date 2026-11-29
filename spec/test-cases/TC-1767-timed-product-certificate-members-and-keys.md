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
checked-package vectors are hand-derived V2 schema and structural-identity
qualification inputs; they do not assert an FSL reader result. `Retx`,
`Deadline` and `Send` are TC-374's.

## Vectors

| Vector | Input | Expected result | AC |
| --- | --- | --- | --- |
| TP-01 | `Deadline` at 0.99 over every scheduler, exact | `proved`, `exact-value{99/100}`; `objective.timed` is `{route: digital, unit: ms, scale: 1, form: deadline}`; `x` takes 0 to 2 and the deadline clock 0 to 5 across the keys; the checker accepts | FR-725-AC-1 |
| TP-02 | TP-01 with `send` guarded `x > 1 ms` | `route: region`; two keys differing only in the fractional order of `x` and the deadline clock stay distinct after a round trip; a region key replaced by the digital key of its integer parts fails the comparison | FR-725-AC-2 |
| TP-03 | TP-01's certificate with an added `components` member; the same with `time_locks`; the checked package of TP-01 | `certificate-rejected`, rule `malformed`, at `components` and at `time_locks`; the package has no certificate node | FR-725-AC-3 |
| TP-04 | `Send` with `reward cost` 1 on `send` and 3 on `reply`, under its workload: `mean of (fraction holds(c.phase = 1) over [0 ms, 5 ms] weighted by cost) <= 0.25`, exact (TC-374 DG-15); the certificate with one key's `w` raised by 1; DG-16's `steps` certificate with one key's phase `complete` replaced by `censored`; the first certificate with `form` set to `deadline` | `refuted`, `exact-value{3/4}`; `objective.timed` is `{route: digital, unit: ms, scale: 1, form: time-window-measure}`; the keys carry `["window", 5, w]` with `w` at most 6 (cap `5 + 1`), the monitor `["fraction", null, phase]` and the accumulator `["weighted-fraction", weight, unit, true_sum, total_sum]`; the initial value is `3/4` (`3/(1 + 3)`) and the checker accepts it. Each tampered key is one the rebuilt product does not reach: `certificate-rejected`, rule `malformed`, at `values` (FR-751-AC-3). The changed form: `invalid_runtime_input`/`invalid-value`, objective mismatch, before any value is read | FR-725-AC-4 |

| CP-01 | Hand-derived package `example/clock` with predicate `P` (operand row 0) and constraints `C1` (slot 1, comparison `ge`, bound `1 s`) and `C2` (slot 2, comparison `lt`, bound `3 s`); equivalent package writes the first bound as `1000 ms` and reverses source constraint order before emission | Both emit the `clock_predicate` id `{package: "example/clock", path: ["expression", "clock_predicate", "parts", "predicate", {"operand": 0}, "constraints", {"operand": 1}, {"operand": 2}], ordinal: 0}` and the same dependent claim id. The canonical wire body writes normalized quantities and constraints in structural-key order | FR-322-AC-554 |
| CP-02 | CP-01 with `C1.comparison` changed from `ge` to `gt`, then with its bound changed from `1000 ms` to `1001 ms`; separately submit its wire package with reversed constraint order | Each comparison or bound mutation changes the constraint, clock-predicate and dependent claim ids. The reversed wire package is refused `invalid_semantic_graph` with no cause at the first descending constraint member specified by FR-322-AC-554 | FR-322-AC-554 |
| CP-03 | Two-part DNF with predicate `P1` and constraint `C1`, then predicate `P2` and constraint `C2`; emit the source alternatives in reverse order and submit a wire package whose two canonical parts are reversed | The producer emits the same `clock_predicate` id and body for either source order; the noncanonical wire package is refused `invalid_semantic_graph` with no cause at the first descending part member specified by FR-322-AC-554 | FR-322-AC-554 |

## Expected Results

Each result is exactly as stated.
