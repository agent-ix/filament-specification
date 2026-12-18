---
id: FR-151
title: "Resolve conformance, redefinition and closed dispatch"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/AD-006
    type: references
  - target: ix://agent-ix/filament-specification/FR-150
    type: references
---

# FR-151: Resolve conformance, redefinition and closed dispatch

## Description

When checking specialization or a dispatched call, the model checker SHALL
apply the selected conformance, subsetting, redefinition and method-precedence
rules over a closed declaration set.

## Inputs

The effective view of FR-150; the declared supertypes, subsets and redefines of
its declarations; operation signatures, frames and typed multiplicities; the
`abstract` member of each object type; authored contract clauses and operation
bodies; and the selected `filament.model.complete/v1` definition.

## Outputs

Validated effective declarations and a linked dispatch table, or a located
cycle, incompatibility, unproved refinement or ambiguity refusal.

## Behavior

Type `S` conforms to type `T` exactly when `S` and `T` are the same effective
type or a chain of declared supertypes leads from `S` to `T`. `S`
is strictly narrower than `T` exactly when it is a proper descendant of `T` in
that closed graph; equal shapes of distinct declarations never make one
narrower. Redefinition retains correspondence and cannot weaken inherited
contracts. Dispatch selects, for each closed subtype, the unique undominated
method; registration, source or declaration order never resolves ambiguity,
and no linearization is applied. An abstract type has no direct instances.

## Conformance rules

### Checked-fact admission and stage ownership

The checker SHALL admit actual authored contract clauses before running the
entire conformance stage, in the stage order of the selected
[`value-accounting.md`](../../../proposals/filament-v1/definitions/value-accounting.md).
It SHALL retain the facts derived once from that admission on the one checker
graph. It SHALL NOT accept caller-asserted facts, rebuild synthetic clauses,
call a second checker or expose a public partially checked graph as authority.
Only successful completion of all admission, conformance and dispatch stages
can seal the final checked-package authority. Structural normalization alone
does not establish this authority.

Structural assembly SHALL defer model-owned redefinition value-type,
multiplicity and refinement verdicts to this conformance stage. Its provisional
clause environment uses the actual normalized member identities and parent
projection context below, not a silently accepted narrowed model. In
particular, R05's incompatible multiplicity and R08(c)'s object-type narrowing
SHALL reach their FR-151 axes; an earlier generic attribute-flattening or
reference-field-equality check SHALL NOT replace their causes or suppress
independent conformance failures. An independent unresolved source name,
malformed source construct or clause typing failure still ends its earlier
stage with its actual cause. Missing postconditions are valid absence (`true`),
not an admission error.

All static and fact-dependent conformance axes SHALL run in one exhaustive
stage after successful checked-fact admission. When a package has both a
static variance failure and an unproved refinement, both SHALL be reported in
the selected member/axis order. No static conformance refusal at intake may
prevent the refinement axis from running. The one operation-owned model meter,
multi-selection stage barriers and denial suppression are those of the selected
accounting definition; a model meter is neither restarted nor charged twice
at this boundary.

Rule `filament.model.conformance.variance/v1` checks a redefining member against the
member it redefines on these independent axes, in this order, charging one
`conformance.axis` before each axis runs and reporting every failing axis in
this order; checking is exhaustive under the limits (FR-150), while a runtime
check stops at its first failure:

| Member kind | Axis | Rule | Refusal |
| --- | --- | --- | --- |
| field | value type | the redefining type conforms to the redefined type; for value types, the FR-149 equality-conversion table admits the redefining type to the redefined type | `ill_typed`/`variance-result` |
| field | multiplicity | rule below | `ill_typed`/`multiplicity-narrowing` |
| field | refinement | obligation below | `undefined_expression`/`unproved-refinement` |
| operation | arity | equal parameter count; when unequal, no parameter axis is checked | `ill_typed`/`type-mismatch` |
| operation | parameter type at explicit position `i` | the redefined parameter type conforms to the redefining one (contravariant); each side's type is its FR-322 step 4 type, which its `typeRef`, multiplicity and presence give, so an `optional` parameter of `X` and a `required` parameter of an option value type over `X` are one type and pass, while `Option<X>` and `X` never conform: a redefinition keeps whether each parameter is optional, because a call is typed against the redefined signature and linked to the redefining body, and the redefined precondition is evaluated over the same arguments (FR-154 "Operation parameter presence"). Explicit parameter positions are zero-based within `params`; a `variance-parameter.index` in the refusal cause is receiver-relative and equals the explicit position plus one (the receiver is index 0) | `ill_typed`/`variance-parameter` |
| operation | parameter multiplicity `i` | the redefined multiplicity conforms to the redefining one | `ill_typed`/`multiplicity-narrowing` |
| operation | result type | the redefining result type conforms to the redefined one; both absent passes; one absent fails | `ill_typed`/`variance-result` |
| operation | result multiplicity | the redefining multiplicity conforms to the redefined one | `ill_typed`/`multiplicity-narrowing` |
| operation | effect | frame inclusion below | `ill_typed`/`effect-escape` |
| operation | precondition | by construction below | none |
| operation | postcondition | by construction below | none |

