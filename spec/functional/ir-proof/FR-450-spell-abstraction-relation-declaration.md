---
id: FR-450
title: "Spell and check an abstraction relation declaration"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-353
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-339
    type: references
  - target: ix://agent-ix/filament-specification/FR-342
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-152
    type: references
  - target: ix://agent-ix/filament-specification/FR-204
    type: references
  - target: ix://agent-ix/filament-specification/AD-006
    type: references
---

# FR-450: Spell and check an abstraction relation declaration

## Description

When a source unit that selects `filament.model.complete/v1` declares an
`abstraction-decl`, the compiler SHALL read each of its bindings as one
FR-353 binding, keyed as FR-353 states, and SHALL refuse each binding whose
model name, Rust spelling or map entries are not admissible, naming the
binding's key.

## Inputs

- The source unit's `abstraction-decl` declarations, recognized by the
  [complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md)
  "Abstraction relation declaration" production.
- The admitted domain packages the unit's `model` declarations select, with
  their object types, fields, populations, relationships and operations.

## Outputs

One checked abstraction relation per declaration, each binding keyed and
valued as below, or a located refusal per inadmissible binding.

## Behavior

### Binding forms

Each binding form denotes one FR-353 binding:

| Form | FR-353 element | Key | Value |
| --- | --- | --- | --- |
| `type M::T to "p" [identity field "id"] { f to "x" [means M::V { g to "y"; ... }]; ... }` | model object | the AD-006 effective-declaration key of object type `T` | `rust_type`: the Rust path `p`; optional `identity`: the direct Rust field `id` carrying the object's stable key; `fields`: each field `f` to its Rust field `x`, with an optional explicit value view and recursive member renames |
| `population M::P to "p";` | population | the AD-006 effective-declaration key of population `P` | `collection`: the Rust path `p`, from the implementation state root to the collection |
| `relationship M::R to "p" { source field "s"; target field "t"; source_position field "sp"; target_position field "tp"; }` | relationship extent | the AD-006 effective-declaration key of relationship `R` | `collection`: the Rust path `p`; direct Rust fields for each endpoint, and exactly one position field for each ordered end and none for an unordered end |
| `operation M::T::o to "f" receiver "r" (a to "x" [means M::V { g to "y"; }], ...) [result means M::V [{ g to "y"; }]];` | operation frame | the operation key: the AD-006 effective-declaration key of `T` and the operation identifier `o` | `function`: the Rust path `f`; `receiver`: the function input `r` that carries the operation's context object; `parameters`: each operation parameter `a` to the Rust parameter `x`; optional explicit view and recursive member renames for the return value |

`M` is a model alias the unit declares. A type binding may omit its identity
selector when no referenced item needs object identity. A type binding with no
braces binds no field. The operation's result is the bound function's return value;
its optional `result means M::V` clause states that return value's view. The
framed state is read through the receiver at function entry and exit. A value
view names the FSL semantic type or declaration, including its scale, unit,
text profile or collection kind where applicable. Its optional member block
maps each differently named FSL record member or enum variant to the exact
Rust member spelling; nested value views recurse through the same form. A
member with the same spelling needs no entry. Thus a rename is stated at every
level where names differ and can be checked without guessing from either
type's spelling. Rust `char` is one FSL
`Text` scalar under the selected text profile and its one-scalar bound; it is
not an integer code point. It does not name a backend capability.

For a field, parameter or result whose Rust record represents a Rational,
the declaration SHALL state `means M::V` with V the effective Rational
type. The view maps `numerator` and `denominator` to distinct signed integer
members. The same-name rule applies to both. For example, a result with
members `n` and `d` uses
`result means M::V { numerator to "n"; denominator to "d"; }`.
If the view or either mapping is missing, the compiler SHALL refuse with
`invalid_model_binding`/`unpreserved-model-meaning` and name the missing
clause or entry. FR-353 defines the exact quotient and its domain.

### Production bindings

