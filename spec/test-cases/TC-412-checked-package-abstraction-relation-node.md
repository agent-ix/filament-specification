---
id: TC-412
title: "Checked-package abstraction relation node"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-451
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-353
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-450
    type: verifies
---

# TC-412: Checked-package abstraction relation node

## Description

Read `correspondence`/`abstraction_relation` nodes against the published
schema and the FR-451 reader order, and confirm that the node carries every
binding, preserves an optional object identity projection and the relationship
endpoint/position selectors, and keys a frame binding by its operation key.
This case checks only the source-to-carrier and checked-package reader
contract. For the population-target vectors, use the P7/P8 population node
identity vectors from `proposals/checked-package-v2/model-owner-form-vectors.json`
as the relation entries' targets.

## Test Procedure

Produce the checked package of TC-410's AD-01 and read its relation node.
Also read a legacy checked-package/v2 relation body without `relationships`,
then a package with one object identity field and one relationship binding
covering both ordered and unordered ends.
For that node, traverse its RFC 8785 serialization order, recursively visiting
each `ValueView.members` entry's nested `view` before the enclosing view's
`type`; compare its node-held path and operand row with FR-451-AC-9. Also
construct the nested-record package in AN-21 from a model whose operation
signature declares the nested record type, so the view matches the selected
model member. Include a valid relation whose frame context sorts after its
object target by structural node id, so the vector distinguishes first
occurrence order from node-id order. Also compare source variants that change
only Rust spellings or a frame operation identifier, and a variant that
replaces one target while preserving the distinct-target occurrence pattern, including the operands of embedded ids.
Build each adverse vector by editing that package. Read each package with the strict reader
through the real local Rust boundary and compare its result, or its first
refusal's code, cause and locus, with the vector.

## Vectors

| Vector | Package | Expected result |
| --- | --- | --- |
| AN-01 | AD-01 | One relation node; reading it yields AD-01's three keys and values; the node's `semantic_type` is its own id and its `dependencies` are the unique key and recursive value-view targets in node-id order |
| AN-02 | AD-01 with no state clause naming `attemptUpdate`, so no `state`/`frame` node exists for it | Admitted; the frame entry is keyed (`ConfigVersion`, `attemptUpdate`) |
| AN-03 | AD-01 with a clause naming `attemptUpdate` | Admitted; the frame entry's pair equals the `operation_anchor` pair of that operation |
| AN-04 | Body without `frames`; a `RustPath` that is `[]`; a frame entry without `receiver`; an occurrence of role `anchor` | Each fails the schema |
| AN-06 | `dependencies` missing the population target | `invalid_semantic_graph` |
| AN-07 | Two `objects` entries out of node-id order | `invalid_semantic_graph` |
| AN-08 | `type` target is the `relation`/`population` node; `population` target is the object type | `invalid_model_binding`/`malformed-declaration` at the target |
| AN-09 | Frame `operation` is one `ConfigVersion` only inherits | `invalid_model_binding`/`malformed-declaration` at the entry |
| AN-10 | `parameters` is `[]` | `invalid_model_binding`/`malformed-declaration` at the entry |
| AN-11 | A second relation node binding the `ConfigVersion` object key | `invalid_model_binding`/`conflicting-binding` at the second node in ascending node-id order, naming both entries and the key |
| AN-12 | AD-01 compiled twice; then AD-01 with `version to "v2"` | The two unchanged compiles give equal node ids; the edited one gives a different relation node |
| AN-13 | The `ConfigVersion` object entry with two `fields` entries named `version`, bound to `"version"` and `"rev"` | `invalid_model_binding`/`conflicting-binding` at the entry, naming both entries and `version` |
| AN-14 | Population entry targeting P7, the `acme/runs/counters` vector | Admitted; `population` is P7's node id; the target has the vector's `relation`/`population` tag/form, `ModelOwner`, empty aggregate body, self `semantic_type` and empty dependencies; the relation depends on P7 |
| AN-15 | Population entry targeting P8, the `acme/runs/archive` vector | Admitted with the corresponding P8 node id; the target has the vector's same node shape, and the relation depends on P8; P7 and P8 remain distinct despite their shared package identity and node shape |
| AN-16 | A population entry targeting a member-type node or scalar text node instead of a `relation`/`population` node | `invalid_model_binding`/`malformed-declaration` at the target |
| AN-17 | The relation node in AD-01 | Its `node_id.path` is `["correspondence", "abstraction_relation", {"operand": s1}, ..., {"operand": sn}]`, `s1` to `sn` being the row slots of the `n` distinct direct targets in the listed order; the operand row resolves slots by first occurrence in RFC 8785 serialization order, including operands inside embedded ids, visiting nested `ValueView.members[].view` targets before their enclosing `ValueView.type`, and reuses a slot for a repeated target |
| AN-18 | A valid relation whose frame context's structural node id sorts after its object target | Admitted; operand slot 0 resolves to the frame context and the next slot resolves to the object target, following serialization order rather than node-id order |
| AN-19 | AD-01 variants changing only Rust spellings, then only a frame operation identifier | Each changed body compiles to a different package value while preserving the relation node's `node_id.path` and operand row |
| AN-20 | AD-01 with one target replaced by a different target, preserving the distinct-target occurrence pattern | Admitted; the path is unchanged and the corresponding operand-row entry names the replacement target |
| AN-21 | A standalone package with model record `M::InputRecord { count: Integer }`, object `M::Config`, and declared operation `acceptInput(next: M::InputRecord)`; bind `next` to Rust parameter `next` with `ValueView {members: [{name: "count", rust_name: "count", view: {members: [], type: Integer}}], type: M::InputRecord}` | Admitted. Dependencies are node-id sorted as `M::Config`, `M::InputRecord`, `Integer`. RFC 8785 operand order is context `0`, nested integer `1`, enclosing record `2`; node path has operands `0`, `1`, `2`. This distinguishes recursive post-order from visiting the enclosing view type first, and the declared operation signature confirms the parameter view matches its model member. |

