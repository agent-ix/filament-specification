---
id: FR-176
title: "Compose assume-guarantee protocol contracts"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-007
    type: references
  - target: ix://agent-ix/filament-specification/FR-489
    type: references
  - target: ix://agent-ix/filament-specification/FR-491
    type: references
  - target: ix://agent-ix/filament-specification/FR-492
    type: references
  - target: ix://agent-ix/filament-specification/FR-362
    type: references
  - target: ix://agent-ix/filament-specification/FR-364
    type: references
---

# FR-176: Compose assume-guarantee protocol contracts

## Description

When composing protocol contracts, the analyzer SHALL prove compatibility and
discharge each component guarantee only from declared environment assumptions
and independently established sibling guarantees.

## Inputs

Component protocols, typed interfaces, assumptions, guarantees, dependency graph
and selected proof profile.

## Outputs

Compatible composition with discharged obligations, incompatibility witness,
typed unsupported, refused or inconclusive result.

## Behavior

Composition aligns exact role/message/channel/value identities. Every guarantee
records the assumptions used. A dependency cycle is discharged only with the
explicit sound fixed-point rule selected and held by the matching composition
profile on the planner library route; otherwise, and on every route that
settles the item from its own run's premise items ("Cycles on the analyze
route"), the existing composition item settles `unsupported` without treating
the cycle as self-justifying.

## Rule AG-1: non-circular hypothesis discharge

Terms used here:

- the **subject** of a guarantee is its component's model subject
  ([FR-361](../temporal/FR-361-read-model-behaviours-as-temporal-traces.md)
  "Model subject"), and its **behaviours** are that subject's infinite state
  sequences;
- `C::G` is guarantee clause `G` over component `C`'s subject under its
  resolved fairness set `F_G`;
- the **assumption set** `A(G)` is the set of peer guarantees `D::H` that
  `G`'s declared `rely` and `depends` members name
  ([FR-491](../analysis/FR-491-spell-and-check-a-component-composition-declaration.md)
  "Assumption binding");
- the **assumed check** of `G` under a set `U` holds when every `F_G`-fair
  behaviour of `C`'s subject that satisfies every `H` in `U` satisfies `G`;
- the **conclusion fairness** of a composition is every constraint of its
  `supplies` members together with every scheduling constraint of its
  `environment` members;
- the **composed claim** is that every declared guarantee holds on every
  behaviour of its subject that satisfies the conclusion fairness.

Rule AG-1 governs every acyclic `assume-guarantee` composition; a cycle is
discharged only by the selected and held guarantee-powerset profile on the
planner library route ("Discharge fixed point"). The analyzer SHALL settle an
`assume-guarantee` composition without such a profiled cycle `proved` only
when all of these conditions hold:

1. The declaration's dependency graph has no cycle.
2. For each guarantee `G`, a `proved` record of `G`'s own item fills its
   `component-guarantee` slot under a used set `U(G)` that is a subset of
   `A(G)` ("Filling a slot by weakening").
3. Each `H` in `A(G)` is a declared guarantee whose own
   `component-guarantee` slot is filled by condition 2; that slot discharges the
   `rely` or `liveness-dependency` slot that names `H`.
4. Every edge `C::G → D::H` joins one shared subject ("Shared subject").
5. Every constraint of `F_G` and of each `F_H` is implied by a constraint of
   the conclusion fairness ("Fairness").
6. The declaration holds no interface mismatch
   ([FR-492](../../objects/interfaces/FR-492-planner-settlement-request.md)
   "Interface mismatch").

Soundness rests on these conditions. Taking the guarantees in topological
order of the acyclic graph and any behaviour of the shared subject that
satisfies the conclusion fairness, every `H` in `U(G)` holds on it by
induction, the behaviour is `F_G`-fair by condition 5, and the assumed check
gives `G` on it. The argument is per behaviour, so it covers safety and
liveness guarantees alike. Condition 4 puts both ends of every edge on one
transition system, so nothing is projected from one component's behaviours
to another's and stutter invariance is not a side condition of the rule; a
liveness guarantee item checked over its subject's stutter closure is checked
over more behaviours than the subject has, which is conservative.

### Scope

Rule AG-1 SHALL apply only to guarantees whose items are FR-331
`temporal-satisfaction` formula items under the
`filament.temporal.infinite-trace/v1` profile, so both ends of every edge are
under that one profile. A `guarantee` member names a temporal clause
(FR-491 "Static checks" 2): a member that names a probabilistic claim or a
hyperproperty declaration is refused statically
`missing_declaration`/`missing-name` and never reaches this rule. Two extents are the **same extent** exactly when their
extent records are equal: the same classification, the same domains and the
same bounds.

