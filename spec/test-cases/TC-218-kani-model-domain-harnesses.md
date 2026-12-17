---
id: TC-218
title: "Kani model-domain harnesses"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-196
    type: verifies
---

# TC-218: Kani model-domain harnesses

## Description

Generate boundary harnesses from exact domains and inspect missing-bound, unsupported and obligation accounting. For FR-196-AC-7, exercise a bounded state model with a context invariant and a bound operation whose effective precondition admits a preserving transition; include a second context invariant, an applicable receiver type invariant, and a returned-error outcome. Also exercise a bound operation that changes the state so the selected invariant fails after the call while the operation's postcondition or frame also fails, and one whose precondition leaves no admitted state.

## Test Procedure

Use the subject and inputs named by FR-196. Execute its positive case, each declared boundary, and each explicit refusal/non-conclusive mutation through the real local Rust boundary; compare the complete typed result and artifact accounting with the criterion.

For FR-196-AC-8, prove preservation of `x <= 1` over a single receiver whose
field `x` has the bounded domain `0..=2`. The bound operation has no arguments,
admits every input allowed by the invariant and may modify `x`. For each
vector, inspect the generated harness for the constraint assumption before the
call and for an invariant check over all outcomes of admitted calls.

## Vectors

| Vector | Input | Expected result | Criteria |
| --- | --- | --- | --- |
| SC-01 | Select `x == 0`. The operation sets `x` to `0` from `0` and to `2` from `1`. | `proved`, reported as conditional on the identified `x == 0` constraint. The pre-state `x == 1` is excluded. | FR-196-AC-8 |
| SC-02 | Select `x == 0`. The operation sets `x` to `2` from `0`. | `refuted` with a replayable `preservation` counterexample from `x == 0` to `x == 2`. The failing outcome is checked even though it leaves the constraint. | FR-196-AC-8 |
| SC-03 | Select `x == 0`. The operation sets `x` to `1` from `0`. | `proved`, reported as conditional on the identified `x == 0` constraint. The invariant check includes the outcome `x == 1`. | FR-196-AC-8 |
| SC-04 | Use the SC-01 operation and select `x == 2`. | `inconclusive` with typed cause `kani_vacuous_proof`. The domain includes `2`, but no pre-state satisfies both the constraint and the invariant. | FR-196-AC-8 |

## Expected Results

Every positive and boundary result matches FR-196; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results. The preserving operation is proved only when its pre-state satisfies all applicable premises and the selected invariant holds before and after every outcome. The breaking operation yields a `preservation` `contract-counterexample` naming the operation and carrying pre-state, arguments, returned result and post-state; replay reproduces the violation even when the same outcome also violates its postcondition or frame. The error outcome is checked for the invariant and result type invariant, the second context invariant remains a premise, and the empty admitted set settles `inconclusive` `kani_vacuous_proof`.
