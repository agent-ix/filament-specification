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
  - target: ix://agent-ix/filament-specification/FR-272
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-483
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-834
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
| SC-16 | Repeat SC-09 with the receiver's constraint defined false and a later context object's constraint undefined. Keep the ordinary pre-state premises true. | The later observation still refutes with `undefined-evaluation`/`definedness`, at the same inner locus as replay. The earlier false does not mask the undefined observation, and no operation is invoked. The selected occurrence is retained in the source map, result and replay. | FR-196-AC-8, FR-196-AC-9 |
| SC-10 | Submit the same valid item through the public prove route and the typed request route, with selector absent and with two distinct checked occurrences. | Both routes preserve exact selection; absence and each occurrence have distinct Kani obligation identities. The linked in-process provider has no request identity. | FR-833-AC-33, FR-196-AC-9 |
| SC-11 | Use a context population with two objects, and a constraint true for the receiver but false for the other object; check an invariant with two bound operations in its context. | The constraint is evaluated for both objects on each operation's independent pre-state. The candidate is excluded before either call; no call uses receiver-only constraint evaluation or state from the preceding operation. The initial-state obligation remains unchanged. With no admitted call, the preservation check is vacuous under FR-196-AC-8. | FR-196-AC-8 |
| SC-12 | Make the selected constraint undefined at every candidate that satisfies the ordinary pre-state premises. | The item is still `refuted` with `undefined-evaluation`/`definedness` before invocation; it does not become vacuous. | FR-196-AC-8 |
| SC-13 | Make the selected constraint undefined only at a state excluded by an ordinary declared-domain, invariant or effective-precondition premise; make the ordinary admitted candidate set empty. | The selected constraint is not evaluated at that excluded state; the existing empty-premise rule settles the preservation check `inconclusive` with `kani_vacuous_proof`, not `refuted`. | FR-196-AC-8 |

### Linked deposit on the public commands

Use FSL source and an imported account domain document in the checked
account syntax. The root has a complete `balance` field and no population,
so the context reference is null. Declare signed `balance` in `0..7` and
`amount` in `1..3`, and bind the object, field, method, receiver and
parameter through an FR-450 relation. The only operation is `deposit`.
Use the entry condition `balance <= 4` and the postcondition
`new balance >= old balance + amount`. The Rust library declares
`pub struct Account { pub balance: i64 }` and
`pub fn deposit(&mut self, amount: i64) { self.balance += amount; }` on
`Account`.

Run public `fsl prove` with `native-prove/1` and two named bounded Kani
items in precondition/postcondition order, resolved manifest and launcher,
default unwind and no certified-only requirement. Run public `fsl generate`
on the same source, with an explicit subject and ceilings, selecting the
same two clauses. Exercise the controls independently.

