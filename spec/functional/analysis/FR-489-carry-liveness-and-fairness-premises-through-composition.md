---
id: FR-489
title: "Carry liveness dependencies and fairness premises through component composition"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-348
    type: references
  - target: ix://agent-ix/filament-specification/FR-176
    type: references
  - target: ix://agent-ix/filament-specification/FR-177
    type: references
  - target: ix://agent-ix/filament-specification/FR-380
    type: references
  - target: ix://agent-ix/filament-specification/FR-362
    type: references
  - target: ix://agent-ix/filament-specification/FR-354
    type: references
  - target: ix://agent-ix/filament-specification/FR-360
    type: references
  - target: ix://agent-ix/filament-specification/FR-491
    type: references
  - target: ix://agent-ix/filament-specification/FR-492
    type: references
---

# FR-489: Carry liveness dependencies and fairness premises through component composition

## Description

When a system claim is composed from claims over component packages, the
verification planner SHALL carry in the composition request, and record in its
result, each safety rely-guarantee, liveness dependency, fairness premise and
environmental assumption as its own typed premise, and SHALL discharge each only
by a proved guarantee that names the same component subject and implies the
premise.

## Inputs

A composition request naming: the component subjects (checked package and
subject identity each); the selected composition rule (FR-348 negotiation, FR-176 assume-guarantee, FR-177 protocol refinement, FR-380 refinement transfer); and four
premise lists, none collapsed into a flag:

- `environment`: the environmental assumptions, each with its supplier;
- `relies`: for each component, the peer safety guarantees it relies on, each
  naming the peer subject and guarantee;
- `liveness_dependencies`: for each component liveness guarantee, the peer
  liveness guarantees whose progress it depends on, each naming the peer
  subject and guarantee;
- `fairness`: the fairness constraints (FR-362) each component guarantee holds
  under, and the fairness the composition supplies.

And the obligation identity of each supplied component guarantee.

