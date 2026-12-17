---
id: TC-274
title: "Vacuous Kani proof settles inconclusive"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
---

# TC-274: Vacuous Kani proof settles inconclusive

## Description

Show that when Kani reports success with zero SUCCESS checks, both the
retained `KaniOutcome` and the FR-331 item result report inconclusive with
the same typed vacuity cause.

## Preconditions

- CG #50: the CG replay adapter and parity comparator exist.
- AD-016 arrow 6 `KaniOutcomeKind` closed-set map (kind 1 `Proved`, kind 10
  `Inconclusive`).

## Test Procedure

Supply Kani success evidence with the indicated SUCCESS-check count to the
run-result producer. Read the retained `KaniOutcome` and the mapped FR-331
item record, including their kinds and any typed cause.

## Vectors

| Vector | Mutation | Expected result | Criteria |
| --- | --- | --- | --- |
| VC-01 | Reported success with zero SUCCESS checks in the obligation | Retained outcome `Inconclusive` and item result `inconclusive` both carry `kani_vacuous_proof` | FR-331-AC-8 |
| VC-02 | Reported success with one or more SUCCESS checks in the obligation | Retained outcome `Proved` and item result `proved` carry no vacuity cause | FR-331-AC-8 |
| VC-03 | Inspect the closed result kind used for vacuity | Vacuity uses the existing `inconclusive` result with a typed cause | FR-331-AC-8 |

## Expected Results

VC-01 checks the retained outcome as well as the public result, so projecting
`inconclusive` from a retained `Proved` outcome fails the control. VC-02 checks
the positive SUCCESS count path and VC-03 checks the existing result kind.
