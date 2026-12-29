---
id: FR-190
title: "Generate and shrink model-based tests"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-009
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-364
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-485
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-520
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-322
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-181
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-461
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-272
    type: depends_on
---

# FR-190: Generate and shrink model-based tests

## Description

When model-based testing is selected, the generator SHALL derive valid inputs
and shrink candidates from the exact model domains while using native execution
as the semantic oracle.

## Inputs

Checked package, model domains, preconditions, generator/shrinker profile, seed,
case limits and native runtime selection.

## Outputs

Case results, operation coverage, minimal retained counterexample and complete generation/replay
provenance.

## Behavior

Generation covers declared boundaries and relationships, including empty,
minimum, maximum and just-outside refusal inputs. Shrinking preserves domain
validity and the failing verdict. A rejected precondition is not a passing case.
Every retained counterexample serializes for native replay.

## Generation and shrinking contract

Generators are derived from checked domains ("Value domains") and
relationship constraints, not from implementation types. Partition
construction includes empty, singleton, each inclusive endpoint, adjacent
just-outside inputs and cross-field boundary combinations ("Partitions").
Seeded generation is rejection-free after domain construction: it draws only
domain members and applies only enabled invocations. Partition cases
deliberately include refusal and boundary values, and each one is a counted
case ("Case accounting"). An unsatisfiable domain is a model refusal. Shrinking follows a
pinned well-founded ordering over typed values and accepts a candidate only when
it remains in-domain and native replay preserves the same failing clause and
disposition.

## What is generated, and from which model