The receiver is parameter index 0 and is covariant by construction: the redefining
receiver type is the redefining owner. Explicit parameter `position` values are
zero-based within the `params` array; their receiver-relative cause index is
`position + 1`. Rule
`filament.model.conformance.multiplicity/v1`: typed multiplicity `[l2, u2]`
conforms to `[l1, u1]` exactly when `l1 <= l2` and `u2 <= u1`, where
`unbounded` is greater than every finite value; `ordered` and `unique` must be
equal, otherwise `ill_typed`/`multiplicity-narrowing`. Subsetting is checked by
the same rule: the subsetting feature's type conforms to the subsetted
feature's type (`ill_typed`/`subsetting-type`) and its multiplicity conforms
(`ill_typed`/`multiplicity-narrowing`).

Rule `filament.model.conformance.effect/v1`: an effect set is the operation's
declared frame `{modifies, creates, deletes}`. The redefining effect
is included in the redefined effect exactly when each modified field is a
modified field of the redefined effect or reaches one through `redefines`
links, and each created or deleted type conforms to some created or deleted
type, respectively, of the redefined effect. A create or delete of a subtype is
covered by a grant for its supertype. Any other entry is `effect-escape`, one
refusal per entry. The same inclusion governs FR-013 frames under inheritance.

Rule `filament.model.conformance.refinement/v1` makes contracts Liskov-correct by
construction, so no implication between authored expressions is proved. The
checker SHALL form the effective precondition `eff(m)` of an operation member
`m` as `own(m) or eff(r)` for the one member `r` that `m` redefines, and as
`own(m)` when `m` redefines none, with `eff(r)` formed the same way along the
redefinition chain. `own(m)` is the conjunction of `m`'s own precondition clauses in ascending
clause name (UTF-8 bytes), left to right, evaluated under FR-006's
short-circuit, so that the name order decides which clause is evaluated and
charged first and whether a clause that is undefined is reached; it is `true`
when `m` has no clause. The order depends on the clause names alone, never on
the source position, the source unit or the order in which units are linked,
so reordering or re-splitting declarations across linked units cannot change an
outcome. Clause names are native declaration names, which are unique within the
linked package, and an ambiguous declaration across units is refused
`ambiguous_declaration`/`ambiguous-name` (shared grammar, native declaration
names), so the names in one member are distinct and the order is total.
The effective postcondition is the conjunction of its own
postcondition clauses with theirs; and the effective invariant of a type is the
conjunction of its own invariant clauses with those of every ancestor. An
absent precondition is `true`, and an absent postcondition or invariant is
`true`. A subtype therefore cannot weaken an invariant or postcondition or
strengthen a precondition, and no refusal exists for those axes.

The one obligation not discharged by construction arises when a field
redefinition narrows the value type or multiplicity and an exposed operation of
the owning effective type (inherited or own) writes that field. That operation's
effective postcondition must establish the narrowed domain through FR-146
closed guard facts: an interval fact for a narrowed numeric domain, a presence
fact for a raised lower bound. Inside the postcondition, `self` is a stable-path
root (FR-146), and for this obligation a projection `self.f` onto the narrowed
field or the field it redefines has the declared facts of the redefined parent
member being refined (its declared type interval and multiplicity), never the
narrowed type; a narrowed declaration therefore never discharges its own
obligation. A missing fact is refused
`undefined_expression`/`unproved-refinement` with obligation `field-domain` or
`field-presence`; a narrowing no FR-146 fact form can express (a narrowed
object type or an upper bound on a collection) is refused with obligation
`no-proof-form`. No SMT or external prover is selected.

