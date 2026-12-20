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
- The current reader SHALL select only the `ix.shared-reference/2-draft` envelope and the `ix.artifact-ref/3-draft` reference defined by FR-493. The schema identifier is `urn:ix:shared-reference:2-draft` and resolves locally.
- If raw JSON has a duplicate decoded member name, then the raw reader SHALL
  refuse it as `invalid-wire` before materializing the affected object or
  dispatching on any selector.
- After raw intake, if an envelope, artifact-reference or selected wire
  version is unsupported, then the reader SHALL refuse it as
  `unsupported-version` before constructing a reference.
- If a supported envelope has an invalid kind, closed shape, scalar, or semantic null-profile combination, then the reader SHALL refuse it as `invalid-wire`. Missing required members and explicit null are distinct.
- If a decoded SemanticRef's outer metadata differs from the projection required by FR-494, then the reader SHALL refuse it as `invalid-wire` before returning a reference. The comparison uses exact language and profile values and decoded feature-set equality.
- Unsupported required features follow [FR-032](FR-032-preserve-language-evolution.md).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-014-AC-1 | Duplicate decoded member names receive `invalid-wire` before version dispatch, including an escape-equivalent duplicate selector with an unsupported value. | Test |
| FR-014-AC-2 | An omitted requiredFeatures member receives invalid-wire. | Test |
| FR-014-AC-3 | A document with no duplicate decoded names and an unsupported shared-reference, artifact-reference or selected wire version receives `unsupported-version` without returning a reference. | Test |
| FR-014-AC-4 | Decoding an artifact reference preserves the membership of its unique `requiredFeatures` set regardless of the input array order. | Test |
| FR-014-AC-5 | A duplicate required feature receives invalid-wire. | Test |
| FR-014-AC-6 | A valid `ArtifactRef` with all semantic metadata members decodes with each field preserved exactly; the reader does not fetch artifact bytes to decode the reference. | Test |
| FR-014-AC-7 | An artifact or semantic reference with an omitted required member, unknown member, invalid scalar or duplicate decoded key refuses as `invalid-wire` before returning a decoded value. A SemanticRef with an invalid null-profile combination also refuses as `invalid-wire`. | Test |
| FR-014-AC-8 | A document with the current selectors but the historical five-member or revision-bearing or digest-bearing ArtifactRef shape refuses as `invalid-wire`, with no reference returned. | Test |
| FR-014-AC-9 | An otherwise structurally valid SemanticRef whose outer language, semantic profile or feature set differs from its nested ArtifactRef refuses as `invalid-wire`. Reordering the same decoded feature set passes the projection check. | Test |

## Dependencies

- [US-004](../../usecase/US-004-retain-evidence-meaning.md) supplies the user need.
- [FR-493](../../objects/interfaces/FR-493-artifact-reference-value-object.md) defines the closed ArtifactRef value object.
- [FR-494](../../objects/interfaces/FR-494-semantic-reference-value-object.md) defines the closed SemanticRef value object.
- [FR-032](FR-032-preserve-language-evolution.md) refuses unsupported required features.
- [The current structural schema](../../../proposals/shared-reference-2-draft/schema.json) defines the shape consumed before semantic checks.

## Status

Validated. Consumer-specific execution and matrix status remain separate; no
acceptance criterion is claimed satisfied solely because this artifact has
been authored.
