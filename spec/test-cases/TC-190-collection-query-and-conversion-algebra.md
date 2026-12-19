---
id: TC-190
title: "Collection query and conversion algebra"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-145
    type: verifies
---

# TC-190: Collection query and conversion algebra

## Description

Run map/filter/flatten/fold and explicit lossy conversions across every collection kind.

## Test Procedure

Use the subject and inputs named by FR-145. Execute its positive case, each declared boundary, and each explicit refusal/non-conclusive mutation through the real local Rust boundary; compare the complete typed semantic result with the criterion.

Select the `filament.value.complete/v1` definitions through
[`value-complete.md`](../../proposals/filament-v1/definitions/value-complete.md).
Run each case under the finite value limits defined by the value-limits-and-stops contract. Integer literals, parameters, `let` names and field projections require no value evaluation. Every `ill-typed` expectation is a type-checking
`refused { code: ill_typed }` made before evaluation.

| Vector | Input | Expected result/disposition |
| --- | --- | --- |
| Q01 | `map(x in c: 0)` for parameter `c` of `Sequence<Integer>[0,2]` holding `1, 2`, of `Set<Integer>[1,2]` holding `1, 2`, of `Bag<Integer>[0,2]` holding `1, 2` and of `OrderedSet<Integer>[0,2]` holding `2, 1` | `Sequence<Integer>[0,2]` `[0, 0]`; `Set<Integer>[1,2]` `{0}`; `Bag<Integer>[0,2]` with `0` of multiplicity 2; `OrderedSet<Integer>[0,2]` `[0]` |
| Q02 | `filter(x in b: x = 1)` for parameter `b` of `Bag<Integer>[1,3]` holding `1, 1, 2`; `filter(x in o: x != 1)` for parameter `o` of `OrderedSet<Integer>[1,3]` holding `2, 1, 3` | `Bag<Integer>[0,3]` with `1` of multiplicity 2; `OrderedSet<Integer>[0,3]` `[2, 3]` |
| Q03 | `flatten(c)` for parameter `c` of `Sequence<Sequence<Integer>[0,2]>[0,2]` holding `[1, 2]` and `[2]`, of `Set<Set<Integer>[0,2]>[0,2]` holding `{1}` and `{1, 2}`, of `Bag<Bag<Integer>[0,2]>[0,2]` holding `1` and `1, 2`, and of `OrderedSet<OrderedSet<Integer>[0,2]>[0,2]` holding `[2, 1]` and `[1, 3]`; a `Set<Set<Integer>[1,2]>[1,3]`; then `Sequence<Set<Integer>[0,2]>[0,2]`, `OrderedSet<Bag<Integer>[0,2]>[0,2]` and `Set<Sequence<Integer>[0,2]>[0,2]` | `[1, 2, 2]`; `{1, 2}`; `1` with multiplicity 2 and `2` with multiplicity 1; `[2, 1, 3]`; result type `Set<Integer>[1,6]`; `refused { code: ill_typed, cause: type-mismatch }`; the same refusal; admitted with result kind set |
| Q04 | With `type Total = Integer;`, direct kernel evaluation of `fold<Total>(acc, x in e: acc + x, identity: 0)` and `reduce<Total>(acc, x in e: acc + x)` for empty parameters of each collection kind; then link the reduction; then `fold` without `identity:` and `reduce` with `identity: 0` | Each fold returns `0`; each reduction returns a located undefined outcome; linking the reduction refuses `undefined_expression`/`unproved-range` at `size(e) >= 1`; omission or misplacement of `identity:` refuses `ill_typed`/`type-mismatch` |
| Q05 | With `type Total = Integer;`, `type Small = Int[0,30];` and `type Flag = Boolean;`, so `A` is `Total`, `Small` or `Flag`: over `s` of `Set<Integer>[0,3]` holding `{1, 2, 3}`, `fold<Total>(acc, x in s: t, identity: 0)` for steps `t` = `acc + x`, `x * acc`, `acc - x`, `acc + acc`, `add(acc, x)` for `function add using V(a: Integer, b: Integer): Integer pure { a + b }`, `x = 1`, and `acc + x` with `identity: true`; over `Set<Small>[0,3]`, `fold<Small>(acc, x in s: acc + x, identity: 0)`, whose step is well typed; over `Set<Int[0,10]>[0,3]`, the same `fold<Small>`; over `Set<Boolean>[0,2]`, `fold<Flag>(acc, x in s: acc and x, identity: true)`; over `Sequence<Integer>[0,3]`, `fold<Total>(acc, x in s: acc - x, identity: 0)` | admitted with fold value 6; admitted; `refused { code: ill_typed, cause: operator-ineligible }`; the same refusal (`acc` occurs in `t`); the same refusal, even though `add` is commutative and associative; `refused { code: ill_typed, cause: type-mismatch }`, because the step must have type `A`; the same type-mismatch refusal for the identity; `operator-ineligible` (bounded accumulator, found by the catalog after typing succeeds); the same `operator-ineligible` refusal, because the step is well typed and the catalog's condition that `t` has type `A` fails for `x` of `Int[0,10]`; admitted; admitted |
| Q06 | For parameters: `convert<Set<Integer>[0,3]>(a)` with `a` of `Sequence<Integer>[0,3]` holding `1, 2, 3`; `convert<Sequence<Integer>[0,3]>(b)` with `b` of `Bag<Integer>[0,3]` holding `2, 1, 1`; `convert<Bag<Integer>[0,2]>(o)` with `o` of `OrderedSet<Integer>[0,2]` holding `2, 1`; `convert<Set<Integer>[0,1]>(d)` with `d` of `Sequence<Integer>[0,2]` holding `1, 1`; `convert<Set<Integer>[0,1]>(e)` with `e` of `Sequence<Integer>[0,2]` holding `1, 2`; `convert<Set<Int[0,5]>[0,2]>(x)` for `x` of `Set<Integer>[0,2]` | `{1, 2, 3}` with `CollectionLoss { discarded: [order, multiplicity] }` although no duplicate occurred; `[1, 1, 2]` with `discarded: []`; `discarded: [order, uniqueness]`; `{1}`, checked after coalescing; `refused { code: cardinality_out_of_bound, cause: above-maximum }`; `refused { code: ill_typed, cause: type-mismatch }` for the element conversion |
| Q07 | `map(x in s: 0)` for parameter `s` of `Set<Integer>[0,3]` holding `1, 2, 3` | `{0}` as a set result |
| Q08 | `exists(x in q: x = 2)` for a sequence holding `1, 2, 3`; then `filter(x in q: x = 1)` | `true`; then `[1]` as a sequence result |
| Q09 | `convert<Set<Integer>[0,3]>(q)` for a sequence holding `1, 2, 1` | `{1, 2}` with `CollectionLoss { discarded: [order, multiplicity] }` |
| Q10 | With TC-189 C06's `Holder`, `h1`, `h2`, and `hs` holding `h2, h1`: `contains(hs, h2)`; `contains(hs, h1)`; `contains(hs, h2)`; then `size(hs)` | `true`, `true`, `true`, and `2` |
| Q11 | With `type Total = Integer;`, `fold<Total>(acc, x in q: acc + x, identity: 0)` for a sequence holding `1, 2` | `3` |
| Q12 | With `type Small = Int[0,3];`, evaluate `sum<Small>(x in q: x)` for a sequence holding `1, 2` under `integer_bits: 3`, then `integer_bits: 2`; also evaluate it for `[2, 2]`, for an empty sequence, and link the same sum | `3`; then a portable `value-limit` stop for `integer_bits` with `bound: 2`, `needed: {kind: exact, size: 3}`, `unit: bits`, and no value; the `[2, 2]` result is a located undefined outcome because `4` is outside `[0,3]`; the empty result is `0`; linking refuses `undefined_expression`/`unproved-range` because the prefix is not proved inside `Small` |
| Q13 | `dropFirst(c)` for a sequence holding `4, 4, 5`; an ordered set holding `3, 1, 2`; an empty sequence; then a set and a bag | `[4, 5]` with the second `4` retained; `[1, 2]`; `[]`; set and bag refuse `ill_typed`/`operator-ineligible` |
| Q14 | `removeOne(c, v)` for a bag holding `1, 1, 2` with `v = 1`; sequence holding `2, 1, 1` with `v = 1`; ordered set holding `2, 1, 3` with `v = 1`; set holding `1, 2` with `v = 2` and `v = 9`; set with `v = true` | Bag with multiplicity of `1` reduced to one; sequence `[2, 1]`; ordered set `[2, 3]`; set `{1}`; unchanged set `{1, 2}`; final case refuses `ill_typed`/`type-mismatch` |
| Q15 | With `type Pos = Int[1,5];`, direct kernel evaluation of `sum<Pos>(x in q: x)` over an empty sequence; then link over a sequence whose source is not proved nonempty; then link over a nonempty singleton | Located undefined outcome at `sum` with no value; refusal `undefined_expression`/`unproved-range`; admitted |

## Expected Results

Every positive and boundary result matches FR-145; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results.