The analyzer SHALL settle the composition item `unsupported`, basis
`unavailable`, with the FR-331 `unsupported_projection`/
`unsupported-requested-capability` diagnostic whose `detail` names kind
`composition`, form `assume-guarantee`, the first offending guarantee or edge
in slot order and one `reason`, before it reads any premise result, when:

- a declared guarantee is a temporal clause under a profile other than the
  infinite-trace profile (a counted-window or an event-position profile):
  `reason` `item-kind`, naming that guarantee. When an edge joins a
  declared infinite-trace guarantee to a declared guarantee under another
  profile, that guarantee's `component-guarantee` slot precedes the edge's
  slot, so the edge settles with this answer. When the peer `H` under another
  profile is not a declared guarantee, no slot of the declaration has its
  profile: the edge settles by the `absent` interface mismatch
  ([FR-492](../../objects/interfaces/FR-492-planner-settlement-request.md)
  "Interface mismatch"), never `proved`;
- an edge's two ends are not one shared subject: `reason` `subject`;
- an edge's peer `H` is bounded and its extent is not the same extent as
  `G`'s item: `reason` `extent`.

The order of decision for an `assume-guarantee` composition item is: the
FR-491 static refusals, then the cycle answer, then these scope answers, then
"Interface mismatch", then the premise results.

### Shared subject

Two guarantee subjects are **one shared subject** exactly when all of these
are equal:

- the model identity: the selected model packages whose `model_root` rows the
  subject reads (FR-361 "Model selection of a subject");
- the effective operation contracts: for every operation of the subject, the
  same effective precondition and postcondition nodes, so that no component
  package adds, removes or changes a contract of the model's operations;
- the content digest of every initial-state snapshot and every universe
  document the subject names, in the subject's order.

The substituted proof bounds are compared by the extent rule of "Scope": an
edge's peer `H` is proved `unbounded` or with the same extent as `G`'s item.

A **content digest** is `sha256:` followed by the 64 lowercase hexadecimal
digits of the SHA-256 digest of the document's exact bytes. It binds content;
it is not an identity in the sense of
[FR-201](../../objects/foundation/FR-201-canonical-identity-domain.md), and
no identity is derived from it. Two subjects whose snapshot or universe
labels are equal and whose bytes differ are not one shared subject. A
comparison of the snapshot, universe and bound labels of two subjects alone
never establishes one shared subject.

### Filling a slot by weakening

A proof under fewer assumptions is valid under more. The analyzer SHALL fill
a `component-guarantee` slot whose assumption set is `A(G)` with a `proved`
record of `G`'s own item made under a used set `U` exactly when `U` is a
subset of `A(G)`, the empty set included, and SHALL record `U` as the slot's
used set. A record made under a set that is not a subset of `A(G)` never
fills the slot. A `refuted`, `inconclusive`, `tested`, `measured`,
`declined`, `unsupported` or `incomplete` record made under a proper subset
of `A(G)` never fills the slot; a `refuted` one is settled by "Failed
component check". An item run with no assumption mechanism is made under the
empty set.

### Fairness

