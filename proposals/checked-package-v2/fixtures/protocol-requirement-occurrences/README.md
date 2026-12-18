# Protocol requirement occurrences

These vectors publish the FR-464 occurrence carrier from a package with three
sibling units. Unit `a` declares the predicate and `Earlier`, unit `b` declares
`Due` and `Twin`, and unit `c` declares the two protocols. `same-package.json`
is the local case; `foreign-package.json` supplies the foreign target.

Both package fixtures already contain the three
`clause_population_bounds` and three `clause_population_domains` groups required
by the current schema. The `protocol_requirement_occurrences` member is tested
by varying only its row set in `vectors.json`; no schema overlay or other
package-field merge is needed. The Rust controls validate the carrier schema,
the source and target facts that distinguish vector cases, and full-schema
admission of the fixture packages with the valid or refusal-vector rows.

The emitted protocol occurrence entries bear source `repo:a`, although the
protocol declarations were authored in `repo:c`. The target occurrence and
declaration region for `Due` and `Twin` bear `repo:b`. Both labelled sources
belong to the containing package's admitted source set.
