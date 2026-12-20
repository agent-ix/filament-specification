---
id: TC-198
title: "Closed model lookup"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-153
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-011
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-204
    type: verifies
---

# TC-198: Closed model lookup

## Description

Query lookup/all-instances with complete, unknown, foreign and over-bound populations.

## Test Procedure

Use the subject and inputs named by FR-153. Execute its positive case, each declared boundary, and each explicit refusal/non-conclusive mutation through the real local Rust boundary; compare the complete typed result and artifact accounting with the criterion.

Select `filament.model.complete/v1` through
[`model-complete.md`](../../proposals/filament-v1/definitions/model-complete.md).
Node names, declaration keys, package identity and default limits follow
TC-195. The model is TC-195 F1 imported as `M` by TC-195 S1's shape with
profile alias `V`: object universe `U` = `{model_selection: {identity: test/orders}, root_types: [A]}`, effective types
`A` and `B`, each identified by its structural `{owner_effective_type: null, original}`. Because the original key of `A` (`ix://test/orders/A`) precedes that of `B`,
every `A` member precedes every `B` member in reference-key order.

F1 also declares population **PA**, from artifact `PA` with IR node identity
`ix://test/orders/PA`, whose construct meaning is
`filament.meaning.model.population/v1`, with member types `[A, B]` and extent
`closed`. A runtime member record names its object
identity and the declaration key of its most-specific type.

Population binding `p` has role `population`, anchor `current`, declared
maximum 3 and is bound to PA of F1's ModelSelection with runtime members
**P1**: `a1` and `a2` of type `A` and `b1` of type `B`. Binding `q` is the same
shape over PA with runtime members **P2**: one member `c9` of type `A`. `ra`, `rb` and `rc` are
`Reference<M::A>`, `Reference<M::B>` and `Reference<M::A>` parameters valued
`a1`, `b1` and `c9`.

Population binding `p0` has the same role, anchor, PA declaration,
ModelSelection and P1 runtime members as `p`, but declares no maximum.
PA establishes object and subtype closure for `M::A`; with adequate admission
and evaluation limits, `allInstances<M::A>(p0)` returns the unbounded
`Set<Reference<M::A>>` containing `[a1, a2, b1]` in canonical reference-key
order, retaining the most-specific triples `(U, A, "a1")`, `(U, A, "a2")`
and `(U, B, "b1")`. It has no inferred finite maximum.

Graph population binding `g` has role `population`, anchor `current`, declared
maximum 3 and is bound to PA of F1's ModelSelection with runtime members
**P3**: `a1` of type `A` with `x` targeting `a2`, `a2` of type `A` with `x`
absent, and `b1` of type `B` with `x` targeting `b1`.
`ga1`, `ga2` and `gb1` are `Reference<M::A>` parameters valued `a1`, `a2` and
`b1` of P3, and `gz` is a `Reference<M::A>` parameter valued `z9`, absent from
P3. Unless a row states value limits, use the published defaults.

