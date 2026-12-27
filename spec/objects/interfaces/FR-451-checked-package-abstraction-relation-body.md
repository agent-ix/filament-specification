---
id: FR-451
title: "Checked-package abstraction relation body"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-322
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-353
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-450
    type: references
  - target: ix://agent-ix/filament-specification/FR-342
    type: references
  - target: ix://agent-ix/filament-specification/FR-152
    type: references
  - target: ix://agent-ix/filament-specification/FR-047
    type: references
---

# FR-451: Checked-package abstraction relation body

## Description

When a checked package carries an
[FR-450](../../functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md)
abstraction relation declaration, the producer SHALL emit it as one
`filament.checked-semantic-graph/v2` node with `node_tag: "correspondence"` and
`semantic_form: "abstraction_relation"`, whose body carries every binding
with its key and value, and the reader SHALL refuse a node whose joins below
do not hold with the first refusal in the order below. The node is the only
carrier of the relation: a generator reads the relation from it and from
nothing else.

## Properties

- **body** — `{term: "abstraction_relation", objects, populations, frames,
  relationships?}`, the first four members required and `relationships`
  optional; each
  array may be empty. Absence of `relationships` means no relationship
  bindings, preserving packages written before this member was introduced:
  - `objects` — one entry per object binding:
    `{type: NodeRef, rust_type: RustPath, identity?: {field: RustField},
    constructor?: {path: RustPath, arguments: [Identifier]}, fields: [{name: Identifier, rust_field?: RustField, getter?: RustPath, conversion?: {forward: RustPath, inverse: RustPath}, view: ValueView}]}`;
  - `populations` — one entry per population binding:
    `{population: NodeRef, collection: RustPath}`;
  - `frames` — one entry per operation binding:
    `{context: NodeRef, operation: Identifier, function: RustPath,
    receiver: RustReceiver, parameters: [{name: Identifier,
    rust_parameter: RustIdentifier, view: ValueView}], result_view: ValueView | null, outcomes?: [{path: RustPath, tag: Identifier}], type_arguments?: [RustPath], effects?: [Identifier], executor?: RustPath}`.
  - `relationships` — when present, one entry per relationship binding:
    `{relationship: NodeRef, collection: RustPath, source: RustField,
    target: RustField, source_position: RustField | null,
    target_position: RustField | null}`. `source` and `target` select the
    direct Rust fields for the two endpoint references. Each non-null position
    selects the direct Rust field for that ordered end; the position fields
    are null exactly for unordered ends.
- **ValueView** — `{type: NodeRef, members: [{name: Identifier |
  CanonicalTuplePosition, rust_name: RustField, view: ValueView}]}` naming the
  exact effective FSL value type or declaration
  and recursively mapping its members. For record fields, enum cases and union
  variants, `name` is an `Identifier`. For a tuple member, `name` is the
  canonical decimal string matching `^(0|[1-9][0-9]*)$` for its zero-based
  tuple position (`"0"`, `"1"`, and so on). The schema admits either
  spelling; the reader resolves `type` first and accepts a decimal position
  name only when that target is a tuple.
  Every `type` target is a declared dependency of this node. When source omits
  `means` for an unambiguous identity mapping, the producer emits the unique
  corresponding FSL type here. An explicit source `means` value and every
  member rename are emitted unchanged. Same-named record or enum members are
  carried as identity name pairs. Scale, unit, text profile, collection kind
  and member identity are preserved by the selected type and recursive map;
  a reader or consumer does not infer them from Rust types. `members` is empty
  for a scalar except for the Rational record view below. Each field,
  parameter and non-unit result has one `ValueView`,
  including identity mappings; `result_view` is `null` only when the operation
  returns no value.
- **Identity projection.** `identity` is absent for a legacy source binding
  without `identity field`; when present it contains the authored direct Rust
  field spelling unchanged. Its key is not an additional node reference. A
  consumer resolves the field and obtains the exact nonempty UTF-8 object key
  described by FR-353. The key, selected model universe and checked
  most-specific object type form the object reference identity. Absence is
  compatible for items that do not need object identity; an item that needs
  it applies FR-353's scoped missing-binding refusal. The checked package
  reader cannot establish the Rust field's value type or lifetime stability;
  the target resolver and backend enforce FR-353's binding contract.
