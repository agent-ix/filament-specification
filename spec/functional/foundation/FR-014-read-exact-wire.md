---
id: FR-014
title: "Read the selected closed interchange version"
type: FR
relationships:
  - target: "ix://agent-ix/filament-specification/US-004"
    type: traces_to
  - target: "ix://agent-ix/filament-specification/FR-032"
    type: depends_on
  - target: "ix://agent-ix/filament-specification/FR-017"
    type: depends_on
  - target: "ix://agent-ix/filament-specification/FR-486"
    type: depends_on
---
# FR-014: Read the selected closed interchange version

## Description

When the reader decodes a reference envelope, it SHALL validate the exact selected closed wire contract. When the reader interprets an artifact reference as a semantic reference, it SHALL derive semantic metadata only from fields carried by that artifact reference.

## Inputs

One UTF-8 JSON document and the supported version/kind registry.

## Outputs

A structurally valid selected record, a semantic reference derived from an artifact reference, or a typed wire/version/feature refusal.

## Behavior

The `ix.shared-reference/2-draft` envelope is closed and contains `wireVersion`, `kind` and `value`; `kind` selects an artifact or semantic reference. An artifact value selects `ix.artifact-ref/3-draft` and contains the required members `refVersion`, `kind`, `authority`, `identity`, `wire`, `language`, `semanticProfile` and `requiredFeatures`. `authority` and `identity` are nonempty strings. `wire` is a closed record with nonempty `identity` and `version`. `language` is `null` or a closed record with nonempty `identity` and `edition`; `semanticProfile` is `null` or a closed record with nonempty `identity` and `version`. `requiredFeatures` is a duplicate-free set of nonempty strings. A semantic value is a closed record containing `artifact`, `language`, `semanticProfile` and `requiredFeatures`. A null `semanticProfile` requires a null `language` and an empty `requiredFeatures` set.

Deriving a `SemanticRef` preserves the full `ArtifactRef` under `artifact` and copies its `language`, `semanticProfile` and `requiredFeatures` values to the corresponding top-level members. The reader does not infer those values from referenced artifact bytes or fetch the artifact. Feature-set ordering and unsupported-feature behavior follow FR-486 and FR-032. Unsupported selected versions refuse; no older wire form is inferred as a fallback.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-014-AC-1 | A duplicate decoded member name receives invalid-wire. | Test |
| FR-014-AC-2 | An omitted requiredFeatures member receives invalid-wire. | Test |
| FR-014-AC-3 | An unknown shared-reference version, artifact-reference version or selected wire version receives unsupported-version; no older wire form is inferred. | Test |
| FR-014-AC-4 | A reordered unique feature set compares equal. | Test |
| FR-014-AC-5 | A duplicate required feature receives invalid-wire. | Test |
| FR-014-AC-6 | A valid `ArtifactRef` with all three semantic metadata members derives a `SemanticRef` that preserves the complete artifact reference and copies those members exactly; no artifact payload read or network fetch supplies the metadata. | Test |
| FR-014-AC-7 | An artifact or semantic reference with an omitted required member, unknown member, invalid scalar, duplicate decoded key, or a null `semanticProfile` with non-null `language` or nonempty `requiredFeatures` refuses before producing a semantic reference. | Test |

## Dependencies

- [US-004](../../usecase/US-004-retain-evidence-meaning.md) supplies the user need.
- [FR-032](FR-032-preserve-language-evolution.md) refuses unsupported required features.
- [FR-017](FR-017-select-verification-artifact-roles.md) selects the expected artifact role.
- [FR-486](FR-486-compare-required-features.md) defines feature-set comparison and duplicate handling.
- [Detailed contract or implementation evidence](../../../proposals/state-core/interchange.md) supplies the scoped context.

## Status

Validated. No human acceptance is claimed. Consumer-specific execution and
matrix status remain separate; no acceptance criterion is claimed satisfied
solely because this artifact has been authored.