Model-based testing is a method the language runs over a checked package. It
SHALL be requested by a `verify` plan step whose method is `model_based_test`
([FR-192](FR-192-execute-linked-verification-plans.md) "Source form"), or by a
direct request carrying the same members. The request selects one eligible
clause or operation frame by its identity, the generator profile, a seed,
`max_cases`, for a clause over a state model `max_trace_length`, and, when a
supported class S generation root or operation result must be sized ("Value
domains"), `max_value_bits`. The request reader checks the member's JSON kind
and the 1-to-64 range before testing whether a root is supported. A plan
step's `bound` is its `max_cases`, so a plan step whose method is
`model_based_test` and that has no `bound` settles `unsupported` with
`unsupported_projection`/`unbounded-extent` and runs no case (FR-192): the
method is never negotiated, and no engine supplies an unbounded extent.

### Clause selection

In a direct request, `model_based_test.clause` SHALL be either a non-empty
string naming one eligible clause declared by the checked package, or the
exact FR-322 `NodeId` object of an eligible clause or operation frame in the
checked package or one of its selected dependencies. A string is resolved
only in the checked package. The `NodeId` form names a dependency declaration
by its owning `package`, and names an operation frame by the identity of its
FR-322 `state` node with `semantic_form` `frame`; it does not name the
operation's body text. The top-level checked package remains the package over
which cases are generated, even when `clause.package` names a dependency. A
node outside the checked package's selected dependency closure, an unknown
node identity, or a node that is not an eligible clause or frame SHALL refuse
the request as `invalid_runtime_input`/`invalid-value`, naming `clause`.

- For a value clause or a pure Boolean predicate, a *case* SHALL be one typed
  assignment of the clause's parameters drawn from their checked domains.
- For a state clause, an operation contract, or a temporal clause over a state
  model, a case SHALL be one *test trace*: an initial state drawn from the
  subject's initial-state domain and a sequence of at most `max_trace_length`
  operation invocations of the model, each with arguments drawn from its
  parameter domains and each enabled (its precondition holds) at the state it
  is applied to. The trace's states are computed by the native reference
  runtime, never by the generator.
- The oracle SHALL be native evaluation of the named clause over the case: a
  value clause at its assignment; a state clause or operation contract at
  every state and step of the trace; a temporal clause over the finite trace
  under the clause's selected profile. A case passes, fails with the failing
  clause and disposition, or is discarded because a precondition or domain
  rule rejected it; a discarded case is counted and is never a pass. "Case
  accounting" states the check points, premises and discard reasons.
- Every generation root and operation result SHALL be classified as "Value
  domains" states. Only a supported class S root or operation result with a
  size-bounded construction takes `max_value_bits`; an unsizeable class S
  root instead refuses during preparation before a valid bound's presence
  or use is checked. The generator SHALL NOT narrow a declared finite domain,
  and SHALL NOT invent a bound the request did not state.

## Value domains

A *generation root* is a value-clause parameter (path `[p]`, its position
in declaration order, under the clause), an operation parameter
(path `[1, o, p]`), a state field (`[0, f]`) or a population, after the
composite decomposition of FSL's model transition system; the paths other
than `[p]` are under the model. An operation
result (`[2, o]`) is computed by the native runtime, never generated: it has
no partitions and no draws, but its candidate domain is chosen by the same
classes. Only a supported class S result with a size-bounded construction
requires `max_value_bits`; an unsizeable class S result produces the typed
preparation refusal below. Each generation root and each operation result
(together, the *bounded roots*) falls into exactly one class, the first row
below that matches it:

| Class | Types | Domain used | `max_value_bits` |
| --- | --- | --- | --- |
| E, enumerated finite | every type the model transition system enumerates as a finite domain (FSL FR-120 "Applications and transition identities"): `Boolean`, `Int[lo, hi]`, enums, `Reference<T>`, `Option` of these, records, tuples, unions, collections and maps with a declared maximum whose components are of class E, and the clock-bearing values whose clock slots add no factor, such as a record with a `Clock` member, a `Sequence<Clock>[0, n]`, and a `Set<Clock>` or `OrderedSet<Clock>` with or without a declared maximum (FR-230 caps it at one element) | the declared domain, in the model transition system's enumeration order | not applied |
| C, clock-bearing with no finite enumeration | every other clock-bearing type, such as a map whose keys or values hold a clock (`Map<Boolean, Clock>[0, 1]`) or a `Reference<Clock>` collection | none: the model transition system's requires-bound refusal stands, naming the root, because a clock slot has no integer measure and FR-230 owns clock values | not applied |
| D, declared finite | `Rational[..]`, `Decimal[..]`, `Text[..]`, `Float32`, `Float64`, `Uuid`, `Timestamp`, a carried `Quantity<U,C>` whose bounded carrier `C` is finite, and `Quantity<U>[min, max]` whose carrier is finite or whose endpoints are equal | the declared domain, indexed in its canonical value order (FR-804) and never materialized | not applied: a declared bound is never narrowed |
| S, no finite bound | `Integer`; `Quantity<U>[min, max]` or `Quantity<U,C>` with distinct endpoints over an unbounded exact-rational carrier; `String`; `Bytes`; `JsonObject`; a collection or map with no declared maximum that is not of class E or C; a recursive value type | for `Integer` and other supported, sizeable class S types, the size-bounded domain `S_b` below, `b` the request's `max_value_bits`; a distinct-endpoint quantity over an unbounded exact rational carrier is typed `unsupported`, as specified below | required only for supported class S roots for which a size-bounded construction exists |
| P, population with no maximum | `Population(None)` | the universe the `initial` snapshot admits; identities are never invented | not applied |

Every class S root needed by generation, including an operation result whose
candidate domain the tester must size, is first checked for a supported size
construction. If any such root cannot be sized, preparation refuses
`unsupported_construct`/`expression-form`, with the root's FR-322 `NodeId`
and root path, before any case and before checking whether `max_value_bits` is
missing or unused. This is a typed preparation refusal, not an FR-331 result
record: no cases, tester provenance or `size_bounded` list is written. The
same refusal takes precedence for every unsizeable class S root, including a
distinct-endpoint quantity over an unbounded exact rational carrier and
`String` when its length measure cannot be sized.

After request-shape validation and this sizeability check, `max_value_bits`
is required if any supported class S root with a size-bounded construction
must be sized; absence refuses `invalid_runtime_input`/`missing-member`,
naming the member `max_value_bits` and the first such root, before execution.
A valid supplied bound is `unknown-member` only when no supported
root uses it and no unsizeable class S root has already caused a preparation
refusal. Thus an unsupported quantity-only request has the same typed refusal
with a valid bound or without one, and the bound is not used for that root.
A supported `Integer` still requires the bound when it is the root being
generated. Equal endpoints form a singleton and remain class D. A bounded
quantity over a finite carrier remains class D. A value supplied by the
request or by an admitted initial snapshot is not a generated root and does
not require `max_value_bits` for that quantity. A class P root with no
universe keeps the model transition system's
requires-bound refusal, naming the root. A class D root whose domain is too
large for per-state candidate enumeration stops the expansion on
`max_candidates`, an FR-461 limit stop: the run settles `incomplete` naming
that limit and the generator never shrinks the domain to fit.

**Size measure.** The bit measure is value accounting's `bits(x)`, the
magnitude bit length of a mathematical integer with `bits(0) = 1`. A value of
a class S type lies in `S_b` when every unbounded integer measure of the value
has `bits ≤ b`:

| Type | Unbounded measures | `measures` in the record |
| --- | --- | --- |
| `Integer` | the value `n`, so `S_b` is `[-(2^b - 1), 2^b - 1]` | `["value"]` |
| unbounded exact rational carrier | the reduced numerator and the positive denominator | `["numerator", "denominator"]` |
| unbounded decimal carrier | the coefficient `c` and the scale `k` of its canonical `(c, k)` form | `["coefficient", "scale"]` |
| `String` | the length in Unicode scalars | `["length"]` |
| `Bytes` | the length in bytes | `["length"]` |
| `JsonObject` | the length in bytes of its RFC 8785 form, which bounds every value inside | `["length"]` |
| collection or map with no declared maximum | the element or entry count, and the measures of each element, key and value of class S | `["count"]` |
| recursive value type | the occurrence count `occ(v)` of value accounting, and the measures of each class S component | `["occurrences"]` |

The last column is the root's `measures` in the provenance's `size_bounded`
entry ("Case accounting"). It names the root type's own measures. The
measures of a class S component are bounded by the same `b` and are not
listed.

- `b` SHALL be an integer from 1 to 64. A `max_value_bits` of another JSON
  kind refuses `wrong-value-kind`; a numeric value outside this range refuses
  `invalid-value`; both request-shape refusals precede root sizeability. After
  this validation, each supported class S root needs the bound. A request
  without a supported class S consumer refuses `unknown-member` for a valid
  supplied bound only after confirming that no unsizeable root will instead
  produce the preparation refusal above.
- When `S_b` is empty for a root, such as a `JsonObject` with `b` too small
  for its shortest RFC 8785 form, the request refuses
  `invalid_runtime_input`/`invalid-value` naming `max_value_bits` and that
  root, before any case runs. That is a defect of the bound, not of the model,
  so it is not the empty-domain `invalid_model_binding` refusal.
- *Size order* is the order of `S_b`: by the largest measure's `bits`
  ascending, then by canonical value order (FR-804). For `Integer` it is
  `0, -1, 1, -3, -2, 2, 3, -7, ..., 7, ...`. Its least element is the zero,
  empty or `none` value. Seeded draws index into `S_b` in size order, and for
  a class S root the shrinker's least element and one-step decrease
  ("Shrinking guarantee") are taken in size order; classes E and D keep the
  canonical value order.
- For a class S state field or operation result, `S_b` is its domain for
  candidate post-states and results. An enabled application whose
  postcondition has no candidate inside `S_b` is a *value-bound cut*: it
  yields no successor, it is counted in the provenance, and it is never read
  as a deadlock of the model.

### Seeded draws

The generator profile is `filament.simulation.sampler/v1`
(`proposals/filament-v1/definitions/simulation-sampler.md`, the generator
FR-181 and FR-408 select), and every seeded draw of a case uses its draw
function: the draw value at `{choice, draw, seed, step, trace}` is
`SHA-256(JCS{choice, draw, seed, step, trace})` read as a big-endian `u256`,
each coordinate a decimal string. That function is counter-mode, uses
integer arithmetic only and depends on no platform, so model-based testing
needs no generator of its own and reproduces on every platform. Its
coordinates are bound as follows:

- `seed` is the request's seed, and `trace` is the case's index among all
  cases of the run, from 0, partition and refusal cases included, so the
  first seeded case after `k` partition cases has `trace` `k`.
- For a value clause, `step` is 0 and `choice` is the parameter's position
  in declaration order, from 0: one uniform choice per parameter over its
  domain.
- For a test trace, `step` 0 holds the case's start: `choice` 0 is the
  uniform choice of the initial state over the initial-state domain in
  canonical order, and `choice` 1 the uniform choice of the trace length over
  `0` to `max_trace_length`. `step` `j` (from 1) is the `j`-th invocation:
  `choice` 0 is the uniform choice of the operation among the operations that
  have an enabled argument vector at the state, in declaration order, and
  `choice` `p` (from 1) the uniform choice of the operation's `p`-th
  parameter among the values for which an enabled vector exists with the
  earlier parameters as drawn, in the root's domain order. The trace ends
  early when no operation is enabled.
- A choice's items are indexed in its root's order: enumeration order for
  class E, `rank` order for a Text root and canonical value order for every
  other class D root, and size order for class S.

A choice keeps its index whether or not it draws: a choice over one item
selects it with no draw value, and the next choice still takes its own
position, so a change to one root's domain never shifts another root's
draws. This differs from the sampler's step choices, which close up the
indices of one-item choices: a case's roots have fixed positions, and fixed
indices keep a shrink or a domain edit from re-seeding unrelated roots.

A uniform choice over `n` items reads `k = ⌈bitlen(n − 1) / 256⌉` draw values,
at `draw` `0` to `k − 1`, as one big-endian integer `V` of `256·k` bits.
`V` is accepted when `V < n · ⌊2^(256·k) / n⌋`, and the choice selects the
item `V mod n`. A rejected `V` reads the next `k` draw values. For
`n ≤ 2^256` this is the sampler's uniform selection exactly. For a larger
`n` the sampler would stop `total-above-draw-range`; model-based testing
instead concatenates draw values, as the sampler's grid draws do for
`q > 256`, because a declared domain larger than `2^256` members (`Text[0,
13]`) is still a declared finite domain and is never narrowed or refused.

For a class S `Integer` root, size order gives index 0 the value 0 and,
for `i ≥ 1` with `b = ⌊log2(i + 1)⌋` and `o = i − (2^b − 1)`, the value
`−(2^b − 1) + o` when `o < 2^(b − 1)`, otherwise `o` (the `2^b` values of
bit length `b`, negatives first): `0, −1, 1, −3, −2, 2, 3, −7, …`.

### Text domains

A `Text[min, max; profile]` root is of class D. Its domain `D` is the set of
values the type holds, its order is FR-804's, and a seeded draw indexes it by
a bijection, so every member of `D` can be drawn and none is drawn by a
second index.

**Members.** The *alphabet* `Σ` is every Unicode scalar value, U+0000 to
U+D7FF and U+E000 to U+10FFFF, in ascending order: `N = |Σ| = 1112064`. The
length of a value is FR-141's length under the profile. `D` holds exactly the
values whose length lies in `[min, max]`:

- `unicode-scalars`: every sequence over `Σ`. FR-141 compares this profile
  without normalization, so canonically equivalent sequences, such as
  U+00E9 and U+0065 U+0301, are distinct values: both are members, and
  neither is merged into the other.
- `binary-utf8`: the UTF-8 encoding of every sequence over `Σ`, its length
  being its byte count. Canonically equivalent sequences are distinct values
  here too.
- `nfc`, `nfd`, `nfkc` and `nfkd`: every sequence over `Σ` that equals its own
  normalization under the profile, by the `filament.value.text.unicode-17.0.0/v1`
  tables. These are the only values the type retains (FR-141; FR-322 "Text
  literal membership"), so one canonical equivalence class (under `nfkc` and
  `nfkd`, one compatibility equivalence class) is one member, held once as
  its normal form. No raw sequence that is not normalized is a member, so
  the domain needs no deduplication.

**Order.** FR-804's canonical value order: lexicographic over the retained
scalar sequence by scalar value, a proper prefix before every extension of
it. Under `binary-utf8` this is the unsigned-byte order FR-141 states, because
UTF-8 preserves scalar order.

**Index.** `rank(v)` is the position of `v` in that order, from 0, and
`unrank(i)`, for `0 ≤ i < |D|`, its inverse. With `count(q)` the number of
members of `D` that have `q` as a prefix (`q` itself included when it is a
member), `unrank(i)` is the result of this walk, in exact integers:

1. `p` is the empty sequence and `r` is `i`.
2. If `p` is a member of `D`: when `r` is 0 the result is `p`; otherwise `r`
   decreases by 1.
3. For each scalar `c` of `Σ` in ascending order: when `r < count(p·c)`, `p`
   becomes `p·c` and the walk returns to step 2; otherwise `r` decreases by
   `count(p·c)`.

`count` is, for a prefix `q` of length `k`:

- `unicode-scalars`: `Σ_{l = max(k, min)}^{max} N^(l − k)`, and 0 when
  `k > max`;
- `binary-utf8`: `Σ_{l = max(k, min)}^{max} W(l − k)`, `k` in bytes, where
  `W(n)`, the number of scalar sequences whose encoding has exactly `n`
  bytes, is `W(0) = 1` and `W(n) = 128·W(n−1) + 1920·W(n−2) + 61440·W(n−3) +
  1048576·W(n−4)` (`W` of a negative is 0), the four counts being the
  scalars of UTF-8 width 1 to 4;
- `nfc`, `nfd`, `nfkc` and `nfkd`: the count of the definition, over the
  pinned tables. An implementation conforms when its counts are equal. A
  sequence is `nfd`-normalized (`nfkd`) exactly when each scalar has
  `NFD_Quick_Check` (`NFKD_Quick_Check`) `Yes` and no two adjacent scalars
  `a`, `b` have `ccc(a) > ccc(b) > 0`, so its count is a transfer count over
  the canonical combining class of the last scalar. `nfc` and `nfkc` add
  the composition state of the last starter.

`unrank` is a function of the profile, `min`, `max`, the pinned tables and
`i` alone. It uses no floating point, no platform text library and no locale,
so it gives the same value on every platform.

**Draws.** A seeded draw of a Text root is `unrank(i)`, `i` the uniform
choice over `n = |D|` items that "Seeded draws" defines for every `n ≥ 1`,
however large. A Text root is therefore never refused, truncated or narrowed
because `|D|` exceeds one draw value: `Text[0, 13]` under `unicode-scalars`
has more than `2^256` members and is drawn like `Text[0, 2]`.

**Resource bound.** The work of a Text root is charged to the run's
`value limits and stops` meter before it is allocated, so a valid
declared `max`, however large, bounds no memory or time the caller did not
fund. Preparing the root's domain, before the run's first case, charges one
`work_units` per cell of its count table, whole, before the table exists.
The table has `max + 1` rows, one per length 0 to `max`, of `S` cells, `S`
fixed by the profile:

| Profile | `S` | One cell per |
| --- | --- | --- |
| `unicode-scalars`, `binary-utf8` | 1 | length term of `count` |
| `nfd`, `nfkd` | 256 | canonical combining class value 0 to 255 of the last scalar |
| `nfc`, `nfkc` | 512 | canonical combining class value 0 to 255 of the last scalar, and whether the last starter can still compose (2) |

So the charge is `(max + 1) · S` `work_units` on every implementation,
whatever transfer states its own count uses: `Text[0, 4; nfc]` charges
2560 and `Text[0, 2^40; nfc]` charges `(2^40 + 1) · 512`. Then, building any
Text value, a partition value or `unrank(i)`, charges one
`normalized_scalars` per scalar it emits. A charge the budget cannot cover
settles the run `incomplete` with `limit-reached{limit, value, setting:
accounting.<counter>}` (FR-461-AC-5). The run never aborts, never narrows the
declared domain to fit the budget and never settles `unsupported` because a
Text root is large: raising the setting runs the same domain.

**Length partitions.** A Text root's *least content* of length `L` is
U+0000 repeated `L` times (under `binary-utf8`, `L` zero bytes): U+0000 is
the first scalar of `Σ`, has no decomposition and combines with nothing, so
that sequence is a member under every profile and is the least member of
length `L`.

**Normalization partitions.** After its length partitions, a Text root gets
one `normalization` partition per value below, in this order. Each value is
the retained value of one *witness spelling* under the root's profile (the
spelling itself under `unicode-scalars`, its UTF-8 encoding under
`binary-utf8`, its normalization under the other four). A value whose length
is outside `[min, max]` is skipped, and a value equal to one an earlier
witness gave is skipped, because it is the same member:

