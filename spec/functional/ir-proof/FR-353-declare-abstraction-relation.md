---
id: FR-353
title: "Declare a model-to-implementation abstraction relation"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-010
    type: references
  - target: ix://agent-ix/filament-specification/AD-006
    type: references
  - target: ix://agent-ix/filament-specification/FR-196
    type: references
  - target: ix://agent-ix/filament-specification/FR-350
    type: references
  - target: ix://agent-ix/filament-specification/FR-012
    type: references
  - target: ix://agent-ix/filament-specification/FR-013
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-152
    type: references
  - target: ix://agent-ix/filament-specification/FR-011
    type: references
  - target: ix://agent-ix/filament-specification/FR-204
    type: references
  - target: ix://agent-ix/filament-specification/FR-307
    type: references
  - target: ix://agent-ix/filament-specification/FR-140
    type: references
  - target: ix://agent-ix/filament-specification/FR-142
    type: references
  - target: ix://agent-ix/filament-specification/FR-148
    type: references
  - target: ix://agent-ix/filament-specification/FR-149
    type: references
---

# FR-353: Declare a model-to-implementation abstraction relation

## Description

When a proof backend emits onto or verifies implementation code, the checked
package SHALL carry an explicit abstraction relation from model objects,
populations, relationships and operation frames to implementation state, and
emission onto implementation code that references a model element with no
bound abstraction relation SHALL refuse, naming the element.

## Inputs

Checked model objects, populations, relationships and FR-013 operation frames,
together with the FR-012 pre/post/result anchor identities an operation
frame's parameters, result and framed state are observed under; the
implementation Rust state (types, fields, collections and functions) an
abstraction relation binds them to; a requested Kani or Verus emission or
verification target.

## Outputs

A resolved abstraction binding usable by FR-196/FR-350 generation and the
concrete runner, or a located refusal naming the unbound model element or
missing value meaning.

## Behavior

The abstraction relation is authored, never inferred: a model object maps to
exactly one implementation state representation, a population maps to exactly
one implementation collection representation, a relationship maps to exactly
one implementation collection representation of its complete extent, and an
operation frame maps to exactly one implementation function's parameters,
result and framed state.
The relation also carries the value view for every bound receiver field,
operation parameter, result and framed state value. A view names the FSL
semantic type or declaration and any interpretation needed to preserve its
value. Kani, Verus and concrete execution consume this one view from the
FR-307 binding export; none reconstructs a view from a Rust type spelling or
keeps a second Rust-to-FSL mapping. The view defines both construction of Rust
inputs from admitted FSL values and decoding of actual Rust outputs. For every
admitted input, decoding its construction returns the same FSL value. A view
does not narrow, truncate, normalize, reorder, drop or default data unless its
declared FSL meaning requires that operation. A well-defined view whose
observed result lies outside its FSL domain is a checked result violation,
not grounds to restrict the input domain.

