---
id: TC-411
title: "Abstraction relation declaration bindings"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-450
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-353
    type: verifies
---

# TC-411: Abstraction relation declaration bindings

## Description

Mutate TC-410's AD-01 declaration and confirm each inadmissible binding
refuses with its catalogued code and cause, naming its key, entry or Rust
segment; confirm the valid identity and relationship forms are admitted.

## Test Procedure

Use TC-410's domain package, extended with object type `Sub` that inherits
`ConfigVersion` and declares no operation, and a value type `Label`. Add
relationship `Links` with ordered source and unordered target ends, plus
`ReverseLinks` with unordered source and ordered target ends. Compile each
vector through the real local Rust boundary and read every refusal's code,
cause, named key or entry and source span; confirm each admission yields the
stated checked binding.

## Vectors

| Vector | Mutation of AD-01 | Expected refusal |
| --- | --- | --- |
| AR-01 | `type M::Missing` | `missing_declaration`/`missing-name`, naming `M::Missing` and the domain package identity |
| AR-02 | `population M::Nowhere` | `missing_declaration`/`missing-name`, naming `M::Nowhere` |
| AR-03 | `operation M::Sub::attemptUpdate` | `missing_declaration`/`missing-name`, naming the key (`Sub`, `attemptUpdate`); AD-01's own key (`ConfigVersion`, `attemptUpdate`) checks |
| AR-04 | `type M::Label` | `invalid_model_binding`/`malformed-declaration` |
| AR-05 | Rust path `"type"`, `"9lives"`, `"a::"`, `"r#crate"`, `"a-b"` and an identifier in NFD form, one per run | `invalid_model_binding`/`malformed-declaration`, naming the first malformed segment and its source span |
| AR-06 | Field index `"01"` | `invalid_model_binding`/`malformed-declaration`, naming `01` and its span |
| AR-07 | Rust path `"r#type"`, path `"config_store::Store"`, field index `"0"`, receiver `"self"` | Admitted |
| AR-08 | Field binding `missing to "x"` | `invalid_model_binding`/`malformed-declaration`, naming the entry |
| AR-09 | `version` bound twice in one object binding | `invalid_model_binding`/`conflicting-binding`, naming both field bindings and `version` |
| AR-10 | `Sub` bound with a field inherited from `ConfigVersion` | Admitted |
| AR-11 | Operation binding with `()`; with `(next to "a", other to "b")`; with a parameter mapped twice; with `next` mapped to `"self"` | Each `invalid_model_binding`/`malformed-declaration`, naming the entry |
| AR-12 | The object binding repeated unchanged in the same declaration | `invalid_model_binding`/`conflicting-binding`, naming both bindings and the key |
| AR-13 | A second declaration binding `ConfigVersion` to `"other::Config"` | `invalid_model_binding`/`conflicting-binding`, naming both bindings and the key |
| AR-14 | `type M::ConfigVersion to "Config" identity field "key";` | Admitted with the direct identity field `key` |
| AR-15 | `type M::ConfigVersion to "Config";` where no item reads a reference requiring identity | Admitted with identity absent; no key is inferred |
| AR-16 | `type M::ConfigVersion to "Config" identity field "bad-name";` | `invalid_model_binding`/`malformed-declaration`, naming `bad-name` and its span |
| AR-17 | `relationship M::Links to "Store::links" { source field "source"; target field "target"; source_position field "source_position"; };` | Admitted; source has its required position, target position is absent for the unordered target end |
| AR-18 | `relationship M::ReverseLinks to "Store::reverse_links" { source field "source"; target field "target"; target_position field "target_position"; };` | Admitted; target has its required position, source position is absent for the unordered source end |
| AR-19 | `relationship M::Links to "Store::links" { source field "source"; };` | `invalid_model_binding`/`malformed-declaration`, naming the missing target selector and relationship key |
| AR-20 | `relationship M::Links to "Store::links" { target field "target"; };` | `invalid_model_binding`/`malformed-declaration`, naming the missing source selector and relationship key |
| AR-21 | `relationship M::Links to "Store::links" { source field "source"; source field "source2"; target field "target"; source_position field "source_position"; };` | `invalid_model_binding`/`conflicting-binding`, naming both source selector entries |
| AR-22 | `relationship M::Links to "Store::links" { source field "source"; target field "target"; };` | `invalid_model_binding`/`malformed-declaration`, naming the required ordered-end selector |
| AR-23 | `relationship M::Links to "Store::links" { source field "source"; target field "target"; source_position field "source_position"; target_position field "target_position"; };` | `invalid_model_binding`/`malformed-declaration`, naming the position selector and unordered target end |
| AR-24 | `relationship M::Links to "Store::links" { source field "bad-name"; target field "target"; source_position field "source_position"; };` | `invalid_model_binding`/`malformed-declaration`, naming `bad-name` and its span |
| AR-25 | `relationship M::ConfigVersion to "Store::links" { source field "source"; target field "target"; };`; then separately `relationship M::MissingLink to "Store::links" { source field "source"; target field "target"; };` | `invalid_model_binding`/`malformed-declaration` for the wrong declaration kind; `missing_declaration`/`missing-name` for the unknown relationship |

## Expected Results

Each vector reports exactly its listed refusal and no checked relation, or
is admitted as listed. Every refusal names its key, entry or segment, and a
segment refusal carries the segment's source span. Relationship endpoint
selectors and position selectors follow the checked declaration's end order;
the same selector rule does not change when the Rust row's field names do.