| # | Witness spelling | What it tests |
| --- | --- | --- |
| 1 | U+00E9 | precomposed `é` |
| 2 | U+0065 U+0301 | decomposed `é`, canonically equivalent to 1 |
| 3 | U+0064 U+0307 U+0323 | two combining marks out of canonical order |
| 4 | U+0064 U+0323 U+0307 | the same marks in canonical order, canonically equivalent to 3 |
| 5 | U+AC00 | a precomposed Hangul syllable |
| 6 | U+1100 U+1161 | its conjoining jamo, canonically equivalent to 5 |
| 7 | U+212B | the ANGSTROM SIGN, a singleton decomposition to U+00C5 |
| 8 | U+FB01 | the `ﬁ` ligature, compatibility equivalent to U+0066 U+0069 |

So under `unicode-scalars` and `binary-utf8` both spellings of each
canonically equivalent pair are cases, as distinct values, wherever the
bounds admit them, and a clause that confuses the two is exercised. Under the
four normalizing profiles, each normal form is a case once.

## Partitions

Partition cases are generated before any seeded case. Roots are visited in
FR-331 rooted-domain order (populations, then fields `[0, f]`, then
parameters `[1, o, p]`), and each root's partitions are listed in the order
below. A boundary partition is generated only when the source type can
represent its value.

