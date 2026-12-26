---
id: FR-370
title: "Checked-package temporal clause body and temporal operation identities"
type: FR
relationships:
  - target: ix://agent-ix/filament-spec-language/FR-336
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-048
    type: references
  - target: ix://agent-ix/filament-specification/FR-090
    type: references
  - target: ix://agent-ix/filament-specification/FR-362
    type: references
  - target: ix://agent-ix/filament-specification/FR-367
    type: references
  - target: ix://agent-ix/filament-specification/FR-047
    type: references
  - target: ix://agent-ix/filament-specification/FR-250
    type: references
  - target: ix://agent-ix/filament-specification/FR-255
    type: references
  - target: ix://agent-ix/filament-specification/FR-272
    type: references
  - target: ix://agent-ix/filament-specification/FR-342
    type: references
  - target: ix://agent-ix/filament-specification/FR-481
    type: references
  - target: ix://agent-ix/filament-specification/FR-464
    type: references
  - target: ix://agent-ix/filament-specification/FR-466
    type: references
  - target: ix://agent-ix/filament-specification/FR-414
    type: references
  - target: ix://agent-ix/filament-specification/FR-402
    type: references
  - target: ix://agent-ix/filament-specification/FR-778
    type: references
  - target: ix://agent-ix/filament-specification/FR-640
    type: references
---

# FR-370: Checked-package temporal clause body and temporal operation identities

## Description

When a `filament.checked-semantic-graph/v2` node has `node_tag: "temporal"` and
`semantic_form: "temporal_clause"`, the producer SHALL encode its `body` as one
application of `filament.op.temporal.clause` whose formula argument references a
tree of `temporal`/`formula` nodes, each the application of one temporal
operation catalogued below with its own operation identity. The reader SHALL refuse a node whose rules below do
not hold, with the first refusal in the reader order below.

## Properties

- **body** — an `application` term with `operator: "temporal"` and
  `operation.identity: "filament.op.temporal.clause"`, `laws` exactly one
  `temporal_profile` law equal to the lock's `profile_selections` row of that
  role, `member` `null`, `mode` `null` and `leaves` empty. Its `arguments` are
  exactly, in this order:
  1. **over** — a `reference` to the `value`/`parameter` node of the clause's
     `over` parameter. It is always present: the grammar admits no temporal
     clause without an `over` parameter, so the wire has no absent or `null`
     form for this argument. The one other target is FR-402's: the body
     wrapper of a hyper clause whose body reads no slot parameter references
     the `model`/`model_root` node of the clause's first subject;
  2. **clock** — a `text` literal, the clause's clock role;
  3. **activation** — an `aggregate` of the bindings `kind`, a `text` literal
     `origin` or `each`; `trigger`, a `reference` to the trigger's
     `value`/`parameter` node for `each` and absent for `origin`; and `guard`,
     the Boolean guard term for `each` with a guard, absent otherwise;
  4. **captures** — an `aggregate` with one binding per capture in source
     order, named by the capture and holding its initializer term;
  5. **fairness** — an `aggregate` of `reference`s to `temporal`/`fairness`
     nodes, each the body root of one `filament.op.temporal.fair` application,
     one per member of the resolved fairness set
     ([FR-362](../../functional/temporal/FR-362-apply-fairness-constraints.md)),
     in fairness-set order; empty for a clause with none;
  6. **formula** — a `reference` to the `temporal`/`formula` node whose body
     root is the clause's temporal term, an application of family `temporal`.
     An operand of a `temporal_formula` application that is itself a temporal
     term is a `reference` to its own `temporal`/`formula` node, so every body
     follows FR-322's body grammar whatever the formula's depth.
- **semantic_type** — the `scalar_type`/`boolean` node; the application's
  `result_type` names the same node.
- **occurrences** — every occurrence has role `claim`.
- **formula and fairness nodes** — a `temporal`/`formula` or
  `temporal`/`fairness` node has the clause's `semantic_type`, occurrences of
  role `expression`, and FR-322's application-node dependencies.
- **dependencies** — FR-322's application-node rule: the unique
  node-id-ascending `reference` targets and member declarations of the body.
- **declared name** — none. The clause's declared name is no argument of the
  body and no `declaration` of the node, so it is not an input of the node's
  structural identity, and two structurally equal clauses share one node. The
  name of each `claim` occurrence is the `name` of its `temporal_clause_names`
  row ([FR-322](FR-322-checked-package-artifact.md) "Temporal clause names").

## Operation catalog entries

