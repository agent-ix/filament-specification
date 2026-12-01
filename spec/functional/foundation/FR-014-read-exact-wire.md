---
id: FR-014
title: "Read the selected closed interchange version"
type: FR
relationships:
  - target: "ix://agent-ix/filament-specification/US-004"
    type: traces_to
  - target: "ix://agent-ix/filament-specification/FR-032"
    type: depends_on
  - target: "ix://agent-ix/filament-specification/FR-493"
    type: depends_on
  - target: "ix://agent-ix/filament-specification/FR-494"
    type: depends_on
---
# FR-014: Read the selected closed interchange version

## Description

When the reader decodes a selected reference envelope, it SHALL validate the selected value against the closed `ArtifactRef` or `SemanticRef` value object defined by [FR-493](../../objects/interfaces/FR-493-artifact-reference-value-object.md) and [FR-494](../../objects/interfaces/FR-494-semantic-reference-value-object.md).

## Inputs

One UTF-8 JSON document and the supported version/kind registry.

## Outputs

A decoded `ArtifactRef` or `SemanticRef`, or a typed wire/version/feature refusal.

## Behavior

- The `ix.shared-reference/2-draft` envelope is closed and contains exactly `wireVersion`, `kind` and `value`; `kind` selects an ArtifactRef or SemanticRef value.
- The reader SHALL refuse an unknown selected envelope, artifact-reference or wire version as `unsupported-version`, without inferring an older wire form.
- The reader SHALL refuse malformed closed records, duplicate decoded member names, omitted required members, invalid scalar values and invalid null-profile combinations as `invalid-wire`.
- Unsupported required features follow [FR-032](FR-032-preserve-language-evolution.md).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-014-AC-1 | A duplicate decoded member name receives invalid-wire. | Test |
| FR-014-AC-2 | An omitted requiredFeatures member receives invalid-wire. | Test |
| FR-014-AC-3 | An unknown shared-reference version, artifact-reference version or selected wire version receives unsupported-version; no older wire form is inferred. | Test |
| FR-014-AC-4 | Decoding an artifact reference preserves the membership of its unique `requiredFeatures` set regardless of the input array order. | Test |
| FR-014-AC-5 | A duplicate required feature receives invalid-wire. | Test |
| FR-014-AC-6 | A valid `ArtifactRef` with all semantic metadata members decodes with each field preserved exactly; the reader does not fetch artifact bytes to decode the reference. | Test |
| FR-014-AC-7 | An artifact or semantic reference with an omitted required member, unknown member, invalid scalar, duplicate decoded key, or invalid null-profile combination refuses as `invalid-wire` before returning a decoded value. | Test |

## Dependencies

- [US-004](../../usecase/US-004-retain-evidence-meaning.md) supplies the user need.
- [FR-493](../../objects/interfaces/FR-493-artifact-reference-value-object.md) defines the closed ArtifactRef value object.
- [FR-494](../../objects/interfaces/FR-494-semantic-reference-value-object.md) defines the closed SemanticRef value object.
- [FR-032](FR-032-preserve-language-evolution.md) refuses unsupported required features.
- [Detailed contract or implementation evidence](../../../proposals/state-core/interchange.md) supplies the scoped context.

## Status

Validated. Consumer-specific execution and matrix status remain separate; no
acceptance criterion is claimed satisfied solely because this artifact has
been authored.
