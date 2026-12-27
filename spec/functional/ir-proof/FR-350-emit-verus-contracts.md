---
id: FR-350
title: "Emit Verus contracts from FSL state contracts"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-010
    type: references
  - target: ix://agent-ix/filament-specification/FR-196
    type: references
  - target: ix://agent-ix/filament-specification/FR-353
    type: references
  - target: ix://agent-ix/filament-specification/FR-354
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-833
    type: references
  - target: ix://agent-ix/filament-specification/FR-838
    type: references
---

# FR-350: Emit Verus contracts from FSL state contracts

## Description

When Verus generation is requested for a named implementation Rust
function, the backend SHALL derive each supported authored `requires`,
`ensures` or loop invariant clause from the function's bound FSL state
contract. It SHALL identify separately any generated representation
obligation and record the Verus version and options it ran.

The exact meanings of supported shapes and rule kinds, including representation
and result limits, SHALL be those in
[FR-838](./FR-838-define-proof-meaning-for-every-shape-and-rule-kind.md).
Verus may settle a universal code obligation only when every generated
representation, arithmetic, precondition, postcondition, frame, and induction
obligation is discharged. The bound program follows [FR-840](FR-840-lower-checked-proof-programs.md).

## Inputs

Target-neutral items carrying a FSL state contract (pre/post obligations and
loop invariants), the named implementation Rust function the contract is
bound to through the FR-353 abstraction relation, and the Verus options.

## Outputs

Rust source annotated with Verus `requires`/`ensures`/`invariant` clauses and
complete accounting, a `requires_bound`/`unsupported` disposition, or
generation failure.

## Behavior

Verus registers under the same AD-010 provider contract as Kani and the SMT
backend. Emission targets only the named implementation Rust function.
Authored preconditions lower to `requires` over the function's bound
inputs. Authored postconditions lower to `ensures` over inputs, result and
any bound framed state. Each supported loop invariant encodes the declared
invariant at the loop's admitted state boundary. Missing model bindings
receive the FR-353 refusal. Verus verifies each item through the same
FR-290 negotiation path as Kani and SMT and records the FR-331 result after
dispatch. A caller MAY select Verus under FR-290 to prove an exact code rule
that Kani cannot prove within the fixed budget. This selection applies the
same resource ceilings. A refuted clause returns with a counterexample
whose replay reproduced the violation under FR-197 and FR-485. The evidence
names the checked claim occurrence, relation
and resolved implementation inputs, the named function, and the actual
tool version and options used. A completed run that discharges every emitted
obligation settles `proved` with the FR-331 `verus` basis and FR-354
`uncertified` certification. A completed run that reports an undischarged
obligation and has no replayed counterexample settles `inconclusive` with
`verus-obligation-unproved`. It carries no counterexample or proof basis.
Tool failures, cancellations and resource limits retain their FR-331 categories.

When Verus verification is unavailable, a claim whose model-level
obligation the registered SMT backend already settled `proved` keeps that
settlement and its FR-354 certification and records a warning naming the
absent Verus verification capability. This retained settlement concerns the
model obligation. A separately routed Verus verification item follows the
FR-290 tool-availability rule. A capability advertised by no registered
backend remains `unsupported`.

### Mathematical integer scope

Interpret mathematical integers exactly in verification conditions. For a
fixed-width Rust binding, a request explicitly restricted to a representable
domain may prove just that domain. Its FR-331 scope SHALL record the effective
domain; it confers no proof over all mathematical integers. A universal code
obligation on an arbitrary-precision representation requires a verified view
and executable receipts for the reached operations and dependencies over the
whole admitted domain, as required by ADR-005 §§4 and 8.3. Bind the receipts
to the concrete declarations, source, target, laws and domains. Executable
receipts require proof of the corresponding operations over that domain.
An unsupported executable representation settles `unsupported` with
`unsupported_projection`/`unsupported-requested-capability` before dispatch
for the original extent. A separately proved model theorem keeps its model
scope.

### Initial Verus delivery