Each temporal operator is its own catalogued operation (FR-322 "Operation
families, groups and constraints"). `temporal` is the operand and result
family of a temporal formula, distinct from `boolean`
([FR-048](../../functional/foundation/FR-048-bind-native-temporal-syntax.md)).
None carries a law: the enclosing clause's `temporal_profile` law fixes the
meaning of every operator in its formula. The `temporal` result form, like the
`clause` result form, declares a Boolean truth: the application's
`result_type` names the package's `scalar_type`/`boolean` node, and the
catalog's `temporal` family keeps a formula term out of every `boolean`
operand position except a nested temporal operator's.

| Identity | Operator class | Operands | Result | Member |
| --- | --- | --- | --- | --- |
| `filament.op.temporal.clause` | `temporal` | `reference`, `text`, `aggregate`, `aggregate`, `aggregate`, `temporal` | `clause` (declared Boolean) | none |
| `filament.op.temporal.holds` | `temporal_formula` | `boolean` | `temporal` | none |
| `filament.op.temporal.aggregate` | `temporal_formula` | `aggregate` | `temporal` | none |
| `filament.op.temporal.true`, `filament.op.temporal.false` | `temporal_formula` | none | `temporal` | none |
| `filament.op.temporal.not` | `temporal_formula` | `temporal` | `temporal` | none |
| `filament.op.temporal.and`, `filament.op.temporal.or`, `filament.op.temporal.implies` | `temporal_formula` | `temporal`, `temporal` | `temporal` | none |
| `filament.op.temporal.eventually`, `filament.op.temporal.always`, `filament.op.temporal.once`, `filament.op.temporal.historically` | `temporal_formula` | `temporal` | `temporal` | `temporal_interval` |
| `filament.op.temporal.until`, `filament.op.temporal.release`, `filament.op.temporal.since`, `filament.op.temporal.triggered` | `temporal_formula` | `temporal`, `temporal` | `temporal` | `temporal_interval` |
| `filament.op.temporal.fair` | `temporal_fairness` | none | `temporal` | `fairness` |

The `temporal_interval` member is `{kind: "temporal_interval", interval}`,
where `interval` is one of:

- `null` for an unbounded operator
  ([FR-367](../../functional/temporal/FR-367-evaluate-interval-operators-under-infinite-trace.md));
- the **integer form** `{lower, upper}`, two non-negative decimal integer
  strings with `lower <= upper`, for a closed interval `[a,b]`, or
  `{lower, upper: null}` for a lower-bounded operator `[a,*]`; both ends are
  closed;
- the **timed form** `{lower, upper, lower_end, upper_end}`, used only under
  `filament.temporal.timed/v1`: `lower` is an exact non-negative rational
  `{numerator, denominator}` in the clock binding's time unit, in lowest terms
  with a positive denominator as every other checked-package rational is;
  `upper` is either such a rational or `null`, and `lower_end` and `upper_end`
  are each `closed` or `open`,
  so `[a, b]`, `(a, b]`, `[a, b)` and `(a, b)` are four distinct members
  ([FR-255](../temporal/FR-255-bounded-temporal-interval.md)). A `null` upper
  bound is admitted under
  `filament.temporal.timed/v1` only with `upper_end` `open`; it is the
  lower-bounded interval `[q, *]` or `(q, *)`, for every temporal operator
  admitted by that profile, past and future (FR-766). Profiles that refuse
  unbounded timed intervals continue to refuse them (FR-091, FR-092 and
  FR-766).
  The lower bound is always rational; the upper bound is rational only when
  present. `lower <= upper` when `upper` is present, and `lower < upper`
  when either finite end is `open`. A null `upper` requires an open
  `upper_end`; integer-form `[a,*]` remains exclusive to
  `filament.temporal.infinite-trace/v1`.

An unbounded operator carries `{kind: "temporal_interval", interval: null}`.
The strict reader admits that existing member shape under the
event-position false-extension profile only when the complete clause formula
is the capture-free on-origin Record root `always holds(p)` of FR-090 and its
temporal binding selects an event-position clock authority. The reader does
not infer that authority from the formula, node shape or clock-role spelling.
All other unbounded applications under that profile retain their existing
refusal, and the exception adds no operation identity or wire member.
An interval-capable operator whose `member` is `null` refuses
`invalid_package`/`operation-member-mismatch` at the application.

A bound outside its form's pattern, including a negative integer bound such
as `{lower: "-1", upper: null}` or a negative numerator, fails the published
schema and refuses `invalid_package`/`invalid-value` at that bound's pointer
during strict wire validation, before any step of this requirement runs, so
it is `invalid-value` under every profile and never
`operation-member-mismatch`. A timed bound not in lowest terms refuses
`invalid_semantic_graph`, as every non-normalized rational does
([FR-322](FR-322-checked-package-artifact.md)).

The `fairness` member is `{kind: "fairness", fairness_kind, granularity,
target}`: `fairness_kind` is `weak` or `strong`, `granularity` is `whole` or
`each`, and `target` is one closed, typed identity:

- `{kind: "operation", declaration, name}` names an operation by its
  declaring `model`/`object_type` node id and operation identifier;
- `{kind: "protocol_root", node}` names a `protocol`/`protocol_clause` node;
- `{kind: "attempt_node", node}` names an attempt control node;
- `{kind: "parallel_branch", parallel, branch}` names one branch of the
  exact `protocol`/`control` parallel node by that node's structural id and
  the branch label;
- `{kind: "compensation_template", node}` names a compensation-template
  declaration node;
- `{kind: "hybrid_transition", declaration, name}` names a hybrid transition
  by its declaring hybrid model or mode node id and transition identifier.

Each `node`, `parallel` or `declaration` is the exact structural `NodeId` of
its target; the reader does not reverse-map a display name or a source region
to an identity. The branch label is paired with its parallel node id, since a
branch position has no semantic graph node of its own. The member holds the
resolved form, so `fair Op` and
`fair weak whole Op` encode identically.

## Window aggregate atom

A window aggregate atom ([FR-414](../../functional/temporal/FR-414-evaluate-window-aggregates.md))
is a `temporal`/`formula` node whose body is a `filament.op.temporal.aggregate`
application: operator class `temporal_formula`, no law, `member` `null`,
`mode` `null`, `leaves` empty, `result_type` the package's
`scalar_type`/`boolean` node, and exactly one argument, an `aggregate` of
`binding`s. It is an atom of the formula as a `holds` application is, and an
operand of another temporal operator references its node. The bindings are,
in this order, with those a row does not require omitted and never `null`:

| Binding | Present | Value |
| --- | --- | --- |
| `kind` | always | `text` literal: `count`, `sum`, `min`, `max`, `fraction` or `quantile` |
| `q` | `quantile` only | `rational` literal, `0 < q < 1` |
| `predicate` | `fraction` only | the `fraction holds(P)` predicate, a term of family `boolean` |
| `value` | `sum`, `min`, `max`, `quantile` only | the value expression, a term of family `integer`, `rational` or `quantity` whose type is not a `scalar_type`/`carried_quantity` node |
| `filter` | when the source has `where` | the filter predicate, a term of family `boolean` |
| `window_kind` | always | `text` literal: `positions` or `duration` |
| `lower`, `upper` | always | the bounds `a` and `b` of `past[a, b]`: for `positions` non-negative `integer` literals; for `duration` non-negative `quantity` literals in the clause's clock unit, converted exactly by the checker (FR-414 "Windows") |
| `min_count` | always | non-negative `integer` literal; `1` when the source omits `min_count` |
| `comparison` | always | `text` literal: `<`, `<=`, `=`, `>=` or `>` |
| `threshold` | always | a term, whose type is not a `scalar_type`/`carried_quantity` node, of the aggregate's result family: `integer` for `count`, `rational` for `fraction`, otherwise the family of `value`, and for a `quantity` the unit of `value`, converted exactly by the checker (FR-142) |

A term is a binding value of FR-322's body grammar: a literal, or a
`reference` to the node of the checked expression. Expression nodes are in
the clause's binder scope (its `over` parameter and captures), as a `holds`
operand is. The bindings are inputs of the node's structural identity, so a
change of any binding changes the formula node, and an omitted `min_count` and
`min_count 1` give one node. Source spans stay in the source map. Each
binder's `level` in a clause leaf follows FR-322 "Binder levels in a temporal
clause leaf".

The clause's clock unit is the `scalar_type`/`unit` node that `T`, the
`timestamp_unit` the clause's `timestamped_event` rows of `temporal_bindings`
name (FR-322 "Temporal clock bindings"), names (FR-778): the model-owned node
whose `node_id.path` is `["scalar_type", "unit", T]` when `T` is the FCD
identity of a unit an admitted domain package declares, or the source-owned
unit node whose `node_id.path` is its declaration path `[T]` when `T` is the
name of a unit the clause's own source unit declares. The clause's own source
unit is the one its row's `source_unit` names (FR-322 "Clause source unit"),
never one inferred from its subject, the source map or node position. A `duration` bound in any other unit, whether another unit of
`Time` or a unit of another dimension, has no encoding: `past[0, 300 s]` under
a clock in `ms` is `lower` `0` and `upper` `300000` of the `ms` node, and one
window has one node identity.

The clock unit node is the unit's own node, whose `node_id.package` is that
of the package that owns the unit, whatever the clause node's package. A unit that an admitted domain package
declares (`T` its FCD identity, such as `ix://acme/rpc/unit/ms`) is a
model-owned node whose `node_id.package` is that domain package's identity
(FR-322 "Structural node identity"), so its `node_id.package` differs from the
clause node's whenever the checked package is not that domain package. A
producer SHALL write no second `scalar_type`/`unit` node, in the clause's
package or elsewhere, to stand for the clock unit: the bounds' `type` is the
one node the unit has, the node every other quantity of that unit also names.
A reader SHALL therefore match a `duration` bound's `type` against the clock
unit by `node_id.path` and `semantic_form` alone, and SHALL NOT build the clock
unit's `node_id` from the clause node's `package`.

For each clause, the reader checks each aggregate application its formula
reaches, in ascending node-id order, at the pointers `B` = `/semantic_graph/nodes/{n}/body`, `A` = `B/arguments/0`
and `M` = `A/members/{m}`, and reports the first defect:

1. **Profile.** The clause's `temporal_profile` law names
   `filament.temporal.event-position.false-extension/v1` or
   `filament.temporal.timestamped-event.finite-window/v1`, else
   `invalid_package`/`invalid-value` at `B`.
2. **Names and order**, in member order. A member that is not a `binding`
   or whose name is not in the table refuses `invalid_package`/
   `unknown-member` at `M`; a repeated name `invalid_package`/
   `duplicate-member` at the second; a binding the table places before a
   binding an earlier member holds `invalid_package`/`invalid-value` at `M`.
3. **Kind.** A missing `kind` refuses `invalid_package`/`missing-member` at
   `A`; a `kind` that is not a `text` literal `invalid_package`/
   `wrong-value-kind` at `M/value`, and one outside its set
   `invalid_package`/`invalid-value` at `M/value`.
4. **Presence.** A binding the kind's row excludes refuses
   `invalid_package`/`unknown-member` at `M`, in member order; then a
   binding the kind requires and the argument lacks refuses
   `invalid_package`/`missing-member` at `A`, in table order.
5. **Values**, in table order. A binding whose row states a literal and
   that holds another term or a literal of another `value_kind` refuses
   `invalid_package`/`wrong-value-kind` at `M/value`; a
   text outside its set, a negative bound or `min_count`, or `q` outside
   `0 < q < 1` refuses `invalid_package`/`invalid-value` at `M/value`; a
   term of another family than its row states refuses `ill_typed`/
   `type-mismatch` at `M/value`. A `value` or `threshold` term whose type is
   a `scalar_type`/`carried_quantity` node, of family `quantity`, refuses
   `ill_typed`/`type-mismatch` at `M/value`: a carried quantity is not an
   operand of the comparison (FR-414 "Values"). This check runs before the
   member's unit check, so a carried `threshold` reports this refusal and
   no `unit-mismatch`. A `window_kind` the profile does not take
   (`duration` under event-position, `positions` under timestamped-event)
   refuses `ill_typed`/`unit-mismatch` at `M/value`. A `duration` `lower` or
   `upper` whose `type` is not the clause's clock unit node (a node whose
   `node_id.path` is not the clock unit node's path, `["scalar_type", "unit", T]`
   or `[T]` (FR-778): another unit of `Time`, or a unit of a dimension other
   than `Time`), checked after its
   `value_kind` and before its sign, and a `threshold` quantity of another
   unit than `value`, refuse `ill_typed`/`unit-mismatch` at `M/value`. After `upper`,
   `lower > upper` refuses `invalid_package`/`invalid-value` at `A`, the
   whole window. `min_count` `0` on a `min`, `max`, `fraction` or `quantile`
   aggregate refuses `invalid_package`/`invalid-value` at `M/value`.