A statement is omitted when the Rust shape has one meaning under this
requirement: `bool` is FSL `Boolean`; signed integer types are mathematical
integers subject to the declared FSL range; and record or enum members with
identical names map by identity. A binding SHALL state the view when the Rust
type alone leaves scale, unit, text profile, set-versus-sequence meaning or a
renamed member undecided. The stated view names the selected FSL type or
declaration and its scale, unit, text profile, collection kind or member map
as applicable. If a required statement is absent, the selected binding/item
refuses before proof or replay with `invalid_model_binding`/
`unpreserved-model-meaning`, naming the Rust member and including the source form
that must be added to fix the ambiguity. `&T`, `&mut T` and `Box<T>` around a
value use T's view; `&mut T` has distinct before and after values. `Rc<T>`,
`Arc<T>` and raw pointers refuse by name. FSL `Reference<T>` is not a Rust
pointer view and requires a separate stable object-identity binding. That
binding is the object row's authored direct key field. A reference's model
identity is exactly the FR-204 tuple (`universe`, `type`, `object_identity`):
the universe is the object's checked generalization-component universe, the
type is the population member's most-specific effective type identity, and
the key field supplies the exact nonempty UTF-8 `object_identity`. Population
membership is not part of the key. A Rust pointer, collection position or
ordinary business field is never a substitute. The key remains stable for the
object's lifetime. The same tuple in different populations denotes one
object; population memberships may overlap, and all bound field projections
of that object SHALL agree across those populations. An inconsistent
cross-population projection refuses
`invalid_runtime_input`/`conflicting-identity` and names both members and the
differing projection. Within one population, repeated object identities
refuse `invalid_runtime_input`/`duplicate_object` under FR-011-AC-1, including
when their field projections agree. Distinct admitted tuples denote distinct
objects. A candidate with equal universe and object_identity but a different
type is not admitted as another object: it refuses
`invalid_runtime_input`/`conflicting-identity` under FR-204-AC-5. A
missing key binding refuses the referencing item alone. If a backend draws
object keys and has no finite
key domain from the checked package or request, it refuses `requires-bound`
with the type node and key domain. A reference read resolves the exact triple
within the selected observation, while its checked static type may be an
upcast view of the most-specific type.

For a Rust record bound to a Rational field, parameter or result, the
binding SHALL state `means M::V` and map the two signed integer members
as specified in FR-450. For a positive denominator the view SHALL read
the exact quotient without rounding. It SHALL check V's numerator and
denominator ranges on the reduced value. A nonpositive denominator
denotes no value. The evaluator SHALL treat it as outside V.

The harness SHALL include every representable pair with a positive
denominator whose quotient belongs to V. If a backend cannot cover that
domain, it SHALL issue a named capability refusal before generation.
Rule equality compares quotients. For members required to remain unchanged,
the frame checker SHALL compare the
concrete members, so changing `2/4` to `1/2` violates that frame.

`usize` and `isize` use the width of the target for which proof or execution
was built; the evidence names that target. `f32` and `f64` use the FSL IEEE
binary32 and binary64 meanings, including NaN and signed zero as defined by
FR-148 and FR-149; they are never Decimal.
A model object or population binding is keyed by the bound element's AD-006
effective-declaration key (domain package identity, IR node identity). An operation frame binding is keyed by its operation
key: the AD-006 effective-declaration key of the object type that declares
the operation, and the operation's identifier. An operation has one FR-013
frame and one set of FR-012 pre/post/result anchors, so its frame identity
and anchor identities are functions of the operation key and are not key
members: the bound function's entry is the pre anchor, its exit the post
anchor and its return value the result, and its parameters, result and
framed state are read under those anchors. A frame binding therefore exists
for an operation whether or not any clause names that operation. An
inherited operation is keyed at the object type that declares it.
[FR-450](FR-450-spell-abstraction-relation-declaration.md) spells the
relation in source and
[FR-451](../../objects/interfaces/FR-451-checked-package-abstraction-relation-body.md)
carries it in the checked package. A relationship extent binding projects
each instance's source and target endpoint through the corresponding object
identity bindings. It supplies exactly one direct Rust field for each
endpoint, and one lossless position field for each end ordered by FR-152,
with no position field for an unordered end. It preserves each complete row;
collection order has no model meaning and repeated rows remain distinct link
instances where the relationship permits them. Endpoint types, direction,
uniqueness, ordering and multiplicity come from the checked relationship
declaration and FR-152, never from Rust layout. The relation is consumed by the same
target-neutral negotiation path AD-010 defines for Kani (FR-196) and Verus
(FR-350) generation; a claim referencing a model element carries the
element's bound implementation representation forward into the generated
contract. Authoring a second binding for a key an existing binding already
covers, or a binding whose implementation representation conflicts with an
existing binding on that key, refuses `invalid_model_binding`/
`conflicting-binding`, naming both candidate bindings and the shared key,
rather than silently selecting either one; it does not require the
element-by-element unbound refusal below. Emission onto implementation code
that references a model object, population, relationship or operation frame with no bound
abstraction relation refuses before generation with `missing_declaration`/
`missing-name`, naming the unbound element and its owning model identity; the
refusal is scoped to the referencing item alone, so sibling items with
resolved bindings continue to generation, and no partial or approximated
relation is emitted in the unbound element's place. Rebinding an element to a
different implementation representation is an explicit new relation revision;
it does not silently reinterpret an already-generated contract.

