---
id: FR-144
title: "Preserve complete collection-kind semantics"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-008
    type: references
  - target: ix://agent-ix/filament-specification/AD-005
    type: references
  - target: ix://agent-ix/filament-specification/FR-149
    type: references
  - target: ix://agent-ix/filament-specification/FR-204
    type: references
  - target: ix://agent-ix/filament-specification/FR-143
    type: references
  - target: ix://agent-ix/filament-specification/FR-181
    type: references
  - target: ix://agent-ix/filament-specification/FR-148
    type: references
---

# FR-144: Preserve complete collection-kind semantics

## Description

When constructing or comparing a collection, the evaluator SHALL preserve the
selected sequence, set, bag or ordered-set algebra.

## Inputs

Element type, collection kind, an optional declared cardinality bound and
occurrences. An absent bound means unbounded.

## Outputs

A typed bounded collection/equality result or refusal.

## Behavior

Sequences preserve order and duplicates. Sets preserve membership without
duplicates and expose no semantic iteration order. Bags preserve multiplicity
without semantic order. Ordered sets preserve first-occurrence order and
uniqueness. Equality follows those rules and all materialization checks the
declared maximum before allocation.

## Collection-kind table

| Kind | Occurrence model | Equality | Canonical representation |
| --- | --- | --- | --- |
| `Sequence<T>` | ordered occurrences; duplicates retained | equal length and pairwise element equality | occurrence order |
| `Set<T>` | unique members; no semantic order | identical member set | ascending type-owned total key |
| `Bag<T>` | member-to-positive-multiplicity map; no semantic order | identical members and multiplicities | ascending key plus multiplicity |
| `OrderedSet<T>` | first-occurrence order plus uniqueness | identical ordered member sequence | semantic occurrence order |

Every admitted set, bag and ordered-set element type has a total canonical key
(below), so set and bag canonical ordering always exists and never uses
insertion or hash order. Bounds are inclusive (`min..max`), checked before
materialization, and count occurrences for sequences/bags and members for
sets/ordered sets.

The canonical representation is an order, not a byte encoding. The canonical
order of a set or bag is exactly the ascending typed total key order below;
this requirement defines no byte encoding, sort-key bytes or hash. The one
QSpec-owned collection serialization is the FR-181 typed canonical form, which
orders set and bag elements by their encoded bytes, not by this key order; any
other consumer that serializes a collection value uses its own owning
serialization contract.

## Bound and type identity

The cardinality bound, when authored, is part of the collection type. An
absent bound means unbounded: no minimum and no maximum apply, and
construction and traversal never refuse for cardinality. `K<T>[a,b]` and
`K2<T2>[c,d]` are the same type exactly when `K = K2`, `T` and `T2` are the same
type, and either both bounds are present with `a = c` and `b = d`, or both are
absent; element-type identity includes every nested bound or its absence. A
bound present on one side and absent on the other is a different type. FR-149
admits no collection equality conversion, so `=` or `!=` between collection
types that differ only in bound, including only in bound presence, is
`refused { code: ill_typed, cause: type-mismatch }`. Such values are compared by
first binding an FR-145 same-kind `convert<K<T>[a,b]>(c)` (or, to an unbounded
target, `convert<K<T>>(c)`) through `let`, whose loss is empty and whose target
bound, when present, is checked at run time. A bound is not only a construction
check, and no implicit widening or narrowing exists between a present and an
absent bound, or between two different present bounds.

## Collection literal typing

A collection literal (`sequence[...]`, `set[...]`, `bag[...]` or
`orderedSet[...]`) has no standalone type. It is checked against the unique
expected type of its position: a declared field, parameter or result type, a
`convert` target, the element type of an enclosing literal, or the static type
of the other operand of `=` or `!=`. The expected type must be a collection of
the literal's kind, `K<T>[a,b]` or the unbounded `K<T>`; the literal then has
exactly that type, and
each element expression is checked against the expected type `T`. A literal
without a unique expected type, such as both operands of `=` or the right side
of an unannotated `let`, is `refused { code: ill_typed, cause: ambiguous-literal }`.
A literal of another kind is `refused { code: ill_typed, cause: type-mismatch }`.
A present bound is checked by construction at run time, not by type checking;
an absent bound admits every constructed count.

When a collection literal spelling `set`, `bag` or `orderedSet` is also the
name of a value binding visible at the expression, and the bracketed form can
be checked both as that binding's postfix index and as a collection literal
against the position's expected type, the expression is ambiguous. The checker
SHALL refuse it as `ill_typed` with cause `ambiguous-literal`; neither the
expected type nor parser alternative order selects one interpretation. This
rule applies to the complete `set[...]`, `bag[...]` and `orderedSet[...]`
spellings, including an index whose result type is itself a collection. If
only one interpretation is well-typed, that interpretation applies. A
collection literal with no visible value binding of the same spelling keeps
the unique-expected-type rule above.

## Element admission and canonical keys

Uniqueness and multiplicity in a `Set`, `Bag` and `OrderedSet` are decided by
the **collection membership relation**: FR-149's equality matrix with one
change, that a `Float32` or `Float64` leaf at any depth inside a member is
compared by FR-148 `bitIdentical` (the same width and identical bits). So
`+0` and `-0` are two members, two NaNs are one member exactly when their bits
are identical, and a record, tuple, option or union holding a float is one
member with another exactly when every field or payload is the same member. The
relation is selected by the collection kind, never by an operator: `=` and `!=`
over a type containing a float compare a float leaf by `numericEqual`, and `=`
between two sets, bags or ordered sets of floats matches their members by this
relation (FR-149 "IEEE relations").
Construction, FR-145 coalescing and `contains` all use this relation. An event
type (FR-149), or a type containing one at any depth, admits no membership
relation, so a `Set`, `Bag` or `OrderedSet` of it is
`refused { code: ill_typed, cause: operator-ineligible }`. `Sequence<T>` admits
every complete-V1 element type.

