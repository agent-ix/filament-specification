# Protocol requirement occurrences

These vectors publish the FR-464 occurrence carrier from a package with three
sibling units. Unit `a` declares the predicate and `Earlier`, unit `b` declares
`Due` and `Twin`, and unit `c` declares the two protocols. The two submission
orders emitted byte-identical packages, so both orders in `vectors.json`
share the preserved `same-package.json`. The separately assembled package
in `foreign-package.json` supplies the foreign target. Neither capture
contains the new carrier.

The occurrence rows and refusal expectations in `vectors.json` are inputs
for the strict reader. The standard's Rust controls check the new carrier's
schema and the facts that distinguish fixture cases. The original captures
predate the mandatory `clause_population_bounds` and
`clause_population_domains` arrays in the current schema. Keep both captures
byte-for-byte intact. To form a deterministic current-schema shape companion,
merge the two fields from `current-schema-overlay.json` into each capture's
`checked_term_data`, then set the local positive's top-level
`protocol_requirement_occurrences` to `valid.rows` from `vectors.json`.
`protocol_requirement_occurrence_vectors` verifies the resulting local
positive and each published reader-vector row set against the complete current
JSON schema. This overlay establishes schema validity only; it does not claim
strict-reader completeness or an outcome for provider reader execution.

The emitted protocol occurrence entries in this capture bear source
`repo:a`, although the protocol declarations were authored in `repo:c`.
The target occurrence and declaration region for `Due` and `Twin` bear
`repo:b`. The capture preserves these source maps. Both labelled sources
belong to the containing package's admitted source set.
