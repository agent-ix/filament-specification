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

## Expected Results

Every positive and boundary result matches FR-196; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results. The preserving operation is proved only when its pre-state satisfies all applicable premises and the selected invariant holds before and after every outcome. The breaking operation yields a `preservation` `contract-counterexample` naming the operation and carrying pre-state, arguments, returned result and post-state; replay reproduces the violation even when the same outcome also violates its postcondition or frame. The error outcome is checked for the invariant and result type invariant, the second context invariant remains a premise, and the empty admitted set settles `inconclusive` `kani_vacuous_proof`.
