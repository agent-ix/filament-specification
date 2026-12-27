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
  - target: ix://agent-ix/filament-specification/FR-201
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-341
    type: references
  - target: ix://agent-ix/filament-specification/FR-382
    type: references
  - target: ix://agent-ix/filament-specification/FR-485
    type: references
  - target: ix://agent-ix/filament-specification/FR-833
    type: references
  - target: ix://agent-ix/filament-specification/FR-838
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
accepted only where the selected Kani profile encodes their exact semantics
as defined by [FR-838](./FR-838-define-proof-meaning-for-every-shape-and-rule-kind.md).
Finite bounds come from model domains or explicit proof requests. Unsupported
constructs emit no approximate harness. Generated crates are Rust-only and
`publish = false`.

## Kani mapping contract

Each required member of a lowered claim generates one Rust item and one proof harness under [FR-840](FR-840-lower-checked-proof-programs.md). Preconditions
encode checked domain membership and definedness; bound postconditions invoke the actual implementation once and check the observed pre/post state and result; frame conditions assert
unchanged non-frame locations; invariants hold at admitted state boundaries.
Integer and collection ranges use model-derived inclusive bounds with checked
conversions. Graph, temporal or protocol state is generated only under a finite
exact encoding whose correspondence is recorded. A time rule additionally
requires a finite, exact number of steps. The harness and evidence SHALL record
that count, and the proof covers only the behavior encoded for it. A universal unbounded time proof emits no Kani harness. A separate bounded search over an infinite-trace formula requires an exact finite product bound.
Harness identity derives from
claim identity rather than source spelling. The evidence names the Kani version
it ran, its target, solver, unwind/loop bounds and command options.

Kani checks temporal, fairness, and state-graph code claims only for bounded
refutation: it settles a reproduced violation `Falsified` or a completed search through its requested horizon without decisive violation `BoundReached`, never `Proved`, for TP-1 through TP-4, fairness, or
SG-1 through SG-3. Finite Kani `Proved` elsewhere means exhaustive coverage of
the declared finite code domain, not an unbounded claim. FR-838 fixes the
meaning of all supported shapes and rule kinds and does not widen this Kani
result boundary.

An `operation-contract` item whose claim is an FR-485 `invariant` form,
routed to linked Kani for a bounded proof about bound code, MAY select one
checked state constraint using the FR-331 `state_constraint` request member.
The selection applies only to the invariant's preservation obligation. The
independent initial-state obligation remains unchanged and is checked under
its ordinary FR-485 premises. Clause, frame, relation, simulation and
step-relation forms do not admit this selector. Its absence adds no state
constraint.
When the member is present, the reader SHALL resolve its node and occurrence
in the item's checked package. The node SHALL be a checked `constraint` clause
([FR-341](../../objects/interfaces/FR-341-checked-package-state-clause-body.md))
anchored at the bound code's proof context with no `execution_point`, and the
occurrence SHALL be a `claim` occurrence of that node. A constraint bearing an
`initialization` or `handler` point is ineligible even when its named point
belongs to the same context. The reader SHALL refuse a selection outside this
route or failing any binding before harness generation. The
[FR-382](../analysis/FR-382-select-state-space-reductions.md) selector
`reductions.constraint` applies to model-check search.

When an item has a selected constraint, the check arm SHALL pass its resolved
occurrence to Kani generation and retain the selection in run and replay
evidence. The Kani bound-code obligation identity SHALL include the optional
checked `{node, occurrence}` as a component in addition to the FR-201 base
triple. Absence and each distinct occurrence compare differently, including
two occurrences of the same checked node. The generated harness source map
SHALL associate the constraint assumption with the selected occurrence.

For each operation execution, form candidate `(s, a)` pairs by FR-485's
declared state and argument domains, context invariants and effective
preconditions, with their existing definedness rules. Evaluate the selected
constraint on each such pre-state before invoking the operation. It has FR-382
state-constraint semantics: `self` ranges over every object of the constraint's
context type in that pre-state, and it holds only if it is defined and true for
every such object; for a context without a population, `self` is the root
object. In an invariant item, apply it separately to every operation's own
pre-state; operation calls remain independent and share no state. An earlier
false observation in the population SHALL NOT hide an undefined observation
at another object. Apply the ordinary expression evaluation rules within
each observation. Once all observations are defined, the constraint admits
the pair if every observation is true and otherwise excludes it. It is
evaluated only on the preservation pre-state, apart from the independent
initialization, post-state and other item obligations.

