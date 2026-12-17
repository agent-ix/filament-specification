---
id: FR-196
title: "Generate exact Kani contracts and harnesses"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-010
    type: references
  - target: ix://agent-ix/filament-specification/FR-195
    type: references
  - target: ix://agent-ix/filament-contract-ir/FR-036
    type: references
  - target: ix://agent-ix/filament-contract-codegen/FR-003
    type: references
  - target: ix://agent-ix/filament-contract-codegen/interface-001
    type: references
  - target: ix://agent-ix/filament-specification/FR-832
    type: references
---

# FR-196: Generate exact Kani contracts and harnesses

## Description

When Kani generation is requested, the backend SHALL derive contract
preconditions, symbolic domains and harness bounds from the checked model and
record the Kani version and options it ran.

## Inputs

Target-neutral items, model domains, requested proof claims, Kani capability
profile and Kani options.

## Outputs

Rust contracts/harnesses with complete accounting, requires-bound/unsupported
dispositions, or generation failure.

## Behavior

Boolean, numeric, state, collection, graph, temporal and protocol items are
accepted only where the selected Kani profile encodes their exact semantics.
Finite bounds come from model domains or explicit proof requests. Unsupported
constructs emit no approximate harness. Generated crates are Rust-only and
`publish = false`.

## Kani mapping contract

Each lowered claim generates one Rust item and one proof harness. Preconditions
encode checked domain membership and definedness; postconditions invoke the
generated oracle over pre/post state and result; frame conditions assert
unchanged non-frame locations; invariants hold at admitted state boundaries.
Integer and collection ranges use model-derived inclusive bounds with checked
conversions. Graph, temporal or protocol state is generated only under a finite
exact encoding whose correspondence is recorded. A time rule additionally
requires a finite, exact number of steps. The harness and evidence SHALL record
that count, and the proof covers only the behavior encoded for it. An
unbounded time rule or one without exact finite step semantics emits no harness.
Harness identity derives from
claim identity rather than source spelling. The evidence names the Kani version
it ran, its target, solver, unwind/loop bounds and command options.

When a Kani proof about bound code selects a checked state constraint
([FR-341](../../objects/interfaces/FR-341-checked-package-state-clause-body.md)),
the harness SHALL assume that the constraint holds on the pre-state before
calling the bound code, in conjunction with the other premises. The harness
SHALL NOT assume or assert the constraint after the call. It SHALL check the
proof obligation on every actual outcome from an admitted pre-state, including
outcomes outside the constraint. Leaving the constraint alone does not refute
the obligation. A violation of the obligation from an admitted pre-state
refutes it under the applicable settlement rules. A `proved` result SHALL
identify the selected constraint and report that the proof is conditional on
it. If no pre-state assignment satisfies all the premises including the
constraint, the item SHALL settle `inconclusive` with the typed cause
`kani_vacuous_proof` ([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md),
FR-331-AC-8). The use of a constraint to restrict model-check search is defined
in [FR-382](../analysis/FR-382-select-state-space-reductions.md).

For an `operation-contract` invariant item ([FR-485](FR-485-check-operation-contract-items.md)),
the Kani preservation obligation SHALL check each bound operation in the
invariant's context. For each bounded pre-state and argument vector satisfying
the declared domains, every context invariant, the operation's effective
preconditions and the checked type invariants applicable to the receiver and
arguments, the harness SHALL invoke the bound operation once, then assert the
selected invariant on the resulting context state. The selected invariant is
one of the pre-state premises, so the harness SHALL establish it before the
call as an assumption for preservation. The initial-state obligation remains
separate. These premises are conjunctive; if no assignment satisfies them, the
item settles `inconclusive` `kani_vacuous_proof`, not `proved`.

