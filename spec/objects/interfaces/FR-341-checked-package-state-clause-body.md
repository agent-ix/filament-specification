---
id: FR-341
title: "Checked-package state clause body"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-825
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-340
    type: references
  - target: ix://agent-ix/filament-specification/FR-342
    type: references
  - target: ix://agent-ix/filament-specification/AD-006
    type: references
  - target: ix://agent-ix/filament-specification/FR-047
    type: references
  - target: ix://agent-ix/filament-specification/FR-382
    type: references
  - target: ix://agent-ix/filament-specification/FR-464
    type: references
---

# FR-341: Checked-package state clause body

## Description

When a `filament.checked-semantic-graph/v2` node has `node_tag: "state"` and
`semantic_form: "state_clause"`, the producer SHALL encode its `body` as one
application of `filament.op.state.clause`, the clause operation of an
invariant, a state constraint
([FR-382](../../functional/analysis/FR-382-select-state-space-reductions.md)),
a precondition or a postcondition, whose `state_clause` member
names the clause kind and whose three arguments are, in this fixed order,
the clause's parameter aggregate, its anchor and its Boolean condition. The
reader SHALL refuse a node whose joins below do not hold with the first
refusal in the order below.

A `filament.checked-semantic-graph/v2` node with `node_tag: "state"` and
`semantic_form: "transition"` is the checked claim that one operation
transitions one Boolean model field. The producer SHALL encode its `body` as
one application of `filament.op.state.transition` as "State transition body"
below fixes, and the reader SHALL refuse a node whose joins there do not
hold.

## Properties

- **body** — an `application` term with `operator: "state_clause"` and
  `operation.identity: "filament.op.state.clause"`, whose `operation.member` is
  `{kind: "state_clause", clause, execution_point?, imported_operation?}` with `clause` one of `invariant`,
  `constraint`, `precondition` or `postcondition`, `laws` empty, `mode` `null` and
  `leaves` empty. Its `arguments` are exactly:
  1. **the parameter aggregate** — an `aggregate` whose members are
     `reference` terms to `value`/`parameter` nodes, one per value the
     clause binds, in binder-level order: `self` at level 0, then `result`
     when it has a data value, then the operation's value parameters in
     declared order; a resolved clock member with no data part, as defined
     below, has no value binder;
  2. **the anchor** — a `reference` to the node the clause is anchored at:
     the context's node for an invariant or a constraint (a `model`/`object_type`,
     `model`/`process` or `model`/`state_machine` node), and the
     operation's `state`/`operation_anchor` node
     ([FR-342](FR-342-checked-package-operation-anchor-body.md)) for a
     precondition or postcondition;
  3. **the condition** — the Boolean term the clause asserts.
- **execution point** — the optional `execution_point` member of the
  `state_clause` operation member. When present it is the accepted
  `ClauseBinding.execution_point`, in FR-322's closed `ExecutionPoint` shape.
  It is absent only when the checked clause has no execution point. Because
  the operation member is part of the application body, the point participates
  in the state-clause node's identity.
- **semantic_type** — the `scalar_type`/`boolean` node. The application's
  `result_type` names the same node: the catalog's `clause` result form
  declares a Boolean result, and FR-322's rule that a node whose body root
  is an application has `semantic_type` equal to its `result_type` then
  fixes the node's type.
- **occurrences** — every occurrence has role `claim`, one per declaration
  that checks to this node.
- **dependencies** — FR-322's application-node rule: exactly the unique
  node-id-ascending `reference` targets of the body, so the anchor, each
  parameter node and every node the condition references.
- **identity** — outside every recursion group the node is identified by
  its structure, FR-322's derived-node form, so two structurally equal
  clauses share one node. A state-clause node that is a member of a cyclic
  component (FR-322 "Cycle check"), such as a precondition an `attempt`
  lists whose condition calls a predicate that refers back to the protocol
  (FR-464), carries the component's `recursion_group` and takes its
  `node_id` by FR-322's group rule ("Structural node identity"), not from
  its structure.

The parameters a clause binds follow the state contract's "Operation
anchors, aliases and captures" table:

| Clause | `self` | `result` | Operation parameters |
| --- | --- | --- | --- |
| `invariant` | `Reference<C>`, `C` the anchor type | absent | none |
| `constraint` | `Reference<C>`, `C` the anchor type | absent | none |
| `precondition` | `Reference<C>`, `C` the anchor's `context` | absent | the resolved operation's value parameters, in declared order, excluding clock members with no data part |
| `postcondition` | `Reference<C>`, `C` the anchor's `context` | the resolved operation's result type, present exactly when the operation has a data result, excluding a clock member with no data part | the resolved operation's value parameters, in declared order, excluding clock members with no data part |