| Vector | Input | Expected result/disposition |
| --- | --- | --- |
| L01 | `allInstances<M::A>(p)`; `allInstances<M::B>(p)` | `Set<Reference<M::A>>[0,3]` equals `[a1, a2, b1]`, where `b1`'s triple is `(U, B, "b1")`; `Set<Reference<M::B>>[0,3]` equals `[b1]`, with the same reference triple |
| L02 | PA with extent `open`; then PA with member types `[B]` and runtime members `b1` only, and `allInstances<M::A>(p)` | binding admission returns `incomplete_population`/`incomplete-scope`; the subtype-incomplete query returns `incomplete_population`/`unclosed-subtypes` naming F1's ModelSelection, PA, `M::A` and uncovered type `A`. Neither produces a collection |
| L03 | `lookup<M::A>(p, rb) absent undefined`; `lookup<M::A>(p, rc) absent undefined`; `lookup<M::A>(p, rb) absent empty`; `lookup<M::A>(p, rc) absent empty`; `lookup<M::A>(p, rc) absent refused`; `lookup<M::B>(p, ra) absent empty` | `b1` as `Reference<M::A>`; `undefined` with reason `absent-key`; present `b1` as `Option<Reference<M::A>>`; `none`; `refused { code: invalid_runtime_input, cause: absent-key }` naming `p` and `c9`; `refused { code: ill_typed, cause: type-mismatch }` because `A` does not conform to `B` |
| L04 | `lookup<M::A>(p, rx) absent empty` where `rx` is valued `a1` of an object type `Y` that F1 also declares with no supertype, so that `Y` has its own universe `{model_selection: {identity: test/orders}, root_types: [Y]}` | `refused { code: foreign_reference, cause: foreign-universe }` with required `U` and the supplied universe |
| L05 | P1 plus a second member record `a1` of type `B`; P1 plus an exact duplicate of member `a1` with an equal member value, then `allInstances<M::A>(p)`; P1 plus member `z1` of type `ix://test/orders/Z`, not covered by PA's member types | binding admission `refused { code: invalid_runtime_input, cause: conflicting-identity }` listing both `a1` records, after four `binding.member` visits (`population_members` 4); the exact duplicate receives `refused { code: invalid_runtime_input, cause: duplicate_object }` at the fourth `binding.member` visit; admission consumes four `population_members` and produces no population or `allInstances` result; `refused { code: foreign_reference, cause: foreign-type }` for `ix://test/orders/Z` at binding admission after four `binding.member` visits |
| L06 | (1) `p` with declared maximum 2, then `allInstances<M::A>(p)`; (2) `allInstances<M::A>(p0)` over PA/P1 with no declared maximum; (3) `allInstances<M::Count>(p)` for a scalar type | (1) `refused { code: cardinality_out_of_bound, cause: above-maximum }` with bound `[0,2]` and count 3; (2) unbounded `Set<Reference<M::A>>` equals `[a1, a2, b1]` in canonical reference-key order, with triples `(U, A, "a1")`, `(U, A, "a2")`, `(U, B, "b1")`, and no finite default or cardinality refusal; (3) `refused { code: ill_typed, cause: type-mismatch }` |
| L07 | F1 plus operation `A/remove` with no params, no returns and frame `{modifies: [], creates: [], deletes: [A]}`; an invocation deleting `a2`, whose pre population is P1 and post population is P1 without `a2`; in `post Q using V on M::A::remove { ... }`: `allInstances<M::A>(p)`, `pre(allInstances<M::A>(p))`, `lookup<M::A>(p, r2) absent empty` and `pre(lookup<M::A>(p, r2) absent empty)` for `r2` valued `a2` | `[a1, b1]`; `[a1, a2, b1]` with `a2`'s triple `(U, A, "a2")`; `none`; present `a2` with its pre type `A` |
| L08 | `(lookup<M::A>(p, rb) absent refused) = rb`; then over TC-195 F2 with `rb: Reference<M::B>` and `rk: Reference<M::C>`, `rb = rk` | `true` through the FR-149 `Reference<M::B>` to `Reference<M::A>` upcast; `refused { code: ill_typed, cause: type-mismatch }` because neither type conforms to the other |
| L09 | Sort the FR-144 keys `(U, B, "o1")`, `(U, A, "o2")`, `(U, A, "o10")`, `(U, A, "o")` and `(U, A, "o1")`, starting from any permutation | exactly the order `(U, A, "o")`, `(U, A, "o1")`, `(U, A, "o10")`, `(U, A, "o2")`, `(U, B, "o1")`: universe first, then type, then object bytes with a proper prefix first; each identity component compared componentwise as a structural identity (strings as UTF-8 bytes) and `object` by its exact UTF-8 bytes |
| L10 | Over `g`, `reaches(ga2, ga2, M::A::x)`, `reaches(gb1, gb1, M::A::x)`, `reaches(ga1, ga2, M::A::x)` and `reaches(ga1, ga1, M::A::x)`; then the fourth with `value_limits { value_occurrences: 1 }` | `false`; `true`; `true`; `false`; the fourth returns a portable `value-limit` stop `{ setting: value_occurrences, bound: 1, needed: 2, unit: occurrences }` without a Boolean |
| L11 | Over `g`, `deref(ga1).x`; `deref(gz)` | present `a2` as `Option<Reference<M::A>>`; `refused { code: dangling_reference, cause: absent-target-in-complete-population }` for `z9` |
| L12 | PA2: PA's extent and ModelSelection with member types `[A]` only, over runtime members P1 (`a1`, `a2` of type `A`, `b1` of type `B`, where `B` is a direct subtype of `A`); the identity check covers `a1` and `a2` before any edge, so only `b1`'s coverage walk follows one edge, `B` to `A`. Run with `ancestor_steps: 1`, then `0` | At 1 the population is admitted; at 0 a portable stage-limit stop `{ setting: ancestor_steps, bound: 0, needed: 1, unit: edges, location: admission.ancestor-edge }` returns with no population |
| L13 | A package whose header selects no `filament.model.complete/v1` profile and writes a `Population<T>[N]` binding type, `allInstances<T>(p)` and a record-field navigation `r.f`, each beside a `lookup`, a dispatched call and an `operation-body` | the `lookup`, dispatched call and `operation-body` each refuse `unsupported_construct`; the `Population<T>[N]` type, `allInstances` and the navigation raise no `unsupported_construct` and are admitted or refused only by the package's layer selection |
| L14 | F1 imported as alias `M`; PA's canonical member type is `A`, the least of `[A, B]` by declaration key (`ix://test/orders/A` precedes `ix://test/orders/B`), with no `bound` on PA. In `invariant I using V on M::A at current` the body `count<M::A>(o in allInstances<M::A>(M::PA) : true) = 3` over the L07 current snapshot (P1); in `pre Q using V on M::A::remove` the body `count<M::A>(o in allInstances<M::A>(M::PA) : true) = 3 and lookup<M::A>(M::PA, r2) absent refused = r2` over the pre snapshot (P1); in `post R using V on M::A::remove` the body `count<M::A>(o in allInstances<M::A>(M::PA) : true) = 2 and lookup<M::A>(M::PA, r2) absent empty = none and pre(lookup<M::A>(M::PA, r2) absent refused) = r2`, over pre P1 and post P1 without `a2`. Then the refusals: `allInstances<M::A>(M::Nope)`; `M::PA = M::PA`; `let z = M::PA in allInstances<M::A>(z)`; `size(M::PA)`; a clause body that is `M::PA`; alias `M` also an enum name; the same `allInstances<M::A>(M::PA)` in a function body. Then PA with extent `open`; PA with member types `[B]` and runtime members `b1` only, queried `allInstances<M::A>(M::PA)` in `Q`; a snapshot with no PA row | `I` is `true` over `[a1, a2, b1]`; `Q` is `true` (pre population `[a1, a2, b1]`, lookup present `a2` with pre type `A`); `R` is `true` (post population `[a1, b1]`, the lookup `none`, the `pre(...)` lookup present `a2`); each operand is typed `Population<M::A>` (no bracket); `missing_declaration`/`missing-name` at `Nope`; the next four each `ill_typed`/`operator-ineligible` at the name; `ambiguous_declaration`/`ambiguous-name` at the name; `missing_declaration`/`missing-name` in the function body; `incomplete_population`/`incomplete-scope`; `incomplete_population`/`unclosed-subtypes` naming F1's ModelSelection, PA, `M::A` and the uncovered type `A`; `incomplete_population`/`missing-required-artifact`, each with no collection |

## Expected Results

Every positive and boundary result matches FR-153; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results.
