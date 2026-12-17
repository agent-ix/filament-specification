---
id: TC-218
title: "Kani model-domain harnesses"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-196
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-833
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
call and for an invariant check over all outcomes of admitted calls. Pass the
selection through the typed request item. Compare the request selector with
the assumption's source map, the retained run evidence and, on a refutation,
the replay evidence.

Run the positive and adverse selections through `fsl prove` using a
`native-prove/1` file with the item-level `state_constraint`. Compare that
public request's accepted selection and refusal path with the typed provider
request. For the undefined case, use an admitted pre-state where evaluating
the selected constraint dereferences an absent value; retain the exact
undefined-expression locus and identify the selected constraint in the
definedness obligation.

## Vectors

| Vector | Input | Expected result | Criteria |
| --- | --- | --- | --- |
| SC-01 | Select `x == 0`. The operation sets `x` to `0` from `0` and to `2` from `1`. | `proved`, reported as conditional on the identified `x == 0` constraint. The pre-state `x == 1` is excluded. | FR-196-AC-8 |
| SC-02 | Select `x == 0`. The operation sets `x` to `2` from either `0` or `1`. Replay with the reported pre-state and with the altered pre-state `x == 1`. | `refuted` with a replayable `preservation` counterexample from `x == 0` to `x == 2`. The failing outcome is checked even though it leaves the constraint. The altered pre-state cannot establish a refutation under the selected constraint. | FR-196-AC-8 |
| SC-03 | Select `x == 0`. The operation sets `x` to `1` from `0`. | `proved`, reported as conditional on the identified `x == 0` constraint. The invariant check includes the outcome `x == 1`. | FR-196-AC-8 |
| SC-04 | Use the SC-01 operation and select `x == 2`. | `inconclusive` with typed cause `kani_vacuous_proof`. The domain includes `2`, but no pre-state satisfies both the constraint and the invariant. | FR-196-AC-8 |
| SC-05 | Run the SC-01 operation with the selector absent, selecting `x == 0`, and selecting a different checked occurrence of the same `x == 0` node. Also select the distinct `x == 2` node. | The unconstrained item checks the failing call from `x == 1`. Each request and Kani obligation identity differs, with the same FR-201 base for all four. Each admitted selection is carried unchanged through generation and evidence. | FR-196-AC-9 |
| SC-06 | Replace SC-01's selector with a missing node, a missing ordinal on that node, an invariant occurrence, a checked constraint from another binding context, or a node outside the item's package. Send the valid selector to a model-check route and to a process provider named `kani`. | Each case is refused at the selector before a harness is generated. | FR-196-AC-9, FR-331-AC-98 |
| SC-07 | Compare the SC-01 proof in JSON and text, then apply the certified-proof guard. Run a preserving control with the selector omitted. | Both views identify the same checked occurrence as a pre-state condition, including on the withheld proof. With the selector absent, there is no constraint entry. | FR-331-AC-98 |
| SC-08 | Submit a `native-prove/1` `operation-contract` item with the selector, then mutate it to a point-bearing `handler` constraint, another route, and a constraint anchored to another context. | The exact current unpointed constraint is admitted and retained in request and obligation identity; each mutation is refused at `/items/0/state_constraint` before dispatch. | FR-833-AC-33, FR-196-AC-9 |
| SC-09 | Select a constraint whose Boolean evaluation is undefined on a candidate pre-state because a referenced optional value is absent. | `refuted` with `undefined-evaluation`, `obligation: definedness`; the diagnostic identifies the undefined expression and the obligation identity names the selected constraint. That pre-state is not silently removed from the search. | FR-196-AC-8 |
| SC-10 | Submit the same valid item through the public prove route and the typed request route, with selector absent and with two distinct checked occurrences. | Both routes preserve exact selection; absence and each occurrence have the request and Kani obligation identities required by FR-331 and FR-196. | FR-833-AC-33, FR-196-AC-9 |

## Expected Results

Every positive and boundary result matches FR-196; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results. The preserving operation is proved only when its pre-state satisfies all applicable premises and the selected invariant holds before and after every outcome. The breaking operation yields a `preservation` `contract-counterexample` naming the operation and carrying pre-state, arguments, returned result and post-state; replay reproduces the violation even when the same outcome also violates its postcondition or frame. The error outcome is checked for the invariant and result type invariant, the second context invariant remains a premise, and the empty admitted set settles `inconclusive` `kani_vacuous_proof`.