Extend the forms above in shared grammar order. Each contextual suffix occurs at most once.

|Position and spelling|Meaning and absence|
|---|---|
|After identity, `construct "T::new"(x,y)`|Total deterministic constructor in argument order. Name every effective field once. Otherwise require a constructible direct literal.|
|Field RHS `get "T::x"`|Pure total shared receiver getter with no arguments. Otherwise read the direct field. Identity stays direct.|
|After selector, `via "L::view" inverse "L::build"`|Pure total Rust-to-model projection and model-to-Rust construction over the selected domains. Prove both compositions equal to identity under the respective equality laws before use. Otherwise identity under the existing view.|
|After optional result, `cases { "Ok" as success; "Err::Short" as short; }`|Exhaustive disjoint constructor paths to members of the operation’s declared union result. Each arm occurs exactly once. A nested path follows constructors from the outer result. A nullary arm consumes unit or a nullary variant. Otherwise match the payload arity and ordered types of that arm under the result view. Reject non-union targets, overlapping prefixes and unmapped values. Map payload through matching arm view, unit to empty payload. Otherwise require structural result identity.|
|Next, `types ("U","V")`|Concrete paths in receiver then method declaration order. Empty by absence. Reject remaining parameters including unresolved constants.|
|Next, `effects (x,y)`|Exact mutable footprint by model field or declared environment channel. Observe writes even on error. Absence uses receiver and mutable arguments only. Check frame separately.|
|Last, `executor "E::run"`|Polling and cancellation driver over declared schedule inputs. Absence requires synchronous call.|

Resolve model keys before emission. Unknown, repeated or missing required entries refuse at the offending token or closing delimiter with `invalid_model_binding/unpreserved-model-meaning`. At preparation check signatures, visibility in the defining module, totality, purity and reachable effects against the captured closure. Missing evidence refuses the affected binding with that code before any credit.

### Rust spellings

A Rust string's content is its source bytes between the quotes. A content
byte sequence that holds a backslash is malformed, so the content has no
escape sequence and each segment's byte range inside it is a source span.

- A **Rust identifier** is `IDENTIFIER` of the Rust Reference for the 2021
  edition: a non-keyword identifier, or a raw identifier `r#` followed by an
  identifier or keyword other than `crate`, `self`, `super`, `Self` and `_`.
  Its content is in Unicode Normalization Form C, so two spellings of one
  Rust identifier are equal bytes.
- A `rust-path` is one or more Rust identifiers separated by `::`.
- A `rust-field` is one Rust identifier, or a tuple-field index: `0` or a
  decimal integer with no leading zero.
- A `rust-receiver` is exactly `self`, the bound function's method receiver,
  or one Rust identifier, which names one of the function's parameters.
- A `rust-name` is one Rust identifier.
- An identity Rust field is one `rust-field` naming a direct member of the
  bound Rust object row; a collection position or a derived value is not an
  identity field.
- A relationship Rust field is one `rust-field` naming a direct member of a
  Rust relationship row.

These are lexical keys and compare by bytes. The compiler checks their
syntax only. It resolves none of them against Rust code; the generator that
emits implementation code resolves them.

### Refusals

The compiler SHALL refuse, in source order of the bindings, naming the
binding's key:

1. a `type` name that resolves to no object type of a selected domain
   package, a `population` name that resolves to no population, a
   `relationship` name that resolves to no relationship, or an `operation`
   whose type does not itself declare an operation of that name:
   `missing_declaration`/`missing-name`, naming the name and its owning
   domain package identity;
2. a `type` name that resolves to a declaration other than an object type,
   a `population` name that resolves to a declaration other than a
   population, or a `relationship` name that resolves to a declaration other
   than a relationship: `invalid_model_binding`/`malformed-declaration`;
3. a Rust string whose content is not of its position's syntax:
   `invalid_model_binding`/`malformed-declaration`, naming the first
   malformed segment and its span;
