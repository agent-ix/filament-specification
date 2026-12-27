---
id: TC-1951
title: "Plan search bounds, meters and completeness"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-801
    type: verifies
---

# TC-1951: Plan search bounds, meters and completeness

## Description

Verify the planner's stage-owned limits, cancellation, node merging and the separation from the verification planner's limit. Scope: FR-801-AC-1, FR-801-AC-3 to FR-801-AC-6, FR-801-AC-8 and FR-801-AC-9.

Construct the native library fixture with domain package identity
`example/plan-invocation` as follows.
The selected model alias is `M`, the grammar is `M::Device`, and its
single complete population `devices` contains exactly the live receiver
`d0`. Its only direct attribute is required `v: Int[0,2]`, initially 0,
so FR-322 exposes `Reach.final.v` directly as well as the population's
object record. There are no supertypes, other attributes or operations,
creation/deletion effects, invariants, or policy clauses.
In declaration order its operations are `blocked()` (no result, false
precondition, empty frame and true postcondition)
and `choose(): Int[0,1]` (precondition true, frame only `self.v`, postcondition
`result = 0`). The native frame domain is all three `v` values times both
result values: six raw trials, three accepted pairs `(0, S0)`, `(0, S1)`,
`(0, S2)`, where `Si` is the same world with `d0.v = i`. Their full
canonical state keys order `S0`, `S1`, `S2`; all identities, populations
and other fields stay fixed. All invariants are true. The length domain
is `Int[1,1]`, the goal is false, and the policy list is empty. No initial
goal evaluation occurs because length 0 is outside that domain.
Limits other than the one being tested permit complete enumeration and
certificate checking; the default objective is `length`.

## Test Procedure

1. Run FR-650-AC-1's request with `plan_search.max_states` 2, then 1000.
2. Cancel a run; run one past its deadline.
3. Plan over a model where `inc, dec` returns to the start.
4. Plan with a goal reading `Reach.steps[0]`.
5. Run FR-650-AC-1's counter plan and TC-986 case 1's admitted settlement at
   default limits. Repeat the settlement with `limits.max_steps` set to 1 and
   rerun the plan search at defaults. Then run the plan search with each of
   `--limit plan_search.max_work=1`, `--limit plan_search.max_steps=1` and
   `--limit plan_search.max_check_work=1`.
6. Over the counter, run twice with `plan_search.max_states` 2 and twice with `plan_search.max_states` 1.
7. Run the native invocation fixture with sufficient limits. Repeat with
   reversed raw trial generation order, which must not affect the canonical
   outcome list.

## Expected Results

- Step 1: `incomplete` naming `plan_search.max_states`, then `optimal`.
- Step 2: `cancelled{source: requested}` and `cancelled{source: deadline}`, best plan as `feasible`, never `infeasible`.
- Step 3: `states` counts distinct nodes.
- Step 4: no merging; `optimal` with first step `double`.
- Step 5: At defaults, the counter plan is `optimal` and the settlement is
  `proved`. The bounded settlement is `incomplete` with `limit-reached`
  naming `max_steps`, value 1 and setting `planner.max_steps`. The rerun of
  the plan is still `optimal` with the same effective limits. Each of the
  three CLI settings refuses as an unknown setting name (FR-461-AC-4).
- Step 6: `explored.states` 2 and 1, plan `null`, each pair byte-identical.
- Step 7: `infeasible`, `explored.states` 4: the initial node and the three
  distinct outcomes of `choose`; `blocked` is disabled and adds no node, and
  the three rejected result-1 trials add none. Both trial-generation orders
  give equal outcomes and counts.
