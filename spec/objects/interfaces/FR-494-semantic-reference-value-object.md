---
id: FR-494
title: "Define the SemanticRef value object"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-004
    type: traces_to
  - target: ix://agent-ix/filament-specification/FR-493
    type: depends_on
---
# FR-494: Define the SemanticRef value object

## Description

The shared reference contract SHALL define `SemanticRef` as the closed value
object with the fields, null-profile invariant and ArtifactRef projection
below.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---:|---|
| `artifact` | `ArtifactRef` | 1..1 | Preserves the complete source value defined by [FR-493](FR-493-artifact-reference-value-object.md). |
| `language` | `LanguageRef` or null | 1..1 | The exact value carried by the source ArtifactRef. |
| `semanticProfile` | `SemanticProfileRef` or null | 1..1 | The exact value carried by the source ArtifactRef. |
| `requiredFeatures` | Set of String | 1..1 | The exact duplicate-free set carried by the source ArtifactRef. |

When `semanticProfile` is null, `language` is null and `requiredFeatures` is
empty. Required-feature ordering is not semantic; comparisons use set
membership as specified by
[FR-486](../../functional/foundation/FR-486-compare-required-features.md).

Deriving a `SemanticRef` from an `ArtifactRef` preserves the complete source
value under `artifact` and copies `language`, `semanticProfile` and
`requiredFeatures` exactly. The derivation does not read or fetch the
referenced artifact.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-494-AC-1 | A `SemanticRef` contains exactly `artifact`, `language`, `semanticProfile` and `requiredFeatures`; null `semanticProfile` is admitted only with null `language` and an empty feature set. | Test |
| FR-494-AC-2 | Deriving a `SemanticRef` preserves the full source `ArtifactRef` under `artifact` and copies the three semantic metadata fields exactly without reading or fetching referenced bytes. | Test |

## Dependencies

- [FR-493](FR-493-artifact-reference-value-object.md) defines the source ArtifactRef value object.
- [US-004](../../usecase/US-004-retain-evidence-meaning.md) supplies the need for exact, versioned reference meaning.

## Status

Validated.