An element type that is clock-bearing (FR-415 "Clock places") admits no FR-149
`=`, because equality would read its clocks. A `Set`, `Bag` or `OrderedSet` of a
clock-bearing element type is admitted all the same: uniqueness and
multiplicity are decided by the collection membership relation over the
elements' data parts (the values with every clock component removed), which
must admit that relation, and the canonical
key of an element is the key of its data part. `Set<Clock>` therefore holds at
most one element and `Bag<Clock>` one element for each occurrence. Collection
equality, `contains` and `convert` that compare elements as values refuse
`invalid_timed_model`/`clock-read-outside-constraint` over such a collection.
A `Map` key type SHALL be a scalar type with a total canonical key below (a
scalar key type, FR-154 "Map types"): a key type that is clock-bearing, a
record, tuple or union, an `Option`, a collection, a `Map`, a `Reference`, or a
type with no row below (the natives `Rational` and `Decimal`) is
`refused { code: ill_typed, cause: operator-ineligible }`. A native `Text` map
key with no bounds and no profile (FR-154 "Map types") has the `String` row's
key: its exact Unicode scalar sequence, with no normalization.

Every type that admits the membership relation has a total canonical key,
exactly as follows. Keys are compared as written, and two values have equal
keys exactly when they are the same member under the relation.

| Type | Canonical key |
| --- | --- |
| `Boolean` | `false` before `true` |
| `Integer`, `Int[..]`, `Rational[..]`, `Decimal[..]` | exact mathematical value, ascending |
| `Float32`, `Float64` | the FR-148 `totalOrder` key of the bit pattern `b`: `not(b)` when the sign bit is one, otherwise `b xor sign_mask`, ascending as an unsigned integer; `-NaN`s precede `-infinity`, then the negative finite values, `-0`, `+0`, the positive finite values, `+infinity` and the `+NaN`s, and each NaN payload has its own place |
| Quantity of one unit | exact value in that unit, ascending |
| `String` | the exact Unicode scalar sequence, ordered lexicographically by scalar value (which is UTF-8 byte order), a proper prefix first; no normalization or case folding, so a composed and a decomposed spelling are two keys |
| `Text[..]` | the FR-141 compared form under the type's profile (the normalized scalar sequence, or the UTF-8 bytes for `binary-utf8`), ordered lexicographically by scalar value or byte |
| enumeration | declaration position for an `ordered enum`; otherwise the case identifier's ASCII bytes, lexicographically, never its declaration position; for an enumeration declared by a `model`/`variant_type` node, the UTF-8 bytes of the case name, lexicographically, which may be any non-empty string (FR-141) |
| `UUID`, `Timestamp` | the canonical payload's ASCII bytes, unsigned bytewise, a proper prefix first (FR-149) |
| `Bytes` | the octet sequence, compared octet by octet as unsigned values, a proper prefix first, so the empty sequence is the least key; this is the order of the canonical lowercase hexadecimal payload's ASCII bytes (FR-149), because two digits encode each octet and `0`-`9` precede `a`-`f` |
| `JsonObject` | the UTF-8 bytes of the value's canonical RFC 8785 (JCS) text, unsigned bytewise, a proper prefix first (FR-149); so `"x"` precedes `3`, `3` precedes `[]`, `[]` precedes `null` and `null` precedes `{}`, and a member-order or spelling variant of one value has the one key |
| `Reference<T>` | the FR-204 identity triple (universe identity, object-type declaration identity, object identity), compared component by component; under `filament.model.complete/v1` the universe and type are structural identities compared componentwise (strings as unsigned UTF-8 bytes, arrays element by element with a proper prefix first), and the object bytes are the exact producer UTF-8 object identity compared unsigned bytewise with a proper prefix first |
| `Option<T>` | `none` before a present value, then the key of the payload |
| record, tuple | for two records of distinct declarations, the ascending byte order of their 32-byte declaration node keys, compared before any slot; otherwise lexicographic over fields in declaration order or positions in order; a slot orders `absent` before `null` before a present value, and present values by key |
| union | the active member's identifier ASCII bytes, lexicographically, never its declaration position; then, for two values of one member, lexicographic over the payload values' keys in position order |
| `Sequence<T>`, `OrderedSet<T>` | lexicographic over element keys; a proper prefix comes first |
| `Set<T>`, `Bag<T>` | lexicographic over the ascending element-key list, with a bag occurrence listed once per multiplicity |
| `Map<K, V>` | lexicographic over the entries in ascending key order, each entry compared by its key's key and then its value's key; a proper prefix comes first |

Records of distinct declarations meet in one collection when a record subtype
value is held at an ancestor-typed element (FR-208): `Set<Money>` can hold a
`Money` and a `TaxedMoney`. The declaration comparison is a total order that is
unrelated to ancestry, which no collection order needs. Two records have equal
keys exactly when they have one declaration and equal fields, which is when they
are FR-149 equal, so a `Money` and a `TaxedMoney` with equal shared fields are
two members of a `Set<Money>`.

