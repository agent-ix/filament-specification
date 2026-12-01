---
id: FR-493
title: "Define the ArtifactRef value object"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-004
    type: traces_to
---
# FR-493: Define the ArtifactRef value object

## Description

The shared reference contract SHALL define `ArtifactRef` as the closed value
object with the fields and constraints below.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---:|---|
| `refVersion` | String | 1..1 | Exactly `ix.artifact-ref/3-draft`. |
| `kind` | String | 1..1 | Nonempty artifact-role name. |
| `authority` | String | 1..1 | Nonempty. |
| `identity` | String | 1..1 | Nonempty. |
| `wire` | `WireRef` | 1..1 | Closed record with nonempty `identity` and `version`. |
| `language` | `LanguageRef` or null | 1..1 | A non-null value is a closed record with nonempty `identity` and `edition`. |
| `semanticProfile` | `SemanticProfileRef` or null | 1..1 | A non-null value is a closed record with nonempty `identity` and `version`. |
| `requiredFeatures` | Set of String | 1..1 | Duplicate-free decoded set; every member is a nonempty string. |

`WireRef` contains exactly `identity` and `version`.
`LanguageRef` contains exactly `identity` and `edition`.
`SemanticProfileRef` contains exactly `identity` and `version`.
Every nested record is closed. The object has no identity of its own; its
`kind`, `authority`, `identity` and `wire` values are data carried by the
reference.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-493-AC-1 | An `ArtifactRef` contains exactly the eight fields above, and each nested record and scalar meets its stated closed shape and constraints. | Test |

## Dependencies

- [US-004](../../usecase/US-004-retain-evidence-meaning.md) supplies the need for exact, versioned reference meaning.

## Status

Validated.