### Resolve the implementation target

The generator SHALL resolve the authored operation path and receiver against
the one Rust library target admitted by
[FR-833](../tooling/FR-833-carry-prove-requests-and-results-as-documents.md).
It SHALL resolve the authored field mapping for each field the selected claim
reads, using that field's effective declaration. A missing field mapping
within a present object binding receives the same
`missing_declaration`/`missing-name` refusal as a missing operation
binding. The diagnostic names the field, its owning model identity and the
referring locus.

An authored path, receiver or mapped field that resolves to no
corresponding Rust declaration, resolves ambiguously or has the wrong Rust
role in the admitted target SHALL refuse `invalid_model_binding`/
`malformed-declaration` before emission, naming the binding and the
attempted Rust target. Exact representation for successfully resolved
integer fields is checked under
[FR-350](FR-350-emit-verus-contracts.md#initial-verus-delivery).

Both code providers SHALL share the resolved instance and ordered observations of [FR-840](FR-840-lower-checked-proof-programs.md). Resolution includes trait implementation, generic substitutions, accessible constructors and views, outcome mapping and the effect environment. A private field requires a legal projection and coverage of all hidden preimages. A mutable argument has entry and exit observations. A nonreturning invocation supplies no invented output. An async binding identifies its executor, admissible schedules and completion obligation.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-353-AC-1 | An authored abstraction relation, keyed by each model object's, population's and relationship's AD-006 effective-declaration key and by each operation frame's operation key (the declaring object type's effective-declaration key and the operation identifier), maps each model object, population, complete relationship extent and operation frame to exactly one implementation state representation; a frame binding for an operation no clause names is admitted, and the binding resolves to the same FR-013 frame and FR-012 anchors as a clause that names the operation. | Test (TC-268) |
| FR-353-AC-2 | Kani and Verus generation consume the bound abstraction relation through the same AD-010 negotiation path used for their other capability advertisements. | Test (TC-268) |
| FR-353-AC-3 | Emission onto implementation code referencing a model element with no bound abstraction relation refuses before generation with `missing_declaration`/`missing-name`, naming the unbound element and its owning model identity; the refusal is scoped to that item alone, independent sibling items with resolved bindings are unaffected, and no partial or approximated relation is emitted in its place. | Test (TC-268) |
| FR-353-AC-4 | Authoring a duplicate binding for a key an existing binding already covers, or a binding that conflicts with an existing one on that key, refuses `invalid_model_binding`/`conflicting-binding`, naming both candidate bindings and the shared key, rather than silently selecting either binding. | Test (TC-268) |
| FR-353-AC-5 | Rebinding a model element to a different implementation representation creates an explicit new relation revision rather than reinterpreting an already-generated contract. | Test (TC-268) |
| FR-353-AC-6 | Removing VersionAdvances' field mapping while retaining its object binding refuses the selected item `missing_declaration`/`missing-name`, naming the field, model and locus. Keeping the field mapping but changing its Rust name to one absent from the admitted target refuses `invalid_model_binding`/`malformed-declaration`, naming the binding and attempted target. Both refuse before emission, preserving independent siblings. | Test |
| FR-353-AC-7 | The relation's typed value view is shared by Kani, Verus and concrete execution through the FR-307 binding export. Identity meanings require no statement for `bool`, signed integers and same-named record/enum members; scale, unit, text profile, set-versus-sequence and every renamed member require a view statement. An omitted required statement refuses with `invalid_model_binding`/`unpreserved-model-meaning` naming the member and the source form to add. `&T`, `&mut T` and `Box<T>` use T's view (`&mut T` has before and after values); `Rc<T>`, `Arc<T>` and raw pointers refuse; FSL `Reference<T>` requires stable object identity. `usize`/`isize` use target width and evidence names the target. `f32`/`f64` preserve the FSL IEEE NaN and signed-zero meanings and are not Decimal. | Test |
| FR-353-AC-8 | For V admitting only reduced numerator 1 and denominator 2, the harness admits both `1/2` and `2/4` and rule equality holds between them. A frame requiring both members unchanged fails on that transition. Results `1/3`, `1/0` and `-1/-2` violate the declared type. A backend unable to cover all admitted pairs refuses by capability before emitting a harness. | Test (TC-412) |
| FR-353-AC-9 | The checked package carries the identity selector's authored direct Rust field spelling unchanged when present and omits it when the source omits it; the field is not inferred from row order or business meaning. Existing checked-package/v2 bodies without the selector remain valid. | Test (TC-412) |
| FR-353-AC-10 | The checked package carries each relationship binding's selected relationship target, collection path, source and target field selectors, and exactly the nullable position selectors required by FR-152. It preserves the authored binding and canonical target ordering; it does not define Rust collection element evaluation. | Test (TC-412) |
| FR-353-AC-11 | Two populations may contain the same FR-204 identity tuple and denote the same object; all bound state-field projections for that tuple agree across the population memberships. An inconsistent projection refuses `invalid_runtime_input`/`conflicting-identity` naming both members and the field. Repeating one tuple within a population refuses `invalid_runtime_input`/`duplicate_object`, even if the projections agree. Equal universe and object identity with different most-specific types refuse `invalid_runtime_input`/`conflicting-identity` under FR-204-AC-5. | Test (TC-990) |
| FR-353-AC-12 | A changed method body invalidates both providers’ evidence. A constructor omitting an observable private state, ambiguous generic target or substituted proof body fails binding. | Test |

## Dependencies

- [AD-010](../../assurance/AD-010-target-neutral-ir-backends.md) supplies the
  per-item provider capability negotiation this requirement's binding is
  consumed through.
- [AD-006](../../assurance/AD-006-model-graph-state-contracts.md) defines the
  model objects, populations, state contracts and effective-declaration keys
  this relation maps from.
- [FR-012](../foundation/FR-012-bind-operation-observations.md) defines the
  pre/post/result anchor identities an operation frame binding's parameters,
  result and framed state are read under.
- [FR-013](../foundation/FR-013-validate-operation-frames.md) defines the
  operation frames this relation binds; each is a function of its operation
  key.
- [FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)
  defines the checked relationship declaration node.
- [FR-152](../type-model/FR-152-bind-systems-model-structures.md) defines
  relationship endpoint, direction, multiplicity and ordering semantics.
- [FR-204](../../objects/foundation/FR-204-declared-object-identity.md)
  defines object identity equality and its conflicting-identity refusal.
- [FR-011](../foundation/FR-011-validate-populations.md) requires duplicate
  object identities in one population to refuse with `duplicate_object`.
- [FR-196](FR-196-generate-kani-contracts.md) and
  [FR-350](FR-350-emit-verus-contracts.md) are the two generation paths that
  consume this relation and refuse in its absence.
- [FR-307](../tooling/FR-307-package-reusable-semantic-libraries.md) owns the
  binding export consumed by Kani, Verus and concrete execution.
  [FR-140](../type-model/FR-140-evaluate-exact-decimals.md),
  [FR-142](../type-model/FR-142-evaluate-quantities-and-units.md),
  [FR-148](../type-model/FR-148-evaluate-ieee-floating-profiles.md) and
  [FR-149](../type-model/FR-149-apply-complete-equality-matrix.md) define the
  Decimal, quantity and IEEE value meanings referenced here.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification
  acceptance.

## References

- filament-spec-language ADR-017 §3 AR-2 and §6 Q-7 (the operation key).
- Specification ticket STD-121.
