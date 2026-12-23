# Current shared-reference structural schema

The standard publishes [the schema](schema.json) at
`proposals/shared-reference-2-draft/schema.json` through
`filament_specification::published_file`. Its identifier is
`urn:ix:shared-reference:2-draft`. Consumers resolve this identifier locally
for code generation and validation.

An envelope has exactly `wireVersion`, `kind` and `value`.
`wireVersion` is `ix.shared-reference/2-draft`. The envelope kind selects
an artifact or semantic reference.

## Artifact reference

An artifact value selects `ix.artifact-ref/3-draft` and carries exactly the
eight members defined by [FR-493](../../spec/objects/interfaces/FR-493-artifact-reference-value-object.md).
`kind`, `authority` and `identity` are nonempty strings. `wire` contains
nonempty `identity` and `version` strings. The required `language` and
`semanticProfile` fields each accept explicit null or their respective
closed record. `requiredFeatures` is a required array of unique nonempty
strings and may be empty.

The reader matches the exact role at the consumer boundary.
[FR-017](../../spec/functional/foundation/FR-017-select-verification-artifact-roles.md)
defines the verification roles. The observation key is kind, authority and
identity. Changed wire or bytes under that key conflict, as specified by
[FR-004](../../spec/functional/foundation/FR-004-separate-artifact-identities.md).

## Semantic reference

A semantic value has exactly `artifact`, `language`, `semanticProfile` and
`requiredFeatures`. A null semantic profile requires null language and an
empty feature set. The strict reader checks that the outer metadata is the
exact projection of the nested artifact.
[FR-494](../../spec/objects/interfaces/FR-494-semantic-reference-value-object.md)
defines projection. [FR-486](../../spec/functional/foundation/FR-486-compare-required-features.md)
defines equality by decoded feature-set membership.

## Qualification

[FR-014](../../spec/functional/foundation/FR-014-read-exact-wire.md) governs
strict intake, including duplicate decoded keys and unsupported selectors.
[IT-003](../../spec/integration/IT-003-verification-reference-amendment.md)
records structural validation, generated wire checks and strict-reader and
report evidence as distinct observations.

The saved [historical fixtures](fixtures/README.md) retain their authored
bytes. Current production examples come from real producer output. The
historical draft-1 schema is available in Git history. Current readers refuse
its artifact, semantic, source-map and migration forms.