4. a field named twice in one object binding:
   `invalid_model_binding`/`conflicting-binding`, naming both field bindings
   and the field name, as the checked-package reader refuses the same
   defect (FR-451); otherwise, a field binding naming a name that is not an
   effective field member of the object type (own or inherited), a
   parameter binding naming a name the operation does not declare,
   an operation binding that omits a declared parameter, names one twice,
   maps two parameters to one Rust parameter, or maps a parameter to the
   receiver's spelling: `invalid_model_binding`/`malformed-declaration`,
   naming the entry;
5. a relationship binding with a missing or repeated `source` or `target`
   selector, a position selector for an unordered end, or a missing or
   repeated position selector for an ordered end: `invalid_model_binding`/
   `malformed-declaration` for a missing selector or `conflicting-binding`
   naming both entries for a repeated selector. End ordering and the required
   positions are determined by the selected relationship declaration and
   FR-152, not by the Rust row. A selector whose spelling does not satisfy
   `rust-field` syntax refuses as rule 3. Rust field resolution and field
   types are checked by the generator that resolves the authored Rust paths;
   a missing field, a lossy endpoint view, or a position view that is not a
   lossless integer view refuses there as
   `invalid_model_binding`/`malformed-declaration` at the selector;
6. a second binding for a key an earlier binding in the package covers,
   with an equal or a different value: `invalid_model_binding`/
   `conflicting-binding`, naming both bindings and the key (FR-353-AC-4).
   Key uniqueness spans every `abstraction-decl` of the package. Two values
   are equal when every member is equal by bytes. This includes two
   relationship bindings for one declaration key.

An operation a subtype inherits is keyed at the object type that declares
it, as its `state`/`operation_anchor` is
([FR-342](../../objects/interfaces/FR-342-checked-package-operation-anchor-body.md)),
so a binding keyed at the inheriting subtype refuses by rule 1.

A declaration may bind any subset of the model's elements. The unbound
refusal belongs to the item that references an unbound element
([FR-353](FR-353-declare-abstraction-relation.md)), not to the declaration.
An `identity field` is a direct Rust field whose value view is the exact,
nonempty UTF-8 object key used by FSL. The Rust binding resolver verifies that
the selected field has that value view. The field is an authored identity
projection promise: its value remains stable for the life of one object. The
identity key is exactly the FR-204 tuple (`universe`, `type`,
`object_identity`): the universe is the checked object type's
generalization-component universe, the type is the checked population
member's most-specific effective type identity, and `object_identity` is the
exact value of this field. Identity is independent of population membership.
Equal tuples in different populations denote the same object and population
memberships may overlap; their bound field projections SHALL agree. A
conflicting projection refuses
`invalid_runtime_input`/`conflicting-identity` and names both population
members and the differing projection. At population admission, repeating the
same tuple within one population refuses
`invalid_runtime_input`/`duplicate_object` under FR-011, even when every
bound projection agrees. Distinct admitted tuples denote
distinct objects. A candidate with equal universe and object_identity but a
different type is not admitted as another object: it refuses
`invalid_runtime_input`/`conflicting-identity` under FR-204-AC-5. FR-353 owns
these model identity and cross-population projection semantics.
A required identity field that is absent refuses only the item that reads
that reference with `missing_declaration`/`missing-name`, naming the object
type and identity member. A finite identity-key domain needed to draw keys
SHALL come from the checked package or request; if neither supplies it, the
backend refuses `requires-bound` with the type node and key domain. A
projected key that changes across an invocation denotes removal of the old
identity and creation of the new identity under the ordinary FR-353 membership
rule. A collection index never substitutes for the authored object key.

A relationship binding names a complete Rust collection of relationship rows.
Its `source` and `target` selectors project endpoint references through the
same object identity bindings. Its `source_position` and `target_position`
selectors are present exactly for ends FR-152 declares ordered and project
their position values losslessly. Collection order has no model meaning. The
collection preserves each admitted link instance, including repeated endpoint
pairs where the relationship permits them; endpoint order and multiplicity
are interpreted by FR-152. A required relationship with no binding refuses
only the item that reads or modifies it, with
`missing_declaration`/`missing-name` naming the relationship and model. A
field-edge read remains distinct from a relationship-extent read.

