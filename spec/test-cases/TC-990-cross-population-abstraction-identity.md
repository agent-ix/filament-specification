---
id: TC-990
title: "Cross-population identity through abstraction bindings"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-353
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-204
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-011
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-153
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-376
    type: verifies
---

# TC-990: Cross-population identity through abstraction bindings

## Description

Verify that an abstraction binding projects the FR-204 object identity tuple
independently of population membership, that overlapping populations refer to
the same object, and that duplicate or inconsistent runtime projections are
refused by the owning identity rules.

## Test Procedure

Select `filament.model.complete/v1` and use one model universe `U` with
effective object types `M::A` and its subtype `M::B`. Each runtime population
member carries the checked most-specific `typeIdentity`. Bind both object
types to `store::Object` with `identity field "key"` and map model field
`balance` to Rust field `balance`. Bind closed populations `M::PA` and
`M::QA` to separate collections of these rows. Run each vector through the
real local Rust boundary; evaluate `allInstances<M::A>(M::PA)` and
`allInstances<M::A>(M::QA)` in admitted cases, and compare the complete
identity table or the exact typed refusal. The universe is the checked generalization-component
universe; a row's population index and collection position are never inputs
to identity.

## Vectors

| Vector | Runtime population table | Expected result/disposition |
| --- | --- | --- |
| PI-01 | `PA`: (`typeIdentity=A`, `key="shared"`, `balance=7`) and (`A`, `"other"`, `7`); `QA`: (`A`, `"shared"`, `7`) | The two `"shared"` rows have the same tuple `(U, A, "shared")` and denote one object across populations. Their bound `balance` projections agree. `allInstances<M::A>(M::PA)` yields `(U,A,"shared")` and `(U,A,"other")`; `allInstances<M::A>(M::QA)` yields `(U,A,"shared")`. Matching references compare equal; `"other"` is distinct despite equal fields. Reordering either collection leaves every tuple unchanged. |
| PI-02 | PI-01 with `QA`'s `"shared"` row changed to `balance=8` | `invalid_runtime_input`/`conflicting-identity`, naming both population members and `balance`; no predicate result is produced. |
| PI-03 | `PA` contains two rows with the same `typeIdentity=A`, `key="shared"` and equal bound fields | `invalid_runtime_input`/`duplicate_object` under FR-011-AC-1; equal projections do not collapse the duplicate identity. |
| PI-04 | `PA` contains (`typeIdentity=A`, `key="shared"`, `balance=7`); `QA` contains (`typeIdentity=B`, `key="shared"`, `balance=7`) in the same universe | `invalid_runtime_input`/`conflicting-identity` under FR-204-AC-5 because universe and object identity agree while most-specific types differ. |
| PI-05 | Two rows with the same `typeIdentity=A` and `balance=7` but distinct keys `"shared"` and `"other"`; then vary only the order of each row in its population | The rows remain distinct identities `(U, A, "shared")` and `(U, A, "other")`; collection position has no effect. |

## Expected Results

The runtime identity is exactly `(universe, most-specific effective type,
object_identity)` as FR-204 defines it. Population membership may overlap and
does not join the identity key. Every bound projection of one tuple agrees
across populations; same-population duplicate identities and cross-population
projection conflicts return their distinct named refusals. No collection
index, row order or equal business-field value substitutes for object
identity.
