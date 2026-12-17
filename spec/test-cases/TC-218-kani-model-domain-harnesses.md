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
  - target: ix://agent-ix/filament-specification/FR-485
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-341
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-382
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-201
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-520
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
the selected constraint on a context object dereferences an absent value.
Keep `context_object` bound to the operation receiver, retain the complete
pre-state population and arguments, and record null result/post-state because
no operation call occurs. Replay the counterexample and verify the same
undefined-expression locus and cause on some in-context object without
invoking the operation. Repeat once in a root context with no population.

## Vectors

| Vector | Input | Expected result | Criteria |
| --- | --- | --- | --- |
| SC-01 | Select `x == 0`. The operation sets `x` to `0` from `0` and to `2` from `1`. | `proved`; preservation is reported as conditional on the identified `x == 0` constraint, while initial-state remains unconditional. The pre-state `x == 1` is excluded from preservation. | FR-196-AC-8 |
| SC-02 | Select `x == 0`. The operation sets `x` to `2` from either `0` or `1`. Replay with the reported pre-state and with the altered pre-state `x == 1`. | `refuted` with a replayable `preservation` counterexample from `x == 0` to `x == 2`. The failing outcome is checked even though it leaves the constraint. The altered pre-state cannot establish a refutation under the selected constraint. | FR-196-AC-8 |
| SC-03 | Select `x == 0`. The operation sets `x` to `1` from `0`. | `proved`; preservation is reported as conditional on the identified `x == 0` constraint, while initial-state remains unconditional. The invariant check includes the outcome `x == 1`. | FR-196-AC-8 |
| SC-04 | Use the SC-01 operation and select `x == 2`. | `inconclusive` with typed cause `kani_vacuous_proof`. The domain includes `2`, but no pre-state satisfies both the constraint and the invariant. | FR-196-AC-8 |
| SC-05 | Run the SC-01 operation with the selector absent, selecting `x == 0`, and selecting a different checked occurrence of the same `x == 0` node. Also select the distinct `x == 2` node. | The unconstrained item checks the failing call from `x == 1`. Each Kani obligation identity differs, with the same FR-201 base for all four. The linked in-process provider has no request identity. Each admitted selection is carried unchanged through generation and evidence. | FR-196-AC-9 |
| SC-06 | Replace SC-01's selector with a missing node, a missing ordinal on that node, an invariant occurrence, a checked constraint from another binding context, or a node outside the item's package. Send the valid selector to a model-check route and to a process provider named `kani`. | Each case is refused at the selector before a harness is generated. | FR-196-AC-9, FR-331-AC-98 |
| SC-07 | Compare the SC-01 proof in JSON and text, then apply the certified-proof guard. Run a preserving control with the selector omitted. | Both views identify the same checked occurrence as a pre-state condition on invariant preservation, including on the withheld proof, and identify the independent initial-state obligation as unconditional. With the selector absent, there is no constraint entry. | FR-331-AC-98 |
| SC-08 | Submit a `native-prove/1` invariant item with the selector; mutate it to an initialization-point and a handler-point constraint, another item form, another route, a constraint anchored to another context, and a `native-analyze/1` request. Also submit a selector that is null or omits `occurrence`. | The exact current unpointed constraint is admitted and retained through the request. The null/missing-occurrence selector and prove-only member in `native-analyze/1` refuse the whole request `invalid-request`, exit `20`, naming the member path. Each well-formed but ineligible selection declines only its item with `invalid_runtime_input`/`invalid-value` and FR-520's native diagnostic. The selected occurrence is part of the Kani obligation identity. | FR-520, FR-833-AC-33, FR-196-AC-9 |
| SC-09 | In an invariant preservation item, select a constraint undefined for one candidate pre-state and one object in its context population; use a different receiver from the undefined object. Replay the resulting counterexample. | `refuted` with `undefined-evaluation`, `obligation: definedness`; `where.locus` identifies the undefined expression, the text diagnostic names the selected constraint as undefined before invocation, `violated` and obligation identity name the selected constraint, and `context_object` remains the receiver. The complete population and pre-state/arguments are retained with null result/post-state. Replay finds the same undefined locus/cause in the population without invoking the operation. | FR-196-AC-8, FR-485-AC-16, FR-485-AC-18 |
| SC-14 | Repeat SC-09 in a context with no population, so `self` is the root object and the selected constraint is undefined there. | `refuted` with the same definedness cause and constraint identity; `context_object` is `null`, the first part of `pre_state` carries root fields, and replay finds the same locus/cause without invoking the operation. | FR-196-AC-8, FR-485-AC-16, FR-485-AC-18 |
| SC-15 | Select `x == 0` for an invariant `x == 0`; the operation preserves `x == 0`, but the initial state is `x == 1`. | `refuted` at `initial-state`: the selected constraint limits preservation pre-states only and does not exclude the violating initial state. | FR-196-AC-8, FR-196-AC-9 |
| SC-10 | Submit the same valid item through the public prove route and the typed request route, with selector absent and with two distinct checked occurrences. | Both routes preserve exact selection; absence and each occurrence have distinct Kani obligation identities. The linked in-process provider has no request identity. | FR-833-AC-33, FR-196-AC-9 |
| SC-11 | Use a context population with two objects, and a constraint true for the receiver but false for the other object; check an invariant with two bound operations in its context. | The constraint is evaluated for both objects on each operation's independent pre-state. The candidate is excluded before either call; no call uses receiver-only constraint evaluation or state from the preceding operation. The initial-state obligation remains unchanged. With no admitted call, the preservation check is vacuous under FR-196-AC-8. | FR-196-AC-8 |
| SC-12 | Make the selected constraint undefined at every candidate that satisfies the ordinary pre-state premises. | The item is still `refuted` with `undefined-evaluation`/`definedness` before invocation; it does not become vacuous. | FR-196-AC-8 |
| SC-13 | Make the selected constraint undefined only at a state excluded by an ordinary declared-domain, invariant or effective-precondition premise; make the ordinary admitted candidate set empty. | The selected constraint is not evaluated at that excluded state; the existing empty-premise rule settles the preservation check `inconclusive` with `kani_vacuous_proof`, not `refuted`. | FR-196-AC-8 |

## Expected Results

Every positive and boundary result matches FR-196; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results. The preserving operation is proved only when its pre-state satisfies all applicable premises and the selected invariant holds before and after every outcome. The breaking operation yields a `preservation` `contract-counterexample` naming the operation and carrying pre-state, arguments, returned result and post-state; replay reproduces the violation even when the same outcome also violates its postcondition or frame. The error outcome is checked for the invariant and result type invariant, the second context invariant remains a premise, and the empty admitted set settles `inconclusive` `kani_vacuous_proof`.