A constraint of `F_G` or `F_H` is implied by a constraint of the conclusion
fairness under the strength relation between fairness constraints
([FR-362](../temporal/FR-362-apply-fairness-constraints.md) "Ordering of
premises", FR-380 "Fairness implication"), with one restriction this rule
adds: a `weak` `each` constraint on an operation SHALL NOT be taken to imply
a `weak` `whole` constraint on that operation. Environment scheduling
constraints count as supplied constraints for this implication, and the
composed claim and its discharge record are conditional on every constraint
of the conclusion fairness.

### Failed component check

A component counterexample is a **real counterexample** of the composed claim
exactly when all of these hold:

- it replays ([FR-364](../temporal/FR-364-replay-temporal-counterexamples.md))
  on the guarantee's subject, which is the shared subject of each of its edges;
- it contains no closure stutter step (FR-364 "Closure stutter");
- the guarantee is a safety form ([FR-363](../temporal/FR-363-settle-every-behaviour-temporal-verdicts.md)),
  or its lasso satisfies every constraint of the conclusion fairness under
  FR-362's lasso table.

When a `component-guarantee` slot's record is `refuted` with a real
counterexample, the analyzer SHALL settle the composition `refuted`, basis
`decisive-counterexample`, carrying that checked counterexample. When the
counterexample is not real, or the route cannot replay it, the analyzer SHALL
settle the composition `inconclusive`, cause `premise-unproved` naming that
slot with `result` `refuted`, and the component item keeps its own `refuted`
record and counterexample.

### Cycles on the analyze route

A route that settles the `assume-guarantee` composition item from premise
items of its own analyze run SHALL settle every cycle `unsupported`, basis
`unavailable`, with FR-489 "Cycles"'s diagnostic naming kind `composition`,
form `fixed-point` and the cycle's guarantees in edge order, before it reads
any premise, whatever composition profile the declaration selects. The
guarantee-powerset profile below governs the planner library route only.

## Discharge fixed point

The analyzer forms a dependency graph whose nodes are qualified guarantees and
whose edges name the assumptions used in their proofs. Acyclic nodes are
discharged in topological order. A cyclic strongly connected component (SCC) is
accepted only when its `component_composition` declaration binds the exact
selected definition `filament.composition.guarantee-powerset/v1` (FR-491). Its
finite lattice is the powerset of the SCC's qualified guarantee identities,
ordered by subset, with bottom the empty set and top the complete SCC. The
profile identity is versioned: another lattice, proof rule or convergence rule
requires another exact definition identity.

For a cyclic SCC `G`, the profile starts at `S_0 = ∅`. In round `i`, each
guarantee `g` is checked under exactly `S_i ∩ D(g)`, where `D(g)` is the set of
peer guarantees named by `g`'s declared `rely` and `depends` members. The
component provider supplies the ordinary FR-492 component-guarantee result
under that exact assumption key. The next set is `S_(i+1) = S_i ∪ P_i`, where
`P_i` contains exactly the guarantees whose round result is `proved`. This is
synchronous: no proof from round `i` is an assumption of another check in round
`i`.

The transfer is deterministic by the exact request identity and result: one
result per guarantee and round, with no conflicting duplicate result. Its
soundness rule is assumption weakening: a valid proof under an authorized
assumption set remains valid under any superset of that set that contains only
the same SCC's declared peer guarantees. This rule makes the powerset transfer
monotone; a provider's increasing values alone are not evidence of soundness.
The checker validates each round result against its strict FR-492 request,
component subject, guarantee, exact assumption subset and selected profile
definition. The discharge record retains the profile `DefinitionRef`, every
round's assumption set and every exact request/result pair. It records no
provider-supplied value without the result that establishes it.

A valid `refuted` component result under that exact preceding-round assumption
set whose counterexample is a real counterexample ("Failed component check")
settles the composition `refuted` with its checked FR-331 counterexample. A
valid `refuted` result whose counterexample is not real adds no guarantee, as
an `inconclusive` result does. A malformed or mismatched request/result is refused; an `unsupported`,
`incomplete` or cancelled provider outcome retains its typed cause. None is
replaced by stable-set handling. `inconclusive`, `tested`, `measured`,
`declined` and `absent` results add no guarantee; rounds continue while the
derived set grows, and a stable proper subset then settles `unsupported`.

When `S_(i+1) = S_i = G`, the SCC is discharged at the least fixed point. When
the set stabilizes before it is `G`, the cycle remains `unsupported`; a stable
proper subset does not discharge any guarantee of the SCC. If planner work
exceeds `planner.max_steps`, or an exact provider item reaches one of its
applicable FR-331 item-specific limits, the composition is `incomplete` with
that typed limit. Each guarantee check and each recorded iteration is charged
to the planner before it is performed or retained. The finite lattice has at
most `|G|` strict growth rounds, followed by one equality check; no separate
unbounded convergence search is permitted. No guarantee in a cycle is
available as an assumption before the profile rule establishes the complete
fixed point.

The selected profile is a source identity, not arbitrary caller-supplied
lattice data. The checker resolves its versioned definition from the held
composition-profile definitions, requires the composition body's profile
reference to match exactly one `composition_profile` selection in the checked
package lock, and verifies the same `DefinitionRef` in the fixed-point record.
An absent, unheld or mismatched profile cannot authorize a cycle.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-176-AC-1 | Compatible components produce a composed graph and complete assumption-to-guarantee discharge record. | Test (TC-207) |
| FR-176-AC-2 | Type/protocol premise mismatch produces the smallest incompatible interface witness. | Test (TC-207) |
| FR-176-AC-3 | A circular proof dependency without the matching selected and held profile, or under a rule other than `assume-guarantee`, settles the existing composition item `unsupported` without treating the cycle as self-justifying. | Test (TC-207) |
| FR-176-AC-4 | A supported cyclic composition records every fixed-point iteration and its monotone convergence premise. | Test (TC-207) |
| FR-176-AC-5 | Changing a component identity, interface type or environment assumption invalidates every dependent discharge. | Test (TC-207) |
| FR-176-AC-6 | For the versioned guarantee-powerset profile, a cyclic SCC starts at the empty set, each synchronous round records one exact FR-492 request/result for each guarantee under only the previous round's declared peer subset, and only `proved` results enter the next set; a provider cannot add an unlisted or same-round assumption. The checker admits the complete fixed point only when the profile `DefinitionRef` matches the body and lock, and the record shows strict monotone growth to all guarantees followed by the equality round. | Test (TC-207) |
| FR-176-AC-7 | A result under assumptions `S` remains valid under every authorized superset `T`; the profile checker rejects a supplied round result whose exact key names an undeclared peer or an assumption unavailable in the preceding round. A valid `refuted` result whose counterexample is real settles the composition `refuted` with its checked counterexample, and one whose counterexample is not real adds no guarantee; malformed evidence is refused, and provider `unsupported`, `incomplete` or cancellation preserves its typed outcome before stable-set handling. Only valid non-refuting results can end a stable proper subset as `unsupported`; exhausting `planner.max_steps` or an applicable FR-331 item limit settles typed `incomplete` without a partial proof. | Test (TC-207) |
| FR-176-AC-8 | When every condition of rule AG-1 holds for an acyclic two-guarantee `assume-guarantee` composition over one shared subject, the analyzer settles it `proved`, `decisive-witness`; when the dependency graph has a cycle and no selected and held guarantee-powerset profile discharges it on the planner library route, or any one of conditions 2 to 6 fails while the others hold, it does not settle `proved`. | Test (TC-2123) |
| FR-176-AC-9 | A `guarantee` member that names a probabilistic claim, and one that names a hyperproperty declaration, refuse statically `missing_declaration`/`missing-name` at the member; a declared guarantee that is a temporal clause under the counted-window profile, on a `rely` edge to an infinite-trace guarantee, settles the composition `unsupported`, `unsupported-requested-capability`, `detail` kind `composition`, form `assume-guarantee`, `reason` `item-kind` naming that guarantee; an edge whose bounded peer has an extent record that differs in one bound settles it the same way with `reason` `extent` naming the edge; in each answer no premise result is read. | Test (TC-2123) |
| FR-176-AC-10 | Two component subjects that select one model and equal snapshot and universe bytes form one shared subject; a peer whose initial-state snapshot has the same label and different bytes, a peer over another model, and a peer whose component package adds a `pre` clause to a model operation each settle the composition `unsupported` with `reason` `subject`, and equal native subject keys (`initial_states`, `proof_bounds`, `universes`) do not make them one shared subject. | Test (TC-2123) |
| FR-176-AC-11 | A `proved` record of `G`'s own item made under no assumptions, offered for a slot whose assumption set is `{H}`, fills the slot and the record names the empty used set; a `proved` record made under a set naming a peer outside `A(G)` does not fill the slot; a `refuted` or `inconclusive` record made under the empty set never fills a slot whose assumption set is `{H}`. | Test (TC-2123) |
| FR-176-AC-12 | A liveness guarantee proved under (`weak`, `Op`, `whole`), in a composition that supplies only (`weak`, `Op`, `each`), on a model where two identities of `Op` are each enabled only in alternate states of a toggling operation, settles the composition `inconclusive`, cause `premise-unproved` naming the `fairness` slot derived from (`weak`, `Op`, `whole`); the same composition supplying (`strong`, `Op`, `each`) settles `proved`, and so does one with an `environment` member whose scheduling constraint is (`weak`, `Op`, `whole`), with the discharge record conditional on that environment constraint. | Test (TC-2123) |
| FR-176-AC-13 | A safety guarantee whose component record is `refuted` by a reachable violating state that replays on the shared subject settles the composition `refuted`, `decisive-counterexample`, with that counterexample; a liveness guarantee whose `refuted` lasso contains a closure stutter step, or does not satisfy a supplied fairness constraint, settles the composition `inconclusive`, `premise-unproved` with `result` `refuted`, and the component item keeps its own `refuted` record. | Test (TC-2123) |
| FR-176-AC-14 | In a selected guarantee-powerset cycle on the planner library route, a guarantee that holds only under its peer's progress and whose round-0 result is `refuted` by a lasso that does not satisfy a supplied fairness constraint does not settle the composition `refuted`; the result adds no guarantee and the rounds continue. | Test (TC-2123) |
| FR-176-AC-15 | On a route that settles the composition from its own run's premise items, two invariant guarantees that each rely on the other, with the guarantee-powerset profile selected and held, settle `unsupported`, form `fixed-point`, naming both guarantees in edge order, before any premise is read; two liveness guarantees `eventually a` and `eventually b` that each depend on the other, over a model that does neither, are never `proved`. | Test (TC-2123) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