- **Relationship projection.** A relationship entry targets its selected
  FR-322 `relation`/`relationship` declaration and names one Rust collection
  plus direct `source` and `target` fields and the ordered-end selectors.
  The endpoint fields resolve through the object identity bindings. A
  non-null position field is required for each FR-152 ordered end, and a null
  position is required for each unordered end. The order, direction,
  endpoint types, multiplicity and duplicate-row meaning come from FR-322 and
  FR-152, not the wire row order or inferred Rust member names. A relationship
  not bound in the node remains unbound under FR-353; old nodes without the
  `relationships` member represent no relationship bindings.
- **Rational record view** — For the FR-450 mapping of a Rust record to
  Rational, the producer SHALL emit exactly two entries, `denominator`
  then `numerator`, including identity name pairs. Each child has empty
  `members` and targets the same FR-322 builtin `scalar_type` of form
  `integer`. The producer SHALL include that node if absent and list it
  once among the relation's dependencies. The ordinary recursive operand
  order applies. The signed Rust member widths bound the raw parts. Only
  the reduced quotient is subject to the enclosing Rational bounds.
  A Rational view with empty `members` retains its scalar meaning and
  existing capability checks.
- **RustPath** — an array of one or more `RustIdentifier` strings, the
  path's segments in order. **RustField** is a `RustIdentifier` or a
  canonical tuple-field index string. **RustReceiver** is `"self"` or a
  `RustIdentifier`. Each string has FR-450's "Rust spellings" syntax.
- **Keys.** An object entry's key is its `type` target, a `model`/
  `object_type` node, whose node id is the object type's AD-006
  effective-declaration key carried as its `ModelOwner` (FR-322
  "Model-owned members"). A population entry's `population` value is the
  `node_id` of its target `relation`/`population` node, not the population's
  declaration key directly, its member type, a collection node, or a scalar
  text node. The target is the FR-322 "Population references" node: its
  `owner` is `{kind: "model", identity, node}`, where `identity` is the
  selected domain package identity and `node` is the population declaration's
  IR identity; its `node_tag`/`semantic_form` are `relation`/`population`, its
  body is `{term: "aggregate", members: []}`, its `semantic_type` is its own
  `node_id`, and its `dependencies` are empty. Its `node_id` is the
  structural id of FR-322, `{package, path, ordinal}`, whose `path` is the
  population's declaration path. It therefore identifies the declaration
  through its `ModelOwner`, while the enclosing abstraction relation's
  `dependencies` includes this target node id. The P7/P8 cases in
  [model-owner-form-vectors.json](../../../proposals/checked-package-v2/model-owner-form-vectors.json)
  are two concrete cases: `acme/runs/counters` targets P7 and
  `acme/runs/archive` targets P8. Both use the same node shape and package
  identity, but their declaration paths produce distinct owner nodes and
  target ids. A
  frame entry's key is the
  operation key: its `context` target, a `model`/`object_type` node, and
  its `operation` identifier, the same pair a `state`/`operation_anchor`
  node binds
  ([FR-342](FR-342-checked-package-operation-anchor-body.md)). The FR-013
  frame and FR-012 anchor identities of that operation are the `state`/
  `frame` and `state`/`operation_anchor` nodes FR-342 joins to the same
  pair; the entry carries neither, and binds an operation whether or not
  the package holds those nodes.
- **semantic_type** — the node's own `node_id`.
- **dependencies** — exactly the unique, node-id-ascending set of every
  `type`, `population`, `context` and `relationship` target and every
  recursively nested `ValueView.type` target in the body.
- **occurrences** — every occurrence has role `declaration`, at the
  `abstraction-decl` it was produced from.