`C` is an object type, a process or a state machine, and `self` is spelled
`Reference<C>` for each, the `composite_type`/`reference` node over `C`'s
model declaration node ([FR-322](FR-322-checked-package-artifact.md) "Derived
type forms and forwarding"). It stands for the object of an object type, for
the run of a process at the run's declared object identity, and for the one
context of a state machine
([FR-208](../foundation/FR-208-filament-meaning-vocabulary.md)). A clause on a
process or state machine binds its `result` and parameters from its operation
exactly as an object type's clause does.

A parameter's type is the `semantic_type` of its `value`/`parameter` node.
A result and parameter type is the type
[FR-322](FR-322-checked-package-artifact.md)'s "Model-owned members" step 4
derives from the operation record the anchor resolves (FR-342-AC-4), and a
parameter node's `semantic_type` names that type's node.

The reader SHALL resolve the original operation and every applicable parameter
and result type before omitting a slot from this signature. Only a resolved
clock member with no data part under FR-322's "Model-owned members" rules is
omitted. This includes guarded or optional clock places and clock-only
collections, not just the bare Clock type. `Reference<Clock>` is a data value
and retains its binder, as does a clock-bearing type with a data part. An
unresolved or malformed slot refuses before filtering; the absence of a
value-type node alone is not proof that a slot is a clock member with no data
part. The producer SHALL NOT encode a `value`/`parameter` binder for a resolved
clock member with no data part. For example, `Work(c optional Clock, n: Integer)`
binds `[self, n]`, since `c` is an `Option<Clock>` guarded place with no data
part. The remaining binders have consecutive levels: `self`, a data result
when present, then the value parameters in their original relative order.
The original operation identity, its Clock parameter positions and its result
remain unchanged in the authenticated operation record and anchor.

## Operation catalog entry

`filament.op.state.clause` is the catalogued operation (FR-322 "Operation
families, groups and constraints"):

| Member | Value |
| --- | --- |
| operator class | `state_clause` |
| operands | `aggregate`, `object`, `boolean` |
| rest | none |
| result | `clause` (declared Boolean) |
| laws | none |
| mode | none |
| member | `state_clause`: `{kind: "state_clause", clause: "invariant" \| "constraint" \| "precondition" \| "postcondition", execution_point?: ExecutionPoint, imported_operation?: {position: u64}}` |
| constraints | none |
| leaves | none |

The anchor fits the `object` position: the node of an object type, a process
or a state machine has family `object`, and an `operation_anchor` node's
`semantic_type` is its context node (FR-342), so a reference to it has family
`object` too. The
clause kind decides which clause an application. The optional execution point
is also part of the member and application identity; equal clause conditions
at different accepted points are distinct nodes.

## Node forms and body roots

- A `filament.op.state.clause` application is the body root of a
  `state`/`state_clause` node, and stands nowhere else.
- A `filament.op.state.transition` application is the body root of a
  `state`/`transition` node (see "State transition body"), and stands
  nowhere else.
- A `state`/`frame` node's body is
  [FR-340](FR-340-checked-package-frame-location.md)'s frame term and holds
  no clause application.
- A `state`/`operation_anchor` node's body is FR-342's binding aggregate
  and holds no application.

The schema fixes each body root. A `filament.op.state.clause` application
standing as the body root of a node that is not `state`/`state_clause`
refuses `ill_typed`/`operator-ineligible` at that node. A
`filament.op.state.clause` application nested inside a node body or inside
another term is outside [FR-322](FR-322-checked-package-artifact.md)'s body
grammar and refuses `malformed_wire` at the nested application, at strict
wire validation, like any other nested application other than `case`.

## Imported model operation clauses

For every kept, checked `requires` or `ensures` clause of every selected
model operation, the producer SHALL emit a `state`/`state_clause` node with
the optional `imported_operation` member present. Its value is the closed
object `{position: u64}`: `position` is a JSON integer from zero through
18446744073709551615 inclusive, the original zero-based authored position
among clauses of the same kind on that operation. `requires` uses
`clause: "precondition"`; `ensures` uses `clause: "postcondition"`.
An imported clause has no `execution_point`, and its anchor is the no-point
operation anchor of the declaring context. A unit-authored clause omits
`imported_operation`; absence never means an imported clause at position zero.

The anchor's context SHALL have a selected-model owner, rather than a
source declaration. The existing owner join identifies the declaring model
selection and original declaring type; FR-342's own-operation resolution
identifies the original operation declaration. Together these are the
imported clause's operation identity. The producer SHALL retain the checked
Boolean condition, parameter types and binder order of the kept clause;
the signature table above determines result presence. The existing checked
expression and observation/location rules apply to the condition. Neither
raw model text nor a node name supplies a checked condition or membership.

After the existing per-clause joins below have passed, the state step SHALL
check imported membership in ascending clause node-id order. An imported
member on an invariant or constraint, a source-declared context, or a clause
or anchor with an execution point refuses
`invalid_model_binding`/`malformed-declaration` at that clause node. An anchor
that names no operation is refused earlier by FR-342's operation join as
`missing_declaration`/`missing-name`. A malformed membership object, including
a missing position, extra member, negative, fractional or out-of-range
position, fails the published schema as `malformed_wire` at that member.

For each selected model's own operation and each kind, the reader SHALL
derive the expected position set independently from that operation's
original `pre` or `post` list. Each list entry resolves its clause id against
the declaring type's `clauses[]`, as
[FR-208](../foundation/FR-208-filament-meaning-vocabulary.md#operation-contracts)
requires. An entry whose admitted language is `filament` contributes its
original list index to the expected set; an admitted foreign-language entry
contributes none. For example, `[OCL, filament]` expects only position 1,
not position 0. The raw clause text is never parsed by this membership
check. The index preserves authored association; evaluation order remains
ascending clause id under FR-208, independently of list, graph and row order.

The reader SHALL first refuse a duplicate (resolved original operation,
kind, position) as `ambiguous_declaration`/`ambiguous-name` at the second
clause in ascending node-id order claiming it. After all duplicate checks
pass, a supplied position outside the expected set refuses
`invalid_model_binding`/`malformed-declaration` at that supplied clause,
checked in ascending node-id order. Then the reader SHALL compare the exact
expected set with supplied membership for every selected own operation,
including operations with no submitted row or anchor. A missing expected
position refuses `invalid_model_binding`/`malformed-declaration` at
`/semantic_graph/nodes/{i}`, the selected model's `model_root` node at its
actual graph index, with that root as the node locus even when the operation
or all its clauses are absent. Models are selected by their model roots,
never by a lock member. Missing checks run by ascending
selected-model identity, original operation declaration identity, kind
(`precondition` before `postcondition`) and numeric position. Thus a missing
middle, final clause, whole kind or whole operation is refused. An operation
with no Filament clauses expects no imported nodes. Skipped foreign entries
never justify a missing Filament clause. No failure returns an admitted
package or a partial membership set.

Each imported clause SHALL carry exactly one `claim` occurrence at ordinal
zero, sourced from the original selected model clause's expression region,
with its genuine `source_map` entry. It introduces no unit declaration and
has no `claim_names` row or requestable name. FR-322's consuming-use location
rules admit this occurrence directly as an imported `state_condition` root:
the root's `declaration` is this clause node and its `occurrence` is zero;
its enclosing region is this claim occurrence's model source region. The
producer SHALL capture every required application visit under that root
using the existing `use_locations` rows, preserving the original expression
occurrence, selected model source region and source-relative path deltas.
An authenticated `ModelOperationClause` root is resolved by operation,
kind and original position, never a synthetic unit name. Its source document
is the exact UTF-8 bytes of the resolved selected-model clause's `text`,
after JSON string decoding and without a parser wrapper. Its `SourceRef` is
`{authority: M, identity: C}`, where `M` is the selected model's
`model_root.owner.identity` and `C` is the original clause declaration's
node key (the declaring type's original node identity followed by `/` and
the resolved `clauseId`, as FR-208's original member declarations define).
Thus the complete original clause `DeclarationKey` supplies the two source
coordinates without a new wire member. These source refs are included in
`lock.sources` under the existing source-map rules. This is a clause-text
coordinate system, not a byte location in the model's original artifact.

The producer SHALL derive expression offsets from the actual parser spans
within those clause-text bytes. If a wrapper is needed by the native parser,
its prefix is subtracted with checked arithmetic before capture; wrapper
bytes belong to no imported source region. Every imported root region and
selected expression region SHALL have this exact `SourceRef` and satisfy
`0 <= start <= end <= clause.text.len()` in UTF-8 bytes. After imported
membership and existing source-map joins pass, the reader SHALL refuse a
wrong source or out-of-text region as `invalid_package`/`invalid-value` at
`/source_map/{i}/regions/{j}`, in source-map/region array order. The imported
claim occurrence has exactly one enclosing expression region; application
visits retain their already captured selected region and path under that
root, and the existing consuming-use joins still apply. No partial package
or location view is returned.

The source route SHALL report the same clause-text `SourceRef`, byte region
and `ModelOperationClause` path as the emitted package. The model-supplied
original-artifact line and column may be retained as coordinates only; they
SHALL NOT be converted to an invented byte offset, including zero, in a
package, diagnostic or outcome. Lack of original-artifact byte authority
does not refuse clause-text emission: those artifact bytes are not needed.
The producer SHALL refuse unavailable original parser capture rather than
invent a unit claim, region or path. An imported-only package therefore needs no
`claim_names`, while ordinary named clauses beside it retain their normal
lookup and location coverage.

The imported marker and position are part of the state-clause body and
structural identity. After the clause-kind segment in the application path,
an imported clause adds the two string segments `"imported_operation"` and
the canonical unsigned decimal position, before any execution-point material.
An ordinary clause adds neither segment. Equal conditions at different
positions therefore remain different nodes. A reader and writer SHALL
preserve the membership and position exactly; graph order and occurrence
order never determine authored order. Existing frame, signature, type,
reference, work and storage checks still apply without a second allowance.

## `value`/`parameter` node body

A `value`/`parameter` node's `body` is an `aggregate` of exactly two
bindings, in order: `name`, a `text` literal naming the value (`"self"`,
`"result"`, or the operation parameter's declared name); and `level`, an
`integer` literal, the value's binder level in the "Operation anchors,
aliases and captures" table above (`0` for `self`, ascending for `result`
and each operation parameter in bound order). Every occurrence has role
`expression`. The node's `semantic_type` is the value's type, as that table
and [FR-322](FR-322-checked-package-artifact.md)'s "Model-owned members"
step 4 derive it. A step relation's execution binders are the one exception to
the table's levels: they take the levels that continue across executions
([FR-477](FR-477-checked-package-step-relation-claim-body.md)
`parameters`), so a later execution's `self` has a level above `0`.

## State transition body

A `state`/`transition` node states that an operation, from a pre-state its
precondition admits, leaves one Boolean model field in the state its
postcondition describes. It supports the Boolean model-field transition (for
example `Switch.set(flag: Boolean)` with the required Boolean field `on`); other field types and
other transition forms are outside this body and this version.

- **body** — an `application` term with `operator: "state_transition"` and
  `operation.identity: "filament.op.state.transition"`, whose `laws` are exactly
  one `protocol_profile` law equal to the lock's `profile_selections` row of
  that role (so a package carrying a transition selects the protocol profile),
  `member` `{kind: "profile_operator", operator: "transition"}`, `mode` `null`
  and `leaves` empty. The operator `transition` is the one state operator the
  finite-global profile defines
  ([FR-464](FR-464-checked-package-protocol-node-bodies.md)). Its `arguments`
  are exactly these five `binding` terms, in this order:

  | # | Binding | Value |
  | --- | --- | --- |
  | 1 | `anchor` | a `reference` to the `state`/`operation_anchor` node ([FR-342](FR-342-checked-package-operation-anchor-body.md)) of the operation that effects the transition |
  | 2 | `subject` | a `reference` to the `expression`/`query` node, a `filament.op.record.project` application with member `{kind: "field", name, declaration}` over a `filament.op.model.deref` application of the `self` `value`/`parameter` node, that reads the transitioned Boolean field of the anchor's context |
  | 3 | `inputs` | an ordered list: a Group `aggregate` of `reference` terms to the `value`/`parameter` nodes of the operation's parameters, in declared order, empty when the operation has none |
  | 4 | `pre` | optional: a Group `aggregate` of no member or of one `reference` to the `state`/`state_clause` precondition of the operation |
  | 5 | `post` | a `reference` to the `state`/`state_clause` postcondition of the operation |

- **subject binding** — the subject names the model field by the field read
  itself, so its `member.declaration` and `member.name` are the field's
  declaring node and name, resolved by FR-322's "Model-owned members" among the
  exposed effective members of the anchor's context. The field is a
  required-presence, single-valued Boolean field (FR-322 "Model-owned members"
  step 4 gives it the type `scalar_type`/`boolean`): the subject node's
  `semantic_type` is the `scalar_type`/`boolean` node. An optional Boolean
  field has type `Option<Boolean>` (FR-322-AC-31) and a multi-valued one a
  collection type, so neither is a transition subject: a subject node of
  another type refuses `ill_typed`/`operator-ineligible` at the transition
  node, and a projection that declares `Boolean` for such a field refuses the
  same way at the projection (the operation step). The
  anchor's frame ([FR-340](FR-340-checked-package-frame-location.md))
  `modifies` the field, with a `field` entry of that declaring node and name.
  A read of the subject inside the `pre` clause denotes the pre-state value of
  the field and inside the `post` clause its post-state value, as the clause
  position fixes ("Operation anchors, aliases and captures"); the transition
  states no third state.
- **inputs and result** — each input is a Boolean parameter; the transition's
  pre-state Boolean inputs are the Boolean terms of the `pre` clause over the
  subject and the inputs, and its post-state Boolean result is the term of the
  `post` clause. The application's `result_type` is the `scalar_type`/`boolean`
  node and equals the node's `semantic_type`: the claim is a Boolean truth in
  the sense of the catalog's `clause` result form, true when the operation
  carries a state satisfying `pre` (when present) to one satisfying `post`.
- **clause joins** — `pre` and `post` each target a `state_clause` node whose
  anchor is an `operation_anchor` of the same context and operation name as the
  transition's anchor. An execution-point-bearing clause names its own
  point-bound anchor ([FR-342](FR-342-checked-package-operation-anchor-body.md)),
  so the clauses' anchors may differ from the transition's anchor and from each
  other by the execution point only. The transition's `anchor` is the no-point
  anchor of the operation, as an `attempt`'s is (FR-464-AC-17), whether or not
  its clauses carry points; when only one of `pre` and `post` is present and
  carries a point, the no-point anchor still stands for the transition. A
  context-and-operation pair with no no-point anchor in the package therefore
  has no transition.
- **occurrences** — every occurrence has role `claim`, one per declaration
  that checks to this node.
- **dependencies** — FR-322's application-node rule: the unique
  node-id-ascending `reference` targets of the body, so the anchor, subject,
  each input, the `pre` clause when present and the `post` clause.
- **identity** — the node is an application with no `declaration`, so,
  outside every recursion group, its `node_id` is the structural path of
  FR-322's derived-node form. After `"state", "transition"`, the path contains
  each binding name and its operand node in this order: `anchor`, `subject`,
  `inputs`, `pre`, `post`; it then contains the operation identity
  `filament.op.state.transition`, the selected `protocol_profile` definition
  identity, member operator `transition`, operator `state_transition`, and one
  operand segment for the application's `result_type`. It has no second
  `semantic_type` segment: unlike an `expression` node, a `state`/`transition`
  node's result type is not followed by a separate expression `semantic_type`
  position. The literal path is the one in
  `proposals/checked-package-v2/fixtures/positive-state-transition.json`.
  Each referenced node contributes its `node_id`, therefore the anchor's
  context, operation name and execution point, the subject's field and the two
  clauses' conditions. It holds no source region,
  occurrence or source-map entry: re-spelling the source, moving a region or
  adding an occurrence leaves the node id unchanged, while changing the
  field, the operation, an input, `pre`, `post` or the profile selection
  yields a different node. Inside a recursion group it takes FR-322's group
  rule instead, as a state-clause node does.

Placement. A `filament.op.state.transition` application is the body root of a
`state`/`transition` node and nowhere else. The state step checks the
placement of every such application first, in ascending node-id order,
before the anchor checks: an application at the body root of a node that is not
a `state`/`transition` node refuses `ill_typed`/`operator-ineligible` at that
node; an application nested inside a node body or another term is outside
FR-322's body grammar and refuses `malformed_wire` at the nested application at
strict wire validation; and a `state`/`transition` node whose body root is not a
`filament.op.state.transition` application fails the published schema.

Reader order for transition nodes: the state step checks every
`state`/`transition` node after every `state`/`state_clause` node, in
ascending node-id order, and the first failing check is its defect:

1. **Anchor.** The `anchor` target is a declared dependency (a node of the graph absent from `dependencies` is refused `invalid_semantic_graph` at the graph stage, FR-322-AC-96, before this step), else
   `missing_declaration`/`missing-name` for a target that names no node, and a `state`/`operation_anchor` node,
   else `invalid_model_binding`/`malformed-declaration`. The locus is the
   target.
2. **Subject.** The `subject` target is a declared dependency (a node of the graph absent from `dependencies` is refused `invalid_semantic_graph` at the graph stage, FR-322-AC-96, before this step), else
   `missing_declaration`/`missing-name` for a target that names no node, with the shape above (a field
   projection of a dereferenced `self` whose `member.declaration` is the
   declaring node of a field of the anchor's context and whose `self` is of
   type `Reference<C>` for the anchor's context `C`) and a field the anchor's
   frame `modifies`, else `invalid_model_binding`/`malformed-declaration`. A
   subject whose `semantic_type` is not the `scalar_type`/`boolean` node
   refuses `ill_typed`/`operator-ineligible` at the transition node. The
   locus is the subject's target, except for the type refusal.
3. **Inputs.** Each `inputs` target is a declared dependency (a node of the graph absent from `dependencies` is refused `invalid_semantic_graph` at the graph stage, FR-322-AC-96, before this step), else
   `missing_declaration`/`missing-name` for a target that names no node, and a `value`/`parameter` node, else
   `invalid_model_binding`/`malformed-declaration`; the list equals the
   resolved operation's parameters in declared order, each Boolean, else
   `ill_typed`/`operator-ineligible` at the transition node.
4. **Clauses.** Each of `pre` and `post` targets a declared dependency (a node of the graph absent from `dependencies` is refused `invalid_semantic_graph` at the graph stage, FR-322-AC-96, before this step), else
   `missing_declaration`/`missing-name` for a target that names no node, that is a `state`/`state_clause` node
   of clause `precondition` and `postcondition` respectively and satisfies
   "clause joins", else `invalid_model_binding`/`malformed-declaration` at its
   target.
5. **Uniqueness.** No two transition nodes join to one (`anchor`, `subject`)
   pair; the second in ascending node-id order refuses
   `ambiguous_declaration`/`ambiguous-name`.

The profile law, the member operator, the `result_type` and the argument term
families are the application's catalog checks at the operation step, in
FR-322's order ([FR-322-AC-22](FR-322-checked-package-artifact.md)): a missing
or non-protocol law, an undefined operator and a non-Boolean `result_type`
refuse as there.

### Stage boundary for a mismatched profile operator

FR-322's reader order applies the published V2 schema before any step. The
schema pins the member operator of a `filament.op.state.transition` application
to `transition` and enumerates the member operators of a
`filament.op.protocol.control` application without `transition`. A complete
reader therefore refuses these inputs at the schema stage and never reaches
the operation step for them:

- a `filament.op.state.transition` application naming any other operator, and a
  `filament.op.protocol.control` application naming `transition`, refuse
  `malformed_wire`, the locus being the application's node pointer
  `/semantic_graph/nodes/{i}` and `operation/member/operator` the
  `document_pointer` (FR-322-AC-152);
- the operation step still defines `operation-member-mismatch` for the same
  inputs, as the catalog's member check, and a component that runs that step
  alone on an unvalidated document (an operation oracle, a partial reader)
  SHALL refuse them with it. A complete reader never reports it for these
  pairs, because the schema stage precedes it. The schema is deliberately not
  widened: a wider enum would admit a state operator into a protocol node
  and leave the refusal to a later stage for no gain.

`operation-member-mismatch` stays reachable through a complete reader for a
member the schema admits and the lock's profile does not define.

### Several postconditions and preconditions on one operation

A `state`/`transition` node is a Boolean model-field claim over one
(`anchor`, `subject`) pair. It is not the summary of an operation's
postconditions or of its preconditions. An operation anchor may have any
number of `state_clause` nodes of clause `postcondition` and of clause
`precondition` (FSL FR-105-AC-4 adds a second post as one more node on the
same anchor; FSL allows several preconditions, evaluated as a conjunction),
each checked as FR-341 states, and an operation's postconditions (and,
likewise, its preconditions) are the conjunction of its clauses of that kind
whether or not any transition names one of them. A transition's `post` binds
exactly one postcondition and its `pre` at most one precondition, the ones the
producer states for its subject. The producer SHALL emit at most one
transition per (`anchor`, `subject`). A consumer SHALL NOT read a
transition's `post` as the operation's complete postcondition, SHALL NOT read
its `pre` as the operation's complete precondition, and SHALL NOT infer from a
transition that no further postcondition or precondition exists. No
conjunction node is synthesized, so no new canonical order or identity exists
to rule, and the single `post` binding, the at-most-one `pre` and the uniqueness rule are unchanged.

One producer option, not a requirement of this specification: where several
clauses of one kind constrain one subject, the producer that wants a
transition for it states one clause for that subject (the source's own
`post A and B`) and binds that, and the others remain plain clause nodes.
Which option FSL takes is FSL-owned and OPEN (QSL-1163, the first transition
emitter, escalation e38). FSL FR-105 and ADR-012 section 15.4 currently say
FSL emits no `state`/`transition` node from a state clause, so the FSL-authored
part of IR-1052 AC-7 is not closed by this specification.

## Reader order

The state step runs after the frame step (FR-340) and before any operation
refusal ([FR-322](FR-322-checked-package-artifact.md)), after every
graph-shape and declaration refusal. Within it, the
reader first checks the placement of every `filament.op.state.clause`
application, in ascending node-id order; then every
`state`/`operation_anchor` node (FR-342), in ascending node-id
order; then every `state`/`state_clause` node, in ascending node-id
order; then every `state`/`transition` node, in ascending node-id order
("State transition body"). It reports the first defect. For one clause node, the checks run in
this order and the first failing check is its defect:

1. **Anchor.** The anchor's target is a declared dependency of the clause
   node (a node of the graph absent from `dependencies` is refused `invalid_semantic_graph` at the graph stage, FR-322-AC-96, before this step), else `missing_declaration`/`missing-name` for a target that names no node; for an invariant or a
   constraint it is a `model`/`object_type`, `model`/`process` or
   `model`/`state_machine` node and
   for a precondition or postcondition a `state`/`operation_anchor` node, else
   `invalid_model_binding`/`malformed-declaration`. The locus is the anchor's
   target.
2. **Parameters.** Each parameter reference, in aggregate order, targets a
   declared dependency (a node of the graph absent from `dependencies` is refused `invalid_semantic_graph` at the graph stage, FR-322-AC-96, before this step), else `missing_declaration`/`missing-name` for a target that names no node, that is
   a `value`/`parameter` node, else `invalid_model_binding`/
   `malformed-declaration`. The locus is the offending target.
3. **Signature.** The parameter count and each parameter's type equal the
   table above, else `ill_typed`/`operator-ineligible` at the clause node.
   `self` is checked first, then a data `result` when present, then the
   operation's value parameters in declared order, omitting only resolved
   clock members with no data part as defined above. Unresolved or malformed
   slots refuse before filtering, and every remaining type is checked
   strictly. A constraint is checked as an invariant.
4. **Execution point.** When present, the point has FR-322's exact closed
   shape. `invariant` and `constraint` take `initialization{name}` or
   `handler{name}`; `precondition` and `postcondition` take `pre{operation}`
   or `post{operation}`. The name equals the checked source anchor, and an
   operation clause's point equals its `operation_anchor` point. A malformed,
   mismatched or inapplicable point refuses
   `invalid_model_binding`/`malformed-declaration` at the clause node.

The Boolean condition, the operand families and the `result_type` are the
application's catalog checks, reported at the operation step in FR-322's
order: a condition of a non-Boolean family and a `result_type` naming a
non-Boolean node each refuse `ill_typed`/`operator-ineligible`.

### Clause population bounds

For each local invariant, precondition or postcondition occurrence, the
producer SHALL carry the FR-322 "Clause population bounds" group. It
includes every finite population in the exact FR-825 operation-contract
requirement record, including the context population even when the clause
has no reachability term. For each local state constraint occurrence,
the producer SHALL carry the bound group and its independent complete
population census under the same FR-322 rule. A constraint is a method
parameter under FSL FR-158 and produces no FR-825 requirement record,
request or obligation. There is no additional argument to the state
clause application. Synthetic imported-operation state nodes carry
neither group.

Before charging clause evaluation, the evaluator SHALL check the admitted
observation environments in the order of the carried bounds. For each
bound it checks current, pre and post, in that order, for every phase
that supplies an admitted environment. It counts the original selected
population, independently of whether evaluation would visit a
reachability. The first count above the maximum refuses
`cardinality_out_of_bound`/`above-maximum`, with the count, `bound` of
`[0, N]` and `collection` of `set`. A count equal to `N` passes this
check. Existing intake and identity checks precede observation evaluation.

For a constraint selected in a model-check request for a model or protocol
subject, `holds_constraint` SHALL perform this check on the admitted live
environment before evaluating the constraint for each object. Preserve
FSL FR-158's object order, admission and funding stops, and work already
charged. An exceeded bound stops expansion with its typed refusal. Only
a completed false body can establish a boundary state.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-341-AC-29 | Through source and strict package execution, a clause over an authored context bound with no reachability evaluates alike at `N`, and at `N + 1` both routes refuse `cardinality_out_of_bound`/`above-maximum` with the same bound and count before clause evaluation. A second control has context and walked bounds, including both exceeded at once. Both routes report the same first bound and phase using the captured bound order and current/pre/post order. | Test |
| FR-341-AC-30 | For model and protocol subjects, source and strict package runs of the same selected constraint agree at `N` and refuse the same way at `N + 1`. No excess produces a boundary state or evaluates the offending object's constraint body. Earlier stops and prior charges are retained. Deleting the constraint's required census or bound group refuses intake. An invariant and a constraint with equal conditions carry separate groups, and only the invariant has an FR-825 record. | Test |
| FR-341-AC-21 | An imported operation with two kept requires and one kept ensures emits precondition positions 0 and 1 and postcondition position 0 through the existing state-clause and no-point anchor shapes. The exact selected model, original own operation, checked Boolean condition, parameter types/order and result binder survive reading and writing; no raw source parsing supplies them. Equal conditions at requires positions 0 and 1 remain different structural nodes. | Test |
| FR-341-AC-22 | The schema admits imported_operation exactly as the closed object {position: u64}. A missing position, additional member, negative, fractional or greater-than-u64 position is malformed_wire; no implicit position is admitted. An ordinary clause without this member retains its existing shape and means no imported membership. | Test |
| FR-341-AC-23 | An imported clause naming no operation refuses missing_declaration/missing-name through the anchor join. Imported membership on an invariant or constraint, a source-declared context, or any point-bearing clause/anchor refuses invalid_model_binding/malformed-declaration at the clause node, after earlier joins. No failure returns an admitted package. | Test |
| FR-341-AC-24 | Two imported clauses at one resolved operation/kind/position refuse ambiguous_declaration/ambiguous-name at the second by node-id order. Exact membership is checked against selected-model own operations, original pre/post clause ids and admitted languages, including absent groups: [OCL, filament] expects [1], two Filament entries expect [0,1], and dropping the middle, tail, whole kind or operation refuses invalid_model_binding/malformed-declaration at /semantic_graph/nodes/{i}, the selected model_root at its actual graph index and node locus. An extra or foreign-entry position refuses that code/cause at its supplied clause. Reversed clause ids preserve original list positions while retaining FR-208 evaluation order. Empty expected sets need no node. | Test |
| FR-341-AC-25 | An imported-only package has one claim occurrence at ordinal zero per imported clause and genuine clause-text source-map/StateCondition use-location rows, without a claim_names row or requestable unit claim. Adding an ordinary named clause preserves only that clause's lookup eligibility. Writer/reader round trip preserves SourceRef {authority: selected model_root.owner.identity, identity: original clause DeclarationKey.node}, real clause.text byte region and source-relative path under its authenticated ModelOperationClause root. Missing parser capture refuses emission, while unavailable original-artifact bytes do not. Missing required imported use-location coverage refuses admission under FR-322. | Test |
| FR-341-AC-26 | For an imported clause whose exact UTF-8 text is five bytes, regions [0,5] and a captured expression region within it admit under the selected model/clause SourceRef. A region ending at six, a region starting past the text end, or a different source refuses invalid_package/invalid-value at its exact /source_map/{i}/regions/{j}. Non-ASCII clause text uses UTF-8 byte length. A parser wrapper's offset and model-supplied original-artifact line/column never supply byte provenance; source/package results report the same clause-text locus and no fabricated original-artifact byte zero. | Test |
| FR-341-AC-1 | A `state`/`state_clause` node's body is a `filament.op.state.clause` application with operator class `state_clause`, a `{kind: "state_clause", clause}` member whose `clause` is `invariant`, `constraint`, `precondition` or `postcondition`, and three arguments: an `aggregate` of one or more `reference` terms, a `reference`, and the condition. A body that is another clause application, names another identity or operator class, carries another member kind or clause value, or whose first or second argument has another term shape fails the published schema. | Test (TC-233) |
| FR-341-AC-2 | Every occurrence of a `state`/`state_clause` node has role `claim`; an occurrence of another role fails the published schema. | Test (TC-233) |
| FR-341-AC-3 | The anchor of an invariant is a declared `model`/`object_type`, `model`/`process` or `model`/`state_machine` dependency and the anchor of a precondition or postcondition a declared `state`/`operation_anchor` dependency; an invariant anchored at an operation anchor and a precondition anchored at an object type refuse `invalid_model_binding`/`malformed-declaration` at the anchor's target. | Test (TC-233) |
| FR-341-AC-4 | Each parameter reference targets a declared `value`/`parameter` dependency, else it refuses `invalid_model_binding`/`malformed-declaration` at its target; `self` has type `Reference<C>` for the clause's context `C` (an object type, a process or a state machine), and an invariant binds `self` alone; a `self` of another type and an invariant binding a second parameter refuse `ill_typed`/`operator-ineligible` at the clause node. | Test (TC-233) |
| FR-341-AC-5 | A precondition binds `self` and then the resolved operation's value parameters; a postcondition binds `self`, then the operation's data result when it has one, then its value parameters; resolved clock members with no data part have no binder. For `Order.scaled(n: Integer): Integer`, `[Reference<Order>, Integer]` is the precondition's list and `[Reference<Order>, Integer, Integer]` the postcondition's, and `Order.reset()` with no result gives `[Reference<Order>]`. A missing value parameter, a missing data result, a `self` of another object type and a value parameter of another type each refuse `ill_typed`/`operator-ineligible`. | Test |
| FR-341-AC-27 | Real precondition and postcondition state clauses for `Work(c: Clock)` bind only `[self]`, and for `Work(c: Clock, n: Integer)` bind `[self, n]`, and are admitted. A Clock result adds no binder; a data result still precedes the value parameters. An invented Clock binder or a missing data binder beside a Clock parameter refuses `ill_typed`/`operator-ineligible` at the clause node. | Test |
| FR-341-AC-28 | Omitting clock members with no data part preserves authentication of the original operation and anchor. The omission includes resolved guarded or optional clock places and clock-only collections; `Work(c optional Clock, n: Integer)` binds `[self, n]`. `Reference<Clock>` and types with a data part retain binders. An unresolved or malformed parameter or result slot refuses before filtering; a missing value-type node alone does not authorize omission. Every remaining value parameter and data result must have exactly its resolved type, and a clock member does not conceal a wrong data parameter or result type. | Test |
| FR-341-AC-6 | A `filament.op.state.clause` application at the body root of a node other than a `state`/`state_clause` node refuses `ill_typed`/`operator-ineligible` at that node; a `filament.op.state.clause` application nested inside a node body or inside another term fails the V2 schema and refuses `malformed_wire` at the nested application. | Test (TC-233) |
| FR-341-AC-7 | The published clause package's invariant and precondition are admitted by the state step; the state step reports anchor defects before clause defects, and runs after the frame step and before the operation step. | Test (TC-233) |
| FR-341-AC-8 | A `state`/`transition` node's body root is a `filament.op.state.transition` application; a `state`/`transition` node whose body root is another clause application fails the published schema. | Test (TC-233) |
| FR-341-AC-9 | The operation catalog holds `filament.op.state.clause` with operator class `state_clause`, operands `aggregate`, `object`, `boolean`, result `clause`, no laws, no mode and the `state_clause` member kind, and the V2 schema enumerates the identity, the operator class and the member kind; each published state clause application is admitted by the operation step. | Test (TC-233) |
| FR-341-AC-10 | A `value`/`parameter` node's body is an `aggregate` of exactly two bindings, `name` (a `text` literal) and `level` (an `integer` literal), in that order, and every occurrence has role `expression`; a body with the bindings reordered, a non-text `name`, a non-integer `level`, a missing binding and an occurrence of another role each fail the published schema. | Test (TC-233) |
| FR-341-AC-11 | A process `Flow` with field `n` and operation `go(): Integer` admits an invariant anchored at the `model`/`process` node binding `[Reference<Flow>]`, a precondition of `go` binding `[Reference<Flow>]` and a postcondition of `go` binding `[Reference<Flow>, Integer]`, whose anchor is the `go` operation anchor of context `Flow`; a state machine `Gate` with operation `toggle()` admits an invariant anchored at the `model`/`state_machine` node binding `[Reference<Gate>]` and a postcondition of `toggle` binding `[Reference<Gate>]`; the `Reference<Flow>` and `Reference<Gate>` nodes are `composite_type`/`reference` nodes over the process and state-machine declaration nodes. | Test (TC-233, TC-280) |
| FR-341-AC-12 | A clause on a process or a state machine refuses as one on an object type does: an invariant anchored at an operation anchor, and a precondition anchored at the process node, refuse `invalid_model_binding`/`malformed-declaration` at the anchor's target; a `self` of `Reference<Other>` for another declaring type, a missing operation parameter and a missing result each refuse `ill_typed`/`operator-ineligible` at the clause node; an invariant anchored at a record value type, an event type, a persistence interface or a systems interface refuses `invalid_model_binding`/`malformed-declaration` at the anchor's target. | Test (TC-233, TC-280) |
| FR-341-AC-13 | The published clause package's invariant node with its kind member's `clause` rewritten to `constraint`, validates against the V2 schema and is admitted by the state step, as a constraint is checked as an invariant; the same constraint anchored at an operation anchor refuses `invalid_model_binding`/`malformed-declaration` at the anchor's target, and one binding a second parameter refuses `ill_typed`/`operator-ineligible` at the clause node. An invariant and a constraint with equal bodies have different node ids, because the kind member is part of the body. | Test (TC-233) |
| FR-341-AC-14 | The state-clause member admits each closed `execution_point` variant: initialization/handler on an invariant, pre/post on an operation clause; it refuses an unknown variant, extra member, missing anchor name, an inapplicable point, or a name that disagrees with the checked source/operation anchor. Equal clause bodies with different accepted points are different bodies; the same point round-trips unchanged. | Test (TC-233) |
| FR-341-AC-15 | A `state`/`transition` node's body is a `filament.op.state.transition` application with operator class `state_transition`, one `protocol_profile` law, `member` `{kind: "profile_operator", operator: "transition"}`, `null` mode, empty leaves, a Boolean `result_type`, and exactly the five bindings `anchor`, `subject`, `inputs`, `pre`, `post` in that order, where `anchor`, `subject` and `post` are references, `inputs` an aggregate of references and `pre` an aggregate of at most one reference; every occurrence has role `claim`. A body with the bindings reordered, one missing or added, `pre` holding two references, an aggregate `subject`, another member operator, another law role, a mode, or an occurrence of another role fails the published schema (`malformed_wire`); the operation step, run alone on a document the schema was not applied to, refuses another profile operator as `operation-member-mismatch` (FR-341-AC-19). | Test (TC-233) |
| FR-341-AC-16 | The state step refuses a transition node with the first defect in this order, each at its stated locus: a transition application at the root of another node (`ill_typed`/`operator-ineligible` at that node); an `anchor` that is not a declared `operation_anchor` dependency; a `subject` that is not a declared field projection of a dereferenced `Reference<C>` `self` of the anchor's context, or whose field the anchor's frame does not modify (`invalid_model_binding`/`malformed-declaration`), or whose type is not the required single-valued Boolean node, such as an optional Boolean field typed `Option<Boolean>` or an Integer field (`ill_typed`/`operator-ineligible` at the node); an `inputs` list that is not the operation's Boolean parameters in declared order; a `pre` or `post` that is not the operation's precondition or postcondition state clause, including one anchored at another context or operation; and a second transition over the same `anchor` and `subject` (`ambiguous_declaration`/`ambiguous-name`). | Analysis |
| FR-341-AC-17 | The published `positive-state-transition.json` package, whose transition is `Switch.set(flag: Boolean)` over the required Boolean field `on` of `acme/orders` with precondition `flag \|\| on` and postcondition `on`, validates against `schema.json`, is admitted by the operation step for every application, the subject projection included. Rewriting the anchor's operation name changes the ids of the anchor, both clauses and the transition; rewriting the subject's field, `pre`, `post` or the profile selection changes the transition id; moving a source-map region leaves every node id unchanged. | Test (TC-233) |
| FR-341-AC-18 | A `filament.op.state.transition` application nested inside a node body or another term fails the V2 schema (`malformed_wire` at the nested application), and a `state`/`transition` node whose body root is another application or term fails the V2 schema; the state step refuses a transition application at the root of any other node as `ill_typed`/`operator-ineligible` at that node, before any anchor check. | Test (TC-233) |
| FR-341-AC-19 | For the published `positive-clause-operations.json` and `positive-state-transition.json` packages, a `filament.op.protocol.control` application naming operator `transition` fails the published schema and a complete reader refuses it `malformed_wire` with the application's node pointer `/semantic_graph/nodes/{i}` as the locus and `operation/member/operator` as the `document_pointer` (FR-322-AC-152); a `filament.op.state.transition` application naming `sequence` fails the schema likewise; the operation step run alone on either edited document refuses `invalid_package`/`operation-member-mismatch` at the application. The schema is not widened. | Test (TC-233) |
| FR-341-AC-20 | A package whose operation anchor has two `postcondition` `state_clause` nodes and one transition binding either one as `post` is admitted, and likewise for two `precondition` nodes and `pre`; a transition's `post` and `pre` do not stand for the operation's complete postcondition or precondition, and two transitions over one (`anchor`, `subject`) refuse `ambiguous_declaration`/`ambiguous-name` whichever clauses each binds. How FSL's first transition emitter chooses its clause (for example one source-stated `post A and B`) is FSL-owned and OPEN (QSL-1163, e38); this criterion does not close the FSL-authored part of IR-1052 AC-7. | Analysis |

## Dependencies

- [FR-322](FR-322-checked-package-artifact.md) owns the `semantic_graph`,
  the operation catalog, the application-node dependency rule and the reader's
  refusal order this artifact adds the state step to.
- [FR-342](FR-342-checked-package-operation-anchor-body.md) owns the
  `state`/`operation_anchor` body a precondition or postcondition is
  anchored at, and the operation it resolves.
- [FR-340](FR-340-checked-package-frame-location.md) owns the
  `state`/`frame` body.
- [FR-464](FR-464-checked-package-protocol-node-bodies.md) owns the
  protocol profile's operator catalog, which names the one `transition`
  operator a state transition applies.
- [AD-006](../../assurance/AD-006-model-graph-state-contracts.md) owns
  invariants, preconditions and postcondition anchors as a model feature,
  and [FR-382](../../functional/analysis/FR-382-select-state-space-reductions.md)
  owns the state constraint;
  `proposals/filament-v1/state-contract.md`'s "Operation anchors, aliases and
  captures" fixes which values each clause binds.
- [FR-047](../../functional/foundation/FR-047-emit-typed-located-causes.md)
  requires each refusal to carry a stable catalogued cause and an exact
  locus.

## Status

Accepted complete-V1 boundary value contract for the `state`/`state_clause`
node body, the `value`/`parameter` node body and the Boolean model-field
`state`/`transition` node body above.
