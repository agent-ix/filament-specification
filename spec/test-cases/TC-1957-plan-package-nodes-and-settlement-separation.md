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
3. Run the plan search and the FR-492 settlement with their default limits.
   Then rerun both with the settlement request's `limits.max_steps` set to 1
   and the plan search's limits at their defaults. Finally, rerun both with
   `plan_search.max_states` set to 1 and the settlement limits at their defaults.
4. Check an invariant over a reported plan's execution.

## Expected Results

- Step 1: plans, then the policy refused.
- Step 2: `invalid_runtime_input` at `/slots/<i>/result`.
- Step 3: The plan run is unchanged when only the settlement bound changes.
  The planner settlement is unchanged when only the plan search bound changes.
- Step 4: the item settles on its own.