The request is authored as an FR-491 `composition-decl`, which fixes the
components, the rule and the premises and derives the four lists as premise
slots. Under the rule `assume-guarantee` the planner reads the slots, the
supplied guarantees and any discharge records from one FR-492 settlement
request, and that library settlement is planner-local; the same declaration
selected by name as an item of an analyze request is instead an FR-331
`composition` request item of the existing `protocol` family
([FR-491](FR-491-spell-and-check-a-component-composition-declaration.md)
"Derived item and slots"). A producer that answers that analyze item itself
(a native composition backend) settles it after the same run's premise items,
from those items' own records, by FR-176 rule AG-1 and the settlement below;
it reads no FR-492 request, and every cycle is `unsupported` on that route
(FR-176 "Cycles on the analyze route"). For the same premise records, documents and declaration it
gives the label, cause, certification, counterexample or mismatch and
discharge record the planner gives the FR-492 request, except that its record
carries no FR-243 settlement basis member and its discharge record has no
`run` equal to the planner's, no `by.guarantee`, and a per-component
`certificate` that is the content digest of the premise item's certificate as
that run writes it, where the planner's is `null`: an FR-492 premise result
carries no certificate bytes, so the planner has none to digest. Its FR-521
`axes.settlement` states the basis the Settlement table below gives its label
(FR-521's composition exception), so a native `proved` composition settles
`decisive-witness`. Under any other rule it is
FR-348's
`composition` request item, unchanged.

## Outputs

An FR-360 result for the composed claim and a **premise discharge record**: for
every required premise, the identity of the proved guarantee that discharges it,
the subject it names, the relation by which it implies the premise, its trust
basis (FR-354) and extent.

For an `assume-guarantee` composition the record also carries:

- the rule `assume-guarantee` and the content digests of the shared subject's
  initial-state snapshots and universe documents (FR-176 "Shared subject");
- the run binding: the content digest of the canonical RFC 8785 bytes of the
  analyze request or FR-492 settlement request the composition was settled
  from, so that a reader can check that every premise came from that run;
- the slot order used: the `component-guarantee` slot indices in the
  topological order rule AG-1 discharged them in;
- the conclusion fairness: every `supplies` constraint and every environment
  scheduling constraint the composed claim is conditional on;
- each environment record used as an assumption, by name and with the content
  digest of the canonical RFC 8785 bytes of the record;
- per `component-guarantee` slot: the slot's assumption set `A(G)`, the used
  set `U(G)` (FR-176 "Filling a slot by weakening"), the premise's request position in
  the run and its typed slot key, and the content digest of the premise's
  certificate bytes, or `null` when the premise carries no certificate;
- per `rely` or `liveness-dependency` slot: the peer's own
  `component-guarantee` slot that discharges it.

**Certification of the composition.** An environment record is an
assumption: it is never certified or trusted, and it neither raises nor
lowers the certification of the premises. The composed claim is conditional
on every environment record and every conclusion-fairness constraint the
record lists, and any certification the composition carries covers only that
conditional claim. The composition result SHALL state that condition beside
its value, not only inside the record: whenever it uses an environment record
it carries `conditional_on`, the name and digest of each such record
([FR-492](../../objects/interfaces/FR-492-planner-settlement-request.md)
"Planner result"), so a reader of the verdict alone sees what it rests on. A `proved` composition SHALL carry certification
`certified` only when an independent checker has re-derived the discharge
record from the composing package and its dependency packages (the slots,
keys, assumption sets, cycles, interface mismatch, slot order, peer slots and
fairness implications) and checked each premise certificate against the
obligation it rebuilt; otherwise it carries `trusted` when a deciding premise
is `trusted` and `uncertified` in every other case.

## Behavior

**Premises are typed and separate.** A safety rely is discharged by a safety
guarantee, a liveness dependency by a liveness guarantee over the peer subject's
stutter closure where FR-380 requires it, a fairness premise by a supplied
fairness constraint under FR-380's kind and granularity rule and an
environmental assumption by a supplied assumption record. A guarantee of one
kind never discharges a premise of another.

**Discharge.** A guarantee discharges a premise only when its subject equals the
premise's subject (the same checked package and subject identity) and the
guarantee implies the premise. Two input shapes are distinguished:

- a supplied component guarantee that is over another subject, weaker than the
  premise, of another kind, or a same-named guarantee from another package
  does not discharge the premise; the premise stays unmet and the composition
  settles `inconclusive`, cause `premise-unproved`, naming the premise, unless
  another supplied guarantee discharges it;
- a request that names a discharge record (a premise paired with the
  guarantee that is claimed to discharge it) whose guarantee subject differs
  from the premise's subject, or whose identity names no settled result, is a
  malformed request, refused `invalid_runtime_input`/`invalid-value` naming the
  member (FR-380).

**Declared interface.** A premise's peer interface is declared when the
composition declares a guarantee of the peer at the premise's clause
(FR-491). The declared interface absent from, or weaker than, what a `rely` or
`liveness-dependency` premise needs refutes the composition, naming the peer
component and the interface (FR-348-AC-2, FR-492 "Interface mismatch"); this
is decided from the declaration alone. A declared interface that is neither
absent nor weaker, whose own result is not `proved`, leaves the premise unmet
and the composition `inconclusive`, `premise-unproved`, as the rows below say.
The same holds of every supplied guarantee in the first bullet above:
supplied results are never an interface mismatch.

**Implication.** A supplied guarantee implies a `rely` or
`liveness_dependencies` premise exactly when its FR-331 request item's
subject is the premise's peer subject, its claim node is the premise's peer
guarantee clause, FR-363 gives it the premise's form, and every constraint
of its fairness set is implied, under FR-380 "Fairness implication" with the
restriction of FR-176 "Fairness", by a constraint of the composition's
conclusion fairness: a `supplies` constraint or an environment scheduling
constraint. Under that restriction a `weak` `each` constraint never implies a
`weak` `whole` constraint on the same operation. The planner decides no other
entailment: a different clause, however strong, does not discharge the
premise. A `fairness` premise is discharged by a conclusion-fairness
constraint that implies it under the same rule, and a component-guarantee slot
by a `proved` result of that guarantee's own item made under a subset of the
slot's assumption set (FR-176 "Filling a slot by weakening"). Under
`assume-guarantee`, the guarantee's subject and the premise's peer subject
are one shared subject (FR-176 "Shared subject").

A result that merely references another result is not evidence of the
premise's validity (FR-354); the referenced result is read.

**Cycles.** A cyclic SCC is evaluated only for the `assume-guarantee` rule
under the exact `filament.composition.guarantee-powerset/v1` definition bound
to the composition body and lock (FR-176, FR-491, FR-322). Its carrier is the
powerset of the SCC's qualified guarantee identities, ordered by subset, with
empty bottom and complete-SCC top. A different or absent selection leaves the
cycle `unsupported`; identity alone does not supply semantics.

The checker starts at the empty set. In each synchronous round, it checks each
guarantee under exactly the subset of its declared `rely` and `depends` peers
that were proved in the preceding round. The component provider supplies the
ordinary FR-492 result for that exact assumption key; same-round results are
never assumptions. Only `proved` results enter the next set. The checker
validates the complete request/result pair, package, subject, clause, profile
binding and exact assumption subset, and derives the next set rather than
trusting a supplied set.

The profile's proof-weakening rule requires a valid proof under an authorized
assumption set to remain valid under any authorized superset of that set.
Together with exact request identity and one deterministic result per
guarantee/round, this is the monotonicity contract for the powerset transfer.
The ordered `iterations` record retains the selected `DefinitionRef`, each
round's previous proved set and the exact FR-492 request/result for every
component-guarantee slot. The final record includes the equality round; a
strictly growing sequence cannot exceed `|G|` growth rounds plus that equality
round.

An SCC settles `proved` only after the derived set reaches all of its
guarantees and the next equality round confirms the least fixed point. A valid
`refuted` provider result under the prior proved assumptions whose
counterexample is a real counterexample (FR-176 "Failed component check")
settles the composed claim `refuted`/`decisive-counterexample` with that
checked counterexample; a valid `refuted` result whose counterexample is not
real adds nothing, as an `inconclusive` result does. A provider refusal, malformed or mismatched pair,
`unsupported` result, `incomplete` result or cancellation halts the iteration
and preserves its typed refusal/outcome and cause; none is replaced by a
stable proper-subset result. `inconclusive`, `tested`, `measured`, `declined`
and `absent` results add nothing; rounds continue while the proved set grows.
A stable proper subset then settles `unsupported`, basis `unavailable`, with
the FR-331 `unsupported_projection`/`unsupported-requested-capability`
diagnostic naming kind `composition`, form `fixed-point`, the cycle and its
unproved guarantees. No guarantee in the SCC is available as an assumption to
another composition item. Exhausting the planner's `max_steps` (FR-492's
`planner.max_steps`) or an applicable limit on an exact FR-331 provider item
(whose item-specific setting is defined by FR-331/FR-461) settles typed
`incomplete`; no partial set discharges a guarantee. A malformed declaration
keeps its FR-491 static refusal.