## Fairness resolution

A hybrid claim's `hybrid_transition` target resolves by
[FR-481](FR-481-checked-package-hybrid-model-nodes.md) "Hybrid claims"; every
`operation` target's `name` resolves by [FR-322](FR-322-checked-package-artifact.md)
"Model-owned members" steps 2 and 3 among the **effective** operation
members of its `declaration` node, the set
[FR-362](../../functional/temporal/FR-362-apply-fairness-constraints.md)
resolves a fairness constraint against: own and inherited, with
redefinitions applied. An operation the declaring type only inherits is
admitted and resolves to its most derived redefinition.
[FR-342](FR-342-checked-package-operation-anchor-body.md)'s refusal of an
inherited-only operation belongs to an operation anchor and does not apply
to a fairness member. A protocol-root target's `node` resolves to the exact
`protocol`/`protocol_clause` of the clause being checked. An attempt target
resolves to a `protocol`/`control` node whose profile operator is `attempt`; a
compensation target resolves to a `protocol`/`compensation` node. A
branch target's `parallel` resolves to a `protocol`/`control` node whose
profile operator is `parallel`, and its `branch` equals one of that node's
labels in its `branches` binding. Each target belongs to the protocol clause
the fairness clause is over. An absent identity or an existing identity owned
by another protocol clause in the same package refuses
`missing_declaration`/`missing-name` at the target identity (`/target/node`
for protocol root, attempt and compensation; `/target/parallel` for a branch).
A foreign-package identity has the same outcome and locus. A target present
in the named protocol but with the wrong protocol family or control operator
refuses `invalid_model_binding`/`malformed-declaration` at its target
identity. A branch label absent from the named parallel refuses
`missing_declaration`/`missing-name` at `/target/branch`. The reader first
checks package identity, then protocol-clause ownership, then target kind and,
for a parallel branch, label membership. For an operation member, resolution
proceeds in this order:

