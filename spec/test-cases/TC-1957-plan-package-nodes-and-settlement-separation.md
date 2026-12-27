---
id: TC-1957
title: "Plan package nodes and separation from verification settlement"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-807
    type: verifies
---

# TC-1957: Plan package nodes and separation from verification settlement

## Description

Verify the nodes the planner reads and its separation from FR-492. Scope: FR-807-AC-1 to FR-807-AC-4.

## Test Procedure

1. Plan from a package with and without its temporal clause node.
2. Send a planner settlement request carrying a plan outcome as a slot result.
3. Run FR-650-AC-1's counter plan and TC-986 case 1's admitted settlement
   at default limits. Rerun both with only the settlement request's
   `limits.max_steps` set to 1. Then rerun both with only the plan search's
   `plan_search.max_states` set to 1.
4. Check an invariant over a reported plan's execution.

## Expected Results

- Step 1: plans, then the policy refused.
- Step 2: `invalid_runtime_input` at `/slots/<i>/result`.
- Step 3: At defaults, the counter plan is `optimal` and the settlement is
  `proved`. With the settlement bound set to 1, the settlement is
  `incomplete` with `limit-reached` naming `max_steps`, value 1 and setting
  `planner.max_steps`, and the plan run is unchanged. With the plan search
  bound set to 1, the plan outcome is `incomplete` with `limit-reached`
  naming `max_states`, value 1 and setting `plan_search.max_states`, and the
  planner settlement is unchanged.
- Step 4: the item settles on its own.