| Root | Partitions, in order |
| --- | --- |
| class E or D ordered scalar (`Int`, `Rational`, `Decimal`, `Float32`, `Float64`, `Timestamp`, bounded quantity) | `lower-refusal`, `lower-endpoint`, `upper-endpoint`, `upper-refusal`, with `singleton` in place of both endpoints when they are equal. A declared bound over several integer components (a rational's numerator and denominator, a decimal's coefficient and scale) adds one `component-refusal` per component bound, one past it with every other component at its least member. A float type adds `-0`, `+0`, `-inf`, `+inf` and `NaN` as `special` where it admits them, and has no refusal |
| class E or D length or count (`Text[min, max]`, a collection or map `[min, max]`) | `empty` when `min` is 0, else `lower-endpoint` (shortest, least content), `singleton` (length 1, when admitted), `upper-endpoint` (longest, least content), `lower-refusal` (length `min - 1`, when `min ≥ 1`), `upper-refusal` (length `max + 1`); a Text root's least content is U+0000 repeated, and its `normalization` partitions follow (both in "Text domains") |
| class E unordered (`Boolean`, enum, `Reference<T>`) | every member, as `member`, in enumeration order |
| `Option<T>` | `none`, then the partitions of `T` |
| class S | `size-least` (the least element), `size-unit` (each value whose every measure has `bits` 1, in size order, so `-1` then `1` for `Integer`), `size-extreme-low` and `size-extreme-high` (the least and greatest members of `S_b` in canonical value order, `-(2^b - 1)` and `2^b - 1` for `Integer`). There is no refusal partition: a value beyond `S_b` is a member of the type, so it is never generated and never reported as a refusal |
| cross-field | for each vector of `k ≥ 2` ordered components (an operation's parameters, the initial state's fields, a value clause's parameters), the `2^k` combinations of each component's least and greatest member, in binary order with the first component most significant, as `cross-field`. A combination that a relationship constraint excludes (an invariant over the fields, or a declared refinement relating the parameters) is a `relationship-refusal` |

A partition becomes a case as follows, and every partition case counts
toward `max_cases`:

- **Value clause.** The assignment holding the partition value at its root
  and every other root at its least member.
- **Field partition in the domain.** The first initial state in canonical
  order that holds the value; otherwise the shortest enabled trace, in
  canonical step order (FR-804), that reaches a state holding it within
  `max_trace_length`, found by the coverage exploration ("Operation
  coverage"). When no state within the bound holds the value, no trace can
  carry it, so no case is generated: the partition is `uncovered` with
  reason `unreachable`, or `unreachable-within-bound` with its `bounds`, as
  an operation would be.
- **Parameter partition `v` of operation `o` in the domain.** The shortest
  enabled prefix, in canonical step order, to a state at which an argument
  vector of `o` holding `v` is enabled, then that invocation (the first such
  vector in canonical order), the whole trace at most `max_trace_length`
  invocations long. When the exploration finishes without such a state, the
  case is still generated: the first initial state with the attempted,
  disabled invocation of `o` holding `v`, which is never applied. It is
  discarded `precondition-false`. When the exploration stops on a limit first,
  no case is generated and the partition is `uncovered` with reason
  `undetermined` naming the limit; that stop belongs to the coverage
  exploration and never turns the run `incomplete`. For a `precondition`
  clause of `o` the check point needs no enabled invocation ("Case
  accounting"), so the case is the first initial state with the argument
  vector holding `v` (every other parameter at its least member) and no
  invocation.
- **Refusal partition** (`lower-refusal`, `upper-refusal`,
  `component-refusal`, `relationship-refusal`). A *refusal case*: the
  generator submits the value to the native admission that guards the root
  (snapshot admission for a field or initial-state value, argument admission
  for an operation argument, parameter admission for a value clause), and
  the oracle requires that admission to refuse it. The required refusal
  discards the case `domain-refusal`. An admission that accepts the value
  disagrees with the declared domain, and the run settles `failed` with
  `tool-failure{defect: oracle-disagreement}` (FR-331).

## Case accounting

A *case* is a partition case, a seeded case or a refusal case: anything
charged to `max_cases`. Filtering disabled argument vectors out of a state's
expansion, and choosing among enabled successors, is domain construction: it
builds the enabled set a seeded trace draws from, it is not a case, and it is
not counted.

A case is evaluated at *check points*. A check point whose premise is false
makes no check: it is skipped and counted, and it never passes a case, as an
empty premise set makes no check of an operation-contract item (FR-485
"Common premises"). Within model-based testing the premises range over the
trace's states, not over every state of the declared types; that is the
difference between `tested` evidence and FR-485's proof.

| Clause kind | Check points of one case | Premises (the point is skipped when one is false) | Goal at a point |
| --- | --- | --- | --- |
| value clause or pure predicate | the one assignment | the clause's declared premise (a guard or refinement relating its parameters), if any | the clause is true. An undefined evaluation fails the case with `undefined-evaluation{where, cause}`; it is never a discard |
| state clause | every state of the trace, the initial state included | none | the clause is true at that state |
| temporal clause | the whole finite trace | none | the clause's verdict under its profile |
| `postcondition` of `o` | every applied step `(s_i, a_i, s_{i+1})` of `o` | FR-485 premises 1 to 4 at `(s_i, a_i)`. Premise 4 holds by construction, because only enabled invocations are applied; premise 3, the invariants at `s_i`, can be false at a reached state | with no implementation binding, the clause is defined at `(s_i, s_{i+1}, a_i, r_i)` (FR-485 "Clause"); with a binding, the post premise holds over the implementation's outcome |
| `precondition` of `o` | every state `s_i` of the trace with every argument vector `a` of `o`'s parameter domains | FR-485 premises 1 to 3 | the precondition is defined at `(s_i, a)`. A false precondition is a passing point; an undefined or undecided one fails the case |
| `frame` of `o` | as `postcondition` | as `postcondition` | FR-485 "Frame". With no implementation binding the clause has no contract-level reading, and the run settles `unsupported` `no-contract-level-reading` before any case, as the same item does outside model-based testing |

A case *fails* when any check point fails, *passes* when at least one check
point is evaluated and none fails, and is otherwise *discarded*. A discarded
case has exactly one reason, the first of these that applies:

| Reason | When |
| --- | --- |
| `domain-refusal` | a refusal case whose value native admission refused, as required |
| `precondition-false` | a parameter partition case whose invocation no explored state within the bound enables, or a case whose check points all had a false FR-485 premise 4 |
| `invariant-false` | a case whose check points all had a false FR-485 premise 3 at the reached state |
| `no-check-point` | a case in which the named clause has no check point, such as a contract clause of `o` over a trace that applies no `o` |

When a case's check points are skipped for different reasons, its reason is
the one of the first skipped point in trace order.

- `max_cases` SHALL count every generated case, discarded ones included, so
  `cases.generated = cases.passed + cases.failed + cases.discarded ≤ max_cases`
  and discards never make a run longer.
- `cases.discarded_by` SHALL list all four reasons in the order above, each
  `{count, first_case}`, with `count` 0 and `first_case` `null` for a reason
  no case has.
- `checks` SHALL be `{evaluated, skipped}`, where `skipped` maps
  `precondition-false` and `invariant-false` to the number of skipped check
  points.
- Each `partitions` entry SHALL be `{root, kind, value, status, ...}`, `root`
  `{node, path}`, in generation order. `node` is the FR-322 `NodeId` of the
  declaration the root is under (the clause for a value-clause parameter,
  the model otherwise) and `path` the root's path ("Value domains"), an
  array of integers. `kind` is the partition's name from "Partitions".
  `value` is the partition value's FR-181 typed value; for a Text root it
  is the `text` value, never its length, and the record has no separate
  text member. `status` is a string, and the members beside it depend on
  it. `status` is `covered` with
  `first_case` when an evaluated (passing or failing) case holds the value
  at its root; `refused` with `first_case` when its refusal case was refused
  as required; or `uncovered` with `reason` and `bounds`, the reason one of
  `precondition-false`, `unreachable`, `unreachable-within-bound`,
  `not-generated` or `undetermined`. An `undetermined` entry, of a
  partition or of an operation, also carries `stopped_by`, the FR-331
  incomplete cause that stopped the exploration: `limit-reached{limit,
  value, setting}` naming the FR-461 limit. Caller cancellation of the
  model-based-test command is an error and writes no result record; it is not
  an exploration `stopped_by` cause.
  `partition_coverage` is `{status, uncovered}`, summarized as the operation
  `coverage` member is: `status` is `complete` when no entry is
  `uncovered`, so a `refused` entry does not make it `partial`.
- A discarded case never covers an operation or a partition.
- The provenance SHALL record `seed`, as a canonical unsigned decimal
  string (no sign, no leading zero), as the draw coordinates are written,
  because a 64-bit seed above 2^53 has no exact RFC 8785 number form;
  `max_value_bits` (`null` with no
  supported class S root);
  `size_bounded`, one `{root, measures, values}` per supported class S root in root
  order, `root` as a partition's, `measures` the root type's row of the
  "Size measure" table, `values` being `|S_b|` as a decimal string; and,
  for a clause over a state model, `value_bound_cuts`
  `{count, first}`, where `first` is the shortest enabled prefix in canonical
  step order to the first cut application together with that application's
  transition identity, or `null` when `count` is 0. `first` is
  `{initial_state, prefix, transition}`: `initial_state` the index of the
  prefix's initial state as FR-364's `initial_state` gives it, `prefix` the
  FR-181 transition identities of the prefix in step order, and
  `transition` the cut application's FR-181 transition identity. No
  truncation of a domain is left out of the record.

## Result

Once preparation admits every root and the request's bound members, the method
SHALL return one result record holding the clause identity, the
generator profile, seed, the request's case limits (`max_cases`,
`max_trace_length` and `max_value_bits`), the number of passing, failing and
discarded cases, the partitions covered, the operation coverage ("Operation coverage") and either no failure or one retained
counterexample. Its settlement is the member `result`, an FR-331 result
value (`tested`, `refuted`, `inconclusive`, `unsupported`, `incomplete` or
`failed`), with the `cause` or `diagnostic` FR-331's result-entry table gives
that value; `unsupported` is the settlement of a `frame` clause with no
contract-level reading ("Case accounting"), reached before any case, and
carries the diagnostic FR-485 "Frame" states for that item, and no
`cause`. An unsizeable class S root does not use this result-record path: it
is refused during preparation as specified in "Value domains".
Every `cause` is an
FR-331 cause object discriminated by its `type` member, never a bare
string and never a `kind` member: `{"type": "no-evaluated-case"}`,
`{"type": "limit-reached", "limit": …, "value": …, "setting": …}`,
`{"type": "tool-failure", "defect": …}`, or, on a `refuted` record whose
failing case evaluated undefined, the FR-364 `undefined-evaluation`
envelope. For a value clause or pure Boolean predicate its `where` carries
exactly `locus`, since the case has no trace position; for a clause over a
state model it carries `position`, `state_key` and `locus`. The
method is
not negotiated and no provider writes it, so in a verification plan this
record is the `model_based_test` step's `result` (FR-824). "Result record"
gives the record's members.

- A retained counterexample SHALL be a shrunk failing case that native
  replay reproduces before settling `refuted`. This replay belongs to the
  shrink guarantee. The ordinary record SHALL write the concrete case as
  FR-331 canonical assignments for a value clause or pure Boolean predicate,
  or as an FR-364 `TemporalCounterexample` with the test-trace members below
  for a state, temporal or operation-contract clause. Assignments are
  `{"type": "assignments", "values": [...]}`, one `{parameter, value}` per
  parameter in declaration order, with its FR-322 `NodeId` and FR-181 typed
  value. The original `clause` and `retained.disposition` identify the same
  failing clause and disposition in both evidence modes.
- For a `postcondition`, `precondition` or `frame` of `o`, a route that
  admits the explicit FR-520 evidence selection may write the FR-485
  contract counterexample with its obligation when that selection is made.
  Its `violated.node` SHALL be the selected clause's FR-322 `NodeId` and
  `violated.occurrence` its claim occurrence `{"role": "claim", "ordinal": 0}`.
  Identifiers in `arguments` SHALL follow FR-485's declaration-identity form.
  The ordinary route SHALL write the concrete test trace without that
  optional contract execution detail.
- A *test-trace counterexample* has `trace` `model`; `kind` `formula`, or
  the undefined-evaluation envelope when the failing case evaluated
  undefined; `initial_state` the index of the trace's initial state in the
  subject's ordered initial-state list; `prefix` the shrunk trace's steps,
  `{transition, post_state}` each, up to the failing position; `loop` as
  stated next; `over_binding` the FR-181 typed reference of the object the
  clause's `over` parameter is bound to in the case, `null` for a clause
  with no `over` parameter; `fairness` `[]`, because a test trace is a
  generated finite behaviour with no resolved fairness set; `interval`
  `null`, because a test trace has no decisive instant; and
  `trace_position` the position at which the evaluator returns false, or
  for the envelope the position of its `where`. A test trace is finite,
  so FR-364 "Shapes" gives the refutation's shape. A state clause, a
  bounded-profile clause and an infinite-trace safety clause are refuted by
  a finite prefix, `loop` `[]`. A trace that ends early at a terminal state
  (no operation enabled) is the lasso whose loop is the one terminal
  stutter step, so a liveness clause false on it is refuted with that
  `loop`. A trace that ends at a non-terminal state, at `max_trace_length`,
  is a finite prefix that FR-363 evaluates three-valued under
  infinite-trace; a liveness formula has no bad prefix, so its verdict
  there is true or unknown, never false. Its check point is evaluated and
  does not fail, so the case passes ("Case accounting"), and a run whose
  only liveness counterexamples would need longer traces settles `tested`,
  never `refuted`: `tested` asserts only that no generated case refuted the
  clause.
- Beside the counterexample, the record SHALL carry `retained`
  `{minimality, replay, disposition}`, which states what the "Shrinking
  guarantee" established for it: `minimality` `1-minimal` (guarantee 4),
  `replay` `reproduced` (guarantee 3), and `disposition` the failing
  disposition every accepted shrink step preserved, `predicate-false` for a
  value clause or pure Boolean predicate that is false, `invariant-violated`
  for a state clause false at a state of the trace,
  `undefined-evaluation` for a value clause, pure Boolean predicate or
  state clause whose failing case evaluated undefined (its envelope is the
  `cause`), and `model-check-failed` for a
  temporal clause whose verdict on the trace fails or a contract clause of
  `o` that fails at a check point. None of the three is a member of the
  counterexample, whose form its owner closes.
- With no failure and at least one passing case, the clause SHALL NOT settle
  `proved`: testing establishes no proof, and the result is evidence of the
  kind `tested` with its case counts.
- Exhausting `max_cases` before any failure, with at least one passing case,
  is a complete tested result, not an incomplete proof; a run stopped by a work or deadline limit before
  `max_cases` is `incomplete` with the FR-461 limit that stopped it.
- The record SHALL hold `cases` `{generated, passed, failed, discarded,
  discarded_by}`, `checks` `{evaluated, skipped}`, `partitions` and
  `partition_coverage`, and the provenance members, as "Case accounting"
  states, and every other member "Result record" lists. The run's FR-461
  work and deadline settings (`accounting.*` and the exploration and
  deadline limits) are not recorded as members; a stop on one is recorded
  by the `limit-reached` cause or `stopped_by` that names the limit, its
  value and its setting.
- A completed run with no failing and no passing case, every generated case
  discarded, SHALL settle `inconclusive` with the cause `no-evaluated-case`
  (FR-331), never `tested` and never `proved`; its category is
  inconclusive, exit `22` (FR-301). `tested` evidence requires at least one
  passing case.
- A refusal case that native admission accepts, and a shrink step that
  leaves the domain or changes the failing clause, SHALL settle the run
  `failed` with `tool-failure{defect: oracle-disagreement}` and
  `tool-failure{defect: invalid-shrink}` respectively (FR-331), category
  internal failure, exit `30`, with no `tested` record.
- Discards, skipped check points and uncovered partitions never change a
  `tested` or `refuted` result: like operation coverage, they are evidence
  about the suite.

### Result record

The record is one JSON object with exactly the members below. The sections
named in the last column define each value; this table fixes only the
names, presence and `null`.

- **Presence.** *always*: present in every record, whatever `result` is; a
  run that settles before any case writes zero counts and empty arrays.
  *state model*: present exactly when the clause is over a state model (a
  state clause, an operation contract or a temporal clause), and absent for
  a value clause or a pure Boolean predicate, which has no such member.
  *by result*: present exactly when FR-331's result-entry table gives the
  member for `result`, and absent otherwise. Where that table allows a
  `cause` or a `diagnostic`, "Result" chooses: an `unsupported` record
  carries `diagnostic` and no `cause`, and every other record that carries
  one carries `cause` and no `diagnostic`.
- **Absent and `null`.** A member the clause kind or the result does not
  define is absent: it is never written as `null`, `[]` or `{}`. `null`
  means the member is defined and has no value, and it appears only where
  the `null` column allows it.
- A reader SHALL refuse a record that lacks a member the table requires,
  carries a member the table makes absent or does not list, or has `null`
  where the table does not allow it, naming the member. For legacy
  `native-model-based-test-result/1` records, the sole presence exception
  is an absent `checking`. The reader SHALL admit that legacy form with its
  original counterexample shape and make no claim of independent checking.
  The reader SHALL refuse a present `checking` of `null` or any unlisted
  value. New writers SHALL always emit `checking` in format version 1. A
  reader released before this member was specified can refuse a new record.

| Member | Presence | `null` | Value |
| --- | --- | --- | --- |
| `package` | always | never | the identity of the checked package the run is over, the string FR-824's outcome writes as `package`; for a clause declared in a dependency it differs from `clause.package` |
| `clause` | always | never | the clause's FR-322 `NodeId`, whose `package` is the package that declares the clause |
| `profile` | always | never | the generator profile's FR-322 `DefinitionRef` ("Seeded draws") |
| `result` | always | never | the FR-331 result value ("Result") |
| `checking` | always when written, may be absent in a legacy record | never | `not-checked`. The native shrink guarantee establishes the observed test result and this result format carries no independent verification verdict. |
| `cause` | by result | never | the FR-331 cause object ("Result") |
| `diagnostic` | by result | never | the FR-272 diagnostic of an `unsupported` record ("Result") |
| `counterexample` | by result: `refuted` | never | the retained counterexample, in its clause kind's form ("Result") |
| `retained` | with `counterexample` | never | `{minimality, replay, disposition}` ("Result") |
| `cases` | always | never | `{generated, passed, failed, discarded, discarded_by}`; `discarded_by` has exactly the four reasons, each `{count, first_case}` ("Case accounting") |
| `cases.discarded_by.<reason>.first_case` | always | when `count` is 0 | the index of the reason's first case |
| `checks` | always | never | `{evaluated, skipped}`; `skipped` has exactly `precondition-false` and `invariant-false` ("Case accounting") |
| `limits` | always | never | `{max_cases}`, plus `max_trace_length` for a clause over a state model: the request's case limits ("Result") |
| `limits.max_cases` | always | never | the request's `max_cases`, an FR-331 `Count` (an integer from 1 to 2^53 − 1) |
| `limits.max_trace_length` | state model | never | the request's `max_trace_length`, a canonical unsigned decimal string, as `provenance.seed` |
| `provenance` | always | never | `{seed, max_value_bits, size_bounded, value_bound_cuts}` ("Case accounting") |
| `provenance.seed` | always | never | the request's seed, a canonical unsigned decimal string ("Case accounting") |
| `provenance.max_value_bits` | always | with no class S root | the request's `max_value_bits` |
| `provenance.size_bounded` | always | never | one `{root, measures, values}` per class S root; `[]` with none |
| `provenance.value_bound_cuts` | state model | never | `{count, first}` |
| `provenance.value_bound_cuts.first` | with `value_bound_cuts` | when `count` is 0 | `{initial_state, prefix, transition}` |
| `partitions` | always | never | the entries in generation order, each `{root, kind, value, status}` with the members its `status` adds ("Case accounting"); `[]` with none |
| `partition_coverage` | always | never | `{status, uncovered}` ("Case accounting") |
| `operations` | state model | when the record settled before the coverage exploration ran | one entry per operation ("Operation coverage") |
| `coverage` | state model | exactly when `operations` is `null` | `{status, uncovered}` ("Operation coverage") |

`max_value_bits` is recorded once, in `provenance`. The record has no
`status`, `evidence` or `verdict` member: `result` is the one settlement,
and the evidence kind and verdict are read from it. It has no `domain`
member: `package` takes its place. The `null` rule of this table covers the
record's own members, the members of `cases`, `checks`, `limits`,
`provenance`, `partitions`, `partition_coverage`, `retained`, the
`operations` entries and `coverage`: among them no member is `null` except
`first_case` in `discarded_by`, `max_value_bits` and `first` in
`provenance`, and `operations` and `coverage` as the table states. The
values the record carries from another owner, `cause`, `diagnostic`,
`counterexample` and every FR-181 typed value or transition identity,
follow their owner's own `null` rules (for example FR-364's
`over_binding` and `interval`, and a typed value's `null` form).

For example, the value clause `Nonneg` with one parameter `q: Int[0, 3]`
and body `q >= 0`, run with seed 7 and `max_cases` 10, has four partition
cases: the refusal cases 0 (`q` = -1) and 3 (`q` = 4), discarded
`domain-refusal`, and the cases 1 (`q` = 0) and 2 (`q` = 3), which pass.
Cases 4 to 9 are seeded and pass, because every member of the domain
satisfies the body. Its record, over a checked package `example` that declares the clause, with
`C` standing for the clause's `NodeId` object, is:

```text
{
  "package": "example",
  "clause": C,
  "profile": {"authority": "agent-ix", "identity": "filament.simulation.sampler/v1"},
  "result": "tested",
  "checking": "not-checked",
  "cases": {
    "generated": 10, "passed": 8, "failed": 0, "discarded": 2,
    "discarded_by": {
      "domain-refusal": {"count": 2, "first_case": 0},
      "precondition-false": {"count": 0, "first_case": null},
      "invariant-false": {"count": 0, "first_case": null},
      "no-check-point": {"count": 0, "first_case": null}
    }
  },
  "checks": {"evaluated": 8, "skipped": {"precondition-false": 0, "invariant-false": 0}},
  "limits": {"max_cases": 10},
  "provenance": {"seed": "7", "max_value_bits": null, "size_bounded": []},
  "partitions": [
    {"root": {"node": C, "path": [0]}, "kind": "lower-refusal", "value": {"type": "integer", "value": "-1"}, "status": "refused", "first_case": 0},
    {"root": {"node": C, "path": [0]}, "kind": "lower-endpoint", "value": {"type": "integer", "value": "0"}, "status": "covered", "first_case": 1},
    {"root": {"node": C, "path": [0]}, "kind": "upper-endpoint", "value": {"type": "integer", "value": "3"}, "status": "covered", "first_case": 2},
    {"root": {"node": C, "path": [0]}, "kind": "upper-refusal", "value": {"type": "integer", "value": "4"}, "status": "refused", "first_case": 3}
  ],
  "partition_coverage": {"status": "complete", "uncovered": {}}
}
```

It has no `cause`, `diagnostic`, `counterexample` or `retained` member,
because `tested` carries none, and no `limits.max_trace_length`,
`value_bound_cuts`, `operations` or `coverage` member, because the clause is
a value clause. With body `q <= 2` instead, case 2 fails; `q` = 3 is
1-minimal, because its one-step decrease `q` = 2 passes. That record has
`"result": "refuted"`, still no `cause`, and, with `P` standing for `q`'s
`NodeId`:

```text
"retained": {"minimality": "1-minimal", "replay": "reproduced", "disposition": "predicate-false"},
"counterexample": {"type": "assignments", "values": [{"parameter": P, "value": {"type": "integer", "value": "3"}}]}
```

## Operation coverage

For a clause over a state model, the result record SHALL hold one
`operations` entry for each operation the subject's model declares, in the
model's canonical declaration order, so that a reader can tell which
operations the generated suite exercised. A value clause or a pure Boolean
predicate has no test trace, and its record has no `operations` member
and no `coverage` member: both are absent, never `null`, `[]` or a
summary of no entries.

- **Covered.** An operation is *covered* when at least one evaluated case
  (passing or failing, never a discarded one) applies an invocation of it,
  with arguments in its parameter domains, at a state where it is enabled,
  within `max_trace_length` invocations of the initial state. The entry is
  `{operation, status: covered, first_case}`: `operation` is
  `{identity, name}`, the operation's checked declaration identity and its
  declared name (the name is for reading; entries are keyed by identity),
  both strings, `identity` being the string an FR-181 transition identity
  of the operation carries as its `operation`, and `first_case` is the index
  of the first case that applies it. A refused or discarded attempt to
  invoke an operation never covers it.
- **Uncovered.** Every other operation is *uncovered*. The entry is
  `{operation, status: uncovered, reason}`, and `reason` is exactly one of:

  | `reason` | Meaning | How it is established |
  | --- | --- | --- |
  | `unreachable` | no state reachable from the initial-state domain, at any trace length, enables the operation | exploration of the model's reachable state set (FSL's model transition system) finished without reaching a state that enables it |
  | `unreachable-within-bound` | no state reachable within the request's bounds enables it: `max_trace_length` invocations, and `S_b` when a root is of class S ("Value domains"); a longer trace or a larger `max_value_bits` may | exploration of every trace of at most `max_trace_length` invocations within those domains finished without such a state, and the reachable state set beyond the bounds was not exhausted |
  | `not-generated` | some state reachable within the bound enables it, but no evaluated case applied it before `max_cases` | the exploration reached an enabling state within the bound; the entry carries `enabled_at` `{initial_state, prefix}`, the shortest invocation prefix that reaches one: `initial_state` the index of its initial state as FR-364's `initial_state` gives it, and `prefix` its FR-181 transition identities in step order, which native replay reproduces from that state |
  | `undetermined` | exploration stopped before it decided reachability within the bound | the entry carries `stopped_by` ("Case accounting"), which names the FR-461 limit that stopped it and the value used |

  `unreachable` and `unreachable-within-bound` are proved facts about the
  model under the request's bound; `not-generated` is a fact about the
  suite. A generator SHALL NOT report `unreachable` or
  `unreachable-within-bound` from the absence of the operation in the
  generated cases alone.
- **Bounds.** Every `unreachable-within-bound` entry, of an operation or a
  partition, SHALL carry `bounds`, the request members whose bound limited
  the exploration, in the order `max_trace_length`, `max_value_bits`:
  `max_trace_length` when the exploration reached the trace bound with a
  successor not yet visited, and `max_value_bits` whenever a root is of
  class S. With a class S root or a value-bound cut the exploration has
  searched only `S_b`, so `unreachable` SHALL NOT be reported: an operation
  it never found enabled is `unreachable-within-bound`. An `uncovered`
  partition with another reason carries the same `bounds`, which is `[]`
  when neither applies.
- **Exploration.** The coverage exploration runs from the same
  initial-state domain and parameter domains as generation, after the cases,
  under the request's work and deadline limits, and is part of the
  deterministic result: the same package, clause, profile, seed and limits
  give byte-equal `operations` entries.
- **Summary.** The record's `coverage` member is `{status, uncovered}`:
  `status` is `complete` when every entry is `covered` and `partial`
  otherwise, and `uncovered` maps each `reason` that occurs to its count of
  entries. A model with no operation has an empty `operations` array and
  `coverage` `{status: complete, uncovered: {}}`.
- **Verdict and exit.** Coverage is evidence about the generated suite, not
  about the clause, so it changes no verdict. A retained counterexample
  still settles the clause `refuted`; a run with no failure is still
  `tested` evidence with its case counts and settles no verdict, with
  `coverage` `partial` when any operation is uncovered. An uncovered or
  `undetermined` entry never turns a complete tested result into
  `incomplete` and never settles the clause, and the method's outcome
  category, and so its exit code, is the one FR-301 assigns to that
  verdict or evidence. A verification plan that requires complete coverage
  states it as a gate over `coverage` (FR-192).

## Shrinking guarantee

Shrinking SHALL reduce a failing case by the pinned order: first the trace
length (removing one invocation, or one maximal run of invocations), then
each argument and initial-state value toward the least element of its
domain in the canonical value order, or in size order for a class S root
("Value domains"). The guarantee is:

1. every accepted shrink step is strictly smaller in that order, so
   shrinking terminates;
2. every accepted candidate is domain-valid and, for a trace, every
   invocation is enabled where it is applied;
3. native replay of every accepted candidate fails the same clause with the
   same disposition;
4. the retained counterexample is *1-minimal*: no single removal of an
   invocation and no single one-step decrease of one value yields a
   candidate that satisfies 2 and 3.

A candidate that leaves the domain, disables an invocation or changes the
failing clause is rejected and never retained.

## Refusals

- A clause whose subject domain is empty SHALL refuse
  `invalid_model_binding`/`malformed-declaration` naming the empty domain,
  before any case runs.
- A request naming no eligible clause or operation frame, an unknown subject
  identity, a `max_cases` or
  `max_trace_length` of 0, a `max_cases` above 2^53 − 1 (the FR-331
  `Count` range the record writes it in), or a seed that is not a 64-bit unsigned integer
  SHALL refuse the whole request before any case runs, naming the member.
  After malformed request members are refused and class S sizeability has
  been checked, a request missing `max_value_bits` refuses
  `invalid_runtime_input`/`missing-member`, naming `max_value_bits` and the
  first supported class S root or operation result with a size-bounded
  construction that requires it. An unsizeable class S root instead produces
  the typed preparation refusal above before a valid bound's presence or use
  is checked. Other `max_value_bits` refusals follow "Value domains".
- A trace clause over a model that has no operation, and so has only
  traces of length 0, SHALL still run: its cases are initial states only.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-190-AC-1 | Generated cases inhabit the exact declared domains and include required boundary partitions. | Test (TC-212) |
| FR-190-AC-2 | Shrinking terminates at a domain-valid counterexample with the same clause verdict. | Test (TC-212) |
| FR-190-AC-3 | Same package/generator/seed/options reproduce cases; invalid shrink or oracle disagreement is a method failure. | Test (TC-212) |
| FR-190-AC-4 | Generated partitions include every inclusive endpoint and adjacent refusal value representable by the source type. | Test (TC-212) |
| FR-190-AC-5 | Every shrink step is strictly smaller, domain-valid and replay-equivalent for the failing disposition. | Test (TC-212) |
| FR-190-AC-6 | Over a state model whose operation `inc` raises a counter in `Int[0, 5]` and a state clause `value <= 3`, a generated test trace applies only enabled invocations, its states are the native runtime's, and the retained counterexample is the 1-minimal trace of four `inc` invocations from `value = 0`, which native replay fails on the same clause. | Test (TC-1600) |
| FR-190-AC-7 | A run with no failing case reports its passing and discarded counts and the `tested` evidence kind, and the clause is never settled `proved`; a run stopped by its work limit before `max_cases` is `incomplete` naming that limit. | Test (TC-1600) |
| FR-190-AC-8 | A parameter typed `Integer` with no bound is generated by size-bounded enumeration up to the request's `max_value_bits`, and the bound appears in the provenance; a request without `max_value_bits` for such a parameter refuses naming the member. | Test (TC-1600) |
| FR-190-AC-9 | A clause over an empty domain refuses `invalid_model_binding`/`malformed-declaration` before any case; `max_cases` 0, `max_cases` 9007199254740992 (2^53), `max_trace_length` 0 and an unknown clause identity each refuse the request naming the member, and `max_cases` 9007199254740991 (2^53 − 1) is admitted. | Test (TC-1600) |
| FR-190-AC-10 | Two runs with the same package, clause, generator profile, seed and limits produce byte-equal result records, including the retained counterexample. | Test (TC-1600) |
| FR-190-AC-11 | Over a state model with `inc` raising `value` in `Int[0, 5]` (enabled when `value < 5`), `reset` (enabled when `value = 5`) and `jam` (enabled when `value > 5`), a run with `max_trace_length` 8 reports `operations` in declaration order: `inc` and `reset` `covered` with the index of the first case applying each, and `jam` `uncovered`, reason `unreachable`, naming `jam`'s declaration identity; `coverage` is `{status: partial, uncovered: {unreachable: 1}}`. `jam` is never reported `covered`. | Test (TC-2004) |
| FR-190-AC-12 | The same model with `max_trace_length` 3 reports `reset` `uncovered`, reason `unreachable-within-bound` with `bounds` `["max_trace_length"]`, and never `unreachable`; with a work limit too small to finish the bounded exploration, the entry is `undetermined` naming that limit, and the run's case counts and verdict are those of the unlimited run. | Test (TC-2004) |
| FR-190-AC-13 | A run whose suite passes with `jam` uncovered is `tested` evidence, settles no verdict and has the outcome category of a passing tested run; with a clause that fails, the same uncovered entry is reported beside the `refuted` counterexample. A value clause's record has no `operations` member, and two runs with equal inputs give byte-equal `operations` entries. | Test (TC-2004) |
| FR-190-AC-14 | Over a value clause with parameters `x: Integer` and `t: Text[0, 4]`, a clause every case passes, seed 7, `max_cases` 30 and `max_value_bits` 8: every case's `x` lies in `[-255, 255]`; `x`'s partitions are, in order, `size-least` 0, `size-unit` -1 and 1, `size-extreme-low` -255 and `size-extreme-high` 255, and no partition of `x` has a kind ending in `-refusal`; `t`'s partitions are `empty`, `singleton`, `upper-endpoint` (length 4) and `upper-refusal` (length 5), followed by the `normalization` partitions of its profile (FR-190-AC-19); `provenance.max_value_bits` is 8 and `provenance.size_bounded` has exactly one entry, for `x`, with `values` `"511"`. With `max_value_bits` 1, `x` lies in `[-1, 1]` and `t`'s partitions are unchanged. `max_value_bits` 0 and 65 each refuse `invalid_runtime_input`/`invalid-value`, its absence `missing-member`, and `max_value_bits` 8 over a clause whose one parameter is `q: Int[0, 3]` `unknown-member`; each names `max_value_bits` and runs no case. | Test (TC-1600) |
| FR-190-AC-15 | Over a state model with `value` in `Int[0, 5]` (initial 0) and `inc(by: Int[1, 6])` (enabled when `value + by <= 5`), the postcondition clause of `inc`, seed 7, `max_cases` 100 and `max_trace_length` 8: cases 0 to 7 are the partitions of `value` (-1, 0, 5, 6) followed by those of `by` (0, 1, 6, 7); the cases for `value` -1 and 6 and `by` 0 and 7 are refusal cases, their partitions `refused`, and `cases.discarded_by.domain-refusal` is `{count: 4, first_case: 0}`; the `by` 6 case is discarded `precondition-false`, `discarded_by.precondition-false` is `{count: 1, first_case: 6}`, and its partition is `uncovered` with reason `precondition-false` and `bounds` `[]`; the `value` 0 case (the initial state, no `inc`) is discarded `no-check-point`; `cases.generated` is 100 and equals `passed + failed + discarded`; the run is `tested`. | Test (TC-1600) |
| FR-190-AC-16 | AC-15's model with an added operation `jam()` (enabled when `value > 5`): the postcondition clause of `jam` discards every one of its 100 cases, with `discarded_by` `domain-refusal` `{count: 4, first_case: 0}`, `precondition-false` `{count: 1, first_case: 6}` (the `by` 6 partition case), `invariant-false` `{count: 0, first_case: null}` and `no-check-point` `{count: 95, first_case: 1}`, `cases.passed` and `cases.failed` 0, and settles `inconclusive` with cause `no-evaluated-case`, exit `22`, never `tested` or `proved`; the precondition clause of `inc` has `discarded_by.precondition-false.count` 0 and the `by` 6 partition `covered`, because a false precondition is a defined, passing point; with a test-double argument admission that accepts `by` 7, the run settles `failed` with `{"type": "tool-failure", "defect": "oracle-disagreement"}`, exit `30`. | Test (TC-1600) |
| FR-190-AC-17 | Over a state model with `value: Integer` (initial 0), `add(by: Int[1, 100])` (`value' = value + by`) and `big()` (enabled when `value >= 300`), seed 7, `max_cases` 100, `max_trace_length` 8 and `max_value_bits` 8: `big` is `uncovered` with reason `unreachable-within-bound` and `bounds` `["max_value_bits"]`, never `unreachable`; `provenance.value_bound_cuts.count` is at least 1 and `first` names an `add` application from a state where `value + by` exceeds 255; the run is `tested`. With `max_value_bits` 10, `big` is `covered`, or `not-generated` with an `enabled_at.prefix` of `add` invocations whose arguments sum to at least 300. | Test (TC-2004) |
| FR-190-AC-18 | `unrank` ("Text domains") gives exactly these values. `Text[0, 2; unicode-scalars]` has a domain of 1236687452161; `unrank(0)` is the empty text, `unrank(1)` U+0000, `unrank(2)` U+0000 U+0000, `unrank(3)` U+0000 U+0001, `unrank(1112066)` U+0001, `unrank(61492746241)` U+E000 (the surrogates are not in `Σ`, so U+E000 follows U+D7FF) and `unrank(1236687452160)` U+10FFFF U+10FFFF, and `rank` of each is its index. `Text[0, 3; binary-utf8]` has a domain of 2668545 (`W` = 1, 128, 18304, 2650112); `unrank(18434)` is U+0001, `unrank(2359425)` U+0080, `unrank(2607105)` U+0800 and `unrank(2668544)` U+FFFF. Over `Text[0, 1]`, `unrank(193)` is U+00C0 under `unicode-scalars` and `nfc` and U+00C6 under `nfd` (U+00C0 to U+00C5 decompose), and `unrank(161)` is U+00A0 under `nfc` and U+00A1 under `nfkc` (U+00A0 has a compatibility decomposition). Every value is computed from exact integers and is the same on every platform the tests run on. | Test (TC-1600) |
| FR-190-AC-19 | Over `t: Text[0, 4]`, the `normalization` partitions after `upper-refusal` are, in order: under `unicode-scalars` the eight witness spellings themselves, so U+00E9 and U+0065 U+0301, U+0064 U+0307 U+0323 and U+0064 U+0323 U+0307, and U+AC00 and U+1100 U+1161 are six distinct cases; under `binary-utf8` the encodings `C3 A9`, `65 CC 81`, `EA B0 80`, `E2 84 AB` and `EF AC 81` (witnesses 3, 4 and 6 are 5 or 6 bytes long and skipped); under `nfc` U+00E9, U+1E0D U+0307, U+AC00, U+00C5 and U+FB01; under `nfd` U+0065 U+0301, U+0064 U+0323 U+0307, U+1100 U+1161, U+0041 U+030A and U+FB01; under `nfkc` U+00E9, U+1E0D U+0307, U+AC00, U+00C5 and U+0066 U+0069; and under `nfkd` U+0065 U+0301, U+0064 U+0323 U+0307, U+1100 U+1161, U+0041 U+030A and U+0066 U+0069. Over `Text[0, 1; nfd]` no `normalization` partition is generated except U+FB01, every other normal form being 2 or 3 scalars long. `t`'s `empty`, `singleton` and `upper-endpoint` values are U+0000 repeated 0, 1 and 4 times. | Test (TC-1600) |
| FR-190-AC-20 | A value clause over `t: Text[0, 13; unicode-scalars]` (more than `2^256` members), a clause every case passes, seed 7 and `max_cases` 30 settles `tested` with `cases.generated` 30, every seeded case a member of length at most 13 that is `unrank(i)` for the index the profile's uniform choice drew; it is never `unsupported` `total-above-draw-range` and no draw is truncated to fewer members. Two runs with equal inputs give equal `t` values in every case. | Test (TC-1600) |
| FR-190-AC-21 | Seeded draws use `filament.simulation.sampler/v1`'s draw function with the coordinates "Seeded draws" binds. Over the value clause `Square` with parameter `x: Integer`, seed 7 and `max_value_bits` 8, the first seeded case is case 5 (after the five partition cases), and its one draw value is `SHA-256` of `{"choice":"0","draw":"0","seed":"7","step":"0","trace":"5"}`, `870d79a5aa0eeb2e99ebcf1b9bfd2c96fb3776efa3f045d4bec328c7b676eb65`, which is below `511 · ⌊2^256 / 511⌋`, so it is accepted; its value modulo 511 is 116, and size index 116 is `x` = 53. Over the value clause with parameter `t: Text[0, 2; unicode-scalars]` and seed 7, the first seeded case is case 10 (after `empty`, `singleton`, `upper-endpoint`, `upper-refusal` and the six `normalization` partitions of witnesses 1, 2, 5, 6, 7 and 8), and its draw value is `SHA-256` of `{"choice":"0","draw":"0","seed":"7","step":"0","trace":"10"}`, `018f5797cdbae46b5c12df4e591c545d037f369afd8b6ac8ffdd46bda1bbb5dd`, accepted; its value modulo 1236687452161 is 968414557300, and `unrank(968414557300)` is U+D51A9 U+87AC9. Every computation uses integers only, and the same seed gives the same values on every platform. | Test (TC-1600) |
| FR-190-AC-23 | The `Nonneg` run of "Result record" (`q: Int[0, 3]`, body `q >= 0`, seed 7, `max_cases` 10, over the package `example`) writes exactly the example record there, `package` `"example"` and `provenance.seed` `"7"` included. | Test (TC-1600) |
| FR-190-AC-24 | A strict reader refuses the `Nonneg` record with `cases` removed, naming `cases`, and with `provenance.max_value_bits` removed, naming `provenance.max_value_bits`. It admits the legacy record with only `checking` removed without asserting independent checking, and refuses `checking: null` or an unlisted value, naming `checking`. | Test (TC-1600) |
| FR-190-AC-25 | A strict reader refuses the `Nonneg` record with an added `status`, `evidence`, `verdict` or `domain` member, each naming that member. | Test (TC-1600) |
| FR-190-AC-26 | A strict reader refuses the `Nonneg` record with `"operations": null`, `"coverage": null`, `"cause": null` or `"limits": {"max_cases": 10, "max_trace_length": "8"}`, each naming the member that the table makes absent for a value clause or a `tested` record. | Test (TC-1600) |
| FR-190-AC-27 | FR-190-AC-15's postcondition run, a clause over a state model, has `limits` `{"max_cases": 100, "max_trace_length": "8"}`, `provenance.value_bound_cuts` `{"count": 0, "first": null}`, an `operations` array and a `coverage` object. | Test (TC-1600) |
| FR-190-AC-28 | The `Nonneg` run with seed 18446744073709551615 has `provenance.seed` `"18446744073709551615"`; the `Nonneg` record with `provenance.seed` the number 7, and FR-190-AC-15's record with `limits.max_trace_length` the number 8, are each refused naming that member. | Test (TC-1600) |
| FR-190-AC-29 | A direct request over checked package `app` that selects the exact FR-322 `NodeId` of value clause `Nonneg` declared in its selected dependency `lib` settles with `package` `"app"` and `clause.package` `"lib"`. | Test |
| FR-190-AC-30 | With body `q <= 2`, the `Nonneg` clause settles `refuted` with no `cause`, `retained` `{"minimality": "1-minimal", "replay": "reproduced", "disposition": "predicate-false"}` and `counterexample` `{"type": "assignments", "values": [{"parameter": P, "value": {"type": "integer", "value": "3"}}]}`, `P` being `q`'s `NodeId`; no counterexample carries `minimality`, `replay` or `disposition`. | Test (TC-1600) |
| FR-190-AC-31 | The value clause `Recip` with one parameter `q: Int[0, 3]` and body `6 / q >= 1`, seed 7 and `max_cases` 10, settles `refuted` with `cause` `{"type": "undefined-evaluation", "where": {"locus": L}, "cause": "division-by-zero"}`, `L` the locus of `6 / q`, `retained.disposition` `undefined-evaluation`, and `counterexample` the assignments of `q` = 0: case 1 (`q` = 0, the `lower-endpoint` partition) is the first failing case, and 0 is the least member, so it is 1-minimal. | Test (TC-1600) |
| FR-190-AC-32 | FR-190-AC-6's run retains an FR-364 `TemporalCounterexample` with `trace` `model`, `kind` `formula`, `initial_state` 0, a `prefix` of four model steps whose transition identities name `inc`, `loop` `[]`, `fairness` `[]`, `interval` `null`, `over_binding` as "Result" gives it and `trace_position` 4, and `retained.disposition` `invariant-violated`. | Test (TC-1600) |
| FR-190-AC-33 | Over a state model with `value` in `Int[0, 2]` (initial 0) and `inc` (enabled when `value < 2`), the infinite-trace liveness clause `eventually holds(value = 3)`, seed 7, `max_cases` 30 and `max_trace_length` 8 settles `refuted` with a counterexample whose `prefix` is two `inc` steps and whose `loop` is the one terminal-stutter step `{"transition": {"type": "terminal-stutter"}, "post_state": S}`, `S` the state with `value` 2. | Test (TC-1600) |
| FR-190-AC-34 | FR-190-AC-11's model (`inc`, `reset`, `jam`; never terminal), the infinite-trace liveness clause `eventually holds(value = 6)`, seed 7, `max_cases` 30 and `max_trace_length` 8 settles `tested` with no `counterexample`: every trace ends at a non-terminal state, where the verdict is unknown, never false, so every evaluated case passes. | Test (TC-1600) |
| FR-190-AC-35 | Every written `cause` is a `type`-keyed object: FR-190-AC-16's `jam` run has `cause` exactly `{"type": "no-evaluated-case"}`, and its accepting-admission run has `{"type": "tool-failure", "defect": "oracle-disagreement"}`. | Test (TC-1600) |
| FR-190-AC-36 | A strict reader refuses a record whose `cause` is the bare string `"no-evaluated-case"`, and one whose `cause` is keyed by `kind` instead of `type`, naming `cause`. | Test (TC-1600) |
| FR-190-AC-37 | A direct request whose `clause` is the exact FR-322 `NodeId` of an operation's `state`/`frame` node, where the operation has no implementation binding, settles `unsupported` with no `cause` and with `diagnostic` byte-equal to the one FR-485 "Frame" states for a frame item with no implementation binding. | Test |
| FR-190-AC-38 | In FR-190-AC-15's run, the `by` 6 partition entry is `{"root": {"node": M, "path": [1, 0, 0]}, "kind": "upper-endpoint", "value": {"type": "integer", "value": "6"}, "status": "uncovered", "reason": "precondition-false", "bounds": []}`, `M` being the model's `NodeId`, and the `value` -1 entry is `{"root": {"node": M, "path": [0, 0]}, "kind": "lower-refusal", "value": {"type": "integer", "value": "-1"}, "status": "refused", "first_case": 0}`. | Test (TC-1600) |
| FR-190-AC-39 | In FR-190-AC-15's run, `checks.skipped` is an object with exactly the members `precondition-false` and `invariant-false`, each a count. | Test (TC-1600) |
| FR-190-AC-40 | In FR-190-AC-14's run, `provenance.size_bounded` is `[{"root": {"node": C, "path": [0]}, "measures": ["value"], "values": "511"}]`, `C` being the clause's `NodeId`. | Test (TC-1600) |
| FR-190-AC-41 | In FR-190-AC-14's run, `t`'s `upper-endpoint` partition entry has `value` `{"type": "text", "value": "\u0000\u0000\u0000\u0000"}` and no text member beside it. | Test (TC-1600) |
| FR-190-AC-42 | A value clause over `t: Text[0, 4]` with body `size(t) < 4` settles `refuted` and retains `t` as a `{"type": "text", "value": …}` typed value of length 4. | Test (TC-1600) |
| FR-190-AC-43 | In FR-190-AC-17's run with `max_value_bits` 8, `provenance.value_bound_cuts.first` is `{initial_state, prefix, transition}` with `initial_state` 0, a `prefix` of FR-181 transition identities of `add`, and a `transition` naming `add`, from whose pre-state `value + by` exceeds 255. | Test (TC-2004) |
| FR-190-AC-44 | In FR-190-AC-12's work-limited run, the `reset` entry is `{operation, status: "uncovered", reason: "undetermined", stopped_by}`, `stopped_by` a `limit-reached` cause naming that limit, its value and its setting, with no `limit`, `value` or `setting` member beside `stopped_by`. | Test (TC-2004) |
| FR-190-AC-45 | FR-190-AC-15's run with an exploration limit too small for the coverage exploration to finish writes the `by` 6 partition entry `uncovered` with `reason` `undetermined`, `bounds` `[]` and `stopped_by` a `limit-reached` cause naming that limit, its value and its setting; the limit may be `max_states` under `explore.states` or `max_transitions` under `explore.transitions`; the partition's own `value` member stays `{"type": "integer", "value": "6"}`. | Test (TC-1600) |
| FR-190-AC-47 | A caller-cancelled model-based-test command returns a cancellation error and writes no result record; it does not settle as a record with `result` `incomplete` or a `stopped_by` cancellation cause. | Test (TC-1600) |
| FR-190-AC-46 | FR-190-AC-17's model with `max_value_bits` 10 and `max_cases` 1 reports `big` `uncovered`, `reason` `not-generated`, with `enabled_at` `{"initial_state": 0, "prefix": [A, A, A]}`, `A` the FR-181 transition identity of `add` with argument `{"type": "integer", "value": "100"}`: three `add` of 100 is the only invocation prefix of length 3 that reaches `value >= 300`. | Test (TC-2004) |
| FR-190-AC-48 | A direct request with a string `clause` resolves only a clause declared by the checked package; an exact FR-322 `NodeId` object selects a dependency clause or operation frame in the selected dependency closure. An object with an unknown identity, outside-closure package, or identity that is not an eligible clause or operation frame refuses `invalid_runtime_input`/`invalid-value` naming `clause`; an absent `clause` refuses `invalid_runtime_input`/`missing-member` naming `clause`. | Test |
| FR-190-AC-49 | Exercise each quantity-domain case through both a direct request and an equivalent bounded plan step. For the unit `u` whose `min` and `max` constraints are `1` and `3`, and a generated member `q` typed by `u` (an unbounded exact rational carrier with distinct unit bounds), with quantity root `{node: Q, path: [0]}` where `Q` is the clause's FR-322 `NodeId`, both omission and a valid `max_value_bits` of `8` produce the same preparation refusal `unsupported_construct`/`expression-form`, with a typed diagnostic carrying `Q` and `[0]`, before a case; no FR-190 record, cases or provenance is returned. A `max_value_bits` of another JSON kind or outside 1 to 64 refuses `wrong-value-kind` or `invalid-value` before sizeability. The same precedence and no-record outcome apply when the unsizeable class S root is an operation result (with its model `NodeId` and operation-result path); `String` is not exempt. The equivalent plan step settles `unsupported` with the package refusal carrying the same diagnostic and root identity, with no tester record. A plan with that unsupported step and a separate supported `Integer` step, and a valid bound of `8`, keeps the unsupported step's typed refusal and has the Integer step consume the bound. Test a missing bound on a separate Integer-only step, which refuses `invalid_runtime_input`/`missing-member` naming `max_value_bits` and the Integer root; no mixed-plan missing-bound step outcome is inferred. With no unsupported root and no supported consumer, a valid supplied bound is `unknown-member`. A unit `p` with equal `min` and `max` `2` is class D; with the unit-correct passing clause `q = 2 p`, the exact generated quantity magnitude is `2 p` and the request settles `tested` without a bound. `Quantity<m, Int[1, 3]>` over the finite `Int` carrier is a finite `Quantity<U,C>` with exact magnitudes `{1 m, 2 m, 3 m}`; under a passing `true` clause, verify the domain contains exactly those three magnitudes and the lower- and upper-endpoint partitions have values `1 m` and `3 m`, without a bound. A quantity value supplied in an admitted initial-state snapshot is not generated and requires no bound. In a successful result record used to prove bound isolation, a single-valued quantity and an unbounded Integer with `max_value_bits` `8` have exactly the Integer in `provenance.size_bounded`. | Test (TC-1600; TC-2046) |
| FR-190-AC-50 | A native refutation of an admitted precondition, postcondition or frame carries the concrete shrunk test trace, the exact clause and its failing disposition. Where the route admits explicitly selected FR-485 detail, it keeps that clause and disposition in the detailed result. A refuted record without a concrete counterexample is refused in either mode. | Test |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