If the selected constraint is undefined for any candidate `(s, a)` and any
object in that context population—or for the root object when the context has
no population—the item SHALL be `refuted` with the
existing `undefined-evaluation` cause and `obligation` `definedness`, before
any operation is invoked. `where.locus` names the innermost undefined
expression; the text result SHALL identify the selected constraint as
undefined before invocation. The counterexample's `violated` locus and Kani
obligation identity name the selected constraint. Its FR-485
`contract-counterexample` carries the candidate pre-state, arguments and
`context_object` bound to the operation receiver; the full population maps
retain every context object. For a root context without a population,
`context_object` is `null` and the first state-record part carries the root
fields. `result` and
`post_state` are `null`, marking that no call occurred. For a bound item,
`concrete` carries the corresponding implementation pre-state and arguments,
with null result and post-state. Replay checks the abstraction image, the
ordinary FR-485 pre-state premises and selected constraint binding, then
re-evaluates the constraint across the full context population, or on the root
object when no population exists; it reproduces when an in-context object
yields the same undefined locus and cause, without invoking the operation. This pre-call
definedness replay is the exception to FR-485's ordinary bound-outcome replay.
An undefined constraint is not treated as false or filtered from the candidate
set. It refutes even when every candidate constraint evaluation is undefined.

When all selected-constraint evaluations are defined but no pair for any
operation satisfies the constraint, the item SHALL settle `inconclusive` with
the typed cause `kani_vacuous_proof` ([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md),
FR-331-AC-8). A violation of the obligation from an admitted pre-state refutes
it under the applicable settlement rules, including when the resulting state
does not satisfy the selected constraint. A `proved` result SHALL report the
selected constraint as a pre-state condition in FR-331 proof scope.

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
For a constrained proof, replay SHALL establish that the counterexample's
pre-state satisfies the selected constraint before accepting the refutation.

### Linked operation clauses

For the FR-485 precondition goal, the generator SHALL assert that the
selected precondition is defined over every input satisfying pre-state
premises 1 through 3. A defined false value satisfies this assertion. The
selected precondition SHALL NOT be used to filter inputs or to require a
reachable true value. A precondition harness makes no implementation call
and needs neither a callable Rust method nor a result or post-state layout.
Before omitting any draw, the generator SHALL establish a total completion
from the projected inputs to full admitted inputs satisfying premises 1
through 3, including one joint assignment for every omitted slot. The
completion supplies a complete replay assignment. The generator SHALL also
establish that any two admitted full inputs with the same projection give
the same checked premise outcomes and the same selected evaluation
outcome, including definedness and reached stops. A cover over the
projection counts only when both conditions hold. Otherwise the generator
checks the full inputs or withholds credit for the projected cover. An
otherwise clean report with only that cover settles `inconclusive` under
FR-331.

For the linked postcondition goal, the harness SHALL evaluate the effective
preconditions and any admitted state constraint before filtering. A stopped
evaluation follows FR-331's evaluation-stopped rule. An undefined result
follows the premise's own definedness rule. Defined false filters the pair.
The harness SHALL call the selected implementation once per admitted pair
and assert the goal on that actual outcome. The harness SHALL use the same
exact operations as the evaluator, or a qualified encoding for the full
operand domains. Missing agreement or an inexact representation refuses
generation before any proof process starts.

The linked deposit qualification in TC-218 SHALL use the same public
`filament_exact::evaluate_integer_arithmetic` and
`filament_exact::order_numbers` operations as the FSL evaluator for
whole-number addition and ordering in its clauses.

Each generated member SHALL record its range restrictions, authored
preconditions, selected constraint and rule premises at their emitted sites,
including an entailed range whose comparison is folded away. Record a rule
premise's checked occurrence and target. The producer SHALL compare each
member's actual restrictions to the independently checked requirements
before merging its evidence into FR-331 proof scope. A missing list, hidden
restriction, omitted premise, extra premise, wrong operation or unequal
range prevents proof credit. The recorded rule-premise sites remain in the
source-mapped artifact referenced by the item.

A required admission cover supplies reachability evidence. It contributes
zero to the SUCCESS check count. Proof credit requires a valid report for
every required member, including its reachable admission cover and successful
goal checks, with no reached evaluation stop. Only an otherwise clean report
may settle vacuity under FR-331. Classify a failed goal, a reached evaluation
stop or another decisive failure before using cover reachability or zero
successful goal checks. A missing required summary is a tool defect.

