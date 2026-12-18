---
id: FR-146
title: "Check total pure functions and recursion"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-033
    type: references
  - target: ix://agent-ix/filament-specification/AD-005
    type: references
  - target: ix://agent-ix/filament-specification/FR-044
    type: references
  - target: ix://agent-ix/filament-specification/FR-145
    type: references
  - target: ix://agent-ix/filament-specification/FR-143
    type: references
  - target: ix://agent-ix/filament-specification/FR-144
    type: references
  - target: ix://agent-ix/filament-specification/FR-440
    type: references
  - target: ix://agent-ix/filament-specification/FR-460
    type: references
  - target: ix://agent-ix/filament-specification/FR-151
    type: references
---

# FR-146: Check total pure functions and recursion

## Description

When admitting a function declaration, the checker SHALL establish typed
purity, total definedness and a well-founded termination argument for every
reachable call cycle.

## Inputs

Function declarations, parameter/result types, call graph, effects declaration,
termination measure and selected type/model closure.

## Outputs

Checked callable identities or located type, effect, definedness or termination
refusals.

## Behavior

Functions may return any complete-V1 value type. Calls bind exact declaration
identity, arity and ordered arguments. Recursion uses a declared well-founded
measure proven to decrease on every cycle. Reflection, mutation, I/O and ambient
lookups are prohibited. Runtime fuel exhaustion remains incomplete.

## Termination and totality contract

The checker constructs a declaration-identity call graph and checks each
strongly connected component. An acyclic component needs no termination
measure. Every recursive component declares one shared lexicographically
ordered tuple whose elements are nonnegative mathematical integers, finite
collection cardinalities or strict-subvalue depths. Each recursive edge must
prove that the substituted callee tuple is lexicographically smaller than the
caller's tuple; this rule also applies across mutual recursion.

Totality is path-sensitive: every conditional path must return the declared
result, and each partial operation must have a proved precondition. Every `if`
has an `else`, so `if` exhaustiveness is structural. The Complete-V1
expression grammar's only pattern-matching form is `case` over a declared
`union`; its exhaustiveness is the proved obligation below. Purity and typing
are checked before
reachability, so an unreachable impure or ill-typed branch is still rejected.
Evaluation fuel is an execution resource rather than a semantic termination
argument: exhausting it returns `incomplete`, never a value or a proof of
nontermination.

## Case exhaustiveness

