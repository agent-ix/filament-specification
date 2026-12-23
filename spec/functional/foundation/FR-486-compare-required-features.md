---
id: FR-486
title: "Compare required features of a shared reference"
type: FR
relationships:
  - target: "ix://agent-ix/filament-specification/US-004"
    type: traces_to
  - target: "ix://agent-ix/filament-specification/FR-493"
    type: depends_on
  - target: "ix://agent-ix/filament-specification/FR-494"
    type: depends_on
  - target: "ix://agent-ix/filament-specification/FR-017"
    type: depends_on
---
# FR-486: Compare required features of a shared reference

## Description

When a consumer compares shared references, it SHALL compare their required features as duplicate-free decoded sets.

## Inputs

Artifact and semantic references whose `requiredFeatures` members are defined
by [FR-493](../../objects/interfaces/FR-493-artifact-reference-value-object.md)
and [FR-494](../../objects/interfaces/FR-494-semantic-reference-value-object.md).

## Outputs

A checked feature set, an invalid-wire refusal for a duplicate decoded member, or
an unknown-required-feature refusal.

## Behavior

Set comparison applies to semantic projection, expected-reference matching
and lookups of validated reference proofs. Comparison preserves the owning
contract's order and identity rules for every other collection.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-486-AC-1 | Reordered unique `requiredFeatures` compare equal. Duplicate decoded features refuse before comparison as `invalid-wire`. An unknown required feature refuses interpretation as `unsupported-selection`. | Test |
| FR-486-AC-2 | A proof lookup matches the same reference with reordered features and fails after one member changes. Reordering a reference sequence whose owning contract requires order fails sequence equality. | Test |

## Dependencies

- [US-004](../../usecase/US-004-retain-evidence-meaning.md) and [FR-017](FR-017-select-verification-artifact-roles.md).
- [FR-493](../../objects/interfaces/FR-493-artifact-reference-value-object.md) defines the artifact feature set. [FR-494](../../objects/interfaces/FR-494-semantic-reference-value-object.md) defines its semantic projection.
- [NFR-002](../../non-functional/NFR-002-classify-resource-incompleteness.md) preserves incomplete outcomes.
- [IT-003](../../integration/IT-003-verification-reference-amendment.md) separates producer structure from a fully qualified shared reader.

## Status

Validated.
