---
id: FR-145
title: "Convert and query every collection kind explicitly"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-041
    type: references
  - target: ix://agent-ix/filament-specification/FR-144
    type: references
  - target: ix://agent-ix/filament-specification/FR-146
    type: references
  - target: ix://agent-ix/filament-specification/FR-149
    type: references
---

# FR-145: Convert and query every collection kind explicitly

## Description

When applying a collection conversion or query, the evaluator SHALL derive the
result kind, order, uniqueness, multiplicity and bound from the selected
operation contract.

## Inputs

Bounded collection, typed pure function/predicate, target kind and result bound.

## Outputs

A typed collection/scalar result, explicit loss record, refusal or incomplete
outcome.

## Behavior

`map` and `collect` are one operation. Filter preserves the source kind where
closed under filtering. Flatten defines source/element kind combinations and
combines occurrence order/multiplicity without implicit deduplication. Fold and
reduce over a set or bag admit only the closed step catalog below, fold takes
its declared identity and reduce has no empty value. Conversions that lose order or duplicates report that loss.
`dropFirst` and `removeOne` shrink a collection by exactly one occurrence.

## Operation matrix

| Operation | Sequence | Set | Bag | Ordered set |
| --- | --- | --- | --- | --- |
| `map` / `collect` | Preserve source occurrence order and multiplicity. | Produce a set and coalesce equal results. | Preserve result multiplicity. | Preserve first-result order and coalesce later equal results. |
| `filter` | Preserve surviving occurrence order and multiplicity. | Preserve the set of surviving values. | Preserve the multiplicity of surviving values. | Preserve the order of surviving first occurrences. |
| `flatten` | Concatenate nested semantic occurrences in outer then inner order. | Union nested values. | Sum nested multiplicities. | Preserve first occurrence while traversing outer then inner order. |
| `count` | Count occurrences whose predicate is true. | Count members whose predicate is true, so each value contributes zero or one. | Evaluate the predicate once per occurrence and count true occurrences, so each value contributes zero or its multiplicity. | Count members whose predicate is true, so each value contributes zero or one. |
| `dropFirst` | Drop the first occurrence and keep the rest in order. | Not admitted: a set has no first occurrence. | Not admitted: a bag has no first occurrence. | Drop the first member and keep the rest in order. |
| `removeOne` | Drop the first occurrence equal to the value, if any, and keep the rest in order. | Drop the member equal to the value, if any. | Reduce the multiplicity of the member equal to the value by one, dropping the member at zero. | Drop the member equal to the value, if any, and keep the rest in order. |
| `fold` | Traverse occurrence order from the declared identity. | Require a commutative and associative function. | Require a commutative and associative function and apply it once per occurrence. | Traverse declared order from the declared identity. |
| `reduce` | Traverse occurrence order; empty input is undefined. | Require a commutative and associative function; empty input is undefined. | Require a commutative and associative function and apply it once per occurrence; empty input is undefined. | Traverse declared order; empty input is undefined. |