A `case` expression names a scrutinee expression and one or more `case-arm`
entries, each naming a member of exactly one declared `union`. An arm's name
resolves against the scrutinee's declared union, so a bare member name names
that union's member and a `U::m` spelling names the same member explicitly.
The checker resolves the scrutinee's static type to its declared union `U` and
checks each arm's member against `U` exactly as a union value construction is
checked under FR-143, then checks the following obligations in this order,
reporting the first failure: `duplicate-arm` (two arms name the same member of
`U`); `unknown-member` (an arm's name does not resolve to a member
of `U`); `arm-arity` (an arm's bound-identifier count differs from its named
member's declared payload arity); then `missing-arm` (the arm set is a strict
subset of `U`'s declared member set). A failure is
`refused { code: undefined_expression, cause: unproved-exhaustiveness }`,
naming `U`'s declaration identity, the case
expression's arm set and the failed obligation. `undefined_expression` is the
FR-271 code for unproved definedness, and `unproved-exhaustiveness` is its
catalogued cause for case-arm coverage, exactly as `unproved-decrease` is its
catalogued cause for termination.

An admitted `case` evaluates its scrutinee first. A scrutinee outcome that is
undefined, refused or incomplete is the `case` expression's outcome, and no arm
is evaluated. Otherwise the `case` evaluates the arm whose member matches the
scrutinee value's active member, binds that member's payload positionally to
the arm's bound identifiers exactly as a union value's payload is read under
FR-143, and evaluates that arm's body, whose outcome is the `case`
expression's outcome. Selecting the arm and binding its payload make no
`filament.value.accounting/v2` charge: a `case` charges exactly its scrutinee's
charges and then its selected arm body's charges, and an unselected arm body
is neither evaluated nor charged.

## Case result type

A `case` expression is checked in this order, and only its first refusal is
reported:

1. **Scrutinee.** The scrutinee is typed and its static type resolved to its
   declared union `U`. A scrutinee refusal, including a scrutinee whose type
   is not a declared union (`refused { code: ill_typed, cause: type-mismatch }`),
   is the `case`'s refusal, and no arm is checked.
2. **Arm bodies.** In source arm order, each arm whose name resolves to a
   member of `U` and whose bound-identifier count equals that member's
   payload arity has its binders typed from the member's payload types, and
   its body is checked against the result type below. The first failing arm
   body is the `case`'s refusal. An arm whose name does not resolve to a
   member of `U`, or whose bound-identifier count differs from the member's
   payload arity, has untyped binders; its body is not checked, and that arm
   is reported only through its exhaustiveness obligation.
3. **Exhaustiveness.** The obligations of "Case exhaustiveness" run in their
   order over the arm names and counts alone.

The result type is decided as follows:

1. **Expected type.** When the `case` stands where its position supplies a
   unique expected type — a declared field, parameter, function result or
   `let` annotation, a `convert` target, the element of an enclosing
   collection literal, the other operand of `=` or `!=`, or an arm body or
   `if` branch whose own expected type is unique — that type is the result
   type, and each arm body is checked against it exactly as an expression
   standing directly in that position is checked.
2. **Inferred type.** Otherwise each arm body's type is inferred. When every
   arm body has the same type, that type is the result type. When every arm
   body's type is `Integer` or an `Int[..]` type, the result type is
   `Integer`. Otherwise the first arm body, in source arm order, whose type is
   neither the first arm body's type nor, when the first arm body's type is
   `Integer` or `Int[..]`, an `Integer` or `Int[..]` type, is
   `refused { code: ill_typed, cause: type-mismatch }`. An arm body that has
   no type without an expected type, such as a collection literal or the
   `absent` Option literal (FR-143), is refused by its own rule (`ill_typed`,
   cause `ambiguous-literal`).

The arm bodies are checked in source arm order, which is independent of the
member declaration order a checked package lowers the arms in (FR-440).

## Calls, measures and definedness facts

Functions are first order. A function is not a value, and a call names a
`function` declaration or FR-307 export by its exact identity, so the call graph
is static. The graph includes calls inside `let`, `if`, collection binders, fold
steps and measure expressions, and, under `filament.model.complete/v1`, the FR-151
dispatch edges from the declaration containing a dispatched call to every
candidate `operation-body` and every clause of every candidate's effective
precondition. Operation bodies and contract clauses have no `decreases` form, so
a strongly connected component containing a dispatch edge is refused at link
time as `refused { code: invalid_package, cause: definition-cycle }`. A call to a reserved `filament::value::...`
intrinsic is not a call-graph edge. A function declaration is
`function f using V (p: T, ...): R pure [decreases(m)] { body }`, where `V` is
the declared value-profile alias.

Only a function in a recursive strongly connected component of the call graph,
including a function that calls itself, needs `decreases`. A non-recursive
function needs no measure. A measure supplied on a non-recursive function is
still type checked and imposes no obligation.

`decreases(m)` supplies the measure. `m` is either one measure element or a call
of a declared `tuple` whose arguments are measure elements, and a one-element
measure is a one-tuple. A measure element is exactly one of: an *integer
element*, a parameter of `Integer` or `Int[..]` type; a *cardinality element*,
`size(p)` for a parameter `p` of a `Sequence`, `Set`, `Bag` or `OrderedSet`
type, bounded or unbounded, ordered by its FR-144 bound count (occurrences for
a sequence or bag, members for a set or ordered set); or a *structural
element*, a parameter of a recursive record type ordered by strict
containment. Any other expression in a measure is a `measure-kind` failure,
including `size(e)` whose operand `e` is not a parameter, such as a field
projection `size(b.items)`.

Every function in one strongly connected component declares a measure. The
checker checks each component's obligations in this order and reports the first
failure: `missing-measure` (a function omits `decreases`); `measure-arity`
(arities differ); `measure-kind` (a position is not a measure element or the
element kinds at one position differ); `nonnegative` (an integer element's
parameter type has a lower bound below zero, so `Integer` never qualifies);
then `decrease` for each recursive call edge. A cardinality element is a
natural number, so it carries no `nonnegative` obligation. For an edge, let `a`
be the call argument bound to the callee's element parameter at position `i`,
and `p` the caller's element parameter at position `i`. Position `i` is *equal* when `a` is
exactly `p`. It is *strictly smaller* when:

- for an integer element, `a` is `p - k` for an integer literal `k >= 1`;
- for a cardinality element, `a` is a *shrinking term* of `p`, or a shrinking
  term as the operand of a same-kind `convert<K<T>[min,max]>(...)` or
  `convert<K<T>>(...)` whose `K` and `T` are `p`'s kind and element type. A
  shrinking term is a removal filter, a one-occurrence removal or a tail of
  `p`.

  A *one-occurrence removal* is `removeOne(p, e)` (FR-145) for a stable path
  `e` with the membership fact `contains(p, e)` at that call site, for a `p` of
  any collection kind and any element type, including one with a float leaf,
  because `removeOne` and `contains` compare under the same FR-144 membership
  relation. By that fact `p` has an occurrence equal to `e`, `removeOne`
  drops exactly one occurrence, and the result's bound count is `size(p) - 1`.

  A *tail* is `dropFirst(p)` (FR-145) for a `p` of `Sequence` or `OrderedSet`
  kind with a fact at that call site that `size(p) >= 1`: the `size(p)`
  interval, from the declared bound, a comparison fact or the membership fact
  `contains(p, v)`, excludes `0`. The first occurrence exists and is dropped,
  so the result's bound count is `size(p) - 1`. A `dropFirst` without that
  fact, or of a `Set` or `Bag`, is not a tail (the latter is an FR-145 typing
  refusal).

  A *removal filter* is `filter(x in p: q)` with a stable path `e` in which the
  binder `x` does not occur, the membership fact `contains(p, e)` at that call
  site, and a predicate `q` of one of these shapes:
  - `x != e`, `e != x` or `not (x = e)`, when `p`'s element type admits FR-149
    `=` and contains no `Float32` or `Float64` leaf, so that `=` is exactly
    the FR-144 collection membership relation;
  - `not filament::value::ieee::bitIdentical(x, e)` or
    `not filament::value::ieee::bitIdentical(e, x)`, when `p`'s element type is
    `Float32` or `Float64`, whose membership relation is FR-148 bit identity;
  - `not contains(d, x)`, for any element type, where `d` is a stable
    collection path whose element type is `p`'s and the membership fact
    `contains(d, e)` also holds at that call site.

  Each shape is false exactly for the occurrences of `p` that are members
  equal to `e` under the FR-144 collection membership relation (for the last
  shape, at least those), so the filter drops every such occurrence, and the
  membership fact `contains(p, e)` proves at least one exists. The result's
  bound count is therefore at most `size(p) - 1`. A removal filter drops every
  occurrence equal to `e`, so a walk that must process each duplicate of a
  `Sequence` or `Bag` one occurrence at a time uses `removeOne` or `dropFirst`,
  which keep the other duplicates. A same-kind conversion has
  empty loss and keeps that count, and its target bound is checked at run time
  as FR-145 states. A predicate `x != e` over an element type with a float
  leaf is not a removal filter, because its FR-148 `numericEqual` reading
  differs from bit identity at NaN and signed zero, so it does not prove that
  the member equal to `e` is dropped;
- for a structural element, `a` is a nonempty projection path from `p`, whose
  each step is a field projection `.f`, or `value(q)` of an `Option` path `q`
  whose `present(q)` is a guard fact at that call site; for example
  `value(n.next)` under `present(n.next)` is a strict subvalue of `n`.

The edge decreases when some position is strictly smaller and every earlier
position is equal. The call argument `p - k` must still meet its parameter type
under the ordinary range obligation below. A failure is
`refused { code: undefined_expression, cause: unproved-decrease }`, naming the
component cycle, the call edge and the failed obligation. `undefined_expression`
is the FR-271 code for unproved definedness, and `unproved-decrease` is its
catalogued cause for termination.

## Accepted proof forms

Definedness and range proofs use exactly the
[state semantics](../../../proposals/state-core/state-semantics.md) section 4
guard facts and section 6 interval discharge, closed as follows. A producer
admits nothing that these rules do not prove and refuses nothing that they do.

A *stable path* is a parameter or `let` name, or `self` inside a
`filament.model.complete/v1` invariant, state constraint (FR-382), precondition,
postcondition or `operation-body` block, followed by zero or more field projections and proved
`value(q)` steps. When discharging an FR-151 refinement obligation, a projection
`self.f` onto a redefining field or the field it redefines has the declared
facts of the redefined parent member being refined, not the redefining type. The facts are:

1. **Declared facts.** Each integer stable path has its declared type's
   interval, and `size(c)` for a stable collection path `c` has the declared
   cardinality bound `[min, max]`.
2. **Presence facts.** `present(q)` for a stable path `q` yields that fact on
   its true outcome and its negation on its false outcome.
3. **Comparison facts.** `x op k` or `k op x`, where `x` is an integer stable
   path or `size(c)`, `k` is an integer literal (optionally negated) and `op` is
   `=`, `!=`, `<`, `<=`, `>` or `>=`, intersects `x`'s interval on each outcome.
   `!=` removes `k` only when `k` is an endpoint of the interval, and `x != 0`
   also records a nonzero fact for `x`. A comparison of two non-literal
   operands yields no fact other than the difference fact of item 7.
4. **Membership facts.** `contains(c, v)`, where `c` is a stable collection
   or map path and `v` is a stable path or a scalar literal (an integer
   literal, optionally negated, or a Boolean, text, decimal, IEEE or
   enumeration-member literal), yields the membership fact `contains(c, v)`
   on its true outcome, and on that outcome intersects `size(c)`'s interval
   with `[1, +inf)`. Its false outcome yields no fact. A membership fact names
   its key by the stable path at its observation, or, for a literal, by the
   literal's value as checked against the map's key type or the collection's
   element type. A literal key is a value fixed in the source, so it is as
   stable as a path and is recorded the same way.
5. **Propagation.** Facts flow into the `then` and `else` branches of `if`,
   the right operand of `and`, `or` and `implies` by the state-semantics rules,
   through `not` by exchanging outcomes, and through `let` aliases. At a join
   only facts valid on every alternative remain.
6. **Precondition facts.** A postcondition `Q` of operation `m` on context
   type `T` begins its definedness walk with the conjunction of the facts on
   the true outcome of every precondition clause of the same operation
   declaration on the same context declaration `T`, in any source order, when
   `m` neither redefines another operation nor is redefined by one (FR-151).
   Such an `m` has the effective precondition `eff(m) = own(m)`, and its
   postcondition is required only where `eff(m)` held in the pre observation,
   so each fact of `own(m)` holds wherever `Q` is evaluated against a
   satisfied precondition. A member of a redefinition family has
   `eff(m) = own(m) or eff(r)`, so its own precondition need not hold where
   its postcondition is required, and no fact transfers into it. In the
   conjunction, the interval facts of one key intersect and, for one ordered
   pair, the difference bound with the smaller `c` (item 7) is kept and, for
   one unordered pair, the sum bounds with the smaller upper and the larger
   lower end (item 8) are kept; a
   conjunction with an empty intersection, or a precondition whose true
   outcome is unreachable, transfers nothing. Only a fact keyed on a stable
   path rooted at `self` or at an operation parameter transfers, keyed in `Q`
   on the same path under the `pre` observation (a precondition reads the pre
   state, so a transferred fact matches a `pre(e)` read in `Q` and never a
   post-state read). A fact keyed on a quantifier or comprehension binder of
   the precondition does not transfer, and a `let` that aliases a stable path
   keys its facts on the aliased path. No fact transfers into an invariant, a
   state constraint, another precondition, a postcondition of another
   operation or a postcondition naming the operation through a subtype or
   supertype of `T`, and a domain package's kept `requires` clause gives none.
   A transferred fact adds no node, obligation record or requirement record.
7. **Difference facts.** An ordering `x op y`, `op` one of `<`, `<=`, `>` or
   `>=`, where `x` and `y` are each an integer stable path and neither is an
   integer literal, records one difference bound `u - v <= c` on each outcome:
   the true outcome of `x <= y` records `x - y <= 0`, of `x < y` records
   `x - y <= -1`, of `x >= y` records `y - x <= 0`, and of `x > y` records
   `y - x <= -1`; a false outcome records the bound of the negated ordering.
   Two bounds on one ordered pair on one path keep the smaller `c`, and a join
   keeps only a bound present on every alternative, with the larger `c`. A
   difference fact is used only by a binary `-` node whose operands, ignoring
   parentheses, are the two paths of a recorded bound (below). `=` or `!=`
   between two non-literal operands, an ordering with an operand that is an
   arithmetic node, call, `size` or any other non-path form (other than the
   two-path term against a literal of item 8), and a transitive
   chain (`a <= b` and `b <= c` say nothing of `c - a`) yield no fact, and a
   difference bound refines no `+`, `*` or unary `-` node and no difference written
   `-b + a`. Difference facts apply wherever this definedness check runs: in a
   function body, in a state clause's own guards and in transferred
   precondition facts.
8. **Two-path term facts.** A comparison `t op k` or `k op t`, where `k` is an
   integer literal (optionally negated), `op` is `=`, `<`, `<=`, `>` or `>=`,
   and `t` is, ignoring parentheses,
   one binary `+` or `-` node whose operands are integer stable paths `u` and
   `v` that are not the same (observation, path), records a bound on that term:
   - for `t = u - v`, the difference bounds of item 7 over the ordered pair
     `(u, v)`: the true outcome of `u - v <= k` records `u - v <= k`, of
     `u - v < k` records `u - v <= k - 1`, of `u - v >= k` records
     `v - u <= -k`, of `u - v > k` records `v - u <= -k - 1`, and of
     `u - v = k` records both `u - v <= k` and `v - u <= -k`;
   - for `t = u + v`, a sum bound over the unordered pair `{u, v}`: the true
     outcome of `u + v <= k` records the upper end `u + v <= k`, of
     `u + v < k` the upper end `k - 1`, of `u + v >= k` the lower end
     `u + v >= k`, of `u + v > k` the lower end `k + 1`, and of `u + v = k`
     both ends `k`.
   A false outcome records the bound of the negated ordering; the false outcome
   of `=` records nothing. Two upper sum ends on one pair on one path keep the
   smaller and two lower ends the larger, and a join keeps only an end present on
   every alternative, the weaker of them. A sum bound is used only by a binary
   `+` node whose operands, ignoring parentheses, are
   the two paths of the bound in either order (below); a difference bound
   recorded here is used exactly as item 7's. A comparison of one stable path
   `u` shifted by a literal `k1` against a literal `k`, with `op` any item-3
   operator including `!=`, is the comparison fact of item 3 on `u` with the
   literal moved across: `u + k1 op k` and `k1 + u op k` are `u op k - k1`,
   `u - k1 op k` is `u op k + k1`, and `k1 - u op k` is `u op' k1 - k` with
   `op'` the mirrored ordering (`<` and `>` exchanged, `<=` and `>=`
   exchanged, `=` and `!=` unchanged); so `x + 1 != 10` over `x: Int[0, 9]`
   removes the endpoint `9`. `u + v != k` and `u - v != k` record nothing.
   Each path of a bound in items 7 and 8 is keyed by its (observation, path),
   and a bound is used only by a node whose operands are the same two
   (observation, path) keys, so `self.x + pre(self.x) <= 9` bounds that node
   and not `self.x + self.x` or `pre(self.x) + pre(self.x)`. Items 7 and 8
   read an operand `convert<Integer>(p)` of an integer stable path `p` as `p`,
   both where a bound is recorded and where it is used, because the
   conversion preserves the value. A term of three or more operands, a term
   repeating one key (`u + u`), a term with a non-literal coefficient or a
   product, a term whose operand is a call, `size` or any other non-path
   form, and a two-path term compared with a non-literal operand (such as
   `amount + 0 <= self.balance`) yield no fact. Bounds do not combine:
   `u + v <= 9` with `v >= 2` says nothing of `u`, and `u + v <= 9` with
   `v + w <= 9` says nothing of `u + w`. Two-path term facts apply wherever
   this definedness check runs, as item 7's do, including precondition facts
   transferred by item 6: a precondition `self.balance + amount <= 100`
   bounds the postcondition node `pre(self.balance) + amount`.

The interval of an integer expression is computed over mathematical integers:
a literal is its point; a stable path is its refined interval; `+`, `-`, `*`
and unary `-` are exact interval arithmetic on their operand intervals; and
every other integer form, such as a call, division, `count`, `sum` or `fold`,
has its declared result type's interval. A binary `-` node `a - b` whose
operands are the paths `u` and `v` of a recorded difference bound has the exact
interval difference intersected with that bound: `u - v <= c` caps its upper
end at `c`, and `v - u <= c` raises its lower end to `-c`. The refined interval
is the node's wherever it stands, so an enclosing arithmetic node is computed
from it. A binary `+` node `a + b` whose operands are the paths `u` and `v` of
a recorded sum bound, in either order, has the exact interval sum intersected
with that bound: an upper end `c` caps its upper end at `c` and a lower end
`c` raises its lower end to `c`. So under `x + y <= 9`, with `x` and `y` of
type `Int[0, 9]`, the node `x + y` has the interval `[0, 9]`, not `[0, 18]`.
No other reasoning is admitted.

These two fact forms are what lets a postcondition such as
`self.balance = pre(self.balance) - amount`, over `balance: Int[0, 100]` and a
parameter `amount: Int[0, 100]` under the precondition
`amount <= self.balance`, check: the transferred bound
`amount - self.balance <= 0` at the pre observation gives
`pre(self.balance) - amount` the interval `[0, 100]`. They are closed so that
every producer proves exactly the same obligations: an unproved range
obligation is `refused { code: undefined_expression, cause: unproved-range }`
at the arithmetic node, and evaluation outside the precondition, which no
static fact covers, refuses at the node's checked narrowing as FR-149 states
rather than clamping, wrapping or widening the value.

A `Rational[..]` expression has a numerator interval `N` and a positive
denominator interval `D`, both over mathematical integers, and never a value
interval. A literal `rational(n,d)` has the points of its normalized `n/d`; a
stable path has its declared `[n1,n2]` and `[d1,d2]`; an `Integer` or `Int[..]`
operand of a rational `/` (`filament.op.rational.div`, which promotes it
exactly to `n/1` under FR-149) has its integer interval over `[1,1]`; and every other
rational form, such as a call, `sum`, `fold` or `convert`, has its declared
result type's intervals. When every operand of `+`, `-`, `*`, `/` or unary `-`
has point intervals and the divisor point is nonzero, the result has the points
of its exact normalized value. Otherwise, for operands `a/b` in (`Na`, `Da`) and
`c/d` in (`Nc`, `Dc`), the raw intervals are exact interval arithmetic:
`Na×Dc + Nc×Da` or `Na×Dc - Nc×Da` over `Da×Dc` for `+` and `-`; `Na×Nc` over
`Da×Dc` for `*`; `-Na` over `Da` for unary `-`; and for `/` the numerator
`Na×Dc` when `Nc` is positive, `-(Na×Dc)` when `Nc` is negative and their hull
otherwise, over `Da×M`, where `M` is the magnitude interval of `Nc` with zero
removed exactly: `[min|Nc|, max|Nc|]` when `Nc` excludes zero and
`[1, max|Nc|]` when it contains zero. The normalized result intervals follow
from the raw `[l,h]` over `[p,q]`: the numerator is `[1,h]` when `l > 0`,
`[l,-1]` when `h < 0` and `[l,h]` otherwise, and the denominator is `[1,1]` when
`l = h = 0` and `[1,q]` otherwise. A `/` whose divisor interval `Nc` contains
zero first requires the nonzero obligation below; without it the quotient is
`refused { code: undefined_expression, cause: unproved-nonzero }` and has no
interval, never an infinite, clamped or approximated one. A rational range
obligation holds when the normalized numerator interval lies inside `[n1,n2]`
and the denominator interval inside `[d1,d2]` of the required type; it is the
obligation of an FR-149 rational narrowing (`filament.op.rational.narrow`), as the
range obligation is of a range narrowing (`filament.op.numeric.narrow`), and
neither narrowing ever rounds. A
comparison `x != rational(0,1)` or `rational(0,1) != x` for a rational stable
path `x` records a nonzero fact for `x` on its true outcome, and `=` on its
false outcome; no other rational comparison yields a fact.

A `Decimal[..]` divisor satisfies the nonzero obligation only as a
`decimal(c,s)` literal with `c != 0`. A quantity divisor satisfies it only as
a quantity literal `n u` whose reduced magnitude `n` is nonzero, written as an
integer, a decimal (`0.5 s`, `1.50 s`) or a `rational(n,d)` magnitude,
including a negative `rational(-n,d)`; a decimal magnitude is its exact
rational value, so `1.50` is `3/2` and `0.0` is zero. The literal is a nonzero
fact for that division, whatever the dividend. A unary minus is not part of a
quantity literal: `-1 s` is the unary `-` applied to the literal `1 s`, a
quantity negation (FR-142 "Quantity negation"), never a literal. A negation of a
nonzero quantity literal, `-(n u)` with `n` nonzero however the source spells the unary minus over the literal, and a negation of
such a negation to any depth, is itself a nonzero fact for that division,
because negation is exact and preserves zero-ness, so `d / -1 s` and
`d / -(3 ms)` are admitted and `d / -(0 s)` is `unproved-nonzero`. A negation of
any other quantity, including a parameter, a `let` name or a call, has no
nonzero proof form. The negative divisor `-1 s` is the exact quantity `-1 s`,
equal to `rational(-1,1) s`. The quotient is FR-142's division: each operand is taken in the
canonical root of its unit, the divisor's composed scale applied exactly (`3 ms`
with `ms` of scale `1/1000` over `s` is `3/1000 s`), the dimension exponents
subtract with zero exponents removed, and the result unit is the compound unit
over those root units, the dimensionless unit when every exponent cancels. A
quantity is typed `Quantity<u>` (FR-142 "Quantity type reference"), an exact
rational magnitude in unit `u` with no bound on the magnitude, so the quotient
has an exact rational magnitude over the whole rational domain and the division
carries no range obligation: its only definedness obligation is the nonzero
one. A quantity negation is total and carries no obligation: it is exact and
unit-preserving over the whole rational domain of the magnitude. Every other quantity divisor,
including a parameter, a `let` name bound to a literal, a call, a conversion,
or a product or quotient of quantities, has no nonzero proof form whatever
guard encloses it, and a quantity literal divisor of zero magnitude (`0 s`,
`rational(0,1) s`, `0.0 s`) fails the obligation; either division is
`refused { code: undefined_expression, cause: unproved-nonzero }` at the
division. Only direct kernel evaluation decides a zero non-literal quantity
divisor, as the FR-142 undefined outcome.