For `bool`, signed integers and same-named record or enum members, the
compiler supplies the unique identity view without a `means` clause. A
`means M::V` clause is required for a field, parameter or result whenever its
Rust type alone does not decide scale, unit, text profile, set-versus-sequence
meaning, or the view of a renamed member. `M::V` is the effective FSL value
type of that model member. The omission refuses the affected binding/item
with `invalid_model_binding`/`unpreserved-model-meaning`; the diagnostic names
the Rust member, identifies the unresolved view, and includes the exact
insertion form `means M::V` at that member. A renamed member additionally
requires an explicit `modelMember to "rustMember"` entry in the recursive
member block; a renamed top-level member's existing `member to "rustMember"`
field/parameter spelling remains required, with the `means` clause selecting
its value type. The refusal for a missing rename names the member and exact
member-map entry to add. An unresolvable Rust type, a
lossy view or a view inconsistent with the model member refuses
`invalid_model_binding`/`malformed-declaration`. `&T`, `&mut T` and `Box<T>`
use T's view, with `&mut T` observed before and after the call. `Rc<T>`,
`Arc<T>` and raw pointers refuse by name. FSL `Reference<T>` requires a stable
object identity binding separate from Rust pointer identity. `usize` and
`isize` use the build target's width. `f32` and `f64` use FSL IEEE binary32
and binary64, including NaN and signed zero, never Decimal. These are value
meanings only and do not assert that any particular proof or execution
backend can lower them.

### What the declaration is not

