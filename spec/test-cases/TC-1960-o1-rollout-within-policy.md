---
id: TC-1960
title: "Reference case O1: rollout within policy"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-810
    type: verifies
---

# TC-1960: Reference case O1: rollout within policy

## Description

Run reference case O1's published example through the planner, verify its
receiver-scoped operation frames, and check every state of its plan with the
native evaluator. Scope:
[FR-810-AC-1 and FR-810-AC-7](../functional/analysis/FR-810-plan-and-optimize-the-six-reference-cases.md).

## Test Procedure

1. Read O1's published `model.semantic-ir.json` and `unit.native`. Check
   that the model grants only receiver-scoped `state` writes for `drain`
   and `rejoin`, and only receiver-scoped `state` and `version` writes for
   `upgrade`, using the existing model contract's `modifies_receiver`
   member with empty `modifies`, `creates` and `deletes` arrays.
2. Read O1's published `plan.json` and verify that its `accounting` member
   is exactly `{"work_units": 100000000}`. Run that request, with its sibling
   snapshot and checked unit, without a caller accounting override.
   Compare the returned operation/receiver sequence and exact objective
   with FR-810-AC-1.
3. Compare each step's pre and post states: only that step's selected
   receiver may change. Evaluate every state against every model rule and
   `KeepServing`, including the initial and final states.
4. Check the returned `potential` certificate and replay the returned plan
   natively with its recorded receivers and outcome identities.

## Expected Results

- Step 1: all three operations carry exactly the receiver-scoped grants
  FR-810 states; no operation grants population-wide writes.
- Step 2: the request configures only `accounting.work_units` at
  `100000000`; every other accounting counter retains its published
  default. The result is `optimal`, length and exact objective 15, with
  exactly the 15-operation/receiver sequence FR-810-AC-1 states and all five
  servers serving on the new version in the final state. The configured
  allowance is not a reported consumed-work count or a minimum bound.
- Step 3: every nonreceiver field is unchanged across each step; every
  model rule holds and at least three servers are serving in every state.
- Step 4: the `potential` certificate is accepted, certification is
  `certified`, and native replay reports `reproduced` for all 15 steps.