The operation's own preconditions determine which calls are admitted. For this
Kani bound-code path, the harness SHALL check the selected invariant on every
actual implementation outcome, including an outcome that violates the
operation's postcondition or frame. Postconditions and frame conditions SHALL
remain separate checked obligations; they SHALL NOT filter the outcomes used
by the invariant assertion. This specializes FR-485's preservation mapping
for Kani-generated bound-code harnesses; it does not change the other
FR-485 check-arm semantics. A returned error is an operation outcome: the
harness SHALL check the invariant on its resulting state and check the returned
value's applicable type invariants just as for a successful return. Applicable
type invariants SHALL be assumed for receiver and argument inputs and checked
on the returned value, resulting receiver state and any mutable-reference
argument state ([FR-832](../../objects/interfaces/FR-832-carry-checked-type-invariant-facts.md)).
When several context invariants apply, each SHALL be an input premise; the item
retains its selected invariant's identity and checks that invariant after the
call.

A preservation refutation SHALL carry the `contract-counterexample` defined by
FR-485: `obligation` is `preservation`, the failed invariant is identified,
and the record names the operation and carries its pre-state, arguments,
returned result (including an error result), and post-state. For a bound
operation, it SHALL also carry the concrete bounded execution needed for
replay; the item is `refuted` only when that counterexample reproduces under
the settlement rules of [FR-483](FR-483-settle-backend-items-at-the-check-arm.md).

A `value-validity` item whose claim is a Boolean value clause ([FR-484](FR-484-check-value-validity-items.md)
"Forms": the `clause` or `case-clause` form, including the body root of a Boolean
function, whose parameters are the clause's variables) generates one Rust item,
the generated function of the clause, and one proof harness, as every lowered
claim does. Each parameter is an unconstrained value of its declared type with its
inclusive bounds assumed, and the clause's Boolean node, with its definedness
checks, is asserted (FR-484 "Kani mapping"; an undefined subexpression is a
violation). The harness carries one non-vacuity cover as its last statement
(Codegen AD-004). It asserts the clause, not oracle agreement with a native
result. The item's obligation identity is the FR-201 triple: the claim's body-root
`node_id`, the identity of the model that owns it (absent for a free function),
and the ordinal of the selected `claim` or `declaration` occurrence; this is the
`obligation_identity` ([FR-336](../../objects/interfaces/FR-336-conformance-corpus.md) replay)
the harness records. The occurrence role is recorded beside the triple, so a
clause and a scalar-operation claim of one node never share an identity. The
claim route issues no separate obligation record for a clause, and the generator
carries the node and occurrence unchanged into the harness and the artifact
source map.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-196-AC-1 | Generated preconditions and symbolic ranges equal the model's inclusive domains, including boundary values. | Test (TC-218) |
| FR-196-AC-2 | Missing bounds or unsupported exact semantics produce requires-bound/unsupported and no harness for that item. | Test (TC-218) |
| FR-196-AC-3 | Evidence accounts for every requested obligation with its disposition and the unwind/loop bounds it was checked under. | Inspection |
| FR-196-AC-4 | Preconditions, postconditions, invariants and frame clauses map separately to the generated contract and harness. | Test (TC-218) |
| FR-196-AC-5 | A finite encoding records its one-to-one semantic correspondence; absent correspondence emits unsupported and no Rust item. | Test (TC-218) |
| FR-196-AC-6 | An exact finite-step time encoding records the same finite step count in its harness and proof evidence. An unbounded time rule or one without an exact finite step encoding settles unsupported and emits no harness. | Test |
| FR-196-AC-7 | An invariant item's Kani preservation harness calls each bound operation from states satisfying its declared domains, applicable invariants and effective preconditions, then checks the selected invariant on every actual outcome, including returned errors and outcomes that violate operation postconditions or frames. It checks postconditions and frames as separate obligations and reports a replayable `preservation` counterexample when the operation breaks the invariant. An empty admitted set settles `inconclusive` `kani_vacuous_proof`. | Test |
| FR-196-AC-8 | A selected state constraint restricts pre-states only, and the result identifies that constraint on a conditional proof. An admitted call that breaks the obligation refutes it even if the outcome leaves the constraint. An admitted call that satisfies the obligation may leave the constraint. If the combined premises admit no pre-state, the result is `inconclusive` with `kani_vacuous_proof`. | Test (TC-218) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