- **node_id** — the structural node id of FR-322. This node has no
  `declaration`, so its path is derived as
  `[correspondence, abstraction_relation, ...operands]`. FR-322 assigns its
  operand slots by first occurrence in the node's RFC 8785 serialization.
  Within each `ValueView`, the `members` key sorts before `type`; visit its
  member entries in array order and recursively visit each member's `view`
  before visiting the enclosing view's `type`. The order is therefore
  `frames[].context`, parameter-view descendants then parameter-view types,
  result-view descendants then result-view types, object field-view descendants
  then field-view types, `objects[].type`, `populations[].population`, and
  `relationships[].relationship`.
  Repeated targets reuse their first slot.
  The exact path and operand-row encoding is FR-451-AC-9. Its package and
  ordinal follow FR-322. No hash of the body is computed; a rebinding is a
  different checked-package value, and two checked packages are the same
  package only when their values are equal (FR-322).

### Adapter members

Exactly one of `rust_field` and `getter` is present. Either satisfies field selection below. Encode FR-450 construct, get, via, cases, types, effects and executor respectively as constructor, getter, conversion, outcomes, type_arguments, effects and executor. Map via and inverse in that order. Both paths are mandatory when conversion is present. Require each tag to resolve to a distinct member of the union named by result_view and exhaust its members. Match each nested constructor payload to that member in declaration order. Seal both conversion receipts and the getter view identity at preparation. Use RustPath segment arrays including nested variants. Omit absent suffixes and apply FR-450 defaults. Null is illegal. Only effects admits an empty list, declaring no writes.

Preserve argument order. Sort outcomes by UTF-8 path segments then tag and effects by UTF-8 name. Reject duplicate constructor names, paths, tags or effects, noncanonical order, unknown members and wrong forms at the first offending pointer. Resolve against the original object and frame. Require exact field coverage and payload agreement. Retain every member in identity and replay. Apply FR-450 semantic refusals and check Rust at preparation.

## Canonical order

`objects` is sorted ascending by its `type` node id, `populations` by its
`population` node id, and `frames` by its `context` node id and then its
`operation` as UTF-8 bytes, each node id compared in ascending node-id
order. When present, `relationships` is sorted ascending by its
`relationship` node id. `fields`
and `parameters` are sorted ascending by `name` as UTF-8 bytes. Each
`ValueView.members` array is sorted ascending by `name` as UTF-8 bytes,
including tuple positions. Tuple names therefore use lexical byte order
(`"10"` precedes `"2"`); this array order does not change the position named by
each string. A member array out of this order refuses `invalid_semantic_graph`,
as FR-322-AC-10
does for every other noncanonical order.

## Reader order

The abstraction step runs after the state step of
[FR-341](FR-341-checked-package-state-clause-body.md), over every
`correspondence`/`abstraction_relation` node in ascending node-id
order. For one node, the checks run in this order and the first failing
check is its defect:

1. **Identity.** The node's `semantic_type` is its own `node_id` and
   its `dependencies` are exactly the body's key and recursively nested
   `ValueView.type` targets, else
   `invalid_semantic_graph`.
2. **Order.** The canonical order above holds, else
   `invalid_semantic_graph`.
3. **Targets**, entry by entry in body order (`objects`, `populations`,
   `frames`, and `relationships` when present): a target that is not a
   declared dependency
   refuses `missing_declaration`/`missing-name`; a `type` or `context` target
   that is not `model`/`object_type`, a `population` target that is not
   `relation`/`population`, or a `relationship` target that is not
   `relation`/`relationship`, refuses `invalid_model_binding`/
   `malformed-declaration`; a target whose `ModelOwner` names no selected
   declaration of its kind was refused earlier by FR-322's
   owner join (`missing_declaration`/`missing-selection`). The locus is the target.