| ID | Control | Expected observation | Criteria |
| --- | --- | --- | --- |
| KP-01 | Correct deposit | Generate the no-call entry check and the linked postcondition check. Scope for the entry check contains the balance read over `0..7`. Balances `0..4` give true and `5..7` give defined false. The entry proof checks definedness over all eight balances. The postcondition scope retains both declared ranges and the authored condition, admitting exactly 15 pairs. Inspect the generated clause expressions for calls to the public `filament_exact::order_numbers` for both comparisons and `filament_exact::evaluate_integer_arithmetic` for the postcondition's whole-number addition. Observe the actual postcondition call in the harness, a genuine tool record, reachable admission covers and a positive successful goal-check count excluding covers for each proof. Each settles `proved`/`uncertified` with no native replay trust. | FR-196-AC-10, FR-196-AC-11, FR-833-AC-34 |
| KP-02 | Replace only the method body with `let _ = amount;` | The precondition stays proved. Any admitted pair reproduces a postcondition violation in one native call, with unchanged balance and positive amount. FSL reports the checked names and original clause, a canonical `contract-counterexample`, the actual observation and replay trust in JSON and text, exit 10. A held goal or altered abstraction image settles `replay-parity` and publishes no counterexample. A backend failure without that observation cannot refute. | FR-485-AC-22, FR-331-AC-100, FR-520-AC-25, FR-833-AC-34 |
| KP-03 | Rename only the Rust method | The same precondition still generates and proves. Only the postcondition settles by the `invalid-request` disposition, with `missing_declaration`/`missing-name` naming `deposit` with its owner and site, exit 20. The postcondition has no artifact, process or executed version. Separately exercise an already bound oracle missing a referenced model element and retain its `declined/incomplete-input` result and original diagnostic. | FR-196-AC-10, FR-272-AC-36, FR-833-AC-34 |
| KP-04 | Separately select a postcondition operand missing exact lowering or qualified agreement | The item settles `unsupported` with the precise checked form and reason, retaining operation and domain when agreement is missing. It emits no artifact or proof process, exit 21. | FR-272-AC-36, FR-833-AC-34 |
| KP-05 | Independently force an inner precondition expression at balance 7 to be undefined, then to stop at an attributed accounting charge. Run undefinedness both without a Rust link and with a bound input layout. | The no-link witness records the exact operation anchor, model inputs and null outputs, with `bound: false` and no `concrete`. The bound witness also records the concrete inputs and their checked mapping, with null concrete outputs. Neither invokes user code or carries replay trust. A reached denied charge settles `inconclusive/evaluation-stopped` with the original accounting payload and no witness. In both cases the provider result carries the inner expression at `cause.where.locus` and has no top-level `where`. The native result gets its claim-level `where` from the selected clause at the original request index and preserves the distinct inner occurrence at `cause.where.locus`. An enforced process ceiling independently settles `incomplete/limit-reached`. | FR-196-AC-10, FR-483-AC-3, FR-485-AC-22, FR-331-AC-99, FR-520-AC-25 |
| KP-06 | Compare the TC-431 zero-success reports for a failed goal, a reached evaluation stop and a clean cover-only report. Separately omit a required summary and remove or alter one member's recorded range or premise. | The failed goal proceeds to replay and refutes only after confirmation. The evaluation stop retains its locus and original cause. The clean cover-only report gives no proof credit and settles vacuity. The missing summary is a typed tool failure. The missing or unequal per-member evidence prevents proof credit before scope is joined. | FR-196-AC-11, FR-331-AC-99, FR-331-AC-100 |
| KP-07 | Compare a probe-version mismatch with an executed stop, and a replay build stop with a nonreturning native call | The mismatch has both observations and no executed version. An executed stop retains the actual proof tool record. Replay trust is absent at a build stop and present after the attempted call, with the original nonreturn variant and available status/signal. | FR-272-AC-36, FR-331-AC-100, FR-520-AC-25 |
| KP-08 | After obtaining genuine failed-goal playback from the forgot-deposit proof, replace the original source's method body with the correct deposit before native replay. Separately substitute the capture offered to replay, then exercise a native process exit with a status and no record. | With the original capture retained, the single invocation still observes the unchanged balance from the original body. The substituted capture settles `inconclusive/replay-refused` with `source_capture_refused` in phase `replay_prepare`, with no call, trust or witness. The process exit retains `exited_without_record` and its available exit code without an inferred observation. | FR-485-AC-22, FR-331-AC-100 |
| KP-09 | Present a successful projected precondition report without an admitted total completion for an omitted slot. Use a known inhabited slot with a proved completion as the positive control. | The first report's reached cover gives no proof credit and the otherwise clean item is inconclusive. The positive reaches a qualified admission cover and can prove. | FR-196-AC-10 |
| KP-10 | After successful initialization for a linked invariant, run two required preservation members. The first has no admitted pair. Give the second a reproduced violation, then a decisive evaluation stop in a separate run. | The second member runs despite the earlier provisional vacuity. The first run publishes the second member's confirmed witness. The second run keeps its evaluation stop and publishes no witness. When every later member succeeds instead, the first member's vacuity settles the item. | FR-196-AC-11, FR-331-AC-99 |
| KP-11 | Select the same linked Kani form with a known unbounded type and no finite bound in native generate and prove. Use a form whose lack of bound is discovered by the selected generator. | Both outcomes settle `requires-bound` for the item and preserve the same checked `record.bound_site`. Neither produces a diagnostic or artifact. Generate with an output directory produces no artifact file for that item. | FR-520-AC-25, FR-834-AC-27 |
| KP-12 | In a populated model with no Rust link, select an account receiver with balance 0 for a precondition that divides by `self.balance`. Include a different account with balance 1. | The canonical witness retains the receiver reference in `context_object`, that receiver's fields as the prefix of `pre_state.fields`, and both population entries. Replay binds `self` to the selected receiver and reproduces the undefined division with zero calls. Replacing the reference and field prefix with the balance-1 account makes the violation fail to reproduce. | FR-485-AC-18, FR-485-AC-22 |
| KP-13 | Use `self.balance / (2 - amount) >= 0` as the precondition with balance 4 and admitted amounts 1 and 2. Present a candidate projection retaining only balance and completing the omitted amount with 1. | The proposed completion is admitted and evaluates to true, but the other admitted full input with the same projection reaches division by zero. The projected cover earns no credit because evaluation equivalence fails. A full-input check reaches the undefined expression at amount 2 and can refute only when it reproduces. | FR-196-AC-10 |

Do not patch generated code. If the exact arithmetic path reaches a tool
limit, record its actual value and typed stop. This does not qualify the
successful first run.

## Expected Results

Every positive and boundary result matches FR-196; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results. The preserving operation is proved only when its pre-state satisfies all applicable premises and the selected invariant holds before and after every outcome. The breaking operation yields a `preservation` `contract-counterexample` naming the operation and carrying pre-state, arguments, returned result and post-state; replay reproduces the violation even when the same outcome also violates its postcondition or frame. The error outcome is checked for the invariant and result type invariant, the second context invariant remains a premise, and the empty admitted set settles `inconclusive` `kani_vacuous_proof`.
