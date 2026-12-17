---
id: TC-952
title: "Obligation identity is structural (retired name: obligation identity digest domain)"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-479
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-196
    type: verifies
---

# TC-952: Obligation identity is structural (retired name: obligation identity digest domain)

## Description

Show that the base obligation identity is the structural triple (claim or
obligation `node_id`, owning model identity, ordinal) compared componentwise,
so that no member outside the base triple changes it. The FR-196 Kani
bound-code form adds exactly its optional selected state-constraint occurrence
as a named extension; this extension does not alter ordinary obligation
identity.

## Fixture

`O1`: an obligation of a clause with `node_id` `N`, owned by model `M`, ordinal
0, carried with every member of CG's obligation record, `source_span` and the
run configuration included.

`K1`: a Kani bound-code obligation with the same FR-201 base triple as `O1`,
with an optional selected checked state-constraint occurrence.

## Test Procedure

Build each vector's obligation through CG's obligation identity boundary and
compare its identity with `O1`'s componentwise.

| Vector | Input | Expected result |
| --- | --- | --- |
| OI-01 | `O1` with its `source_span` moved, then in another source document whose package compiles to the same node ids | Equal identity |
| OI-02 | `O1` with another clause's `node_id` | Different identity |
| OI-03 | `O1` with ordinal 1, the second obligation of a structurally identical clause | Different identity |
| OI-04 | `O1` owned by another model | Different identity |
| OI-05 | `O1` with each of the resource ceilings, an embedded oracle, the harness symbol, the contract symbol, the subject path, the results, the solver, `unwind` and one option changed in turn | Each an equal identity |
| OI-06 | `K1` absent, then selected at two distinct checked occurrences of one node, then at a different checked constraint node | The base triple remains equal; the three selector forms have distinct Kani obligation identities, while non-Kani `O1` remains the base triple. |

## Expected Results

Each vector gives exactly its expected result: only the three components of
the base triple change the base identity; FR-196's selector changes Kani
bound-code identity only when that extension applies.