For this obligation, the projection's parent context SHALL apply during actual
clause typing as well as fact derivation, including the immediate parent's
declared presence, multiplicity and value interval. Thus a required narrowed
leaf does not make `present(self.f)` ill-typed when its parent is optional,
and the narrowed leaf's own bounds never establish the obligation. Other
projections retain their ordinary typing context and original observation.

Each obligation belongs to the exposed writer of the owning effective type.
Only that writer's effective postcondition (its own clauses conjoined with
clauses on its declared operation-redefinition lineage) may discharge it.
A sibling's or strict descendant's own clause SHALL NOT discharge its
ancestor's obligation merely because source names resolve to the same root
operation. Multi-level field redefinitions SHALL check each immediate-parent
pair, with its own exposed writer set. If no exposed operation writes the
field, no writer obligation or `no-proof-form` refusal arises. The field's
refinement axis still charges once in its existing position after multiplicity.

At runtime, subsetting is checked at binding admission, charged as
`binding.subset-value` under `PopulationAdmissionLimits` and without an
evaluation charge, for every object of a closed population: the values of the subsetting
feature are a subset of the values of the subsetted feature. A violation is
`invalid_runtime_input`/`subsetting-violation`; a population whose object
closure is not established is `incomplete_population`/`incomplete-scope`.

## Dispatch rules

Rule `filament.model.dispatch.single/v1`. A dispatched call is
`receiver.member-name(args)` whose receiver is `self`, a `deref(...)` result or a
`Reference<T>` value. `member-name` resolves statically to exactly one exposed
effective operation `o` of the receiver's static type `T`; its arguments are
type-checked statically against `o`'s signature with reference upcasts only.

Arguments bind to `o`'s parameters by position. A call may omit a trailing run
of optional parameters (FR-154 "Operation parameter presence"): with `n`
parameters and `k < n` arguments, the call is admitted exactly when every
parameter at positions `k` to `n - 1` is `optional`, and each omitted parameter
takes the absent value of its type `Option<X>`, exactly as if the call wrote
`absent` at that position. An optional parameter before a supplied argument is
not omitted: the call writes `absent`, `Some(e)` or another expression of type
`Option<X>` there. An argument at an optional parameter is checked against
`Option<X>` by FR-143's option rules, so a bare `X`-typed argument is
`ill_typed`/`type-mismatch` at the argument (no implicit wrap), and the
omitted and the explicit-`absent` spellings of one call are one call with one
checked form (FR-322 "Model-owned members"). A call that omits a `required`
parameter, or that supplies more arguments than `o` has parameters, is
`ill_typed`/`type-mismatch` at the call, naming `o` and the position of the
first omitted required parameter or the first extra argument. Inside the
operation's own clauses and body an optional parameter `p` is a value of type
`Option<X>`: `present(p)` is a Boolean, `value(p)` is `X` under FR-146's
presence obligation and FR-005's guard facts (an unguarded `value(p)` is
`undefined_expression`/`unproved-presence`), and `deref(p)` over an
`Option<Reference<T>>` is `ill_typed`/`type-mismatch`, the reference being
reached as `deref(value(p))`.

Only query operations, whose result is present and whose effect set is empty,
may be called, and only inside invariant, state constraint (FR-382),
precondition and postcondition blocks; a call in a function or operation body is `ill_typed`/`operator-ineligible`.
A body is supplied by an `operation-body` declaration.
Across all source units linked into one package, at most one
`operation-body` declaration SHALL resolve to a given operation identity.
This uniqueness check SHALL use the resolved operation identity after each
unit's local model or import alias is resolved, not the alias spelling. A
second body resolving to an identity already targeted by a body in any linked
unit SHALL be refused by a FSL implementation as
`conflicting_declaration`/`duplicate-declaration`.