`map` and `collect` are one semantic operation. `flatMap` is exactly
`flatten(map(source, function))`; it is not a separately extensible operator.
An explicit target-kind conversion records each discarded property from
`order`, `uniqueness` and `multiplicity`. An empty fold returns only its declared
identity. An empty reduction has no value; the
[fold and reduce admission](#fold-and-reduce-admission) section states where
that is refused statically and where it is a located undefined outcome.

## Forms, result types and bounds

The source forms are the grammar's `map`, `collect`, `filter`, `flatMap`,
`flatten`, `dropFirst(c)`, `removeOne(c, v)`, `fold<A>(acc, x in c: step, identity: i)`,
`reduce<A>(acc, x in c: step)`, `forall`, `exists`, `count<N>`, `sum<N>`,
`size`, `contains` and `convert<K<T>[min,max]>(c)`. A binder is evaluated once
per visited occurrence. Sequences and ordered sets are visited in occurrence
order, and sets and bags in FR-144 canonical-key order. `forall` stops at the
first false and `exists` at the first true; the empty cases are true and false.
`contains(c, v)` scans in the same visiting order (a bag's distinct members
once each) and stops at the first equal member, matching the
[state contract](../../../proposals/filament-v1/state-contract.md)'s
first-equality stop; an empty `c` is false. `size`
returns the FR-144 bound count (`size<N>(c)` returns the same count typed at the explicit domain `N`, FR-783), and `count<N>` and `sum<N>` keep the
`state-contract` result-domain rules for every kind. `dropFirst(c)` and
`removeOne(c, v)` are total: `dropFirst` of an empty collection is the empty
collection, and `removeOne` of a `c` that holds no member equal to `v` is `c`.
`removeOne` compares `v` with the members under the same FR-144 membership
relation as `contains` (bit identity for a float leaf), so a `v` equal to a
member under that relation is exactly one that `contains(c, v)` finds; it
removes one occurrence, where `filter` removes every occurrence. `size` of the
result is `size(c) - 1` when `c` has an occurrence to drop (`size(c) >= 1` for
`dropFirst`, `contains(c, v)` for `removeOne`) and `size(c)` otherwise. A `sum` over a set or bag
must prove that every accumulated prefix lies inside the domain for every visit
order, not only for the canonical order.

`sum<N>(x in c: e)` over `n` visited occurrences with summands `e_1 .. e_n`
evaluates as follows, equal in value to the `state-contract` left fold from
zero because `0 + e_1 = e_1` is exact:

1. When `n = 0` and `N`'s domain admits `0`, the result is `0`; no addition
   occurs. When `N`'s domain does not admit `0`, an empty source leaves the
   `sum` with no value: a linked `sum` whose source is not proved nonempty
   (`size(c) >= 1`) is refused as an unproved prefix is, below, and direct
   kernel evaluation of an empty source is a located undefined outcome at the
   `sum` with no event.
2. Otherwise the first summand `e_1` seeds the running total `t_1 = e_1` with no
   addition; `t_1` must be a member of `N`'s domain.
3. For each `k` from 2 to `n`, in visiting order, one addition
   `t_k = t_(k-1) + e_k` of `N`'s numeric family is evaluated, followed by the
   uncharged FR-044 decision that `t_k` is a member of `N`'s domain. There are
   exactly `n - 1` additions.
4. The final total `t_n` (or `0`) is gated by one `result-retention` event.

A linked `sum` whose prefixes are not all proved members is
`refused { code: undefined_expression, cause: unproved-range }`. A carried
quantity summand (FR-142 "Carried quantity sum") follows these steps over its
exact magnitudes, its `N` being the summand's own carried type. Under direct
kernel evaluation, a non-member seed or prefix is a located undefined outcome
at that summand or addition; it emits no later event and exposes no total.

`count<N>(x in c: p)` over a source whose size is proved at most `m` has the
count interval `[0, m]`, or `[0, +inf)` when `c`'s size has no proved upper
bound; a guard on `size(c)` in scope narrows `m` as it does for `sum`. The lower
bound is `0` whatever `p` is. If a linked `count` interval is not inside `N`'s
domain, then the checker shall refuse the `count`
`refused { code: undefined_expression, cause: unproved-range }`, as it refuses
an unproved `sum` prefix, so a linked program never meets a count outside its
type at run. Under direct kernel evaluation the final count is gated by
`result-retention` into `N`, and a count outside `N`'s domain is FR-044's
`refused { code: integer_out_of_domain, cause: outside-domain }` at the `count`:
unlike a `sum`, a `count` has no running total in `N`, only its final value.

The static result type is derived from source `K<T>[a,b]`, as follows. `map`
and `collect` over a sequence or bag return `[a,b]`, and over a set or ordered
set return `[min(a,1),b]`. `filter` returns `[0,b]`. `dropFirst` over a sequence or
ordered set `K<T>[a,b]` returns `K<T>[max(a-1,0),max(b-1,0)]`, an unbounded `b`
staying unbounded, and over a set or bag is
`refused { code: ill_typed, cause: operator-ineligible }`, because the operand
has no occurrence order to name a first occurrence; `removeOne` over any kind
returns `K<T>[max(a-1,0),b]`, and its second operand has the element type `T`
exactly as the second operand of `contains` does (a record `v` conforming to a
record `T` is admitted), any other type being
`refused { code: ill_typed, cause: type-mismatch }`. For `flatten` of an outer
`K1<K2<T>[c,d]>[a,b]`, the result kind is `K1`, and the bound is `[a*c,b*d]` for
a sequence or bag, or `[min(a*c,1),b*d]` for a set or ordered set. `flatten`
whose outer kind is a sequence or ordered set and whose inner kind is a set or
bag is `refused { code: ill_typed, cause: type-mismatch }`, because the inner kind has no semantic
occurrence order; there is no implicit key-order substitute. Every other
kind combination is admitted by the operation matrix. Because the derived bound
always contains the actual result, only a constructor or `convert` against an
authored bound can return FR-144 `cardinality_out_of_bound`.

## Fold and reduce admission

`A` is the grammar's `qualified-name` type argument and names the accumulator
type. Because `Integer` and `Boolean` are keywords, they are named through an
`alias-decl` such as `type Total = Integer;`, which creates no new type. `acc`
has type `A`, `x` has the element type, and `step` and the fold identity `i`
must each have type `A`. `fold` requires `identity:` and `reduce` forbids it;
each omission or addition, and each type mismatch, is
`refused { code: ill_typed, cause: type-mismatch }`. For `reduce`, `A` must be
the element type, and the first element initializes the accumulator. Admission
checks typing first: `A`, `identity:` presence, and the types of `step` and
`i`. Only a fold or reduction that is well typed is then checked against the
set-and-bag step catalog below, so a step that fails both is reported as
`type-mismatch`. For a
sequence or an ordered set, any pure total `step` of type `A` is admitted.

An empty `reduce` has no value, for every collection kind. Static definedness
applies exactly as in the
[state semantics](../../../proposals/state-core/state-semantics.md) judgment
`D; A; G; F |- e : T ! defined`: linking a clause, predicate or function body
checks every `reduce` on a path that can execute, and requires a proof that
`size(c) >= 1`, from a declared minimum bound of at least one or a sound FR-044
guard fact on that path. Without the proof, linking returns
`refused { code: undefined_expression, cause: unproved-range }` at the
`reduce`, naming the operand and the `size(c) >= 1` obligation. A `reduce` in an
unreachable branch carries no obligation. Therefore no linked subject evaluates
an empty `reduce`. Only direct kernel evaluation of an unlinked expression over
supplied values, which makes no definedness judgment, can meet one, and it
returns a located undefined outcome with no charge.

For a set or bag, a step is commutative and associative only when all of the
following hold: its body is `acc OP t` or `t OP acc`; `acc` does not occur in
`t`; `t` has type `A`; and `OP` with `A` is `+` or `*` on `Integer`, or `and` or
`or` on `Boolean`. Any other set or bag step, including one over a bounded
`Int`, `Rational`, `Decimal` or quantity accumulator, is
`refused { code: ill_typed, cause: operator-ineligible }` and names the failed
commutativity and associativity obligation. A bounded accumulator is refused because
intermediate membership would depend on visit order. In a clause that
[FR-381](../analysis/FR-381-check-symmetric-populations.md) checks, when the
fold's or reduction's source type contains a reference into a `symmetric` population,
the same refusal is reported as `ill_typed`/`identity-observing-form` naming
that population instead (FR-381 "Precedence over FR-145").

This syntactic catalog is the only way a step's commutativity and associativity
is established. A called function, a library export, a comment or any
declaration of algebraic properties is never trusted and never proves them, so
a step whose body calls a function is refused for a set or bag even when that
function is commutative and associative.

## Explicit kind conversion and loss

`convert<K2<T>[min,max]>(c)` of a `K1<T>` value is the only collection-kind
conversion, and writing `convert` is the explicit acceptance of its loss. The
element type must be identical, and element conversion is
`refused { code: ill_typed, cause: type-mismatch }`. Kind properties are: sequence
{`order`, `multiplicity`}; set {`uniqueness`}; bag {`multiplicity`}; ordered set
{`order`, `uniqueness`}. The completed result carries
`CollectionLoss { discarded }`, where `discarded` is the static set difference
of the `K1` properties minus the `K2` properties, listed in the order `order`,
`uniqueness`, `multiplicity`. It is recorded even when no duplicate actually
occurs. Converting a set or bag to a sequence or an ordered set uses ascending
canonical-key order; in a clause that
[FR-381](../analysis/FR-381-check-symmetric-populations.md) checks, such a
conversion of a collection of references into a `symmetric` population is refused
by FR-381. The authored target bound is checked after coalescing and before
materialization.

## Accounting

Collection evaluation uses only the event kinds and grant order in the
`filament.value.accounting/v2` event table. `evaluation.collection-visit`
precedes each reached input occurrence consumed by a checked traversal;
constructor-element and traversal hooks for one slot charge once. The nested
body, predicate or step uses its own events, including its enclosing
`evaluation.span`. Membership checks use `evaluation.member-test` before each
tested member and `evaluation.child-pair` for each additional reached
structural pair. Scalar integer addition, multiplication, Boolean operations,
rounding and normalization add no routine per-operation work event.

Result and projection storage use the shared `result-retention` and
`projection-retention` events. A collection bound, domain check, equality
decision, or rounding decision is not an additional event kind. Each operation
consumes only the events whose boundaries it reaches; short-circuiting stops
later visits, tests and nested evaluations. `sum<N>` follows the
[collection sum order](../../../proposals/filament-v1/definitions/value-accounting.md#collection-sum-schedule)
for its seed, later summands, domain checks and type-pinned rounding, while its
work remains in the v2 event table; there are no per-family addition charges.

| Form | V2 event scope |
| --- | --- |
| `map`, `collect` | `evaluation.collection-visit` for each consumed source occurrence; nested body events; result-retention for the completed collection. |
| `filter` | `evaluation.collection-visit` and nested predicate events for each reached source occurrence; result-retention for the survivors. |
| `flatten` | `evaluation.collection-visit` for each reached outer and inner occurrence; result-retention for the completed collection. |
| `flatMap` | The reached visits and nested body events of its map and flatten traversals; result-retention for the completed collection. |
| `fold` | The identity and each reached step use their ordinary expression events; consumed source occurrences use `evaluation.collection-visit`; result-retention gates the accumulator. |
| `reduce` | Consumed source occurrences use `evaluation.collection-visit`, and each reached step uses its ordinary expression events; result-retention gates the accumulator. An empty direct-kernel source performs no visit. |
| `forall`, `exists`, `count` | `evaluation.collection-visit` and nested predicate events through the first short-circuit or final occurrence; result-retention gates the scalar result. |
| `sum<N>` | `evaluation.collection-visit` for consumed occurrences; summand and addition work remains in `evaluation.span`; result-retention gates the total. |
| `dropFirst` | The operation's reached traversal work uses `evaluation.collection-visit`; result-retention gates the completed result. |
| `removeOne(c, v)` | The scan uses `evaluation.member-test` and any reached `evaluation.child-pair` events through the first equal member, or through the final member; result-retention gates the result. |
| `size` | The scalar expression uses its enclosing `evaluation.span`; result-retention gates the scalar result. |
| `contains(c, v)` | `evaluation.member-test` and any reached `evaluation.child-pair` events through the first equal member or the final member; result-retention gates the scalar result. |
| `convert` | `evaluation.collection-visit` for each consumed source occurrence; `evaluation.member-test` for reached target membership tests; result-retention gates the completed collection. |

Visits and nested events interleave in evaluation order. The first unavailable
grant returns `incomplete`; no partial collection or accumulator is exposed.
No per-occurrence evaluation proceeds without its applicable v2 event grant.

## Unavailable occurrences

A sequence source can hold unavailable occurrences (FR-144 "Unavailable
occurrences"). Every form visits a sequence in occurrence order, and meeting
an unavailable occurrence is decided where the visit reaches it, so the
outcome is a function of the occurrence positions and never of an engine's
search order:

- **Short-circuiting queries.** `contains`, `forall` and `exists` stop at the
  decisive occurrence: the first member equal to `v`, the first false
  predicate, the first true predicate. When the decisive occurrence comes
  before every unavailable occurrence, the query completes with its value and
  visits no later occurrence, so later unavailable data does not affect it.
  When the visit meets an unavailable occurrence before any decisive one, the
  query returns incomplete there, whatever the later occurrences hold: the
  unavailable value could have been decisive, and a later decisive occurrence
  never stands for it.
- **Whole-source forms.** `map`/`collect`, `filter`, `flatten`, `flatMap`,
  `count`, `sum`, `fold`, `reduce` and `convert` read every occurrence, so the
  first unavailable occurrence they meet returns incomplete with no partial
  collection, count, total or accumulator.
- **`removeOne(c, v)`** runs the `contains(c, v)` scan: an equal member before
  every unavailable occurrence removes it and the result keeps every later
  occurrence, unavailable ones included, in place; an unavailable occurrence
  met first returns incomplete.
- **`dropFirst` and `size`** read no element value. `dropFirst` keeps the
  surviving occurrences, unavailable ones included, at their shifted
  positions, and `size` counts unavailable occurrences as occurrences.

The incomplete outcome is the clause evaluator's `incomplete` disposition with
code `unavailable_observation` and cause `missing-required-valuation`
(FR-272), located by the FR-207 runtime value path of the source collection
followed by an `index` step holding the unavailable occurrence's zero-based
position. For accounting, a traversal whose next event is
`evaluation.collection-visit` emits it for the unavailable occurrence and
stops; `contains` and the `removeOne` scan emit no `evaluation.member-test` for
it, because its occurrence count is unknown, and stop. No form emits a
retention event after an incomplete outcome.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-145-AC-1 | Map/filter/flatten over each collection kind returns the specified kind and deterministic semantic occurrences. | Test (TC-190) |
| FR-145-AC-2 | Fold on an empty collection uses only its required declared identity; a linked `reduce` without a proof of `size(c) >= 1` is `undefined_expression`, direct kernel evaluation of an empty reduction returns located undefined, and a fold without or a reduction with `identity:` refuses. | Test (TC-190) |
| FR-145-AC-3 | A conversion that loses order or multiplicity requires explicit acceptance and records the exact loss. | Test (TC-190) |
| FR-145-AC-4 | The operation matrix determines result kind, occurrence order, uniqueness and multiplicity for every source kind. | Test (TC-190) |
| FR-145-AC-5 | Set and bag folds or reductions refuse a function that is not both commutative and associative. | Test (TC-190) |
| FR-145-AC-6 | Result bounds, flatten kind admission and set/bag canonical-key visit order are derived exactly as specified, and a stopped binder exposes no partial result. | Test (TC-190) |
| FR-145-AC-7 | A kind conversion records exactly the static `CollectionLoss` property difference and refuses element conversion. | Test (TC-190) |
| FR-145-AC-8 | Every query and conversion uses only the v2 events in their specified order: reached traversal occurrences use `evaluation.collection-visit`, membership checks use `evaluation.member-test`, additional structural equality work uses `evaluation.child-pair`, and retained outputs use `result-retention`; arithmetic-family work and bounds, equality and rounding decisions add no event kinds. `contains` stops at the first equal member, and an unavailable grant returns `incomplete` with no partial result. | Test (TC-190) |
| FR-145-AC-9 | A set or bag step outside the closed syntactic catalog is `ill_typed` even when it calls a function that declares or has commutative and associative behavior. | Test (TC-190) |
| FR-145-AC-10 | `dropFirst(c)` over a `Sequence` or `OrderedSet` returns the same kind without its first occurrence in order, is the empty collection for an empty `c`, and has the static bound `[max(a-1,0),max(b-1,0)]`; over a `Set` or a `Bag` it refuses `ill_typed`/`operator-ineligible`; and its reached traversal and retained result use only the v2 event table. | Test (TC-190) |
| FR-145-AC-11 | `removeOne(c, v)` over each collection kind drops exactly one occurrence equal to `v` under the FR-144 membership relation (the first in occurrence order for a sequence, the member for a set or ordered set, one multiplicity for a bag), returns `c` unchanged when no member equals `v`, has the static bound `[max(a-1,0),b]`, refuses a `v` of another type with `ill_typed`/`type-mismatch`, and uses `evaluation.member-test` plus any reached `evaluation.child-pair` events for its scan, followed by `result-retention` for its result. | Test (TC-190) |
| FR-145-AC-12 | With `type Pos = Int[1,5];`, direct kernel evaluation of `sum<Pos>(x in q: x)` over an empty `q` of `Sequence<Int[1,5]>[0,2]` is a located undefined outcome at the `sum` with no event and no value, because `0` is not a member of `Pos`; linking it over `q: Sequence<Int[1,5]>[0,1]` refuses `undefined_expression`/`unproved-range` at the `sum`, the source not proved nonempty, and over `q: Sequence<Int[1,5]>[1,1]` is admitted. | Test (TC-190) |
| FR-145-AC-13 | Over `q: Sequence<Int[0, 9]>` with `u` an unavailable occurrence: on `[1, 1, u]`, `contains(q, 1)` is a completed `true`, `exists(x in q: x = 1)` a completed `true` and `forall(x in q: x = 2)` a completed `false`, each stopping before `u`; on `[u, 1]`, `contains(q, 1)`, `exists(x in q: x = 1)` and `forall(x in q: x = 2)` are each incomplete at `u`; on `[1, u]`, `forall(x in q: x = 1)` is incomplete at `u`. | Test (TC-1483) |
| FR-145-AC-14 | On `[u, 1]` and on `[1, u]`, `filter(x in q: x > 0)`, `map(x in q: x + 0)`, `count<N>(x in q: x > 0)` and `sum<N>(x in q: x)` are each incomplete at `u` with no partial collection, count or total; `removeOne(q, 1)` on `[1, u]` is `[u]` and on `[u, 1]` incomplete; `dropFirst(q)` on `[u, 1]` is `[1]` and on `[1, u]` is `[u]`; `size(q)` on `[1, u]` is 2. | Test (TC-1483) |
| FR-145-AC-15 | Each incomplete outcome of AC-13 and AC-14 carries code `unavailable_observation`, cause `missing-required-valuation`, and the complete FR-207 runtime value path of `q` followed by the `index` step of `u`'s position (0 on `[u, 1]`, 1 on `[1, u]`), preserving the selected observation, typed root subject and all ordered typed steps; a visiting form retains no partial result, and membership tests use only the v2 `evaluation.member-test` and `evaluation.child-pair` event boundaries reached before the unavailable occurrence. The visit and predicate of each occurrence before `u` are charged as for an available sequence, so over `forall(x in q: x = 2)` the incomplete outcome on `[2, u]` charges strictly more `work_units` than on `[u, 1]`, and both charge more than zero. | Test (TC-1483) |
| FR-145-AC-16 | Linked, for `q` of `Sequence<Integer>[0, 5]`, `Bag<Integer>[0, 5]` and `Set<Integer>[0, 5]`: `count<Int[0, 3]>(x in q: x > 0)` is `refused { code: undefined_expression, cause: unproved-range }`; into `Int[0, 5]` and into `Integer` it is admitted; under `if size(q) <= 3` it is admitted and under `if size(q) <= 4` refused the same way; `count<Int[1, 3]>(x in q: true)` over `Sequence<Integer>[0, 3]` is refused the same way. Under direct kernel evaluation, `count<Int[0, 3]>(x in q: x)` over five `true` occurrences of `Sequence<Boolean>[0, 5]` is `refused { code: integer_out_of_domain, cause: outside-domain }` at the `count`. | Test (TC-1653) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