**Settlement.**

| Premises and checks | FR-360 label | FR-243 basis | Cause |
| --- | --- | --- | --- |
| Every premise discharged under a supported rule | `proved` | `decisive-witness` | none; the witness is the premise discharge record |
| A premise discharged by an accepted plugin result that itself carries certification `trusted` (FR-354) | `proved` with certification `trusted` | `decisive-witness` | none; the discharge record cites that plugin result |
| A `rely` or liveness-dependency premise supplied only as an assumption (an environment record offered as its only discharger, FR-492), with no plugin result behind it | `inconclusive` | `unsettled` | `premise-unproved`, naming the premise, with `result` `assumption`; an `environment` premise itself is discharged by its record and listed as an assumption |
| A declared interface absent from, or weaker than, what a `rely` or liveness-dependency premise needs (FR-492 "Interface mismatch") | `refuted` | `decisive-counterexample` | none; the `mismatch` names the peer component and the interface |
| A premise whose declared interface holds and that no supplied guarantee discharges (absent, weaker, of another kind or over another subject) | `inconclusive` | `unsettled` | `premise-unproved`, naming the premise |
| A failed component check whose counterexample is a real counterexample of the composed claim (FR-176 "Failed component check") | `refuted` | `decisive-counterexample` | none; the checked component counterexample is the composition's counterexample, and no `mismatch` member is written |
| A failed component check whose counterexample is not real (it does not replay on the shared subject, holds a closure stutter step, or is a liveness lasso that does not satisfy the conclusion fairness), or that the route cannot replay | `inconclusive` | `unsettled` | `premise-unproved`, naming the component's premise with `result` `refuted`; the component item keeps its own `refuted` record |
| An `assume-guarantee` declaration outside rule AG-1's scope (FR-176 "Scope") | `unsupported` | `unavailable` | `unsupported_projection`/`unsupported-requested-capability`, `detail` naming kind `composition`, form `assume-guarantee`, the guarantee or edge and its `reason` |
| An unsupported composition rule | `unsupported` | `unavailable` | the missing capability (FR-348-AC-4) |
| A well-formed declaration whose dependency graph holds a cycle but has no selected/held matching profile, or whose profile settles at a proper subset after valid non-refuting results | `unsupported` | `unavailable` | `unsupported_projection`/`unsupported-requested-capability`, `detail` naming the kind `composition`, form `fixed-point`, and the cycle's unproved guarantees; scoped to the composition item |
| A fixed-point round has a valid `refuted` component result under its exact prior proved assumptions whose counterexample is real | `refuted` | `decisive-counterexample` | the checked component counterexample; no stable-set result replaces it |
| A round has an `incomplete`, `unsupported` or cancelled result | preserve the typed outcome | `unavailable` | the original typed limit, unsupported cause or cancellation cause |
| A round has malformed or mismatched request/result evidence | -- | -- | refused `invalid_runtime_input` at the iteration entry; no planner result is written |
| A discharge record whose subject differs, or whose identity names no settled result | -- | -- | refused `invalid_runtime_input`/`invalid-value`, naming the member |
| Work or resource bound reached | `failed`, FR-241 `resource-incomplete` (FR-331 result `incomplete`) | `unavailable` | the reached limit |