The obligations are discharged as follows. A range obligation holds when the
expression's interval lies inside the required type's interval. A nonzero
obligation holds when the operand's interval excludes zero or the operand is a
stable path with a nonzero fact. A presence obligation for `value(q)` holds when
`q` is a stable path with a `present(q)` fact; a compound `q` must first be
bound with `let`. A `reduce` obligation holds when the operand's `size`
interval, from its declared bound or a comparison fact on its stable path, has
minimum at least one.

The partial operations are closed, each with its `undefined_expression` cause:
a divisor that may be zero in FR-140, FR-142, FR-044 or FR-147
(`unproved-nonzero`); a zero base with a negative integer exponent, whose base
carries the nonzero obligation (`unproved-nonzero`); `value(e)` without a proved
`present(e)` (`unproved-presence`); `reduce` without a proved `size(c) >= 1`
under FR-145 (`unproved-range`); an FR-149 range or rational narrowing whose
converted value is not proved a member of its target type (`unproved-range`);
an FR-144 index `c[i]` of a sequence, ordered set or map without a proved index
obligation (`unproved-presence`). An index obligation holds when `c` is a stable
path and `i` is an integer literal or a stable path whose interval, from its
type and the interval facts on `i`, lies inside `[0, m - 1]`, where `m` is the
minimum of `size(c)`'s interval (from the declared bound and the comparison
facts on `size(c)`), or, for a map, when a membership fact `contains(c, j)`
holds whose key is `i`: `i` and `j` the same stable path at the same
observation, or `i` and `j` scalar literals whose values, checked against the
map's key type, are the same key under FR-144's map key identity (so
`contains(m, 1)` proves `m[1]`, and proves neither `m[2]` nor `m[k]` for a
path `k`); a compound `c` or `i` must first be bound with `let`.
Each obligation applies on a path
that can execute, and an unproved one is
`refused { code: undefined_expression, cause: ... }` at that operation when the
body is linked.

