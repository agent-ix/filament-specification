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
---

# FR-350: Emit Verus contracts from FSL state contracts

## Description

When Verus generation is requested for a named implementation Rust function,
the backend SHALL derive its `requires`, `ensures` and loop invariant clauses
from the function's bound FSL state contract and record the Verus
version and options it ran.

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
dispatch. A refuted clause returns with a replayable
counterexample. The evidence names the checked claim occurrence, relation
and resolved implementation inputs, the named function, and the actual
tool version and options used. A completed run that discharges every emitted
obligation settles `proved` with the FR-331 `verus` basis and FR-354
`uncertified` certification. A completed run that reports an undischarged
obligation and has no replayed counterexample settles `inconclusive` with
`verus-obligation-unproved`. It carries no counterexample or proof basis.
Tool failures, cancellations and work limits retain their FR-331 categories.

When Verus verification is unavailable, a claim whose model-level
obligation the registered SMT backend already settled `proved` keeps that
settlement and its FR-354 certification and records a warning naming the
absent Verus verification capability. This retained settlement concerns the
model obligation. A separately routed Verus verification item follows the
FR-290 tool-availability rule. A capability advertised by no registered
backend remains `unsupported`.

### Initial Verus delivery

The linked backend identity is `verus`. It advertises
`(operation-contract, unbounded)` with no finite-bound `domains`, and its
negotiation arm checks the supported postcondition form. The
[FR-485 extent](FR-485-check-operation-contract-items.md#extent) retains the
unbounded covering population of ConfigVersion. This route needs no
enumeration of that population.

The first route covers the selected checked VersionAdvances postcondition
on ConfigVersion. The generator takes the Rust function identity from
the authored FR-353 operation binding, which names
`store::Version::attempt_update` in the worked example. It resolves that
identity in the library target selected under FR-833. Read the Boolean
return value as `result`, the
referenced receiver field at exit as the current read, and that field at
entry as `pre`. Emit the selected postcondition and its representation
obligations. Authored preconditions, unselected invariants, frame checks,
refinement obligations and termination are outside this route.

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

Rust-loop addressing and loop-invariant emission are excluded from this
delivery. FR-353 names a function and its entry, exit and result
observations. A loop needs its own authored identity within the function
and an observation at that loop boundary. A request for loop-invariant
emission settles `unsupported` before generation with
`unsupported_projection`/`unsupported-requested-capability`,
`form: "loop-invariant"` and `reason: "rust-loop-addressing"`. An
operation invariant or a protocol loop identity supplies neither of those
implementation bindings.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-350-AC-1 | Emitted `requires`/`ensures`/loop-invariant clauses correspond exactly to the bound FSL state contract's precondition, postcondition and invariant. | Test (TC-267) |
| FR-350-AC-2 | Emission targets only a named implementation Rust function; no clause is emitted onto an unnamed or synthesized target. | Test (TC-267) |
| FR-350-AC-3 | Verus registers under the same AD-010 provider contract as Kani and the SMT backend, with no second contract shape. | Test (TC-267) |
| FR-350-AC-4 | A refuted clause returns a replayable counterexample for the emitted function. | Test (TC-267) |
| FR-350-AC-5 | An unavailable Verus capability settles `unsupported` with a warning naming the required capability. A missing finite bound settles `requires-bound` when FR-290 requires one. A completed run with an undischarged obligation and no replayed counterexample settles `inconclusive` with `verus-obligation-unproved`. | Test (TC-267) |
| FR-350-AC-6 | When Verus is not registered, a claim the registered SMT backend already settled `proved` keeps that settlement and its FR-354 certification and records a warning naming the absent Verus verification capability, rather than settling `unsupported`. | Test (TC-267) |
| FR-350-AC-7 | The VersionAdvances fixture emits exactly the selected postcondition over the bound function's return and entry/exit field reads, an inclusive `0..1000` representation `requires`, and the exit range obligation. An unchanged field with a false return proves. Returning true without changing the field leaves an obligation undischarged. Increasing 1000 to 1001 and returning true leaves the exit range obligation undischarged. | Test |
| FR-350-AC-8 | A mapped Rust field whose representation cannot encode the entire declared model interval and a request for a Rust loop invariant each settle `unsupported` before generation, with the form and reason defined above. | Test |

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
