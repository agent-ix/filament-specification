---
id: FR-287
title: "Authority-qualified runtime subject reference"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/FR-035
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-204
    type: references
---
# FR-287: Authority-qualified runtime subject reference

## Description

When a concrete runtime subject is bound for assessment, the binder SHALL retain
its exact selected authority, subject kind and authority-supplied opaque identity
without deriving identity from its relationships or presentation.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| authority_identity | String | 1..1 |  |
| subject_kind | String | 1..1 |  |
| authority_local_object_identity | Bytes | 1..1 |  |

## Field sources

Type and Multiplicity above were derived from the retained text below. Where that text does not state a value, or states a form the table cannot hold, the row is listed here.

| Field | Derivation note |
|---|---|
| authority_identity | type not stated in source; see Field sources |
| subject_kind | type not stated in source; see Field sources |
| authority_local_object_identity | exact non-empty bytes retained without parsing (FR-035) |


| Property | Source | Note |
| --- | --- | --- |
| Authority identity | FR-035 | Exact identity of the selected binding authority. |
| Subject kind | FR-035 | Exact typed discriminator; equal opaque bytes of different kinds remain unequal. For a domain object the kind is its effective declaration key (domain package identity, IR node identity) per AD-006. |
| Authority-local object identity | FR-035 | Exact non-empty bytes retained without parsing, trimming, normalization or reconstruction. |

The binding requirement identifies a typed slot and its expected authority. It
does not identify the concrete object placed in that slot. Relationships to
static definitions, workflows, roles, channels, nodes, attempts, effects or
configurations are validated separately and do not extend this value.

This value specializes FR-204's universe/type/object discipline for a runtime
binding boundary: the selected authority is the universe, the subject kind is
the type discriminator and the authority-local bytes are the object identity.

## Identity and comparison

- **Identity kind** — *value*. This object is the complete key value carried by
  an authored runtime identity; it has no identity separate from its members.
- **Key** — (`authority identity`, `subject kind`, `authority-local object
  identity`). Canonical key equality is componentwise over exactly these
  members. Semantic object equality is defined only within one authority and
  kind; crossing either boundary yields the typed foreign/wrong-kind refusal
  required by FR-204 rather than a Boolean verdict.
- **Key order** — lexicographic over the key in the declared sequence, using
  each selected authority component's own exact comparison and exact byte order
  for the authority-local identity. It ranks nothing and licenses no precedence,
  correlation or conversion.
- **Causal order** — none. Key order SHALL NOT establish source, causal,
  delivery, retry, timestamp or arrival order.
- **Absence** — every component is required. Missing or empty identity, kind or
  object bytes refuses; none compares equal to a default or empty value.

Display text, source path, span, payload, trace identifier, timestamp, arrival
position and transport status are not members. Reusing one complete key with
incompatible typed relationship facts is an identity contradiction rather than
a second subject.

## Recording wire carrier

The recording workflow-instance carrier is the closed object
`{authority, kind, identity}`. `authority` is nonempty text, `kind` is
`workflow-instance`, and `identity` is a nonempty array of integers from 0
through 255. The array retains the authority-supplied bytes exactly; it is
not text, a UUID or an encoded string. Empty, missing, mistyped and additional
members refuse. No text/object compatibility arm is admitted.

This carrier is shared by the selected native recording item's
`execution_instance`, the recording header, observation `instance` and result
`instance`, including `instance_recovery`. Their authority and kind must match
the original selected runtime binding. The carrier establishes no relationship
to a protocol merely by being well formed; that relationship is admitted
separately under [FR-737](../interfaces/FR-737-protocol-execution-recording.md).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-287-AC-1 | Two references have one canonical key exactly when all three members compare equal; a one-member mutation produces a distinct key, and a semantic comparison across authority or kind refuses rather than returning object equality. | Test (TC-035) |
| FR-287-AC-2 | Missing or empty key members refuse without a generated, normalized or default identity. | Test (TC-035) |
| FR-287-AC-3 | Display, locus, payload, trace, timestamp, arrival position and transport status changes alone do not change the reference. | Test (TC-035) |
| FR-287-AC-4 | Reusing one complete key with incompatible binding relationships refuses as an identity contradiction. | Test (TC-035) |
| FR-287-AC-5 | Permuting a collection preserves lexicographic key order without adding a causal, delivery or retry relation. | Test (TC-035) |
| FR-287-AC-6 | The recording carrier retains non-UTF-8 bytes such as `[0, 255, 128]` unchanged. It rejects textual identities, empty byte arrays, out-of-range or noninteger bytes, missing or extra members, wrong authority and a kind other than `workflow-instance`; no default instance is constructed. | Test |

## Dependencies

- [FR-035](../../functional/foundation/FR-035-bind-ecosystem-subjects.md) is the
  behavioral authority for this value.
- [FR-204](../foundation/FR-204-declared-object-identity.md) supplies the
  universe/type/object identity discipline specialized here.
- [FR-200](../foundation/FR-200-filament-assessment-domain.md) supplies the object
  identity discipline.

## Status

Draft. This artifact records the owner ruling for specification issue #28.
Executable cross-repository binding evidence remains planned in the family test
matrices; link-time binding-requirement coordinates are not claimed as concrete
runtime identities.