4. **Views and members**, entry by entry in the same order: each `ValueView.type`
   is the effective declared FSL value type of its model field, parameter or
   operation result; recursive member names resolve in that type. For tuple
   types, each `name` is a canonical decimal string naming an existing
   zero-based position; for record, enum and union types, each `name` resolves
   as an `Identifier`. For a Rational with nonempty `members`, the reader
   SHALL require both part names exactly once, distinct Rust fields and
   the two terminal Integer views specified above. A missing, repeated
   or foreign part or an incorrect child view refuses
   `invalid_model_binding`/`malformed-declaration` at that view.
   Each `rust_name` resolves in the Rust member, and
   unchanged names have equal `name`/`rust_name`. A target missing from
   dependencies refuses
   `missing_declaration`/`missing-name`, and a non-value or inconsistent type
   refuses `invalid_model_binding`/`malformed-declaration`. Two `fields` entries of
   one object entry with equal `name` refuse `invalid_model_binding`/
   `conflicting-binding` naming both entries and the name; otherwise, a
   `fields` name that is not an effective field member of the object type; a frame `operation`
   that does not resolve as FR-342 "Operation resolution" resolves an
   anchor's operation, with that section's refusals; a `parameters` list
   that is not exactly the operation's declared parameters; two
   `rust_parameter` values that are equal, or one equal to the `receiver`;
   or a Rust string not of its syntax: `invalid_model_binding`/
   `malformed-declaration` at the entry, unless FR-342's resolution gives
   its own code. An `identity.field`, `source`, `target` or non-null position
   must have FR-450 Rust-field syntax. For each relationship row, the reader
   checks that `source` and `target` correspond to the direct FR-152 ends and
   that each position is non-null exactly when that end is ordered. The target
   resolver establishes that the selected Rust fields exist, that endpoint
   fields carry references of the declared endpoint types, and that position
   fields are lossless non-negative integers; neither reader nor resolver
   infers those facts from Rust spelling.