1. **Declaring node.** The `declaration` target is a `model` node with
   `semantic_form` `object_type`, else `invalid_model_binding`/
   `malformed-declaration`, located at the target.
2. **Owner.** FR-322 step 2 looks up the declaration the node's
   `ModelOwner` names. A node whose owner names no selected declaration of its
   kind was refused earlier by FR-322 (`missing_declaration`/
   `missing-selection`).
3. **Name.** Exactly one effective operation member matches `name`; two or
   more refuse `ambiguous_declaration`/`ambiguous-name`, and none refuses
   `missing_declaration`/`missing-name`.

Strong previous is `filament.op.temporal.once` with interval `{lower: "1",
upper: "1"}`; it has no identity of its own.

## Placement and profile fit

- A `filament.op.temporal.clause` application is the body root of a
  `temporal`/`temporal_clause` node and stands nowhere else.
- A `temporal_formula` application stands only as the body root of a
  `temporal`/`formula` node, and that node is referenced only from a clause's
  formula argument, as an operand of another `temporal_formula` application,
  or as the `formula` binding of the `event` of the `form` of a
  `claim`/`probabilistic_claim` node's body
  ([FR-640](FR-640-carry-probabilistic-model-declarations-in-the-checked-package.md)
  binding 6), which is the event a probabilistic claim reads. The formula
  is then read under the package's one `temporal_profile` selection, as a
  clause's formula is read under its law.
  A `filament.op.temporal.fair` application stands only as the body root of a
  `temporal`/`fairness` node, referenced only from a clause's fairness
  argument or as a `reference` member of a quantifier Group of a
  `claim`/`hyperproperty` node's `quantifiers` binding
  ([FR-402](FR-402-hyperproperty-obligation-identity.md)).
- A reference to a `temporal`/`formula` or `temporal`/`fairness` node
  stands only where the rule above places it. In a `claim`/`hyperproperty`
  body, a fairness reference anywhere but a quantifier Group's `reference`
  members (in `match`, in `align_skip`, as `body`, or as the value of a
  Group's `binding`) and every formula reference are misplaced. In a
  `claim`/`probabilistic_claim` body, a formula reference anywhere but the
  `formula` binding of `form`'s `event` (for example as a `from`, `until` or
  `predicate` target) and every fairness reference are misplaced. A
  misplaced reference is located at the node whose body holds the
  reference, not at the formula or fairness node it names.
- A diagnostic's `details` never reference a `temporal`/`formula`,
  `temporal`/`fairness` or `expression`/`case` node, and never hold an
  application of the `temporal_formula`, `temporal_fairness` or `case`
  operator class. A `details` term may reference a `composite_type`/`union`
  or `value`/`union_value` node.

Each interval-capable operator's interval and the clause's fairness
argument fit the clause's `temporal_profile` law as this table states:

| Profile ([FR-250](../temporal/FR-250-temporal-semantic-profile.md)) | Admitted `interval` | Fairness argument |
| --- | --- | --- |
| `filament.temporal.infinite-trace/v1` | `null`, integer `[a,*]`, integer `[a,b]` | empty or non-empty |
| `filament.temporal.timed/v1` | `null`, timed `[a,b]` with either end open or closed, timed `[q,*]` or `(q,*)` with an open upper end | empty or non-empty |
| `filament.temporal.event-position.false-extension/v1` | integer `[a,b]`; `null` only for FR-090's exact capture-free on-origin Record root `always holds(p)` with configured event-position authority | empty |
| `filament.temporal.fixed-sample.false-extension/v1`, `filament.temporal.timestamped-event.finite-window/v1` | integer `[a,b]` | empty |

A hybrid claim (FR-481) fits this table without an additional interval form.
Under `filament.temporal.timed/v1`, the timed interval's lower bound and any
present upper bound are exact rationals; its absent upper bound is represented
by `null` with `upper_end` `open`. Integer-form `[a,*]` remains exclusive to
`filament.temporal.infinite-trace/v1`. The timed form is admitted under no
other profile; FR-091 and FR-092 define the bounded-profile exclusions.

