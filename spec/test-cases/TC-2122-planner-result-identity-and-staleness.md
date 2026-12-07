---
id: TC-2122
title: "Planner result identity and staleness"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-492
    type: verifies
---

# TC-2122: Planner result identity and staleness

## Description

Verify FR-492-AC-20 to FR-492-AC-22: the inner
`filament.planner-result/v1` is paired with its exact FR-492 request, a
substituted discharge reference is rejected without re-settlement, and a
result for changed request inputs is invalidated without becoming a
settlement outcome. The outer FSL `quire.planner-result/v1` envelope is a
separate contract and is not changed by this case.

## Test Procedure

1. Settle a composition request whose `rely` slot is discharged by a
   `discharges` entry selecting one proved guarantee from the `guarantees`
   pool. Read the planner result and retain its `request` and `discharge`.
2. With the original request unchanged, replace only the result discharge's
   `by.guarantee` index with another in-range pool index that names a valid
   proved guarantee for the same subject. Present the altered result for
   reuse without invoking settlement.
3. Separately change one premise result pair, one guarantee pool entry, the
   request discharge selection, and one effective limit while retaining the
   earlier planner result. For each change, present the prior result for reuse
   without invoking settlement.
4. Present a same-request result with a checked counterexample, then a
   same-request result with a typed missing capability.

## Expected Results

1. The inner planner result contains the complete original
   `filament.planner-settlement/v1` request and the discharge reference names
   the selected pool index.
2. The consumer rejects the altered result at the differing
   `by.guarantee` member. It invokes no provider and writes no new planner
   result.
3. Each prior result is marked invalidated and discarded as stale. None has
   an FR-360 settlement value, and none is reported as `refuted`,
   `unsupported`, `incomplete`, `inconclusive` or unavailable input.
4. The checked counterexample remains `refuted`; the missing capability
   remains `unsupported`. Both answer the unchanged exact request.