At link time, the family of `o` is `o`'s original declaration together with
every redefining operation reaching a subtype of `T`; its members that have a
body are the candidates. For every effective type `S` conforming to `T` in the
closed supertype graph that is not abstract, the applicable candidates are
those whose
effective owner `S` conforms to. Candidate `p` dominates candidate `q` exactly
when `p`'s owner is strictly narrower than `q`'s owner. The unique undominated
applicable candidate is linked for `S`. No applicable candidate is
`ambiguous_dispatch`/`no-applicable`; several undominated candidates are
`ambiguous_dispatch`/`multiple-undominated` with the candidate identities and
dominance pairs. An inherited, unredefined operation reached along several
paths is one candidate by original identity. Each subtype is charged as
`dispatch.subtype`, each (subtype, candidate) test as `dispatch.candidate` and
each dominance-pair enumeration as `dispatch.dominance`. Linking is exhaustive
under the limits: it reports every no-applicable and every ambiguous subtype of
every called operation, in charge order, and then produces no dispatch table.
The subtype set is closed because every supertype edge is a member of the
admitted domain package. Every ambiguity is therefore a link-time refusal.

Dispatch edges are call-graph edges. For each dispatched call, the FR-146
call graph has an edge from the declaration containing the call (a function,
an invariant, state constraint, precondition or postcondition clause, or an
operation body) to
every candidate's `operation-body` and to every precondition clause of every
candidate's effective precondition, which the call evaluates. Operation bodies
and contract clauses have no `decreases` form, so a cycle containing a dispatch
edge is refused at link time as `refused { code: invalid_package, cause:
definition-cycle }`, one refusal per strongly connected component, listing its
edges ascending by caller and then callee source declaration order; for
example, a precondition of `A.size` that calls `self.size()` is a self-loop.