An application at the body root of a node the rules above do not place it
in, and a misplaced reference to a formula or fairness node, refuses
`ill_typed`/`operator-ineligible` at the node whose body holds it. A
`temporal_formula`, `temporal_fairness` or `temporal` application nested
inside a node body or inside another term is outside
[FR-322](FR-322-checked-package-artifact.md)'s body grammar and refuses
`malformed_wire` at strict wire validation, like any other nested
application; only a nested `case` application is FR-322's named exception
([FR-440](FR-440-checked-package-union-and-case-nodes.md) "Case
placement"). Temporal nesting is expressed through references to
`temporal`/`formula` nodes. A reference from a diagnostic's `details` to
one of the three node forms above refuses `ill_typed`/`operator-ineligible` at that `details`
entry, `/diagnostics/entries/{e}/details/{d}`. An application of one of the
three operator classes above inside a `details` term refuses
`ill_typed`/`operator-ineligible` at that application's `operator` member,
`/diagnostics/entries/{e}/details/{d}/operator` when the term is the
application; strict wire validation reports it so, not as `malformed_wire`
([FR-322](FR-322-checked-package-artifact.md) "Body grammar"). When one
`details` term holds several such constructs, the reader reports the first
in document pre-order, outermost first: a `temporal_formula` application
with a nested `case` argument refuses at
`/diagnostics/entries/{e}/details/{d}/operator`, and an aggregate whose
members are a `temporal_formula` application and then a `case` application
refuses at `/diagnostics/entries/{e}/details/{d}/members/0/operator`. An
interval shape, or a non-empty fairness argument, that the clause's profile does not admit
refuses `invalid_package`/`operation-member-mismatch` at the application.
An interval with `lower > upper`, or a timed interval with an open end and
`lower = upper`, refuses `invalid_package`/`invalid-value` at the
application.

## Profile check

A clause's `temporal_profile` law is checked first among that clause's
checks. The law's definition names a known profile exactly when its
`identity` equals one of FR-250's five values byte for byte (FR-250
"Identity and comparison"); the reader needs no other catalog to decide it.
A law naming no known profile refuses `unknown_profile`, located at
`/semantic_graph/nodes/{n}/body/operation/laws/0/definition` for the
clause node `n`, with cause:

- `wrong-selection-role` when the same `DefinitionRef` is the `definition`
  of a `Selection` of the package's own lock (its `edition` or a
  `profile_selections` row) whose `role` is not `temporal_profile`;
- `unsupported-selection` otherwise.

Both causes are [FR-272](../foundation/FR-272-typed-diagnostic-cause.md)'s
`unknown_profile` variants. A clause whose `laws` is not exactly one law of
role `temporal_profile` has no profile to check: its law defect is the
operation step's (`operation-law-missing`, `operation-law-mismatch`), and the
temporal step skips that clause's profile fit.

## Reader order

The temporal step runs after the state step
([FR-341](FR-341-checked-package-state-clause-body.md) "Reader order") and
before any operation refusal ([FR-322](FR-322-checked-package-artifact.md)).
Strict wire validation, which refuses a negative or malformed bound,
precedes it. Within it, the reader first checks the placement of every
temporal application and of every reference to a `temporal`/`formula` or
`temporal`/`fairness` node, in ascending node-id order; then every
diagnostic `details` term, in entry order and then `details` order; then,
for each `temporal`/`temporal_clause` node in ascending node-id
order: the profile check ("Profile check"); then the `over`
reference targets a declared `value`/`parameter` dependency, or, for a body
wrapper (FR-402 "Body wrapper") whose formula reads no slot parameter, a
declared `model`/`model_root` dependency, else
`missing_declaration`/`missing-name` or `invalid_model_binding`/
`malformed-declaration`; then each fairness member, in fairness-argument
order, by the three steps of "Fairness resolution"; then the profile fit
of every interval and of the fairness argument; then each interval's bounds;
then each window aggregate argument its formula reaches, by "Window
aggregate atom". It reports the first defect. Operand families and `result_type` are the
applications' catalog checks at the operation step. A `temporal`/`fairness`
node referenced from a hyperproperty quantifier Group is resolved, and its
Group's fairness checked against the profile, by FR-402's hyperproperty step,
not here.

### Temporal population bounds

Every standalone temporal clause occurrence carries the FR-322
`clause_population_domains` and `clause_population_bounds` groups.
The definite population inventory and bounds apply to admitted live
observations. The universes of FSL FR-336 continue to enumerate possible
identities and may be larger than the maximum for a live observation.
FR-402 body wrappers carry neither group.

For an explicit object trace, preserve the existing whole-input trace shape,
observation admission and subject binding before checking bounds. At each
position's evaluation entry, check the admitted environment before guard,
capture or atom evaluation, including a position whose formula would read
no atom. A record-sample position with no object observation has no
population count. For monitoring, preserve progress, stamp, cancellation,
snapshot admission and role checks. Check the admitted position before
reading its temporal letter or advancing the session. A refused position
leaves the committed session as it was. For generated or replayed states,
use the admitted live observation for each state entering the existing
evaluation sequence. State construction, reconstruction, identity and
admission keep their work charges and existing stops.