A `value-validity` item whose claim is a Boolean value clause ([FR-484](FR-484-check-value-validity-items.md)
"Forms": the `clause` or `case-clause` form, including the body root of a Boolean
function, whose parameters are the clause's variables) generates one Rust item,
the generated function of the clause, and one proof harness, for that member. Each parameter is an unconstrained value of its declared type with its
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

### Function-contract call abstraction

A contract-based caller MAY be emitted as a candidate for a complete Kani run
set only together with a `proof_for_contract` obligation for the exact checked
function contract it uses. Emitting or running that candidate does not establish
proof credit. After the complete run set finishes, the provider SHALL report the
caller as `proved` only if the same invocation reports one successful caller
harness and one successful proof harness for every required contract. A proof
failure, absence or ambiguity discovered after the caller ran with the stub
withholds caller proof credit; it does not require the caller to be inlined in
that already-completed candidate run.

For every abstracted call, the checked binding SHALL include the admitted
package, source owner and bytes, dependency lock, callee declaration and exact
contract occurrence, caller and exact call-site occurrence, ordered parameter
and result types and domains, generated proof/caller harness identities, and
resolved Rust target identity. It SHALL also include the exact generated
contract artifact identity, bound into both the proof-harness and caller-harness
result records and the settlement join. That identity SHALL distinguish any
change in the generated contract bytes or their checked clause/effect bindings;
declaration, occurrence or harness identity alone is insufficient.

For each call site, the contract proof's effective premises and input domain
SHALL cover the complete joint set of receiver, argument and relevant
pre-call-state valuations that can reach that call site under the caller
harness's checked domains and premises, after its `requires` assertion is
checked. This is relational coverage of tuples, not separate coverage of each
argument's marginal values. The coverage SHALL be non-vacuous. A proof whose
own assumptions or narrower bounds exclude any caller-reachable joint
valuation cannot authorize that call, even when every individual argument
value remains covered and the function declaration and signature match.
Different call sites to one declaration are joined independently.

[ADR-005](../../decisions/ADR-005-kani-generation-ownership.md) §4 requires
the callee proof to cover total execution over those joint valuations. It
SHALL establish termination, representation, checked outcomes and effects,
including all reachable dependencies and the applicable unwind obligations.
The replacement SHALL preserve every off-frame observation and alias and
constrain only the authorized result and write locations. A proof that leaves
termination, unwinding or alias effects open cannot authorize a replacement.
Resolve nested replacement dependencies without cycles. Missing coverage at
preparation uses the original body under the ordinary verification rules, or
the applicable typed refusal when the body cannot be checked.

The run evidence SHALL identify the exact invocation and bind both harness
result records, each exact generated-contract artifact identity, each call site
and the checked joint-coverage relation above. A proof from an earlier or
separate invocation, a contract selected by name without the checked binding,
or a caller result without its corresponding current-invocation contract proof
result does not authorize abstraction. A missing, failed, duplicated, filtered
or ambiguous contract result, an artifact-identity mismatch, or an invocation
that treats the contract as trusted SHALL withhold proof credit for the caller.
The Kani process exit status or caller harness result alone is not sufficient
evidence. When the provider cannot build this complete candidate set, it
preserves the ordinary inlined call or returns the applicable typed refusal;
it does not substitute an unproved contract.

At an abstracted call, each contract `requires` predicate is checked as a
call-site obligation; it is not an assumption. The contract's `ensures`
predicates constrain the nondeterministic result and the `modifies` write set
governs the memory that the abstraction may havoc. The assumptions introduced
by those postconditions and by Kani's type-validity constraints on havoced
state SHALL be listed in the typed assumption manifest against their checked
contract occurrences, types and target/write-set. The manifest SHALL distinguish
these assumptions from the checked `requires` obligations. No untyped or
caller-supplied assumption may authorize a call abstraction.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-196-AC-1 | Generated preconditions and symbolic ranges equal the model's inclusive domains, including boundary values. | Test (TC-218) |
| FR-196-AC-2 | Missing bounds or unsupported exact semantics produce requires-bound/unsupported and no harness for that item. | Test (TC-218) |
| FR-196-AC-3 | Evidence accounts for every requested obligation with its disposition and the unwind/loop bounds it was checked under. | Inspection |
| FR-196-AC-4 | Preconditions, postconditions, invariants and frame clauses map separately to the generated contract and harness. | Test (TC-218) |
| FR-196-AC-5 | A finite encoding records its one-to-one semantic correspondence; absent correspondence emits unsupported and no Rust item. | Test (TC-218) |
| FR-196-AC-6 | An exact finite-step time encoding records the same finite step count in its harness and proof evidence. A universal time proof without an exact finite encoding emits no Kani harness. A bounded refutation request over an infinite trace retains its stated horizon. | Test |
| FR-196-AC-7 | An invariant item's Kani preservation harness calls each bound operation from states satisfying its declared domains, applicable invariants and effective preconditions, then checks the selected invariant on every actual outcome, including returned errors and outcomes that violate operation postconditions or frames. It checks postconditions and frames as separate obligations and reports a replayable `preservation` counterexample when the operation breaks the invariant. An empty admitted set settles `inconclusive` `kani_vacuous_proof`. | Test |
| FR-196-AC-8 | On a selected invariant preservation check, a state constraint is evaluated over every object in its context population, or the root when there is no population, on each operation's independent pre-state; the invariant's initial-state obligation is unchanged. Undefined evaluation of the constraint at any otherwise-admitted candidate refutes with `undefined-evaluation`/`definedness` before invocation, even when all candidates are undefined; when it is defined but no candidate satisfies it, the result is `inconclusive` with `kani_vacuous_proof`. The result identifies the constraint on a conditional preservation proof. An admitted call that breaks the obligation refutes it even if the outcome leaves the constraint; a preserving call may leave it. | Test (TC-218) |
| FR-196-AC-9 | An eligible invariant item's preservation harness receives the admitted checked constraint occurrence, and its source map and run and replay evidence retain it. The initial-state obligation is unchanged. For the same claim and FR-201 base obligation, absence and different selected occurrences, including two on the same node, produce distinct Kani obligation identities. A selection naming a missing node or occurrence, a non-constraint clause, a point-bearing constraint, a different package or proof context, an ineligible item form or route is refused before harness generation. | Test (TC-218) |
| FR-196-AC-10 | The linked deposit precondition checks definedness throughout balance `0..7`, succeeds at the defined false balances 5, 6 and 7, and generates and proves with the Rust method absent. A control whose expression stops at 7 settles `evaluation-stopped` even if every true case completes. A projected admission cover counts only with a proved joint completion under premises 1 through 3 and equivalent premise and selected evaluation outcomes across admitted full inputs sharing a projection. A reached projected cover without either proof gives no proof credit and leaves an otherwise clean report inconclusive. | Test |
| FR-196-AC-11 | The deposit postcondition restrictions admit exactly 15 pairs. The generated fixture uses the named public Exact functions for clause addition and ordering. A missing, extra or wrong restriction on any member prevents proof credit. Admission covers contribute zero successful goal checks. An otherwise clean cover-only report or unsatisfied required cover settles vacuity. A failed goal or reached evaluation stop retains its FR-331 settlement even with zero successful goal checks, and a missing required summary is a tool defect. | Test |
| FR-196-AC-12 | A candidate caller and each exact `proof_for_contract` obligation run in one complete Kani invocation. After all report entries are available, the provider reports the caller `proved` only when each expected caller and contract entry appears once and succeeds, and binds both result records to the exact package/source lock, declaration, contract occurrence and generated-contract artifact identity, caller/call-site, ordered signature, generated identities, and Rust target. For each call site, non-vacuous contract-proof premises cover the complete joint set of caller-reachable receiver, argument and relevant pre-call-state valuations after the `requires` assertion is checked, not just each argument's separate marginal values. An absent, failed, duplicated, filtered, ambiguous, trusted, artifact-mismatched or cross-invocation proof never grants caller proof credit, even if the raw caller entry says success. | Test (TC-2128) |
| FR-196-AC-13 | The typed assumption manifest classifies each `requires` as a checked call-site assertion, not an assumption. It lists every postcondition and havoc/type-validity assumption against its exact checked contract occurrence, types and target/write-set; omission, wrong-kind classification or identity mismatch prevents caller proof credit. A reachable in-domain input that violates `requires` fails that call-site assertion rather than being filtered by an assumption. | Test (TC-2129) |
| FR-196-AC-14 | A callee replacement preserves authorized outcomes, effect locations and aliases. Incomplete totality, an unwind obligation left open, or cyclic replacement dependencies grant no substitution credit. When detected before emission the route uses the original body or returns the applicable typed refusal; invalid evidence discovered after the run withholds caller proof credit. | Test (TC-2128) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