Once every node's own checks hold, the reader checks package-wide key
uniqueness over all `correspondence`/`abstraction_relation` nodes, in
ascending node-id order and body order: the second entry to claim an
object, population, relationship or operation key refuses `invalid_model_binding`/
`conflicting-binding`, naming both entries and the key (FR-353-AC-4).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-451-AC-1 | A package produced from FR-450-AC-1's declaration holds exactly one `correspondence`/`abstraction_relation` node whose body validates against the published schema and yields the same keys, values and recursive value views the source declared; tuple `ValueView.members` use canonical decimal position strings as `name` and `RustField` as `rust_name`, while record fields, enum cases and union variants retain `Identifier` names and their existing Rust-member checks. Tuple names that are noncanonical or do not name an existing position, and non-identifier names for record, enum or union members, refuse in the reader. A body missing `frames`, a `RustPath` that is an empty array, a frame entry without `receiver`, a field/parameter without `view`, a frame without `result_view`, a non-unit result without a view, and an occurrence of role `anchor` each fail the schema or reader. | Test (TC-412) |
| FR-451-AC-2 | A frame entry keyed by (`ConfigVersion`, `attemptUpdate`) is admitted in a package that holds no `state`/`frame` node for that operation; in a package that holds one, the entry's pair equals that frame's `operation_anchor` pair. | Test (TC-412) |
| FR-451-AC-3 | A node whose `dependencies` omit a body target, or whose `objects` are out of node-id order refuses `invalid_semantic_graph`. | Test (TC-412) |
| FR-451-AC-4 | A `type` target naming a `relation`/`population` node and a `population` target naming an object type refuse `invalid_model_binding`/`malformed-declaration` at the target; a target missing from `dependencies` refuses `missing_declaration`/`missing-name`; a frame `operation` the context only inherits refuses `invalid_model_binding`/`malformed-declaration`; a `parameters` list missing a declared parameter refuses `invalid_model_binding`/`malformed-declaration` at the entry. | Test (TC-412) |
| FR-451-AC-5 | Two nodes that bind one object key refuse `invalid_model_binding`/`conflicting-binding` naming both entries and the key, at the second in ascending node-id order. | Test (TC-412) |
| FR-451-AC-6 | Recompiling an unchanged unit gives the same node id; changing one field's `rust_field` changes the compiled package. | Test (TC-412) |
| FR-451-AC-7 | An object entry holding two `fields` entries named `version`, bound to different Rust fields, refuses `invalid_model_binding`/`conflicting-binding` naming both entries and `version`. | Test (TC-412) |
| FR-451-AC-8 | The `population` value of an abstraction entry is the `node_id` of the FR-322 population declaration node: the P7 `counters` case and P8 `archive` case each admit the exact `relation`/`population` node, owner, empty aggregate body, self `semantic_type` and empty dependencies in `model-owner-form-vectors.json`; the enclosing relation depends on that node id. The two targets remain distinct although they share package identity and node shape. A member-type or text-literal node used in place of either target refuses `invalid_model_binding`/`malformed-declaration` at the target. | Test (TC-412) |
| FR-451-AC-9 | For a `correspondence`/`abstraction_relation` node, its node-held `node_id.path` is exactly `["correspondence", "abstraction_relation", {"operand": s1}, ..., {"operand": sn}]`, where `n` is the number of distinct key and recursively nested value-type targets and `s1` to `sn` are the operand-row slots of those targets in the order listed below. Resolve slots by first occurrence in RFC 8785 serialization order: `frames[].context`; for each parameter and result view, each `members[].view` recursively before the enclosing view's `type`; for each object field view, each `members[].view` recursively before the enclosing view's `type`, then `objects[].type`; then `populations[].population`; then `relationships[].relationship`. The `ValueView.members` key precedes `type`, the `objects[].fields` key precedes `type`, and member entries use their array order. Repeated targets reuse their first slot. This order takes precedence over structural node-id order. Slots are numbered by first occurrence over the node's whole serialization, including operands inside embedded ids (FR-322 "Operand index segments"). When no embedded id holds an operand, `s1` to `sn` are 0 to n-1. In the V1-BACK-021 positive vector the row is `[Integer, view type, Order]` and the path operands are 1 and 2. The nested-record vector in TC-412 has a parameter view whose nested integer target precedes its enclosing record type target, making this order observable. Changing only a Rust spelling or frame operation identifier leaves the path and operand row unchanged. Replacing a key or value-type target while preserving the distinct-target occurrence pattern, which includes the operands of embedded ids, leaves the path unchanged and changes the corresponding operand-row entry; adding or removing a distinct target adds or removes its operand slot. | Test (TC-412) |
| FR-451-AC-10 | The Rational record view carries both names in byte order and two empty Integer child views. A single part, duplicate name, foreign name, repeated Rust field, wrong child type or nested child refuses `invalid_model_binding`/`malformed-declaration`. An empty scalar view remains unchanged. | Test (TC-412) |
| FR-451-AC-11 | An object entry may omit `identity` for compatibility; when present it has exactly one `field` containing the source spelling. The reader preserves that field unchanged and does not infer identity from a Rust type, business field or collection position. A package using only the prior required members remains admitted. | Test (TC-412) |
| FR-451-AC-12 | A relationship row has exactly one target, collection, source and target field, plus nullable source and target positions. Its target is a declared `relation`/`relationship` dependency; its position members are non-null exactly for FR-152 ordered ends. Rows are canonical by relationship target. Removing `relationships` remains valid and means no relationship bindings; a present empty array has the same binding meaning. | Test (TC-412) |
| FR-451-AC-13 | FR-450-AC-13 emits all seven members. Re-encode identically. Reject both selectors, neither, duplicate path, unordered effects and null executor. Argument permutation changes identity. | Test |

## Dependencies

- [FR-322](FR-322-checked-package-artifact.md) owns the graph, node ids,
  model-owned member resolution and the reader's
  refusal order.
- [FR-353](../../functional/ir-proof/FR-353-declare-abstraction-relation.md)
  owns the relation's meaning and refusals.
- [FR-450](../../functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md)
  owns the source form and its static checks.
- [FR-152](../../functional/type-model/FR-152-bind-systems-model-structures.md)
  defines relationship end order and the position requirements checked by the reader.
- [FR-342](FR-342-checked-package-operation-anchor-body.md) owns the
  operation resolution the frame entries share.
- [FR-047](../../functional/foundation/FR-047-emit-typed-located-causes.md)
  requires each refusal to carry a stable catalogued cause and an exact
  locus.

## References

- filament-spec-language ADR-017 §3 AR-2 and AR-4, §6 Q-2 and Q-7.
- Specification tickets STD-116, STD-121.

## Status

Proposed complete-V1 boundary contract for the abstraction relation node.