Check positions in the route's existing evaluation order. At each
position, check the sole current observation, or Before then After when
the route supplies both as distinct observations to the clause. Apply the
carried bound order within each observation, including a population that
occurs in both phases. An earlier terminal stop wins over an excess at a
later position. Existing cancellation, funding, identity and admission
stops before the admitted-position boundary keep precedence at that
position. Once admitted, the first count above its maximum refuses
`cardinality_out_of_bound`/`above-maximum` with the count, `bound` of
`[0, N]` and `collection` of `set`, before evaluating that position.
Prior charges remain accounted. A count equal to the maximum passes this
check.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-370-AC-23 | Source and strict package evaluation check the same live population at each applicable observation. They agree at `N` and at `N + 1`, with two exceeded bounds, with excess only at a later position, with different Before and After counts, and with a possible-identity universe larger than every live population. Earlier cancellation, funding and semantic stops beat a later excess. At the admitted-position boundary the excess precedes guard, capture and atom work, including for a constant formula, and a refused monitored position does not advance the session. | Test |
| FR-370-AC-1 | A `temporal`/`temporal_clause` node's body is a `filament.op.temporal.clause` application with one `temporal_profile` law, a `null` member and the six arguments over, clock, activation, captures, fairness and formula in that order; a body with arguments reordered, missing or of another term shape fails the published schema. | Test (TC-303) |
| FR-370-AC-2 | Each of the eight interval-capable operators, `holds`, the two temporal constants and the four connectives is encoded with its own `filament.op.temporal.*` identity, the V2 schema enumerates those identities, the `temporal_formula` and `temporal_fairness` operator classes and the `temporal_interval` and `fairness` member kinds, and the operation catalog lists the `temporal` family. | Test (TC-303) |
| FR-370-AC-3 | An interval operator carries `{lower, upper}`; a lower-bounded integer-form operator carries `{lower, upper: null}` and an unbounded operator `{kind: "temporal_interval", interval: null}`. Under `filament.temporal.infinite-trace/v1` all three are admitted and a timed form refuses `invalid_package`/`operation-member-mismatch` at the temporal operator application. Under `filament.temporal.timed/v1`, `null`, finite timed intervals, and timed `[q,*]` or `(q,*)` with `upper: null` and `upper_end: open` are admitted; integer-form `[a,b]` and `[a,*]` refuse `invalid_package`/`operation-member-mismatch` at the temporal operator application, and timed `[q,*]` or `(q,*)` with `upper_end: closed` refuses `invalid_package`/`invalid-value` at `/semantic_graph/nodes/{n}/body/operation/member/interval/upper`. Under the event-position false-extension profile, `null` is admitted only for FR-090's capture-free on-origin Record root `always holds(p)` with its configured event-position authority; all other `null` members, integer `[a,*]` and either timed lower-bounded form refuse `invalid_package`/`operation-member-mismatch` at the temporal operator application. Under the fixed-sample and timestamped-event bounded profiles, only integer `[a,b]` is admitted; `null`, integer `[a,*]` and either timed lower-bounded form refuse `invalid_package`/`operation-member-mismatch` at the temporal operator application. A `null` member on an interval-capable operator refuses `invalid_package`/`operation-member-mismatch` at that application, and finite `lower > upper` refuses `invalid_package`/`invalid-value` there after the profile fit. | Test (TC-303) |
| FR-370-AC-4 | `fair Op` and `fair weak whole Op` encode to byte-identical `filament.op.temporal.fair` applications, and a fairness member naming an operation absent from its declaring node's effective operations refuses `missing_declaration`/`missing-name`; a non-empty fairness argument is admitted under `filament.temporal.timed/v1` and `filament.temporal.infinite-trace/v1` and refuses `operation-member-mismatch` under each of the three bounded profiles. | Test (TC-303) |
| FR-370-AC-5 | A `temporal_formula` application at the body root of a node other than a `temporal`/`formula` node, a `filament.op.temporal.fair` application at the body root of a node other than a `temporal`/`fairness` node, and a `filament.op.temporal.clause` application at the body root of a node other than a `temporal`/`temporal_clause` node refuse `ill_typed`/`operator-ineligible` at that node; each of the three nested inside a node body or inside another term fails the V2 schema and refuses `malformed_wire` at the nested application. | Test (TC-303) |
| FR-370-AC-6 | Strong previous encodes as `filament.op.temporal.once` with interval `{lower: "1", upper: "1"}`. | Test (TC-303) |
| FR-370-AC-7 | The temporal step reports placement defects before clause defects, runs after the state step and before the operation step, and a `holds` operand of a non-Boolean family refuses `ill_typed`/`operator-ineligible` at the operation step. | Test (TC-303) |
| FR-370-AC-8 | Under `filament.temporal.timed/v1`, `[0, 3]`, `[0, 3)`, `(0, 3]` and `(0, 3)` in the timed form are four distinct admitted members, `{numerator: "1", denominator: "2"}` is an admitted bound, a timed interval `(3, 3]` and a timed `lower > upper` refuse `invalid_package`/`invalid-value`, a bound `{numerator: "2", denominator: "4"}` refuses `invalid_semantic_graph`, and the timed form under any other profile refuses `operation-member-mismatch`. | Test (TC-303) |
| FR-370-AC-9 | A negative interval bound, `{lower: "-1", upper: null}` or `{lower: "0", upper: "-1"}`, or a negative timed numerator fails the published schema and refuses `invalid_package`/`invalid-value` at the bound under every profile, before any temporal-step check, so it is never `operation-member-mismatch`. | Test (TC-303) |
| FR-370-AC-10 | A clause's profile check runs before its other checks: a law naming `filament.temporal.timed/v1` is known; a law naming the package's own `protocol_profile` selection refuses `unknown_profile`/`wrong-selection-role` and a law naming `filament.temporal.unknown/v1`, selected under no role, `unknown_profile`/`unsupported-selection`, each at `/semantic_graph/nodes/{n}/body/operation/laws/0/definition` and each before a defect in the same clause's `over` reference or intervals. | Test (TC-303) |
| FR-370-AC-11 | A fairness member naming an operation its `object_type` declaring node only inherits is admitted and resolves to the most derived redefinition; a name matching two effective operations refuses `ambiguous_declaration`/`ambiguous-name`; a declaring node no selected owner matches refuses `missing_declaration`/`missing-selection`; and a `declaration` naming a `systems_interface` model node or a non-model node refuses `invalid_model_binding`/`malformed-declaration` at the target. | Test (TC-303) |
| FR-370-AC-12 | A reference to a `temporal`/`formula` node from a state clause's condition, and a reference to a `temporal`/`fairness` node from a clause's formula argument, refuse `ill_typed`/`operator-ineligible` located at the referencing node; a diagnostic whose `details` reference a `temporal`/`formula`, `temporal`/`fairness` or `expression`/`case` node refuses `ill_typed`/`operator-ineligible` at `/diagnostics/entries/{e}/details/{d}`; a `details` term that is an application of the `temporal_formula`, `temporal_fairness` or `case` operator class refuses `ill_typed`/`operator-ineligible` at `/diagnostics/entries/{e}/details/{d}/operator`; a `details` term holding several such applications refuses at the first in document pre-order, so a `temporal_formula` application with a nested `case` argument refuses at `/diagnostics/entries/{e}/details/{d}/operator` and an aggregate of a `temporal_formula` application and then a `case` application at `/diagnostics/entries/{e}/details/{d}/members/0/operator`; and `details` referencing a `composite_type`/`union` or `value`/`union_value` node are admitted. | Test (TC-303) |
| FR-370-AC-13 | A `temporal` clause written with no `over` parameter refuses `invalid_syntax`/`unexpected-token` at the token standing where `over` is required, and produces no node; a `filament.op.temporal.clause` application whose argument 1 is absent, `null` or a non-reference term (such as the clause's clock text literal) fails the published schema. | Test (TC-180, TC-303) |
| FR-370-AC-14 | A fairness member's `target` discriminant and identity fields match exactly one target variant: operation, protocol root, attempt node, parallel branch, compensation template or hybrid transition. The vectors admit one member of every variant and reject an absent or unknown discriminant, a missing operation declaration, a branch label without its parallel identity, an extra target identity field and a negative node ordinal. | Test (TC-303) |
| FR-370-AC-15 | A protocol-root target resolves to the clause's exact protocol node, an attempt and a compensation target resolve to exact nodes owned by that clause, and a parallel-branch target resolves only when its exact parallel control and branch label both belong to that clause. An absent or foreign-package identity, or an existing same-package target owned by another protocol clause, refuses `missing_declaration`/`missing-name` at `/target/node` or `/target/parallel`; a local target with the wrong protocol family or control operator refuses `invalid_model_binding`/`malformed-declaration` at the same target field; and an absent label on a local parallel refuses `missing_declaration`/`missing-name` at `/target/branch`. The reader checks package identity, clause ownership, target kind and branch-label membership in that order. | Test (TC-303) |
| FR-370-AC-16 | A `temporal_clause` node's body and `node_id` hold no declared name: two clauses that differ only in declared name encode to one node with two `claim` occurrences, and each occurrence's name is the `name` of its `temporal_clause_names` row and its clock configuration the `clock` of its `temporal_bindings` row (FR-322-AC-343, FR-322-AC-344, FR-322-AC-361). | Test (TC-303; TC-233) |
| FR-370-AC-17 | `filament.op.temporal.aggregate` is catalogued as a `temporal_formula` with one `aggregate` operand, result `temporal` and no member, and both the catalog and the V2 schema enumerate it. Under event-position false-extension, a `count` with a `filter`, a `sum`, `min` and `max` with a `value`, a `fraction` with a `predicate` and a `quantile` with `q` and a `value`, each over `positions` bounds, are admitted, as is a `quantile` over `duration` quantity bounds under timestamped-event finite-window; each argument holds exactly its kind's bindings in table order. | Test (TC-303) |
| FR-370-AC-18 | The reader refuses an aggregate argument at the first defect of "Window aggregate atom": an aggregate under infinite-trace `invalid-value` at the body; an unknown and a non-binding member `unknown-member`, a repeated binding `duplicate-member` and a misordered binding `invalid-value`, each at the member; a missing `kind`, `window_kind` or `comparison` and a `quantile` without `q` `missing-member` at the argument; `q` on a `sum` and `value` on a `count` `unknown-member` at the member; a `kind` of `median`, `q` `1`, a negative bound and `min_count` `0` on `max` `invalid-value` at the value; a `positions` window under timestamped-event, a `duration` window under event-position, a `duration` `lower` in `s` or in `m` and an `upper` in `s` under a clock in `ms`, and a `threshold` of another unit than `value` `ill_typed`/`unit-mismatch` at the value; a non-Boolean `filter` and a `rational` threshold on `count` `ill_typed`/`type-mismatch` at the value; and `past[5, 2]` `invalid-value` at the argument. Each value refusal of step 5 is exercised: a `comparison` of `!=` and a `window_kind` of `sliding` `invalid-value` at the value; a `q`, `window_kind`, `comparison`, `lower`, `upper` or `min_count` holding a literal of another `value_kind` or a reference `wrong-value-kind` at the value; a `value` of family `boolean`, a non-Boolean `predicate` and an `integer` threshold on `fraction` `ill_typed`/`type-mismatch` at the value; a `sum` without `value`, a `fraction` without `predicate`, and a missing `lower`, `upper`, `min_count` or `threshold` `missing-member` at the argument; and `min_count` `-1` `invalid-value` at the value. `min_count` `0` on `count` and `sum` is admitted, as is `past[0, 300000]` in `ms` under a clock in `ms`. | Test (TC-303) |
| FR-370-AC-19 | Over the positive `sum` argument of FR-370-AC-18 under event-position, a `value` term whose type is the `scalar_type`/`carried_quantity` node of `Quantity<m, Int[-5, 5]>`, with a `threshold` literal of `m`'s unit node, refuses `ill_typed`/`type-mismatch` at the `value` member's value; the same over the `min`, `max` and `quantile` positives; a `threshold` term of that carried node beside a `value` of `m`'s unit node refuses the same at the `threshold` member's value; and a `value` and `threshold` of the package unit node `ix://acme/rpc/unit/ms` (FR-414-AC-13) are admitted. | Test (TC-303) |
| FR-370-AC-20 | In a checked package named `acme/orders` that selects the domain package `acme/rpc` (base dimension `Time`, units `s` and `ms`), a timestamped-event clause whose `temporal_bindings` row names `timestamp_unit` `ix://acme/rpc/unit/ms`, with a `duration` `count` aggregate whose `lower` and `upper` are quantity literals typed by the model-owned node `{package: "acme/rpc", path: ["scalar_type", "unit", "ix://acme/rpc/unit/ms"], ordinal: 0}`, is admitted although the clause node's `node_id.package` is `acme/orders`; the package holds exactly one node with that path; and the same clause with `upper` typed by `ix://acme/rpc/unit/s`'s node refuses `ill_typed`/`unit-mismatch` at `upper`'s value. | Test (TC-303) |
| FR-370-AC-21 | A reference to a `temporal`/`fairness` node as a `reference` member of a `claim`/`hyperproperty` node's quantifier Group is admitted by the temporal step; the same reference in that node's `match` aggregate, as its `body` target, or as the value of a quantifier Group's `binding`, and a reference to a `temporal`/`formula` node anywhere in that node's body, each refuse `ill_typed`/`operator-ineligible` at the hyperproperty node. | Test (TC-346) |
| FR-370-AC-22 | In FSpec FR-640-AC-8's package, `Avail`'s `claim`/`probabilistic_claim` node, whose `form` `event` `formula` binding references the `temporal`/`formula` node of `always[0,2] holds(true)`, is admitted by the temporal step; the same formula node referenced as `P95`'s `measure` `from` target, and a `temporal`/`fairness` node referenced as `Avail`'s `event` `formula`, each refuse `ill_typed`/`operator-ineligible` at the claim node, before FSpec FR-640's reader runs. | Test (TC-303) |
| FR-370-AC-24 | Under `filament.temporal.timed/v1`, every interval-capable temporal operator admitted by FR-766 accepts a timed interval with `upper: null` and `upper_end: open`, for both a closed and an open lower end; this includes future `eventually`, `always`, `until` and `release` and past `once`, `historically`, `since` and `triggered`. `upper: null` with `upper_end: closed` refuses `invalid_package`/`invalid-value` at `/semantic_graph/nodes/{n}/body/operation/member/interval/upper`; timed lower-bounded intervals with either lower end refuse `invalid_package`/`operation-member-mismatch` at the temporal operator application under `filament.temporal.infinite-trace/v1` and each of the three bounded profiles that exclude them under FR-091 and FR-092. | Test (TC-303) |
| FR-370-AC-25 | A checked package's capture-free on-origin temporal clause over a Record subject with the exact root `always holds(p)`, an event-position false-extension selection and a `temporal_bindings` row selecting an event-position clock authority admits the existing `always` operator with `{kind: "temporal_interval", interval: null}`; the same event-position package with a wrong configured clock authority, an `on each` activation, a capture, nested or non-root formula, non-Record subject, or any other bare operator refuses at the first existing applicable package, binding or profile check. Missing clock configuration retains its existing binding refusal. A fixed-sample bare root refuses under its own profile. Well-bound infinite-trace and timed `null` forms are admitted under their own rules. No new operator identity or wire member is introduced. | Test (TC-303, TC-238) |

## Published artifacts and the operation catalog

`proposals/checked-package-v2/schema.json` enumerates the `filament.op.temporal.*`
identities, the `temporal_formula` and `temporal_fairness` operator classes and
the `temporal_interval` and `fairness` member kinds, with the `null`, integer
and timed interval forms and their non-negative bound patterns, and fix the
`temporal`/`temporal_clause` body. The published clause and all-families
packages encode their temporal clauses in this form.
`proposals/checked-package-v2/temporal-aggregate-vectors.json` publishes the
window aggregate arguments of FR-370-AC-17 and FR-370-AC-18 with their
expected reader outcomes.

The operation catalog `filament.checked-operation-catalog/v1`, owned by
filament-verification-contracts, SHALL hold the `temporal` family (a member of
the `any_term` group), the `temporal_formula` and `temporal_fairness`
operator classes' entries, the `temporal_interval` and `fairness` member
kinds, one entry per `filament.op.temporal.*` identity with the operands, result
form and member of the table above, and `filament.op.temporal.clause` with no
member.

## Dependencies

- [FR-322](FR-322-checked-package-artifact.md) owns the `semantic_graph`, the
  operation catalog, the application-node dependency rule and the reader's refusal
  order this artifact adds the temporal step to.
- [FR-362](../../functional/temporal/FR-362-apply-fairness-constraints.md) and
  [FR-367](../../functional/temporal/FR-367-evaluate-interval-operators-under-infinite-trace.md)
  own the fairness set and the interval rules this body encodes.
- [FR-047](../../functional/foundation/FR-047-emit-typed-located-causes.md)
  requires each refusal to carry a stable catalogued cause and an exact locus.
- [FR-250](../temporal/FR-250-temporal-semantic-profile.md) owns the five
  profile labels the profile check matches, and
  [FR-255](../temporal/FR-255-bounded-temporal-interval.md) the integer and
  timed interval bounds and end openness.
- [FR-272](../foundation/FR-272-typed-diagnostic-cause.md) owns the
  `unknown_profile` causes `unsupported-selection` and
  `wrong-selection-role`.
- [FR-414](../../functional/temporal/FR-414-evaluate-window-aggregates.md)
  owns the aggregate term, its windows and its check-time refusals, which
  the window aggregate argument encodes.

## References

- filament-spec-language ADR-018 QS-11 and ADR-014 §13; Linear STD-99 and STD-131.
- Window aggregate atom: FSL FR-337-AC-15, FR-515, FR-516 and FR-532 consume
  it; Linear QSL-1644.
