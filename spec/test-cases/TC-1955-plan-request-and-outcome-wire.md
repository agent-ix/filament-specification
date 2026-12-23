---
id: TC-1955
title: "Plan request admission and outcome document"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-805
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-322-AC-519
    type: verifies
---

# TC-1955: Plan request admission and outcome document

## Description

Verify the outcome document members, native receiver/outcome identity, exits and the request reader. Scope: FR-805-AC-1 to FR-805-AC-11, FR-805-AC-13 and FR-322-AC-519.

## Test Procedure

1. Run FR-650-AC-1's request.
2. Run an infeasible and an incomplete request.
3. Run a decimal-objective request.
4. Send requests with an unknown member, a duplicate policy, a string `policy` and a zero limit.
5. Run a request whose certificate is rejected.
6. Run the counter at goal 21, the counter with `plan_search.max_states` 2 and a hybrid request with no hybrid provider.
7. Read `objective.value` of FR-650-AC-1, FR-810-AC-3 and FR-809-AC-2.
8. Send `limits.max_steps`, `limits.max_work` and `accounting.steps` bare and under a host `synthesis` member, and hybrid requests with `dwell_grid` 1/2, `1` and `0/1`, and one carrying `initial`.
9. Use TC-1950 steps 6 and 7 to read a multiple-outcome receiver-bearing
   step, a singleton receiver-bearing step and a singleton receiverless
   step. Resolve the receiver's exact reference triple against the supplied
   initial world. Also use TC-2037 step 8's mixed receiver types.
10. Through FR-650's plan-substitution library seam,
    supply the three-outcome step with its ordinal omitted, then with
    ordinals `-1`, `3`, `0.5` and `"0"`, and with another in-range ordinal
    while keeping its original post-state. Supply the singleton with an
    ordinal of `0`. Separately omit a required receiver, add a receiver
    to the receiverless step, or substitute the wrong operation's receiver
    type. Repeat the malformed identity values through FR-650's
    certificate-tamper seam on a named internal successor record. Neither
    seam is reachable through a plan request, and the wire certificate
    summary is not the tamper input.
11. Use TC-1954 step 6's `(0,S0)` and `(1,S0)` pair. Substitute a valid
    one-step plan choosing each ordinal in turn, with recorded post-state
    `S0`, true goal, empty policy and length domain `Int[1,1]`. Then tamper
    the internal potential certificate by replacing the first pair's claimed
    ordinal with the second, retaining the other record unchanged. This
    creates a duplicate identity and loses the first edge even though the
    two target post-states are equal.
12. Run TC-1953 step 6's goal `true` request with `NotFour` and read the
    whole outcome document.
13. Run FR-810-AC-3's O3 request, which states `i2` `{"work_units": 2000000}`, again with `i2` absent, again stating the published default of `i2.work_units`, 1,000,000 work units (FR-461), and with `i2` `{"work_units": 1}`; send `i2` `{"nodes": 1}`, `{"work_units": 0}` and `{"work_units": "5"}`, bare and under a host `synthesis` member. Send `i2` `{"work_units": 2000000}` on a value synthesis request.

## Expected Results

- Step 1: the members as stated, exit 0.
- Step 2: `plan` null, closure certificate, exit 10; `cause`, exit 22.
- Step 3: the run value form, not a JSON float.
- Step 4: the four refusals at their pointers, exit 20.
- Step 5: `rejected` with `rule` and `entry`.
- Step 6: every member present; `null` objective value, plan, replay and bound; certificate and certification as FR-805 "Members by status" states.
- Step 7: `{"type": "integer", "value": "3"}`, the `rational` `60/1` with `unit` `min`, the `rational` `3/4`.
- Step 8: `unknown-member` at the bare and the `/request/synthesis`-prefixed pointers; the half grid admitted, then `wrong-value-kind` and `invalid-value` at `/dwell_grid`; `unknown-member` at `/initial`.
- Step 9: the receiver-bearing steps write the FR-181 typed reference
  exactly, including universe, object type and object identity. Only the
  three-outcome step has `outcome_ordinal` (2 when it selects `S2`);
  singleton ordinals and receiverless receivers are absent, never null.
- Step 10: plan substitution produces method failure, exit `30`, naming
  step 0, the operation and offending supplied member when present; no
  plan outcome document is written. The internal certificate edit rejects
  `closure` at the named entry, with FR-650's existing demotion contract.
- Step 11: both valid substituted plans replay successfully as different
  step identities selecting different results; no extra wire result
  member is needed, and changing a valid ordinal alone is not a defect.
  The certificate edit rejects `closure` at its entry because the supplied
  identity claims do not equal the complete rederived outcome-edge set.
  The result is demoted to `feasible`, `uncertified`, never `optimal`.
- Step 12: `status` `inconclusive`, `cause` `{"type": "no-instance"}`,
  `objective.value`, `plan`, `replay`, `certificate`, `certification` and
  `bound` `null`, all four `explored` counts zero, every member present,
  exit `22`.
- Step 13: with the stated bound O3 plans as FR-810-AC-3; the run with `i2` absent and the run stating the default value have the same outcome, exit code and written document (both plan, or both refuse `stage_limit_exceeded`/`work-budget-exceeded` at stage `package_read`, exit `20`, details `setting` `i2.work_units` and `bound` 1000000, with no plan outcome document), and any difference between them fails the step; with 1 the request refuses `stage_limit_exceeded`/`work-budget-exceeded` at stage `package_read`, exit `20`, details `setting` `i2.work_units` and `bound` 1, and no plan outcome document is written; the three malformed forms refuse `unknown-member` at `/i2/nodes`, `invalid-value` and `wrong-value-kind` at `/i2/work_units` (prefixed `/request/synthesis` under a host member), exit 20. The value synthesis request with `i2` refuses `unknown-member` at `/i2` once the kind is known, after a package read that `i2` still bounds.