An FR-148 IEEE-to-`Rational[..]` conversion carries no body obligation. The
FR-044 exception exempts it from static domain proof, and FR-148 decides it at
evaluation within the enclosing `evaluation.span`: a NaN or infinite operand is
undefined, and a finite non-member is
`refused { code: ieee_rational_out_of_domain, cause: outside-domain }`. Both are
evaluation outcomes that propagate; neither refuses linking. An FR-478
text-to-number conversion likewise carries no body obligation. At evaluation,
text that is not a number for its target is undefined. A number outside an
integer, decimal or rational target is
`refused { code: integer_out_of_domain | decimal_out_of_domain | rational_out_of_domain, cause: outside-domain }`.
A decimal rounding step under strict `exact` is
`refused { code: inexact_decimal, cause: nonzero-discarded-digit }`, and an
IEEE rounding under strict `exact` is
`refused { code: ieee_not_exact, cause: rounding-required }`.

`deref(r)` is not a partial operation of a function body. It requires `r` to
have type `Reference<T>`; an optional reference is first unwrapped with
`value`, whose presence obligation applies. Target existence is a runtime
snapshot-closure input requirement that linking records, as the state semantics
states, and a target missing from a declared-complete universe is
`refused { code: dangling_reference, cause: absent-target-in-complete-population }`
during input validation.