The ConfigVersion example fixes the observation convention. The linked provider SHALL apply that convention to every applicable universal obligation, including frames, preservation, relations and simulation. It SHALL verify the original Rust body with representation, termination and safety obligations.

The linked backend identity is `verus`. It advertises
`(operation-contract, unbounded)` with no finite-bound `domains`. The
[FR-483 linked Verus check arm](FR-483-settle-backend-items-at-the-check-arm.md#linked-verus-check-arm)
applies the selected checked rule after the shared negotiation. The
[FR-485 extent](FR-485-check-operation-contract-items.md#extent) retains the
unbounded covering population of ConfigVersion. This route needs no
enumeration of that population.

The example covers the selected checked VersionAdvances postcondition
on ConfigVersion. The generator takes the Rust function identity from
the authored FR-353 operation binding, which names
`store::Version::attempt_update` in the worked example. It resolves that
identity in the library target selected under FR-833. Read the Boolean
return value as `result`, the
referenced receiver field at exit as the current read, and that field at
entry as `pre`. Emit the selected postcondition and its representation
obligations. An explicitly selected authored precondition for the same checked
operation, owner and binding context is an additional, separate `requires`
over the entry observations. A selected-clause projection without additional premises remains unconditional over its representation range. A whole operation check retains all mandatory effective premises.

For a referenced dimensionless `Int[L,U]` field bound directly to an
`i64` field, the generator SHALL require the entire inclusive model range
to be representable in the Rust field. It SHALL interpret each field
read as its exact mathematical integer and evaluate contract arithmetic
in that domain. Where the Rust entry type admits values outside the
declared model range, the generator SHALL emit the exact inclusive
membership check as a representation `requires` on the entry value,
identified separately from authored preconditions. A model-domain check
already entailed by the admitted Rust entry type requires no extra
`requires`. The generator SHALL include the corresponding range of each
observed post field as an `ensures` obligation, alongside the selected
postcondition. It SHALL NOT assume an exit range or narrow the entry range
to make the exit obligations hold. If a bound Rust representation cannot
encode the whole model range exactly, the item settles `unsupported`
before emission with `unsupported_projection`/
`unsupported-requested-capability`, `form: "postcondition"` and
`reason: "inexact-integer-representation"`.

The complete entry premise SHALL be satisfiable by an instance of the admitted
Rust receiver type. For the worked ConfigVersion target the concrete receiver
`Version { number: 0 }` SHALL satisfy the representation premise and any
selected authored precondition. The proof result SHALL report the effective
entry range and the selected precondition, when present, as distinct FR-331
`scope` entries.

### User proof hints

A `RustLoopInvariant` binding SHALL select one loop by resolved function,
expansion path and loop span in the immutable source. The generator SHALL
check the invariant at entry and every back edge, prove exit obligations
for normal and early exits and check a decreasing measure. A missing or
ambiguous address receives the located unsupported projection with form
`loop-invariant` and reason `rust-loop-addressing`. A state invariant alone
supplies no address.

Type-check hints in ghost mode against the original selected declaration or
resolved loop or call span. Hints MAY supply proved lemmas, strengthened
invariants, checked triggers and decreases measures. This applies equally
when a hint assists a recursive call or nonlinear arithmetic obligation.
The original proof must establish each added premise before using it. Reject
`assume`, `admit`, changed signatures, additional `requires`, and weakened
`ensures`. Check erasure against the original executable body and its
resolved transitive calls in the same source snapshot. Any change to runtime
behavior or the selected claim prevents the hint from supporting a proof.
An undischarged goal still follows the original typed settlement rule.

The known Kani f32-division disagreement retained by ADR-005 §11 is a
quarantine control, not proof evidence. A recorded Kani result for that
control SHALL NOT establish either a proof or a counterexample for the Rust
claim. Verus may be selected only when its own exact operation and domain are
qualified; otherwise the request settles under FR-290 without credit from the
quarantined Kani result.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-350-AC-1 | For each supported authored clause, the emitted `requires`, `ensures` or loop invariant corresponds exactly to the selected bound FSL clause. Generated entry and exit representation checks are separately identified and satisfy the declared field domains. | Test |
| FR-350-AC-2 | Emission targets only a named implementation Rust function; no clause is emitted onto an unnamed or synthesized target. | Test (TC-267) |
| FR-350-AC-3 | Verus registers under the same AD-010 provider contract as Kani and the SMT backend, with no second contract shape. | Test (TC-267) |
| FR-350-AC-4 | A refuted clause returns a counterexample whose replay reproduced the selected violation on the bound implementation. | Test (TC-267) |
| FR-350-AC-5 | An unavailable Verus capability settles `unsupported` with a warning naming the required capability. A missing finite bound settles `requires-bound` when FR-290 requires one. A completed run with an undischarged obligation and no replayed counterexample settles `inconclusive` with `verus-obligation-unproved`. | Test (TC-267) |
| FR-350-AC-6 | When Verus is not registered, a claim the registered SMT backend already settled `proved` keeps that settlement and its FR-354 certification and records a warning naming the absent Verus verification capability, rather than settling `unsupported`. | Test (TC-267) |
| FR-350-AC-7 | The VersionAdvances fixture emits exactly the selected postcondition over the bound function's return and entry/exit field reads, an inclusive `0..1000` representation `requires`, and the exit range obligation. An unchanged field with a false return proves. Returning true without changing the field leaves an obligation undischarged. Increasing 1000 to 1001 and returning true leaves the exit range obligation undischarged. | Test |
| FR-350-AC-8 | A mapped Rust field that cannot encode the entire model interval settles `unsupported` before emission. At the local typed boundary, `RustLoopInvariant` with the checked ParentOrder occurrence and the bound ConfigVersion implementation function but no loop address settles `unsupported` at that occurrence before emission, naming the specified form and reason. An independent `Postcondition` request still emits its artifact. | Test |
| FR-350-AC-9 | Selecting the checked precondition `self.versionNumber < 1000` for the same operation adds that exact authored `requires` beside the unchanged inclusive `0..1000` representation premise. An unconditional increment discharges the postcondition under this complete premise. Omitting the selection emits no authored `requires`. An unresolved or foreign precondition occurrence refuses before emission. | Test |
| FR-350-AC-10 | When an exact code rule Kani cannot prove within the fixed budget is explicitly routed to Verus, a completed successful Verus check settles `proved` with the Verus basis and `uncertified` in the absence of independent checking. | Test |
| FR-350-AC-11 | A uniquely bound loop proves its initialization, preservation, exits and termination, and a recursive function with a valid typed proof hint discharges its recursive proof obligation. Each valid hint erases to the same executable closure and preserves the original claim. Altering a resolved span, the body or its calls, adding an unchecked assumption or requires, weakening an ensures, or failing either proof obligation cannot discharge the original claim. | Test (TC-267) |
| FR-350-AC-12 | Exact mathematical arithmetic with a fixed-width implementation proves only an explicitly selected representable scope. An implementation proof over all mathematical integers requires verified executable arbitrary-precision operations and matching receipts over the whole scope. Removing a receipt or using one bound to a different target, operation, law or domain grants no proof over that scope. | Test (TC-267) |
| FR-350-AC-13 | The recorded known-wrong Kani f32-division result is retained only as a quarantine control and never settles a Rust claim `proved` or `refuted`. A Verus result receives credit only for its own qualified operation and domain; without a qualified route the claim follows FR-290 and receives no credit from the quarantined result. | Test (TC-267) |

## Dependencies

- [AD-010](../../assurance/AD-010-target-neutral-ir-backends.md) supplies the
  one exact provider contract this backend registers under.
- [FR-196](FR-196-generate-kani-contracts.md) supplies the precedent
  contract-generation shape (preconditions, postconditions, invariants, frame
  conditions, evidence accounting) this requirement follows for Verus.
- [FR-353](FR-353-declare-abstraction-relation.md) supplies the
  model-to-implementation binding this requirement's emission targets and
  whose absence refuses emission.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification
  acceptance.