The declaration requests no capability kind
([FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md)); it is a
premise of the claims that reference its elements. It is not a clause, has
no evaluation and is carried in the checked package as one node
([FR-451](../../objects/interfaces/FR-451-checked-package-abstraction-relation-body.md)).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-450-AC-1 | A declaration with one `type` binding naming two fields, one `population` binding and one `operation` binding parses losslessly and checks into a relation of exactly three bindings, keyed by the object type's and the population's effective-declaration keys and by the operation key. | Test (TC-410) |
| FR-450-AC-2 | A declaration binding only an object type, with no braces, checks with that one binding and an empty field map. | Test (TC-410) |
| FR-450-AC-3 | An `abstraction-decl` in a package that does not select `filament.model.complete/v1` refuses `unsupported_construct` at the declaration's span; a declaration with no binding, and a binding with an unquoted Rust path, refuse `invalid_syntax` at the offending token. | Test (TC-410) |
| FR-450-AC-4 | A `type` name absent from the domain package, a `population` name absent from it, and an `operation` its type only inherits each refuse `missing_declaration`/`missing-name` naming the name and its owning domain package identity; the same operation keyed at its declaring type checks. | Test (TC-411) |
| FR-450-AC-5 | The Rust paths `"type"`, `"9lives"`, `"a::"`, `"r#crate"` and `"a-b"`, the field index `"01"` and a non-NFC identifier each refuse `invalid_model_binding`/`malformed-declaration` naming the segment and its source span; `"r#type"`, `"config_store::Store"`, the field index `"0"` and the receiver `"self"` are admitted. | Test (TC-411) |
| FR-450-AC-6 | A field named twice in one object binding refuses `invalid_model_binding`/`conflicting-binding` naming both field bindings and the name. A field binding naming an undeclared field, and an operation binding that omits a parameter, names an undeclared one, maps two parameters to one Rust parameter or maps a parameter to the receiver's spelling each refuse `invalid_model_binding`/`malformed-declaration` naming the entry; a field the object type inherits is admitted. | Test (TC-411) |
| FR-450-AC-7 | Two equal bindings for one key and two different bindings for one key, in one declaration and across two declarations of one package, each refuse `invalid_model_binding`/`conflicting-binding` naming both bindings and the key. | Test (TC-411) |
| FR-450-AC-8 | `bool`, a signed integer, and same-named enum/record members receive their unique identity views without a `means` clause. A scaled integer, quantity, text value (including `char`), set-or-sequence collection, or renamed member without a required `means` clause refuses `invalid_model_binding`/`unpreserved-model-meaning`, naming the member and the exact `means M::V` insertion form; supplying the matching FSL type admits it. `char` maps to one FSL `Text` scalar under the selected profile and one-scalar bound, never to an integer. The typed view is carried for fields, parameters and operation results. | Test |
| FR-450-AC-9 | `&T`, `&mut T` and `Box<T>` use T's view, with distinct before/after values for `&mut T`; `Rc<T>`, `Arc<T>` and raw pointers refuse by type name. FSL `Reference<T>` requires stable object identity. `usize`/`isize` use target width, named in evidence. `f32`/`f64` use FSL IEEE values including NaN and signed zero and never Decimal. A backend without a lowering refuses before generation with its own named capability refusal and leaves the shared view unchanged. | Test |
| FR-450-AC-10 | A Rational field, parameter or result with `means M::V` accepts signed members named `numerator` and `denominator` or their explicit mappings to `n` and `d`. Omitting the view or either required rename refuses with `invalid_model_binding`/`unpreserved-model-meaning` and identifies the missing clause or entry. | Test (TC-412) |
| FR-450-AC-11 | `type M::ConfigVersion to "Config" identity field "key";` checks as one object binding with identity field `key`; omitting the selector remains valid when no referenced item requires object identity. An identity selector with malformed Rust-field spelling refuses at that spelling. The binding projects only the `object_identity` component of the FR-204 tuple; universe and most-specific type come from checked model identity, and population is not a key component. | Test (TC-411 AR-14–AR-16) |
| FR-450-AC-12 | A relationship binding with one `source` and one `target` field and exactly one position field for each FR-152 ordered end checks as one binding keyed by the FR-322 relationship declaration. Missing or repeated endpoint selectors, missing position for an ordered end, a position selector for an unordered end, malformed Rust-field spelling or a non-relationship target refuses with the specified binding code and locus. Position requirements follow the checked relationship declaration. | Test (TC-411 AR-17–AR-25) |
| FR-450-AC-13 | Round-trip ADR-005 Wallet and an async generic with conversion. Independently omit a constructor argument or executor, duplicate an outcome, swap distinct types, mutate a getter, hide an effect and break a conversion. Each fails at its binding. | Test |
| FR-450-AC-14 | Reject a one-way via, a failing inverse composition, non-union cases, a missing or extra payload and a getter lacking a checked ghost correspondence. A wrong success tag refutes Debit even with a correct frame. | Test |

## Dependencies

- [FR-353](FR-353-declare-abstraction-relation.md) owns the relation's
  meaning, its keys and its unbound and conflicting refusals.
- [FR-339](../source-package/FR-339-define-complete-native-grammar.md)
  incorporates the grammar production.
- [FR-342](../../objects/interfaces/FR-342-checked-package-operation-anchor-body.md)
  fixes the declaring-type anchoring of an operation.
- [FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)
  defines the selected relationship declaration node and its checked owner.
- [FR-152](../type-model/FR-152-bind-systems-model-structures.md) defines
  relationship ends, ordering and position meaning.
- [FR-204](../../objects/foundation/FR-204-declared-object-identity.md)
  defines the universe, most-specific type and object identity tuple.
- [AD-006](../../assurance/AD-006-model-graph-state-contracts.md) owns the
  effective-declaration key.
- Every requirement linked in frontmatter is a normative prerequisite.

## References

- filament-spec-language ADR-017 §3 AR-1 to AR-3 and §6 Q-1; ADR-020 §7 (the
  abstraction relation is a declaration separate from model refinement).
- Specification ticket STD-116.

## Status

Proposed complete-V1 source contract for the abstraction relation.