Unmet premise, trusted assumption, unsupported rule, failed check and
exhausted resources keep their distinct outcomes, trust basis and extent.
Unrelated supported claims in the request continue.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-489-AC-1 | A composition request names the component subjects, the composition rule, the environmental assumptions, the relied-on peer guarantees, the liveness dependencies and the fairness premises as separate lists, and a request that supplies them as one success flag is refused `invalid_runtime_input`/`wrong-value-kind` (FR-492 "Admission"). | Test (TC-983) |
| FR-489-AC-2 | The premise discharge record names, for each required premise, the proved guarantee that discharges it; a supplied guarantee over another subject, a weaker guarantee and a guarantee of another kind each leave the premise undischarged and the composition `inconclusive`, cause `premise-unproved`, naming the premise. | Test (TC-983) |
| FR-489-AC-3 | A two-component fixture whose safety relies and liveness dependencies are all discharged under a supported rule settles `proved`, `decisive-witness`, with the discharge record. | Test (TC-983) |
| FR-489-AC-4 | Two components each depending on the other's progress, in a well-formed declaration under each rule without a matching held profile (and under any rule other than `assume-guarantee`), settle the composition item `unsupported`, `unsupported-requested-capability` naming kind `composition`, form `fixed-point` and both guarantees, before provider calls; no guarantee of the cycle is available as an assumption and no supplied pool or discharge entry makes it `proved`. | Test (TC-983) |
| FR-489-AC-5 | Withdrawn: acceptance of a cycle under a profile-declared lattice has no declaration to build on; AC-4 states the cycle's answer. | Withdrawn |
| FR-489-AC-6 | A premise discharged by an accepted plugin result that carries certification `trusted` settles `proved` with certification `trusted`, the discharge record citing that plugin result. | Test (TC-983) |
| FR-489-AC-7 | An unsupported composition rule settles `unsupported` naming the missing capability. | Test (TC-983) |
| FR-489-AC-8 | A failed component check whose counterexample is not a real counterexample of the composed claim settles `inconclusive`, cause `premise-unproved`, naming the component's premise with `result` `refuted`; one whose counterexample is real settles `refuted` (AC-16). | Test (TC-983) |
| FR-489-AC-9 | An exhausted work or resource bound settles FR-360 `failed` with FR-241 `resource-incomplete` (FR-331 result `incomplete`), naming the reached limit; AC-6 to AC-9 are four distinct outcomes with their own trust basis and extent. | Test (TC-983) |
| FR-489-AC-10 | A discharge record whose guarantee subject differs from its premise's subject, and one whose identity names no settled result, are refused `invalid_runtime_input`/`invalid-value` naming the member; a referenced result that is itself `inconclusive` does not discharge the premise; sibling claims of the same request settle independently. | Test (TC-983) |
| FR-489-AC-11 | A premise supplied only as an assumption, with no plugin result behind it, is not settled `proved`: the composition settles `inconclusive`, cause `premise-unproved`, naming the premise and the assumption; `trusted` belongs to plugin results alone (FR-354-AC-1, AC-6). | Test (TC-983) |
| FR-489-AC-12 | A declared interface absent from or weaker than what a `rely` or liveness-dependency premise needs settles the composition `refuted`, `decisive-counterexample`, naming the peer component and interface; a declared interface whose premise result is absent, `tested`, `inconclusive` or over another subject settles `premise-unproved`, never `refuted`. | Test (TC-983) |
| FR-489-AC-13 | In a selected fixed-point cycle, a valid component `refuted` result whose counterexample is real settles the composition `refuted` with its checked counterexample, and one whose counterexample is not real adds no guarantee; malformed/mismatched evidence is refused, and `unsupported`, `incomplete` or cancellation preserves its own outcome. These outcomes are never overwritten by a stable proper-subset result; non-proof results add no guarantee. | Test (TC-983) |
| FR-489-AC-14 | Under `filament.composition.guarantee-powerset/v1`, a two-guarantee cycle records the empty start, each synchronous exact-assumption provider result, and the derived sets until both guarantees are proved and an equality round confirms the least fixed point. A changed component package, guarantee clause or unauthorized assumption in one recorded request is refused; a stable proper subset after only valid non-refuting, nonterminal results remains `unsupported`. | Test (TC-983) |
| FR-489-AC-15 | When the analyze item of an `assume-guarantee` declaration is answered by a native composition backend, the backend settles it after every premise item of the same run, from those items' records, with the same label, cause, certification, counterexample or mismatch, and discharge record other than `run`, `by.guarantee` and each entry's `certificate` that the planner gives an FR-492 request holding those records, and with no FR-243 settlement basis member; each native `certificate` is the content digest of its premise item's certificate (or `null` when the item carries none) while the planner's is `null`, since an FR-492 premise result carries no certificate bytes; it reads no record from another run. | Test (TC-2124) |
| FR-489-AC-16 | A composition over one shared subject whose safety guarantee's component record is `refuted` by a counterexample that replays on that subject settles `refuted`, `decisive-counterexample`, carrying that counterexample and no `mismatch`; the same guarantee refuted by a counterexample that does not replay on the shared subject, and a liveness guarantee refuted by a lasso with a closure stutter step or one that does not satisfy a `supplies` constraint, each settle `inconclusive`, `premise-unproved` naming that slot with `result` `refuted`. | Test (TC-2124) |
| FR-489-AC-17 | A `proved` `assume-guarantee` discharge record carries the rule, the shared subject's snapshot and universe content digests, the run binding digest, the topological slot order, the conclusion fairness, the environment records, and per component-guarantee slot `A(G)`, `U(G)`, the premise's request position and key and its certificate digest or `null`, and per `rely` or `liveness-dependency` slot the discharging peer slot; removing any one of these members makes the record unreadable. | Test (TC-2124) |
| FR-489-AC-18 | A `proved` composition whose premises are all `certified` carries certification `uncertified` when no independent checker has re-derived its discharge record, `trusted` when a deciding premise is `trusted`, and `certified` after a checker re-derives the record from the packages and checks each premise certificate. With an `environment` member used as an assumption, the same composition carries `uncertified` with no checker and `certified` after the checker re-derives the record, so the environment record changes neither value; in both runs the result carries `conditional_on` naming that environment record with the content digest of its canonical bytes, and the discharge record's `environment` lists the same name and digest. | Test (TC-2124) |
| FR-489-AC-19 | A peer guarantee conditional on (`weak`, `Op`, `whole`) in a composition that supplies only (`weak`, `Op`, `each`) settles the composition `refuted` with an interface mismatch of `reason` `weaker`; the same composition with an `environment` member whose scheduling constraint is (`strong`, `Op`, `each`) has no mismatch and lists that environment constraint in its conclusion fairness. | Test (TC-2124) |

## Dependencies

- [FR-348](FR-348-admit-compositional-verification.md): composition negotiation;
  this requirement adds only the typed premise transport and its discharge record.
- [FR-491](FR-491-spell-and-check-a-component-composition-declaration.md) and
  [FR-492](../../objects/interfaces/FR-492-planner-settlement-request.md):
  the authored declaration, its slots, and the settlement request and planner
  result.
- [FR-176](../protocol/FR-176-compose-assume-guarantee-contracts.md) and
  [FR-177](../protocol/FR-177-check-protocol-refinement.md):
  the assume-guarantee algorithm and fixed-point rule (FR-176) and protocol refinement (FR-177).
- [FR-380](FR-380-transfer-claims-through-refinement.md): the refinement
  transfer, stutter-closure and fairness rules.
- [FR-362](../temporal/FR-362-apply-fairness-constraints.md),
  [FR-354](../ir-proof/FR-354-record-proof-trust-basis.md),
  [FR-360](../../objects/temporal/FR-360-infinite-trace-result-disposition.md) and
  [FR-243](../../objects/protocol/FR-243-settlement-basis.md).

## References

- Tickets: Linear QSL-1542 (TL-9, RES-74, RES-35).
