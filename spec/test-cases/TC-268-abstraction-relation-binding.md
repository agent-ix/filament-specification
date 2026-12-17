---
id: TC-268
title: "Model-to-implementation abstraction relation binding and refusal"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-353
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-450
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-451
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-307
    type: verifies
---

# TC-268: Model-to-implementation abstraction relation binding and refusal

## Description

Bind model objects, populations and operation frames to implementation state
through an authored abstraction relation, and refuse emission onto
implementation code referencing an unbound model element.

## Test Procedure

Use the subject and inputs named by FR-353. Execute its
positive case, each declared boundary, and each explicit refusal/non-conclusive
mutation through the real local Rust boundary; compare the complete typed
result and artifact accounting with the criterion.

## Vectors

| Vector | Mutation | Expected disposition |
| --- | --- | --- |
| AB-01 | Request emission onto implementation code referencing a model object, population or operation frame with no authored binding | Refuses before generation with `refused { code: missing_declaration, cause: missing-name }`, naming the unbound element and its owning model identity; the refusal is scoped to that item, and an independent sibling item with a resolved binding still reaches generation |
| AB-02 | Author a second binding for a key an existing binding already covers, once with an identical implementation representation and once with a conflicting one | Both refuse `refused { code: invalid_model_binding, cause: conflicting-binding }`, naming both candidate bindings and the shared key; neither binding is silently selected |
| AB-03 | Bind `bool`, signed integer and same-named record/enum members without `means`; bind `char` to a one-scalar text declaration; bind scaled integer, unit-bearing quantity, profiled text, sequence/set and renamed members with their matching explicit `means` view | Identity views are resolved without a user statement. `char` denotes one FSL Text scalar under the chosen profile and bound, not an integer. Explicit views survive in FR-451 and the FR-307 binding export unchanged. |
| AB-04 | Omit `means` for a field whose type leaves scale, unit, text profile, sequence/set kind or renamed-member view ambiguous; repeat with an explicit `means M::V` | Each omission refuses before proof or replay with `invalid_model_binding`/`unpreserved-model-meaning`, naming the member and the exact `means M::V` insertion form. Each explicit statement admits the selected view. |
| AB-05 | Map `&T`, `&mut T` and `Box<T>` values; separately map `Rc<T>`, `Arc<T>`, raw pointers and FSL `Reference<T>` without stable identity | The first three use T's view, with distinct before and after values for `&mut T`. `Rc`, `Arc` and raw pointers refuse by name. FSL `Reference<T>` requires stable object identity and is not pointer identity. |
| AB-06 | Map `usize`/`isize` and evidence a proof for a named target; map `f32`/`f64` values including NaN and positive/negative zero | Machine integers use the named target's width. Float views retain FSL IEEE meanings for NaN and signed zero and never select Decimal. |
| AB-07 | Consume one exported checked binding through Kani, Verus and concrete execution; edit or remove one exported view | Each route reads the same FR-307 `ValueView`. A missing or changed view refuses `invalid_model_binding`/`unpreserved-model-meaning`; no route infers a replacement from Rust spelling. |

## Expected Results

Every positive and boundary result matches FR-353; each model object,
population and operation frame maps to exactly one implementation state
representation, a model object or population keyed by its AD-006
effective-declaration key and an operation frame by its operation key (the
declaring object type's effective-declaration key and the operation
identifier), with a frame binding admitted for an operation no clause names; Kani and Verus generation consume the bound relation through the
same AD-010 negotiation path; emission onto implementation code referencing a
model element with no bound abstraction relation refuses before generation
with `missing_declaration`/`missing-name`, naming the unbound element and its
owning model identity, scoped to that item alone, with no partial or
approximated relation emitted in its place; a duplicate or conflicting binding
on one key refuses `invalid_model_binding`/`conflicting-binding` naming both
candidate bindings and the shared key; rebinding an element creates an
explicit new relation revision; each mutation returns its exact typed
disposition with source/provenance and preserves independent sibling results.
