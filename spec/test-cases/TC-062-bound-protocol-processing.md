---
id: TC-062
title: "Enforce every protocol resource boundary"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/NFR-020
    type: verifies
---
## Description

Verify exact-boundary acceptance and one-over-boundary resource-incomplete outcomes without executing business actions.

## Test Procedure

For every structural, role, message, branch, iteration, active-instance, observation and result limit, run one case exactly at the declared maximum and one exceeding it by the smallest representable amount. Mutate each comparison in both directions and substitute an action-capable test double.

## Expected Results

Every exact-boundary case remains eligible, every excess case returns a typed resource-incomplete result, both comparison mutants fail, and the action-capable double receives zero calls.

For each of the six compensation algebra limits of FR-059-AC-11, run an exact-ceiling case and a case one over, and a request member above its default; the exact case is admitted, the excess settles `limit-reached` with its `conformance.*` setting, and the above-default member is refused with no clamp.