Runtime refusals named by FR-140, FR-142, FR-144 and FR-148 (membership, strict
`exact`, cardinality bound, NaN payload and rational domain) are typed
outcomes. They propagate and do not make a function partial. FR-044 still owns
the static integer and rational result-bound obligations.

Purity, name resolution and typing are checked first, at the offending
expression, even in an unreachable branch. Complete V1 has no source form for
I/O, mutation, reflection or ambient lookup. In a function body, a qualified
call whose name resolves to a declaration other than a checked pure `function`,
tuple constructor or reserved intrinsic, such as a model operation, predicate or
clause, is `refused { code: ill_typed, cause: operator-ineligible }`. A call
whose name resolves to no declaration, such as an undeclared host operation, is
`refused { code: missing_declaration, cause: missing-name }`. Two function
declarations with one name in one package are each
`refused { code: ambiguous_declaration, cause: ambiguous-name }`, listing both
declaration loci, whether or not either is called. Every other typing failure is
`refused { code: ill_typed }` with its FR-272 cause.

Checking is bounded as every stage is
([FR-460](../foundation/FR-460-bound-every-stage-by-resource-limits.md)): by
its node, preimage-byte and work limits, never by expression depth or nesting.
A checker declares those limits, with their published defaults, before
accepting the package; reaching one is `stage_limit_exceeded`, naming the
checking stage, the limit, its value, its setting
([FR-461](../foundation/FR-461-name-the-limit-value-and-setting.md)) and the
node that could not proceed. It is never an `ill_typed`, `undefined_expression`
or admission verdict, and a host stack exhaustion is never an outcome.