A recursive record or union type has a key because every finite value of it
does. A union has a membership relation exactly when every payload type of
every member has one, so a union with a `Float32` or `Float64` payload is an
admitted element type whose key orders its payload floats by the row above, while
its `=` compares that payload by `numericEqual` (FR-143, FR-149). Because declaration position is
never used for a union, reordering its members changes no visiting order.
References from different universes never meet in one collection, because
their FR-149 comparison refuses construction. A universe is a model-level object
universe shared by a whole generalization component, never a population, so
references to a supertype and its subtypes do meet in one collection.

A canonical key is not an ordering operator and is not semantic. The
identifier-byte key of an unordered enumeration and the identity-byte key of a
reference expose no order that the type denies: `<`, `<=`, `>` and `>=` on an
unordered enumeration or a reference remain
`refused { code: ill_typed, cause: operator-ineligible }`, and FR-204 still
declares no semantic order between object identities. A key only fixes
FR-144/FR-145 visiting order, which decides which member stops
a short-circuiting query. Because declaration position is never used for an
unordered enumeration, reordering its cases changes no visiting order.

## Construction and traversal

Collection element expressions are evaluated in source position order under
FR-143's first-stopped-element rule. The evaluator then forms the kind's
occurrences, decides duplicates with the FR-149 relation and, when the type
declares a bound, checks it. A duplicate decision that FR-149 refuses, such as a
`foreign_reference` pair, refuses construction with that outcome. For a bounded
type, a count outside `min..max` returns
`refused { code: cardinality_out_of_bound, cause: below-minimum }` or
`refused { code: cardinality_out_of_bound, cause: above-maximum }` before
materialization, with the collection type, the bound and the formed count. An
unbounded type admits every formed count and makes no `cardinality_out_of_bound`
refusal.

## Indexing

`c[i]`, the complete-V1 `postfix` alternative `'[', expr, ']'`, reads one
element of an ordered collection or one value of a map:

| Operand `c` | Index `i` | Result type | Value |
| --- | --- | --- | --- |
| `Sequence<T>` or `Sequence<T>[a,b]` | `Integer` or `Int[..]` | `T` | the occurrence at zero-based position `i` in occurrence order |
| `OrderedSet<T>` or `OrderedSet<T>[a,b]` | `Integer` or `Int[..]` | `T` | the member at zero-based position `i` in first-occurrence order |
| `Map<K, V>` or `Map<K, V>[a,b]` | checked against the expected type `K` | `V` | the value of the entry whose key is `i` ("Map values" below) |
| a tuple | a `uint` literal | the type of that position | FR-143 "Tuple position read" |

Indexing composes with field projection and with itself, left to right:
`r.xs[0]`, `s[i][j]` and `m[k].f` are admitted when each step is. Complete V1
has no slicing form; `c[a..b]` is `invalid_syntax`.

A `Set<T>` or `Bag<T>` has no semantic order (above), so a position names no
member of it: `c[i]` over a set or bag is
`refused { code: ill_typed, cause: operator-ineligible }` at the indexing
expression. Every other operand type (a scalar, a record, a union, an `Option`,
a `Reference`, a `Population`, a float) is refused the same way. A sequence or
ordered-set index whose type is not `Integer` or `Int[..]`, and a map key that
does not check against `K`, is `refused { code: ill_typed, cause: type-mismatch }`
at the index. A map key is checked against the expected type `K` exactly as a
literal is at any other position with an expected type, so an integer literal
key adopts an `Int[..]` key type and a literal outside it is `type-mismatch`.

The result is the element type, not `Option<T>`. Indexing is a partial
operation in the sense of FR-146, like `value(e)` and division: it carries the
**index obligation** that an element exists, `0 <= i` and `i < size(c)` for a
sequence or ordered set and `contains(c, i)` for a map. When the body is linked,
an index obligation that FR-146 does not prove is
`refused { code: undefined_expression, cause: unproved-presence }` at the index
`i`, the same refusal the FR-415 clock-place selection `self.ts[i].x` makes; an
index that is provably outside every possible size, such as `s[5]` over a
`Sequence<T>[0,3]`, is unproved in the same way. Indexing never returns a default,
never wraps and never clamps. Only direct kernel evaluation, which runs no
linking proof, meets an index with no element: a sequence or ordered-set index
below 0 or at or past `size(c)`, or a map key with no entry. There the index
application SHALL be `undefined` with the undefined reason `no-element`
([native diagnostics](../../../proposals/filament-v1/definitions/native-diagnostics.md)
"Undefined reasons"), located at the `filament.op.collection.index`
application after both operands complete, with no value. The reason is one for all three cases, because each is
the same unmet obligation, an element that does not exist; the located
application and its operands already say which collection and which index. A
proved read never meets it. The element type was chosen over `Option<T>`
because the obligation keeps a proved read free of `present`/`value`
ceremony, and because the clock-place selection of FR-415 already reads an
element place by this form and could not read it through an option.

Evaluation completes `c` and then `i`, left before right, and the first stopped
operand propagates with the other not evaluated (FR-143). Selection checks
the resulting value against the applicable value-occurrence limit. A map
entry is located by its key's canonical key.

The checked package records a sequence, ordered-set or map index as one
`filament.op.collection.index` application with arguments `[ref(c), ref(i)]`
and `result_type` the element type's node (`V`'s node for a map), located at the
indexing expression. A tuple position read is the FR-143
`filament.op.tuple.project` application instead, never a collection index.

## Map values