For the following vectors bind a field, parameter and result in turn to
`M::V` admitting only the reduced pair `1/2`. Use signed Rust fields
`n` and `d`. Start each mutation from AN-22 and recompute dependencies
and operand slots so the reader reaches the check under test.

| Vector | Input | Expected result |
| --- | --- | --- |
| AN-22 | `means M::V { numerator to "n"; denominator to "d"; }`, with no preceding Integer reference | The producer adds builtin Integer if absent. The reader admits `denominator → d` then `numerator → n`, both with empty Integer views. They share one operand slot before V. |
| AN-23 | Read `n=2, d=4` and `n=1, d=2` | Both inputs are admitted. Rule equality holds. A frame requiring unchanged fields fails on this transition. |
| AN-24 | Return `n=1, d=0`, then independently `n=-1, d=-2` or `n=1, d=3` | Each result violates V. |
| AN-25 | Swap only the two Rust names, with `n=2, d=4` | The mapping is valid. The quotient is now `4/2`, so this result violates V. |
| AN-26 | Omit one required rename in source, then separately omit the entire view | Each source refuses `invalid_model_binding`/`unpreserved-model-meaning` and identifies the missing entry or clause. |
| AN-27 | In the package leave only `numerator`, repeat `denominator`, or replace `numerator` with `other`, keeping byte order | Each refuses `invalid_model_binding`/`malformed-declaration`. |
| AN-28 | Target the same Rust field twice, give a child the Rational type, or give an Integer child members | Each refuses `invalid_model_binding`/`malformed-declaration`. |
| AN-29 | Reverse the two entries without changing either mapping | The reader refuses `invalid_semantic_graph` at the order check. |
| AN-30 | Use a scalar Rational view with empty members and no record mapping | The reader preserves the scalar view and its existing capability checks. |
| AN-31 | Use signed 8-bit fields. Select a backend that can draw `1/2` and `2/4` but cannot draw `63/126`. | All 63 pairs `k/(2k)` for k from 1 through 63 must be covered. The backend reports a named capability refusal identifying incomplete Rational pair coverage before generation and emits no harness. Emitting a harness on the smaller set fails this case. |
| AN-32 | A prior `abstraction_relation` body with only the required `term`, `objects`, `populations` and `frames` members | Schema and reader admit it unchanged, with no relationship binding |
| AN-33 | An object entry with `identity: {field: "key"}` and one with `identity` absent | The reader preserves `key` exactly; absence does not synthesize a field from `rust_type`, a business field or collection position |
| AN-34 | A relationship entry targeting a declared FR-322 `relation`/`relationship` node, with direct endpoint fields and nullable position selectors agreeing with FR-152 | Admitted; the target is a dependency and relationships are ordered by target node id; reversing canonical order refuses `invalid_semantic_graph` |
| AN-35 | Relationship row with a missing target dependency, wrong target kind, missing ordered-end position, extra unordered-end position, or endpoint positions swapped relative to the declaration | Each refuses at the first applicable FR-451 check with its specified dependency, target-kind or FR-152 position refusal; Rust field spelling is not used to infer endpoint meaning |
| AN-36 | Two relationship binding entries with distinct declared target nodes, serialized in target-node order and then reversed | The canonical order is admitted; reversed entries refuse `invalid_semantic_graph` |
| AN-37 | Two relationship binding entries target the same relationship declaration but name different Rust collections | `invalid_model_binding`/`conflicting-binding`, naming both entries and the relationship key |

## Expected Results

Each vector gives exactly its listed result. A frame entry never carries a
frame or anchor node, and its pair resolves as an `operation_anchor` pair
does. Every binding change yields a different relation node. P7 and P8 are
population declaration-node identities; they are not member-type or
collection identities.