Each reached call emits the v2 `evaluation.call` event after its arguments are
evaluated left to right and before they are bound. Scalar work in the arguments
uses their enclosing `evaluation.span` events; there is no per-operation call
charge. Execution fuel is the `work_units` limit. Its exhaustion returns `incomplete`
with the complete v2 limit-denied stop descriptor for the first denied event:
fixed accounting identity, counter and configured bound, `accounting.work_units`
setting, consumed and attempted amounts, next charge, event kind and ordinals,
event location or route position, and the complete paid snapshot. The function's
static totality verdict is unchanged. Call nesting depth is not a counter, and
no call depth turns into an outcome (FR-460).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-146-AC-1 | A pure recursive function with a proven decreasing finite measure is admitted and evaluates its declared result. | Test (TC-191) |
| FR-146-AC-2 | A nondecreasing or unproved call cycle refuses with the cycle and failed obligation. | Test (TC-191) |
| FR-146-AC-3 | I/O, mutation, reflection, ambient access or wrong argument/result typing refuses even in an unreachable branch. | Test (TC-191) |
| FR-146-AC-4 | A mutually recursive component is admitted only when every substituted cycle edge decreases the shared lexicographic measure. | Test (TC-191) |
| FR-146-AC-5 | Exhausting execution fuel for an admitted function returns incomplete without changing the function's totality verdict. | Test (TC-191) |
| FR-146-AC-6 | Each reached call emits `evaluation.call` after argument evaluation and before binding; scalar argument work uses `evaluation.span`, with no function-specific event. An unproved partial-operation precondition refuses as `undefined_expression` while runtime typed refusals propagate. | Test (TC-191) |
| FR-146-AC-7 | A missing, mismatched or undecreasing measure in a recursive component is `undefined_expression` with cause `unproved-decrease`, a non-recursive function needs no measure, and a call to a non-function declaration or an undeclared name refuses with its named code. | Test (TC-191) |
| FR-146-AC-8 | Definedness and decrease proofs admit exactly the closed measure elements (integer, cardinality and structural), guard facts, interval rules and decrease forms, `deref` and IEEE-to-`Rational` conversion have no body obligation, a duplicate function name is `ambiguous_declaration`, and a checking limit exceeded is `stage_limit_exceeded` naming the limit, its value and its setting. | Test (TC-191) |
| FR-146-AC-9 | Rational `+`, `-`, `*`, `/` and unary `-` range proofs use exactly the numerator and denominator interval rules, a rational divisor whose numerator interval contains zero is `unproved-nonzero` without a nonzero fact, a quantity division by a quantity literal of nonzero magnitude (integer, decimal or `rational(n,d)`), or by the negation of such a literal, is admitted with FR-142's quotient unit and value and no range obligation, a quantity negation is admitted with no obligation, and every other quantity division in a linked body, including one by a zero-magnitude literal, is `unproved-nonzero`. | Test (TC-191) |
| FR-146-AC-10 | A `case` expression's arm set is checked against its scrutinee's declared union in order — `duplicate-arm`, `unknown-member`, `arm-arity`, `missing-arm` — and the first violated obligation is `undefined_expression` with cause `unproved-exhaustiveness`, naming the union, the arm set and the failed obligation. | Test (TC-264) |
| FR-146-AC-11 | An admitted `case` evaluates the arm matching the scrutinee's active member, binds its payload positionally to the arm's bound identifiers, and every arm's body is checked against the `case` expression's result type. | Test (TC-265) |
| FR-146-AC-12 | A `case` that is the body of a function declared `: Int[0..100]`, with arms `0` and a parameter `w: Int[0..9]`, has result type `Int[0..100]`; under an unannotated `let`, arms `r: Int[0..9]` and `w: Int[0..99]` infer `Integer`, and arms that are both `Text` parameters infer that `Text` type; arms `0` and `"none"` refuse `ill_typed`/`type-mismatch` at the `"none"` arm body, and arms `"none"` and `0` at the `0` arm body; and an arm body `sequence[]` with no expected type refuses `ill_typed`/`ambiguous-literal`. | Test (TC-398) |
| FR-146-AC-13 | A `case` charges its scrutinee's events and then only its selected arm body's events, with no event for arm selection or payload binding; an undefined scrutinee is the `case`'s outcome with no arm evaluated or charged; and a work limit equal to the scrutinee's and selected arm body's work units admits the `case` while one unit less returns `incomplete` with the complete v2 limit-denied event descriptor and paid snapshot. | Test (TC-399) |
| FR-146-AC-14 | A `case` whose scrutinee is an `Integer` and whose arms name unknown members is refused `ill_typed`/`type-mismatch` at the scrutinee only; a `case` with an ill-typed body in a resolved arm and a missing arm is refused `ill_typed`/`type-mismatch` at that body only; and a `case` whose `unknown-member` arm has an ill-typed body, or whose `arm-arity` arm's body uses an unbound identifier, is refused `undefined_expression`/`unproved-exhaustiveness` with that obligation only. | Test (TC-398) |
| FR-146-AC-15 | A recursive function measured by `decreases(size(s))` over a `Sequence`, `Set`, `Bag` or `OrderedSet` parameter `s` is admitted when each recursive call passes a removal filter of `s` (`x != e`, `e != x` or `not (x = e)` over an element type without a float leaf, `not filament::value::ieee::bitIdentical(x, e)` over a `Float32` or `Float64` element type, or `not contains(d, x)` under a further `contains(d, e)` fact, for a stable path `e`) under a `contains(s, e)` guard fact, or that filter inside a same-kind `convert`, and evaluates its declared result; passing `s` unchanged, a removal filter without the membership fact, a filter of any other predicate shape, or a removal of a non-stable `e` refuses `undefined_expression`/`unproved-decrease` with obligation `decrease`; `size` of a non-parameter operand, and one measure position holding a cardinality element in one function and an integer element in another of its component, refuse with obligation `measure-kind`; and a lexicographic tuple mixing cardinality and integer positions decreases by the earlier-equal rule. | Test (TC-191) |
| FR-146-AC-16 | A recursive function measured by `decreases(size(s))` over a `Sequence`, `Set`, `Bag` or `OrderedSet` parameter `s` is admitted when each recursive call passes `removeOne(s, e)` for a stable path `e` under a `contains(s, e)` guard fact, including over an element type with a float leaf, or passes `dropFirst(s)` for a `Sequence` or `OrderedSet` `s` under a fact that `size(s) >= 1` (a `size(s) > 0` comparison, a `contains(s, v)` fact or a declared minimum of at least `1`), or either inside a same-kind `convert`, and evaluates its declared result, so a duplicate-holding `Sequence` or `Bag` is walked one occurrence at a time; `removeOne(s, e)` without the membership fact, with a non-stable `e`, and `dropFirst(s)` without the size fact, refuse `undefined_expression`/`unproved-decrease` with obligation `decrease`. | Test (TC-191) |
| FR-146-AC-17 | Over an object type `Account` with `balance: Int[0, 100]` and an operation `withdraw(amount: Int[0, 100])` that redefines nothing and is redefined by nothing, with the precondition `amount <= self.balance`, the postcondition `self.balance = pre(self.balance) - amount` checks, with `pre(self.balance) - amount` typed `Int[0, 100]`, whatever the clauses' source order; without the precondition it is `undefined_expression`/`unproved-range` at `pre(self.balance) - amount`; with the precondition on a subtype's `withdraw` that redefines `Account/withdraw`, or on another operation, it is refused the same way, and no precondition fact enters an invariant or another precondition. | Test (TC-1360) |
| FR-146-AC-18 | The precondition bodies `amount < self.balance` (with the postcondition `self.balance = (pre(self.balance) - amount) - 1`), `self.balance >= amount` and `not (amount > self.balance)` each discharge the AC-17 postcondition; `amount = self.balance`, `amount + 0 <= self.balance`, `amount <= self.limit and self.limit <= self.balance`, and `amount <= self.balance or amount <= 5` each leave it `undefined_expression`/`unproved-range`; `self.balance + amount <= 100` discharges `pre(self.balance) + amount` in the postcondition `self.balance = pre(self.balance) + amount` while `self.balance + amount <= 101` leaves it `undefined_expression`/`unproved-range`; and in a function body `a <= b implies r = b - a` over `a`, `b`, `r` of `Int[0, 100]` checks. | Test (TC-1360) |
| FR-146-AC-19 | The rational interval rule is exact for positive products: with `a` and `b` of type `Rational[1, 9; 1, 9]`, `a * b` and `a * a` have raw numerator `[1, 81]` over raw denominator `[1, 81]` and normalized numerator `[1, 81]` and denominator `[1, 81]`, so a function returning either into `Rational[1, 81; 1, 81]` checks, while one returning it into `Rational[1, 80; 1, 81]` or `Rational[1, 81; 1, 80]` is `undefined_expression`/`unproved-range`; `a + b` has raw numerator `[2, 162]` over `[1, 81]` and checks into `Rational[1, 162; 1, 81]` but not into `Rational[1, 161; 1, 81]`. No other range rule, and no widening of the required numerator or denominator, is needed or applied. | Test (TC-1403) |
| FR-146-AC-20 | With `m: Map<Int[0, 9], Integer>[0, 3]`, the bodies `if contains(m, 1) then m[1] else -1` and `if not contains(m, 1) then -1 else m[1]` are admitted, and so is `if contains(m, k) then m[k] else -1` for a parameter `k: Int[0, 9]`; `if contains(m, 1) then m[2] else -1`, `if contains(m, 1) then m[k] else -1`, `if contains(m, k) then m[1] else -1`, `if contains(m, 1) then -1 else m[1]` and an unguarded `m[1]` are each `undefined_expression`/`unproved-presence` at the index. | Test (TC-2064) |
| FR-146-AC-21 | With `function narrow using V(x: Int[0, 9]): Integer pure { x }` and parameters `x`, `y` of type `Int[0, 9]`, the bodies `if x + y <= 9 then narrow(x + y) else 0`, `if 9 >= y + x then narrow(x + y) else 0`, `if x + y < 10 then narrow((x) + (y)) else 0`, `if x + y > 9 then 0 else narrow(x + y)` and `if x - y >= 0 then narrow(x - y) else 0` are admitted; `if x + y <= 10 then narrow(x + y) else 0`, `if x + y <= 9 then narrow(x + y + 1) else 0`, `if x + y != 10 then narrow(x + y) else 0` and an unguarded `narrow(x + y)` are each `undefined_expression`/`unproved-range` at the argument; with a third parameter `z: Int[0, 9]`, `if x + y + z <= 9 then narrow(x + y + z) else 0` and `if x + y <= 9 and y >= 2 then narrow(x + 2) else 0` are each `unproved-range` at the argument, and `if x + 1 <= 9 then narrow(x + 1) else 0` is admitted. | Test (TC-2064) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