Preconditions are not part of applicability. At runtime the receiver and the
arguments are evaluated, `dispatch.select` is charged, the method linked for
the receiver's most-specific type is selected, the selected member's effective
precondition is evaluated as an ordinary obligation whose false, undefined or
incomplete result propagates (false is `undefined` with the catalogued reason
`precondition-false`), and `evaluation.call` precedes the body. Inside a
postcondition, the receiver's most-specific type is read from the receiver
reference's own observation; an object deleted in the post state keeps its pre
type.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-151-AC-1 | A compatible specialization/redefinition yields one effective member with complete provenance. | Test (TC-196) |
| FR-151-AC-2 | An inheritance cycle or incompatible variance refuses with its named cause and the contributing declarations; a weakened invariant is not expressible because effective invariants are conjunctions. | Test (TC-196) |
| FR-151-AC-3 | Zero or multiple undominated methods for any concrete closed subtype refuse at link time with `ambiguous_dispatch`, every such subtype is reported, an abstract subtype is never a dispatch target, and a call-graph cycle through a dispatch edge refuses `definition-cycle`. | Test (TC-196) |
| FR-151-AC-4 | Parameter, result, multiplicity and effect variance are checked and reported independently, and pre/postconditions are combined by construction. | Test (TC-196) |
| FR-151-AC-5 | Registration and source order cannot change the selected method or resolve an ambiguity. | Test (TC-196) |
| FR-151-AC-6 | A narrowing field redefinition written by an exposed operation without an FR-146 establishing fact refuses `unproved-refinement` with its obligation. | Test (TC-196) |
| FR-151-AC-7 | A false selected precondition yields `undefined` for the call and never selects a less specific method. | Test (TC-196) |
| FR-151-AC-8 | Dispatch charges at their exact `ModelNormalizationLimits` bound complete and the one-less run returns `stage_limit_exceeded` with the dispatch counter, configured bound, attempted count and setting. | Test (TC-196) |
| FR-151-AC-9 | A subsetting feature whose type or multiplicity fails to conform to the subsetted feature refuses `ill_typed` with `subsetting-type` or `multiplicity-narrowing` and names both declarations; a conforming pair retains each declaration's own provenance in the effective view. | Test (TC-196) |
| FR-151-AC-10 | At binding admission over a closed population, an object whose subsetting-feature values are not a subset of its subsetted-feature values refuses `invalid_runtime_input`/`subsetting-violation`, charged as `binding.subset-value` and with no evaluation charge. | Test (TC-196) |
| FR-151-AC-11 | The operation effect axis charges `max(1, t)` work units, where each field write compared against `n` redefined `modifies` entries adds `n × (1 + r)` for the `r` `redefines` links walked from the written field; a write that reaches its one redefined entry through one link charges two. | Test (TC-196) |
| FR-151-AC-12 | With valid clauses, a model containing R03's five static failures and R08(a)'s unproved field-presence reports all six in member/axis order; reversing input declaration order changes neither charges nor failures. | Test |
| FR-151-AC-13 | R08(b)'s actual present(self.xb) clause types and establishes presence from optional A/x despite required B/xb; R08(e) establishes [0,5] from parent Count [0,9], while R08(f)'s [0,6] refuses. A sibling or descendant-only clause cannot discharge B's obligation. | Test |
| FR-151-AC-14 | R05's incompatible multiplicity and R08(c)'s narrowed object type reach their original FR-151 refusals, without generic assembly preemption; an independent unresolved clause name instead refuses in the earlier source/checked-fact stage before any conformance.axis charge. | Test |
| FR-151-AC-15 | Two selected models report every completed conformance failure in canonical selection order independent of alias/source order. Denial in the second model suppresses all failures collected in that unfinished stage, preserves earlier meter consumption and emits exactly the selected incomplete record. | Test |
| FR-151-AC-16 | Two linked source units using different local aliases for the same model identity may each target a distinct operation identity and link successfully; if the second unit instead targets the first unit's operation identity, linking refuses as `conflicting_declaration`/`duplicate-declaration` with no partial result. | Test |
| FR-151-AC-17 | An operation member `B/size` redefining `A/size` has the effective precondition `(PB1 and PB2) or PA` for its own clauses `PB1`, `PB2` and the redefined member's `PA`: with `PB1` true, `PB2` false and `PA` true the call proceeds, and with `PA` false it is `undefined` with reason `precondition-false`, which a flat disjunction of the three clauses would not give. | Test (TC-196) |
| FR-151-AC-18 | An operation member with no own precondition clause has `true` as `own(m)`, so its effective precondition is `true` whatever the redefined member's precondition says. | Test (TC-196) |
| FR-151-AC-19 | A member's own clauses are conjoined in ascending clause name under FR-006's short-circuit, whatever their source order or source unit: with `PB1` undefined (reason `absent-key`, from a `lookup` of a key the population lacks) and `PB2` false the call is `undefined` with reason `absent-key`, and with the two bodies' names swapped, so the false clause sorts first, it is `undefined` with reason `precondition-false` after the false clause and then `PA` are evaluated, the lookup clause being neither evaluated nor charged; the same clauses split across two linked units give the same result in both link orders. | Test (TC-196) |
| FR-151-AC-20 | Over TC-2054's `test/refunds` unit, `pre NoteBy using v on R::Order::note { present(secondApprover) }` and `pre NoteVal using v on R::Order::note { present(secondApprover) implies deref(value(secondApprover)).badge > 0 }` check; `{ value(secondApprover) = firstApprover }` refuses `undefined_expression`/`unproved-presence` at `value(secondApprover)`; `{ deref(secondApprover).badge > 0 }` refuses `ill_typed`/`type-mismatch` at `deref(secondApprover)`. In an invariant of `Desk` (field `order: Order`, `staff: Staff`), the calls `deref(self.order).note(self.staff)`, `deref(self.order).note(self.staff, absent)` and `deref(self.order).note(self.staff, Some(self.staff))` check, and the first two lower to one checked form; `deref(self.order).note()` refuses `ill_typed`/`type-mismatch` at the call naming `note` and position 0; `deref(self.order).note(self.staff, self.staff)` refuses `ill_typed`/`type-mismatch` at the second argument; `deref(self.order).note(self.staff, absent, self.staff)` refuses `ill_typed`/`type-mismatch` at the call naming `note` and position 2. | Test (TC-2054) |
| FR-151-AC-21 | A subtype `RushOrder` of `Order` whose `note` redefines `Order/note` is admitted when both `secondApprover` parameters are `optional`, and when `Order/note`'s is `optional` and the redefining one is `required` typed by the option value type `OptStaff` over `Staff` (one type). With (`Order/note`, `RushOrder/note`) presences (`required`, `optional`) and (`optional`, `required`), both typed `Staff`, it refuses `ill_typed`/`variance-parameter` on the parameter type axis for `secondApprover` at explicit position 1, with receiver-relative cause index 2. | Test (TC-2054) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.

## References

- Tickets: Linear QSL-48.