`Map<K, V>[a,b]`, and the unbounded `Map<K, V>`, are complete-V1 source type
forms (the grammar's `type-ref`). Each is the same type that FR-154 "Map types"
reads from a domain-package map type and that FR-322 keys as a
`composite_type`/`map` node: a finite function from keys of type `K` to values
of type `V` that holds at least `a` and at most `b` entries, one for each key it
holds. `K` SHALL be a scalar key type (the `Map` key rule under "Element
admission and canonical keys" above), otherwise
`refused { code: ill_typed, cause: operator-ineligible }` at `K`; `V` may be any
complete-V1 value type. The bound is part of the type exactly as a collection
bound is ("Bound and type identity"): two map types are the same type exactly
when their key types, value types and bounds (or bound absence) are the same. A
supplied map value is read from the FR-181 `map` form, and a present bound is
checked at admission as a collection bound is.

A source map type is admitted wherever a type is written: a record field, a
tuple position, a union payload, a parameter, a result, a `let` annotation, a
collection element and a `convert` target of the same map type. A map value
reaches an expression through a model field, a parameter or runtime input, a
`let` binding, or a field, position or payload that holds one. A map literal
has the source form `map[k1 -> v1, ..., kn -> vn]` and requires an expected
`Map<K, V>` type. Each key and value is checked against `K` and `V`
respectively; duplicate keys refuse `duplicate-member` at the repeated key.
The resulting map preserves the declared key/value types and contains each
written pair. An empty literal is `map[]` and also requires an expected map
type. A map is read by indexing (`m[k]`, above), by `size(m)`, its
entry count typed as `size` of a collection with the same bound is (FR-145),
and by `contains(m, k)`, true exactly when `m` holds an entry whose key is `k`
(the key `k` checked against `K`; values are not searched). `contains(m, k)`
yields the FR-146 membership fact that proves the index obligation of `m[k]`.

`=` and `!=` over two maps of one map type use the FR-149 `Map` row. A map
admits the collection membership relation exactly when `V` does, so a
`Set<Map<K, V>>` is admitted for such a `V` and keyed by the `Map<K, V>` row of
the canonical-key table; a `V` that is or contains an event type gives a map no
equality (`ill_typed`/`operator-ineligible`), and a clock-bearing `V` makes `=`
refuse `invalid_timed_model`/`clock-read-outside-constraint` exactly as a
collection of clock-bearing elements does.

## Supplied collection values

A snapshot or runtime input may supply a field, member or parameter value of
type `Sequence<T>`, `Set<T>`, `Bag<T>` or `OrderedSet<T>`. Its wire form is
the FR-181 typed canonical form of that kind, `{"type": <tag>, "elements": [...]}`
with `<tag>` one of `sequence`, `set`, `bag` and `ordered-set`. Each entry of
`elements` is itself the FR-181 typed canonical form of the element type `T`,
nested, with no second grammar. A bag is written as repeated elements, one array
entry per occurrence, and never as element-count pairs.

Reading a typed canonical form against a declared type, for the collection
object and for every element, refuses with these causes:

| Condition | Refusal |
| --- | --- |
| the value is not a JSON object | `invalid_runtime_input`/`wrong-value-kind` |
| the value is an object with no `type` member | `invalid_runtime_input`/`missing-member` |
| `type` is not the FR-181 tag of the declared type | `invalid_runtime_input`/`wrong-value-kind` |
| a member FR-181 requires for that tag is absent (for a collection, `elements`) | `invalid_runtime_input`/`missing-member` |
| a member FR-181 does not define for that tag is present | `invalid_runtime_input`/`unknown-member` |
| a member has the wrong JSON kind (for a collection, `elements` not an array) | `invalid_runtime_input`/`wrong-value-kind` |
| a member is outside its FR-181 grammar or the declared type's domain, such as a non-decimal integer string | `invalid_runtime_input`/`invalid-value` |

Every element type that has a canonical key has an FR-181 form, and a supplied
collection of it is read by that form: `String` by `string`, `Rational[..]` by
`rational`, `Float32` and `Float64` by `float32` and `float64`, `Quantity<u>` by
`rational` (or `decimal`) with its `unit`, `UUID` by `uuid`, `Timestamp` by
`timestamp`, `Bytes` by `bytes` and `JsonObject` by `json_object`. A payload outside its form, such as a zero rational denominator, a
`bits` string of the wrong length or with an uppercase digit, a `uuid` or
`timestamp` out of its domain, a `bytes` `value` with an odd digit count, an uppercase
digit or a non-hexadecimal character, or a `json_object` `value` that is not the
canonical JCS text of one JSON value (FR-322 "Scalar literal values"), is `invalid_runtime_input`/`invalid-value`. A
`Quantity<u>` element whose `unit` names another unit is
`invalid_runtime_input`/`wrong-value-kind`, one with no `unit` is `missing-member`,
and a `unit` member on an element of any other type is `unknown-member`. A
population is not a value (FR-181) and has no FR-181 form, so a supplied
collection whose element type is, or contains at any depth, a population is
`refused { code: unknown_required_feature, cause: unsupported-feature }` naming
the element type as the feature and the supplied collection as the scope, before
any element is read.

Admission is a validation of data, not a construction expression, and it runs
before any evaluation in this order:

1. The collection object is read as above. The `elements` length is then
   checked against the declared inclusive bound, as an occurrence count for a
   sequence or bag and as a member count for a set or ordered set, before any
   element is read. A length outside `min..max` is
   `refused { code: cardinality_out_of_bound, cause: below-minimum | above-maximum }`
   with the collection type, the bound, the supplied count and the input path
   of the collection. A type with no declared bound makes no such refusal.
2. Every element is read, in array order, as the FR-181 typed canonical form of
   `T` by the table above; the first refusal stops admission and no partial
   collection exists. All elements are read before any duplicate is decided.
3. For a set or ordered set, each element after the first is compared with the
   earlier elements by the collection membership relation (FR-149 `=`, with a
   float compared by `bitIdentical`), never by encoded bytes, and an element equal
   to an earlier one is
   `refused { code: invalid_runtime_input, cause: duplicate-member }` at the
   input path of the later element, adding the input path of the earlier equal
   element. A supplied set or ordered set is never silently deduplicated;
   deduplication belongs only to the construction expressions above. A
   comparison FR-149 refuses, such as a `foreign_reference` pair, refuses with
   that outcome. A bag and a sequence admit equal elements; a bag groups
   FR-149-equal elements into one member whose multiplicity is their number.

Input paths are relative to the supplied collection value. A reader accepts an
element in any FR-181 encoding of its value, including a non-canonical one
below, and normalizes it.

A reader accepts a `rational` element in any spelling with a nonzero
denominator and reads its FR-205 normalized value, so `2/4` and `1/2` are one
member; it reads a `float32` or `float64` element by its `bits`, so two elements
are one member exactly when their `bits` are equal, and it never merges `+0`
with `-0` or two NaN payloads. A string element is its exact scalar sequence.

Element order is not part of the value of a set or bag: two supplied sets, or
two supplied bags, whose elements differ only in array order are one value. The
array order of an ordered set is its first-occurrence order and the array order
of a sequence is its order; both are retained.

A producer writes each element of a set or bag in the element's canonical
encoding, so that FR-149-equal values encode identically, and only then orders
the elements ascending by encoded bytes (FR-181). The canonical set or bag wire
is therefore unique for a value, and the occurrences of one bag member are
byte-identical and adjacent. FR-181 "Canonical element encoding" defines the
canonical encoding of each kind.

## Collection value bounds

Collection operands and results SHALL satisfy the `value_occurrences` limit.
Before growing a collection, an implementation SHALL derive a checked bound
for source occurrences and its builder storage. Sets, bags and ordered sets
form occurrences in source order; equality and canonical ordering retain the
rules above and do not expose implementation-specific counter schedules. If a
limit or storage bound fails, no partial collection is exposed. Equality tests
measure the `=` expression over completed operands; building those operands is
governed by this requirement.

Where an operation must visit the members of a `Set` or `Bag` one at a time,
it visits them in ascending canonical-key order, and a bag's equal-key
occurrences are consecutive. This order is not semantic. It fixes which
element stops a short-circuiting query, so the
outcome never depends on insertion or hash order.

Complete V1 defines no collection ordering (`<`, `<=`, `>`, `>=`) and no
union, intersection, difference, sort, minimum or maximum operator. Such a
comparison is `refused { code: ill_typed, cause: operator-ineligible }`. A call
to such a name resolves only to a checked user or library pure function under
FR-146 and FR-307; otherwise it is
`refused { code: missing_declaration, cause: missing-name }`.

## Unavailable occurrences

A sequence value read from an observation can hold an *unavailable
occurrence*: an occurrence whose position in the sequence is observed and
whose value is not. It arises only where an observation supplies the
sequence with one element missing; evaluation never produces one, because a
form that meets one returns incomplete (FR-145 "Unavailable occurrences")
instead of building a result that holds it. An unavailable occurrence is
distinct from an absent optional value, from a nullable value and from an
empty sequence: it holds a position, so it counts toward the sequence's
occurrence count and its bound, and it has no value, so it is never equal or
unequal to anything. A sequence whose length is not observed is not a
sequence holding unavailable occurrences; the whole sequence is unavailable
(FR-008).

On the supplied FR-181 `sequence` form, an unavailable occurrence is the
entry `{"type": "unavailable"}` in `elements`, at the occurrence's position,
with no other member. An `unavailable` entry with another member is
`invalid_runtime_input`/`unknown-member`.

Only a sequence holds unavailable occurrences. A set, bag or ordered set
decides uniqueness, multiplicity and its visiting order from the value of
every member, so a member whose value is not observed leaves the collection's
membership unknown: the observation supplies such a collection as unavailable
as a whole, and an `unavailable` entry in the `elements` of a supplied set,
bag or ordered set is `invalid_runtime_input`/`invalid-value` at that entry.

`=` between two sequences either of which holds an unavailable occurrence
compares occurrence counts first: unequal counts are a completed `false`,
because the comparison never reads an element value. Equal counts compare
the elements in occurrence order, a completed `false` at the first pair of
available, unequal elements before any unavailable occurrence, and otherwise
incomplete at the first unavailable occurrence met, with the cause of FR-145
"Unavailable occurrences".

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-144-AC-1 | Permuting a set or bag does not change equality, while permuting a sequence or ordered set can. | Test (TC-189) |
| FR-144-AC-2 | Duplicate insertion is preserved by sequence/bag and eliminated by set/ordered set according to their defined order rule. | Test (TC-189) |
| FR-144-AC-3 | Missing or exceeded cardinality bounds refuse with `cardinality_out_of_bound` and its bound cause, without partial materialization. | Test (TC-189) |
| FR-144-AC-4 | Set/bag insertion order never affects equality or canonical order, and canonical order is the typed total key order. | Test (TC-189) |
| FR-144-AC-5 | Bound counting follows occurrence versus unique-member semantics for each collection kind. | Test (TC-189) |
| FR-144-AC-6 | Every `=`-admitting type, `Reference` included, has exactly the tabled total canonical key, and a set, bag or ordered-set element type holding a float is admitted, keyed by the FR-148 `totalOrder` key, while an event-type element is `ill_typed`. | Test (TC-189) |
| FR-144-AC-7 | Set and bag visiting uses ascending canonical-key order independent of insertion order, and a key never admits an ordering comparison. | Test (TC-189) |
| FR-144-AC-8 | Collection construction preserves source-order evaluation, canonical membership rules and declared cardinality bounds; a value, workspace or storage stop exposes no partial collection. | Test (TC-189) |
| FR-144-AC-9 | The cardinality bound, or its absence, is part of collection type identity, so equality between a present bound and an absent bound, or between two different present bounds, is `ill_typed`; an unordered enumeration key uses identifier bytes and never declaration position. | Test (TC-189) |
| FR-144-AC-10 | A collection literal takes exactly its unique expected type, and a literal without one is `ill_typed` with cause `ambiguous-literal`. | Test (TC-189) |
| FR-144-AC-11 | Reference keys order by universe, most-specific type and object bytes exactly as the published model reference-key vectors state. | Test (TC-198) |
| FR-144-AC-12 | A collection type with no declared bound admits every occurrence count at construction and traversal and never returns `cardinality_out_of_bound`. | Test (TC-246) |
| FR-144-AC-13 | A collection type with an absent bound and one with a present bound, same kind and same element type, are different types; equality between them is `refused { code: ill_typed, cause: type-mismatch }`, and moving a value between them requires an explicit FR-145 `convert` whose present-bound direction is checked at run time. | Test (TC-246) |
| FR-144-AC-14 | For `union Shape { Rect(Integer, Integer), Circle(Integer), Empty }`, `set[Shape::Rect(2, 3), Shape::Empty, Shape::Circle(5), Shape::Circle(1), Shape::Rect(2, 3)]` holds four members visited in the order `Circle(1)`, `Circle(5)`, `Empty`, `Rect(2, 3)`, the same order after the members are declared in another order; a `Bag<Shape>` of the same elements holds `Rect(2, 3)` with multiplicity two; and a `Set<U>` whose union `U` has a `Float64` payload is admitted, while `u1 = u2` over two values of `U` is `ill_typed` with cause `operator-ineligible`. | Test (TC-397) |
| FR-144-AC-15 | A `Set<Money>`, `Bag<Money>` or `OrderedSet<Money>` holding a `Money` and a `TaxedMoney` of equal shared fields holds two distinct members. A `Set<Money>` or `Bag<Money>` visits them in ascending byte order of their declaration node keys in either source order, and construction does not refuse for want of a canonical key. Two `TaxedMoney` values with equal fields are one member, and two that differ in `tax_minor` are two. | Test (TC-189) |
| FR-144-AC-16 | A supplied `Set`, `Bag` or `OrderedSet` value is read from its FR-181 tagged `elements` form (`set`, `bag` or `ordered-set`) whose entries are FR-181 typed forms of the element type, a bag as repeated elements; an absent `type` or `elements` member is `invalid_runtime_input`/`missing-member`, an extra member is `unknown-member`, a tag of another kind or a non-array `elements` is `wrong-value-kind`, and a member outside its grammar is `invalid-value`. | Test (TC-189) |
| FR-144-AC-17 | A supplied set or ordered set holding an element FR-149-equal to an earlier element is `invalid_runtime_input`/`duplicate-member` at the later element's input path, naming the earlier element's path, and is never deduplicated; a supplied bag or sequence holding equal elements is admitted. | Test (TC-189) |
| FR-144-AC-18 | A supplied collection whose `elements` length is below the minimum or above the maximum of its declared bound is `cardinality_out_of_bound` with `below-minimum` or `above-maximum`, naming the type, bound, supplied count and input path, before any element is validated; a bag counts occurrences and a set or ordered set counts supplied entries. | Test (TC-189) |
| FR-144-AC-19 | Two supplied sets, or two supplied bags, whose elements differ only in array order are equal; two supplied ordered sets or sequences that differ in array order are unequal. | Test (TC-189) |
| FR-144-AC-20 | A supplied collection's elements are all read before any duplicate is decided: a `Set<Integer>[0,3]` supplied with elements `1`, `1` and an invalid integer is `invalid-value` at the invalid element's path, not `duplicate-member`. | Test (TC-189) |
| FR-144-AC-21 | A producer writes each set or bag element in its canonical encoding before ordering by encoded bytes, and a reader accepts non-canonical encodings, normalizes them and decides duplicates by FR-149 equality: a `Bag<Decimal>` supplied `1.0` and `1.00` is one member of multiplicity 2 written as two identical canonical elements, and a `Set<Decimal>` supplied `1.0` and `1.00` is `duplicate-member`. | Test (TC-189) |
| FR-144-AC-22 | A supplied `Set<UUID>` of `{"type":"uuid","value":"00112233-4455-6677-8899-aabbccddeeff"}` and `Set<Timestamp>` of `{"type":"timestamp","nanoseconds":"0"}` and `{"type":"timestamp","nanoseconds":"1"}` are admitted; an element `{"type":"uuid","value":"00112233-4455-6677-8899-AABBCCDDEEFF"}`, `{"type":"timestamp","nanoseconds":"01"}` or `{"type":"timestamp","nanoseconds":"170141183460469231731687303715884105728"}` (2^127, outside the signed 128-bit domain) is `invalid_runtime_input`/`invalid-value`, while `{"type":"timestamp","nanoseconds":"170141183460469231731687303715884105727"}` is admitted. | Test (TC-189) |
| FR-144-AC-23 | A supplied `Set<String>` of `{"type":"string","value":"a"}` and `{"type":"string","value":""}` is admitted with the empty string ordered first; of `é` (U+00E9) and U+0065 U+0301 it holds two members; of `a` twice it is `duplicate-member` at the later element; a `Bag<String>` of `a` twice holds `a` with multiplicity 2; an element `{"type":"text","value":"a"}` is `wrong-value-kind` and `{"type":"string","value":1}` is `wrong-value-kind`; and a `String` collection built by `set[...]` is unchanged. | Test (TC-189) |
| FR-144-AC-24 | A supplied `Set<Rational>` of `2/4` and `1/2` (`{"type":"rational","numerator":"2","denominator":"4"}` and `{"type":"rational","numerator":"1","denominator":"2"}`) is `duplicate-member` at the later element and a `Bag<Rational>` of the same two holds `1/2` with multiplicity 2; a rational with denominator `0` is `invalid-value`; a supplied `Set<Quantity<Units::metre>>` of `{"type":"rational","numerator":"1","denominator":"2","unit":"Units::metre"}` and the `decimal` form with coefficient `5`, scale `0` and the same unit is admitted as two members, an element with `"unit":"Units::second"` is `wrong-value-kind`, an element with no `unit` is `missing-member`, and the key order of `1/3`, `1/2` and `-1` in a `Set<Rational>` is `-1`, `1/3`, `1/2`. | Test (TC-189) |
| FR-144-AC-25 | A supplied `Set<Float64>` of the `bits` `0000000000000000` and `8000000000000000` holds two members; of `7ff8000000000001` twice it is `duplicate-member` at the later element; of `7ff8000000000001` and `7ff8000000000002` it holds two members; a `Bag<Float32>` of `3f800000` twice holds one member of multiplicity 2; a `Set<Float64>` of the `bits` `fff0000000000000`, `bff0000000000000`, `8000000000000000`, `0000000000000000`, `3ff0000000000000` and `7ff0000000000000` is visited in that order, which is the `totalOrder` key order and not the order of the encoded bytes; a `bits` string with an uppercase digit or of 15 digits is `invalid-value`; and a `float32` element in a `Set<Float64>` is `wrong-value-kind`. | Test (TC-189) |
| FR-144-AC-26 | `Set<Timer>` over `record Timer { x: Clock; n: Int }` is admitted and holds one element for each distinct `n`; `Set<Clock>` holds at most one element; `Bag<Clock>` holds one element for each occurrence; `OrderedSet<Timer>` keeps the first occurrence of each `n`; the canonical key of a `Timer` element is the key of its `n`; a `Set` of an event type still refuses `ill_typed`/`operator-ineligible`; `=` between two `Set<Timer>` values refuses `invalid_timed_model`/`clock-read-outside-constraint`; `Map<Timer, Int>` refuses `ill_typed`/`operator-ineligible`, as do `Map<Cfg, Int>` over `record Cfg { a: Boolean }` and `Map<Option<Text>, Int>`. | Test (TC-367) |
| FR-144-AC-27 | A `Set<Bytes>` or `Bag<Bytes>` holding `2000`, `00`, `10` and `0000` (hexadecimal payloads) visits `00`, `0000`, `10`, `2000`, with `00` before `0000` as a proper prefix and the empty sequence, when held, before all of them; a `Set<JsonObject>` holding `{}`, `null`, `[]`, `3` and `"x"` visits `"x"`, `3`, `[]`, `null`, `{}`; one holding `"z"` and `"é"` visits `"z"` first, because the UTF-8 bytes of `é` begin `c3`; and `{"b":1,"a":2}` and `{"a":2,"b":1}` are one member whose key is the text `{"a":2,"b":1}`. A `Bytes` and a `JsonObject` never meet in one collection. | Test (TC-189) |
| FR-144-AC-28 | A supplied `Set<Bytes>` of `{"type":"bytes","value":"00ff"}` and `{"type":"bytes","value":""}` is admitted with the empty sequence first, and of `00ff` twice is `invalid_runtime_input`/`duplicate-member` at the later element; a `Bag<Bytes>` of `00ff` twice holds `00ff` with multiplicity 2; `{"type":"bytes","value":"0"}`, `"00FF"`, `"0g"` and `"0x00"` are `invalid-value`, and `{"type":"string","value":"00ff"}` is `wrong-value-kind`. A supplied `Set<JsonObject>` of `{"type":"json_object","value":"{\"a\":1,\"b\":[true,null]}"}` and `{"type":"json_object","value":"[]"}` is admitted, of `{"b":1,"a":2}` (not canonical JCS text) is `invalid-value`, and of the same canonical text twice is `duplicate-member`. | Test (TC-189) |
| FR-144-AC-29 | A supplied `Sequence<Int[0, 9]>[0, 3]` with `elements` `[{"type":"integer","value":"1"}, {"type":"unavailable"}]` is admitted as a two-occurrence sequence whose second occurrence is unavailable, `size` 2; with three available elements and one `unavailable` entry it is `cardinality_out_of_bound`/`above-maximum`; `{"type":"unavailable","value":"1"}` is `invalid_runtime_input`/`unknown-member`; and an `unavailable` entry in a supplied `Set<Int[0, 9]>`, `Bag<Int[0, 9]>` or `OrderedSet<Int[0, 9]>` is `invalid_runtime_input`/`invalid-value` at that entry. | Test (TC-1482) |
| FR-144-AC-30 | With `u` the unavailable occurrence, `[1, u] = [1, 2, 3]` is a completed `false` (unequal counts), `[2, u] = [1, 5]` is a completed `false` (first pair unequal), and `[1, u] = [1, 2]` and `[u, 2] = [1, 3]` are each incomplete at the unavailable occurrence, never `true` or `false`. | Test (TC-1482) |
| FR-144-AC-31 | Over `s: Sequence<Integer>[0, 3]` holding `7, 8, 7` and `o: OrderedSet<Integer>[0, 3]` holding `7, 8`, `s[0]` under the guard `size(s) >= 1` is `7` typed `Integer`, `s[i]` under `0 <= i and i < size(s)` with `i = 2` is `7`, and `o[1]` under `size(o) >= 2` is `8`; `r.xs[0]` over a record field `xs: Sequence<Integer>[1, 2]` is admitted with no guard (declared minimum 1); each is recorded as one `filament.op.collection.index` application with arguments `[ref(c), ref(i)]` and the element type's node as `result_type`. | Test (TC-1320) |
| FR-144-AC-32 | With no fact, `s[0]`, `s[i]` and `s[5]` over `s: Sequence<Integer>[0, 3]` are each `refused { code: undefined_expression, cause: unproved-presence }` at the index; `t[0]` over `t: Set<Integer>[0, 3]` or `Bag<Integer>[0, 3]`, and `n[0]` over `n: Integer` or a record, are `ill_typed`/`operator-ineligible` at the indexing expression; `s[true]` is `ill_typed`/`type-mismatch` at `true`; `s[0..1]` is `invalid_syntax`; and no evaluation returns `Option<T>`, a default or a wrapped index. | Test (TC-1320) |
| FR-144-AC-33 | A parameter `m: Map<Text[0, 8; nfc], Int[0, 9]>[0, 4]` and a record field of type `Map<Int[0, 3], Boolean>` are admitted; `m[k]` under `contains(m, k)` is typed `Int[0, 9]` and is the value at `k`, `m[k]` without that fact is `undefined_expression`/`unproved-presence` at `k`, `size(m)` is the entry count and `contains(m, k)` tests keys only; `Map<Cfg, Integer>` over `record Cfg { a: Boolean; }`, `Map<Option<Integer>, Integer>` and `Map<M::Ratio, Integer>`, where `M` selects a domain package whose value type `Ratio` has `scalar` `rational` and no `constraints` (FR-154-AC-42's unbounded `Rational`, the native key that has no row in the canonical-key table), are `ill_typed`/`operator-ineligible` at the key type, while `Map<Rational[0, 1; 1, 12], Integer>` is admitted with the bounded `Rational[..]` row's key; `Map<Integer, Integer>[0, 2]` and `Map<Integer, Integer>` are different types; a `Set<Map<Integer, Boolean>>` orders its members by the `Map<K, V>` canonical-key row. | Test (TC-1321) |
| FR-144-AC-34 | Under direct kernel evaluation with no linking proof, `s[-1]`, `s[3]`, `o[2]` and `m[0]` are `undefined` with reason `no-element` after both operands complete and expose no value; none is refused, a default, wrapped or clamped, and valid indices return the element at that position. | Test (TC-1927) |
| FR-144-AC-35 | In an expected `Map<Integer, Integer>` context, `map[1 -> 2, 3 -> 4]` checks as a map containing both pairs, `map[]` checks as the empty map, and `map[1 -> 2, 1 -> 3]` refuses `duplicate-member` at the second occurrence of key `1`; each key and value is checked against the expected key and value types. | Test (TC-189) |
| FR-144-AC-36 | With a visible binding `set: Sequence<Set<Integer>>[1,1]`, `set[0]` in a context expecting `Set<Integer>` refuses `ill_typed`/`ambiguous-literal` because both the index and set-literal interpretations type-check; the sequence's minimum bound proves the index obligation. | Test (TC-1320) |
| FR-144-AC-37 | With a visible binding `bag: Sequence<Bag<Integer>>[1,1]`, `bag[0]` in a context expecting `Bag<Integer>` refuses `ill_typed`/`ambiguous-literal` because both the index and bag-literal interpretations type-check; the sequence's minimum bound proves the index obligation. | Test (TC-1320) |
| FR-144-AC-38 | With a visible binding `orderedSet: Sequence<OrderedSet<Integer>>[1,1]`, `orderedSet[0]` in a context expecting `OrderedSet<Integer>` refuses `ill_typed`/`ambiguous-literal` because both the index and ordered-set-literal interpretations type-check; the sequence's minimum bound proves the index obligation. | Test (TC-1320) |
| FR-144-AC-39 | The literals `set[1]`, `bag[1]` and `orderedSet[1]` with no same-spelled visible value binding are admitted against expected `Set<Integer>`, `Bag<Integer>` and `OrderedSet<Integer>` types respectively. | Test (TC-189) |
| FR-144-AC-40 | With the visible binding `set: Sequence<Integer>[1,1]` and expected type `Integer`, `set[0]` resolves as the index because the literal interpretation is not well-typed in that position; the sequence's minimum bound proves the index obligation. | Test (TC-1320) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
