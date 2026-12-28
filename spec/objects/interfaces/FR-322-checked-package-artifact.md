---
id: FR-322
title: "Immutable checked-package artifact"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/FR-491
    type: references
  - target: ix://agent-ix/filament-specification/FR-834
    type: references
  - target: ix://agent-ix/filament-specification/FR-001
    type: references
  - target: ix://agent-ix/filament-specification/FR-176
    type: references
  - target: ix://agent-ix/filament-specification/FR-492
    type: references
  - target: ix://agent-ix/filament-specification/FR-610
    type: references
  - target: ix://agent-ix/filament-specification/interface_004
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-468
    type: references
  - target: ix://agent-ix/filament-specification/FR-132
    type: references
  - target: ix://agent-ix/filament-specification/FR-195
    type: references
  - target: ix://agent-ix/filament-specification/FR-201
    type: references
  - target: ix://agent-ix/filament-specification/FR-340
    type: references
  - target: ix://agent-ix/filament-specification/FR-341
    type: references
  - target: ix://agent-ix/filament-specification/FR-370
    type: references
  - target: ix://agent-ix/filament-specification/FR-342
    type: references
  - target: ix://agent-ix/filament-specification/FR-464
    type: references
  - target: ix://agent-ix/filament-specification/FR-465
    type: references
  - target: ix://agent-ix/filament-specification/FR-466
    type: references
  - target: ix://agent-ix/filament-specification/FR-481
    type: references
  - target: ix://agent-ix/filament-specification/FR-440
    type: references
  - target: ix://agent-ix/filament-specification/FR-375
    type: references
  - target: ix://agent-ix/filament-specification/FR-432
    type: references
  - target: ix://agent-ix/filament-specification/FR-441
    type: references
  - target: ix://agent-ix/filament-specification/FR-830
    type: references
  - target: ix://agent-ix/filament-specification/FR-043
    type: references
  - target: ix://agent-ix/filament-specification/FR-150
    type: references
  - target: ix://agent-ix/filament-specification/FR-154
    type: references
  - target: ix://agent-ix/filament-specification/FR-208
    type: references
  - target: ix://agent-ix/filament-specification/FR-340
    type: references
  - target: ix://agent-ix/filament-specification/FR-149
    type: references
  - target: ix://agent-ix/filament-specification/FR-151
    type: references
  - target: ix://agent-ix/filament-specification/FR-153
    type: references
  - target: ix://agent-ix/filament-specification/FR-383
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-019
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-383
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/TC-1063
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-246
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-075
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-093
    type: references
  - target: ix://agent-ix/filament-specification/FR-660
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-103
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-092
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-094
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-391
    type: references
  - target: ix://agent-ix/filament-specification/FR-339
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-350
    type: references
  - target: ix://agent-ix/filament-specification/FR-451
    type: references
  - target: ix://agent-ix/filament-specification/FR-307
    type: references
  - target: ix://agent-ix/filament-specification/FR-460
    type: references
  - target: ix://agent-ix/filament-specification/FR-461
    type: references
  - target: ix://agent-ix/filament-specification/FR-469
    type: references
  - target: ix://agent-ix/filament-specification/FR-415
    type: references
  - target: ix://agent-ix/filament-specification/FR-368
    type: references
  - target: ix://agent-ix/filament-specification/FR-366
    type: references
  - target: ix://agent-ix/filament-specification/FR-429
    type: references
  - target: ix://agent-ix/filament-specification/FR-417
    type: references
  - target: ix://agent-ix/filament-specification/FR-438
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-364
    type: references
  - target: ix://agent-ix/filament-specification/FR-433
    type: references
  - target: ix://agent-ix/filament-specification/FR-171
    type: references
---

# FR-322: Immutable checked-package artifact

## Description

When a native complete-V1 package completes linking and checking, the producer
SHALL use the immutable `filament.checked-package/v2` contract below rather than
an untyped map, display string or implementation-local structure. Its normative
closed schema and independent vectors are the I04 public boundary; native
parser/CST and implementation-private package values are not part of that
boundary.

## Native source production scope

A node form or operation identity being admitted does not by itself require a
native complete-V1 source producer to emit it. An FSpec source requirement
SHALL state which complete-V1 source construct, or specified derived form,
produces a form before that form is required native-source coverage. The
complete-V1 grammar in FR-339 defines syntax; a token or literal production
alone does not define a checked-package mapping. A source requirement that adds
such a mapping also adds its form to required source coverage.

A native-source qualification corpus such as FSL FR-350 SHALL use the required
forms as its source-coverage set. A form classified as intentionally no
producer SHALL be outside that set: it needs no native source example, is not
an outstanding unproduced form, and SHALL NOT block full qualification. This
classification does not remove the form from the checked-package schema or
waive any reader's specified admission and refusal behavior. A corpus may
still use package-level reader vectors for it.

The following forms have no required native complete-V1 source producer:

| Form | Source-coverage classification | Basis |
|---|---|---|
| `filament.op.claim.clause` | Intentionally no producer | No FSpec source requirement maps a complete-V1 source construct or derived form to this operation identity. |
| `value`/`collection_value` | Intentionally no producer | FR-339's grammar for collection literals does not specify a mapping to this checked-package node form. |
| `correspondence`/`binding_role` | Intentionally no producer | No FSpec source requirement maps a complete-V1 source construct or derived form to this node form. |
| `correspondence`/`profile_correspondence` | Intentionally no producer | No FSpec source requirement maps a complete-V1 source construct or derived form to this node form. |
| `correspondence`/`source_locus` | Intentionally no producer | No FSpec source requirement maps a complete-V1 source construct or derived form to this node form. |

The `state`/`snapshot` form is outside native source production by the separate
state boundary: FSL FR-105 requires S4 to emit no snapshot, and ADR-012 §15.4
keeps snapshots as run observations outside package identity. It is not an
unproduced form and SHALL NOT be made a source-coverage or full-qualification
blocker. This classification does not change checked-package reader
requirements.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| contract_version | String | 1..1 |  |
| name | String | 1..1 |  |
| lock | JsonObject | 1..1 |  |
| lock_dependency_selections | JsonObject | 0..* |  |
| lock_refinement_internals | JsonObject | 0..1 |  |
| lock_dependency_clock_selections | JsonObject | 0..1 |  |
| semantic_graph | JsonObject | 1..1 |  |
| source_map | JsonObject | 1..1 |  |
| refinement_step_rows | JsonObject | 0..1 |  |
| checked_term_data | JsonObject | 0..1 |  |
| temporal_clause_names | JsonObject | 0..1 |  |
| claim_names | JsonObject | 0..1 |  |
| protocol_requirement_occurrences | JsonObject | 0..1 |  |
| protocol_correlation_occurrences | JsonObject | 0..1 |  |
| type_invariant_forms | JsonObject | 0..1 |  |
| schedulability_claims | JsonObject | 0..1 |  |
| operation_effects | JsonObject | 0..1 |  |
| operation_bodies | JsonObject | 0..1 |  |
| requirement_items | JsonObject | 0..1 |  |
| path_condition_frames | JsonObject | 0..1 |  |
| capability_report | JsonObject | 1..1 |  |
| diagnostics | JsonObject | 1..1 |  |

## Field sources

Type and Multiplicity above were derived from the retained text below. Where that text does not state a value, or states a form the table cannot hold, the row is listed here.

| Field | Derivation note |
|---|---|
| contract_version | exactly `filament.checked-package/v2` |
| name | non-empty package identity; equal only when UTF-8 bytes are equal |
| lock | source-document, edition, ordered semantic, assurance and composition profile selections, dependency and required-feature identities; entries are `{authority, identity}` |
| lock_dependency_selections | lock member `/lock/dependency_selections`; one `{identity}` per directly imported library, strictly ascending UTF-8 byte order; multiplicity when none not stated in source; see Field sources |
| lock_refinement_internals | lock member only; present only when some refinement list is non-empty, absent otherwise (absent is the empty list, never null or []) |
| lock_dependency_clock_selections | lock member only; present only when a library unit of the closure takes a clock configuration from the compile request, absent otherwise (never null or []) |
| semantic_graph | one `filament.checked-semantic-graph/v2` closed tagged-node union; tags scalar_type, composite_type, bounded_domain, value, expression, function, model, relation, state, temporal, protocol, claim, correspondence, extension, hybrid |
| source_map | total semantic-occurrence to source-region mapping keyed (node_id, role, ordinal) |
| refinement_step_rows | absent exactly when no relation/refinement node has a steps entry; else a nonempty array |
| checked_term_data | closed carrier; required for the covered clause occurrences under "Clause population bounds" and whenever another family requires rows |
| temporal_clause_names | absent exactly when the graph has no temporal/temporal_clause node; see Field sources |
| claim_names | absent exactly when the graph has no name-eligible state/state_clause, relation/refinement, correspondence/component_composition or claim node other than a claim/value_validity or claim/operation_contract record node; imported-operation state clauses are not name-eligible (FR-341); see Field sources |
| protocol_requirement_occurrences | `JsonObject` follows this property inventory's generic JSON aggregate type convention; the wire type is an optional array of closed rows under FR-464. The producer carries it when any local protocol has a nonempty requirements set. Legacy absence leaves exact authored occurrence provenance unavailable. A present array covers each local protocol's structural set and carries the authored requirement and package temporal positions. It is outside all structural identity preimages. |
| protocol_correlation_occurrences | optional array (FR-831); absent means the authored correlation provenance is unavailable, never empty; present is complete, and `[]` only when every eligible control occurrence has an empty `related`; outside every identity preimage |
| type_invariant_forms | optional array ([FR-832](FR-832-carry-checked-type-invariant-facts.md)); absent means checked type-invariant facts are unavailable, not empty; present is complete for the selected model documents and lends the original clause, receiver, Boolean body and effective-type applicability |
| schedulability_claims | optional; when present a non-empty array of closed rows with {declaration, occurrence, task_set, release_bindings, mode_switch_bindings}; the two binding arrays are present and may be empty |
| operation_effects | optional; absent means effects are unavailable, not empty |
| operation_bodies | optional; absent means bodies are unavailable, not empty; present is one row per operation member and may be an empty array |
| requirement_items | absent exactly when the package has no requirement record; otherwise one row per record in package order (FR-825) |
| path_condition_frames | absent exactly when every value-validity record has an empty path condition; otherwise a non-empty shared guard-frame table in FR-825 order |
| capability_report | one closed disposition for every required feature and selected model capability; multiplicity not stated in source; see Field sources |
| diagnostics | catalog-qualified, stage-qualified typed causes with exact loci; type and multiplicity not stated in source; see Field sources |


- `contract_version` — exactly `filament.checked-package/v2`, the document-type
  tag that tells a checked package apart from every other document.
- `name` — the package identity: a non-empty string, the library identity an
  importer names, the domain package identity or the compilation unit's own
  identity. Two identities are equal only when their UTF-8 bytes are equal. A
  checked package is identified by its `name` and its declared contents compared
  structurally, never by a value derived from those contents: two checked
  packages are the same package exactly when their JSON values are equal member
  by member and, for arrays, element by element in order. No identifier, hash,
  digest or seal of a package exists.
  This prohibition concerns the identity of a package. It does not bar a
  consumer from holding, in memory, an integrity digest of the exact bytes it
  read or emitted, where a foreign interface the consumer calls requires one
  (FSL's evaluator admits its traces to filament-observation, whose package
  selection requires a SHA-256 digest). Such a digest stays in memory except
  for the `PACKAGE_DIGEST` provenance constant in the exact bytes of the
  [FR-834](../../functional/tooling/FR-834-carry-generate-requests-and-results-as-documents.md)
  generated runtime-monitor module. The generated artifact can carry those
  bytes in the outcome or write them to disk. The digest never names,
  identifies or versions a package and is never compared to decide whether
  two packages are the same package. Only the structural comparison above
  answers that question.
  The lock has no model section and no `ModelRef`: a domain package the source
  selects (FR-154 "Model selection in source") is recorded by its `model_root`
  node alone, whose closed owner is `{kind: "model_root", identity}`. No lock row,
  digest or version exists for a model, and the host supplies
  the document under the identity at read and replay.
- `lock` — exact source-document, edition, ordered semantic, assurance and composition profile, dependency and
  required-feature identities. A source-document entry is `{authority, identity}`
  and carries nothing else: no byte digest of the source exists anywhere in the
  package. A definition selection is a `DefinitionRef` `{authority, identity}`.
  Its `profile_selections` may include the `assurance_profile` role and exact
  `filament.assurance.certified/v1` identity, or `composition_profile` and
  exact `filament.composition.guarantee-powerset/v1` identity; each row is
  retained with its source selections and neither is a semantic layer.
  For a `long_run_fraction` probabilistic claim, the package SHALL retain
  that claim's source-chosen temporal-profile selection as
  [FR-640](FR-640-carry-probabilistic-model-declarations-in-the-checked-package.md)
  specifies, with an equal `DefinitionRef` in a lock row of role
  `temporal_profile`. Multiple such definitions in the lock do not select
  one for all claims. Package emission and typed reading SHALL preserve
  the actual selected `DefinitionRef` as canonical material of that claim,
  participating in its canonical structural reference semantics and visited
  by canonical visitation. An external lookup or sidecar keyed only by claim
  node identity SHALL NOT replace this contribution. Neither
  lock order nor claim order nor another claim's selection nor a default
  supplies a missing association. Each compensation or await body similarly
  retains its own governing `DefinitionRef`, including when its profile
  requires no clock row ("Control temporal-profile selection" below).
- `dependency_selections` — the libraries the unit imports directly
  ([FR-307](../../functional/tooling/FR-307-package-reusable-semantic-libraries.md)):
  one `DependencySelection` per directly imported library identity, each
  `{identity}`, in strictly ascending UTF-8 byte order
  of `identity`. `identity` is the library identity an import names. A library
  identity is a non-empty string with no segment structure: `/`, `.` and
  every other character are ordinary bytes, and two identities are equal
  only when their UTF-8 bytes are equal. A second entry whose `identity` equals
  an earlier entry's refuses `invalid_package`/`conflicting-definition`
  (FR-307's diamond cause), with both entries as loci. Otherwise an entry whose
  `identity` is not strictly after its predecessor's in UTF-8 byte order refuses
  `invalid_package`/`invalid-value` at that entry's pointer. A
  `dependency_reference`'s `package` equals one direct entry's `identity`. A
  supplied dependency package binds to that entry when its `name` equals the
  entry's `identity`; the host supplies exactly one package per identity. A
  reader admitting a package with a non-empty `dependency_selections` is supplied
  each selected dependency's admitted package; an entry with none supplied
  refuses `missing_import`/`missing-selection` at that entry's pointer,
  before any `dependency_reference` check. Supply is checked entry by entry in
  lock order (ascending identity). The reader reports the first failing entry in
  lock order and no later one, so one refusal names one entry. The importing
  package's library closure is derived recursively from its direct entries and
  each selected dependency's derived closure. A dependency's derived closure is
  its own direct lock entries plus the derived closures of its supplied
  dependencies; an admitted dependency exposes that closure to its importer. No
  lock records closure entries. If two paths through those locks reach the same
  library identity and the packages supplied under it are not structurally equal,
  they are two definitions under one identity and the reader refuses `invalid_package`/`conflicting-definition` with both
  dependency paths as loci (FR-307). Each locus is one JSON pointer rooted at the
  importing package: `/lock/dependency_selections/{i}` selects a direct entry,
  and each further `/lock/dependency_selections/{j}` traverses the admitted
  package selected by the preceding entry. The final entry is the conflicting
  one. The derived closure never holds the importing package's own `name`. An
  entry whose `identity` equals that name, whether a direct entry or one reached
  through the locks of selected dependencies, is an import cycle (FR-307), and
  the reader refuses `invalid_package`/`definition-cycle`. The refusal does not
  depend on the content of any package supplied under that identity: it is the
  same whether or not that content is structurally equal to the importing
  package's or to that of another package supplied under the identity, so the
  structural comparison above never decides an entry that names the importing
  package. The refusal has one locus, the selection path from the importing
  package to that entry, in the pointer form above:
  `/lock/dependency_selections/{i}` for a direct entry, and each further
  `/lock/dependency_selections/{j}` traverses the admitted package selected by
  the preceding entry. The final entry is the one that names the importing
  package. A selected dependency whose own closure holds its own `name` is
  refused the same way on its own read, so it is never an admitted dependency of
  another package. The reader checks supply first: a direct entry that names the
  importing package and has no package supplied under it refuses
  `missing_import`/`missing-selection` at that entry's pointer, as any
  unsupplied entry does. A consumer that resolves the import graph before
  packages are supplied, such as a source compile or a handoff directory loader,
  finds the cycle first and refuses `invalid_package`/`definition-cycle`. Both
  refuse. Once every direct entry is supplied, the reader walks the derived
  closure depth first: it takes each lock's entries in lock order, checks an
  entry when it reaches it, and walks the lock of that entry's package before it
  takes the next entry. An entry fails when it names the importing package, or
  when the package supplied under its identity is not structurally equal to the
  one an earlier entry of the walk reached under that identity. The first failing
  entry in this order decides the one refusal, so a closure holding both an
  import cycle and a diamond conflict reports whichever the walk reaches first,
  and no later failure. The other locus of a diamond conflict is the earliest
  entry of the walk that reached the same identity. The ContractPackage reader
  walks its closure in the same order
  ([FR-330](FR-330-contract-package.md)). Listing direct imports only is the producer's canonical form; the reader cannot distinguish an over-listed transitive identity
  from a direct import and does not enforce that form.
- `refinement_internals` — the compilation's refinement internal list
  ([FR-432](../../functional/protocol/FR-432-map-every-protocol-step-in-refinements.md);
  [FR-375](../../functional/analysis/FR-375-declare-model-refinement.md)),
  a lock member only: an array of closed `{refinement, internal}` objects,
  present only when some refinement's list is non-empty and absent otherwise
  (absent is the empty list, never `null` or `[]`). It is canonical: objects
  ascend by `refinement` and each `internal` array ascends by class spelling,
  both in UTF-8 byte order, with no empty `internal` and no repeated
  `refinement` or spelling. An object or spelling not strictly after its
  predecessor refuses `invalid_package`/`invalid-value` at its pointer, and a
  repeated one `invalid_package`/`conflicting-definition` with both entries as
  loci. A reader checks only this shape; whether each spelling resolves is
  decided by the recompile (FR-432).
  Its effect on meaning is already in the refinement nodes' `abstract_internal`
  (FR-375).
- `dependency_clock_selections` — the clock configurations the compilation
  served to the library units of its closure, a lock member only: an array of
  closed `{clock_name, clock}` objects, `clock` in the `ClockConfiguration`
  form of "Temporal clock bindings", one per clock name that a clock-bearing
  declaration of any library unit in the package's derived closure (direct
  or transitive) takes from the request rather than from a model, present only
  when there is one and absent otherwise (never `null` or `[]`). A clock name
  is a role of the whole compile request, so the entry for a clock name that
  the package's own declarations also use holds the same configuration as
  their `temporal_bindings` rows, and the entry is written for it all the
  same: a replay serves every library unit from this member alone and never
  from the package's own rows (FR-323). A library package records its own
  declarations' rows in its own `temporal_bindings`, but a replay recompiles
  the closure from sources alone and reads only the proved package (FR-323),
  so this member is where the proved package keeps the configurations its
  libraries were compiled under; it makes the replay independent of any
  configuration the replay request could supply. It is canonical: objects
  ascend by `clock_name` in UTF-8 byte order with no repeated name. An object
  not strictly after its predecessor refuses `invalid_package`/`invalid-value`
  at its pointer and a repeated `clock_name` `invalid_package`/`conflicting-definition`
  with both entries as loci; an entry whose `clock_name` is `model-steps` or
  `model-time` refuses `invalid_package`/`invalid-value` at
  `/lock/dependency_clock_selections/{i}/clock_name`; an entry whose
  `clock_name` equals a `temporal_bindings` row's with a different `clock`
  refuses `invalid_package`/`conflicting-definition` naming the entry and the
  row. Whether each entry is used, and by a declaration of the matching kind,
  is decided by the recompile (FR-323). The member enters the package bytes,
  and so the package identity, as `refinement_internals` does.
- `semantic_graph` — one `filament.checked-semantic-graph/v2` closed tagged-node
  union. Its current tags are `scalar_type`, `composite_type`,
  `bounded_domain`, `value`, `expression`, `function`, `model`, `relation`,
  `state`, `temporal`, `protocol`, `claim`, `correspondence`, `extension`
  and `hybrid`. An `extension` node, of the one form `extension_form`, carries
  a selected extension's declaration form, with the extension's node kind as
  body data ([FR-469](FR-469-checked-package-extension-nodes.md)). A `hybrid`
  node, of the form `hybrid_model`, `hybrid_mode` or `hybrid_transition`,
  carries a checked hybrid model, one of its modes or one of its transitions
  ([FR-481](FR-481-checked-package-hybrid-model-nodes.md)). A node's identity is its
  `node_id`, a structural id (`Structural node identity` below); node
  identifiers are unique within the graph. **Graph order** is the order of the
  `semantic_graph.nodes` array, which the producer chooses. A reader neither
  sorts the nodes nor requires them in any sort order, so a graph in any order
  is admitted when every other check passes. Graph order is also the index an
  operand row entry and a document-held index segment hold ("Operand index
  segments" below), so reordering the nodes rewrites every row entry and every
  document-held index segment to its node's new index and leaves every node's
  bytes unchanged. Graph order is part of the package
  value that structural equality compares; a node's `ordinal` is producer-assigned
  and is not read from graph order (`Structural node identity` below). Where this
  artifact says that a reader checks nodes "in ascending node-id order", that
  phrase orders the reader's visits for choosing which refusal to report, by the
  componentwise node-id order below; it orders no array of the package. References name a
  compatible declared target by node id; a `state` node with
  `semantic_form: "frame"` carries its references in the closed
  `modifies`/`creates`/`deletes` body shape
  [FR-340](FR-340-checked-package-frame-location.md) specifies; a `state`
  node with `semantic_form: "state_clause"` carries the
  `filament.op.state.clause` application
  [FR-341](FR-341-checked-package-state-clause-body.md) specifies, and one
  with `semantic_form: "operation_anchor"` the binding aggregate
  [FR-342](FR-342-checked-package-operation-anchor-body.md) specifies. A
  `protocol` node whose `semantic_form` is not `protocol_reference` carries the body
  [FR-464](FR-464-checked-package-protocol-node-bodies.md),
  [FR-465](FR-465-checked-package-protocol-declaration-bodies.md) and
  [FR-466](FR-466-checked-package-protocol-control-bodies.md) specify. An
  observe-only boundary
  ([FR-822](../../functional/protocol/FR-822-declare-observe-only-protocol-boundaries-and-typed-recommendations.md))
  is a member of the `protocol`/`role` or `protocol`/`control` node that the
  source marks `observe`: its last body argument `boundary`, the text
  `observe-only` (FR-465, FR-466), part of that node's body, not its `node_id`; a node
  the source does not mark carries no such member. A
  `protocol` node with `semantic_form: "protocol_reference"` is the sole
  protocol-reference carrier. Its body is exactly
  `{term: "reference", target: NodeRef}`: `target` is the local
  node id of a `protocol` node in this same
  `semantic_graph.nodes` collection. It has one or more `expression`
  occurrences, one for each source reference to that target, and no other role;
  no `declaration`, `owner` or `nominal_structure`, a `recursion_group` only as
  "Carrier in a cyclic component" below states,
  the same `semantic_type` as its target, and `dependencies` containing
  exactly that target. A reader identifies the carrier by its tag and form,
  never by a name, a generic reference term in another node or a separate
  collection. A `dependency_reference` cannot be its body or its target;
  selected dependency semantics remain limited to the function-call callee
  described below. The reference body and target are part of the carrier's
  structural identity. Occurrences are not, so every source reference to one
  protocol shares the one carrier, identified once per target. The occurrences of a
  carrier have distinct ordinals, and each has its own `source_map` entry,
  keyed (`node_id`, `expression`, `ordinal`), naming that reference's exact
  source regions. A carrier without an `expression` occurrence, with an
  occurrence of any other role, or whose occurrences or `source_map` entries
  repeat an (`node_id`, `role`, `ordinal`) key is refused as
  FR-322-AC-66 states. The closed V2 schema fixes the carrier's body shape; after
  schema and graph-shape checks, the reader resolves its
  target by exact typed node id. An absent target refuses
  `missing_declaration`/`missing-name`; a present non-`protocol` target or
  unequal `semantic_type` refuses `ill_typed`/`operator-ineligible`, at the
  carrier's `/body/target` pointer. At the declaration step, before frame and
  operation checks, the reader visits carriers in ascending node-id
  order and reports the first that fails.
  The earlier graph-shape step compares `dependencies` with the body target
  without resolving that target; an unequal list is
  `invalid_semantic_graph` at `/dependencies`. Target existence, tag and type
  are checked only at the later carrier join. The carrier has no package
  selector: a key absent locally
  fails this join even if a selected dependency contains that key.
  **Carrier in a cyclic component.** A carrier is a node of the graph like any
  other and takes part in the cycle rule of the `structural` node forms
  ("A recursive reference is legal only when ..."). A predicate-join function
  that refers to its own protocol closes a cycle through the carrier (the
  protocol, the function, the carrier and the protocol again, with any
  further nodes between them). The carrier is then a member of that cyclic
  component, and it MUST carry the component's `recursion_group`, the label
  every other member carries: a producer SHALL write it and a reader SHALL require it. A carrier outside every cycle carries none from a producer, and a label
  on one is admitted and means nothing, as for every node outside every cycle.
  The closed V2 schema therefore admits `recursion_group` on the carrier and
  cannot say whether it is required, because only the graph shows a cycle; the
  reader decides, at the cycle check below. A carrier in a group keeps every
  other carrier rule unchanged: its body `{term: "reference", target}`, its
  `dependencies` (exactly the target), its `expression` occurrences and
  `source_map` entries, the one carrier per target, the carrier join and the
  visiting order of the declaration step, and the caller-funded limits. The
  target is written as the target's `node_id`, an ordinary `reference`, as for
  every reference to a member of a recursion group; the wire has no coordinate
  and no separate in-group reference form. Its `node_id` follows the group rule
  of "Structural node identity": the carrier is an anonymous derived member, so
  its `path` is the path of the group's declared member where the group has
  exactly one and a producer-chosen path otherwise, never derived from the
  target's id, and its `ordinal` is producer-assigned and unique among nodes
  sharing its `package` and `path`. The carrier's structural key is therefore its `node_id` with no operand slot. The reference body and target remain part of the package value but not of a grouped carrier's id, as for every group member, so a body edit does not change that id. Because the id no longer carries the target, the reader enforces the one carrier per target that a derived id enforces by collision: a second carrier whose body target equals an earlier carrier's refuses `invalid_semantic_graph`, with no cause, at the later carrier's `/semantic_graph/nodes/{n}/node_id`, in the graph-shape step with the node-id checks and before the cycle check below (FR-322-AC-286). A carrier outside every group keeps the derived id below.
  For a worked admitted example, take `positive-all-families.json`; its
  `protocol`/`protocol_clause` node `Example::Handshake` is `P`, with the
  conforming FR-464 body. Add one
  carrier `R` with `node_tag: "protocol"`,
  `semantic_form: "protocol_reference"`, `body: {term: "reference",
  target: P.node_id}`, `semantic_type: P.semantic_type`,
  `dependencies: [P.node_id]` and one `expression` occurrence (a second
  source reference to `P` adds a second `expression` occurrence, ordinal 1, and
  its own `source_map` entry to the same `R`; it adds no node). `R`'s node id
  is the derived-node id `{package, path: ["protocol", "protocol_reference", P.node_id], ordinal: 0}`.
  Add `R` to `semantic_graph.nodes`
  and its occurrences to the source map (in ascending ordinal, which is not a
  requirement); the reader admits this package and resolves `R` to
  `P`. Replacing `R.body.target` and its sole dependency together with a local
  non-protocol node's id, or with an id absent from the graph, gives the respective typed refusals above. Adding the second occurrence to `R`
  leaves `R.node_id` unchanged.
  A `composite_type` node with `semantic_form: "union"`, a `value` node with
  `semantic_form: "union_value"` and an `expression` node with
  `semantic_form: "case"` carry the bodies
  [FR-440](FR-440-checked-package-union-and-case-nodes.md) specifies, and
  each union member is keyed as
  [FR-441](FR-441-union-member-key.md) specifies. A
  `value` node with `semantic_form: "parameter"` stands for a value a binder
  binds (a function parameter; a `let`, query, `count` or `sum` binder; a
  `fold` or `reduce` accumulator or element binder; a `forall` or `exists` binder over a clock
  collection, which binds the element place's slot position (or key), typed by the selector's
  domain ("Presence" below); or the `self`, `result`
  and operation parameters of a state clause; or a continuous variable of a
  hybrid model, [FR-481](FR-481-checked-package-hybrid-model-nodes.md)), and
  its `semantic_type` is the bound value's type, except that the binder of an
  annotated `let` is typed by its annotation: the bound value's type node, a
  record type node the value's conforms to, or a type node that
  integer-contains the value's ("Integer containment"). A reader cannot tell
  an annotated `let` from an unannotated one, so it admits any of these at
  every `let` binder, and refuses any other as "Integer containment" states. It carries no `declaration` and no `owner`, and its
  body is exactly `aggregate{[binding "name" = literal text, binding "level"
  = literal integer]}`, in that order: `name` is the binder's name as a
  `text` literal typed at the builtin text node, and `level` is the binder's
  level, its position among the binders in scope where it is bound (FSL
  FR-092), as an `integer` literal typed at the builtin Integer node. It is a
  derived node ("Structural node identity" below), so its id
  depends on its name, level and type and not on the function that binds it.
  **Binder levels in a temporal clause leaf.** In a temporal clause
  ([FR-370](FR-370-checked-package-temporal-clause-body.md)) a binder's level
  is the number of binders already in scope where it is bound, as FSL FR-092
  counts levels: a function's parameters have levels 0 to n-1, and a nested
  binder's level adds its enclosing binders. The clause's `over` parameter
  is level 0. An activation trigger binder takes the next level, 1. The
  captures follow in declaration order. The activation guard is in the scope
  of `over` and the trigger only. Capture initializer k is in the scope of
  `over`, the trigger and the captures declared before capture k. Inside a
  leaf, a `let` binder takes the next level, and its value expression is
  typed in the scope without it, so a binder inside the value takes the
  same level as the `let` binder, and a binder inside the body the level
  after it. A quantifier binder takes the next level for its body. A `fold`
  or `reduce` step binds two binders: its accumulator takes level k and its
  element level k + 1, where k is the number of binders in scope, so the
  step's body is in the scope of both. A `seq` binder `i` ("Refinement row
  expressions"; admitted in a clause leaf by
  [FR-376](../../functional/analysis/FR-376-evaluate-population-valued-mapping-expressions.md)
  "Surface syntax") takes its level by this rule. A hyperproperty body
  wrapper ([FR-402](FR-402-hyperproperty-obligation-identity.md) "Body
  wrapper") has no `over` parameter, trigger or captures of its own: its
  binders in scope are its slot scope (FR-402 "Wrapper slot scope"), the
  `n` atom slots its formula reads, at levels 0 to `n - 1` in ascending
  byte order of their names. A binder-introducing form (`seq`, `let`, a
  quantifier, `fold`, `reduce`) in a wrapper's leaf takes its level by this
  rule with those `n` slots in scope, so its first binder is level `n`, and
  the reader admits it as it admits the same form in a clause leaf.
  The name `#ieee_operand` is reserved for the checker: it names the binder of the `let` that lowering introduces for an IEEE ordering's operands, a source identifier can never spell it (the `Identifier` grammar excludes `#`), and the schema admits it only as the `name` literal of a `value`/`parameter` node's body.
  The node that binds an operation parameter of a state clause is typed by
  the parameter's step 4 type, which reads the parameter's presence: an
  `optional` parameter's node has the `composite_type`/`option` node as its
  `semantic_type`, so changing only a parameter's presence changes that
  parameter node's id and the id of every derived node that names it as an
  operand, while every declared node, the operation's declaring `model` node
  included, keeps its id (its body references change). A parameter of option
  value type `Q` over `T` with presence `required` and a parameter of `T` with
  presence `optional` bind one node.
  A model member (field, operation, clause) has no node of
  its own: it is named by its declaring node and its name. A selected model
  operation in `checked_term_data.dispatch_tables` therefore uses the typed
  witness `{declaring: <eligible model NodeRef>, operation: <original member name>}`;
  the `declaring` node is an admitted `model` node whose `semantic_form` is
  `object_type`, `process`, `state_machine` or `persistence_interface`, and
  `operation` is its exact original member name. A relationship declaring node
  is ineligible. This witness is not a
  graph node id, and a reader or producer never infers either component from a
  name, path or synthetic operation node. A recursive reference is legal only
  when every cycle member names the same explicit `recursion_group`; all other
  graph cycles refuse. A `recursion_group` label on a node outside every
  cycle is admitted and means nothing: the label constrains cycles only, and
  no refusal is invented for an acyclic node that carries one. Any node that
  is not a model declaration node may be a group member, a
  `state`/`state_clause` node included: a protocol whose `attempt` lists a
  state clause whose body calls a predicate that refers back to the protocol
  closes a cycle through that `state_clause` node, which then carries the
  component's `recursion_group` like every other member and takes its
  `node_id` by the group rule of "Structural node identity" instead of its
  application key. The refusal of a `recursion_group` in FR-322-AC-29 applies
  to model declaration nodes (those carrying a `ModelOwner`) only, because
  their ids are a function of `owner` alone and a cycle among model types
  lives in the selected document.
  **Cycle check.** A **cyclic component** is a set of two or more nodes that
  reach one another, or one node that reaches itself, through the edges a reader
  follows when it builds a node's closure: a non-null `semantic_type` other
  than the node's own, each `dependencies` entry and each `reference` term
  target in the body (a self-typed node's absent `semantic_type` edge is not
  one; an own-path operand slot is not an edge, its cycles refuse
  `malformed_wire` earlier, FR-322-AC-280). The reader checks every cyclic
  component in the graph-shape step, after the node-id, dependency-list and
  dangling-`reference` checks and before the owner join, over
  the edges whose two ends are nodes of the graph (an edge to an absent node is
  reported by the later join that owns it, and closes no cycle). The component's
  first member is its member lowest in ascending node-id order. The reader
  refuses `invalid_semantic_graph`, with no cause, at the first member in
  ascending node-id order, across all components, that carries no
  `recursion_group` or whose `recursion_group` differs from that of its
  component's first member (so an unlabelled first member is itself the one
  refused). The locus is `/semantic_graph/nodes/{n}` for a member with no
  label and `/semantic_graph/nodes/{n}/recursion_group` for a member whose
  label differs. The reader finds components with an iterative algorithm whose time is linear in the nodes and edges, with no native call-stack recursion, because a cycle may span any number of nodes. The check adds no limit: a group has no maximum size, the
  caller-funded limits of the reader apply to it as to every other node
  count, and the reader's order after the check, including the carrier join, is
  unchanged. A package whose graph has no cyclic component is read exactly as
  before. Each component is compared with its own first member only, so two
  disjoint cyclic components that reuse one label are both admitted: the
  label's nodes are one group by the rule above, which refuses nothing and
  changes no node id, and the "exactly one declared member" anchor rule of
  "Structural node identity" counts the declared members of all the nodes
  carrying that label, so a producer that reuses a label across components
  chooses the path of an anonymous member as it does for a group of several
  declared members.
  The body walk has a separate termination rule: a directed cycle whose
  members are all entered `expression`, `record_value`, `tuple_value`, `option_value` or
  `map_value` nodes refuses `invalid_semantic_graph`, with no cause, in the
  graph-shape step, at `/semantic_graph/nodes/{i}` for the cycle member with
  the least `node_id`. This refusal applies even when every cycle member has
  the same `recursion_group`; it does not alter admission of cycles that also
  contain a function, predicate, type or protocol node. The body walk does not
  recurse into such a cycle. This rule does not change the ordering of other
  admission checks.
  Every node has one or more exact source occurrences.
- `operation` — every `application` semantic term, wherever it occurs in a node
  body, carries `operator`, `operation: {identity, laws, mode, member,
  leaves}`, `result_type` (the node id of the package type the application
  denotes) and `arguments`; every `literal` term carries `type` (the node id of
  its package type) beside `value_kind` and `value`. Neither type is inferred:
  a reader checks both by the rules of "Operation families, groups and
  constraints" below. `identity` is one
  member of the closed `filament.checked-operation-catalog/v1` published as
  `contracts/checked-operation-catalog-v1.json` in `agent-ix/filament-verification-contracts`,
  whose entry names the
  operation's operator class, operand positions and rest, result form,
  constraints, required law roles, mode kind, member kind and leaf source.
  The catalog's vocabulary is enumerated by one wire schema,
  `proposals/checked-package-v2/schema.json` in this repository: its
  `OperationIdentity`, the application `operator` classes, the `OperationLaw`
  roles, the `OperationMode` kinds and values and the `OperationMember` kinds
  list exactly the catalog's. When a catalog entry introduces an `expression`
  or `scalar_type` `semantic_form` (as FR-829's `place_reference` and
  `clock_reference` do), `schema.json` SHALL list that form in its form
  enumeration in the same release. The catalog records no node forms, so this
  obligation is not checked mechanically against the catalog: it is checked by
  spec review of the change and by the reader tests that admit a package
  carrying the form. The catalog is the definition, `schema.json` the wire
  check, and the readers (filament-contract-ir's strict reader, the shared model oracle)
  read the catalog from `agent-ix/filament-verification-contracts` rather than
  holding a copy. Where this and the requirements that specify it say "the V2
  schema" of the package wire, they name `schema.json`, the one V2 schema; a catalog change and its `schema.json` change are
  released together (FR-322-AC-17).
  `laws` is the ordered list of `{role, definition}` pairs whose roles are
  exactly the entry's roles. For a value law role the `DefinitionRef` names,
  by authority and identity, one of that role's catalogued definitions (integer division truncating/floor/Euclidean,
  IEEE 754-2019 default, Unicode 17.0.0 text) and an exact member of the lock's
  `definition_selections`. For a clause operation (`filament.op.temporal.clause`,
  `filament.op.claim.clause`: role `temporal_profile`; `filament.op.protocol.control`,
  `filament.op.state.transition`: role `protocol_profile`) the `DefinitionRef` is
  a published profile definition of that role, matched by authority and
  identity, and equals a lock `profile_selections` row of that role. The
  application's own law names the selection; another row of that role,
  before or after the matching row, does not select its law. `mode` is `null`
  when the entry names no mode kind
  and otherwise one catalogued `rounding`, `text_profile` or `absence` value.
  Types are authoritative for a `rounding` or `text_profile` mode: the value
  equals the single value pinned by the operand and result types, and a
  disagreement is refused rather than resolved in favour of either. `member` is
  `null` or the entry's `field`, `position`, `element`, `relationship_end`,
  `operation` or `type_argument` member naming its declaring node (a
  `type_argument` member also carries the `alias` of "Named type arguments"
  when the source wrote that argument as a type alias), so a
  projection, navigation or dispatched call resolves its name only in that
  node (for a model-owned member, in its exposed effective members, step 3
  of "Model-owned members"), or
  for a `filament.op.protocol.control`, `filament.op.state.transition` or
  `filament.op.claim.clause` application the `{kind: "profile_operator", operator}`
  member naming one operator the law's profile defines (for a
  `filament.op.protocol.control` application the operators of
  [FR-464](FR-464-checked-package-protocol-node-bodies.md)'s catalog: the
  protocol clause, its declarations and its controls; for a
  `filament.op.state.transition` application the one operator `transition`,
  whose body [FR-341](FR-341-checked-package-state-clause-body.md) fixes; or
  for a claim the temporal operator it applies), or for
  `filament.op.temporal.clause` no member: a temporal clause's body, its
  `filament.op.temporal.*` operator identities and their `temporal_interval` and
  `fairness` members are
  [FR-370](FR-370-checked-package-temporal-clause-body.md)'s,
  or for `filament.op.state.clause` the `{kind: "state_clause", clause}` member
  naming the clause kind (`invariant`, `constraint`, `precondition` or `postcondition`,
  [FR-341](FR-341-checked-package-state-clause-body.md)), including that
  requirement's optional `imported_operation` membership and authored position. A state clause
  carries no law.
  An `operation` member's declaring node is a `model` node whose own
  `semantic_form` is `object_type`, `process`, `state_machine` or
  `persistence_interface`, the forms
  [FR-208](../foundation/FR-208-filament-meaning-vocabulary.md#operation-contracts)'s
  Operation contracts give a dispatched operation; naming any other model
  form, including `systems_interface` (whose ordered feature signatures
  [FR-152](../../functional/type-model/FR-152-bind-systems-model-structures.md)
  gives structural-conformance meaning, never a `dispatch_call` binding),
  refuses `operator-ineligible`/`ill_typed` the same as any other operand
  outside the entry.
  A `field`, `operation` or `relationship_end` member whose declaring node is
  a model declaration node resolves through that node's `owner` in the
  selected document ("Model-owned members" steps 2 and 3), never through the
  declaring node's body, which is empty and names no member: a `field` or
  `operation` by name among the declaring type's exposed effective members,
  and a `relationship_end` among the named ends of the relationship the owner
  names: its `sourceEnd.role` (forward) and, only when the document declares
  one, its `targetEnd.role` (inverse). A `targetEnd` with no `role` has no
  inverse end, and a `relationship_end` naming a role the relationship does not
  name, the missing inverse included, refuses `missing_declaration`/`missing-name`
  (FR-322-AC-56); no name is synthesized for an absent inverse. A reader checks
  only that a present role is a non-empty string. The wire member names the
  relationship node as its `declaration` and the end's role as its `name`; the
  optional `population` key and its checks are "Population link of a
  `reaches`" below;
  [FR-152](../../functional/type-model/FR-152-bind-systems-model-structures.md)'s
  runtime navigation `r.name` over `r: Reference<T>` is the source lookup that
  produces it. Traversing the named end obeys FR-152's direction rule, even
  when the inverse is named: the forward end (`sourceEnd.role`, source to
  target) needs the relationship's `direction` to be `source-to-target`,
  `bidirectional` or `undirected`, and the inverse end (`targetEnd.role`,
  target to source) needs `target-to-source`, `bidirectional` or `undirected`;
  any other traversal refuses `ill_typed`/`operator-ineligible`.
  An absent profile law, a law of the wrong profile kind, a profile the lock
  does not select and an operator the profile does not define refuse as
  `operation-law-missing`, `operation-law-mismatch`, `operation-law-unselected`
  and `operation-member-mismatch` respectively.
  `leaves` is empty unless the entry names a leaf source; it then lists,
  in the order of the "Structural leaf walk" below, one `{path, laws, mode}`
  entry for every text leaf and every float leaf of the compared type
  (`operand:0`, `inner:0`) or, for `result_inner`, of the element type of a
  `set`, `bag` or `ordered_set` result (`field:<name>`, `member:<name>`,
  `position:<n>` and `inner` segments), a text leaf with the text profile law
  and the mode that leaf's type pins and a float leaf with the `ieee_profile`
  law and mode `null`, and one `{path, laws: [], mode: null}` entry for every
  recursion leaf, whose path ends in a `recursion:<d>` segment. IEEE values have no
  `eq`, `ne` or ordering operation: `filament.op.ieee.numeric_equal`,
  `filament.op.ieee.total_order` and `filament.op.ieee.bit_identical` are three
  distinct identities, and `filament.op.ieee.float32.negate` and
  `filament.op.ieee.float64.negate` are the sign-bit flip of one float of their
  width, with the law `ieee_profile` and mode `null` (the operation rounds
  nothing).
  `filament.op.ieee.float32.fma` and `filament.op.ieee.float64.fma` are fused
  multiply-add, `a * b + c` rounded once: an application of operator `call`
  with exactly three `reference` arguments, in the order a, b, c, each of the
  identity's width (`float32` or `float64`), the same width as `result_type`,
  the law `ieee_profile` and the `rounding` mode the operand and result types
  pin (FR-148); the wire is the generic application, with no dedicated FMA
  node. A wrong argument count, an operand of the other width or of another
  family and a `result_type` of another width refuse `ill_typed`/`operator-ineligible`,
  a node with no `rounding` mode `invalid_package`/`operation-mode-mismatch` and
  one with no `ieee_profile` law `operation-law-missing`
  (`proposals/checked-package-v2/fma-application-vectors.json`, FR-322-AC-307). A comparison reaching a float leaf is admitted: `=` over a bare
  float is `filament.op.ieee.numeric_equal` and `!=` is `filament.op.boolean.not`
  over it, and `filament.op.structural.eq` and `.ne` over a type holding a float
  at any depth list that float leaf (FR-149 "IEEE relations"). The
  one-occurrence collection forms of FR-145 have three identities:
  `filament.op.collection.sequence.drop_first` and
  `filament.op.collection.ordered_set.drop_first` take one operand of their own
  family (a `set` or `bag` operand has no first occurrence and refuses
  `operator-ineligible`) and have a `result_type` of that family, whose bound
  is the FR-145 derived bound; and `filament.op.collection.remove_one` takes one
  `collection_kind` operand and a value whose type node equals the operand's
  element type node (or, for a record element, conforms to it, by the
  `inner_type` constraint of `filament.op.collection.contains`), has a
  `result_type` of the operand's family, whose bound is the FR-145 derived
  bound, and lists the leaves of `inner:0` as `contains` does. None names a law, a mode
  or a member. A V2 reader refuses the first failing check in the order owned by
  `filament.native.diagnostics/v1`: `unknown-operation`,
  `operation-class-mismatch`, `operation-law-missing`,
  `operation-law-mismatch`, `operation-law-unselected`,
  `operation-mode-mismatch` and `operation-member-mismatch` (code
  `invalid_package`); then each argument application under the same order;
  then `operation-mode-type-mismatch` (`invalid_package`) and
  `operator-ineligible` (arity, operand family, constraint, member or result
  type outside the entry; code `ill_typed`); then the leaves.
- Application nodes — every `value` node with `semantic_form` `union_value` or
  `option_value`, and every other node whose body contains an application except
  a `relation`/`refinement` node, is identified by its structural `node_id`
  like every node. Its operation identity, laws, mode, member and leaves are
  part of its body and are compared structurally with the package value.
  `declaration` is the node's `declaration` member or `null`. For a `state`/`state_clause`,
  `operation.member.execution_point` and `operation.member.imported_operation`
  are part of this body when present, with imported membership's path
  segments fixed by FR-341. For a
  `state`/`operation_anchor`, the optional fourth `execution_point` binding is
  part of its body. The schema admits only FR-341/FR-342's closed four-variant
  `ExecutionPoint`; omitting a point is distinct from carrying any variant. The `union_value` selection
  applies even to a nullary construction or a payload consisting only of
  references: its body remains the aggregate
  [FR-440](FR-440-checked-package-union-and-case-nodes.md) specifies, with
  no construction application, operator or operation identity added. This
  exception does not select `record_value` or `tuple_value` nodes whose
  bodies contain no application. A present option value is a `value` node
  with `semantic_form: "option_value"`. Its `semantic_type` is the
  `composite_type`/`option` node; its body is exactly
  `aggregate{[binding "value" = reference(payload)]}`. The referenced payload
  is the checked value of the option's element type. The option type and
  payload reference both determine the node's path. Its `dependencies` contains the
  payload target, not the `semantic_type` edge. It has no operator identity:
  constructing `Some(e)` is a value construction, not an application.
  This `semantic_form` is distinct from FR-207's runtime-value-path step tag
  `option_value`; one identifies a checked package value node and the other
  records traversal through a present optional. Before declarations, the
  reader requires `semantic_type` to resolve to a `composite_type`/`option`
  node, refusing `invalid_semantic_graph` with no cause at
  `/semantic_graph/nodes/{n}/semantic_type`. The `value` reference must resolve
  to a checked value whose type is the option node's element type; otherwise
  the reader refuses `ill_typed`/`type-mismatch` at
  `/semantic_graph/nodes/{n}/body/members/0/value`. Its dependency list is
  exactly the one payload target; a mismatch refuses
  `invalid_semantic_graph` at `/semantic_graph/nodes/{n}/dependencies`. The
  schema admits this body only for `value`/`option_value`.
  `option-value-vectors.json` selects type and payload nodes from
  `positive-integer-literal-references.json`. A map literal is a `value` node
  with `semantic_form: "map_value"`. Its `semantic_type` is an admitted
  `composite_type`/`map` node. Its body is an ordered aggregate with one entry
  aggregate per source entry; each entry aggregate has exactly two terms, key
  then value. Each term is a
  `literal` or a `reference` to a checked value, and its literal `type` or
  referenced value `semantic_type` is the corresponding key or value type from
  the map type. Empty map literals have an empty body
  aggregate. The node path identifies the map type and then each referenced key and value
  target in entry order (inline literals add no path operand); `dependencies` is exactly the unique node-id-ascending
  set of referenced key and value targets, excluding `semantic_type`. The schema
  admits this body only for `value`/`map_value`. A map value is a composite
  container, not an operation application; body walks traverse each key then
  value reference in entry order and do not assign the container a term row.
  An `expression` whose body root is
  an application has the `semantic_form` fixed by its operator class; the
  node's `dependencies` are exactly the unique node-id-ascending `reference`
  term targets, member declarations and member `population` nodes of its body
  (a member `destination_type` is not one);
  a `dependency_reference` contributes none. A contradictory form or
  dependency list is `invalid_semantic_graph`; for a dependency list the locus
  is the node's `dependencies` member, `/semantic_graph/nodes/{n}/dependencies`.
A frame body refusal, meaning-join or canonical-order
  ([FR-340](FR-340-checked-package-frame-location.md)), is reported after
  every declaration refusal and before any state or operation refusal, at
  the first `state`/`frame` node, visiting them in ascending node-id order, that
  FR-340's own meaning-join/canonical-order precedence selects a defect for.
  A state refusal (the placement of `filament.op.state.clause`, then
  [FR-342](FR-342-checked-package-operation-anchor-body.md)'s
  `operation_anchor` joins, then
  [FR-341](FR-341-checked-package-state-clause-body.md)'s `state_clause`
  joins) is reported after every frame refusal and before any operation
  refusal, in the order FR-341's "Reader order" fixes.
  **Body steps.** After every state refusal and before any operation
  refusal, the reader runs the body steps in this one order, each over its
  own node forms and each reporting before the next starts: the state-graph
  step (FR-475), the temporal step (FR-370), the abstraction step (FR-451),
  the implementation-guarantee step (FR-490), the composition step (FR-491),
  the refinement step (FR-375), the terminal step (FR-476),
  the step-relation step (FR-477), the hyperproperty step (FR-402), the
  hybrid step (FR-481), the timed-model step (FR-230), the protocol step (FR-464)
  and the schedulability step (FR-482). Each body artifact's "Reader order" fixes the
  checks inside its step; its place among the steps is this list's.
- **One total order of the join stages** (FR-322-AC-275). Before
  every declaration, frame, state and operation refusal the reader runs these
  stages in this order, each over every node before the next starts, and reports
  the first refusal: (1) graph shape, the `dependencies` checks above, an
  independent dangling `reference` term and the cycle check of the
  recursion-group rule, last; (2) the owner join of the
  owner-bearing nodes; (3) the derived-shape semantic checks, which refuse a
  derived shape (reference, population, compound unit, carried quantity) whose body is not well
  formed, and a model declaration node whose body is not the empty aggregate,
  as `invalid_package`/`invalid-derived-shape` at the node's `node_id`
  (FR-322-AC-74, `RM-CU-ORDER`, `TW-27`); (4) the edge existence check of a
  `semantic_type` or `dependencies` entry that names no node, for a node of tag
  `scalar_type`, `composite_type`, `bounded_domain`, `value`, `expression`,
  `function` or `model` only, refused `invalid_semantic_graph` with no cause at the edge member, that is the `/semantic_graph/nodes/{n}/dependencies/{i}` entry or the `/semantic_graph/nodes/{n}/semantic_type` member that names no node (a listed population that names no node is therefore refused here, never `ill_typed`/`operator-ineligible`); the `dependencies` entries of a `scalar_type` node of form `dimension`, `unit` or `dimension_equivalence` are exempt from stage 4 (its `semantic_type` is not), because the reader refuses an absent operand of such a node at the operand of its body; (5) the model declaration occurrence check of `source_map` ("Model declaration occurrences"). A node of tag `state`, `temporal`, `protocol`,
  `relation`, `claim`, `correspondence`, `extension`, `hybrid` or `timed_model`
  is outside stage 4: this artifact defines no refusal for its `semantic_type`
  or `dependencies` edge. Where that form's own artifact defines one, that
  artifact gives the code, locus and place (a frame whose `semantic_type` names
  no node, and an entry, anchor, subject or clause target that names no node,
  is `missing_declaration`/`missing-name`: FR-340, FR-341, FR-342);
  where it defines none, the edge is left to that family's artifact and this
  artifact adds no semantics to it. No other order is a reading of this artifact. An owner
  defect therefore outranks every dangling `semantic_type` or `dependencies`
  edge. A `semantic_type` or `dependencies` target is not resolved in stage 1
  (that step compares the list and does not resolve its targets), so a package
  with both an owner defect and a dangling edge reports the owner join, and the
  dangling edge is reported by stage 4 only once every owner joins (`TW-28`).
  **Locus of an owner-join refusal.** `missing_declaration`/`missing-selection`
  is at the node's `/semantic_graph/nodes/{n}/node_id`, except a `ModelOwner`
  refusal of a `model`/`tuple_value_type` or `model`/`variant_type` node, which
  is at the node's `/semantic_graph/nodes/{n}/owner` (`TW-06` to `TW-09`). Each
  of those vectors replaces only the node's `owner/node` and keeps its
  `node_id`: a reader derives no `node_id` from an owner and does not compare
  a model node's `node_id.path` with its `owner.node`, so every
  `semantic_type`, `dependencies` and member edge to the node still resolves.
  The kept path still names the original declaration, which breaks the producer
  rule that a model node's path is a function of its owner; no reader check
  sees that, so the owner join is the one defect a reader checks. A
  `ModelRootOwner` refusal of a `model_root` is `missing_import`/`missing-selection`
  at `/semantic_graph/nodes/{n}/owner/identity` (`MR` vectors).
- owner join stage — after graph shape and before any declaration, frame,
  state or operation refusal. A **model declaration node** has the body
  `{term: "aggregate", members: []}` and is its own `semantic_type`, carries no
  `recursion_group`, and an undeclared ungrouped derived shape (`scalar_type`
  `boolean` and `integer`, `composite_type` `reference`, `option`, `set`, `bag`,
  `sequence` and `ordered_set`, `bounded_domain` `integer_range`,
  `collection_bounds` and `model_population`, or `scalar_type`
  `compound_unit` and `carried_quantity`) is its own `semantic_type` for a `scalar_type` or
  `composite_type`; a node that breaks its form's shape refuses
  `invalid_package`/`invalid-derived-shape` at the node's `node_id`. A model
  declaration node whose body is not the empty aggregate refuses it at
  `/semantic_graph/nodes/{n}/node_id` in stage 3 of the join-stage order, after
  every owner joins (`TW-27`). A
  `relation`/`refinement` node carries its authored `name` in its `body`, so
  the name is part of the node's path and two differently named refinements are
  two nodes (FR-375-AC-29), while the node still carries no `declaration`,
  `owner` or `nominal_structure`; when FR-375's `class_catalog` is present it is
  part of that exact `body` in the V2 wire schema. Its local class `node` and
  `binder_types` ids enter the node's exact `dependencies` list; external
  `PackageNodeRef`s do not. The dependency check precedes FR-375's class joins.
  A `protocol`/`protocol_clause` application node carries the identity input
  `owner_model` required by FR-464: its exact local model `NodeRef` is part of
  the node's path and enters the node's exact local `dependencies`. Other application nodes omit it. The reference names the object-type node of the model, owned by a
  selected declaration, over which that protocol clause is declared (the
  object type of its `over` input);
  consumers use this edge as the authoritative clause-to-model association.
  A protocol clause is written as a `protocol`/`protocol_clause` node only
  under a selected protocol profile (FR-464 "Operator catalog"); a unit that
  selects none still has its clause checked and writes no node for it.
  FR-464's protocol step checks its typed target (step 6, the clause's first
  check, after the refinement step; FR-464 "Owner-model edge phase"), and
  no general stage refuses the edge. The target node's own
  `ModelOwner` is still joined by this stage before any body step, so a target
  that is a model declaration owned by no selected declaration refuses
  `missing_declaration`/`missing-selection` at the target's `node_id`, never
  at the edge. Among `correspondence` nodes, only
  the abstraction form is excluded: a node of
  any other form (`source_locus`, `model_correspondence`, `binding_role`,
  `profile_correspondence`) whose body holds no application is a structural
  node. The stage joins the `owner` of every owner-bearing node, visiting them
  ascending by node-id, and refuses the first owner that fails:
  - A `SourceOwner` joins when its (`authority`, `identity`) equals a
    `lock.sources` entry's, else `missing_declaration`/`missing-selection`
    at that node's `node_id` (the owner-join locus paragraph of "One total order of the join stages" states the `/owner` exceptions). It is also coherent with the source map: every
    region of the node's `declaration` occurrence names a `source` whose
    (`authority`, `identity`) equals the owner's, else
    `invalid_package`/`invalid-value` at that occurrence's `source_map`
    entry, because a declared node's owner is the source unit that declares
    it.
  - A `ModelOwner` joins when its `identity` equals the `identity` of a
    `model_root` node's `ModelRootOwner` and the admitted document of that package ("Model-owned
    members" step 1) declares its `node` as the kind the node stands for: on
    a model declaration node, a declaration of the kind its
    `node_tag`/`semantic_form` names (step 2's table), and on a clause
    function, the kind its clause kind names. A clause function's **clause
    kind** is the text literal of the one `clause` binding of its body, the
    `DeclaredClauseKind` of FSL FR-094's clause functions: `invariant`,
    `precondition`, `body` or `reward`. A postcondition is not a clause function: it is
    FR-341's `state`/`state_clause` node, an application-keyed node that
    carries no `owner`. An `invariant` clause function is owned by an object
    type with no `interfaceFeatures` (`model`/`object_type`, never a systems
    interface), by a record value type (`model`/`record_value_type`) or by an
    event type (`model`/`event_type`);
    a `precondition`, `body` or `reward` clause function is owned by an operation
    member of an object type, the operation's context (on a source-declared
    type the function carries the unit's `SourceOwner` and the declaration
    path of "Source-declared object types" item 5 instead, `[<type>,
    <operation>, "reward", <reward name>]` for a reward). A `reward` clause
    function is the expression of an FR-640 `reward` node: its `parameters`
    are the operation's parameters in declared order, random parameters
    included, its result type is the reward's value type, and its body reads
    no state (no field, `pre`, `self` state read or `all_instances`). It is
    neither a guard nor a body: a consumer that reads an operation's
    preconditions reads only its `precondition` clause functions, the
    `operation_bodies` row of the operation is decided by its `body` clause
    function alone and demands no `function` row for a `reward` one, and a
    consumer finds a reward's function only through its `reward` node's
    `expression` (or by the clause kind `reward`). The kind is its own,
    rather than `precondition` or `body`, because each of those kinds already
    has consumers that read every function of the kind on an operation, and
    a reward is neither an enabling condition nor an effect; a clause function with
    no, a repeated, a non-text or another `clause` binding has no owner kind it can join. Any
    other owner refuses `missing_declaration`/`missing-selection`
    at that node's `node_id`, whether or not any member, frame, anchor or
    reference reaches the node. Each document lookup charges one validation
    visit.
  - A `ModelRootOwner` joins when its `identity` is that of a domain
    package the host supplies a document for (FR-154). It identifies the selected domain package as
    a whole, not one of that package's declarations. A model root uses
    `node_tag: "model"`, `semantic_form: "model_root"`, an empty aggregate
    body and its own node id as `semantic_type`; its closed owner is
    `{kind: "model_root", identity}`. Its `node_id` is
    `{package: identity, path: ["model", "model_root"], ordinal: 0}`, determined
    by the selected package identity and independent of the source alias. A `model_root` with a `ModelOwner` and a
    `ModelRootOwner` on another form fail the schema (owner-presence table
    below) and a reader refuses them `malformed_wire` at the node's `owner`
    (FR-322-AC-51); a root whose owner does not join a selected model package
    refuses `missing_import`/`missing-selection` at the node's `owner/identity`.
    The root has exactly one `generated` occurrence at ordinal zero, whose
    source-map region is the existing source occurrence that selected this
    model package; the root has no declaration occurrence of its own. Every
    model declaration node of that identity carries the same regions
    ("Model declaration occurrences" under `source_map`).
    The root is derived by the checked-package producer from the existing
    model selection; it does not require a new FCD declaration.
    **Completeness and stage.** The V2 schema checks only the closed root
    shape; it cannot join one node to a supplied document, so the join is a
    reader rule. A reader refuses a root whose owner identity names no supplied
    document `missing_import`/`missing-selection` at
    `/semantic_graph/nodes/{i}/owner/identity`. A second root for one identity has the same id; it
    refuses `invalid_semantic_graph` at the second node's
    `/semantic_graph/nodes/{i}/owner`, because the owner is the invalid member. **Order.** The owner join runs in the
    owner-join step above (ascending node-id); the declaration-name checks run
    after it. A package that breaks both reports the owner join. The vectors `MR-04` and
    `MR-09` of `model-root-vectors.json` each carry exactly one defect.
    The root is the producer's complete and final output for the row: a
    producer derives the node from the row alone, and a producer that
    reproduces a published selected-model package
    appends the root after every other node in graph order (graph order is part
    of the package value) and its `source_map` entry after every other entry. The
    published fixtures carry exactly that node and entry.
    **Selection-to-source relation.** The wire carries no separate field
    relating a selection to its source text. The only relation is the root's
    own `generated` ordinal-zero `source_map` entry: the row
    `identity` determines the root id, and that entry holds the
    region or regions the producer asserts for the selecting occurrence, each
    naming a `lock.sources` entry. The relation is producer-asserted: no
    reader checks that a region is the true selecting occurrence, and
    "exactly one region" is not a wire rule (a reader admits two). The
    one-byte regions in the published fixtures are placeholders copied from
    the first source-map entry, not selecting ranges. FR-065-AC-2 source
    correspondence therefore cannot be decided from the wire and stays
    unclaimed in IR-1043; STD-505 closes with this statement, not with a
    decidable relation.
  A structural node carries `semantic_type` `null` exactly when the node is its own type, and `owner`
  exactly when it is owner-bearing. The members of a recursion group are the
  nodes carrying its `recursion_group` label, a non-empty string the producer
  chooses and all members share. Membership is that label alone: the wire has
  no member for a node's position in its group, and a reader derives none. A
  node whose form is not one of the shapes above refuses
  `invalid_package`/`invalid-value` at the node's `node_id`.
- `dependencies` — the nodes a node's definition is built from: a list of
  node ids of the node's own graph, unique and ascending by node-id. A
  `component_composition` node also lists its component targets, which can
  be nodes of a component package's graph ("Component clause targets"). A reader follows it beside `semantic_type` and the body's
  references when it builds a node's closure and checks graph cycles. A node
  that is its own `semantic_type` (a self-typed node, `semantic_type` `null`) adds no edge by that type and is not a cycle; only a path through two or more distinct
  nodes, or through a reference, is a cycle under the cycle rule above. A
  producer SHALL write, and a reader SHALL require, exactly the nodes these
  rules name for every node:
  1. each `reference` term target in the node's `body`, at any depth: an
     aggregate member, a binding's value, an application argument or a body
     root. A reference to a member of the node's own recursion group is a
     `reference` naming that member's `node_id` on the wire, so it counts by
     that `node_id`; `{term: "group_reference", ordinal}` is its spelling
     in the written form of a
     group member's reference only;
  2. for each application in the body, the declaration its
     `operation.member` names and that member's `population` node, as the
     application-node rule above states;
  3. for a `bounded_domain` node, its `semantic_type`, the type it bounds;
  4. for a nominal node (an enum, dimension, dimension equivalence or unit),
     the nodes its body names (FR-142 for dimensions and units), and for a `state`/`frame` node the entries of its body
     ([FR-340](FR-340-checked-package-frame-location.md)).

  The rules give the whole list. A literal's `type`, an application's
  `result_type` and the `semantic_type` of every node other than a
  `bounded_domain` are type annotations: a reader reads them through those
  members, and one is in the list only when a rule names the same node. A
  law's `definition` is a `DefinitionRef`, not a node. A
  `dependency_reference` names a node of another package and adds no entry,
  in an application's join as anywhere else. A node form whose body artifact
  states its own list keeps that list, which these rules restate for its
  `reference` terms: [FR-341](FR-341-checked-package-state-clause-body.md),
  [FR-342](FR-342-checked-package-operation-anchor-body.md),
  [FR-370](FR-370-checked-package-temporal-clause-body.md),
  [FR-375](../../functional/analysis/FR-375-declare-model-refinement.md),
  [FR-402](FR-402-hyperproperty-obligation-identity.md),
  [FR-440](FR-440-checked-package-union-and-case-nodes.md),
  [FR-451](FR-451-checked-package-abstraction-relation-body.md),
  [FR-464](FR-464-checked-package-protocol-node-bodies.md) to
  [FR-466](FR-466-checked-package-protocol-control-bodies.md),
  [FR-469](FR-469-checked-package-extension-nodes.md),
  [FR-475](FR-475-checked-package-state-graph-claim-body.md),
  [FR-476](FR-476-checked-package-model-terminal-declaration-body.md),
  [FR-477](FR-477-checked-package-step-relation-claim-body.md),
  [FR-481](FR-481-checked-package-hybrid-model-nodes.md) and
  [FR-482](FR-482-checked-package-schedulability-claim-body.md). For example:

  | Node | `dependencies` |
  | --- | --- |
  | builtin `scalar_type`, `model` or `relation` declaration node, enum declaration | `[]` |
  | `value`/`literal`, `value`/`parameter` | `[]`; the body holds literals only |
  | `value`/`option_value` | the one payload target referenced by its `value` binding; its `semantic_type` is not a dependency |
  | `bounded_domain` (`integer_range`, `collection_bounds`, `model_population` and every other form) | its `semantic_type` only; a bound's literal `type` is not listed |
  | `composite_type` `option`, a collection kind, `reference`; declared `record` or `tuple` | each node the body references |
  | `expression`/`reference`, `correspondence`/`source_locus`, `protocol`/`protocol_reference` | the body's target |
  | `scalar_type`/`compound_unit` | each unit its terms reference |
  | `scalar_type`/`carried_quantity` | the unit and the carrier its `unit` and `carrier` bindings reference, in ascending node-id order; the text type of the `rounding` literal is not listed |
  | `relation`/`refinement` | the unique node-id-ascending local body keys and term references of FR-375, including local `abstract` and `protocol` keys even with no rows; no external `{package, node}` reference, profile `DefinitionRef` or standalone `semantic_type` edge |
| `extension`/`extension_form` | the unique node-id-ascending targets of its clause bindings |
  | `function`, a clause function included | each node its body references: its parameter nodes, its body's root node and its measure's node |
  | an `expression` holding an application | rules 1 and 2 over the application |

  A list that differs from the one these rules rebuild from the node as
  written refuses `invalid_semantic_graph` at the node's `/dependencies`, a
  graph-shape refusal (FR-322-AC-96).
- `dependency_reference` — a reference to a declaration exported by a
  directly selected `dependency_selections` package:
  `PackageNodeRef{package, node}`, where
  `package` is that dependency's `name`
  and `node` is the `node_id` of the declaration inside that dependency's own
  package; it is resolved only by lookup in the dependency's admitted package
  and never minted from the importing package's namespace. A reader resolves a `dependency_reference` only
  against the named dependency's admitted package. A `dependency_reference`
  naming a `package` absent from the importing package's direct
  `dependency_selections` refuses `missing_declaration`/`missing-selection`,
  even if that package occurs in the derived closure through another selection.
  On the wire it is the term
  `{term: "dependency_reference", package, node}`, where `package` is a dependency identity string and `node` has the `DeclaredNodeId` shape, a `node_id` whose `path` holds only strings ("Operand index segments"). It stands only as the
  callee, argument 0, of a `filament.op.function.call` application, and names
  a declaration node of the dependency, never a node of the importing
  graph. A node's `dependencies` list names nodes of its own graph and, for a
  `component_composition` node, its component targets only, so a
  `dependency_reference` target is never listed there; it joins through
  `dependency_selections` instead. A `node` that is not a node carrying a
  `declaration` in the named dependency's admitted package refuses
  `missing_declaration`/`missing-name`. A `dependency_reference` names a
  `function` declaration whose parameter and result types are
  package-independent. The *signature type nodes* of a function are the
  `semantic_type` of each `value`/`parameter` node its `parameters` binding
  references (the one source of its declared parameter types) and the
  function's own `semantic_type` (its result type); the function's body
  references and its own `dependencies` list are not signature nodes. No node
  in the transitive closure of the signature type nodes' `dependencies` carries a
  `declaration` or a `ModelOwner`. Such types (builtin, bounded-domain and anonymous
  structural types over them) carry no declaration, so each belongs to the package
  that contains it and an imported node keeps its own package name. The
  application's `return:0` result is that function's result type; the
  referencing node's `result_type` names that type's node by that node's
  `node_id`, whose `package` is the dependency's name. A `dependency_reference` that
  names any other declaration, names a function one of whose reachable
  signature type nodes carries a `declaration` or a `ModelOwner` (a
  `Set<R>`, a tuple holding `R`, a quantity over a declared unit, or
  `Reference<M::T>` for a model type `M::T`), or
  stands anywhere other than a `filament.op.function.call` callee refuses
  `ill_typed`/`operator-ineligible`. A reader checks each
  `dependency_reference` in step 7 of the first-refusal order, at its place
  in its node's pre-order term walk wherever it stands (an application
  argument, a binding value, an aggregate member or the body root):
  `missing-selection`, then `missing-name`, then `operator-ineligible`. Each
  refusal's locus is an RFC 6901 pointer into the importing package document:
  `missing-selection` at the term's `package` member, `missing-name` at the
  term's `node` member, and `operator-ineligible` at the term itself, each under the pointer of the term
  in its node's `body`.
- `model_member` — a `field` or `operation` member whose declaring node is a
  model declaration node: a `model` or `relation` node that carries no
  `declaration` and carries its `ModelOwner` (FSL FR-094) as `owner`. Its
  body is `aggregate{[]}` and names
  no member, so the reader derives the member from the domain package the
  lock selects for its owner, in the four steps of
  "Model-owned members" below. Having no node, a field or operation is
  named in a domain key under its declaring type's model declaration node
  (FR-331 "Model member domain keys").
- `model_root` — one self-typed `model` node the producer derives for each
  selected domain-package identity. It has no `declaration`, an
  empty aggregate body and a `ModelRootOwner`; unlike a declaration node, it
  names the selected package as a whole. It is independent of source aliases,
  object-type count and state-machine count.
- `declaration` — `{qualified_name}`, the name a named, source-declared node
  introduces, with the identifier-path grammar. It is carried exactly by
  a `scalar_type`, `composite_type`, `bounded_domain`, `function`, `model`,
  `protocol`, `claim`, `extension` or `hybrid` node, a
  `correspondence`/`component_composition` node, or a `value` node other than an `enum_value`, that
  has a `declaration` source occurrence. A builtin or anonymous type reached
  only through `type` occurrences, an expression, a let value and every other
  node must not carry it, and a producer never invents a name.
  `qualified_name` is the package-local declaration path: its segments name the
  declaring scopes from the package root to the declaration. A consumer
  resolves a qualified reference `a::Name` by first resolving `a` to exactly one
  locked package (itself or a `dependency_selections` entry) and then matching
  `Name`, byte for byte, against the `qualified_name` path of that package's
  declarations; no case folding, normalization, suffix match or search across
  packages applies. A dimension or unit that an admitted domain package
  declares ("Model-owned members" step 4) is a node with no `declaration`, so
  no `qualified_name` names it: a source reaches a package unit only as
  `M::name` in a unit position, where `M` is the model alias of a
  selected domain package and `name` matches, byte for byte, the `name` of a
  unit in that package's document, and it reaches a package dimension
  the same way, as `M::name` in a dimension position (FR-142 "Namespaces"). On a source `enum`, `unit` or `dimension` node, `node_id.path` equals
  `qualified_name` (a structural label comparison; nothing is recomputed or
  hashed), else the reader refuses as `invalid_package` with
  cause `declaration-nominal-mismatch`. The one exception is a nominal node
  whose `owner` is a `ModelOwner` (a dimension or unit an admitted domain
  package declares, "Model-owned members" step 4): it carries no
  `declaration`, its owner is that `ModelOwner`, and its `node_id.path` is
  `[node_tag, semantic_form, <FCD identity>]` like every other node without a
  `declaration` (`["scalar_type", "unit", "ix://acme/rpc/unit/ms"]`), so a unit, a dimension and a
  record of one domain package that share a name have distinct `node_id`s; two nodes carrying the same name in one namespace refuse
  as `ambiguous_declaration` with cause `ambiguous-name`, both before any
  operation refusal. The namespaces are three: dimensions
  (`scalar_type`/`dimension`), units (`scalar_type`/`unit`) and types (every
  other declared node), so a unit, a dimension and a record may carry one name
  (FR-322-AC-81); a model-owned member's `ambiguous-name` is the operation
  refusal of step 3 of "Model-owned members". Library exports resolve only through this member; a
  consumer never recovers a name from source occurrences, display text or a
  node's position.
- `owner` — the owner of a node, carried on the node
  so that a consumer reads it from the package alone. An **owner-bearing node** is a
  structural node (a body whose root is
  not an `application`) that either carries a `declaration` or is a
  **model-owned node** (FSL FR-094) carrying none: a model declaration node
  (`model`/`model_root`, `model`/`object_type`, `model`/`record_value_type`,
  `model`/`tuple_value_type`, `model`/`event_type`,
  `model`/`variant_type`, `model`/`state_machine`, `model`/`process`,
  `model`/`persistence_interface`, `model`/`systems_interface`,
  `relation`/`relationship` or `relation`/`population`), a `scalar_type`/`dimension`
  or `scalar_type`/`unit` node an admitted domain package declares, or a clause function
  (`function`). A node with a `declaration` carries a `SourceOwner`; a node without one
  carries the `ModelOwner` that admitted it (or the `ModelRootOwner` of a `model`/`model_root`). A declared
  owner-bearing node, a source `enum`, `unit` or `dimension` included, carries
  the `SourceOwner` of the source unit that
  declares it, `{kind: "source", authority, identity}`, as does, as the one exception, a
  `scalar_type`/`dimension_equivalence` node, which has no `declaration`; a model-owned node
  carries its `ModelOwner`, `{kind: "model", identity, node}`, with no
  `version` member, or the `ModelRootOwner`
  `{kind: "model_root", identity}` for a `model`/`model_root`.
  The latter's identity is that of a supplied domain package. Every other
  node carries no `owner`: a builtin or anonymous type, an undeclared value,
  parameter or expression, any other undeclared node and an
  application node, a `state`/`state_clause` node included. A
  `DefinitionOwner` is never a node `owner`. A reader reads a
  node's owner only from this member: never from the source map, a source
  occurrence, the lock or the node's position. The V2 schema states the
  rule ("Owner member schema" below), and a node that breaks it refuses
  `malformed_wire` at the node.
- Nominal nodes — each enum declaration/member, dimension,
  dimension-equivalence or declared-unit node is identified by its declaration
  path like any declared node (a dimension equivalence by its structural id,
  which names its two dimension nodes). A source `enum`, `unit` and `dimension`
  node carries its name in `declaration`, its `SourceOwner` and a closed body
  holding its source values (nothing in it is hashed or recomputed):
  an `enum` `{term: "enum", ordered, members}` with `ordered` a boolean and `members` a non-empty
  list of unique identifiers, the enum's cases in declared order; a `dimension`
  `{term: "dimension", base, terms}` with `base` the explicit source
  declaration flag and `terms` a list of `{dimension_node_id, exponent}`
  (`dimension_node_id` a node id, `exponent` an integer string). `base` is copied
  from the source declaration and is not inferred from `terms`: a base dimension
  has `base: true` and no terms; a derived dimension has `base: false` and may
  have no terms when its normalized dimension is dimensionless;
  and a `unit` `{term: "unit", dimension_node_id, target_unit_node_id, scale, offset}`
  with `dimension_node_id` a node id, `target_unit_node_id` a node id or `null` for a canonical
  root, and `scale` and `offset` exact rationals `{numerator, denominator}`
  (`numerator` an integer string, `denominator` a positive integer string). An enum is
  `ordered_enum` when its `ordered` is true. A
  model-owned nominal node reads its values from the selected document, and its body is
  `{term: aggregate, members: []}`. A dimension
  equivalence carries its pair and scale in its body and its `SourceOwner`.
  Owner subjects must join an exact lock
  selection. A reader joins enum member declaration/case to `semantic_type`,
  dependency and literal body; dimension terms to self-type/dependencies; a
  dimension equivalence's two dimension ids to self-type/dependencies; and unit
  dimension/target to `semantic_type`/dependencies.
    An `enum_value` node whose `semantic_type` is a
  `model`/`variant_type` node joins the same way, and its `case` SHALL be a case
  of the variant type that the `ModelOwner` selection of its `semantic_type` node declares (the cases of
  `filament.meaning.model.variant-type/v1` in the admitted document, FR-208), else
  the reader refuses `invalid_semantic_graph` at the `enum_value` node, as it
  does for a scalar enum whose case is not among its declaration's members.
  An `enum_value` node whose `semantic_type` is a `model`/`variant_type` node
  of family `union` (one of whose cases carries a `payloadType`) refuses
  `invalid_semantic_graph` at the node, whichever case it names: a member of
  a union is constructed by a `union_value` node, a nullary one included
  ("Tuple value types and payload-bearing variant types").
  The `case` of such a node and of its member id is the declared case
  name, any non-empty string, matched byte for byte as UTF-8; the identifier
  requirement of the member id holds for a `scalar_type`/`enum` member
  only (FR-141).
- `source_map` — the total semantic-occurrence to original source-region
  mapping. An occurrence key is (`node_id`, `role`, `ordinal`), where role is
  `declaration`, `type`, `expression`, `anchor`, `claim` or `generated`; a
  source region is a half-open UTF-8 byte interval `[start,end)` under one exact
  source-document identity. The role `generated` is the role
  of every occurrence of a *compiler-derived node*, a node the compiler adds
  that no source text declares and that derives from exactly one declaration
  node, its *owner*, of the per-obligation occurrences a refinement owner
  carries on its own node ("Refinement step occurrences" below), and of the
  per-member occurrences a composition declaration carries on its own node
  ([FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md),
  "Composition member occurrences"). For a compiler-derived node, its ordinal is the node's position among the derived
  nodes of that owner, in the owner's total order (for a refinement owner
  deriving one node per step row, FR-375's `steps` declaration order), and its source
  region, when it has one, is the region of the source row it derives from. An occurrence may name
  multiple ordered regions; regions for that one occurrence/document cannot
  overlap, while regions belonging to different occurrences may nest or
  overlap. A path, display name or search result is not a source identity.

  **Model declaration occurrences.** A model declaration node (a `model` or
  `relation` node that carries a `ModelOwner`, every form listed under `owner`
  above other than `model_root`) is a compiler-derived node. No source text
  declares it: it derives from exactly one declaration, the domain-document
  declaration its `ModelOwner` names, and its `node_id` is a function of that
  owner alone, so its identity covers everything the node reads and no source
  construct contributes to it. No source role (`declaration`, `type`,
  `expression`) therefore applies. The node carries exactly one occurrence,
  role `generated` at ordinal 0 (one domain declaration derives one node), in
  its `occurrences` and in `source_map`. This holds whatever reaches the node:
  a `field`, `operation` or `relationship_end` member, a `Reference<T>`, a frame
  or effect subject, a selected relationship, or a `clock_place`
  `resolved_path` row that names a model tuple value type or variant type by
  its text identity alone.
  The declaration lives in a domain document the host supplies (FR-154), which
  is not a `lock.sources` entry, so the node has no source region of its own.
  The one source text that brings it into the package is the occurrence that
  selected its domain package. Its `source_map` entry therefore carries
  exactly the `regions` of the `generated` ordinal-zero entry of the
  `model_root` whose owner `identity` is the node's owner `identity` ("Model
  root"): the same regions, in the same order.
  - A producer SHALL emit every model declaration node with that one entry. A
    producer that has no selecting region for a model declaration node's
    identity SHALL refuse emission with a typed refusal that names the node and
    SHALL write no bytes; it SHALL NOT substitute a synthesized, placeholder or
    expression-root region.
  - The reader SHALL examine the entries of model declaration nodes in
    `source_map` order and refuse the first that fails as
    `invalid_package`/`invalid-value` at that entry (`/source_map/{i}`): a role
    other than `generated`, an ordinal other than 0, a second entry for one
    node, and `regions` that are not exactly the regions of its identity's
    `model_root` entry (a package with no such root entry included).
  - The reader SHALL refuse a model declaration node that has no `source_map`
    entry as `invalid_package`/`invalid-value` at `/source_map`, only when
    every entry passes.
  - The reader SHALL run this check as stage 5 of "One total order of the
    join stages", after the edge existence check of stage 4 and before every
    declaration, frame, state and operation refusal.

  **Refinement step occurrences.** A refinement owner node
  (`node_tag: "relation"`, `semantic_form: "refinement"`,
  [FR-375](../../functional/analysis/FR-375-declare-model-refinement.md)) that
  is *proof-eligible* carries occurrences of role `generated` on its own
  `node_id`, one for each obligation of its per-step simulation proof
  ([FR-468](../../functional/analysis/FR-468-certify-per-step-refinement-obligations.md)).
  A refinement is proof-eligible exactly when FR-468's proof applies to it: it
  has no hidden field, no history field (its `histories` is empty) and no `any`
  step target. A hidden field (FR-375 "Object rows", FR-378) is an abstract
  field with no row: for an entry of the body's `objects`, the abstract fields
  are the fields of its abstract object type in the abstract model node that
  the body's `abstract` key selects in its dependency package, and the field is
  hidden when the entry has no field row of that name. A refinement with an
  abstract field that is hidden in any `objects` entry is not proof-eligible. The initial obligation is at ordinal 0, and the
  obligation of the step row at zero-based position `i` of the node's `steps`
  order (declaration order, FR-375) is at ordinal `i + 1`. The ordinal is the obligation's
  position in the certificate's order, the base part and then the step parts.
  The `steps` order is the order the rows were written, so reordering the rows
  in source reorders the ordinals. The `regions` of a step
  occurrence are exactly the one region of the source row of its step row, and
  the `regions` of the initial occurrence are exactly the one region of the
  node's `declaration` occurrence. This ordinal is the position of an
  obligation of the owner itself, and differs from the ordinal of a node
  derived from a step row (FR-322-AC-87), which counts the owner's derived
  nodes alone.
  - The reader SHALL admit on a proof-eligible refinement owner only a
    `declaration` occurrence at ordinal 0 and `generated` occurrences at
    ordinals 0 to `n` for `n` step rows.
  - The reader SHALL require the `declaration` occurrence at ordinal 0 on every
    refinement owner.
  - The reader SHALL require one `generated` occurrence for each ordinal 0 to
    `n` on a proof-eligible refinement owner only.
  - The reader SHALL admit on a refinement that is not proof-eligible only the
    `declaration` occurrence at ordinal 0, and no `generated` occurrence.
  - The reader SHALL refuse as `invalid_package`/`invalid-value` at the
    offending `source_map` entry: a second entry with one (`node_id`, role,
    ordinal) key, reported at the second; a role and ordinal pair outside the
    admitted pairs (a `generated` ordinal above `n` included); and a `regions`
    that is not the one region its ordinal requires.
  - The reader SHALL examine the owner's entries in `source_map` order and
    refuse the first that fails, and SHALL refuse a missing required occurrence
    at `/source_map` only when every entry passes.
  - The reader SHALL run this check after the owner join and the owner and
    source-map agreement of the owner join stage (FR-322-AC-52), over the
    refinement owner nodes, visiting them in ascending node-id
    order, and report the first failing owner.
- `refinement_step_rows` — an identity-excluded source-provenance sidecar for
  refinement step rows. It is absent exactly when no `relation`/`refinement`
  node has a `steps` entry; otherwise it is a nonempty array of closed
  `{node_id, ordinal, region}` entries. `node_id` is the refinement owner's
  retained `NodeRef`; zero-based `ordinal` is the position of one entry in
  that owner's `body.steps` array, which is in declaration order; `region` is exactly one
  `SourceRegion` for the original checked source row that produced the step.
  FSL SHALL derive this region from the checked source row before writing the
  package, including for a refinement that is not proof-eligible. The sidecar
  has no entry-order rule.
  The sidecar's regions are provenance only; changing a row region alone leaves
  every `node_id` unchanged.

  After the owner join and before refinement step occurrences, the reader
  SHALL visit `refinement_step_rows` in wire order and refuse
  `invalid_package`/`invalid-value` at `/refinement_step_rows/{i}` for an entry
  whose `node_id` is not one retained `relation`/`refinement` node, whose
  ordinal is outside that owner's `steps` array, or whose owner and ordinal
  pair repeats. It then SHALL require
  exactly one entry for every step position of every refinement owner; an
  absent sidecar, a present sidecar with no refinement step, or a missing
  position refuses `invalid_package`/`invalid-value` at
  `/refinement_step_rows`. For each proof-eligible owner, the reader SHALL
  compare the single region of its `generated` `source_map` occurrence at
  ordinal `i + 1` to the region at sidecar ordinal `i`; a mismatch refuses
  `invalid_package`/`invalid-value` at that `source_map` entry. These checks
  compare two wire carriers; the reader does not parse raw FSL source to
  verify that a producer supplied the true original row region.
- `checked_term_data` — a closed producer-captured carrier for facts
  that a later typed read must return without repeating the producer's check.
  When present it has the required arrays `equality_decisions`,
  `protocol_locations`, `dispatch_tables`, `probabilistic_claims`,
  `body_locations`, `clause_population_bounds` and `clause_population_domains`.
  It also admits `selected_function_names` as specified below and
  `use_locations` as specified in "Consuming-use locations". Empty arrays
  are subject to each family's coverage rule. No other member is admitted.
  Absence is allowed only where no family requires coverage. The carrier adds
  no semantic graph node and does not change any node id, so it
  never changes the package identity `name` or a structural `NodeRef`; it is
  part of the package bytes, so a package with rows and one without them are
  different bytes. `equality_decisions`, `protocol_locations`
  and `dispatch_tables` are rooted
  at a local application `node_id` and one exact occurrence key (`role`,
  `ordinal`) belonging to that application. The package name binds that key to
  this checked package; a node from another package cannot satisfy it. Each row
  family adds its own discriminator to that root identity.
  `equality_decisions` is keyed by the local equality application `node_id`,
  one of that node's exact `occurrences` keys (`role`, `ordinal`), and an empty
  `term_path`. The root is the equality or inequality expression application
  at that occurrence. `term_path` remains a required wire member as an empty
  array root marker; a non-empty path is refused as `invalid_package`/
  `invalid-value` at its first segment. The reader does not traverse a
  `CheckedTerm` tree, follow a reference to another graph node, or infer an
  equality identity from a path or name. Every composite application is its
  own graph node, so an equality beneath an `and`, `or`, aggregate or binding
  form has a separate application `NodeRef`; the parent body references that
  child node, and the equality row joins directly to the child node with an
  empty `term_path`. Each row's `operator`, ordered operands and source types
  SHALL match that root equality or inequality application (`equal` or
  `not_equal`). Thus multiple equalities beneath one parent have separate rows
  keyed by their respective application nodes, each with an empty path.
  Each row retains the
  `equal` or `not_equal` operator, the two original operand positions in order,
  each operand's source type and producer-selected conversion target (or
  `null`), the selected `text`, `enum`, `quantity`, `float` or `plan` schedule,
  the resolved top-level quantity unit facts, and the filtered enum member facts.
  The two operand positions are exactly 0 and 1; the reader joins them to the
  application arguments and checks their source types and the operation
  identity, but does not choose or repeat the conversion or schedule. A unit
  fact records the quantity type, resolved unit, normalized base-dimension
  terms, and exact unit-table form: a declared unit's dimension node, root,
  and ordered conversion edges, or a compound unit's canonical root-unit
  terms with exponents. An enum fact records the enum declaration, exact
  member identity, case, producer-selected ordinal and ordered-enum flag.
  Only units named by a top-level quantity operand and only
  members of the compared enum are retained; irrelevant unit or enum tables
  are empty. An enum schedule carries its complete filtered member index; a
  non-enum schedule carries no enum members. A non-quantity schedule carries
  no unit rows.
  The `float` schedule is selected exactly for a top-level operand pair of one
  float type (`Float32` against `Float32`, or `Float64` against `Float64`). It
  carries no conversion target on either operand, no unit rows and no enum
  members, and it means FR-149 "Selected schedules": `numericEqual` over the
  two operands, with `not_equal` its negation. A float leaf inside a composite stays one planned
  pair of the `plan` schedule. A top-level pair of one float type under `plan`,
  and `float` over any other pair (a composite holding a float leaf, a pair of
  two different float types, or a non-float pair), refuses
  `invalid_package`/`invalid-value` at `schedule`.

  `probabilistic_claims` maps each probabilistic claim declaration to one exact
  `claim` occurrence. A row is exactly `{declaration, occurrence}`: `declaration`
  is the declaration's structural `NodeRef`, and `occurrence` is one of that
  node's occurrences with role `claim`. The declaration resolves to a local
  `claim` node whose `semantic_form` is `probabilistic_claim`. That node's
  body and path are FR-640's "Probabilistic claim node": the body references
  the subject root and every workload, reward, random-parameter and delay
  node the claim reads, and binds the claim's form, event or measure,
  thresholds, `over` parameter, activation and confidence parameters, and the
  path holds the same nodes as operand segments and the same members as their
  spellings, so the claim's structural identity covers what it reads and what
  it states (FR-407 "Obligation identity"). The row
  repeats none of it, and no `checked_term_data` record carries it. The identity key
  is the pair `(declaration, occurrence)`; rows are in ascending structural
  `NodeRef` order, then occurrence order, with no duplicate key. Every such
  probabilistic claim declaration has exactly one row, and no row names another
  claim form. A missing, foreign, absent, wrong-kind or non-probabilistic
  declaration, or an occurrence not declared by that node, refuses
  `invalid_package`/`invalid-value` at the first mismatching member. A missing
  `occurrence` is `malformed_wire` at that member; a duplicate key refuses
  `invalid_package`/`conflicting-definition` at the later row. The reader does
  not infer identity from claim text, a display name, source span or declaration
  order. In particular, equal names and spans on distinct claim nodes remain
  distinct identities. The row is claim identity only; it does not repeat or
  infer the claim's formula.

  `protocol_locations` maps a local application occurrence to the semantic
  location of each selected protocol term represented there. Its key is the
  application `node_id`, an exact application occurrence key, and a
  producer-assigned zero-based `term_ordinal`, unique within that application
  occurrence. Within each captured application/occurrence group the ordinals
  are consecutive from zero: a row with ordinal `k` witnesses that every
  ordinal below `k` requires its own row. A missing predecessor refuses
  `invalid_package`/`invalid-value` at `/checked_term_data/protocol_locations`.
  Existing row shape, join, duplicate-key and canonical-order refusals SHALL
  precede this array-level missing-predecessor check.
  A lone ordinal-zero row is a complete one-term capture; it does not witness
  an unrecorded successor. This final coordinate distinguishes multiple semantic terms
  represented by one graph application node; unlike equality's always-empty
  `term_path` root marker, it is a producer-assigned row ordinal, not an
  argument path, source-map ordinal
  or source position. `location` preserves the producer's semantic origin and
  child-index path. Its closed origin is either a named type declaration or a
  protocol attempt. A `protocol_attempt` origin identifies one attempt's own
  root by the protocol and attempt positions in the compilation; it is the root
  of the nodes anchored to that attempt and is not the origin of a protocol slot
  expression. Every protocol slot expression, and every other site of a protocol
  declaration, is located at the root of a `type_declaration` origin whose
  `name` is that site's own spaced name (FR-322-AC-313..318), so that no two sites of
  a protocol share an origin and no site name equals a declared type name.
  The site-name forms are the registry below, where `P` is the protocol name:
  `protocol P`; `protocol P finish F`; `protocol P finish F body`;
  `protocol P compensate N`; `protocol P compensate N S I`, `S` one of
  `registration-capture`, `trigger-guard`, `activation-capture`, `retry` or
  `recovery` and `I` its zero-based index; `protocol P role R`;
  `protocol P role R until`; `protocol P channel C`; `protocol P channel C key`;
  `protocol P terminal`; `protocol P terminal body`;
  `protocol P activation guard`; `protocol P capture X`;
  `protocol P capture X initializer`; `protocol P run <path>`, `<path>` the
  control names from the `run` root joined by one space;
  `protocol P run <path> body`; `protocol P run <path> related <k> from` and
  `protocol P run <path> related <k> to`, `k` the zero-based position of the
  record in the node body's emitted `related` array (sorted and collapsed, so
  not a source position); `protocol P run <path> case
  <label> guard`, `<label>` the case's label; `protocol P run <path> decision
  <start>..<end>`, the offsets being the source span of the `visible` entry;
  and `protocol <n> attempt <m> operation`, the
  attempt's qualified operation reference, `n` and `m` being the protocol and
  attempt positions. These values are captured from the checked semantic term and
  are never derived from `source_map` regions, display names, or a package
  selected outside this checked package.
  A case guard and a `related` end are named by their place in the control
  node's own body, never by a source span, so that two case guards, or two
  `related` ends, whose expressions are one graph node keep distinct names
  and each pairs with its own case or end (FR-322-AC-388). The reader treats
  every site name as an opaque `type_declaration` origin name and admits no
  name form by parsing it.
  When a supplied `location.origin.kind` names neither closed origin variant,
  the reader SHALL refuse `malformed_wire` at that `kind` member, not at the
  containing origin object.

  `protocol_locations` is application-only: a valid row names an
  `expression`/`application` node exactly as FR-322-AC-291 states. A leaf node
  is every `value` node (any `semantic_form` the schema's `ValueNode` admits:
  `literal`, `enum_value`, `collection_value`, `record_value`, `tuple_value`,
  `union_value`, `option_value`, `parameter`, the Local) and every
  `expression`/`reference` node. A leaf SHALL take its semantic location from
  its own admitted node, never from a `protocol_locations` row, and SHALL NOT
  inherit the location of an enclosing application's row. A row whose
  `application` names an admitted leaf node refuses `invalid_package`/`invalid-value`
  at that row's `application` member (FR-322-AC-310, AC-311, AC-312). This is
  the only refusal code this rule assigns. A row naming any other
  non-application `expression` form (for example `let` or `conditional`), or an
  absent or foreign node, stays under FR-322-AC-291's refusal at the first
  mismatching row, and this rule assigns it no new code and does not widen
  `application`.

  `body_locations` maps an admitted term occurrence to the semantic location
  of each eligible visit in a function body that the package carries. An
  evaluator that reads a package records a value loss, and locates a stop, at
  the position in the body where the operation ran, and the location it
  reports is the one the producer's checker assigned that position. The
  checker locates a node that lowering introduces (an IEEE ordering's
  `#ieee_operand` `let` and its composition parts, an implicit coercion) at
  the source position it stands for, not at its position in the lowered tree,
  so a location cannot be recomputed from the child-index path of the emitted
  body: in `sqrt(p) <= sqrt(q)` the checker locates the second `sqrt` at path
  `[1]`, while the lowered body holds it at `[1, 0]` inside the inner `let`.
  The producer therefore captures each location, as it captures a protocol
  slot's. A row has exactly the `protocol_locations` row members
  (`application`, `occurrence`, `term_ordinal`, `location`), with the same
  key, and the application and leaf rules of FR-322-AC-291 and AC-310..312,
  with the additional `protocol`/`protocol_reference` term defined below.
  Application terms use the existing consecutive-ordinal rule per
  application/occurrence group. For a protocol-reference term the existing
  `application` member names the carrier, `occurrence` names its captured
  `expression` occurrence, and `term_ordinal` follows the carrier visit rule
  below. The row checks use
  the locus `/checked_term_data/body_locations`. Its `location.origin` has
  one variant, `{kind: "function_body", function, name, index}`. The
  `function` member is the
  full `NodeRef` of the admitted `function` node whose body holds the term,
  `index` is the zero-based index in the emitting checker's complete function
  arena, shared by local and selected-model functions, and `name` is the
  function name the checker gave them, spelled
  with source identities. A checker may name a function under a check-time
  package it assigns to the unit's own source model (a clause function of a
  source object type's operation, for example, named `ix://P/<path>` with `P`
  that private package); no package reader can resolve `P`, so the bytes never
  carry it: such a `name` is written `ix://I/<path>`, `I` the `identity` of
  the `SourceOwner` of the source declarations `P` holds, the spelling
  FR-610 "Declaration keys" gives those declarations. Every other name (a
  declared function's `f`, a selected model's `ix://<model identity>/...`) is
  the checker's unchanged. A consumer reporting a body location reports this
  `name`, and the source route reports the same spelling (FSL FR-531
  "Function body locations in the bytes"), so a location names one function
  alike on both routes. The reader treats `name` as
  an opaque string, as it treats a protocol site name, and derives neither
  value from a declaration, a source-map region or node order.

  *Selected-model body owners.* A function is eligible if it is local or if
  its full handle is the executable body or effective precondition of a
  candidate of an admitted dispatch table, the exact function node and body
  terms being carried in this package graph. The reader SHALL consider every
  admitted candidate, regardless of which candidate a particular execution
  selects. A dependency reference alone establishes no eligibility. No
  static-target fallback supplies the selected body, guard or name.

  `selected_function_names` SHALL be absent for an empty set of eligible
  foreign handles and otherwise SHALL contain one closed row
  `{function, name}` for each distinct eligible foreign handle, sorted by
  full function structural key. `function` is that exact full `NodeRef`,
  and `name` is the nonempty checker-emitted name in the same spelling as
  `body_locations`. The row is required even for a body with no application
  visits. After admitting the dispatch tables, the reader SHALL validate the
  complete name table before validating body locations. An extra or
  ineligible handle refuses `invalid_package`/`invalid-value` at its
  `function`; a repeated handle refuses `invalid_package`/
  `conflicting-definition` at the later row; a missing handle or an array
  out of order refuses `invalid_package`/`invalid-value` at
  `/checked_term_data/selected_function_names`. A term row with a foreign
  origin SHALL match its independently held name or refuse
  `invalid_package`/`invalid-value` at `location/origin/name`.
  The term's *path* is the checker's child-index path from the body's root,
  empty exactly for the root term. A row does not write it whole: a body
  nested `d` deep would hold on the order of `d^2 / 2` path entries across
  its rows, so a 100,000-term sum or 100,000 nested `let`s could not be
  written within any useful output limit, while the encoding below holds a
  number of entries linear in the body. A `body_locations` row's `location`
  is exactly `{origin, up, down}`: `up` a non-negative integer and `down` an
  array of child indices (`KeyOrdinal`). The row's path is the path of the
  term the same function's body walk (below) visits just before this row's
  term, with its last `up` entries removed and `down` appended; for the
  walk's first term the previous path is the empty path. In
  `sqrt(p) <= sqrt(q)`, whose walk visits the first `sqrt` (path `[0]`), the
  second (`[1]`) and then the root composition's terms (`[]`), the rows are
  `{up: 0, down: [0]}`, `{up: 1, down: [1]}`, `{up: 1, down: []}` for the
  first composition term and `{up: 0, down: []}` for each later one (the
  walk order, the left operand's `#ieee_operand` `let` outermost, is FSL
  FR-397 "Operand binders").

  *Pairing rows with visits.* Rows are stored in their key order
  (`application`, `occurrence`, `term_ordinal`), not in walk order, so the
  walk, not the array, says which row a term is. For an application term,
  the `k`-th visit (from 0) that `F`'s body walk makes at application `A` SHALL pair with
  the row of `F` and `A` of rank `k` in ascending (`occurrence`,
  `term_ordinal`) order. A node the walk reaches twice, as BL-03's `+` is,
  so pairs its first visit with occurrence 0 and its second with
  occurrence 1. The "previous path" of a row is the rebuilt path of the row
  paired with the walk's preceding term, and the rebuild runs in walk order.
  If different functions use the same application occurrence, its
  `term_ordinal` values are consecutive across all owners. The producer
  assigns them in owner structural-key order and then in each owner's visit
  order for that occurrence. The reader checks that order. Each owner's
  walk, visit rank and preceding path remain separate.

  *Pairing protocol-reference visits.* For each carrier the producer SHALL
  assign `term_ordinal` consecutively from zero across all its body visits in
  the package, in full function structural-key order and then in each
  function's body-walk order. The producer SHALL capture the expression
  occurrence from each actual visit, independently of its ordinal. For the
  `k`-th visit to that carrier in a function's walk, the reader SHALL use
  that function's carrier row of rank `k` in increasing `term_ordinal`
  order. After the row-key and coverage checks, before rebuilding paths,
  the reader SHALL check for repeated ranks of the same carrier in canonical
  array order. The later row that repeats a rank refuses
  `invalid_package`/`invalid-value` at its `term_ordinal`, even when the
  earlier row names a different expression occurrence. The reader SHALL
  then check consecutive carrier ordinals in owner and walk order. The
  first row with a nonconsecutive ordinal refuses with the same code and
  cause at its `term_ordinal`.
  The reader SHALL join the full function handle, reached carrier, captured
  occurrence and its source-map entry. A typed request tied to a
  function-body visit SHALL resolve the target
  using its exact admitted function handle, carrier, expression occurrence
  and `term_ordinal`. These coordinates distinguish repeated visits to one
  expression occurrence as well as visits to distinct occurrences.

  *One encoding.* The encoding is canonical: `up` SHALL be the least number
  of entries to remove from the previous path that leaves a prefix of the
  row's path, and `down` the rest, so one sequence of paths has one
  encoding and the bytes are a function of the paths. When consecutive
  terms are reached through record fields or tuple positions, the same
  least-`up` rule applies across those component visits; entering or leaving
  a composite value never resets the previous path.
  When consecutive terms of the walk sit close together in the checker's tree, as they do in
  a pre-order walk, `up` and `down` stay short, and the entries of all rows
  together are at most twice the number of edges the walk crosses.

  *Reader.* Once every row-level check and the missing-row check below
  pass, the reader SHALL rebuild each row's path in walk order and SHALL
  refuse `invalid_package`/`invalid-value` at
  `/checked_term_data/body_locations/{i}/location/up`, `i` the row's array
  index, a row whose `up` exceeds the length of the previous path, and a
  row whose `up` is not the least one: one whose `down` is non-empty and
  begins with the entry that its `up` removed last from the previous path,
  so that a smaller `up` gives the same path. The first such row in walk
  order is the one reported. The typed read returns the rebuilt path.

  The *body walk* of a function is defined over the admitted wire alone. A
  function has one exactly when its node's aggregate body has a `body`
  binding, which holds for a pure function, a predicate and an FSL FR-094
  clause function that carries one; a function node with no `body` binding
  has no body walk and no rows, and its `decreases` binding is never walked.
  The first edge is the exact function node's `body` binding reference.
  For a foreign dispatch body or guard, the admitted candidate's full
  function handle selects that function node. Both this first edge and every
  subsequent edge are subject to the same node scope. A local function can
  reach nodes whose `node_id.package` equals the emitting package key. A
  foreign function can reach nodes whose key equals either the emitting
  package key or the selected function handle's package key. Every target
  must resolve by its full `NodeRef` to a node carried in this package's
  admitted semantic graph. A reference to an application of another package
  key ends the walk, even if the package carries that node for another purpose.

  The producer and reader SHALL visit the resulting body nodes in pre-order.
  After the first edge, follow only `reference` leaves in a visited node's
  `body` term, through aggregate members, binding values and application
  arguments in stored order. Follow a reference only if its target is an
  `expression` node, a `protocol`/`protocol_reference` node, or a
  `value`/`record_value`, `tuple_value`, `option_value` or `map_value` node
  in the scope above. This same form
  restriction applies to the first target. Follow record fields in stored
  order, tuple positions in ascending order and an option's sole `value`
  binding as its payload. Composite values contribute no terms of their own.
  Dependency lists, semantic types, operation member declarations and
  location rows contribute no edges. Atomic values and parameters end a
  branch, as does a reference to a function from a call. The callee's body
  is a separate walk. These rules define coverage independently of the
  name and location rows. A node reached along two references is visited
  twice and walked in full each time. A
  *term* of the walk is a visit of an `expression` node other than a
  reference, a let, a conditional or a case: an `expression`/`reference`
  node and an `expression`/`application` node whose operator is
  `filament.op.control.let`, `filament.op.control.if` or
  `filament.op.control.case` are walked through and are not terms; every
  other expression form is a term. FSL FR-383 defines the checked-tree
  expression walk used for these terms. Its leaves and control nodes include
  literals, local reads, `let`, conditionals and `case`, which contribute
  no rows. Function bodies and the covered consuming expression slots also
  treat each visit of a `protocol`/`protocol_reference` node as a term. It
  contributes one row and ends that branch of the location walk. The
  application-only `protocol_locations` slots use FR-383's own term set.

  The producer SHALL write, for every function `F` with a body walk and
  every term node `A`, exactly as many rows whose origin `function` is `F`
  and whose `application` is `A` as `F`'s body walk has terms at `A`. The
  reader SHALL refuse, as `invalid_package`/`invalid-value`: a `function`
  that resolves to no eligible `function` node with a `body` binding, at that
  `function` member; two rows of one `function` with different `name` or
  `index` values, at the later row's differing member; rows of two
  functions with one `index`, at the later row's `index`; a row of `F` and
  `A` beyond the count of `F`'s terms at `A`, at that row's `application`;
  and, after every row-level check passes, a function and application with
  fewer rows than terms, at `/checked_term_data/body_locations`. A term row
  SHALL join the exact occurrence and its source-map entry, with the
  application and occurrence checks above. When foreign coverage is missing, the
  refusal names the full function handle and its checker name from
  `selected_function_names`, even when all term rows for that function
  are absent. So a package
  the reader admits holds a row for every term of every body it can
  evaluate, and an evaluator never invents or omits a location. The reader
  does not check a rebuilt path against the walk's own positions, because
  the path is the checker's and is not derivable from the wire; it checks
  only that each `up` fits the previous path.

  **Format change.** `body_locations` is a required array of a closed carrier
  and the format keeps its version, as it did when `probabilistic_claims`
  was added. A reader built before the array refuses a package that carries
  it (`malformed_wire` at the unknown member), and a reader with it refuses a
  package written without it (`malformed_wire` at the missing array of a
  present carrier) or, with the carrier absent, one whose function bodies
  have any term (the missing-row refusal above). The consumers that change
  with it are Contract IR's typed `CheckedTermDataV2`, strict reader and
  encoder (Contract IR FR-019, FR-038, FR-051), FSL's emitters, including
  the path that re-emits a package with typed timed models, which keeps the
  base package's `checked_term_data`, and every test or tool that drops the
  carrier from a package holding function bodies.

  **Format change: relative paths.** The `{origin, up, down}` location
  replaces the earlier `{origin, path}` location of a `body_locations` row,
  and the format keeps its version. The closed schema refuses a row
  location that still carries `path`, or lacks `up` or `down`, as
  `malformed_wire` at that row's `location`, so a package in the old form is
  refused with a typed cause and no reader converts it. `protocol_locations`
  rows keep their whole `location.path`: a protocol site holds one shallow
  term, and its rows are not ordered by a walk. The consumers that change
  are Contract IR's `CheckedBodyLocation`, its strict reader and encoder, and
  FSL's body-location writer.

  `dispatch_tables` retains the producer's admitted candidate table for a
  selected model-operation dispatch. A table names the exact application and
  occurrence, selected operation witness `{declaring, operation}`, and receiver
  context identity. `declaring` is a `NodeRef` to an admitted `model` node
  whose `semantic_form` is `object_type`, `process`, `state_machine` or
  `persistence_interface`, as required for operation members by FR-322-AC-25.
  `operation` is the original member name as authored in that type. A
  relationship declaring node is ineligible under FR-322-AC-30. Model
  operation members have no semantic graph
  node, so the witness does not contain or imply an operation `NodeRef`. The
  reader checks that the declaring node is admitted and declares an operation
  with exactly that name; a field, absent member or invented operation path
  is refused. Neither the producer nor reader infers the declaring type or
  member name from a graph path, display name or other identity. Its
  `candidates` array is in producer order; the array order is semantic and is
  never sorted by the reader. Each candidate records the receiver's exact
  selection key as the structural `EffectiveId`
  `{owner_effective_type, original}` of FR-150, the candidate operation's body
  handle, and its effective precondition body handle, or `null` when the
  effective precondition has no body. `EffectiveId.original` remains the
  original `{package, node}` declaration key. This selection key is not a
  checked-package `NodeRef`; the reader compares the captured identity
  componentwise with the candidate's admitted effective declaration identity.
  It does not derive the key from a name, graph node id or reverse lookup. A
  present empty array is the producer's captured empty candidate set;
  an absent table is unavailable. Candidate selection keys are unique within
  one table. The reader joins all handles by exact node identity and checks
  that the table names the application and selected operation it accompanies.
  It does not choose a candidate, evaluate a precondition, derive candidates
  by name, or reconstruct the dispatch table from the graph.

  The producer writes these rows from the same checking stage that emits the
  checked package. A row is local to the root package: its application must be
  a local `expression`/application node, the occurrence must be present on
  that node and in `source_map`, and no dependency package may satisfy the
  join. Equality rows are unique by (`application`, `occurrence`, `term_path`);
  because every equality `term_path` is empty, this permits at most one row per
  equality application occurrence. Dispatch tables are unique by
  (`application`, `occurrence`); protocol rows by
  (`application`, `occurrence`, `term_ordinal`). Each array is ordered by
  application node id, then occurrence role and ordinal. Equality ordering ends
  at the occurrence key because the required `term_path` is always empty.
  Protocol rows then order by `term_ordinal`.
  Dispatch candidate order within one table remains the producer order. The
  reader validates these structural joins
  and preserves the captured facts exactly. A missing equality row remains
  unavailable to an IR consumer; it does not cause a schedule, unit table or
  enum index to be fabricated. A producer or reader SHALL NOT rebuild these
  facts by type-checking the graph, projecting value types, consulting an
  operation catalog, searching source text or resolving an arbitrary source
  package. Every inspected row and nested unit or enum fact is charged to the
  caller's finite work limit before inspection. Equality `term_path` is always
  empty, so it contributes zero path-segment work. Exhaustion returns the
  attempted work and first uncharged locus without a partial data view.
- `temporal_clause_names` — the declared name of every temporal clause,
  carried per claim occurrence. A `temporal`/`temporal_clause` node carries no
  `declaration` and no name in its body: structurally equal clauses share one
  node, so a name on the node could name only one of their declarations. The
  member is absent exactly when the graph has no `temporal`/`temporal_clause`
  node; otherwise it is a non-empty array with one closed
  `{declaration, occurrence, name}` row for each `claim` occurrence of each such
  node that is not a hyper clause's body wrapper (FR-402), as "Temporal clause
  names" below specifies. Its rows are outside every node identity.
- `claim_names` — the declared name and alias-free qualified path of every
  name-eligible claim-bearing declaration that is not a temporal clause: each ordinary
  `state`/`state_clause` node (an invariant, precondition or postcondition
  state clause, excluding FR-341's imported-operation clauses), each `relation`/`refinement` node, each
  `correspondence`/`component_composition` node and each `claim` node (a
  state-graph, hyperproperty, probabilistic or other non-temporal claim)
  other than a `claim`/`value_validity` or `claim`/`operation_contract` node
  (FR-825), which no source declaration introduces and which has no name. The
  member is absent exactly when the graph has no such name-eligible node; otherwise it is a
  non-empty array of closed `{declaration, occurrence, name, qualified_name}`
  rows, one per source declaration of each such node, as "Claim declaration
  names" below specifies. Its rows are outside every node identity.
- `schedulability_claims` — an optional, closed index of the authenticated
  task-set/schedulability claims carried by the graph. When absent, the graph
  has no `claim`/`schedulability` occurrence; when present it is a non-empty
  array with one `{declaration, occurrence}` row for each such occurrence.
  `declaration` is the local structural `NodeRef` of the exact
  `claim`/`schedulability` node, and `occurrence` is one of that node's
  `claim` occurrence ordinals. Rows are unique and ordered by structural
  `NodeRef`, then occurrence. The row repeats no claim body, task field,
  policy, source binding or transition; the body remains the sole source of
  authenticated task-set data under FR-482. This member is the checked-package
  carrier IR admits and exposes as a typed claim read.
  Each row is also the package's requirement record of its task-set claim: a
  consumer that writes analysis request items from the package writes one
  `schedulability` item per row, in row order, keyed by the row's
  `{declaration, occurrence}`, with extent `bounded` and the policy its FR-482
  body states, so a package read from bytes routes the same task-set claims a
  source compile routes.
- `operation_effects` — an optional, closed carrier of the declared effect of
  every model operation member, which has no semantic graph node of its own.
  When absent the operation effects are unavailable, not empty, and a reader
  asked for one refuses it typed; no other member of the package changes. When
  present it is a non-empty array with exactly one row for each operation
  member declared by an admitted `model` node of form `object_type`, `process`
  or `state_machine` in a selected document. A row is
  `{document, declaring, operation, effect, provenance}`: `document` is the
  selected document identity, `declaring` the local `NodeRef` of the declaring
  node, `operation` the original member name declared by that node itself, and
  `effect` the four-member `{modifies, creates, deletes, deletes_scoped}` lift
  of the operation's document frame (FR-013-AC-13, FR-340), all four members
  always present and each possibly empty. Rows are keyed by
  `(document, declaring, operation)` and sorted by that key. See "Operation-effect
  carrier" below.
- `requirement_items` — the package's requirement records, one row
  `{claim, kind, extent, record?}` per record of every kind in package order,
  so a row's position is the record's request index; absent exactly when the
  package has no requirement record. A `value-validity` row's `record` names
  its `claim`/`value_validity` node, whose body and identity path carry the
  owner function, application occurrence, result bound, conversion,
  path-condition frame reference, extent roots and object types the claim
  reads. An `operation-contract` row's `record` names its
  `claim`/`operation_contract` node, which carries its Boolean result bound,
  invariant marker, operation anchor, model-object references and population
  domains. The shared `path_condition_frames` member carries value-validity
  guard chains once; operation-contract records have no path condition. FR-825
  defines both record nodes, the rows, reader step and refusals.
  [FR-825](FR-825-carry-the-requirement-records-of-a-checked-package.md)
  states the rows, the node, the reader step and its refusals.
- `path_condition_frames` — the shared parent-linked guard frames referenced
  by value-validity record nodes. It is absent when no record has a non-empty
  path condition and otherwise is a non-empty array; FR-825 owns its exact
  row shape, order, validation and linkage to each record's identity path.
- `operation_bodies` — an optional, closed carrier of the authored body of every
  model operation member, which has no semantic graph node of its own. When
  absent the operation bodies are unavailable, not empty, and a reader asked
  for one refuses it typed; no other member of the package changes. When present
  it is an array, empty exactly when no selected document declares an operation
  member, with exactly one row for each operation member declared by an admitted
  `model` node of form `object_type`, `process` or `state_machine` in a selected
  document: the same operation members and the same key as `operation_effects`.
  A row is `{document, declaring, operation, body}`: `document`, `declaring` and
  `operation` are as for `operation_effects`, and `body` is either
  `{"kind": "function", "node": <NodeRef>}`, the checked body function node of an
  operation that has an authored body, or `{"kind": "no_body"}`, the typed
  absence for an operation that has none. Rows are keyed by
  `(document, declaring, operation)` and sorted by that key. See
  "Operation-body carrier" below.
- `capability_report` — one closed disposition for every required feature and
  selected model capability. Backend/provider installation is absent.
- `diagnostics` — catalog-qualified, stage-qualified typed causes and exact
  available loci. Message text is not a classification or identity component.

`read` receives limits from its caller, the domain package documents its
the domain-package documents of the `model_root` nodes, keyed by identity (FR-154), and the extension definitions the reader holds (FR-469); they are not artifact data and never participate in package identity. Its closed `ReadResult` is exactly one of:
`admitted { package }`; `refused { code, stage, cause, loci }`; or
`incomplete { limit_kind, limit, consumed, stage, loci }`. The v2 refusal code
vocabulary is `unknown_contract_version`, `malformed_wire`, `duplicate_member`,
`unknown_member`, `noncanonical_wire`, `unknown_required_capability`,
`invalid_semantic_graph`, `invalid_source_map`, `unsupported_node_tag`,
`invalid_package`, `ill_typed`, `ambiguous_declaration`, `missing_declaration`,
`invalid_model_binding`, `missing_import`, `unknown_profile`,
`unsupported_construct` and `wrong_snapshot`. A V2 reader SHALL pair the cause
`unsupported-wire` only with `unknown_wire` and `unsupported-feature` only
with `unknown_required_feature`, as FR-272 and the `Diagnostic` schema's
`DiagnosticCausePairing` do; `unknown_contract_version` and
`unknown_required_capability` carry no cause (FR-272); the ContractPackage
reader refuses a nested refusal record that pairs either with a cause, as
FR-330 states (FR-322-AC-78 covers the pairing). The operation and declaration causes
above, and the `missing-name` and `malformed-declaration` frame-entry causes
[FR-340](FR-340-checked-package-frame-location.md) defines, are carried by
`invalid_package`, `ill_typed`, `ambiguous_declaration`,
`missing_declaration` or `invalid_model_binding`, each with the code the
native diagnostics catalog pairs with it, and by no other code; this
exclusivity is over those (code, cause) pairs. The additional
`invalid_package`/`stale-node-key` pair is limited to the `protocol_clause`
`owner_model` identity-edge check: its payload is the exact edge, mismatching
owner-model operand segment and protocol-clause node id. The (code, cause) pairs of
"Model-owned members" form a separate set, each a pairing the native
diagnostics catalog lists: step 1 reports the
FR-154 intake and `filament.model.complete/v1` normalization causes under their
own codes (`missing_import`, `invalid_model_binding`,
`missing_declaration`, `unsupported_construct` and `wrong_snapshot`), and
steps 3 and 4 report `ambiguous_declaration`/`ambiguous-name` and
`ill_typed`/`operator-ineligible` (a model declaration node whose owner names no
selected declaration of its kind was refused earlier by the owner join stage,
and step 2 refuses nothing).
The remaining (code, cause) pairs a V2 reader reports are each the pairing
[FR-272](../foundation/FR-272-typed-diagnostic-cause.md) lists, and the V2
`Diagnostic` schema admits each cause only with its code:
`ill_typed`/`type-mismatch` (FR-440's union value join, and FR-481's rate, reset and call terms); `ill_typed`/`non-boolean-root` (a Boolean root that is not Boolean: FR-464 to FR-466, FR-476, FR-477 and FR-481's invariants, guards, initial conditions and activation guards);
`missing_import`/`missing-selection` and `missing_declaration`/`missing-selection`;
and `unknown_profile`/`unsupported-selection` and
`unknown_profile`/`wrong-selection-role`
([FR-370](FR-370-checked-package-temporal-clause-body.md)'s profile check),
the schema admitting those two causes with any of FR-272's
`unknown_language`, `unknown_edition` and `unknown_profile`; and
`unsupported_construct`/`declaration-form`, `unsupported_construct`/`expression-form`
(such as the destination-multiplicity refusal of FR-322-AC-57) and
`unsupported_construct`/`not-yet-implemented`, the three causes FR-272 lists
for `unsupported_construct`.
Before expensive semantic work, the reader measures raw wire bytes; a byte
overage returns `incomplete`. It then performs strict syntax/member validation,
including the body grammar below; a malformed wire returns `refused`. It
charges graph nodes/edges, occurrences/loci, diagnostics and validation visits
as they are traversed; the first exhausted limit returns `incomplete` with its
actual counter, its configured bound and its setting name
([FR-461](../../functional/foundation/FR-461-name-the-limit-value-and-setting.md)),
and no admitted package. Equal-limit input is admitted if all later checks
succeed. The reader has no depth limit: the body grammar and the operand
segments of node ids ("Operand index segments") fix the JSON depth of every
package
([FR-460](../../functional/foundation/FR-460-bound-every-stage-by-resource-limits.md)).

### Clause population bounds

The producer SHALL write one `clause_population_bounds` group for each exact
`claim` occurrence of a local FR-341 state clause or standalone FR-370
`temporal_clause`. Synthetic imported-operation state clauses and FR-402
body wrappers receive no group. The producer SHALL also write a
`clause_population_domains` group for every standalone temporal clause
and every state constraint. Those families use the census as their
authority. A missing mandatory FR-825 record for a different clause kind
fails admission. A state constraint is an FSL FR-158
method parameter and gains no FR-825 record, request or obligation.
The presence of any covered occurrence requires
`checked_term_data` even when it has no finite population bound.

Both arrays are ordered by the clause's structural key, then occurrence
ordinal. Each group carries the full clause `NodeRef` as `clause` and its
exact `{role, ordinal}` as `occurrence`, with role `claim`. The key joins to
the occurrence and its existing source map entry. The third member of a
`clause_population_bounds` group is `bounds`, an array of closed rows
`{model, population, bound}`. `model` and `population` are the original
selected model document identity and its original population declaration
identity, each a nonempty string. `bound` is the full `NodeRef` of an admitted
finite `bounded_domain`/`model_population` node over
`Set<Reference<T>>`, with `T` the population's canonical member type and
the node's `max` equal to the authority's maximum. The declaration identity
distinguishes populations that share this structural node. Existing
reachability links keep their own walked type and bound, which can name a
different node for the same population. The bound group neither changes those
links nor changes the clause's arguments or `NodeRef`.

A covered invariant, precondition or postcondition has exactly one admitted
FR-825 operation-contract record for the same claim occurrence. Its finite
population groups define
the complete bound set. Resolve each sidecar population in its exact selected
model's original population declarations. Its zero-based ordinal is its
position in that document's population declarations sorted by original
declaration identity, before filtering for this clause. The canonical member
type is the type of the smallest original member identity in the population.
Join both values to the FR-825 population key and require the bound node's
maximum to equal that record's maximum. Each finite group has exactly one
sidecar row, and each row resolves to exactly one finite group. The sidecar
adds original declaration identity and a node link, and preserves the
checker's stored bounds order. The FR-825 record retains its own domain-key
order and supplies the scalar maximum authority for that occurrence.

The third member of a `clause_population_domains` group is `domains`,
an array of closed rows `{model, population, maximum}` in ascending original
declaration-key order. The identity members have the same meaning as in
`bounds`. `maximum` is the finite maximum as canonical unsigned decimal
text in the range of `u64`, or `null` for an unbounded population. The
producer SHALL capture the complete checked census, including unbounded
populations. The reader SHALL verify the original identity coverage
against the admitted clause and selected model declarations:

- For a temporal clause, include the selected populations whose member types
  equal, subtype or supertype the admitted `over` type, as specified in FSL
  FR-336. Additional domains are eligible only when an owning temporal rule
  identifies them through admitted clause terms.
- For a state constraint, include the union of every selected population
  that overlaps its anchor context and every selected population walked or
  named by its admitted condition. An anchor population overlaps the context
  when, in the same model selection, an admitted concrete object type can be
  the most-specific type of an object in that population and conforms to the
  anchor type. Under
  [FR-153](../../functional/type-model/FR-153-query-closed-model-environments.md),
  the population can hold an object of that concrete type when it conforms
  to any of the population's declared member types. This includes a common
  concrete subtype of the anchor and a member type even when neither declared
  type conforms to the other. Include each original model and population
  identity pair once. A constraint and an invariant with equal conditions
  still have separate occurrence keys and use their own authority.

For a clause with no model population domain, identity coverage yields the
empty census. The census is the package authority for boundedness and the
maximum, including entries with no bound link. The model declarations
establish identity and coverage. For a standalone temporal clause, the
producer SHALL write and the reader SHALL require exactly one bound link
for each finite census entry. For a state constraint, the producer SHALL
write and the reader SHALL require exactly one bound link for each finite
census entry whose population the admitted condition walks or names. If a
population both overlaps the anchor and is walked or named, its finite entry
requires one link. An entry included solely through anchor overlap has no
link. The reader SHALL refuse any link for such an entry. Unbounded entries
have no link in either family. Each required link uses the node's canonical
type and maximum as specified above. The bound links of a state constraint
are the evaluator's population checks before evaluating its condition.

For each original `(model, population)` pair, the reader SHALL require all
census entries in the package to agree on the maximum, including whether it
is `null`. The reader SHALL check each bound link against its occurrence's
authority and against the census maximum for its pair when the pair occurs
in the census. The reader SHALL require equal maxima in all links for the
same pair. The first conflicting value refuses at the later census row's
`maximum` or at the conflicting link's `bound`, in census-then-bounds
validation order.
Changing a finite maximum to `null` throughout the census and removing its
links changes the package's declared contract. Source and package parity
checks the producer's fidelity to the authored bound.

Within each `bounds` list, preserve the checker's stored order. The producer
keeps the finite bounds in authored-label order, preserving checker order for
ties. This order is carried by the list, independently of FR-825's and the
census's domain ordering. The typed reader returns the admitted population
identities and bounds in list order. It checks each row against its own
authority and checks identity coverage independently of that list order.
Reordering complete, otherwise valid rows preserves structural admission and
changes only the typed view's supplied order; the list order does not select
which exceeded bound is reported. On both the source and package routes,
FR-380-AC-7 selects the exceeded bound with the smallest population
`DeclarationKey`, then the first excessive observation for that population in
current, pre, post order. The source/package parity control verifies that the
producer preserved the checker's authored order. Label order is not derived
from package data.

The reader checks wire shape before joins. Either required array omitted
from a present carrier, or a malformed group, row or primitive member,
refuses `malformed_wire` at the missing or malformed member. Older bytes
are subject to the same mandatory fields under the existing document type.
In the `checked_term_data` stage, after FR-825 admission, the reader SHALL
check the census before the bound links. A missing carrier for a
covered occurrence refuses `invalid_package`/`invalid-value` at
`/checked_term_data`. A missing group or group out of order refuses at its
required array, and a missing state authority at `/requirement_items`, with
the same code and cause and the exact occurrence in the detail. A missing
domain or missing required finite link in a present group refuses with the
same pair at its `domains` or `bounds` list. A bound link for an anchor-only
entry refuses with the same pair at the link's `population` member. An
extra or ineligible occurrence,
unresolved model or population, duplicate group or population identity,
maximum greater than `u64::MAX`, or mismatched bound type or maximum
refuses at the offending group or
member (`clause`, `occurrence`, `model`, `population`, `maximum` or
`bound` as applicable) with that pair. A genuine empty list admits only
after validating its authority. The reader charges the rows and validation
visits through the existing read budget before inspection.

### Consuming-use locations

The producer SHALL capture `checked_term_data.use_locations` for the consuming
uses below. Each row is exactly `{root, visit, application, occurrence,
term_ordinal, region, location}`. `root` is exactly `{declaration, occurrence,
slot}`: `declaration` is a local claim-bearing node, `occurrence` is its
zero-based `claim` occurrence ordinal, and `slot` selects one of its admitted
body slots below. The root occurrence has its exact `claim_names` or
`temporal_clause_names` row and `declaration_region`, except for FR-341's
imported operation clause. That clause's single claim occurrence is directly
eligible for its `state_condition` root and its genuine model `source_map`
region supplies the enclosing region without a name row. That imported
source is FR-341's exact selected-model clause-text document: authority is
the model-root owner identity and source identity is the original clause
declaration node. Its real parser byte offsets are bounded by the decoded
UTF-8 clause text, never by an invented byte offset in an original artifact.
A body wrapper is never
an owning declaration. Each row's `application` is the local node reached by
the explicit `visit` of that slot, `occurrence` is one of that node's existing
`expression` occurrences, and `region` is the selected `SourceRegion` of that
occurrence. The two `occurrence` members have different owners: the root's
integer selects a claim; the row's `{role, ordinal}` selects an expression.

**Owning declaration.** Before extracting consuming slots, the reader SHALL
resolve each named declaration's own node using the existing declaration-key
and declaration-set rules of "Rows of one declaration". A `claim_names` row
is a consuming-root candidate exactly when its role is `claim` and its
`declaration` is that declaration's own node. Every such actual claim
occurrence is retained: the declaration's least claim row used by a name
lookup does not discard other consuming-root candidates on the own node.
Structurally equal authored declarations may therefore share one node while
retaining separate roots, regions and explicit expression associations.
Eligibility is per exact row, not per node: one node can be an own node for
one declaration and carry a contributing row for another declaration.

A derived conjunction's contributing `claim_names` rows SHALL remain
unchanged, including their genuine occurrences, names, qualified names and
whole contributing declaration regions. Those rows do not make its full
conjoined condition a consuming use of each contributing declaration. The
reader SHALL NOT extract slots from a known non-own contributing row, require
coverage for it, widen its region, copy another declaration's expression
occurrences, or derive an own node from display text, row position or source
containment. A supplied use-location row selecting such a contributing root
refuses `invalid_package`/`invalid-value` at `root/declaration`; it is not an
ignored extra row. An unknown named claim ordinal still refuses at
`root/occurrence`, after the ordinary local kind checks. Earlier declaration
resolution refusals retain their existing precedence and loci.

Non-wrapper `temporal_clause_names` claim rows remain their own consuming
owners, including hybrid temporal clauses. Hyper roots retain the owning
hyper claim through its body wrapper. The own-node rule changes no carrier
shape, structural identity, formula ordinal or source-region containment.
Every row-bearing visit of every eligible authored root remains mandatory;
missing authored rows are not accepted because contributing roots are
excluded. Dedicated constructions and expected outcomes are in
[`use-location-root-vectors.json`](../../../proposals/checked-package-v2/use-location-root-vectors.json).

The closed `slot` variants, in canonical slot-kind order, are:

| Kind | Other members | Owning declaration and selected term |
| --- | --- | --- |
| `formula` | none | A non-wrapper `temporal`/`temporal_clause`'s formula argument (FR-370), a behaviours-domain `claim`/`hyperproperty`'s body wrapper's formula argument (FR-402), or a `claim`/`probabilistic_claim`'s `form`/`event`/`formula` when that event's `kind` is `formula` (FR-640). |
| `holds` | `formula_ordinal` | The Boolean argument of the `holds` at that formula visit. |
| `activation_guard` | none | The temporal clause or probabilistic claim's activation `guard`, when present. A behaviours hyper claim joins its wrapper's activation. |
| `capture` | `index` | The temporal clause's capture initializer at zero-based stored capture index; a behaviours hyper claim joins its wrapper's captures. |
| `aggregate_predicate` | `formula_ordinal` | The aggregate atom's `predicate` binding, when present. |
| `aggregate_value` | `formula_ordinal` | The aggregate atom's `value` binding, when present. |
| `aggregate_filter` | `formula_ordinal` | The aggregate atom's `filter` binding, when present. |
| `aggregate_threshold` | `formula_ordinal` | The aggregate atom's `threshold` binding. |
| `state_condition` | none | A `state`/`state_clause`'s condition argument, FR-341. |
| `hyper_match` | `index` | A `claim`/`hyperproperty`'s match conjunct at zero-based stored conjunct index, FR-402. |
| `hyper_body` | none | A finite-domain `claim`/`hyperproperty`'s Boolean body, FR-402. |
| `temporal_interval` | `formula_ordinal` | The authored interval member of the temporal operator at that formula visit, joined as specified below; it is not an expression operand. |

Every slot has `kind` and exactly the other members its row states. A temporal
slot on a behaviours-domain hyper claim joins through that claim's own body
wrapper; it never chooses a wrapper occurrence. `formula_ordinal` counts
every formula visit before any deduplication, including conjunctions and the
formula terms of each match/quantifier wrapper the admitted formula contains.
It is neither the rank of a distinct node nor the rank of a `holds` atom.
An absent guard, capture, aggregate component or match conjunct creates no
slot. The `formula` slot has the *formula walk*: start at its formula root,
visit every `temporal`/`formula` node in pre-order, descend through temporal
operands in stored argument order, and stop at the Boolean operand of a
`holds`, at an aggregate atom and at a constant formula. Thus a shared formula
subtree is visited in full for every incoming use. The walk's zero-based visit
is the `formula_ordinal` used by its expression slots.

Every other slot except `temporal_interval` has the *expression walk*: start at its selected term and
follow the same local expression and record/tuple/option-value references,
including references to `protocol`/`protocol_reference` carriers, in the
same order and with the same term set as the function body walk above.
The selected term itself is included when it references a
walk node. Reference expressions, `let`, `if`, `case` and composite containers
are walked through but have no row. Atomic values, parameters, functions,
types and foreign references end a branch. A callee's function body retains
its existing `body_locations`; calling it never copies its rows into a use
slot. The walk is structural: both arms of a conditional are walked,
independently of which an evaluator later takes.

A proof consumer SHALL resolve an admitted protocol-reference visit through
the location owner for the selected body or claim slot. A claim-slot selection
uses the exact admitted `root` and `visit` and joins that row's carrier,
expression occurrence and `term_ordinal`. If the visit belongs
to an imported function, the checked call binding selects that function
through its exact admitted dependency instance and the consumer reads that
instance's body location. The reached carrier's own admitted semantic graph
supplies its `/body/target` under AC-66. The lookup is local to that graph,
including when the graph is a selected dependency. A different dependency
instance, a different owning body or claim slot, or a different visit
coordinate or carrier occurrence refuses the selection without a target. When the graph itself
fails the local target check, admission retains AC-66's code, cause and locus.

`visit` is the zero-based consecutive ordinal of a row-bearing visit in its
slot's walk. The producer SHALL write exactly one row per such visit of every
covered claim occurrence and no other row. Equal application ids, equal source
text, equal regions and an occurrence reached through two parents do not
collapse visits. For each root/application/selected-expression-occurrence
group, `term_ordinal` is zero for its first visit and increases by one for
each later visit. The producer captures the occurrence from that actual
consuming use; neither producer nor reader selects it by sorting occurrences,
by source-region rank or by taking a first or last occurrence. The reader
joins the application to the node at `visit` and preserves the captured
occurrence; it does not repeat source checking to determine which occurrence
the producer should have captured.

`location` is exactly `{up, down}`, using the same safe non-negative `up` and
`KeyOrdinal` array as `BodyLocation`. It retains the checker's semantic child
path relative to the selected slot's source root, independently of its wire
visit coordinate. A formula row retains the formula's semantic operand path;
an expression row retains its checked expression path, including the source
position assigned to a lowering-introduced term. For the first row of each
root the previous path is empty; every later row rebuilds from that root's
previous visit's path. The least-`up`/remaining-`down` rule of body locations
applies unchanged, across composite components too. The reader never compares
this captured path with a path computed from the lowered wire tree. A semantic
path selects no source occurrence or byte region; only the explicit
occurrence and source-map join supply those facts. This sibling carrier
changes neither `body_locations` nor its closed function-body origin.

Rows are unique by `(root, visit)` and stored in ascending structural
`root.declaration` order, then claim occurrence, then the slot-kind order of
the table, then its `index` or `formula_ordinal` where present, then `visit`.
Within a root, visit order is walk order even when captured occurrence
ordinals descend. The reader SHALL perform the following checks, after the
existing graph/body and declaration-region joins, in this order:

1. The closed schema checks every shape; an extra/missing member, unknown
   slot kind, negative ordinal, unsafe visit/term/slot ordinal or `up`, non-expression row role or
   old whole-path `location` is `malformed_wire` at its offending member.
2. In array order, check each row completely before the next. A foreign,
   absent, wrong-kind or wrapper `root.declaration` refuses
   `invalid_package`/`invalid-value` at that member; an unknown named claim
   ordinal at `root/occurrence`; a known non-own contributing row at
   `root/declaration`; a slot that its eligible declaration does not have,
   a wrong formula operation or an out-of-range slot index at `root/slot`.
3. A repeated `(root, visit)` refuses `invalid_package`/`conflicting-definition`
   at the later row; a descending key refuses `invalid_package`/`invalid-value`
   at that later row. A foreign, absent or wrong-kind
   application refuses the latter code/cause at `application`; an unknown
   expression occurrence at `occurrence`; a region not exactly one of that
   occurrence's local source-map regions at `region`. The selected region
   SHALL have the owning declaration region's native source reference and
   be contained within its byte bounds, else refuse at `region`. This checks
   admitted carrier consistency, without reading source text.
4. A visit beyond the slot walk refuses `invalid_package`/`invalid-value` at
   `visit`; an application different from that visit's reached node at
   `application`; a nonconsecutive per-group term ordinal at `term_ordinal`;
   an excessive or nonleast `location.up` at `location/up`, using the
   previous path of this root. A missing visit or a missing whole carrier,
   after all supplied rows pass, refuses at `/checked_term_data/use_locations`.
   These refusals return no admitted package and invent no coarser per-use
   attribution. A slot with no row-bearing visits requires no rows.

The same format version is retained. A present `use_locations` is an array;
an absent array is empty for the coverage check, never a compatibility
fallback. A reader predating the new member refuses it as an unknown member.
No row changes a semantic node id, declaration identity, package identity or
existing function-body visit's meaning.

Admission and typed reads SHALL use iterative traversal, retain every repeated
edge visit and detect an active-walk cycle rather than deduplicating or looping.
An active-walk cycle refuses `invalid_semantic_graph` at the first repeated
node in root/walk order. Each inspected row, root/slot binding, graph term,
source-map entry/region, compared identity or text byte, pending walk entry and
removed/appended path entry SHALL be charged to the caller's finite work limit
before inspection/allocation. A decimal `KeyOrdinal` charges its bytes before
copying. Exhaustion returns attempted work and the first uncharged locus,
without an admitted package or partially constructed data view. A typed
lending cursor selects an exact root, yields its rows in visit order with
their rebuilt paths, and retains only the current full path plus bounded
indices and walk storage. It SHALL NOT materialize all full paths, unfold
the entire DAG to establish a limit, search source text, or fabricate an
occurrence. Its root lookup and every cursor step consume the same caller
allowance; dropping the cursor abandons reconstruction without changing the
package. There is no new fixed path-depth or row-count ceiling: the existing
input/output and work limits bound these operations.

The typed root factory SHALL use the same own-declaration eligibility as
admission. Once carrier availability and prepaid setup succeed, requesting a
known non-own contributing root returns the existing typed `missing_root`
condition, not a cursor over its derived conjunction or an empty success.
The existing unavailable-channel outcome remains unchanged when the sidecar
or `use_locations` member is absent; a present empty array remains distinct.
An eligible slot with no row-bearing visit can return an empty cursor when
the channel is present. Original setup/work denial and paid-prefix behavior
retain their existing precedence; this rule creates no new limit, allowance
or public carrier type.

**Hybrid model term occurrences.** In the model slot order of
[FR-481](FR-481-checked-package-hybrid-model-nodes.md), the producer SHALL
visit modes in declared order, each invariant then its rates in variable-index
order, then its transitions in declared order, each guard then its reset
values in stored order. After all modes it visits retained initial conditions
in entry order. A default elided `initial` binding contributes no visit,
including when the source explicitly wrote the default. The exact construct
region is the model declaration occurrence's region for initial conditions,
the mode declaration occurrence's region for invariants and rates, and the
transition container occurrence's region of the selected transition clause
for its guard and reset values. Each slot walks its checked term after
substitution in depth-first postorder, visiting operands in increasing child
position and counting each incoming use, including repeated edges to a shared
node. A call walks its arguments and does not enter its callee. Each literal
and application visit, including a conditional application, contributes one
`expression` occurrence at that exact region. A bare variable reference
ends at its parameter node and contributes no use row. Parameter declaration
rows, construct container rows and inline metadata contribute no term
visits. For a retained term use in a selected hybrid model, the reader
SHALL apply the count and rank rule only when the existing construct and
occurrence facts identify exactly one authored construct occurrence and its
exact region independently of the term rows. Several authored transition
clauses can share one FR-481 transition node. If the construct join leaves
the occurrence or region unresolved, the reader SHALL mark the term
occurrence ambiguous, retaining the known node and any independently known
region and preserving the verdict and cause. For an identified construct
occurrence and region, the reader SHALL count the expected visits for
each term node and require the same number of that node's `expression` occurrences
whose source-map entries name that exact source document and byte interval.
The nth visit in walk order selects the nth matching row in ascending
ordinal order and returns its admitted ordinal. The inverse lookup uses the
same association. Ordinals need not start at zero or be consecutive within
the region. If the counts differ, the reader SHALL refuse the selected read
as a malformed package with the reader-local typed cause
`hybrid-occurrence-count`, identifying the term node, construct region,
expected count and observed count. The walk and comparison use the original
caller allowance and cancellation, with the first stop preserved. A
row-bearing visit, a bare variable use and a slot with no retained use are
distinct. These joins use the existing node occurrences and source map.

**Authored temporal interval members.** The producer SHALL retain each authored
temporal interval through the existing source-map and consuming-use carriers.
The `formula` row continues to select the whole operator expression; it SHALL
NOT be repurposed to select the interval. The additional `temporal_interval`
slot has exactly `kind` and `formula_ordinal`, counts formula visits by the
existing formula walk and follows `hyper_body` in slot-kind order. Its walk
has exactly one row-bearing visit, numbered 0, naming that operator's
`application` and the same selected expression `occurrence` as its `formula`
row. Its `term_ordinal` is 0. Its captured semantic path is relative to the
interval site; the existing delta rule applies, starting with an empty path
for this exact root. It does not walk bound expressions or create graph nodes.

The existing closed `SourceMapEntry` admits one additional optional member,
`temporal_intervals`. When present it is a nonempty array of closed objects
with exactly `{operator_region, region, source_ordinal}`. Both region members
use the existing `SourceRegion` type. `operator_region` is exactly a member
of this entry's ordinary `regions`; `region` is the separately captured
interval site associated with that selected operator region. It is not added
to ordinary `regions`, whose non-overlap and whole-expression meanings stay
unchanged. The entry has role `expression` and names an interval-capable
temporal formula operator. There is at most one association for each exact
`operator_region`; array order is the order of those selected regions in
`regions`. The interval region has the same native source reference and is
strictly contained in its paired operator region. These are checks on the
explicit pair, never a procedure for choosing a region by width or position.

`source_ordinal` is a safe nonnegative JSON integer capturing the operator's
node ordinal in the original source formula arena, before lowering, graph
sharing or wire traversal. It may have gaps because non-interval source nodes
also occupy the arena. Every source interval site retains its original
ordinal. Within one consuming declaration occurrence, distinct captured sites
have distinct ordinals; repeated reaches of the same captured site retain its
ordinal and every separate formula-visit row. The site identity here is the
exact source-map entry and selected `operator_region` association, not equality
of interval bounds or source text. The bytes reader checks this consistency
within each declaration occurrence; it cannot verify the original arena order.
These pairs are provenance outside structural identity preimages. They add
no semantic node or occurrence; packages carrying them have different bytes,
without changing graph or declaration identities.

An interval row's `region` SHALL equal the member `region` of the association
selected by its corresponding `formula` row's exact application, expression
occurrence and whole-operator region. The interval fact lent to a caller is
that row and its association's `source_ordinal`, with their original source
reference. The map alone does not select a consuming declaration or visit;
the use row alone does not authenticate which member of an operator was
captured. The reader SHALL join both and lend no synthesized interval fact.
Every nonnull canonical interval requires this pair and its interval-use row
for each consuming formula visit. A written interval normalized to an unbounded
operator, such as `[0 ms, *]`, also retains its pair and use row; the producer
captures authored presence before normalization. On bytes alone, an otherwise
unbounded operator has an interval slot exactly when its selected map
association records one. The reader does not infer authored presence or absence
from decoded bounds or `null`. An operator with neither an interval member nor
a captured authored interval has no interval slot.

While source forms and the selected source/embedding owners are available,
the producer SHALL verify that each pair is the actual operator and interval
site and that `source_ordinal` is its actual source-arena ordinal. The interval
range is the entire written interval including its brackets, whitespace, bound
text and units. Embedded source is resolved through the existing native
source-owner mapping to original-source offsets, not wrapper-relative offsets.
Missing, foreign or altered captures refuse before publication through the
producer's existing source-provenance owner (FR-203). An emitter SHALL NOT
manufacture the association from decoded bounds, a text search, source-map
order, containment, a clause region, an operator region or a default region.

The package-only reader verifies carrier consistency and selected-source
references, as FR-203 and TC-988 require; it reads no original source text and
does not certify that consistent bytes faithfully describe a source interval
or its arena order. Changing a use row to select the whole operator is
detectably inconsistent with the captured member pair and refuses. Changing
the pair's interval region to equal its operator region also refuses the
strict-containment rule. Coordinated changes to a pair and its uses that still
satisfy every structural rule cannot establish source faithfulness; producer
verification remains necessary. This contract makes no source-content
authentication claim for those bytes.

After ordinary graph, source-map and declaration-region checks, check these
member associations in source-map/association array order before consuming-use
rows. A missing/extra member, wrong JSON kind, malformed region or unsafe
`source_ordinal` is `malformed_wire` at its exact member. A map entry on an
ineligible node/role, an `operator_region` not in its entry, a descending pair,
or an interval outside its paired source/bounds refuses
`invalid_package`/`invalid-value`; loci are respectively the entry's
`temporal_intervals`, the pair's `operator_region`, the descending pair, and
the pair's `region`. A repeated selected `operator_region` refuses
`invalid_package`/`conflicting-definition` at the later pair.

For use rows, retain the existing row-array checks and their order. In the
visit/application/term-ordinal step, additionally join an interval row to its
formula row: a different application refuses at `application`, a different
expression occurrence at `occurrence`, and a region unequal to the selected
member pair at `region`, all `invalid_package`/`invalid-value`. For an interval
row, selected-region membership in step 3 means membership in this explicit
member association, not ordinary operator `regions`; declaration source and
containment checks still apply. If that join finds a missing pair for a
required interval, it refuses the same code/cause at
`/source_map/{j}/temporal_intervals`, where `j` is the corresponding formula
row's selected source-map entry. A missing corresponding formula row
or required interval row refuses at `/checked_term_data/use_locations` only
after all supplied rows pass. A `source_ordinal` reused for distinct captured
sites of one consuming declaration refuses `invalid_package`/`invalid-value`
at the later consumed pair's `/source_map/{j}/temporal_intervals/{k}/source_ordinal`.
This check compares captured sites and does not sort or reconstruct source
order. A slot whose formula ordinal is absent or names an interval-ineligible
operator refuses at the row's `root/slot`; an interval visit other than 0
refuses at `visit`. Existing duplicate-row, foreign-root and expression
occurrence refusals retain their exact code, cause and pointer. No semantic
refusal exposes a package or a partial interval fact.

On a timed clause whose existing disposition is unsupported for punctuality,
the consumer SHALL select the punctual site's least captured `source_ordinal`
and report its exact interval region. Repeated reaches of that same site
give the same locus. Graph-node order, canonical row order, formula preorder
and region offsets SHALL NOT substitute for source-arena order. This provenance
does not change timed classification: the bounded `eventually[2 ms, 2 ms]`
on origin remains `BoundedWindow` with horizon 2, and supplied timed-trace
semantics remain unchanged. Missing provenance is a provider failure before
this unsupported disposition, never a span fallback or profile waiver.

Admission, source capture/emission and lending SHALL prepay every new pair,
comparison, source-order consistency check and retained walk/index/path
storage on their existing caller-owned work/storage ledger, under the same
provider reservation rules and native locations. The strict read uses its
original native join budget; a lending call uses its original caller allowance
including paid setup. It SHALL NOT create a default ledger, reset a paid
prefix or introduce an interval-specific counter or quota. Denial retains the
provider's typed work/storage outcome, attempted charge and first unpaid native
locus (`Source(j)` for a member-map join, `Row(i)` for a use-row join, with
existing root/node/path loci for their work). Native read-budget diagnostic
and exhaustion rules are unchanged. No partial fact is lent; a denied cursor
fuses and dropping it leaves the package unchanged. Retrying from that package
requires an explicitly supplied sufficient caller allowance; prior charges
are not refunded or hidden. TC-2090 specifies the exact and one-short controls.

## Structural node identity

A node's identity is its *structural key*, the node's structural position,
compared componentwise and never hashed. A node's `node_id` is the wire form of
that key: a closed object with exactly these members:

| Member | Value |
| --- | --- |
| `package` | The `name` of the package the node belongs to (for a `model_root` node and for a node a domain package owns, that domain package's identity). |
| `path` | A non-empty array of segments, each a string or an operand segment: an *operand slot* `{"operand": k}` in a node-held id or an *index segment* `{"node": i}` in a document-held id ("Operand index segments" below). A declared node's path is its declaration path, the declaring scopes' names outermost first, all strings, except that a `protocol_clause` with `owner_model` appends exactly one final node-held operand segment to that declaration path ("Protocol clause owner identity" below). A derived node (no `declaration`, for example `Set<Integer>`, an application or a literal) outside every recursion group has the path `[node_tag, semantic_form, ...operands]` (a `dimension_equivalence` node excepted: its path is an assigned label, "Dimension equivalence" below); each operand is a string (a literal's text, an operator or member name) or an operand node, which the path holds as the operand segment naming that operand node. A `temporal`/`formula` node of a bounded temporal operator also holds the operator's canonical interval text as a string operand, immediately after the operator name ("Formula intervals" below); an unbounded operator contributes no interval operand. A path never holds a `node_id` object. |
| `ordinal` | A non-negative JSON integer from `0` to 9007199254740991 (2^53-1, the I-JSON safe integer), assigned by the producer. It tells apart nodes that share one `package` and `path`; the reader's only rule is that no two nodes sharing a `package` and `path` have the same `ordinal`. It need not be `0`, need not be contiguous and need not follow sibling or graph order, and a reader never derives one. A recursion-group member's `ordinal` is no exception: it is producer-assigned and unique among nodes sharing its `package` and `path`, and it is not a position in the group (`recursion_group`, below). |

### Protocol clause owner identity

A `protocol_clause` with a node-level `owner_model` uses one narrow exception
to the declared-path rule. Its `node_id.path` is the complete
`declaration.qualified_name` prefix followed by exactly one final
`{"operand": k}` segment. The segment is a node-held operand slot, not a
`node_id` object. The ordinary operand-row first-occurrence rule assigns `k`:
the slot reuses an existing row entry for the owner's structural key, or, if
the key has not occurred earlier in that node, uses the next slot and adds the
owner's graph index. The row entry is a local `semantic_graph.nodes` graph
index resolving to the exact node named by `owner_model`; it is never a
dependency-position entry. No other operand segment is permitted in this
declared path. A `protocol_clause` without `owner_model` retains its exact
`declaration.qualified_name` path. No other declared node uses this exception.

Ordinals compare numerically; `package` and `path` strings compare as UTF-8 bytes. An `ordinal` that is negative, above 9007199254740991, not a JSON integer (a string, a fraction or an exponent form, for example) is a malformed integer and is refused `malformed_wire` at `/semantic_graph/nodes/{i}/node_id/ordinal`, `i` the node's graph index; the same bound and the same refusal apply to every `node_id` held in a reference, dependency, `semantic_type` or `source_map` entry, to the `node` member of every index segment and the `operand` member of every operand slot, at that member's pointer, and to every `operand_rows` entry, at `/semantic_graph/operand_rows/{i}/{r}`.

**Application result and node type positions.** For a derived `expression` node
whose body is an application, the path operands follow the body walk: argument
positions, operation identity and member operands, law definition identities,
the operator, the application's `result_type`, and last the expression node's
own `semantic_type`. These are distinct typed positions. The producer retains
each position in an expression path even when two positions name the same
type node: in particular, when `result_type` equals the expression's
`semantic_type`, that type node occurs twice at the end of the path, first for
`result_type` and then for `semantic_type`. A reader preserves and compares
both positions; it does not deduplicate equal operand keys in an expression
path. This records both the application's declared result and the enclosing
expression node's type, so each independently contributes to structural
identity.

**Member segments in an expression path.** After the argument positions and
operation identity, a `position` member contributes its `declaration` tuple
node as an operand segment and then its zero-based `position` as a canonical
base-10 string segment (no sign and no leading zero except for `0`). A model
`field` member contributes its `declaration` node and `name` string and, when
the member carries `read_form`, the wire value `bare` or `explicit_deref` as a
string segment immediately after `name` and before any `population` segment.
A record `field` projection carries no `read_form` and contributes no segment
for it. A `relationship_end` member contributes its `declaration` node and
end `name`, followed by its `population` node operand segment when present;
`destination_type` is carried and validated as FR-322 specifies but is not a
path segment. The `destination_type` is not required to resolve in the graph,
so no operand slot can be assigned to it. These segments precede the operator
and result-type positions. Other member kinds retain their existing path
rules.

For example, when tuple `Pair` positions 0 and 1 both have type `Integer`,
two `filament.op.tuple.project` nodes over the same tuple value have paths
`["expression", "query", {"operand": 0}, "filament.op.tuple.project", {"operand": 1}, "0", "query", {"operand": 2}, {"operand": 2}]` and
`["expression", "query", {"operand": 0}, "filament.op.tuple.project", {"operand": 1}, "1", "query", {"operand": 2}, {"operand": 2}]`,
with the same package and ordinal. The position string makes the paths distinct
even though the declaration and result type operands are equal.

For a model field `on` declared by node `M`, a dereference operand `D` and
Boolean result `B`, otherwise identical projections with `read_form: bare`
and `read_form: explicit_deref` have respective paths
`["expression", "query", {"operand": 0}, "filament.op.record.project", {"operand": 1}, "on", "bare", "query", {"operand": 2}, {"operand": 2}]` and
`["expression", "query", {"operand": 0}, "filament.op.record.project", {"operand": 1}, "on", "explicit_deref", "query", {"operand": 2}, {"operand": 2}]`.
The record projection has no `read_form`, so its corresponding path omits that
segment. For `filament.op.model.reaches` over relationship end `successor`
declared by `R`, with `population` node `P` and Boolean type `B`, the path is
`["expression", "reaches", {"operand": 0}, {"operand": 1}, "filament.op.model.reaches", {"operand": 2}, "successor", {"operand": 3}, "reaches", {"operand": 4}, {"operand": 4}]`;
the member's `destination_type` is absent from this path whether or not its
node resolves in the graph.

**Formula intervals.** A bounded temporal operator's interval is part of its
`temporal`/`formula` node's identity, because a claim's identity changes with
its formula and its intervals
([FR-640](FR-640-carry-probabilistic-model-declarations-in-the-checked-package.md)),
and two formulas that differ only in an interval are two formulas. The path
of such a node holds the interval's canonical text as a string operand placed
immediately after the operator name: `["temporal", "formula", <operand>,
"filament.op.temporal.once", "steps:0..2", "temporal_formula", <operand>]`.
The canonical text is `<clock-kind>:<lo>..<hi>`, written from the
`temporal_interval` member ([FR-370](FR-370-checked-package-temporal-clause-body.md)):

- the integer form `{lower, upper}` is `steps:<lower>..<upper>`, the bounds
  as their decimal integer strings, and `steps:<lower>..inf` for an
  `upper` of `null`;
- the timed form is `time:` followed by `[` or `(` for a `closed` or `open`
  `lower_end`, `<lo>..<hi>`, and `]` or `)` for the `upper_end`, each bound
  written as its exact decimal when the rational has a terminating decimal
  expansion (no exponent, no trailing zero after the point, `0` for zero)
  and as `numerator/denominator` in lowest terms otherwise, and `inf` for an
  `upper` of `null`: `[0, 21/2]` is `time:[0..10.5]` and `(1/3, 1]` is
  `time:(1/3..1]`.

An unbounded operator (`interval` `null`) and every operator with no
`temporal_interval` member contribute no interval operand, so their paths
are unchanged.

A recursion-group member is identified by `{package, path, ordinal}`, and its `path` is never derived from its operands. A member that carries a `declaration` keeps its declaration path (the declaring scopes' names outermost first), as every declared node does, so the members of one group need not share one `path`: a group may hold several declared members, each with its own declaration path. An anonymous derived member carries the path of the group's declared member where the group has exactly one; where the group has none, or several, there is no external anchor for it, and the producer chooses its path, which is admitted, with nothing invented or refused. Nodes sharing a `package` and `path`, members or not, are told apart by `ordinal`, which is producer-assigned like any other (unique among nodes sharing `package` and `path`; a producer may use graph order, but need not); membership of a group is the shared `recursion_group` label alone, and the reader derives no position in the group. Only a derived node outside every recursion group derives its path from its operands, each operand node written as an operand segment. A producer disambiguates other nodes sharing a package and path by distinct ordinals of its choosing; body content is not part of the path.

A node belongs to the package that contains it, and an imported node keeps its
own package name. Two nodes with equal `package`, `path` and `ordinal` have the
same `node_id`, and node ids are unique within a graph: a second node with an
equal `node_id` refuses `invalid_semantic_graph` at the second node's `node_id`
(`NO-07`, `NO-08`); sibling nodes at an ordinal other than `0`, at non-contiguous
ordinals or out of graph order are admitted (`NO-05`, `NO-06`). The
node order used wherever this artifact says "ascending node-id order" is
`package` in UTF-8 byte order, then `path` element by element (a string sorts
before an operand; two operands compare by their structural keys, recursively
by this same order; a proper prefix sorts first), then `ordinal`. It is an
order of structural keys, never of graph indexes or slots: the number an
operand segment holds takes no part in it. A reader does not derive a complete identifier from arbitrary node bodies: it checks that every `node_id` is unique, that every reference, dependency, `semantic_type` and recursion-group member resolves. A declared node's `path` equals its `declaration.qualified_name`, except that a `protocol_clause` with a node-level `owner_model` edge has that exact qualified name as the path prefix followed by one final `{"operand": k}` segment. The slot `k` resolves through the clause node's ordinary operand row to the exact local graph node named by `owner_model`; its row entry is a graph index, never a dependency position. The slot follows the existing first-occurrence rule: it reuses the row slot for that structural key if already present, and otherwise is the next slot and adds the owner's graph index to the row. A `protocol_clause` without `owner_model` has only its declaration path. Any mismatch between the owner edge and the final path operand refuses `invalid_package`/`stale-node-key` at `/semantic_graph/nodes/{i}/owner_model` before admission. This targeted check does not derive other path components from node bodies. A derived
node's `path` is an identity label: except for the specified owner-model
operand check on `protocol_clause`, the reader does not compare it with the
node's body or operands, and a `path` that differs from what a producer would
write for that body is not a defect. Within one package a `{package, path,
ordinal}` is simply unique or a duplicate. When the same `{package, path}`
reaches a reader in two places with differing bodies (the diamond of
FR-322-AC-75, where two dependency closures reach one identity as unequal
packages), the reader refuses `invalid_package`/`conflicting-definition`; no
other comparison of a recorded value with a recomputed one exists except for
the owner-model key-consistency check above, the only comparison of a recorded
structural key component with an identity-bearing graph edge. A
`scalar_type`/`compound_unit` node is an ordinary derived node whose operands
are, for each unit term in turn, the term's root-unit node followed by its
exponent's text ("Derived type forms and forwarding"), so its path names every
exponent and two compound units never share a path; the evaluator's runtime compound-unit value
(`filament.value.compound-unit/v1`, FR-142) is a different thing and is never a
node id.

### Operand index segments

An operand node is never written inside another node's id. The wire names it
by one of two closed segment objects, and which one depends only on where the
id is held:

- A *node-held* id is a node id held inside a node of `semantic_graph.nodes`:
  the node's own `node_id` and every node id anywhere among that node's
  members (a body `reference` `target`, a literal's `type`, an application's
  `result_type`, a `dependencies` entry, a `semantic_type`, an `owner.node`,
  the node ids of a nominal, timed, protocol, refinement or extension body,
  and every other `NodeRef` the node carries). It writes each operand as an
  *operand slot*, the closed object `{"operand": k}` whose one member
  `operand` is a JSON integer from `0` to 9007199254740991 naming entry `k` of
  the holding node's *operand row*.
- A *document-held* id is a node id held anywhere else: a top-level member of
  the package (a `source_map` entry, a `temporal_bindings`,
  `temporal_clause_names`, `schedulability_claims` or `checked_term_data`
  row, and every other row outside `semantic_graph.nodes`) or a document
  outside the package. It writes each operand as an *index segment*, the
  closed object `{"node": i}` whose one member `node` is a JSON integer from
  `0` to 9007199254740991 naming `semantic_graph.nodes[i]` by its graph index.
- A node id that names a node of another package's graph is document-held in
  that graph, wherever it sits: the `node` of a `PackageNodeRef` and of an
  external `{package, node}` refinement key
  ([FR-375](../../functional/analysis/FR-375-declare-model-refinement.md))
  keeps index segments, which resolve against the graph of the dependency the
  enclosing `package` member names ("Scope" below).

`semantic_graph.operand_rows` is required. It is an array with exactly one
entry for each node, in graph order: entry `i` is node `i`'s operand row, an
array of row entries, empty for a node whose node-held ids hold no operand
slot. A row entry is one of two forms:

- a *graph index*, a JSON integer from `0` to 9007199254740991, naming
  `semantic_graph.nodes[operand_rows[i][k]]`;
- a *dependency position* `{"package": P, "node": j}`, a closed object whose
  `package` is the identity string of a direct dependency (an `identity` of
  `lock.dependency_selections`) and whose `node` is a JSON integer from `0` to
  9007199254740991, naming node `j` of the `semantic_graph.nodes` of `P`'s
  admitted package.

Operand slot `k` held in node `i` names the node that entry `k` of row `i`
names. A dependency position lets a node name, by its own operands, a node
that only a dependency's graph holds (a component's clause or subject,
"Component clause targets" below) without a copy of that node in the
importing graph: the dependency's node is declared and owned in the
dependency, so the importer never mints it. Only a `component_composition`
node's row holds one, for its component targets. No operand slot of a node's
own `node_id` names a dependency position, so that every node's structural
key is rebuilt from its own graph alone, and uniqueness, order and the cycle
check stay within one graph. A dependency position is a row entry and never a
path segment: an id path that holds a `{package, node}` object fails the V2
schema. A node-held id with a slot that names a dependency position has no
document-held form in a document about the importer; it is written only where its place resolves against `P`'s graph
("Following a reference").

Any other segment object (a `node_id` object, an extra member, a missing
`node` or `operand`, a string, negative, fractional or exponent-form value)
fails the V2 schema and refuses `malformed_wire`. So a `node_id` has a fixed
JSON depth (the object, its `path` array and a segment), whatever the depth of
the expression it names, and its size is linear in its path length. A package
of *n* nodes whose paths hold *s* segments in all has node ids of O(*n* + *s*)
bytes and operand rows of O(*n* + *s*) entries, and a left-nested chain of
100,000 applications has one operand slot per operand rather than 100,000
nested ids.

- **Locality.** A node's bytes hold no graph index of its own graph (the
  index segments of a foreign `node`, above, name the dependency's graph). Its
  operand row is
  numbered by first occurrence: reading node `i` in the order of its RFC 8785
  serialization, the first operand slot is `0` and each later slot either
  repeats a slot already read or is one more than the largest read so far; the
  row has exactly one entry for each distinct slot, and its entries are
  pairwise distinct. A node's bytes are therefore a function of its own
  members and of which of its operands are the same node. They do not depend
  on graph order, on the number or position of other nodes, or on any node
  the node does not name. Adding, removing or moving a node that a node does
  not name (every node of an unrelated declaration, for example) changes
  `operand_rows` and document-held index segments, and no other node's bytes.
  Reordering the graph rewrites the row entries and the document-held index
  segments to the nodes' new indexes and leaves every node's bytes unchanged.
  Two nodes, even of one document, can have equal bytes and name different
  operands (two derived nodes of one form whose single operand differs each
  hold the one operand slot `0`), so node bytes are never identity: identity is the rebuilt structural key
  ("Rebuilding the key").
- **Scope.** Every operand slot names, through its holding node's operand row,
  a node of that node's own graph, except a slot whose row entry is a
  dependency position, which names node `j` of the admitted package of the
  direct dependency `P`; and every index segment of a document-held
  id names a node of the graph of the document the id belongs to. An imported
  node is present in the importing graph (it keeps its own `package`), so its
  operands are local nodes too, and its operand slots name the importing
  graph through its own row.
  Except where a sub-bullet below names another graph, a segment resolves
  against the `semantic_graph.nodes` of the checked-package document the id
  belongs to. A `node_id`'s own `package`
  member names the node's owner, not a graph: an imported derived node sits
  in the importing graph under the dependency's `package` (node `2` of
  `fixtures/positive-dependency-call.json`, `Int[0, 9]` of `test/predicates`,
  whose operand slot `0` names the importer's Integer node through its
  operand row), so its id never resolves against the owner's graph.
  - Inside a package document, a document-held id belongs to that document's
    graph.
  - A document outside any package holds each id as a document-held id of the
    checked package it is about, and, except where a sub-bullet below names
    another graph, resolves it against that package's graph.
    That package is named by one member of the document: a backend request's
    `request.package` ([FR-331](FR-331-backend-provider-envelope.md); an
    in-process request, which has no `package` member, by the checked package
    handed to the provider), a conformance-corpus replay
    request's top-level `package` and any other corpus vector's compiled
    `input` ([FR-336](FR-336-conformance-corpus.md)), and a report or
    diagnostic by the checked package it reports on. The importer's id of an
    imported node, written into such a document about the importer, resolves
    against the importer's graph.
  - A `ContractPackage` ([FR-330](FR-330-contract-package.md)) is
    self-contained. Its output `semantic_graph` is a graph of this artifact:
    its nodes hold operand slots into its own `operand_rows`, and an id naming
    an output semantic node outside those nodes resolves in that output graph.
    A source-frame id (a requested item, a refusal's requested id, an
    accounting payload id or a source-map occurrence `node_id`) is written
    `{"source_key": i}` and resolves in the ContractPackage's own
    `source_keys` table, whose entries are document-held FR-322 node ids
    whose index segments name other `source_keys` entries. No ContractPackage
    id resolves against the source package's graph.
  - An external `{package, node}` refinement key of
    [FR-375](../../functional/analysis/FR-375-declare-model-refinement.md)
    resolves its `node` against the graph of the dependency named by the key's
    `package` member, not by the `node`'s own `package`.
  - A `composition` request item
    ([FR-331](FR-331-backend-provider-envelope.md)) names nodes of its
    component packages' graphs. Each `component-guarantee` entry of its
    `premises` is the item of a guarantee `C::G` over component `C`'s subject
    ([FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md)
    "Derived item and slots"), and every node id in that entry's `key` (its
    `claim` node, the node ids of its subject and fairness members) resolves
    against the graph of `C`'s package: the `package` of the composition
    body's `components` entry whose `name` is the `component` of the
    guarantee the slot derives from. That package's identity is the one the
    key's subject identity carries. A key whose subject identity carries
    another package identity, or whose guarantee names no `components`
    entry, refuses `invalid_runtime_input`/`invalid-value` at the key
    (FR-331 "Items"). For these keys that refusal precedes the range check
    (step 3 of the reader checks below). A slot role added later that nests
    a `component-guarantee` key resolves it the same way. An
    `interface-mismatch` counterexample's `interface` resolves against the
    graph of the package of the component that its `component` member names.
    The index segments of these ids name nodes of that component graph. They
    are not resolved against the importer's graph, because a component's
    clause and the claim node a component item names are checked and
    admitted in the component's own package, and the importer reads them
    there ("Component clause targets" below). The reader finds the
    component's admitted package among the dependency packages it holds:
    `request.dependencies` of a request frame, the resolved dependencies of
    an in-process request, and, for an FR-492 planner request, the dependency
    closure of the checked package the planner is given
    ([FR-492](FR-492-planner-settlement-request.md) "Inputs").
  - **Component clause targets.** The importer's graph need not hold the
    node a `component_composition` body's `guarantees`, `relies` or
    `liveness_dependencies` `clause` names. The reader resolves the clause
    in the component's admitted package, whether or not the importer's graph
    holds a node of that key. That `clause` is a node-held id. Its operand
    slots name nodes through the composition node's operand row
    ("Locality"). A row entry is either a graph index of the importer's graph
    or the dependency position `{"package": P, "node": j}`, which names node
    `j` of the admitted package of the direct dependency `P`. The importer's
    graph holds no copy of a node that a dependency position names. A
    component's `subject` is named the same way. Either entry form resolves
    by structural key: an operand named by a graph index of the importer's
    graph, or by a dependency position of a direct dependency other than the
    component's package, contributes that node's structural key, and the
    target is the node of the component's package whose key is the rebuilt
    key. Its rebuilt structural key names a
    node of the admitted package of the component that the enclosing
    `component` member names, where the reader finds it by structural key
    (FR-491 "a target in another package resolves through FR-322's
    dependency packages"). The composition node's `dependencies` lists the
    target as FR-491 states, and stage 4 checks no `correspondence` edge, so
    no importer node is required for it. A `clause` whose rebuilt key names
    no temporal clause node of that component's admitted package refuses
    `missing_declaration`/`missing-name` at the `clause` member, as FR-491
    static check 2 refuses it.
- **Dependency references.** A `dependency_reference` `node` names a declared
  node of another package's graph, so it holds no segment: its `path` is
  the declaration path, all strings, and the V2 schema gives `node` the shape of
  a `node_id` whose `path` items are strings. A segment there fails the
  schema and refuses `malformed_wire`.
- **Order.** Graph order stays the producer's choice. A segment may name
  a node earlier or later in graph order, and a reader requires no topological
  or sorted order of the nodes. The relation in which node *k* names node *j*
  through an operand slot of its own `node_id.path` is acyclic: no node's key
  is defined in terms of itself.
- **Reader checks.** After the V2 schema check and before every
  `semantic_graph` check (so before the duplicate-`node_id` refusal), the
  reader checks the operand references and refuses `malformed_wire`, with no
  cause, at the first defect of the first of these steps that has one:
  1. Rows: an `operand_rows` whose length differs from that of
     `semantic_graph.nodes`, at `/semantic_graph/operand_rows`.
  2. Placement: an index segment in a node-held id, at its `node` member, or
     an operand slot in a document-held id, at its `operand` member, the first
     in the order of the document's canonical bytes. The `node` of a foreign
     `{package, node}` key holds index segments into the dependency's graph;
     it takes part in neither this step nor the next, and its indexes are
     checked against that graph when the reader binds the dependency
     ([FR-375](../../functional/analysis/FR-375-declare-model-refinement.md),
     FR-375-AC-35).
  3. Range: an operand slot not below the length of its holding node's row,
     at its `operand` member (`/semantic_graph/nodes/{k}/node_id/path/{s}/operand`,
     for example); an index segment not below the length of
     `semantic_graph.nodes`, at its `node` member
     (`/source_map/{j}/node_id/path/{s}/node`, for example); an operand slot
     of a node's own `node_id` whose row entry is a dependency position, at
     its `operand` member; or, at the row entry
     `/semantic_graph/operand_rows/{k}/{r}`, a graph-index row entry not below
     that length, a dependency position in the row of a node that is not a
     `correspondence`/`component_composition` node, or a dependency position
     whose `package` is not the `identity` of a `lock.dependency_selections`
     entry whose admitted package the reader holds, or whose `node` is not
     below that package's node count; the first in the order of the
     document's canonical bytes, in which every node precedes
     `operand_rows`. A package reader holds the admitted dependency packages
     it is supplied with the package (as FR-322-AC-95 supplies
     `fixtures/positive-dependency-library.json` with
     `fixtures/positive-dependency-call.json`); a reader of a document outside
     any package holds the dependency packages "Scope" lists. A package it
     holds that no `lock.dependency_selections` entry names is not a direct
     dependency, and no position names it.
  4. Numbering: in the first node, by graph index *k*, whose row is not
     numbered by first occurrence ("Locality"), an operand slot read before a
     smaller slot's first occurrence, at its `operand` member, the first in
     that node's canonical bytes; otherwise a row entry equal to an earlier
     entry of the same row, or a row entry no operand slot of node *k* names,
     at `/semantic_graph/operand_rows/{k}/{r}`, the first by position *r*.
  5. Cycle: the first operand slot, by the graph index *k* of the node whose
     own `node_id.path` holds it and then by its position *s* in that path,
     whose named node reaches node *k* through own-path operand slots, at
     `/semantic_graph/nodes/{k}/node_id/path/{s}/operand`. A node that names
     itself is such a cycle.
- **Rebuilding the key.** The structural key of a node is its `node_id` with
  each operand slot replaced by the structural key of the node it names
  through the node's operand row; the structural key of every other node id
  held in the node is built the same way through the same row, and that of a
  document-held id with each index segment replaced by the structural key of
  the node it names. A slot whose row entry is a dependency position is
  replaced by the structural key of node `j` of `P`'s graph; a node's own
  `node_id` holds no such slot. A reader rebuilds every key after the reader checks,
  resolving each named node once and sharing its key wherever it is named, so
  the rebuilt keys form a directed acyclic graph of size linear in the
  package and no key is copied into another. Identity, equality, uniqueness,
  resolution and the node order above are defined on structural keys, and
  wherever this artifact matches a node "by `node_id`" or "by exact
  `node_id`", it compares structural keys. Two node-held ids held in two
  different nodes, or a node-held and a document-held id, can name one node
  with different bytes and different nodes with equal bytes, so they are
  compared only by structural key. Within one admitted document the rebuilt
  keys of the nodes are distinct, so two document-held ids of that document,
  or two ids held in one node, are equal exactly when they are equal as wire
  values. Across two documents (an importer and the dependency it imports,
  or the two packages of FR-322-AC-75's diamond), only the structural keys
  are compared.
- **Following a reference.** A reader that follows a node-held reference
  resolves each operand slot through the holding node's operand row and
  through nothing else: never by graph order, and never by matching the
  reference's bytes against another node's `node_id`, which can be equal for
  a different node. It finds the named node by structural key. A reader that
  compares one node across two documents (one declaration emitted twice, or
  emitted in two units that declare different unrelated declarations)
  compares the node's bytes together with the structural keys of the nodes
  its operand row names; equal bytes alone are not the same node, and unequal
  rows over equal keys are not a different one. A reader or producer that
  writes a node-held id into a document-held place (a diagnostic, a sidecar
  row, a request) writes each operand slot as the index segment of the node
  it names, and one that writes a node into another graph writes that node's
  bytes unchanged with a row of that graph's indexes. A slot whose row entry
  is a dependency position `{"package": P, "node": j}` is written as the
  index segment `{"node": j}` only into a place that resolves against `P`'s
  graph ("Scope": a `component-guarantee` key or an `interface` of component
  package `P`). The filament-contract-ir
  reader (its FR-063) follows these rules; this section is its contract.
- **Producing.** A producer interns each operand node in the graph, except
  the dependency nodes below, before it writes a node that names it, writes each node-held id with operand slots
  numbered by first occurrence and the node's operand row, and writes each
  document-held id with index segments. Two derived nodes have one structural
  key exactly when they have the same `node_tag`, `semantic_form`, string
  operands and operand keys, in order, so a producer that interns by
  structural key emits each one once. For a component target of a
  `component_composition` node, an operand node that the graph does not hold
  and a direct dependency's admitted graph does is not interned: the producer
  writes its row entry as that dependency position. An operand node that
  neither the graph nor any direct dependency's admitted graph holds is
  interned in the graph. Where several direct dependencies' admitted graphs
  hold a node of that key, the row entry names the dependency whose
  `identity` is least in UTF-8 byte order, except in a
  `component_composition` node's component `subject` or `clause`, where it
  names the component's own package (the `components` entry's `package`)
  when that package's graph holds the node. A producer writes no dependency
  position for a node the importer's graph holds; a reader does not check
  this.
- **Notation.** Where this artifact writes an operand of a path as `X's
  node_id`, `X.node_id` or "the `node_id` of `X`", the structural key holds
  `X`'s key and the wire holds the operand reference that names `X` in the
  form the id's place takes: an operand slot in a node-held id, `X`'s index
  segment in a document-held id. Where this artifact says that a path holds
  "the index segment of `X`", it means that operand reference. The FR-201
  `NodeId` identity value is the structural key; FR-201 states it with nested
  operand ids because it is a value, not a wire encoding.

### Induction declarations

An admitted general induction declaration (FR-347) is a `relation` node of
semantic form `induction`. Its structural path is `relation`, `induction`,
the declared name, then the property, base, step and order function keys in
that order; its ordinal is zero. It has its own semantic type, a declaration
occurrence, and its declared name in the induction declaration namespace.
Induction names do not collide with function names. The dependencies are the
distinct referenced function nodes in ascending node-key order.

Its body uses the existing typed aggregate vocabulary: exactly four bindings
named `property`, `base`, `step`, `order`, in that order. Each binding has no
binder and its value is a reference to the corresponding function node; the
root has no temporal profile. These references use the ordinary V2 operand
encoding. The property and base are unary predicates over the same domain;
the step is a predicate with two parameters of that domain; the order is a
unary function over that domain returning Integer or an integer range. The
reader refuses a malformed body, inconsistent identity or incompatible
member signature as `invalid_semantic_graph` at the induction body. The
carrier states an obligation; it does not assert that an induction proof has
been discharged.

### Declaration-less function nodes

A `function` node with no `declaration` that a producer emits from a body (for
example the `init`, `on_event`, `on_watermark` and `on_gap` entries of a tick
monitor plan, FR-487) is a derived node (the `path` row above) and has the path
`["function", <semantic_form>, ...operands]`. Its operands are, in order, the
decimal text of the parameter count (so the segments after it split without
ambiguity into parameters, body root and optional measure), the
index segment of each parameter node in parameter order, then the index segment
of the body's root node, then the index segment of the measure's node when the
function has one: the nodes its `dependencies` list rebuilds from, taken in body
order rather than node-id order. Two such functions therefore share a `path`
exactly when they have the same parameter nodes in the same order, the same
body root and the same measure, that is the same content, and a changed
parameter type, parameter order, body or measure gives a different key. The
`ordinal` is producer-assigned as for every node, and two nodes with an equal
`package`, `path` and `ordinal` are a duplicate `node_id` (`NO-07`). A
model-owned accessor function keeps the label its owner chose (for example
`["function", "pure_function", "ix://acme/orders/Order/size"]`). The reader
recomputes none of this and refuses no path for differing from the derivation
(the identity-label rule above): the derivation is the producer's duty, so that
a plan identified by the content keys of its root and entries (FR-487) is
identified by content, and the vectors `entry-key-vectors.json` (`EK-01` to
`EK-08`) pin it. A declared helper `function` keeps its declaration path as
its key and call identity; the body it runs is covered by the key of a plan
root that calls it, through the root's call closure (FR-487), so the helper
stays a declared node.

### Function check mode

Every `function` node carries the closed member `check_mode`, `linked` or
`kernel`, which records whether the producer proved the body's definedness
obligations at check (`linked`) or left them to evaluation (`kernel`). It is
identity-bearing: it is part of the node's content and does not enter its
`path`. A declared clause is always `linked`, so an `invariant` or
`precondition` clause function carries `linked`. Replay recompiles each body
under its recorded mode. [FR-770](FR-770-carry-each-function-node-s-check-mode.md)
states the member, its reader refusals and its criteria.

### Derived request items

The deadlock-freedom item
([FR-366](../../functional/temporal/FR-366-check-deadlock-freedom.md) over a
model subject,
[FR-429](../../functional/protocol/FR-429-report-protocol-deadlocks.md) over a
protocol subject), the time-lock-freedom item
([FR-417](../../functional/temporal/FR-417-settle-time-lock-freedom.md)) and
the race-freedom item
([FR-438](../../functional/memory/FR-438-report-data-races.md)) and the
loop-invariant and loop-termination items of a `repeat` with a loop proof
([FR-171](../../functional/protocol/FR-171-evaluate-dynamic-control.md)) are
request items that the request writer derives
([FR-368](../../functional/temporal/FR-368-negotiate-temporal-model-check-items.md)).
They are not package content, so none of them has a node. `semantic_graph`
holds no node for any of them; the loop proof they come from is the `proof`
argument of the `repeat`'s control node (FR-466), not a node of the item.
They have no `node_tag`, no `semantic_form` and no derived path, and a
producer mints no `node_id` for them. This is checkable: no `semantic_form`
of any `node_tag` names a derived item kind, neither `deadlock-freedom`,
`time-lock-freedom`, `race-freedom`, `loop-invariant` and `loop-termination`
nor `deadlock_freedom`, `time_lock_freedom`, `race_freedom`, `loop_invariant`
and `loop_termination`. The closed V2
schema therefore refuses a node of such a form, and the only node a derived
item's claim names is its anchor. A string in a node's `path` is an identity
label ("Structural node identity" above) and does not make that node a node of
a derived item.

Each derived item is keyed by the triple of its `subject`, its anchor node's
`node_id` and its `item_kind`. That is the obligation identity of
[FR-368](../../functional/temporal/FR-368-negotiate-temporal-model-check-items.md)
"Request members", with the anchor in the place of a claim. The anchor node is
the `claim.node` that FR-368 "Claim and anchor of a derived or refinement
item" writes, and it is an ordinary node of the graph:

| Item | Subject | Anchor node (`claim.node`) | `node_tag`/`semantic_form` | Anchor `node_id` | `claim.occurrence` |
| --- | --- | --- | --- | --- | --- |
| `deadlock-freedom` | model subject | the `model_root` node of the one model selection the subject reads | `model`/`model_root` | `{package: <selected identity>, path: ["model", "model_root"], ordinal: 0}` ("Model root") | `generated`, 0 |
| `time-lock-freedom` | timed model subject | the same `model_root` node | `model`/`model_root` | as above | `generated`, 0 |
| `deadlock-freedom` | protocol subject | the subject's protocol clause node | `protocol`/`protocol_clause` | its declaration path, the protocol's qualified name, at the ordinal the producer gave the node | `declaration`, 0 |
| `race-freedom` | protocol subject with a weak `parallel` | the same protocol clause node | `protocol`/`protocol_clause` | as above | `declaration`, 0 |
| `loop-invariant` | protocol subject whose protocol holds a `repeat` with a non-empty `proof` | the `repeat`'s control node | `protocol`/`control` | its declaration path, `P` followed by `run` and the control names from the root control down to the `repeat` (FR-464 "Operator catalog"), at the ordinal the producer gave the node | `declaration`, 0 |
| `loop-termination` | the same, when the `repeat` has no `maximum` | the same `repeat` control node | `protocol`/`control` | as above | `declaration`, 0 |

The anchor is never embedded as an operand of a derived path, because no
derived path exists for these items. Two derived items of one subject share
an anchor and are told apart by `item_kind`: the deadlock-freedom and
time-lock-freedom items of one model subject, the deadlock-freedom and
race-freedom items of one protocol subject, and the loop-invariant and
loop-termination items of one `repeat`. The loop items of two `repeat`s of
one subject are told apart by their anchor `node_id`. Items of one kind over two
subjects with one anchor, for example two sets of initial states over one
model, share the anchor `node_id` and the `item_kind` and are told apart by
`subject`. The anchor and kind alone are therefore not a key; the triple is. No key
is derived from the package's `name` or contents for these items. A key of
that kind would be the package identity, which no item has.

A reader admits a derived item by resolving its `claim.node` by exact
`node_id` in `semantic_graph`. For a `deadlock-freedom` or `time-lock-freedom`
item over a model subject, that must be the `model`/`model_root` node of the
model selection that the subject reads. For a `deadlock-freedom` or
`race-freedom` item over a protocol subject, it must be the subject's
`protocol`/`protocol_clause` node. For a `loop-invariant` or
`loop-termination` item, it must be a `protocol`/`control` node of a `repeat`
of the subject's protocol whose `proof` is not empty and, for
`loop-termination`, that has no `maximum`. The reader also checks that
`claim.occurrence` is the occurrence FR-368 chooses: the anchor's
`declaration` occurrence at ordinal 0, else its `expression` occurrence at
ordinal 0, else its `generated` occurrence at ordinal 0. A claim node that the
graph does not hold, a node of another tag, form or subject, or a correct
node with any other occurrence is refused before consumption
([FR-331](FR-331-backend-provider-envelope.md) "Items").
Replay ([FR-364](../../functional/temporal/FR-364-replay-temporal-counterexamples.md),
[FR-433](../../functional/protocol/FR-433-replay-protocol-counterexamples.md),
[FR-438](../../functional/memory/FR-438-report-data-races.md) "Race replay")
resolves the item by the same triple: it resolves `claim.node` to the anchor
in the recompiled package and takes `subject` and `item_kind` from the request
item that the counterexample's `request_index` names. It learns which derived
item it replays from that `item_kind`, never from a node. FR-368
gives some subjects no anchor (FR-368-AC-22, FR-368-AC-24). Such a subject has
no key. The producer settles its derived items `unsupported` and writes no
request item, so nothing is left to key or replay.

## Body grammar

A node's `body` is drawn from a closed grammar of five strata, a
`probabilistic_claim` body from the claim member below, or an
`operation_contract` record body from
[FR-825](FR-825-carry-the-requirement-records-of-a-checked-package.md)'s exact
seven-binding production. No production names
itself or a higher stratum, except the claim member, whose nesting the grammar
caps at a fixed number of aggregates, and a `node_id` holds its operands as
operand segments, never as nested node ids ("Operand index segments"), so the
JSON depth of every V2 package is fixed by the schema, whatever the model's
size.

| Stratum | Productions |
| --- | --- |
| Leaf | `literal`, `reference`, `dependency_reference` |
| Group | `aggregate` whose members are each a Leaf or a `binding` whose value is a Leaf |
| Tuple | `aggregate` whose members are each a Leaf or a Group |
| Member | a Leaf, a Group, or a `binding` whose value is a Leaf, a Group or a Tuple |
| Body | a Leaf; an `application` whose `arguments` are each a Member; an `aggregate` whose members are each a Member; a `frame` body ([FR-340](FR-340-checked-package-frame-location.md)); an `abstraction_relation` body ([FR-451](FR-451-checked-package-abstraction-relation-body.md)); an `implementation_guarantee` or `component_composition` body ([FR-490](../../functional/ir-proof/FR-490-spell-and-check-an-implementation-guarantee-declaration.md), [FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md)); a `refinement` body with the closed row and target grammar of [FR-375](../../functional/analysis/FR-375-declare-model-refinement.md); an `extension_form` body, whose clause values are each a `reference` ([FR-469](FR-469-checked-package-extension-nodes.md)); or a `claim`/`probabilistic_claim` body, which is a claim member ([FR-640](FR-640-carry-probabilistic-model-declarations-in-the-checked-package.md)) |

**Probabilistic claim body.** A *claim member* is a Leaf, an `aggregate`
whose members are each a claim member, or a `binding` whose value is a Leaf
or such an aggregate. A binding's value is never a binding, no `application`
stands anywhere in a claim body, and no aggregate of the body lies inside more
than four other aggregates of it. A term outside these rules is outside the
grammar. The schema spells the cap as five aggregate definitions, one per
nesting level, the innermost being the Group stratum, so the claim member
names itself in this prose only.

**Operation-contract record body.** The `claim`/`operation_contract` form uses
only [FR-825](FR-825-carry-the-requirement-records-of-a-checked-package.md)'s
ordered record body, including its empty aggregate for an absent operation
and for an absent population maximum. Its occurrence and population ordinal
and present maximum are non-negative integer literals; its invariant is a
Boolean literal. These record-specific aggregates do not extend the generic
Group, Tuple or Member productions, and do not use the probabilistic claim
member grammar. FR-825 retains ownership of record joins, reference targets,
identity and first-refusal ordering; this grammar distinction does not admit
an `operation_contract` form on another node tag.

FR-640's claim needs the claim member because the Group, Tuple and Member
strata stop one aggregate short of its bindings. Its `form` holds an `event`
or a `measure`, which holds a `measure` or a `bound`, and a `fraction`
measure holds a `weighting`. Its `scheduler` holds a `fairness` set whose
members are aggregates of bindings. These reach four aggregates below the
body's own aggregate, so FR-640's nine bindings at their deepest have exactly
the nesting the cap admits. The grammar therefore refuses no claim body that
FR-640 defines. A body within the grammar that is not FR-640's nine bindings,
including a Leaf, a `binding` or an empty aggregate at the body root, is
refused by FR-640 rules 6 and 7 with their codes, not as `malformed_wire`.

The deepest term of a claim body is the `kind` literal of the `weighting` of
a `fraction` measure of a `compare` event of the `form`, at
`/semantic_graph/nodes/{i}/body/members/5/value/members/1/value/members/1/value/members/3/value/members/0/value`,
nineteen JSON Pointer steps below the package root. A member of that literal
is at twenty. That is where a literal member refusal lands, such as the
refusal of an exact value's non-canonical `value` spelling, which "Scalar
literal values" locates at the literal's own `value` member, not at the
literal. Reference targets reach seventeen steps at most. Three targets of
a `compare` event's measure stand there: the `from` and `until` targets of
an `accumulate`, `steps` or `elapsed` measure, and the `predicate` target
of a `fraction` measure. The `from` target, for example, is at
`.../members/5/value/members/1/value/members/1/value/members/1/value/target`.
No reader names a locus inside a claim body deeper than twenty steps.

**Integer literal operands.** The producer SHALL write an integer literal
operand of `filament.op.integer.add`, `filament.op.integer.sub`,
`filament.op.integer.mul`, `filament.op.integer.negate`, `filament.op.integer.eq` and
`filament.op.integer.ne` as an inline `literal` term `{term, type, value,
value_kind}` with `value_kind` `integer` and `type` the builtin Integer node,
and no `value`/`literal` node SHALL stand for it. A literal under a narrowing
conversion (`filament.op.numeric.narrow`), a literal in any other position, and
an operand of composite or non-integer equality SHALL be a graph child, its own
node reached by `reference`. The rule binds the producer: a reader SHALL admit
the reference form of such an operand as well, which yields a different node
identity, and SHALL NOT refuse it for that form.

Every composite subterm is its own node, reached by `reference`: an
application never stands inside another application's arguments, an
aggregate's members or a binding's value. The `state_clause`
([FR-341](FR-341-checked-package-state-clause-body.md)) and `operation_anchor`
([FR-342](FR-342-checked-package-operation-anchor-body.md)) bodies are Body
productions. A diagnostic's `details` are each a Member; a `details` term
may reference a `composite_type`/`union` or `value`/`union_value` node, and
no `details` term references a `temporal`/`formula`, `temporal`/`fairness`
or `expression`/`case` node
([FR-370](FR-370-checked-package-temporal-clause-body.md) "Placement and
profile fit"). A reader
refuses a body outside the grammar as `malformed_wire`, never as a limit,
with two exceptions, each refused `ill_typed`/`operator-ineligible` at the
misplaced application's `operator` member:

- an application of the `temporal_formula`, `temporal_fairness` or `case`
  operator class inside a diagnostic's `details` term, located at
  `/diagnostics/entries/{e}/details/{d}/operator` when the term is that
  application ([FR-370](FR-370-checked-package-temporal-clause-body.md));
- a `filament.op.control.case` application nested inside another term
  ([FR-440](FR-440-checked-package-union-and-case-nodes.md) "Case
  placement").

An application of any operator class other than `case` nested inside a
node body or inside another term is no exception: it is refused
`malformed_wire` at the nested application. This holds for every such
class, including a
`temporal_formula`, `temporal_fairness` or `temporal` application
([FR-370](FR-370-checked-package-temporal-clause-body.md) "Placement and
profile fit") and a `filament.op.state.clause` application
([FR-341](FR-341-checked-package-state-clause-body.md)). Such nesting is
expressed through references to the nodes whose body roots hold those
applications. Only an application at the body root of a node its class
does not place it in refuses `ill_typed`/`operator-ineligible` at that
node. When one body or one `details` term holds several offending
constructs, the reader reports the first one in document pre-order,
outermost first. A `details` term that is a `temporal_formula` application
with a nested `case` argument refuses at
`/diagnostics/entries/{e}/details/{d}/operator`, and a `details` aggregate
whose members are a `temporal_formula` application and then a `case`
application refuses at
`/diagnostics/entries/{e}/details/{d}/members/0/operator`.

A producer whose expression has a deeper shape emits each composite subterm
as its own node, so the grammar holds for an expression of any depth.

## Owner member schema

`schema.json` gives `NodeBase` the optional property
`owner`, `{"$ref": "#/$defs/NodeOwner"}`, where `NodeOwner` is
`{"oneOf": [SourceOwner, ModelOwner, ModelRootOwner]}` over these closed
owner definitions. `ModelRootOwner` is `{kind: "model_root", identity,
}` and its `identity` is that of a supplied domain package.
The node definition carries one
further rule, `OwnerPresenceRule`, in its `allOf`. A node is
**structural** for this rule when it is not a node of a recursion group and its `body.term` is not `application` (an application
stands only at a body root, so this is "its body holds no application"). This
includes a `correspondence`/`abstraction_relation` node, which the derived-shape
semantic checks exclude, but the rule never asks it for an `owner`: `DeclarationTagRules`
forbids `declaration` on every `correspondence` node and the form is in
neither model-owned row, so it falls in the last row and carries none.

| Node | `owner` |
| --- | --- |
| structural, carries `declaration` | required, `SourceOwner` |
| structural, no `declaration`, `node_tag`/`semantic_form` `scalar_type`/`dimension_equivalence` | required, `SourceOwner` |
| structural, no `declaration`, `node_tag`/`semantic_form` `model`/`model_root` | required, `ModelRootOwner` |
| structural, no `declaration`, `node_tag`/`semantic_form` `scalar_type`/`dimension`, `scalar_type`/`unit`, `model`/`object_type`, `model`/`record_value_type`, `model`/`tuple_value_type`, `model`/`event_type`, `model`/`variant_type`, `model`/`state_machine`, `model`/`process`, `model`/`persistence_interface`, `model`/`systems_interface`, `relation`/`relationship` or `relation`/`population` | required, `ModelOwner` |
| structural, no `declaration`, `node_tag` `function` | required, `ModelOwner` |
| every other node | absent |

A node that breaks the rule, or whose `owner` is a `DefinitionOwner`, has a
member outside its owner's closed definition, a `ModelOwner` carrying
`version`, or a `ModelRootOwner` carrying an extra member, fails the schema,
and a reader refuses it `malformed_wire` at
`/semantic_graph/nodes/{i}/owner`, or at `/semantic_graph/nodes/{i}` when a
required `owner` is absent (FR-322-AC-51).

## Source-declared object types

A native `object` declaration (FR-610) is emitted with the node forms a
domain-package object type uses; no node kind is added for it. What tells the
two apart is the owner and the `declaration`, never the node's position or a
display name:

1. **Object type node.** A source-declared object type is one
   `model`/`object_type` node that carries a `declaration`
   `{qualified_name: [<type name>]}` and the declaring unit's `SourceOwner`
   (the owner-presence row "structural, carries `declaration`"). It is
   self-typed. Its body is an `aggregate` of one binding per field of the
   type's effective view, inherited fields first (in `extends` order, each
   supertype's fields in its own binding order) and then its own fields in
   source order; each binding is written exactly as a declared record's field
   binding (the field name bound to a reference to the field's type node, an
   optional field with its `optional` group), and a type with no field has
   `aggregate{[]}`. Its `dependencies` are the type nodes its bindings
   reference, ascending. It has one `declaration` occurrence. Its node id is a
   declared node's structural id `{package, [<type name>], ordinal}`, so a
   change to a field, operation or population leaves it unchanged and a
   rename changes it.
2. **Member resolution.** A `field` member whose declaring node is a
   source-declared object type resolves to the binding of its name in that
   node's body; the member's type is the binding's type node. A name no
   binding carries refuses `missing_declaration`/`missing-name` at the
   member. No domain package document is read for it.
3. **Anchors and frames.** A `state`/`operation_anchor` (FR-342) and a frame
   entry (FR-340) whose `context` or declaring node is a source-declared object
   type name a member of the source declaration. They are not resolved against
   a domain document; the producer's source-object identity rows (FR-610
   "Identity rows") supply the operation set a reader checks them against.
4. **Population reference.** A source-declared population that a checked node
   names is one `relation`/`population` node carrying a `declaration`
   `{qualified_name: [<population name>]}` and the unit's `SourceOwner`, keyed
   as a declared node. This is the one `relation` node that carries a
   `declaration`: `DeclarationTagRules` exempts `relation`/`population` and no
   other `relation` form, so a `relation`/`relationship` node with a
   `declaration` still fails the schema.
5. **Clause functions.** A clause function of a source-declared operation
   carries the unit's `SourceOwner` and a `declaration` distinct for every
   clause function of the package: `[<type>, <operation>, "precondition",
   <label>]` for an authored precondition, `[<type>, <operation>,
   "effective_precondition"]` for an effective precondition, `[<type>,
   <operation>, "body"]` for a body and `[<type>, <operation>, "reward",
   <reward name>]` for the clause function of a reward (FR-640), with that name as its id path, ordinal
   `0` and one `declaration` occurrence. On the source route, a dispatch
   candidate with an effective precondition declares its own
   `effective_precondition` clause function, `[<type>, <operation>,
   "effective_precondition"]`, even where only one authored precondition clause
   contributes. Every segment meets the identifier
   rule `[A-Za-z_][A-Za-z0-9_]*`, so the one-holder-per-qualified-name rule
   admits sibling clause functions with no change. The owner-presence row for
   a clause function with no `declaration` (`ModelOwner`) is unchanged.
6. **Operation effects.** An FR-496 `operation_effects` row of a
   source-declared declaring node keeps `document` a string and holds the
   declaring node's `SourceOwner` `identity` in it, so the `(document,
   declaring, operation)` sort is unchanged; `declaring` is the source-declared
   node; `provenance.origin` is `source_declaration_operation_frame` (a model
   row keeps `model_document_operation_frame`); and `provenance.member` is the
   source identity `<type>::<operation>`. A reader joins such a row through the
   declaring node's `SourceOwner` and identity row and checks `effect` against
   the source frame.
7. **Dispatch tables.** An FR-494 dispatch-table row whose receiver context
   and candidate declaring types are source-declared nodes is admitted; the
   reader joins the context and each candidate's declaring family through the
   nodes' `SourceOwner` and identity rows, not through a selected model row.
   Each candidate's `selection_key` is the FR-150 `EffectiveId` over the
   candidate's **source declaration key** (FR-610 "Declaration keys"):
   `{owner_effective_type: null, original: {package: I, node:
   "ix://I/<type>"}}`, `I` the `identity` of the candidate node's
   `SourceOwner` and `<type>` its qualified name, so FR-322-AC-290's rule that
   the key is the producer's exact `EffectiveId` holds for a source candidate
   with no name inference: the reader recomputes the key from the node and
   compares it (FR-788).
8. **Clock places.** A `timed_model` root whose `model` is a source-declared
   object type node is a **source timed model**. Each `resolved_path` row of
   its `clock_place` nodes joins through source rows, never through a
   selected model declaration, in two stages (FR-789). The strict read
   checks what the package alone shows: the source declaration key spelling
   of every `declaring_type` and member identity, the row chain, a data
   field's row against the field's binding in its declaring node's body, the
   `slot` rows and the `Clock` terminal. The identity-row join, run after the
   strict read over the producer's identity rows (FR-610 "Identity rows"),
   checks what only a member list shows: a clock member's entry, presence,
   rendered type and collection bounds in the identity row of its object
   type or native record, and a `tuple` or `union` row against the identity
   row of its native tuple or union. Each refusal of either stage is
   `invalid_package`/`malformed-clock-place` at the row.
9. **Operation bodies.** When present, the `operation_bodies` carrier holds one
   closed `{document, declaring, operation, body}` row per operation member of
   every source-declared `object_type` node, with
   `document` the node's `SourceOwner` `identity`, as for `operation_effects`
   (item 6). The operation has a body exactly when the package holds a
   `function` node with that `SourceOwner` and the `declaration` `[<type>,
   <operation>, "body"]` of item 5, and the row's `body` names that node
   (FR-790). The strict read joins each dispatch candidate to its row; the
   identity-row join checks the carrier's coverage against the `operations`
   each source type's identity row lists (FR-610 "Identity rows").
10. **Operation results.** The sole wire owner of `result` is the
    `operations` entry of the declaring source object's identity row
    ([FR-610](../../functional/type-model/FR-610-declare-object-types-in-native-source.md),
    "Identity rows"). A data result names an admitted type node. A clock
    result uses FR-610's clock entry. When existing checked evidence or the
    authenticated original source acquisition supplies the signature of the
    same operation, the identity-row join SHALL compare every present
    `result` to that signature, with or without a body row or operation
    anchor. An explicit `null` must agree with the absence of a return. A
    result entry must agree with the exact type and presence, including the
    enclosing shape of a clock entry. A contradiction refuses at the
    identity entry's `result` member. The FR-610 recovery rules apply only
    when that member is omitted. Omitting `operation_bodies` leaves the
    result fact and the operation's census membership with the declaring
    identity entry.

**Identity against a domain declaration.** A source-declared object type is
identified by its `SourceOwner` and qualified name; a domain-package object
type by its `ModelOwner` (the domain package identity and the IR node
identity) with no `declaration`. The two never compare equal and never stand
for one another, even when the source name equals the last segment of a
model declaration's identity. The owner join keeps them apart: a
`model`/`object_type` node carrying a `declaration` and a `ModelOwner`, or
carrying a `SourceOwner` and no `declaration`, fails the schema and is
`malformed_wire` at its `owner` (FR-322-AC-51); a source-declared node whose
`SourceOwner` joins no `lock.sources` entry is
`missing_declaration`/`missing-selection` at its `node_id`; and two nodes
with one `node_id` are refused as any duplicate id is. FR-610's acceptance
criteria and TC-1441 test these rules.

## Model-owned members

A `model_member` is resolved in four steps. Step 1 runs before graph
admission. Steps 2 to 4 run at the application's `operator-ineligible`
check, and their refusals take that check's place in the refusal order.
Steps 1 and 2 also serve the `conforming_reference` and `conforming_upcast`
constraints ("Reference conformance" below).

1. **Selection evidence.** After strict syntax and member validation and
   before graph admission, the reader admits the document of each
   `model_root` node, in node order, under FR-154's admission checks in
   FR-154's order: the caller supplies a
   document under the root's identity, else `missing_import`/`missing-selection`;
   and the document's own identity equals the root's, else
   `invalid_model_binding`/`wrong-model-selection`. The reader then reads the
   document's declarations under FR-154 and normalizes them under the
   `filament.model.complete/v1` rules. The selected document is an FCD semantic IR
   2.0.0 domain package (FR-154 step 3; filament-core-data FR-091 and FR-095):
   `contractVersion`, `package`, `constructs`, `types`, `populations`,
   `dimensions` and `units`, each type carrying its
   `fields`, `operations`, `supertypes` and `relationships`, each population its
   members of "Population references" ("Owner join"; filament-core-data FR-141),
   and each dimension and unit node the members filament-core-data FR-146
   states (`dimensions` and `units` may be absent, which is the empty list).
   A field typed `ix://filament/native/Clock` is a clock field of its owning type
   (FR-154). A relationship's IR
   node identity is FCD's, `ix://<org>/<name>/relationship/<Name>-<verb>-<Target>`,
   and it is declared in its source type's `relationships` with `sourceEnd` and
   `targetEnd`. The declarations steps 2 to 4 read are a derived view of that
   document, which holds no member the document does not: the
   published `domain-package-acme-orders.json` is the document and `domain_package`
   in `model-member-type-vectors.json` is that view; likewise
   `domain-package-acme-shapes.json` is the document and `domain_package` in
   `model-tuple-union-vectors.json` its view (FR-322-AC-151). A
   selected document is named by its identity alone: the `model_root` node of
   a published fixture names the document (the
   published `acme/orders` and `acme/shapes` fixtures alike). Admission is as
   FR-322-AC-32 states. The read's refusal is the first refusal
   in FR-154's report order, with its own code, cause and loci, at stage
   `package_read`. The caller supplies `ModelNormalizationLimitsV1` among the
   reader's limits, and an exhausted one is the read's `incomplete` result.
2. **Declaration lookup.** A declaring node carries its `ModelOwner` as
   `owner`, and the owner join has already joined that owner
   to a `model_root` node. The declaration `T` is the one that the
   admitted document of the selection whose `identity` equals the owner's
   `identity` declares under the IR node identity equal to the owner's
   `node`, and of the kind the node's `node_tag`/`semantic_form` names: an
   object type with no `interfaceFeatures` for `model`/`object_type`, a
   record value type of FR-208's `filament.meaning.model.record-value-type/v1`
   for `model`/`record_value_type`, a tuple value type of FR-208's
   `filament.meaning.model.tuple-value-type/v1` for `model`/`tuple_value_type`, an
   event type of FR-208's
   `filament.meaning.model.event-type/v1` for `model`/`event_type`, a variant type of
   FR-208's `filament.meaning.model.variant-type/v1`, with or without case
   payloads, for `model`/`variant_type`, a
   state machine of FR-208's `filament.meaning.model.state-machine/v1` for
   `model`/`state_machine`, a process of FR-208's
   `filament.meaning.model.process/v1` for `model`/`process`, a persistence
   interface of FR-208's `filament.meaning.model.persistence-interface/v1` for
   `model`/`persistence_interface`, an object type with `interfaceFeatures` for
   `model`/`systems_interface`, a relationship for `relation`/`relationship` and
   a population of FR-208's `filament.meaning.model.population/v1` for
   `relation`/`population` ("Population references").
   A process and a state machine declare fields, supertypes of their own meaning
   and operations, so step 3 resolves their members as it does an object
   type's. FR-321 admits one selection
   per `identity` and a document declares each IR node identity once, so at
   most one declaration matches. The owner join
   has already found `T` for every model declaration node, so step 2 has no
   refusal of its own: a declaring node whose owner names no declaration of
   its kind was refused `missing_declaration`/`missing-selection` there. A node that carries a
   `declaration` carries a `SourceOwner` (the V2 schema refuses a
   `ModelOwner` on it), so it is not a model declaration node and has no
   `T`. A member whose declaring node is a source-declared object type (a
   `model`/`object_type` node carrying a `declaration`) is not resolved by
   these steps; "Source-declared object types" below resolves it from the
   package alone.
3. **Resolution.** The member resolves among the effective members of `T`
   that name resolution exposes: `T`'s own and those inherited along its
   declared supertypes, less every member a redefinition hides and every
   redefining member of a less derived owner that phase 4 hides
   (`filament.model.complete/v1` phases 3 and 4). A field or an operation
   redefines exactly the member its `redefines` member names (FR-154), so
   an operation redefinition hides the operation it names as a field
   redefinition hides a field. A member that only shares an inherited
   member's name hides nothing. A `field` member considers the
   field members and an `operation` member the operation members. A member
   matches when the last `/` segment of its IR node identity equals `name`,
   byte for byte. A `position` member of a `model`/`tuple_value_type` node
   resolves among the positions of `T` and matches when its `position`
   equals the zero-based index `i` of a position of `T`, whose identity is
   `<T's node identity>/p<i>` ("Tuple value types and payload-bearing variant
   types"); positions have no names, so there is no ambiguity, and a
   `position` at or above the number of positions of `T` matches none.
   Exactly one match resolves the member; two or more refuse
   `ambiguous_declaration`/`ambiguous-name`, including a supertype's
   operation and a subtype's operation of one name with no `redefines`
   between them, which FR-150's effective view
   re-raises at this member; none refuses `ill_typed`/`operator-ineligible`.
4. **Member type.** A field member's type is derived from its `typeRef`, its
   multiplicity and its presence; an operation member's type is derived from
   its result's `typeRef` and multiplicity, and each parameter's type from
   the parameter's `typeRef`, multiplicity and presence (FR-154 "Operation
   parameter presence"). The element type comes from the declared type:

   | Declared type | Element type | Node |
   | --- | --- | --- |
   | `ix://filament/native/Boolean` | `Boolean` | `scalar_type`/`boolean` |
   | `ix://filament/native/Integer` | `Integer` | `scalar_type`/`integer` |
   | `ix://filament/native/String` | `String`, a native with no text profile; it is not `Text` and has no `Text` bounds, profile or leaf | `scalar_type`/`string` |
   | `ix://filament/native/UUID` | `UUID`, compared by its canonical payload under FR-149's UUID row; no ordering | `scalar_type`/`uuid` |
   | `ix://filament/native/Timestamp` | `Timestamp`, compared by its canonical payload under FR-149's Timestamp row; no ordering and no arithmetic | `scalar_type`/`timestamp` |
   | `ix://filament/native/Bytes` | `Bytes`, an octet sequence of any length (the empty sequence included), compared by its canonical payload under FR-149's Bytes row; operations `length` and `concat`, no ordering and no other arithmetic | `scalar_type`/`bytes` |
   | `ix://filament/native/JsonObject` | `JsonObject`, a JSON value of any kind (object, array, string, number, boolean or `null`), compared by its canonical payload under FR-149's JsonObject row; opaque: equality only, no member access, no ordering and no arithmetic | `scalar_type`/`json_object` |
   | `ix://filament/native/Duration` | `Duration`, an amount of elapsed time: the type `Quantity<s>` where `s` is the unit named `s` that the member resolves, and `s` is the 1-second unit of its own owner's `Time`. A member declared by a selected package resolves the unit `s` that its own selection declares (`ix://filament/unit/<p>/s`, `<p>` that selection's identity), and only when that selection declares no `s` the unit `s` the unit of compilation declares; a member declared by the unit of compilation resolves the unit `s` the unit of compilation declares (`ix://filament/unit/s`). A source `s` and a package `s` are two distinct units (FR-142), so a unit of compilation and a package that both declare `s` never make a `Duration` ambiguous. The resolved `s` SHALL be typed by a base dimension whose declared name is `Time` and that its own owner declares (the unit of compilation's `Time` for a source `s`, the selection's `Time` for a package `s`, never another owner's `Time` of the same name), and SHALL have exact scale 1 and offset 0 to the root unit of that dimension: the root unit itself, or a unit whose composed edges to the root have scale 1 and offset 0. A `Duration` member and a `Quantity<s>` member have one type, with the exact rational magnitude in seconds that "Scalar literal values" spells; a quantity in another unit of `Time` reaches `Duration` only through FR-142's explicit conversion to `s`. If no `s` is resolved the member refuses `missing_declaration`/`missing-name`; if the resolved `s` is typed by a dimension that is not such a base dimension named `Time`, or has a scale other than 1 or an offset other than 0 to the root, the member has no type and the application refuses `ill_typed`/`operator-ineligible` | the `scalar_type`/`unit` node of the resolved `s` (family `quantity`); no node is introduced |
   | `ix://filament/native/Float32` | `Float32`, an IEEE binary32 value (FR-148); a field names no rounding mode, so the type is strict `exact`; a field value is compared by `=` under numeric equality (FR-149) and by its bits in a collection (FR-144) | `scalar_type`/`float32` |
   | `ix://filament/native/Float64` | `Float64`, an IEEE binary64 value (FR-148), with the same rules as `Float32` | `scalar_type`/`float64` |
   | `ix://filament/native/Clock`, an alias of it, or a value type bound to it by `target` (FR-154 "Value types bound to a native by `target`"), on a field, an operation parameter or an operation result, or as a tuple position or variant payload ("Clock positions and payloads"), with FR-154's clock member shape (presence `optional`, or a result of multiplicity `{0, 1}`, is `Option<Clock>`) | `Clock`, the clock type of FR-415: a clock field is one clock per object of its owning type (and per record or tuple path that holds it), holds no data value, is read only as the clock operand of an atomic clock constraint (in a guard or a time invariant) and is written only by a reset (FR-415); a clock parameter or result is a clock place passed or returned by place (FR-415 "Clock places") | none: no node stands for a clock. This artifact carries no clock constraint, reset or timed-model member; the checker reads a clock operand there by (declaring node, field path) and records the timed model (FR-415, FSL FR-230). An operation member whose parameter or result is a clock member has that member's type from the row and no node for the parameter or result; the operation's other members are typed as usual. A record value type with a clock field has the `model`/`record_value_type` node of its data fields only, and its clock fields are read by (declaring node, field name) as an object type's are. The multiplicity table below applies to a clock member: `{0, 3, true, false}` makes it a `Sequence<Clock>[0, 3]`, and a `sequence` or `map` type whose `items` or `values` is `Clock` is a `Sequence<Clock>` or `Map<K, Clock>`, `K` the map's scalar `keys` type, with the map's `bound` (FR-415 "Clock collections", FR-154 "Map types"). A clock collection whose element holds data (a `Sequence<Timer>`) is typed by the `composite_type` node of its kind over the element's **data part** node, the `record_value_type` node that lists the data fields only, with the `collection_bounds` node of its bounds when it has them; a clock collection whose element holds no data (a `Set<Clock>`, a `Bag<Clock>`, a `Sequence<Option<Clock>>`) has no node, and the timed model records its kind, bounds and key domain with the clock place, so that the shape reads (`size`, `present`, an index or key being in range) are recorded data predicates of the timed model and read no clock. A `field` application whose member resolves to a clock field or a clock collection in any other position, a value position, refuses `invalid_timed_model`/`clock-read-outside-constraint` |
   | a value type (FR-208 `filament.meaning.model.value-type/v1`) of the same domain package bound as `Int[lo, hi]`, `lo <= hi`, as TC-196's `Count` and `Small` and TC-197's `Count` are | `Int[lo, hi]` | `bounded_domain`/`integer_range` with bounds `lo` and `hi` over the `Integer` node |
   | a value type of the same domain package bound as `Text[min, max; profile]`, `0 <= min <= max`, with `profile` one of FR-141's `unicode-scalars`, `nfc`, `nfd`, `nfkc`, `nfkd` and `binary-utf8` | `Text[min, max; profile]`, whose length, bounds and comparison are FR-141's under `profile` | `bounded_domain`/`text_bounds` with bounds `min` and `max` and `text_profile` `profile` over the `scalar_type`/`text` node |
   | a Rational value type of the same domain package (FR-154 "Rational value types") with bounds `n1`, `n2`, `d1`, `d2` and no `unit`, directly or through an alias | `Rational[n1, n2; d1, d2]`, the rationals in lowest terms whose numerator is in `[n1, n2]` and whose positive denominator is in `[d1, d2]`, with FR-149's equality, ordering and conversions | `bounded_domain`/`rational_range` over the `scalar_type`/`rational` node, whose body is the bindings `numerator_min` `n1`, `numerator_max` `n2`, `denominator_min` `d1` and `denominator_max` `d2`, in that order, each an `integer` literal; two value types of equal bounds name one node |
   | a Rational value type of the same domain package with bounds `n1`, `n2`, `d1`, `d2` and `unit` `ix://filament/unit/<name>`, directly or through an alias | `Quantity<u, Rational[n1, n2; d1, d2]>`, `u` the unit that `<name>` resolves as the `Quantity<u>` row below resolves it, a carried quantity of FR-142 "Carried quantity" with mode `exact`; a `unit` that names no unit of the checked package refuses `missing_declaration`/`missing-name` at the value type node and `TypeDefinition.unit` | the `scalar_type`/`carried_quantity` node ("Derived type forms and forwarding") whose `unit` is `u`'s node, whose `carrier` is the `rational_range` node of the row above and whose `rounding` is `exact`; two value types of equal bounds and equal unit name one node, and equal bounds with different units, or with and without a unit, name different nodes |
   | a **decimal subject** of the same domain package: a field, an operation parameter or result, a tuple position or a variant case payload whose filament-core-data FR-144 resolution walk reaches decimal and passes the walk's one decimal policy `decimal: {precision: p, scale: s}`. The policy sits on a value type whose `scalar` is `decimal`, on an alias whose `target` chain ends at `ix://filament/native/Decimal`, or on a field, operation parameter or operation `returns` itself typed `ix://filament/native/Decimal`. A tuple position or variant case payload carries no policy (filament-core-data closes their member lists), so it is a decimal subject only through a `typeRef` naming such a value type or alias | `Decimal[lo, hi; s, s; exact]` (FR-140). Before bounds, `lo` is `-(10^p - 1)` and `hi` is `10^p - 1`. Every `min`, `max`, `exclusiveMin` and `exclusiveMax` that applies to a node of the walk narrows its side, shifted exactly to scale `s`: `min m` gives `m × 10^s`, `exclusiveMin e` gives `e × 10^s + 1`, `max M` gives `M × 10^s`, `exclusiveMax E` gives `E × 10^s - 1`, and the tighter bound wins. The mode is strict `exact`, the mode FR-140 gives a semantic form that omits one. FSL FR-056 "Decimal value types" reads the subject and refuses a walk whose bounds give `lo > hi` | the `bounded_domain`/`decimal_range` node over the `scalar_type`/`decimal` node with coefficient bounds `lo` and `hi`, `scale_min` `s`, `scale_max` `s` and rounding `exact`. It is the node the source form `Decimal[lo, hi; s, s; exact]` names, so two decimal subjects of equal bounds and scale, and a source form of the same numbers, name one node |
   | a record value type `R` of the same domain package, admitted under FR-208 | `R`, a value with no object identity | the self-typed `model`/`record_value_type` declaration node owned by `R`; no `composite_type`/`reference` is introduced |
   | a tuple value type `P` of the same domain package, admitted under FR-208 | `P`, an identity-free ordered product of the types of its positions `p0` to `pN-1` | the self-typed `model`/`tuple_value_type` declaration node owned by `P`; no `composite_type`/`tuple` and no `composite_type`/`reference` is introduced |
   | a variant type `V` of the same domain package, admitted under FR-208, none of whose cases carries a `payloadType` | `V`, an unordered enumeration whose cases are the case names of `V` | the self-typed `model`/`variant_type` declaration node owned by `V`, family `enum`; no `composite_type`/`reference` and no unit-owned `scalar_type`/`enum` node is introduced |
   | a variant type `V` of the same domain package, admitted under FR-208, at least one of whose cases carries a resolving `payloadType` | `V`, a union whose members are the cases of `V` in ascending UTF-8 byte order of case name, a case with a `payloadType` being a member of one payload position and a case without one a nullary member | the same self-typed `model`/`variant_type` declaration node owned by `V`, family `union` ("Tuple value types and payload-bearing variant types"); no `composite_type`/`union` node is introduced |
   | `ix://filament/unit/<name>`, naming either a unit the unit of compilation declares, by its qualified declaration name with its segments joined by `/` and never a dimension segment (`unit ms : Time` is `ix://filament/unit/ms`), or a unit an admitted domain package declares, by its FCD identity's package identity and `name` (`ms` in the `units` of `acme/rpc`, FCD identity `ix://acme/rpc/unit/ms`, is `ix://filament/unit/acme/rpc/ms`) | `Quantity<u>`, the type of a quantity in unit `u`, whether the unit of compilation or an admitted domain package declares `u` | the `scalar_type`/`unit` node of `u` (family `quantity`); no node is introduced, and a `min` or `max` constraint on the unit (FR-154 "Unit bounds") leaves an unbounded use typed by this node; a checked-package type position that must preserve the bounded form uses `scalar_type`/`bounded_quantity` with the same unit and exact inclusive bounds |
   | a `reference` type whose `target` is `ix://filament/native/Clock`, an alias of it or a value type bound to it by `target` | `Reference<Clock>`, a data value naming one clock place (FR-415 "Clock places"); compared by place, never by clock value | the package's one `scalar_type`/`clock_reference` node, family `clock_reference`, shared by `Reference<Clock>` and `Reference<A>` for an alias `A` ([FR-829](FR-829-carry-a-clock-place-reference-as-a-place-id-term.md)); no node stands for the clock itself. `ref(p)` is the `filament.op.clock_reference.ref` application over the place's `clock_place` template, owner term and slot terms (FR-829), `deref` is read by the checker over it, and the state key holds the place id (FR-415 "Clock places") |
   | an option value type `Q` of the same domain package (FR-154 "Option value types"), whose `inner` names the type `T` | `Option<T>`, where `T` is the element type this table gives `inner` (the unit, native, value type, record, tuple, variant or object type row, `[1, 1]`); a field of `Q` with presence `required` and a field of `T` with presence `optional`, each with multiplicity `[1, 1]`, are the same type, and the multiplicity then applies to `Q` as to any element type (`Sequence<Option<T>>[0, 3]`) | the `composite_type`/`option` node over the node of `T`, the node presence `optional` gives, so the two spellings share one node; intake refused `Option<Option<T>>` and an option value type over `Clock` (FR-154-AC-40; an optional clock place is the presence spelling, FR-415), so the node never wraps an option node |
   | a `map` type `M` of the same domain package (FR-154 "Map types"), with `keys` naming `K`, `values` naming `V` and `bound` `{lower: l, upper: u}` | `Map<K, V>[l, u]`, `K` and `V` the element types this table gives `keys` and `values`, `K` a scalar key type, except that a native `Text` key (no bounds, no profile) is `Text` keyed as FR-144 states and typed by the `scalar_type`/`text` node; a `bound` `{lower: 0}` (no `upper`; FR-154 refuses a lower above `0` with no `upper`) gives `Map<K, V>`, with no maximum | the `bounded_domain`/`collection_bounds` node with bounds `l` and `u` over the `composite_type`/`map` node of `K`'s and `V`'s nodes ("Derived type forms and forwarding"); a `bound` `{lower: 0}` gives that `composite_type`/`map` node alone. A clock-bearing `V` makes `M` a clock collection typed by the `Clock` row's clock-collection rule, whose timed model records the map's key type, bound and key domain. The bound is the map type's own, read from `bound`; the multiplicity below then applies to `M` as to any element type (`Sequence<Map<K, V>[l, u]>` for `{0, 3, true, false}`) |
   | an object type `O` of the same domain package | `Reference<O>` | `composite_type`/`reference` over `O`'s model declaration node |


   A value type (FR-208 `filament.meaning.model.value-type/v1`) bound to a
   native by `target` `ix://filament/native/<Name>` (FR-154 "Value types
   bound to a native by `target`") takes the row of that native, exactly as
   an alias whose `target` is the native does: `Boolean`, `Integer`,
   `String`, `UUID`, `Timestamp`, `Bytes`, `JsonObject`, `Duration`,
   `Float32` and `Float64` give that native's element type and node, and the
   value type introduces no node of its own; `Clock` gives the `Clock` row;
   `Text`, `Rational` and `Decimal` give no element type, as the bare natives
   do ("A declared type outside the table"), because a `target` carries no
   bounds and no profile. A model therefore has two spellings of a named
   native, the alias and the `target`-bound value type, and both mean the
   one native type. A value type bound by `scalar` and constraints takes the
   bounded rows above, and a `target` never adds a bound. Decimal is typed
   only through a decimal policy (the decimal subject row above), and
   filament-core-data FR-144 admits a policy only on a field, an operation
   parameter, a type of kind `alias` or a value type whose `scalar` is
   `decimal`. A `target`-bound Decimal value type carries none, and a
   decimal walk does not pass through it. It therefore keeps no type, while
   an alias of `ix://filament/native/Decimal` that carries a policy is a
   decimal subject. An alias of `Decimal`, or a member typed by it, whose
   walk passes no policy is refused by the semantic-IR validator
   (`DECIMAL_POLICY_MISSING`) before this reader runs.
   The multiplicity `{lower, upper, ordered, unique}` then gives the type.
   `[1, 1]` gives the element type `E`. Any other finite `[l, u]` gives
   `K<E>[l, u]`, the `bounded_domain`/`collection_bounds` node with bounds
   `l` and `u` over the `composite_type` node of form `K` over `E`'s node.
   `[0, unbounded]` gives `K<E>`, the `composite_type` node of form `K` over
   `E`'s node, with no `collection_bounds` node. `K` is `set` (unordered,
   unique), `bag` (unordered, not unique), `sequence` (ordered, not unique)
   or `ordered_set` (ordered, unique). A lower bound of `0` makes an empty
   collection legal, and a presence of `optional` makes a field or an
   operation parameter optional (`filament.model.complete/v1` Presence row),
   so `[0, 1]` gives `K<E>[0, 1]` and a field or parameter whose presence is
   `optional` has `Option<X>`, the
   `composite_type`/`option` node over the node of the type `X` the
   multiplicity gives. The unit graph of the checked package holds the
   dimensions and units the unit of compilation declares and those of every
   admitted domain package (FR-154). Each dimension and unit an admitted
   domain package declares is one checked-package node: a
   `scalar_type`/`dimension` or `scalar_type`/`unit` node that carries no
   `declaration` and carries as `owner` the `ModelOwner` `{kind: "model",
   identity, node}` of its selection, `identity` the selection's identity and
   `node` its FCD identity (`ix://acme/rpc/unit/ms`). Its `node_id.path` is
   `[node_tag, semantic_form, <FCD identity>]`, the rule of every node without a
   `declaration` (`["scalar_type", "unit", "ix://acme/rpc/unit/ms"]`, and
   `["scalar_type", "dimension", "ix://acme/rpc/dimension/Time"]` for a dimension), and its body is
   `{term: aggregate, members: []}`; its values are read from the selected document.
   The node carries no `declaration`, under
   the `ModelOwner` exception of the `declaration` rule. Its `node_id` stays
   distinct from a source unit `ms`'s (a different `package` and `path`), whose `declaration` carries the same
   `qualified_name` under a `SourceOwner`; a dimension's `base` and `terms` are
   its FCD `base` flag and terms, and a unit's `dimension`, `target`, `scale` and
   `offset` are its FCD `dimension`, `target`, `scale` and
   `offset`, each read from the document and resolved to those nodes (a source dimension and unit
   hold them as `base`, `terms`, `dimension_node_id`, `target_unit_node_id`, `scale` and `offset` in their bodies). A source dimension node is self-typed, and its `node_id` remains its declaration-path identity: `base` is not a path operand and does not change or derive that identity. It depends exactly on the dimension nodes of its terms; a unit node's
   `semantic_type` is its dimension node and it depends exactly on that node
   and its non-null target. A `typeRef` `ix://filament/unit/<p>/<name>` whose
   leading segments `<p>` equal the identity of a `model_root` owner
   names that package's unit `name`; any other `typeRef` names a source unit by
   its qualified declaration name. A `typeRef` that names both a source unit
   and a package unit refuses `ambiguous_declaration`/`ambiguous-name`. A
   source names a package unit as `M::ms` through the row's model alias
   (`Quantity<M::ms>` after `model M = "acme/rpc"`) and a package dimension
   as `M::name` (FR-142 "Namespaces"). Each package dimension is its own node under its
   selection's `ModelOwner`, so two packages that each declare a dimension
   `Time` hold two nodes with distinct `node_id`s; a source dimension term or unit
   dimension that names one lowers to that node's `node_id` as `terms` entry or
   `dimension_node_id`, and the qualified spelling leaves no other trace in the
   package.

   A dimension equivalence (FR-142 "Dimension equivalence", the source
   declaration `dimension R::Time ~ F::Time by 1 R::s = 1000 F::ms;`) is one `scalar_type`/
   `dimension_equivalence` node, appended to the unit graph beside the
   dimension nodes and never changing one: the nodes it relates keep their
   `node_id`s. It is self-typed and carries no `declaration`. It carries the
   `SourceOwner` of the source that declares it, and its
   `body` is the closed `{term: "dimension_equivalence", dimension_node_ids, root_scale}`, where `dimension_node_ids` lists the two
   related dimension operands, distinct and in ascending node-id order. An
   operand is a *local operand*, a `NodeRef` (`{package, path, ordinal}`) of a
   `scalar_type`/`dimension` node of the importing graph, whose `package` is the
   importing package's name, or a *package operand*, a `PackageNodeRef`
   `{package, node}` (the `dependency_reference` pair without its `term`)
   naming a `scalar_type`/`dimension` node of a direct dependency, `package` that
   dependency's `name` and `node` the dimension's `DeclaredNodeId` in that
   dependency's admitted package. A package operand is resolved only by lookup in
   the named dependency's admitted package and never minted into the importing
   graph: the importing graph holds no node for it, the equivalence node's
   `dependencies` list only its local operands, and a foreign dimension is
   named only as a package operand, never by a `NodeRef` (a `NodeRef` whose
   `package` is not the importing package's name is *self-minted*). The two
   operands of one equivalence may be of different packages (a consistent
   multi-package graph; the order compares the resolved node id's `package`, then
   `path` element by element, then `ordinal`). A reader checks the operands in
   listed order, at step 7 of the first-refusal order beside the `dependency_reference` checks and before the pair rules below: an operand's `package` absent
   from the importing package's direct `dependency_selections` (a package in the
   derived closure only, a package in no selection or the importing package
   itself) refuses `missing_declaration`/`missing-selection` at the operand's
   `package` member; a `node` that names no node of the dependency's admitted
   package refuses `missing_declaration`/`missing-name` at the operand's `node`
   member; a local operand that names no node of the graph, names a node that is
   not a `scalar_type`/`dimension` node, a package operand naming such a node,
   or a self-minted `NodeRef` refuses `invalid_semantic_graph` at the operand.
   Each operand's pointer is `/semantic_graph/nodes/{i}/body/dimension_node_ids/{k}`
   (`k` the operand's position), with `/package` or `/node` appended for the
   first two. These codes are the existing selection and name codes of
   `dependency_reference`; no code is new (`invalid_model_binding` does not
   apply: no model document is bound). `root_scale` is the exact positive rational (`numerator`, `denominator`
   decimal strings, reduced, the numerator at least 1) for which one canonical
   root of the first listed node equals `root_scale` canonical roots of the
   second (the root ratio FR-142 "Dimension equivalence" reduces the `by`
   clause to; a declaration written in the other node order stores the
   reciprocal), so `R::Time ~ F::Time by 1 R::s = 1000 F::ms` and
   `F::Time ~ R::Time by 1000 F::ms = 1 R::s` write one body. The node's
   `node_id.path` is an assigned identity label the producer chooses; no rule derives it
   from the body. The reader checks only the structural shape of the id, the
   uniqueness of its {`package`, `path`, `ordinal`}, that `dimension_node_ids`
   resolve to two distinct dimension nodes in ascending node-id order, and
   path equality with a `declaration` only where a declaration exists, which it
   does not here (a legal label is any
   path of string segments, for example `["equivalence-0"]`; a path never holds
   an operand's node id, and an operand slot names only a node of the
   importing graph); the fixture `positive-nominal-identities.json` writes it `["scalar_type", "dimension_equivalence", {"operand": 0}, {"operand": 1}]`, a legal label of string and operand segments. It depends on exactly its local operands (a package operand joins through `dependency_selections`, never `dependencies`), and its one occurrence has role
   `anchor` and the ordinal of the declaration among the equivalence
   declarations of its source in source order, with the declaration's region.
   A reader recomputes the equivalence classes from these nodes alone: the
   connected components of the pairs `dimension_node_ids`, with the base classes
   the components of the pairs whose two nodes are both `terms`-empty
   `dimension` nodes, and applies FR-142's effect rules to the `node_id`s it
   reads, so no package member records a class, a root or a conversion edge.
   Each pair is a pair of `scalar_type`/`dimension` nodes, else the reader
   refuses `invalid_semantic_graph`; a pair repeated by two nodes, a pair of one
   node twice, a pair of two nodes that are not both base dimensions and
   whose normalized maps differ (under the base classes) or whose `root_scale`
   differs from the ratio the base roots fix, and a cycle of base pairs whose
   `root_scale` values do not multiply to exactly one (a pair read against its
   listed order counting as its reciprocal) refuse
   `invalid_semantic_graph` at the later node in node-id order, as FR-142
   refuses the source declaration. Wire precedes graph: the closed V2 schema
   requires `root_scale`, bounds `dimension_node_ids` to exactly two entries,
   admits only a positive-integer `numerator` and `denominator`, and forbids a
   `declaration` member on this node (its one occurrence has role `anchor`), so
   a missing `root_scale`, a zero or negative `numerator` or `denominator`, a
   `dimension_node_ids` list of other than two entries and a `declaration`
   member refuse `malformed_wire` at the node, never `invalid_semantic_graph`.
   A schema-valid but unreduced `root_scale` (`2000/2`) refuses
   `invalid_semantic_graph` at the node. A package holding no equivalence node
   reads as before. A unit `typeRef` that names no unit of the checked package refuses
   `missing_declaration`/`missing-name`. A declared type outside the table, an `unbounded`
   upper bound with a lower bound above `0` and an operation with no result
   give the member no type, and the application refuses
   `ill_typed`/`operator-ineligible`.

   Each node the tables name has no `declaration`; the record value type, the
   tuple value type and the variant type are model-owned, while the other
   derived types are anonymous structural nodes,
   exactly as FSL FR-092 and FR-094 identify them. The node that
   stands for a type, and every application node id that references it, is
   canonical.

### Tuple value types and payload-bearing variant types

FR-154 admits a tuple value type (FR-208 `filament.meaning.model.tuple-value-type/v1`)
and a variant case with a resolving `payloadType` (FR-154-AC-11, FR-154-AC-25,
FR-154-AC-33; FR-208-AC-15, FR-208-AC-19). This section is their V2 wire shape.
It adds one node form, `model`/`tuple_value_type`, and changes the meaning of
one, `model`/`variant_type`; it adds no wire member, no `composite_type` node and
no operation identity, and the published operation catalog is unchanged.

- **Tuple declaration node.** `node_tag: "model"`, `semantic_form:
  "tuple_value_type"`. It is a model declaration node ("Model-owned members"
  step 2) in every respect of `record_value_type`: no `declaration`
  or `recursion_group`; `semantic_type` its own
  `node_id`; the body `{term: "aggregate", members: []}`; empty `dependencies`;
  and an `owner`, a `ModelOwner` `{kind: "model", identity, node}` whose
  `identity` is the identity of the domain package that
  declares the tuple and whose `node` is the tuple's owner-nested IR node
  identity `ix://<package identity>/<tuple name>`. Its family is `tuple`. The node
  holds no position: the positions `p0` to `pN-1` (`N` at least one), the
  position identities `<tuple node identity>/p<i>` and each position's
  `typeRef` are read from the selected document, as a record's fields are. A
  position is not a node: it has no `owner`, no `node_id`, no occurrence and no
  `source_map` key (an occurrence key is `node_id`, role, ordinal), and a
  tuple node's occurrences and `source_map` entries follow the rule that
  governs every other model declaration node.
- **Tuple identity.** The node's `node_id` is `{package, path, ordinal}`
  with `package` the domain package's identity and `path` the tuple's
  declaration path, so it is a function of the `owner` alone: the same value for
  every alias, and two tuples of one shape and two names have two `node_id`s.
  FR-208-AC-19's tuple type identity, the ordered ordinal/type pairs, is carried
  by the selected document, not by the `node_id`. Reordering a tuple's
  position/type pairs changes the document and leaves the tuple's `node_id`
  (FR-208's declaration identity) unchanged. A consumer SHALL therefore take the
  type identity of a tuple node as the pair of its `node_id` and its `owner`'s
  `identity` (FR-321 admits one selection per `identity`).
- **Position member.** A position is read by `filament.op.tuple.project`, whose
  operand has family `tuple` and whose `member` is `{kind: "position",
  declaration, position}`, `declaration` naming the tuple's node and `position`
  a `KeyOrdinal`. `member_of` holds when operand 0 resolves to that node. Step 3
  resolves the position and step 4 derives its type from the position's
  `typeRef` as a field of presence `required` and multiplicity `[1, 1]` (a
  position has no presence, multiplicity or name, so a position type is never an
  `Option`, a collection or a `Reference`): `p0: Boolean`, `p1: Integer` of the
  tuple `Pair` give `filament.op.tuple.project` over a `Pair` value with position
  `0` the `Boolean` node and with position `1` the `Integer` node. A `position`
  that is not a position of the tuple, and a `declaration` that is not the
  operand's tuple node, refuse `ill_typed`/`operator-ineligible` at the
  application node, the RFC 6901 pointer `/semantic_graph/nodes/<i>` of the
  `filament.op.tuple.project` application (`/semantic_graph/nodes/31` in
  `fixtures/positive-model-tuple-union.json`), and never at a member of it:
  not `/semantic_graph/nodes/<i>/body/operation/member`, nor its `/position` or
  `/declaration`. A `position` that is no `KeyOrdinal` fails the V2 schema and is
  `malformed_wire` at the same node (FR-322-AC-152). In FR-272's terms the
  refusal's `locus` is the `CheckedNodeId` of that node and its `document_pointer`
  is the offending field, `/semantic_graph/nodes/<i>/body/operation/member/position`;
  the vector's `locus` string is an RFC 6901 pointer into the package, not a
  `CheckedNodeId`, and here names the node, where the field-level cases of a
  tuple node (TW-02 to TW-04) name the field. A `typeRef` that names another tuple or a variant
  type gives that type's declaration node, so a tuple may nest tuples and
  unions. A `composite_type`/`tuple` node and a `model`/`tuple_value_type` node
  are two different type nodes even when their positions have equal types.
- **Payload-bearing variant types.** `model`/`variant_type` remains the one node
  form of a FR-208 variant type, with the unchanged declaration node, `node_id` and
  owner join. Its family is read from the selected document: `enum` when no case
  carries a `payloadType`, `union` when at least one does (the mixed type
  `U { a, b(Boolean) }` is a union with a nullary member `a` and a one-position
  member `b`). The members of the union are the cases in ascending UTF-8 byte
  order of case name. This is the member declaration order that FR-440 and the
  structural leaf walk use for a model union, because FR-208 gives the order of
  `variants` no meaning. A member has payload arity 0 without a `payloadType`
  and 1 with one, its payload type at position `0` being the step 4 type of the
  `payloadType` as a member of presence `required` and multiplicity `[1, 1]`.
  The `node_id` does not name a case or a payload, so a type that gains or loses
  its first payload case changes the selected document and not the `node_id` of
  the `variant_type` node.
- **Union reads over a model union.** Where FR-440 reads the bindings of a
  `composite_type`/`union` body, the reader reads the members, arities and
  payload types of a `model`/`variant_type` node of family `union` from the
  selected document as above, and applies FR-440's joins otherwise unchanged: a
  `value`/`union_value` node whose `semantic_type` is such a node names one of its
  cases with one payload term of the payload type for a payload case whose
  payload is not a clock, and none for a nullary case or a case whose payload is
  a clock ("Clock positions and payloads"), else it refuses `ill_typed`/`type-mismatch`; a `union_value`
  whose `semantic_type` is a `variant_type` node of family `enum` refuses
  `ill_typed`/`type-mismatch`; an `expression`/`case` over such a union has one
  arm per case in member order, each arm binder having the payload type; and
  `filament.op.structural.eq` and `filament.op.structural.ne` are admitted for two
  values of one such node, while the `enum` operations refuse
  `ill_typed`/`operator-ineligible`, as they refuse a `composite_type`/`union`
  operand. A nullary case of a union is a `union_value` node with the empty
  payload `aggregate`, never an `enum_value` node. The text leaves of a model
  union are those of its payload types under `member:<Name>` then `position:0`.
  The producer's opaque declaration, case and payload identities of a model union are
  not read from the package: the `model_unions` sidecar rows of FR-830 carry them
  and a reader joins them to the node and the selected document.
- **Admitted payload and position types.** A tuple position `typeRef` and a variant
  case `payloadType` are typed by the step 4 table as a field of presence `required`
  and multiplicity `[1, 1]`, and each is admitted exactly when a row of that table gives
  its `typeRef` a type (a `Reference<O>` row for an object type `O` of the package, a
  `Quantity<u>` row for a unit `u`, or a row for a native or value type, a value type
  bound to a native by `target` taking that native's row and its admission or refusal): the natives `Boolean`, `Integer`, `String`, `UUID`, `Timestamp`,
  `Bytes`, `JsonObject`, `Duration`, `Float32` and `Float64`, a unit, an object type of the package (typed `Reference<O>`), and the package
  record, tuple and variant types and bounded value types, and a decimal subject
  whose walk passes a decimal policy (the decimal subject row). Four declared types have no
  row, and each is refused (not mapped, and never inferred): the native
  `ix://filament/native/Rational`, the native `ix://filament/native/Decimal` reached
  with no decimal policy on the walk, the native
  `ix://filament/native/Text` with no `Text[min, max; profile]` bound (a bare `Text`, or a
  package value type bound as `Text` without `min`, `max` and `profile`), and any other
  package value type that no row binds (so a value type bound as a `Decimal[...]`
  domain with no decimal policy, a `target`-bound Decimal value type, and a Rational value type with no bounds, are refused too until a row maps
  them; a later row is additive, and a bounded Rational value type, with or without a
  `unit`, and a policy-bearing decimal subject have a row and are admitted). An alias
  is read through to its target before this test. `Bytes` and `JsonObject` are unbounded
  octet and JSON values but have rows, so they are admitted; the refused set is the four
  types above, not "unbounded" as a class. The refusal is raised in step 1, at stage
  `package_read`, before any graph refusal and with FR-154's codes for the same site, and
  FR-154 itself admits these natives (FR-154-AC-17), so the refusal is this reader's: a
  `payloadType` of one is `unsupported_construct`/`declaration-form` at
  `Variant.payloadType`, a position `typeRef` of one is
  `invalid_model_binding`/`malformed-declaration` at the position. A consumer of the selected document (the semantic IR intake,
  the FCD reader) that admits such a `typeRef` as a payload or position refuses at its
  intake with the same code and locus; it never carries the type on to an operation
  lookup. A *member* (field, parameter or result) of one of the four types is not an
  intake refusal: it gives the member no type and the application refuses
  `ill_typed`/`operator-ineligible` ("A declared type outside the table"), as a bare `Text`
  field does (FR-322-AC-31).
- **Clock positions and payloads.** A tuple position `typeRef` or a variant case
  `payloadType` that is `ix://filament/native/Clock`, an alias of it, or a value type
  bound to it by `target`, is admitted as a clock member (FR-415 "Clock places"), as a record field of that
  type is: a clock place is a clock reached through an aggregate path, and the
  path steps `tuple(index)` and `union(case)` of a `clock_place` ("Timed-model
  nodes") exist to name it. Such a position or payload holds no data value and
  has no type node. A tuple with a clock position keeps all its positions in
  the selected document; its data positions are typed as above, and a clock
  position is read only as the clock operand of an atomic clock constraint and
  written only by a reset, so `filament.op.tuple.project` of a clock position
  in a value position refuses `invalid_timed_model`/`clock-read-outside-constraint`
  at the application. A case whose payload is a clock is a union member of
  payload arity 0 in every data read: its `union_value` carries the empty
  payload `aggregate` and its `case` arm binds no data. `=` and `!=` over a
  clock-bearing tuple or union would read its clocks, so they refuse
  `invalid_timed_model`/`clock-read-outside-constraint`, as over a clock
  collection (FR-415). The clock under such a case is a guarded place
  that is live exactly while that case is the union's active member; its
  presence is read from the union's active member and needs no presence bit,
  and a postcondition write of the union value that selects the case with a
  time constant as its payload is a reset of that place (FR-415), recorded as a
  `clock_reset` beside the write of a `union_value` with the empty payload. A clock-bearing position or
  payload makes the tuple or union a clock-bearing type: a collection of it is a
  clock collection, and a map key of it is refused, as FR-415 "Clock collections"
  states.
- **Data part of a clock-bearing record, tuple or union.** A data consumer of
  the package (the evaluator, a semantic value store, a replay) holds the value
  of a clock-bearing record, tuple or union as its **data part**, and has no
  value type for `Clock`. A clock is timed-model state, recorded by place in the
  timed model and read only by a clock constraint, so it is never a component of
  a data value: a consumer carries no placeholder, unit value, absent slot or
  presence bit for a clock member. A **clock member** is a field, position or
  payload whose type the `Clock` row gives no type node (a clock, an alias of
  it, a value type bound to it by `target`, or a clock collection whose element
  holds no data); every other member is a data member, and one typed by a
  clock-bearing record, tuple or union, by `Option` of one, or by a clock
  collection whose element holds data, is typed by that type's data part (an
  `Option<Timer>` member is an `Option` of `Timer`'s data part). The data part is fixed as
  follows, so that every consumer reads one shape.
  - A record's data part lists its data fields in declaration order, each read
    by its field name.
  - A tuple's data part is the tuple of its data positions in ascending
    ordinal. The data position at ordinal `p` has data index `d(p)`, the number
    of data positions whose ordinal is below `p`, so `Slot` (`p0` a clock, `p1`
    an `Integer`) has a data part of one `Integer` at data index `0`. The
    package keeps ordinals: the `position` member of a
    `filament.op.tuple.project` application and the `tuple(index)` step of a
    `clock_place` are the ordinal `p`, never `d(p)`, and a projection of the
    data position `p` reads data index `d(p)` of the data part. A
    `tuple_value` of a clock-bearing tuple carries one term per data position,
    in ascending ordinal, and no term for a clock position; a time constant
    written at a clock position in a postcondition is a reset of that place,
    recorded as a `clock_reset` beside the write, as for a clock payload. The
    package reader refuses a `tuple_value` of a clock-bearing tuple whose term
    count is not its number of data positions (one carrying a term for every
    ordinal) `ill_typed`/`type-mismatch` at the `tuple_value` node, as it
    refuses a `union_value` whose payload terms do not match its case. A
    tuple whose every position is a clock has the empty data part.
  - A union's data part keeps every case as a member, with its case name,
    member identity and member order unchanged: the members stay in ascending
    UTF-8 byte order of case name ("Payload-bearing variant types"), whatever
    order the document declares the cases in. A case whose payload is a clock
    is a member of payload arity 0 with no payload type, as a nullary case is,
    and stays a distinct member of the union; a variant type whose only payload
    cases are clock payloads keeps family `union`.
  - The data part has no node and no identity of its own: it is typed by the
    `model`/`record_value_type`, `model`/`tuple_value_type` or
    `model`/`variant_type` declaration node of its type, with that node's
    type identity (its `node_id` and its `owner`'s `identity`, "Tuple
    identity"), so two tuples of equal data parts and two names are two types.

  A data consumer refuses, as it refuses any arity or payload mismatch, a tuple
  value whose position count is not its data part's (one that holds a slot for
  a clock position), and a union value whose clock-payload case carries a
  payload. `=` and `!=` over a clock-bearing tuple or union are refused by the
  checker above, so no package asks a consumer to compare data parts of one.
- **Refusals.** In FR-322's order: the closed V2 schema refuses (`malformed_wire`)
  a `tuple_value_type` node with no `owner`, with a `SourceOwner` and no
  `declaration`, with a `declaration` beside a `ModelOwner`, or with a
  `ModelOwner` carrying `version`. Step 1 refuses every intake defect with
  FR-154's code at `package_read`: no position, a gap, an absent or unsupported
  position `typeRef`, or a tuple that declares fields, identity fields,
  operations, supertypes or clauses is `invalid_model_binding`/`malformed-declaration`;
  an unresolved position `typeRef` is `missing_declaration`/`missing-name`; two
  positions of one ordinal are `invalid_model_binding`/`conflicting-binding`; an
  unresolved or unsupported `payloadType` is `unsupported_construct`/`declaration-form`
  at `Variant.payloadType`. A model declaration node that breaks its form's shape (a
  non-empty body, a `semantic_type` that is not its own `node_id`, or a
  `recursion_group`) refuses `invalid_package`/`invalid-derived-shape` at the
  node's `node_id`. The owner join refuses a `tuple_value_type` node whose
  owner `node` the document does not declare as a tuple value type (a record value
  type, an object type or an absent node) `missing_declaration`/`missing-selection`
  at the node.
- **Intake refusal order.** Step 1 reports the first refusal in this order: each
  tuple of `tuple_types` in document order, taking (1) two positions of one
  ordinal, `conflicting-binding` at the later position; then (2) no position, or a
  tuple member other than `node` and `positions`, `malformed-declaration` at the
  tuple; then (3) the first position whose ordinal is not its index or whose
  `typeRef` is absent or one of the four refused types above,
  `malformed-declaration` at the position; then (4) the first position whose `typeRef` names no package type or
  native, `missing-name` at the position; then each variant of `variant_types` in
  document order, the first case whose `payloadType` is unresolved or
  one of the four refused types above, `unsupported_construct`/`declaration-form` at
  `payloadType`. The tuples are all read before any variant type, so a document
  with a defect of each kind reports the tuple's.
- **Recursion.** Model types may refer to one another and to themselves through
  position `typeRef`s and `payloadType`s: `Cell(Integer, List)` with
  `List { Nil, Cons(Cell) }` is admitted by intake, as FR-440 admits a recursive
  union and FR-322-AC-46 a recursive record. A model declaration node never
  carries a `recursion_group`, and its `node_id` is a function of `owner` alone, so a
  cycle among model types has no group to resolve: the cycle exists only in the
  selected document, where a reference is the other type's declaration identity. A reader does not decide whether a recursive
  type has a finite value. A type with no nullary or base case has no
  `union_value` constructible from finite terms and the package carries none; it
  is not refused. The structural leaf walk out of a model tuple or union follows
  the positions and the members above, ends a branch that re-enters a model tuple
  or union already open on the current path, and contributes the `recursion:<d>`
  leaf of FR-440, `d` the path length at which the re-entered type was entered,
  exactly when a text leaf is reachable from that type; a recursive type that
  reaches no text, such as `List` above, has no leaf (FR-322-AC-147).
- **Occurrence roles.** The schema's `DeclarationOccurrenceRule` governs: a
  `declaration` member is present if and only if a `declaration`-role occurrence is
  present, with `enum_value` exempt as it is for every nominal member node. A
  model declaration node has no `declaration` member. Its one occurrence is
  `generated` at ordinal 0 and its `source_map` regions are those of its
  identity's `model_root` entry ("Model declaration occurrences",
  FR-322-AC-485); a `tuple_value_type` or `variant_type` node follows the rule
  of every other model declaration node. The `model_root` node's occurrence
  is `generated` (FR-322-AC-132). An `enum_value` node over a model variant type takes the role
  `declaration`, as the `enum_value` nodes of `positive-nominal-identities.json` do.
- **Expression occurrence ordinals.** A package-wide owner walk determines
  expression-occurrence ordinals. It orders function owners by their admitted
  declaration source-map position (source identity bytes, start byte, end
  byte), with the owner's structural node id as a tie-break. For each owner,
  it walks the body in stored term and reference order, followed by that
  owner's termination measure when present. On each visit to a semantic node,
  the walk consumes the next `expression` occurrence for that node, starting
  at ordinal zero; a node's counter is retained across owner boundaries. This
  includes visits to `value`/`parameter` nodes used as expressions or guards.
  At an `if` or Boolean short-circuit guard read, the guard's occurrence is
  the next expression occurrence for that node at that point in the same
  package-wide walk. The source map supplies the admitted occurrence list and
  region for the selected `(node_id, role, ordinal)`; source regions do not
  order visits within an owner or establish which owner contains a visit. A
  reader deriving an owner-body condition SHALL reproduce this walk and its
  counters; it SHALL NOT restart a counter for each owner or infer visit
  order from source-region positions.
- **Model root.** A tuple, a variant type or a payload adds no `model_root` node
  and changes none: a selection still has exactly one root, determined by its
  identity alone (FR-322-AC-132).

The published vectors are `model-tuple-union-vectors.json` (the declarations,
the position, family, member, union-read, recursion and intake cases and the
wire cases), and the
package fixture `fixtures/positive-model-tuple-union.json`, whose application
nodes are a `union_value` over the body-less `Shape` and `List` nodes, an
`enum_value`, two `tuple.project`, a `case` and three equalities.

### Derived type forms and forwarding

The following forms are part of the closed V2 semantic vocabulary. They are
anonymous structural nodes: each has `declaration: null`, no `owner`
and no `recursion_group`. A source type alias
introduces no node. After resolving an alias, every type annotation and every
application result type names the resolved type's node, so an alias cannot
create a second `composite_type`, `bounded_domain` or `scalar_type` identity.
The one place an alias's name survives is the `alias` of a `type_argument`
member ("Named type arguments" below), a declaration key beside the resolved
node that names no node and creates no type identity. A
`Quantity<u>` annotation likewise introduces no node: it names the
`scalar_type`/`unit` node of `u`, the type of a quantity in that unit (family
`quantity`), under the `node_id` of that unit's node (FR-142).
A quantity literal `n u` lowers to a `literal` term of `value_kind` `quantity`
whose `type` is that node and whose `value` is the magnitude spelled as "Scalar
literal values" says.

| Source type | Node and semantic type | Body | Structural `path` |
| --- | --- | --- | --- |
| `Reference<O>` | `composite_type`/`reference`, self-typed | `aggregate{[reference(M_O)]}`, where `M_O` is `O`'s model declaration node. A derived reference target SHALL be a `model`/`object_type`, `model`/`process`, `model`/`state_machine`, `model`/`systems_interface` or `relation`/`relationship` declaration; scalar, value, function and other composite nodes are refused. | `["composite_type", "reference", M_O's node_id]`: `Ref = Reference<Order>` and a parameter typed `Ref` both name the one node with that path |
| `Population<O>[N]`; `Population<O>` with no maximum | `bounded_domain`/`model_population`, semantic type `S_O`, where `S_O` is `composite_type`/`set` over `R_O` | `aggregate{[binding "max" = literal integer N]}`; for `Population<O>` with no maximum, `aggregate{[]}`, the `max` member absent | `["bounded_domain", "model_population", S_O's node_id, "N"]` with `N` the maximum's decimal text, and `["bounded_domain", "model_population", S_O's node_id]` for the unbounded population: `Bucket = Population<Order>[3]` and `Population<Order>[5]` name two nodes, and `Open = Population<Order>` a third whose `semantic_type` is the same `S_O` |
| a formed quantity over a compound unit | `scalar_type`/`compound_unit`, self-typed | `aggregate` of one `aggregate{[binding "unit" = reference(U), binding "exponent" = literal integer e]}` per root unit, in `filament.value.compound-unit/v1` order; dimensionless is `aggregate{[]}`. Each `U` is a targetless canonical nominal root (a `scalar_type`/`unit` node with an empty body and `semantic_type` equal to its dimension node). | `["scalar_type", "compound_unit", U_1's node_id, "e_1", ..., U_n's node_id, "e_n"]`, one node id and one exponent string per term, the terms in the body's order: ascending node-id order of their root units, the order of `filament.value.compound-unit/v1` and of FR-201's `UnitId` `terms`. `e_i` is the exponent's canonical decimal-integer text: an optional leading `-`, then ASCII digits with no leading zero, and no `+`. `metre / second` has the path `["scalar_type", "compound_unit", U_metre's node_id, "1", U_second's node_id, "-1"]` when `U_metre` sorts first; `metre^2` has `["scalar_type", "compound_unit", U_metre's node_id, "2"]` and `metre^-1` has `["scalar_type", "compound_unit", U_metre's node_id, "-1"]`, two paths, so neither relies on an `ordinal` to differ; the dimensionless unit has `["scalar_type", "compound_unit"]`. Equal terms give one path and one node, which a producer keys at `ordinal` `0`. |
| `Quantity<u, C>` | `scalar_type`/`carried_quantity`, self-typed (family `quantity`) | `aggregate` of `binding "unit" = reference(U)`, `binding "carrier" = reference(C)` and `binding "rounding" = literal` of `value_kind` `text` typed by the `scalar_type`/`text` node, whose `value` is a rounding mode name; `U` is a `scalar_type`/`unit` node and `C` a `bounded_domain`/`integer_range`, `bounded_domain`/`decimal_range` or `bounded_domain`/`rational_range` node | `["scalar_type", "carried_quantity", U's node_id, C's node_id, "rounding", T's node_id, "<mode>"]`, `T` the `scalar_type`/`text` node: `Quantity<m, Int[-2, 2]>` and `Quantity<m, Int[-2, 2; nearest-even]>` name two nodes, as do two units, two carriers or a carrier of another bound |
| `Quantity<u>[min,max]` | `scalar_type`/`bounded_quantity`, self-typed (family `quantity`) | `aggregate` of `binding "unit" = reference(U)`, `binding "min" = literal(R, min)` and `binding "max" = literal(R, max)`; `R` is the `scalar_type`/`rational` node, bounds are inclusive exact magnitudes in `U`, with `min <= max`, and rational literal magnitudes are reduced with positive denominator | `["scalar_type", "bounded_quantity", U's node_id, "min", R's node_id, min, "max", R's node_id, max]`; changing either bound or the unit changes the node. This form carries the magnitude interval directly and does not project it through a numerator/denominator carrier. |
| `Map<K,V>` | `composite_type`/`map`, self-typed | `aggregate` of exactly `binding "key" = reference(K)` and `binding "value" = reference(V)`, in that order; K is a scalar key type (FR-154 "Map types"), V is any admitted value type | `["composite_type", "map", K's node_id, V's node_id]`; changing either operand changes the node. Collection bounds, when present at a declaration, remain a separate `bounded_domain`/`collection_bounds` node. |

A `carried_quantity` node's `rounding` literal equals the mode of a
`decimal_range` carrier's own `rounding` binding, and for an `integer_range`
carrier is any rounding mode, `exact` for `Quantity<m, Int[-2, 2]>`, and for a
`rational_range` carrier is `exact`: a `Rational[..]` carrier has no grid and
names no mode (FR-142 "Carried quantity"). The node
carries no declaration, owner or recursion group, and its `semantic_type` is
itself. A `carried_quantity` whose `unit` is not a `scalar_type`/`unit` node,
whose `carrier` is not a `bounded_domain` of form `integer_range`,
`decimal_range` or `rational_range`, whose `rounding` is not a mode name, whose
`decimal_range` carrier's mode differs from its `rounding`, whose
`rational_range` carrier has a `rounding` other than `exact`, whose members are not exactly those
three in that order, or whose path disagrees with its body is refused by the
semantic shape check (`invalid_package`/`invalid-derived-shape`,
`RM-CQ-UNIT`, `RM-CQ-CARRIER`, `RM-CQ-MODE`).

A `bounded_quantity` node is the lossless wire form for the source type
`Quantity<u>[min,max]`. Its `unit` is one nominal `scalar_type`/`unit` node;
`min` and `max` are reduced exact rational literal magnitudes typed by the
`scalar_type`/`rational` node, inclusive and ordered numerically, never
converted to a bounded rational carrier. Its `dependencies` are exactly the
unit and rational type nodes in ascending node-id order. The node is admitted as a quantity operand to
`filament.op.quantity.add`, `filament.op.quantity.convert` and
`filament.op.quantity.lt` under the existing unit/dimension rules. Addition
produces the ordinary `Quantity<u>` unit type as FR-154 requires; it does not
claim the input interval is closed under addition. Conversion to a bounded
quantity result checks the exact converted magnitude against the target's
inclusive interval and refuses an out-of-range value as
`rational_out_of_domain`/`outside-domain` at
`/semantic_graph/nodes/{n}/body/result_type`. The `expected` payload is the
target domain rendered `Quantity<unit-identity>[min, max]`, with the exact
FR-154 unit identity and FR-140 canonical reduced rational endpoint spellings;
it retains neither the converted magnitude nor a partial value. This rendering
is diagnostic text, not a source type form. `lt` compares exact values after
existing unit conversion and does not erase either operand's bound.
The form does not make a bare `scalar_type`/unit or a `compound_unit` a bounded
quantity type; those parameter types continue to refuse `RequiresBound` at
source admission. A malformed unit, noncanonical exact number, reversed range,
non-self semantic type, extra/reordered body member, or path/body disagreement
refuses `invalid_package`/`invalid-derived-shape` at the node.

A `composite_type`/`map` node is anonymous and structural. K and V are the
exact referenced type nodes; K must be scalar, V must be admitted, and its
identity is the ordered pair of those node identities. Its `dependencies` are
exactly K and V in ascending node-id order. A non-scalar key,
unresolved operand, malformed body or path/body disagreement is refused by
the owning type reader; a map is never represented as a list/sequence node.
The checked-package Map form follows the existing collection form's structural
identity rule and does not copy a source declaration name into the derived
node.

The repeated-operand rule for bounded numeric forms is uniform: each named
lower and upper endpoint appears once in the body and once in the structural
path, including `denominator_min` and `denominator_max` for
`bounded_domain`/`rational_range`, just as `scale_min` and `scale_max` each
appear for `decimal_range`. No endpoint may be elided because it equals its
partner. The `rational_range` path records the endpoint occurrences in the
order `numerator_min`, `numerator_max`, `denominator_min`, `denominator_max`
and ends with the `scalar_type`/`rational` base node operand. Thus
Braking2's `Rational[0,20;1,1]` carries both denominator bindings in the
body and both names and values before the base operand in its path.

A derived shape is identified by its structural path and by nothing else,
independently of a package version and of a source alias spelling.

A self-typed structural `scalar_type`/`unit` is not an alternative root: the
published V2 schema does not admit a structural unit node, which is always a
nominal node with its declaration path.

The corresponding checks are closed, with the stage that owns each check made
explicit. A source alias that names no type refuses
`missing_declaration`/`missing-name` before lowering. The derived-shape
semantic checks examine the complete body.

The named refusal vectors are:

| Mutation vector | Mutation | Refusal |
| --- | --- | --- |
| `RM-REF-TARGET` | Change R1's `reference(M1)` target to a scalar node; the schema remains valid. | `invalid_package`/`invalid-derived-shape` at R1. |
| `RM-POP-MAX` | Change PO1's integer `max` to negative `-1`; the schema remains valid. | `invalid_package`/`invalid-derived-shape` at PO1. |
| `RM-CU-ORDER` | Swap U2's two unit terms; the schema remains valid. | `invalid_package`/`invalid-derived-shape` at U2. |
| `RM-CQ-UNIT` | Change a carried quantity's `unit` target to a dimension node; the schema remains valid. | `invalid_package`/`invalid-derived-shape` at the node. |
| `RM-CQ-CARRIER` | Change a carried quantity's `carrier` to a `rational` or unbounded `decimal` node; the schema remains valid. | `invalid_package`/`invalid-derived-shape` at the node. |
| `RM-CQ-MODE` | Change a decimal carried quantity's `rounding` so that it differs from its carrier's `rounding` binding; the schema remains valid. | `invalid_package`/`invalid-derived-shape` at the node. |

The executable reader matrix covers the accepted and refused cells below:

| Derived shape | Accepted form | Refusal mutations exercised |
| --- | --- | --- |
| `composite_type`/`reference` | body target is a model declaration node | scalar, function and value targets |
| `bounded_domain`/`model_population` | `semantic_type` is `set<reference<T>>`; either one canonical nonnegative integer `max` binding (a bounded population) or no member (the unbounded population) | negative `max`; non-integer `max`; a member beside `max`; arbitrary set element |
| `scalar_type`/`compound_unit` | self-typed node; targetless canonical nominal unit roots whose semantic type is the dimension node; nonzero exponents in strict node-id order | non-self-typed node; non-unit root; reordered terms |
| `scalar_type`/`carried_quantity` | self-typed node; a nominal unit, a bounded integer, decimal or rational range carrier and a `rounding` mode agreeing with a decimal carrier's, `exact` for a rational range carrier | dimension as unit; unbounded rational or decimal carrier; mode disagreement |
| `bounded_domain`/`text_bounds` | `semantic_type` is the `scalar_type`/`text` node; body `aggregate` of exactly the bindings `min`, `max` and `text_profile`, in that order | a profile-only node; a missing `min`, `max` or `text_profile`; a member beside them; `min` above `max`; a profile outside FR-141's six |

The required-`max` rule applies to a bounded population only. A
`model_population` node whose `max` member is absent is the unbounded
population, the node a source `Population<O>` with no maximum derives. It is
admitted, with the same `semantic_type` rule and the empty `aggregate` body, and
its path differs from that of every bounded `Population<O>[N]` and from that of
the unbounded `Set<Reference<O>>` (`composite_type`/`set` alone, with no
`collection_bounds`). No `max` is invented for the unbounded node: the absent
`max` is not `0` (its path differs from the path of the node with `max` `0`) and
is not any other bound, and a `max` that is present is a bounded population read
as before. A `population` link of a `filament.op.model.reaches` application that
names an unbounded population node is admitted and states no bound for the
application.

**Text bounds are complete.** A `bounded_domain`/`text_bounds` node is the type
`Text[min, max; profile]` of the step 4 row and has no other form: its body is
the `aggregate` of exactly the three bindings `min`, `max` (each a canonical
nonnegative integer `literal`, `min <= max`) and `text_profile` (a `text` literal
that is one of FR-141's `unicode-scalars`, `nfc`, `nfd`, `nfkc`, `nfkd` and
`binary-utf8`), in that order. A node missing `min`, `max` or `text_profile` (a
profile-only `Text[nfc]` included), carrying any other member, with `min` above
`max` or with another profile is malformed and refuses
`invalid_package`/`invalid-derived-shape` at the node, as every derived-shape
refusal above does, and no unbounded `Text[profile]` type exists (a bare `Text`
or a `Text` bound without `min`, `max` and `profile` is already refused at
intake, FR-322-AC-44, FR-322-AC-181, FR-322-AC-182). The refusal precedes
"Text literal membership": a literal typed by a malformed node is never checked
for membership (`proposals/checked-package-v2/text-bounds-shape-vectors.json`,
FR-322-AC-306).

The reader checks the semantic shape: a
`composite_type`/`reference` whose body target is not a model declaration
node, a `bounded_domain`/`model_population` whose `semantic_type` is not the
`set<reference<T>>` node or whose `max` is negative or not an integer
literal, or which has any member other than a single `max`, and a
`scalar_type`/`compound_unit` whose root is not a
targetless canonical nominal unit, whose exponent is zero, whose terms are
duplicated or not in canonical order, or whose body is not the stated
aggregate is refused by the semantic shape check. Adding a declaration, owner
or nominal body to any of these
anonymous forms fails the V2 schema or the owner/declaration rules. An alias
that resolves to a valid form has no separate refusal
or identity: its resolved form is checked exactly once.

For a model-owned member, the `member` result form yields the step 4 type,
and the application's `result_type` is admitted exactly when it names the
node of that type. `member_of` holds exactly when operand 0 resolves to the
declaring node, or to a record type node that conforms to it ("Record
conformance"), and step 3 resolves the name to a field member of `T`. For a
`dispatch_call`, operand 0 has type `Reference<X>`, where `X`'s model
declaration node is the declaring node; the arguments after the receiver
equal the resolved operation's parameters in number; and the type node of
each argument is the node of its parameter's type, or, for a record-typed
parameter, a record type that conforms to it ("Record conformance"). Any other
receiver, argument count or argument type refuses
`ill_typed`/`operator-ineligible`.
The declaring node's body stays `aggregate{[]}`, and the member's type is
the step 4 type.

A field of a model object is read as `filament.op.record.project` over a
`filament.op.model.deref` application. The `deref` operand has type
`Reference<O>`, and its `result_type` is `O`'s model declaration node, the
`inner:0` result, of family `object` ("Operation families, groups and
constraints"). The projection's operand is that `deref` application, its
`member` names the field and declaring node and carries `read_form`, and its
`result_type` is the step 4 type of the resolved field. The closed `read_form`
values are `bare` for a source field read such as `view.total`, and
`explicit_deref` for a source read such as `deref(view).total`. A model-object
projection SHALL carry exactly one of those values; the reader refuses a
missing or inapplicable `read_form` as `malformed_wire`, and the schema refuses
an unrecognized value. The reader preserves `read_form` in the admitted graph.
This member-level distinction keeps the existing `filament.op.model.deref`
operation and its catalog mode unchanged while making the source read form
available to charge-producing consumers. It extends the already-catalogued
`field` member without adding an operation identity or changing FR-466's
protocol operator list. Encoding the distinction as `Operation.mode` on
`model.deref` would instead require a new catalogued mode kind and a wider
`OperationMode` schema. The `field_owner` operand group
admits the `object` operand, and `member_of` then holds exactly as stated
above. A `Reference<O>` operand has family `reference`, which `field_owner`
does not admit, so a projection over a reference that is not dereferenced
refuses `ill_typed`/`operator-ineligible`.

### Named type arguments

A source may write the type argument of an application as the name of a type
alias: `count<Small>(x in xs: x > 1)` with `type Small = Int[0, 4]`. The
alias introduces no node ("Derived type forms and forwarding"), so the
application's `type_argument` member names the resolved node, here the
`Int[0, 4]` node, and the application `count<Int[0, 4]>(x in xs: x > 1)`
names the same node. A consumer that prints the application as its source
named it (FSL FR-931 "Type arguments") needs the alias's name, and the
package is its only source on a route that has no source text. The
`type_argument` member therefore MAY carry one more member, `alias`:

```json
{"kind": "type_argument", "declaration": <NodeId>, "alias": {"package": "<identity>", "node": "<declaration key>"}}
```

`alias` is the alias declaration's original declaration key, the
`{package, node}` pair FR-150 keys a declaration by and the shape of an
`EffectiveId`'s `original`, with no other member:

| The alias is declared by | `package` | `node` |
| --- | --- | --- |
| the unit's own source | the `identity` `I` of the unit's `SourceOwner` | `ix://I/<qualified name, segments joined by />` (FR-610 "Declaration keys") |
| a selected domain package | that package's `model_root` identity `P` | the alias type's IR node identity as the domain package document declares it, `ix://P/<path>` |
| a dependency package | the dependency's `lock.dependency_selections` identity `D` | `ix://D/<declaration.qualified_name, segments joined by />` |

A producer SHALL write `alias` on the `type_argument` member of an
application exactly when the type argument the source wrote for that
application is the name of a type alias, on every application whose catalog
entry names member kind `type_argument` (collection `count`, `sum.<family>`,
`fold`, `reduce`, `only`, `seq`, `convert`, `lookup` and `all_instances`
among them). For a chain of aliases (`type Small = Tiny; type Tiny =
Int[0, 4];`) it is the key of the alias the source wrote, `Small`. It SHALL
NOT write `alias` when the source wrote a structural type, a declared
(non-alias) type, or no type argument; a population form's argument, which the
source never writes (FSL FR-091), carries none. `declaration` is unchanged by
`alias`: it names the node the alias resolves to, as it does without it.

`alias` is a label, never a type. Every check of the application (its
operand groups, its constraints, `member_family`, `bound_is_member`,
`carried_member`, its `result_type`, its mode) and every evaluation of it reads
`declaration` alone. A reader or evaluator that needs only the structure
ignores `alias`, and two packages that differ only in whether a
`type_argument` member carries an admitted `alias`, or in which admitted key
it carries, are admitted or refused identically by every check outside the
rules below and evaluate every application to the same value with the same
charges. Because one node holds one member, the application with an `alias`
and the same application without it, or with another alias, are two nodes:
the producer writes each with its own `node_id`, its path holding the alias's
`node` text as a string segment after the member's declaration operand, and
the reader, which does not compare a derived node's path with its body, asks
only that the ids are unique.

The reader checks `alias` in two places. Rule 1 is part of the V2 schema check. Rules 2 to 4 run in the operation stage, for each application in graph order, after its member's `declaration` resolves and before that application's constraints. Rule 5 runs once, after the operation stage has passed every application and before the next step of the reader order. So a package with a rule 5 defect and a constraint defect reports the constraint defect.

1. **Shape.** An `alias` that is not an object, that lacks `package` or `node`, or that carries any other member fails the V2 schema and refuses `malformed_wire` at `/semantic_graph/nodes/{n}/body/operation/member/alias`. A `package` or `node` that is not a non-empty string refuses `malformed_wire` at that member's pointer below it. An `alias` on any member kind other than `type_argument` fails the schema and refuses `malformed_wire` at that member's `.../member/alias`. These are schema-stage refusals and precede every graph and reader stage.
2. **Owner join.** A `package` that is the identity of no `lock.sources`
   entry, no `model_root` owner and no `lock.dependency_selections` entry
   refuses `missing_declaration`/`missing-selection` at
   `/semantic_graph/nodes/{n}/body/operation/member/alias/package`, as the
   owner join refuses a `SourceOwner` or `ModelOwner` that joins nothing
   (FR-322-AC-52).
3. **Key spelling.** For a source or dependency `package`, a `node` that is
   not `ix://` + `package` + `/` + one or more identifier-grammar segments
   joined by `/` refuses `invalid_package`/`invalid-value` at
   `.../member/alias/node`; the bare qualified name and a check-time
   `ix://source/` spelling are refused so (FR-610 "Declaration keys").
4. **Model resolution.** For a `model_root` `package`, the reader holds the
   admitted domain package document ("Model-owned members" step 1). A `node`
   that names no type of kind `alias` in it refuses
   `missing_declaration`/`missing-name` at `.../member/alias/node`; an alias
   whose resolution (FR-154, through every alias it reaches) is a type whose
   step 4 node is not the node `declaration` names refuses
   `ill_typed`/`type-mismatch` at `.../member/alias`, with `expected` the
   resolved type's node id and `actual` the `declaration`.
5. **One key, one type.** Once the operation stage has passed every application, the reader
   visits the `type_argument` members carrying an `alias` in graph order; a
   member whose `alias` equals an earlier member's (byte for byte, both
   members) while its `declaration` names a different node refuses
   `ill_typed`/`type-mismatch` at the later member's `.../member/alias`,
   naming both applications' node ids.

A source or dependency alias has no declaration in the package, so the reader
cannot resolve it further than steps 2, 3 and 5: that the source alias
resolves to `declaration` is the producer's obligation, which FSL FR-931's
route-parity criteria test. The published vectors are
`proposals/checked-package-v2/type-argument-alias-vectors.json` (FR-322-AC-492).

### Reference conformance

`filament.op.reference.eq` and `filament.op.reference.ne` carry the
`conforming_reference` constraint over operands 0 and 1, each of type
`Reference<X>`, the `composite_type`/`reference` node over `X`'s model
declaration node. At the application's `operator-ineligible` check, the
reader looks up the declaration of each operand's model declaration node by
step 2, with step 2's refusal, including when both operands resolve to one
type node, and the two declarations are `A` and `B`. The constraint holds
exactly when `A` and `B` are object type declarations, with or without
`interfaceFeatures`, of one selected document and one conforms to the other
under
[FR-151](../../functional/type-model/FR-151-resolve-conformance-redefinition-dispatch.md)'s
conformance relation: they are the same effective type, or a chain of
declared supertypes in that document's `filament.model.complete/v1`
normalization leads from one to the other. This is the pair
[FR-149](../../functional/type-model/FR-149-apply-complete-equality-matrix.md)'s
`Reference<S>` to `Reference<T>` upcast row admits in either direction, so
[FR-153-AC-6](../../functional/type-model/FR-153-query-closed-model-environments.md)'s
subtype object compares with a reference of its supertype. Operand order
does not matter. Conformance follows declared supertypes only, so a
`systems_interface` declaration conforms through its declared supertypes and
never through FR-152 structural conformance. Every supertype edge is a
member of one admitted document, so declarations of two documents never
conform. Two object types with no supertype chain in either direction, and
a relationship declaration, refuse `ill_typed`/`operator-ineligible`. That
is the cause of every catalog operand check; FR-149-AC-12 and TC-198 L08
report the same pair, found while checking source, as
`ill_typed`/`type-mismatch`.

`filament.op.reference.upcast` carries the `conforming_upcast` constraint over
operand 0, of type `Reference<S>`, and its `type_argument` member, which
names `Reference<T>`. At the application's `operator-ineligible` check, the
reader looks up the declarations of `S`'s and `T`'s model declaration nodes
by step 2, with step 2's refusal, including when both name one type node;
the operand's declaration is the source and the member's is the target. The
constraint holds exactly when both are object type declarations, with or
without `interfaceFeatures`, of one selected document and the source
conforms to the target under FR-151's conformance relation as above: they
are the same effective type, or a chain of declared supertypes leads from
the source to the target. Unlike `conforming_reference`, the direction
matters: an upcast whose target conforms to its source and not the reverse
is a downcast, which no catalog operation admits (FR-149). A downcast, two
object types with no supertype chain from the source to the target, a
systems interface with no declared supertype against an object type, a
relationship declaration at either end
refuse `ill_typed`/`operator-ineligible`, so a reader admits an upcast only
between the pair FR-149's `Reference<S>` to `Reference<T>` row admits.

### Record conformance

A record value type and an event type are `model` declaration nodes of family
`record` ("Operation families, groups and constraints"). A value of a record
subtype is a value of each ancestor
([FR-208](../foundation/FR-208-filament-meaning-vocabulary.md)), and it stays the
subtype's own value: the lowered form carries it by `ref`, with no conversion
node between the value and the position that takes it. The reader decides
whether a record type node `A` **conforms** to a record type node `P` exactly
when `A` and `P` are one node, or both are `model` declaration nodes of one
form (`record_value_type` or `event_type`) and the declaration step 2 finds for
`P` is among the declared supertypes, at any depth, of the declaration it finds
for `A` in that document's `filament.model.complete/v1` normalization. Each lookup
carries step 2's refusal. Conformance is not symmetric: an ancestor does not
conform to a descendant, a record of no supertype chain with `P` does not
conform to `P`, and declarations of two documents never conform. It applies
only to a record type node itself. A `K<A>` or `Option<A>` type node does not
conform to `K<P>` or `Option<P>`, because a collection's or option's type
identity includes its element type node: a child **value** is admitted at a
`P`-typed slot, never a `K<child>` type at a `K<P>` type.

Conformance decides these positions:

- **Calls.** The arguments of a `filament.op.function.call` application after
  its callee equal the callee's parameters in number, and the arguments of an
  operation call (`dispatch_call`) after its receiver equal the resolved
  operation's parameters in number; the count is checked first. The parameters
  of a `dispatch_call` come from the selected document (step 4). A source call
  that omits a trailing optional parameter (FR-151 "Dispatch rules") is
  emitted with one argument per parameter all the same: the producer writes,
  for each omitted parameter, the `literal` term of `value_kind` `none` typed by
  the parameter's `composite_type`/`option` node, the term an explicit `absent`
  at that position lowers to ("The Option literals"). A package therefore
  never carries fewer arguments than parameters, the reader's count rule has no
  exception, and the omitted and the explicit-`absent` spellings of one call
  give packages with equal `semantic_graph` nodes (each node's `node_id`,
  body, `dependencies` and `semantic_type`) and equal `checked_term_data`;
  only source regions (a declaration's `declaration_region`, the call's
  `source_map` entries) differ. The parameters
  of a `function.call` come from the callee `function` node's body: its first
  binding, named `parameters`, is an `aggregate` of `reference` terms to the
  `value`/`parameter` nodes in parameter order, each typed by its
  `semantic_type`, including a parameter the body never reads (FSL FR-092
  "Function nodes"). A callee whose body has no `parameters` binding takes no
  parameter, and a `dependency_reference` callee uses the same binding of the
  named dependency node. That binding is the one source of a function's
  declared parameter types; no other member carries them. Each argument's type
  node equals the type node of the parameter at its position, or, when that
  parameter's type is a record type node `P`, is a record type node that
  conforms to `P`. Integer containment does not apply here: an integer
  argument whose type the parameter's contains reaches the call as the one
  `filament.op.numeric.convert` FR-149 has the producer write, so its type
  node is the parameter's ("Integer containment"). The catalog entry of `filament.op.function.call` carries no
  constraint for this, so the reader checks it at the application's
  `operator-ineligible` check.
- **Projection.** `filament.op.record.project` over an operand of record type node
  `A` carries a `field` member whose `declaration` names a record type node
  `D` that `A` conforms to (`member_of`), so a field `D` declares or inherits is
  read from a value of `A` or of any descendant of `D`. Step 3 resolves `name`
  on `D`, and the application's `result_type` is the step 4 type that `D` gives
  the field, whichever descendant redefines the field with a narrower type. A
  `declaration` naming a node that `A` does not conform to refuses. The
  `read_form` member is reserved for a model-object projection over a
  `filament.op.model.deref` result. An ordinary record projection SHALL omit
  `read_form`; a record projection that carries it refuses `malformed_wire`.
- **Slots.** Wherever a rule of this artifact or of
  [FR-440](FR-440-checked-package-union-and-case-nodes.md) compares a term's
  type node with the type node of a slot, a record type node that conforms to
  the slot's record type node satisfies it, and any other type node must equal
  it as before. The slots are the element type node of a collection (the
  `inner_type` constraint of `filament.op.collection.contains`, the rest arguments
  of `filament.op.collection.sequence`, `set`, `bag` and `ordered_set` against the
  element type node of the application's `result_type`), the key type node of a
  map (the `inner_type` constraint of `filament.op.collection.contains` over a
  map), the payload type node of an `Option`, a tuple position, a union member
  payload position (FR-440
  "Union value") and a record field. The family checks (`uniform_rest`, the
  operand groups) are unchanged: a child and its ancestor both have family
  `record`.
- **Results.** A result position compares the declared result of a node with
  the type node of the term that produces it. A `function` node's declared
  result is its `semantic_type`, and its body is an `aggregate` whose `body`
  binding is a `reference` to the node of its root expression (FSL FR-092
  "Function nodes"); the reader compares that referenced node's
  `semantic_type` with the function's. They are equal, or, when the function's
  `semantic_type` is a record type node `R`, the root's is a record type node
  that conforms to `R`, or the function's `semantic_type` integer-contains the
  root's ("Integer containment" below); any other root type node, such as
  `Voucher` under a `Money` function or `Int[0, 9]` under an `Int[0, 8]`
  function, refuses `ill_typed`/`type-mismatch` at the function
  node. A function node with no `body` binding is outside this comparison.
  FSL writes a `body` binding on every function node it emits, a clause
  function (FSL FR-094) included, whose `body` binding precedes its `clause`
  binding, so a clause function is compared like any other function. An `expression` node whose body root is an application
  compares its `semantic_type` with the application's `result_type` the same
  way, with the same refusal at the expression node. The `arm_body` result of a `case` application is the case result type,
  or any arm-body type node that conforms to it when that type is a record type
  node, or that it integer-contains. So `f(): Money { make_taxed() }`, a `case`
  whose arms yield `Money` and `TaxedMoney`, and a `case` of result type
  `Integer` whose arms yield `Int[0, 9]` and `Int[0, 20]` are admitted. The `return:0` result form is unchanged: a
  call is typed at the callee's declared result, whatever descendant value it
  returns.
- **Equality.** `filament.op.structural.eq` and `filament.op.structural.ne` take two
  operands of one type node (`same_type`), and a record, or a record inside an
  option, tuple, union or collection of that type, may hold a subtype value;
  the operands are then equal exactly as FR-149 and FR-143 state, and two
  values of different declarations are unequal, a Boolean. The application's
  leaves are those of operand 0's type ("Structural leaf walk"). Two values of
  one declaration compare every effective field of that declaration, so a text
  field that only a descendant declares has no leaf in the application: it is
  compared under the text profile its own declared type gives it (step 4), with
  the package's selected text law, and the leaf check reads operand 0's walk
  only. An application that falls under the event equality exception of
  "Operation families, groups and constraints" refuses.

A call argument, a projection declaration, a slot term or an equality operand
that fails its rule refuses `ill_typed`/`operator-ineligible` at the
application (a union value node: `ill_typed`/`type-mismatch`, FR-440), the
cause of every catalog operand check; FSL FR-359 reports the same case, found
while checking source, as `ill_typed`/`type-mismatch`.

### Integer containment

An integer value is the exact integer whatever bounded integer type carries
it, so a value of `Int[0, 9]` is, unchanged and with nothing lost, a value of
`Int[0, 10]` and of `Integer`. Where a source position declares a type that
contains the value's integer type and the producer writes no conversion, the
term reaches that position with its own type node, and the reader admits it
there by this rule. Where the producer writes a conversion, the reader keeps
its exact match. [FR-149](../../functional/type-model/FR-149-apply-complete-equality-matrix.md)
"Integer widening at declared parameter and payload positions" is the rule
that decides which is which, and this section reads it at the package; the
two state one boundary and change together.

A type node `E` **integer-contains** a type node `T` exactly when:

1. `E` is the builtin `Integer` node and `T` is a
   `bounded_domain`/`integer_range` node; or
2. `E` and `T` are both `bounded_domain`/`integer_range` nodes and `T`'s
   bounds lie within `E`'s: `lo_E <= lo_T` and `hi_T <= hi_E`.

Integer containment admits a term, beside equal type nodes and record
conformance, at exactly the result positions where FR-149 has the producer
write no conversion: a declared function result and an annotated `let`, and
the positions an expected type passes through to its leaf, the branches of an
`if`, the body of a `let` and the arm bodies of a `case` (FR-146 "Case result
type"; FSL FR-495 "Bounded position"):

- a `function` node's `semantic_type` against its `body` root's
  ("Results" under "Record conformance");
- an `expression` node's `semantic_type` against the `result_type` of its
  body root application (the same bullet, and "Operation families, groups and
  constraints");
- a `filament.op.control.case` application's result type against each arm
  body's type node (the `arm_body` result form,
  [FR-440](FR-440-checked-package-union-and-case-nodes.md));
- a `filament.op.control.if` application's `result_type` against each of its
  two branches, the then-branch (operand 1) and the else-branch (operand 2);
- a `filament.op.control.let` application's `result_type` against its body,
  the `operand:1` result form;
- a `let` binder's `semantic_type` against the type of the value its binding
  binds (the `value`/`parameter` node rule).

In each, the expected type node is `E` and the term's is `T`. So
`function c1 using v(x: Int[0, 9]): Int[0, 10] pure { x }`, whose `body`
binding references `x`'s parameter node, and the same function with result
`Integer` are admitted with no convert node, and
`let y: Integer = x in g(y)` binds `y` at the `Integer` node with no convert
node.

**The `if` check.** The producer types an integer-typed `if` at the hull of
the lowered types of its two branches, `Integer` absorbing every interval
(FSL FR-093, FR-495 "Representation of an integer division result"), so its
`result_type` can equal neither branch: `if c then x else y` over
`x: Int[0, 9]` and `y: Int[5, 20]` has `result_type` `Int[0, 20]`. An `if`
of any other type has branches of one checked type, or record branches that
conform to its record result. The reader therefore checks, in addition to the
catalog entry's `same_family` constraint over operands 1 and 2, that each
branch's type node equals the application's `result_type`, is a record type
node that conforms to it, or is integer-contained in it; and it takes that
check in place of the `operand:1` result form's equality for the
then-branch. A branch that satisfies none of the three refuses
`ill_typed`/`operator-ineligible` at the `if` application.

**The `let` binder check.** A `let` binder's `semantic_type` is the bound
value's type node, a record type node that the value's conforms to, or a type
node that integer-contains the value's: an annotated `let` binds at its
annotation, an unannotated one at the value's own type, and a reader cannot
tell the two apart, so it admits any of these at every `let` binder. A binder
whose `semantic_type` is none of them refuses `ill_typed`/`operator-ineligible`
at the `let` application.

**The binder link.** The check needs the binder's node, and a name cannot
find it: a same-named parameter elsewhere in the body, or a binder the body
never reads, would make a match by name check the wrong node or none, and a
binder declared narrower than its value would be admitted. The binding term
of a `filament.op.control.let` application, its `arguments[0]`
`{term: "binding", name, value}`, SHALL therefore also carry `binder`, the
`NodeRef` of the binder's `value`/`parameter` node, and the application's
`dependencies` SHALL include that node. The binder node is also an operand
of the `let` node's derived `path`, written after the `let` form and before
the name, so the binder, its level and its type (an annotation included)
are part of the `let` node's identity whether or not its body reads it, and
two lets that differ only in an unread binder have different ids. The reader SHALL check, at the `let`
application, before the binder check above:

- `binder` absent on a `let`'s binding term refuses
  `invalid_package`/`invalid-value` at
  `/semantic_graph/nodes/{n}/body/arguments/0`, and `binder` on any other
  binding term refuses the same at that term's `binder`; the closed schema
  admits the member on a binding term so that the reader, not the schema,
  places it;
- a `binder` that names no `value`/`parameter` node of the graph, one not
  in the application's `dependencies`, or one whose `name` is not the
  binding's `name`, refuses `invalid_package`/`invalid-value` at
  `.../arguments/0/binder`;
- a reference in the `let` body to a `value`/`parameter` node with the
  binder's `name` and `level` that is not the `binder` node refuses
  `invalid_package`/`invalid-value` at that reference, so every read of the
  binder is the one linked node.

The binder check then reads the `binder` node's `semantic_type` against the
value's type, for a binder the body reads and for one it never reads alike.
A package written before the link, whose `let` binding terms carry no
`binder`, is refused by the first rule; no reader falls back to a match by
name.

Nothing else is widened. Each of these refuses, with
`ill_typed`/`type-mismatch` at a `function` or `expression` node, and
`ill_typed`/`operator-ineligible` at a `case`, `if` or `let` application or a
call:

- an integer range the expected range does not contain (`Int[0, 10]` at
  `Int[0, 9]`): a narrowing is written as `filament.op.numeric.narrow`;
- `Integer` at any `Int[..]`, which is always a narrowing (FSL FR-495);
- a rational, decimal, IEEE or quantity type, a quantity carried by an
  integer range (`scalar_type`/`carried_quantity`) included: none is a
  `bounded_domain`/`integer_range` node, so neither a carrier nor a differing
  `unit` is ever widened;
- a type built by a constructor: containment is not applied through one, so
  `Sequence<Int[0, 9]>[0, 3]` at `Sequence<Int[0, 10]>[0, 3]`, and likewise an
  `Option`, tuple, union or map of a contained element, still needs equal
  nodes, as a collection's type identity includes its element type node
  ("Record conformance");
- a position that declares its type to an argument: a
  `filament.op.function.call` argument, a `union_value` payload term, a
  `tuple_value` position term and every other slot of "Record conformance".
  There FR-149 has the producer write one `filament.op.numeric.convert` to
  the declared type, so the term's type node equals it, and a bare contained
  term is a package no producer writes and stays refused.

A `return:0` call result stays typed at the callee's declared result,
whatever narrower integer value the callee's body yields.

At these positions the rule admits every package the producer is required to
write, and nothing it admits holds a value outside the type its node
declares, because containment only widens and is transitive. At every
position that declares its type to an argument the reader keeps the exact
match, so there one value flow has one spelling.

### Reaches over a field

`filament.op.model.reaches_field` is `reaches(a, b, edge)` over a field edge:
operator class `reaches`, operands `reference` and `reference`, result
`boolean`, no laws and no mode, member `field`
(`{kind: "field", declaration, name}`, the same member a field projection
carries) and the `reference_edge` constraint over operands 0 and 1.
`filament.op.model.reaches` is the same predicate over a relationship end, with
operator class `reaches`, operands `reference` and `reference`, result
`boolean`, no laws and no mode, and member `relationship_end`. Its result is
`boolean` whatever the destination end's multiplicity: the destination end
may be single-valued (`[0,1]`, `[1,1]`) or finite multi-valued (any other
finite `[l,u]`, unique or not), and the node is the same shape in every case
(FR-322-AC-57; traversal and charges follow FR-152 "Reachability over a
relationship end").
`filament.op.model.navigate` has operator class `query`, one operand of type
`Reference<T>`, member `relationship_end` and a `result_type` of the
destination end's canonical type (FR-152 "Navigation"). At
the application's `operator-ineligible` check the constraint holds exactly
when, in this order:

1. operand 0 has type `Reference<D>`, where `D`'s model declaration node is
   the member's `declaration`;
2. the member resolves on `D` by steps 2 and 3 of "Model-owned members", to
   a field member owned by the object type declaration `T` (`D` itself or
   one of its supertypes), with those steps' refusals;
3. the field's step 4 type is `Reference<T>`, `Option<Reference<T>>` or
   `Sequence<Reference<T>>[l, u]` (the `bounded_domain`/`collection_bounds`
   node over a `composite_type`/`sequence` node of `Reference<T>`): the
   state contract's `Ref(T)`, `Option(Ref(T))` and `Seq(Ref(T), N)`; and
4. operand 1 has type `Reference<B>` whose object type `B` conforms to `T`
   ("Reference conformance"; step 2 looks up `B`'s declaration with its
   refusal).

Any other operand, and a field of any other type (a set, bag, ordered set,
unbounded sequence, a reference to another object type, or a non-reference
type), refuses `ill_typed`/`operator-ineligible`. Traversal follows
[FR-043](../../functional/foundation/FR-043-evaluate-finite-graph-relations.md).

### Population link of a `reaches`

The `relationship_end` member of a `filament.op.model.reaches` application, and
the `field` member of a `filament.op.model.reaches_field` application, MAY carry
one further key, `population`, the `NodeId` of a population node. The key is
absent when the application names no population, never `null`, so an
application without it keeps the member and the path it had before the key
existed; the key is part of the application's structural path when present.
No other member kind carries `population`: not the `field` member of a field
projection (`filament.op.model.field`, or any operation other than
`filament.op.model.reaches_field`), and not `filament.op.model.navigate`. A
`population` on a `navigate` application refuses `ill_typed`/
`operator-ineligible` at `member.population`, and on any other member kind
(the `field` member of a field projection included) the schema refuses it.

The `population` node SHALL resolve in the package to a `bounded_domain`/
`model_population` node (the `Population<O>[N]` row of "Derived type forms and
forwarding"), whose `semantic_type` is a `Set<Reference<T>>` node over a
`Reference<T>` node over a model declaration node `T`. On a `relationship_end`
member, `T` SHALL be the declaration of the type of the end the member's role
names (the receiver's end type `E` in the sense of "Reaches over a field"), and
the check follows the destination-type check of FR-322-AC-57 in that order. On
the `field` member of a `filament.op.model.reaches_field` application, `T` SHALL be
the declaration of the object type that owns the field, as steps 2 and 3 of
"Reaches over a field" resolve it, and not the member's `declaration` `D` (step
1) when `D` is a proper subtype of that owner; the field has no
`destination_type`. A `reaches_field` application whose member fails steps 2 and
3, or whose field type fails step 3, or whose operands fail steps 1 and 4,
refuses `ill_typed`/`operator-ineligible` at the application, as "Reaches over a
field" states, and that check precedes the `population` check, so a set-typed or
otherwise ineligible field edge with a valid `population` refuses at the
application and not at `member.population`. The field's optionality and the
sequence's `[l, u]` are not population bounds. The `population` check refuses at
`member.population`: a `population` that is not a
`model_population` node, or whose `T` is not the declaration above (the end's
type `E` of a `relationship_end` member, or the field's owner of a `field`
member, a `model_population` node over `D` when `D` is a proper subtype of the
owner included) refuses `ill_typed`/`operator-ineligible`. A `population` that
names no node is listed in `dependencies` and is refused earlier, by join stage 4.
The node's `max` is read as for any
`model_population` node and a negative `max` refuses as it does there; `max` `0`
is admitted, and an absent `max` is the unbounded population (FR-322-AC-74),
which is admitted and states no bound. A consumer of the admitted package
reads that absence of `max` as the distinct non-finite outcome (Contract IR
FR-038-AC-279 and FR-053-AC-4 `AdmittedUnbounded`: the selected binding, the
`Type` occurrence, the object type and the source regions, with no finite
extent); it never reads it as a missing population, as a refusal, or as a
finite maximum. The application's `dependencies` contain
the `population` node, so a list that omits it is `invalid_semantic_graph` at `/dependencies`. The reader
does not choose an occurrence of the population node: a reader that selects the
population by occurrence takes the `Type` occurrence with the least ordinal.

### Destination type of a relationship end

The `relationship_end` member of `filament.op.model.reaches` and
`filament.op.model.navigate` carries one further required key, `destination_type`,
the `NodeId` `{package, path, ordinal}` of the destination end's type node
(the semantic IR's `relationship_end`, FR-038, names the destination type). The
producer supplies it; the reader recomputes no node id, never derives the value
from the relationship or the selected document, and returns it verbatim. The
reader checks the shape of the value only, a structural `NodeId`, and does not
resolve it: the destination type node MAY be absent from the package's graph
(for example a type of a package the graph does not carry), and the id is not a
`dependencies` entry of the application, because a `dependencies` entry names a
node the graph carries. A `destination_type` that is missing, is not a
structural `NodeId` or carries a member beyond `package`, `path` and `ordinal`
fails the V2 schema (`malformed_wire`).

### Population references

A state clause names a population its domain package declares by the
qualified name `M::P` and reads it only as the population operand of
`allInstances<T>(M::P)` or `lookup<T>(M::P, r)` (FSL FR-391,
[FR-153](../../functional/type-model/FR-153-query-closed-model-environments.md)).
The clause has no binder to reference, and the `Population<O>[N]` type node of
"Derived type forms and forwarding" is identified by its member type and bound
alone, so with populations `counters` and `archive` of `Counter` the two reads
would check to one node. A **population reference** is the node that carries
the declared population itself.

There is no independent `relation`/`membership` node in checked-package V2.
The population's `members` in its selected domain-package document identify
the types whose objects may belong to that population; they are not checked
package graph nodes or a list of current object keys. The checked-package
`relation`/`population` node names the population declaration. Current object
membership is state data: FSpec
[FR-383](../../functional/analysis/FR-383-explore-under-state-space-reduction.md)'s
`Membership{P, k}` and `AnyMembership{P}` are model-state locations, not
package graph nodes. A
membership query in a clause uses the population reference and operation
applications described below. The V2 schema SHALL reject a node with
`node_tag: "relation"` and `semantic_form: "membership"` as `malformed_wire`
at the schema stage; no member identity, state cell or expression result is
serialized as a standalone relation node.

- **Node.** `node_tag: "relation"`, `semantic_form: "population"`. It is a
  model declaration node ("Model-owned members" step 2): no `declaration`,
  or `recursion_group`; `semantic_type` its own
  `node_id`; the body `{term: "aggregate", members: []}`; empty
  `dependencies`; and an `owner`, a `ModelOwner` `{kind: "model", identity,
  node}` whose `identity` is the identity of the domain
  package that declares the population and whose `node` is the population's IR
  node identity. A `relation`/`population` node with no `owner` fails the V2
  schema (`malformed_wire`).
- **Declaration key.** The node's `owner` is the population's declaration key
  (FR-154): `identity` (package) then `node`, each as UTF-8 bytes. The node holds nothing else of the declaration: no member
  types, no extent, no maximum and no observation.
- **Identity.** The node's `node_id` is `{package, path, ordinal}` with
  `package` the owner's `identity` and `path` the population's declaration path.
  It is a function of the declaration key alone. It does not depend on the
  member type `U`, on a maximum, on the clause or on the operation that reads it.
  The populations `ix://acme/runs/counters` and `ix://acme/runs/archive` of
  package `acme/runs` have two distinct `node_id`s; every read of `counters` in
  a package, by an `allInstances` or a `lookup` in any clause, references its one
  node.
- **Owner join.** The owner join admits the node
  when its `identity` equals that of a `model_root` node and that package's admitted
  document declares `owner.node` as a population
  (`filament.meaning.model.population/v1`,
  [FR-208](../foundation/FR-208-filament-meaning-vocabulary.md)); otherwise it
  refuses `missing_declaration`/`missing-selection` at the node's `node_id`.
  The document the join reads is the one step 1 of "Model-owned members"
  admits, whose `populations` member lists one FCD semantic IR 2.0.0
  population per declared population: `identity`, `displayName`, `kind`,
  `members`, `extent`, `origin` and, optionally, `symmetric` (filament-core-data
  FR-141 and its semantic-ir population schema). A population's `identity` is
  its IR node identity, as FR-154 takes a declaration's IR node identity from
  FCD (FR-095).
  The owner join SHALL compare `owner.node` with the `identity` of each
  `populations` entry of the selected document. The reader SHALL build the
  population's node from that `identity`, and the node's `node_id` SHALL be the one
  "Identity" above derives from the declaration key. A selected document whose
  `populations` entry lacks an `identity` string, or carries a `node` member,
  SHALL refuse at step 1 as `invalid_model_binding`/`malformed-declaration` at
  stage `package_read` (FR-154), reported at the owner of the `model_root` node
  (`/semantic_graph/nodes/<i>/owner`) of the package whose document is read, before
  the owner join runs. The join reads no
  other population member (FR-154 and FCD own where the IR document declares a
  population and what else it carries). That covers a population owned by a node the document declares as another
  kind or does not declare, and a node of another model form owned by a
  population. A population declares no field, operation or relationship end,
  so a `field`, `operation` or `relationship_end` member whose declaring node
  is a population reference refuses `ill_typed`/`operator-ineligible`.
- **Use.** The node has family `population`. A `reference` term to it is
  operand 0 of `filament.op.model.all_instances` and `filament.op.model.lookup`,
  the positions the operation catalog gives the family, and the application
  lists the node in its `dependencies` as for any reference target. The
  application is otherwise as for a parameter operand: the `type_argument`
  member names the queried `T`, and the `result_type` is `Set<Reference<T>>`,
  or the `collection_bounds` `[0, N]` node over it when the unit authors a
  maximum `N` for the population (FSL FR-380). `N` belongs to the unit and not
  to the declaration, so it enters the package through the `result_type` and
  never through the population reference; two units that bound one population
  differently share its one reference node. `U`, the population's canonical
  member type (FR-153), is read from the selected document and is not carried.
- **Quantifier domain.** A population is a binding and not a collection. The
  `collection_kind` operand of `filament.op.collection.forall`, `exists`,
  `count`, `filter` and every other operation, and every other operand
  position, refuses a population-family term `ill_typed`/`operator-ineligible`.
  The domain of a clause `forall(o in allInstances<T>(M::P) : c)` is
  therefore three nodes: the population reference, the `all_instances`
  application over it, and the quantifier application whose operand 0
  references that application's node; the domain of the quantifier is the set
  the application returns.
- **Relation to `Population<O>[N]`.** The anonymous type form of
  FR-322-AC-62 types a population *binding*, a `value`/`parameter`
  node that a binder introduces and a caller supplies, and it names no
  declaration; it is also the node the `population` link of a
  `filament.op.model.reaches` application names, and a population reference
  there refuses `ill_typed`/`operator-ineligible` at `member.population`. A
  population reference is the operand when a clause names a declared
  population. Both have family `population` and fit the same operand
  position; the reader tells them by the referenced node, a
  `relation`/`population` node or a `value`/`parameter` node typed by a
  `bounded_domain`/`model_population`. The two forms are distinct: the
  `Population<O>[N]` form types a binding and names no declaration, and a
  declared population is a population reference.
- **Abstraction relations.** A `populations` entry of an
  `abstraction_relation` body
  ([FR-451](FR-451-checked-package-abstraction-relation-body.md)) targets this
  node, so the entry names the declaration key.

### Refinement row expressions

A `relation`/`refinement` body ([FR-375](../../functional/analysis/FR-375-declare-model-refinement.md))
holds each row expression (a field row, a step receiver or argument, a history
update) as a `SemanticTerm`: a `literal`, or a `reference` to a node whose body
root is an application, every composite subterm being its own node ("Body
grammar"). A **row node** of a refinement is a node that a chain of `reference`
terms, through application arguments and binding values, reaches from one of
that refinement's row expressions. The three forms below are application nodes
(`node_tag: "expression"`) they add no
member to the refinement body and no node form, and the
refinement node's `dependencies` already list their row expression targets. The
forms below are read over the concrete model
`acme/counter` (object type `Counter`, population `counters`, and the history
row `history Counter.seen: Int[0, 9] = 0`).

- **History read.** A history field is declared by one entry of the body's
  `histories` (`concrete_type`, `name`, `type`). It is no member of the concrete
  type: the type's declaration node keeps the body `aggregate{[]}` and declares
  no field of that name ([FR-375](../../functional/analysis/FR-375-declare-model-refinement.md)
  "History rows"), and no `field` member names it, so FR-378's "one field to
  every object" is a field of the refinement's analysis state and not of the
  concrete declaration. A read of it is the application with `operator` `query`
  (`semantic_form` `query`), identity `filament.op.refinement.history`,
  `laws` `[]`, `mode` `null`, `leaves` `[]`, and `member`
  `{kind: "history", declaration, name}`, where `declaration` is the model
  declaration node of the history's `concrete_type` and `name` its name.
  `arguments` is `[ref(r)]` for one term `r` of family `reference`, the
  receiver (the `self` parameter node of the row, or any other `Reference<T>`
  term), and `result_type` is the node of the history's declared `type`. The
  pre-state value of the field, `pre(seen)` of an update, is
  `filament.op.state.pre` (`pre_read`) over the read, as for any value. Its structural
  path is the application's alone: the operation identity, the member's
  declaration key and name, the receiver and the result type enter it, and
  neither the refinement node nor the history's initial value or updates
  does, because the refinement's body reaches this node and a path that held it
  would be circular. Two refinements that declare the same history of the same
  type therefore refer to one node id, and the graph holds that node once.
- **Population value.** A concrete population `C::p` that a row names is read
  as `allInstances<T>(C::p)`, the node `filament.op.model.all_instances` over the
  `relation`/`population` node of "Population references", whose owner is the
  population of the selected concrete model package; it is not a
  population-family term in any other position (a population is a binding, not
  a collection, "Quantifier domain"). `member` is `type_argument{declaration: T's
  model node}`. In a refinement row the `result_type` SHALL be the
  `collection_bounds` `[0, n]` node over `Set<Reference<T>>`, `n` the maximum the
  unit authors for the population (FSL FR-380): FR-376 types the form
  `Set<Reference<T>>[0, n]` and derives the bounds of `count` and `sum` from `n`,
  so the unbounded `Set<Reference<T>>` of "Population references" is not a
  population value of a row and refuses `ill_typed`/`operator-ineligible` at the
  application. The other forms of
  [FR-376](../../functional/analysis/FR-376-evaluate-population-valued-mapping-expressions.md)
  lower over that node, each binder `x` being a `value`/`parameter` node of type
  `Reference<T>` and an omitted `where` the `boolean` literal `true`:

  | FR-376 form | Nodes |
  | --- | --- |
  | `count(x in P where c)` | `filament.op.collection.count` over the population value, binder body `c`, `type_argument` and `result_type` the `Int[0, n]` node |
  | `exists(x in P where c)` | `filament.op.collection.exists` over the population value, binder body `c` |
  | `all(x in P where c)` | `filament.op.collection.forall` over the population value, binder body `c` |
  | `sum(x in P where c: e)` | `filament.op.collection.sum.<family>` over `F`, binder body `e`, `type_argument` and `result_type` the bounded type FR-376 derives |
  | `only(x in P where c: e)` | `filament.op.collection.only` over `F`, binder body `e`, `type_argument` and `result_type` the type node of `e` |

  where `F` is the population value when `where` is omitted and otherwise the
  `filament.op.collection.filter` application over it with binder body `c`.
  `filament.op.collection.only` takes one `collection_kind` operand and one binder,
  has a `result_type` equal to its `type_argument` member and to the bound of its
  binder (the `bound_is_member` constraint), and is defined at a collection of
  exactly one element; for any other collection the value is undefined with the
  reason `only-not-one` (FR-376). It does not lower through `map`, because
  `map` over a set collapses equal values and would count two objects with one
  value as one. A member other than the bound's type refuses
  `ill_typed`/`operator-ineligible`.
- **seq.** `seq(i in lo .. hi: e)` is the application with `operator` `collection`
  (`semantic_form` `collection`), identity `filament.op.collection.seq`, `member`
  `type_argument{declaration: E}` for `E` the type node of `e`, and `arguments`
  `[ref(lo), ref(hi), binding{name: i, value: ref(e)}]`, where `lo` and `hi`
  are terms of family `integer` whose type nodes are `integer_range` nodes with
  bounds `[lo_min, lo_max]` and `[hi_min, hi_max]`, and the binder `i` is a
  `value`/`parameter` node of type the `integer_range` node `[lo_min, hi_max]`
  (FR-376). The `result_type` is the `collection_bounds` `[0, m]` node over
  `Sequence<E>` with `m = max(0, hi_max - lo_min + 1)`. A bound whose type is not
  an `integer_range` node (an unbounded `Integer` has no `lo_min` or `hi_max`),
  or a `result_type` that is another node, refuses `ill_typed`/`operator-ineligible`
  at the application. For `seq(i in 0 .. 3: i)`, `m` is `4`.
- **Operation catalog.** The forms need three entries of
  `filament.checked-operation-catalog/v1` and one member kind, published exactly as
  follows:
  `filament.op.refinement.history` (operator `query`, one `reference` operand,
  result `member`, member kind `history`), `filament.op.collection.only` (operator
  `collection`, operands `collection_kind` and `binder`, result `member`, member
  `type_argument`, constraint `bound_is_member` on operand 1) and
  `filament.op.collection.seq` (operator `collection`, operands `integer`,
  `integer` and `binder`, result `sequence`, member `type_argument`, constraint
  `bound_is_member` on operand 2); the `history` member is `{kind: "history",
  declaration, name}` beside the `field` member of the closed `OperationMember`
  schema. The catalog and the V2 schema's `OperationIdentity` and `OperationMember`
  enumerate them together or not at all
  (FR-322-AC-17), so a reader that does not yet hold the entries refuses these
  identities `unknown-operation` and no earlier.
- **Refusals.** In the refinement step's row check
  ([FR-375](../../functional/analysis/FR-375-declare-model-refinement.md)
  "Reader order" step 5), a row node holding a `filament.op.refinement.history`
  application whose member (`declaration`, `name`) equals no entry of this
  refinement's `histories` (`concrete_type`, `name`) refuses
  `missing_declaration`/`missing-name` at the application's
  `/semantic_graph/nodes/{n}/body/operation/member/name`, and one whose
  `result_type` is not that entry's `type` refuses `ill_typed`/`type-mismatch` at
  `/semantic_graph/nodes/{n}/body/result_type`; both precede every operation
  refusal. In the operation stage a history read whose receiver is not a
  `reference` to the member's declaring type (or a type that conforms to it,
  "Reference conformance"), or that no refinement reaches as a row node,
  refuses `ill_typed`/`operator-ineligible` at the application. The
  operation-stage refusals of `filament.op.collection.only`, `filament.op.collection.seq`
  and the population value are at the application node
  too, `/semantic_graph/nodes/{n}`, even when the operand they examine is the
  `result_type` or the member, which a generic result-type check would locate at
  `/body/result_type`.
- **Relation to FSL FR-093 and FR-376.** FR-093's lowering table already has
  rows for `count`, `sum` and the population value (`AllInstances`), so those
  need no new row; it lacks exactly three: the history read, `only` and `seq`
  (an addition). The one new requirement on a row it already has is that the
  `result_type` of a population value in a refinement row is bounded `[0, n]`.
  Three statements conflict with the forms and are ruled here: FR-376's type `Set<Reference<T>>[0, n]`
  with `n` the universe size against "Population references"' optional authored
  bound (ruled: required in a row, and `n` is the authored bound, so the universe
  of FR-377 is the authored maximum); "Quantifier domain"'s population that is a
  binding and not a collection against FR-376's population name that denotes a set
  (ruled: the name is the `all_instances` application, never a population term in
  an operand position); and FR-378's history field "of every object" against a
  model declaration that holds no field of that name (ruled: a history is
  declared by the refinement alone, and read only through the history read).

## Structural leaf walk

The leaf walk of a compared type starts at that type with the empty path
and visits types in declaration pre-order:

- A text type is a **leaf**: it lists one entry at the current path.
- A record, a tuple and each member of a union are **anchors**; a
  `model`/`record_value_type`, `model`/`tuple_value_type` and a
  `model`/`variant_type` of family `union` are walked as the record, tuple and
  union they stand for, from the selected document ("Tuple value types and
  payload-bearing variant types"). A record
  visits each field's type in field declaration order under `field:<name>`.
  A tuple visits each position's type under `position:<i>`. A union visits
  its members in member declaration order, and each member's ordered
  payload types under the two segments `member:<Name>` then `position:<i>`,
  where `<Name>` is the member identifier and `i` is the index in that
  member's payload, even for a member with a single payload position. A
  member with no payload contributes no leaf.
- An `option`, `sequence`, `set`, `bag` or `ordered_set` visits its element
  type under `inner`.
- A float type (`float32`, `float64`) is a **leaf**: it lists one entry at the
  current path, with the law `ieee_profile` (the selected IEEE definition) and
  mode `null`. The walk lists a float leaf for every leaf source, so a set,
  bag or ordered set result whose element type holds a float lists it as well.
- Every other type contributes no leaf.

The walk SHALL visit every declared union member independently of the
active member of any operand value. `member:<identifier>` contains the
exact declared identifier from FR-440's union binding, followed by a
separate `position:<n>` segment whose index starts at zero and uses
canonical decimal spelling. No member sort, name normalization, union
node id, member ordinal or active-value tag enters the path. The path
names the payload relative to its enclosing union; the application's
operand and result types bind that union's identity. Distinct union types
may therefore have equal leaf lists without becoming the same type.

For the catalog's `operand:0`, `inner:0` and `result_inner` leaf sources,
the selected type starts at the empty path. Selecting a collection's
element through `inner:0` or `result_inner` adds no `inner` segment;
walking the collection type through `operand:0` does. `result_inner`
walks only a `set`, `bag` or `ordered_set` result's element type and yields
no leaves for a `sequence` result. For `filament.op.collection.contains`
over a map, `inner:0` selects the type node named by the map's `key` binding
and starts its walk at the empty path. Every text leaf carries its declared
profile and selected text definition, including a leaf beneath a member
that no operand value selects.

The walk keeps each record, tuple and union type node it is walking on the
current path as **open**, with `d`, the number of segments the path had
when the walk entered it. A record, tuple or union type node the walk
reaches while that same node is open is a **recursion leaf**: a cycle
through a `recursion_group`, which
[FR-143](../../functional/type-model/FR-143-evaluate-record-tuple-recursive-values.md)
admits when every recursion edge crosses a record field or a union member
payload position. The walk does not descend into it. When a text type is
reachable from that node, the walk lists the entry
`{path: p + ["recursion:<d>"], laws: [], mode: null}` at the current path
`p`, with `d` written as a canonical decimal string; when no text type is
reachable from it, the walk lists nothing for it. A text type is reachable
from a node when some finite sequence of field, position, member payload and
element steps, without regard to open nodes, leads from it to a text type.
This is the recursion leaf of
FSL FR-093 "Text leaves" rule 3, extended to unions. A recursion leaf
stands for the leaves of the type entered at the first `d` segments of its
path, re-rooted at its path. The
application is admitted: a recursion leaf, through a record, a tuple or a
union, is never `operator-ineligible`. A type reached twice along different
paths, with no cycle, is walked at each.

For `union Label { Named(Text[0,8;nfc]), Tagged(Integer, Text[0,8;nfc]), Empty }`
the text leaves are `["member:Named", "position:0"]` and
`["member:Tagged", "position:1"]`, and `Empty` has none. For
`union List { Cons(Integer, List), Nil }` the walk reaches `List` again at
`["member:Cons", "position:1"]`; no text type is reachable from `List`, so
`filament.op.structural.eq` over two `List` values is admitted with empty
`leaves`.

Each of these types reaches text, so its cycle lists a recursion leaf:

- record: for `record Node { label: Text[0,8;nfc]; next: Option<Node>; }`
  the leaves are `["field:label"]` with the `nfc` law and mode, then
  `["field:next", "inner", "recursion:0"]`;
- tuple: for `record Cell { item: (Text[0,8;nfc], Option<Cell>); }` the
  leaves are `["field:item", "position:0"]` with the `nfc` law and mode,
  then `["field:item", "position:1", "inner", "recursion:0"]`;
- union: for `union Chain { Link(Text[0,8;nfc], Chain), End }` the leaves
  are `["member:Link", "position:0"]` with the `nfc` law and mode, then
  `["member:Link", "position:1", "recursion:0"]`; over `Option<Chain>` they
  are `["inner", "member:Link", "position:0"]` and
  `["inner", "member:Link", "position:1", "recursion:1"]`.

Each recursion leaf carries `laws` `[]` and `mode` `null`.

### Union text-leaf vectors

These vectors settle the same U1–U7 leaf lists as
[FSL FR-093](ix://agent-ix/filament-spec-language/FR-093). They describe the
complete ordered leaves independently of node identity. The
selected text definition is `{authority: "agent-ix", identity:
"filament.value.text.unicode-17.0.0/v1"}`. `N(p)` denotes exactly
`{"path":p,"laws":[{"role":"text_profile","definition":{"authority":"agent-ix","identity":"filament.value.text.unicode-17.0.0/v1"}}],"mode":{"kind":"text_profile","value":"nfc"}}`;
`B(p)` differs only in mode value `"binary-utf8"`; `R(p)` denotes exactly
`{"path":p,"laws":[],"mode":null}`. Each path is an ordered JSON array of
literal UTF-8 segment strings, with no normalization, inserted separator
or escaping of the colon.

| Vector | Declarations and walked type | Complete leaves, in order |
| --- | --- | --- |
| U1 | `union Empty { None, Done }`; `Empty` | `[]` |
| U2 | `union Choice { Right(Text[0, 8; binary-utf8], Text[0, 8; nfc]), Left(Text[0, 8; nfc]), Empty }`; `Choice` | `B(["member:Right","position:0"])`, `N(["member:Right","position:1"])`, `N(["member:Left","position:0"])` |
| U3 | `union Wrapped { Item(Option<Sequence<Text[0, 8; nfc]>[0, 2]>), Empty }`; `Option<Wrapped>` | `N(["inner","member:Item","position:0","inner","inner"])` |
| U4 | `union Chain { End(Text[0, 8; nfc]), Next(Option<Chain>) }`; `Chain` | `N(["member:End","position:0"])`, `R(["member:Next","position:0","inner","recursion:0"])` |
| U5 | U4's `Chain`; `Option<Chain>` | `N(["inner","member:End","position:0"])`, `R(["inner","member:Next","position:0","inner","recursion:1"])` |
| U6 | `union Silent { End, Next(Option<Silent>) }`; `Silent` | `[]` |
| U7 | `union Link { End(Text[0, 8; binary-utf8]), More(Cell) }`; `record Cell { tag: Text[0, 8; nfc]; next: Link?; }`; `Link` | `B(["member:End","position:0"])`, `N(["member:More","position:0","field:tag"])`, `R(["member:More","position:0","field:next","inner","recursion:0"])` |

For U2, renaming `Left` to `Other` changes only `member:Left` to
`member:Other`; declaring `Left` before `Right` moves its leaf before
both `Right` leaves; swapping `Right`'s payload types exchanges the
profiles at `position:0` and `position:1`. Source `case` arm order changes
none of these lists. U4 expands to `End`'s text at every finite chain of
`Next` payloads with its `nfc` profile; U7 expands both profiles through
every finite `More`/`next` chain. The record and tuple examples above
retain their paths, profiles and order.

## Operation families, groups and constraints

This section is normative; the catalog file is its machine-readable copy and a
disagreement between them is a catalog defect, not a reader choice.

A type node's **family** is read from the type the node resolves to through its
`bounded_domain` base chain: `scalar_type` forms `boolean`, `integer`,
`rational`, `decimal`, `float32`, `float64`, `text`, `string`, `uuid`, `timestamp`, `clock_reference` (FR-829), `bytes` and `json_object` are their own family, a
`unit` and a `carried_quantity` are `quantity`, an enum is `ordered_enum` when its body's `ordered` is
true and `enum` otherwise; `composite_type` forms `option`, `record`,
`tuple`, `union`, `sequence`, `set`, `bag`, `ordered_set`, `map` and `reference` are
their own family; a `model`/`record_value_type` or `model`/`event_type`
declaration is `record`, a `model`/`tuple_value_type` declaration is `tuple`, a
`model`/`variant_type` declaration is `enum` (never `ordered_enum`) when none of
its cases carries a `payloadType` and `union` when one does, and
a model declaration node whose `semantic_form` is `object_type`, `process`,
`state_machine` or `systems_interface` is `object`; a `protocol`/`step_identity_type` node is `step_identity` ("Protocol step identity reads"). A `relation` node and a `model` node of any
other form have no family, so a term they type fits no operand position. An
`object` term is admitted only at a `field_owner` operand position and at
the `object` anchor position of `filament.op.state.clause`: `object` is a
member of no other group, so the `inner:0` result of
`filament.op.model.deref` is read only through a field projection ("Model-owned
members"), and a reference to an object type or to a `state`/
`operation_anchor` node (whose `semantic_type` is its context object type)
is admitted only as a state clause's anchor. The same holds for the node of a
process or a state machine, and for an anchor whose context is one.
The `type_argument` member of `filament.op.reference.upcast` names a
`Reference<T>` node, whose family is `reference`. A term's family is its
type's family, except that a function reference is `function`, a reference to a `relation`/`population` node is `population`,
a `dependency_reference` callee has family `function`,
an aggregate is `aggregate`, a binding is `binder` (whose *bound* is the
descriptor of its value), a clause application is `clause`, a temporal
formula application is `temporal`, and a reference to a `temporal`/`formula`
or `temporal`/`fairness` node has the family of its body's root application
([FR-370](FR-370-checked-package-temporal-clause-body.md)).

| Group | Families | Decision rule |
| --- | --- | --- |
| `any_value` | `boolean`, `integer`, `rational`, `decimal`, `float32`, `float64`, `text`, `string`, `uuid`, `timestamp`, `clock_reference`, `bytes`, `json_object`, `enum`, `ordered_enum`, `quantity`, `option`, `record`, `tuple`, `union`, `sequence`, `set`, `bag`, `ordered_set`, `reference`, `step_identity` | An operand position admits a term whose family is a member. |
| `any_term` | `any_value` plus `function`, `population`, `aggregate`, `binder`, `clause`, `temporal` ([FR-370](FR-370-checked-package-temporal-clause-body.md)) | Used only as the rest position of clause and call operations. |
| `exact_numeric` | `integer`, `rational`, `decimal` | Exact numeric operands of conversions. |
| `rational_promotable` | `integer`, `rational` | Operands promoted exactly by `n ↦ n/1` (FR-146, FR-149). |
| `ieee_float` | `float32`, `float64` | IEEE operands; `negate` per width, and no `eq`, `ne` or ordering identity. |
| `collection_kind` | `sequence`, `set`, `bag`, `ordered_set` | Collection operands and `element` members. |
| `collection_or_map` | `sequence`, `set`, `bag`, `ordered_set`, `map` | Operand 0 of `filament.op.collection.size` and `filament.op.collection.contains`. |
| `structural_kind` | `option`, `record`, `tuple`, `union`, `sequence`, `set`, `bag`, `ordered_set` | Structural comparison operands. |
| `enum_kind` | `enum`, `ordered_enum` | Enum operands. |
| `field_owner` | `record`, `object` | Operands of a `field` projection: a record value, or a dereferenced model object whose field the "Model-owned members" rule resolves. |
| `place_owner` | `reference` | The owner operand of a clock-place read (the place form of `filament.op.option.present`, `filament.op.option.slots` and `filament.op.clock_reference.ref`): a `Reference<O>` term written directly, `O` the place's owner type or one conforming to it; an `object` term, such as the `inner:0` result of `filament.op.model.deref`, refuses `ill_typed`/`operator-ineligible` at the owner operand ([FR-829](FR-829-carry-a-clock-place-reference-as-a-place-id-term.md) "Owner terms"). |

When operand 0 of `filament.op.collection.size` has family `map`, the
`type_argument` member names the Integer-family result type derived by FR-144
and FR-145. When operand 0 of `filament.op.collection.contains` has family
`map`, the reader SHALL resolve its bounded-domain base chain and require
operand 1 to have the original type node referenced by that map's `key`
binding, including any bound on the key type. A probe of a different type
node refuses `ill_typed`/`operator-ineligible` at
`/semantic_graph/nodes/{n}/body/arguments/1`, before the leaf check. The result
has family `boolean`.

An operand position or rest names a family or group; a supplied argument fits
exactly when its family is that family or a member of that group, the argument
count equals the positions (or is at least that with a rest), and every
constraint holds. The result form derives the application's result:
`<family>` that family; `operand:<n>` operand n's descriptor; `kind:<n>` operand
n's family (the element type comes from `result_type`); `inner:<n>` the element
type of operand n; `return:<n>` the return type of function operand n; `member`
the type the member names; `absence` `option` for mode `empty`, otherwise
`reference`; `arm_body` the type every arm body of a `case` application has
([FR-440](FR-440-checked-package-union-and-case-nodes.md)). The application's `result_type` must have the derived family and,
when the derived result names a type, be that same type node, except that the
`operand:1` result of `filament.op.control.let` also admits a `result_type`
that integer-contains operand 1's type node, and a `filament.op.control.if`
application's branches are checked against its `result_type` by "The `if`
check" ("Integer containment"); a clause result
is declared `boolean`. An `expression` or `function` whose body root is the
application has `semantic_type` equal to that `result_type`, or, as
"Results" under "Record conformance" states, a record type node that
`result_type` conforms to or a type node that integer-contains it. A `literal` term's
`type` must have a family its `value_kind` admits (`boolean`, `integer`,
`rational`, `decimal`, `float32_bits`→`float32`, `float64_bits`→`float64`,
`text`, `string`, `uuid`, `timestamp`, `bytes`, `json_object`, `enum`→`enum` or `ordered_enum`, `none`→`option`, `quantity`→`quantity`, `reference`→`reference`). Any failure is
`operator-ineligible`.

**Text literal membership.** A `literal` of `value_kind` `text` whose `type` is a
`bounded_domain`/`text_bounds` node (`Text[min, max; profile]`) is admitted only
when its `value` is a member of the type. The `value` is the *retained
sequence*: the reader applies no normalization and never rewrites it. Under
`nfc`, `nfd`, `nfkc` and `nfkd` the `value` SHALL already equal its own
normalization under the named form (FR-141, tables
`filament.value.text.unicode-17.0.0/v1`); `unicode-scalars` and `binary-utf8` have
none. Its length is FR-141's: the scalar count of the retained sequence, or its
UTF-8 payload byte count under `binary-utf8`, and the literal is a member when
`min <= length <= max`, both bounds inclusive. A `value` that is not in the
profile's normal form, a length below `min` and a length above `max` each refuse
`ill_typed`/`type-mismatch` at the literal's `value` member, that is
`/semantic_graph/nodes/{n}/body/value` for a root literal and the same member of
the literal's pointer in its node's `body` otherwise (the FSL
`TextLiteralOutsideBounds` check, FR-056). The family check precedes it: a `text`
literal whose `type` has no `text` family still refuses `ill_typed`/`operator-ineligible`
as above, and a `text` literal typed by a plain `scalar_type`/`text` node has no
bound. The refusal is `ill_typed`/`type-mismatch`, not FR-141's
`text_length_out_of_domain`, which is a runtime value refusal and not a package
refusal (`proposals/checked-package-v2/text-literal-vectors.json`, FR-322-AC-304).

The Option literals `none` and `absent` (FR-143 "The `absent` Option literal") lower
to one `literal` term with `value_kind` `none` whose `type` is a node of family
`option`, the `composite_type`/`option` node of the `Option<T>` the position
expects; the spelling is not carried. No type node stands for a clock, so for an
`Option<Clock>` place no such literal exists in the package: `self.v = absent` over
`v: Option<Clock>` has no package form: it is the excluded drop ("Forms the package
excludes", `CW-03`), refused by the producer and carried by no node.

The fit rule has one exception besides record conformance ("Record
conformance"), **event equality**: `filament.op.structural.eq` and
`filament.op.structural.ne` refuse an application whose operand 0 type node is,
or contains at any depth through option, tuple, union and collection element
positions, a `model`/`event_type` node, though the family is in
`structural_kind` and `same_type` holds. FR-208 gives an event type no
equality, and no record, field or parameter holds an event (FR-208-AC-9), so an
event node reaches a compared type only through an event-invariant clause body.
It is an exception to the fit rule, not a constraint kind: the catalog entries
are unchanged, and the reader applies it at the application's
`operator-ineligible` check.

The native scalar families `string`, `uuid` and `timestamp` each have the
identities `filament.op.<family>.eq` and `filament.op.<family>.ne`:
`filament.op.string.eq`, `filament.op.string.ne`, `filament.op.uuid.eq`,
`filament.op.uuid.ne`, `filament.op.timestamp.eq` and `filament.op.timestamp.ne`. Each
takes two operands of its own family, has result `boolean`, carries no law, no
mode, no member and no leaves, and decides equality by the canonical payload,
so equality is reflexive, symmetric and transitive and `ne` is its negation.
UUID and Timestamp equality is FR-149's (FR-149-AC-14); String equality is FSL
FR-056's "Checked native String and UUID leaves" (FR-056-AC-23): two `string`
values are equal exactly when their Unicode scalar sequences are identical,
with no normalization or case folding. `string` is not `text`: it has no text
profile, so a `text_profile` law or mode on a `string` identity refuses at
the law and mode steps of the reader order above, and a `string` operand of a
`filament.op.text.*` identity pins no text profile and refuses
`invalid_package`/`operation-mode-type-mismatch`. `string` also has the six
text-to-number conversions `filament.op.string.to_integer`, `to_decimal`,
`to_rational`, `to_float32`, `to_float64` and `to_quantity`, catalogued as
FR-478 states beside their `filament.op.text.to_*` counterparts; a
text-to-number conversion is a `convert`, so its `rounding` mode, when its
target has one, is pinned by the result type alone. These families have no
ordering, no arithmetic and no other operation identity: an ordering or
arithmetic identity over them refuses `ill_typed`/`operator-ineligible`
(FR-149-AC-16 for UUID and Timestamp).

The native scalar families `bytes` and `json_object` have the identities
`filament.op.bytes.eq`, `filament.op.bytes.ne`, `filament.op.json_object.eq` and
`filament.op.json_object.ne`, each with two operands of its own family, result
`boolean`, no law, no mode, no member and no leaves, deciding equality by the
canonical payload, so equality is reflexive, symmetric and transitive and `ne`
is its negation. The family `bytes` also has `filament.op.bytes.length`, one
`bytes` operand and result `integer`, the number of octets of the operand, and
`filament.op.bytes.concat`, two `bytes` operands and result `bytes`, the octets of
operand 0 followed by those of operand 1, so that
`length(concat(a, b)) = length(a) + length(b)` and `concat` is associative with
the empty sequence as identity. The V2 schema enumerates these six identities in
`OperationIdentity`, so a package that applies them validates. `json_object` has no operation identity beyond
`eq` and `ne`, and `bytes` none beyond these four: an ordering, arithmetic,
member-access or any other identity over either family refuses
`ill_typed`/`operator-ineligible`. A `bytes` operand of a `filament.op.string.*` or
`filament.op.text.*` identity, and a `string` or `text` operand of a
`filament.op.bytes.*` identity, refuses the same, because there is no conversion
between the families. `Duration` introduces no family and no identity: its
operations are the quantity identities of FR-142 over `Quantity<s>`.

**Equality-stable types.** A type is *equality-stable* when an equality
application is admitted over two operands of it: a type of family `boolean`,
`integer`, `rational`, `decimal`, `text`, `string`, `uuid`, `timestamp`,
`bytes`, `json_object`, `enum`, `ordered_enum`, `quantity`, `reference` or
`step_identity` (each through its own `eq` identity), a type of family `float32` or `float64` (through
`filament.op.ieee.numeric_equal`, with `!=` its `filament.op.boolean.not`), and a
type of a `structural_kind` family through `filament.op.structural.eq` when no
leaf at any depth is a `model`/`event_type` node. IEEE values have no `eq`
or `ne` identity (`filament.op.ieee.numeric_equal`, `total_order` and
`bit_identical` are three distinct identities), and a `function`, `population`, `object` or
`aggregate` term is not a value type. A requirement that a key, a comparison
or a map position needs a type "over which `=` is admitted" means exactly an
equality-stable type. A `bounded_domain` node is of its base type's family,
so a bounded integer, decimal, rational, text or collection is
equality-stable exactly when its base type is. The FIFO key of
[FR-465](FR-465-checked-package-protocol-declaration-bodies.md) needs more:
a *FIFO-key-stable* type ([FR-726](FR-726-admit-bounded-message-types-and-fifo-key-stable-keys-on-a-channel.md)),
an equality-stable type with no `float32` or `float64` leaf at any depth,
because a key groups messages by equality and IEEE `numeric_equal` is not
reflexive on NaN.

**Scalar literal values.** The `value` of a `string`, `uuid`, `timestamp` or
`quantity` literal has one spelling, the canonical
payload of its native, as [FSL FR-056](ix://agent-ix/filament-spec-language/FR-056)
"K2 canonical native payloads" defines it: a `uuid` is 32 lowercase ASCII
hexadecimal digits grouped `8-4-4-4-12` with four hyphens; a `timestamp` is the
canonical decimal text of a signed 128-bit nanosecond count on the POSIX epoch
scale, `0` or an optional `-` followed by a nonzero digit and further digits,
within `-170141183460469231731687303715884105728` through
`170141183460469231731687303715884105727`; a `string` is its exact Unicode
scalar sequence as a JSON string, with no normalization. A `value` in any other
spelling (a `uuid` with uppercase digits or no hyphens, a `timestamp` of `-0`,
`+1`, `01`, empty text or outside the range, a `string` whose `value` is not a
JSON string) refuses `invalid_package`/`invalid-value` at the literal's
`value`. A `bytes` literal's `value` is a JSON string of lowercase ASCII
hexadecimal digits, two per octet in sequence order, the empty string for the
empty sequence (`""`, `00ff`; not `00FF`, `0`, `0x00` or `00 ff`). A
`json_object` literal's `value` is a JSON string holding the RFC 8785 (JCS)
serialization of one JSON value whose text is already canonical: the string
parses as a JSON value with no repeated member name at any depth, and
serializing the parsed value under JCS (members sorted by UTF-16 code unit
order of their names, no insignificant whitespace, strings and numbers as
ECMAScript serializes them) gives the string again, so a number is written as
the shortest ECMAScript spelling of its IEEE binary64 value (`{"a":1,"b":[true,null]}`;
not `{"b":[true,null],"a":1}`, `{"a": 1}`, `{"a":1.0}`, `{"a":1e2}`, a number
that is not the shortest spelling of the binary64 it rounds to such as
`9007199254740993`, text that is not one JSON value, or a repeated name; `[]`, `3`,
`"x"` and `null` are admitted).
A `bytes` or `json_object` `value` in any other spelling refuses
`invalid_package`/`invalid-value` at the literal's `value`. A `Duration` literal is a
`quantity` literal over the `scalar_type`/`unit` node of `s`, its `value` the exact
rational number of seconds, spelled as any quantity magnitude is. A `quantity` literal's `type` is the `scalar_type`/`unit` node of its
unit (family `quantity`) and its `value` is the exact rational magnitude: the
canonical decimal integer when the denominator is 1, otherwise
`numerator/denominator` in lowest terms with a denominator above 1 and a sign
only on the numerator (`3`, `-5`, `1/1000`; not `03`, `+3`, `2/4`, `3/1`, `2.5`). A `rational` literal's `type` is a `scalar_type`/`rational` node and
its `value` is its exact value in the same canonical magnitude spelling
(`0`, `1`, `-3`, `1/2`), so one rational has one spelling: `2/2`, `1/1`,
`02`, `+1`, `2/4` and `1/0` refuse `invalid_package`/`invalid-value` at the
literal's `value`. The spelling is read after the literal's family check, so a literal
whose `type` is not its kind's family refuses `ill_typed`/`operator-ineligible`
even when its value is also non-canonical.

A `decimal` literal's `type` is a `scalar_type`/`decimal` node or a
`bounded_domain`/`decimal_range` node (family `decimal`) and its `value` is the
decimal string of its coefficient `c` and scale `s` as written, keeping the
scale: the digits of `|c|` with the decimal point placed `s` digits from the
right, padded on the left with zeros so that at least one digit precedes the
point, no point when `s` is `0`, and `-` only before a nonzero `c`
(`1.25` for `(125, 2)`, `0.05`, `10`, `0.00`, `-0.5`; not `.5`, `1.`, `+1.5`,
`01.5`, `-0.0`, `1e2` or `1/4`). Two literals of one type with one magnitude
and different scales (`1.0` and `1.00`) are two values and two nodes. For a
`decimal_range` type, membership of the literal is decided by its value under
FR-140, not by the written coefficient or scale: the value is normalized, its
membership scale is `s* = max(s, smin)`, and it is a member exactly when
`s* <= smax` and its membership coefficient `v x 10^s*` lies in `[lo, hi]`.
`5` is therefore a member of `Decimal[-1000, 1000; 1, 2]` (`s* = 1`, `c* = 50`),
and `1000.00` is a member of `Decimal[0, 1000; 0, 2]` (normalized `1000`,
`s* = 0`); the written spelling stays as written and is the literal's
identity. A `value` that is not a member, like a `value` in any other spelling,
refuses `invalid_package`/`invalid-value` at the literal's `value`, after the
family check.

A `float32_bits` literal's `value` is the IEEE 754 binary32 bit pattern of its
value and a `float64_bits` literal's `value` the binary64 bit pattern, each as a
JSON string of lowercase ASCII hexadecimal digits with no `0x` prefix and no
separators: 8 digits for `float32_bits` and 16 for `float64_bits`, the most
significant octet first and leading zeros kept (`3f000000`, `00000000`;
`3fe0000000000000`, `8000000000000000`). Every such string is a bit pattern, so
the infinities, signed zeros and every NaN payload are distinct values with
distinct spellings. A `value` in any other spelling (an uppercase digit, a `0x`
prefix, 7 or 9 digits for `float32_bits`, 15 or 17 for `float64_bits`, a
decimal numeral such as `0.5`, or a value that is not a JSON string) refuses
`invalid_package`/`invalid-value` at the literal's `value`, after the family
check as for every scalar literal.

**Reference literal values.** A `reference` literal is a reference literal
([FR-480](../../functional/type-model/FR-480-check-and-resolve-reference-literals.md)).
Its `type` is the `composite_type`/`reference` node over a `model`/`object_type`
declaration node, and its `value` is the object identity as lowercase
hexadecimal, two digits per byte, at least one byte. A `value` with an
uppercase digit, an odd number of digits, a non-hexadecimal character or no
digit refuses `invalid_package`/`invalid-value` at the literal's `value`. A
`reference` literal typed by a reference node over any other declaration kind
refuses `ill_typed`/`operator-ineligible`. The literal carries no universe and
no object type component: a subject binding fixes both (FR-480).

| Constraint | Decision rule |
| --- | --- |
| `same_family` | The two named operands have equal families. |
| `same_type` | The two named operands resolve to the same type node. |
| `conforming_reference` | The two named `reference` operands conform: they resolve to the same type node, or their object types conform one to the other as "Reference conformance" below decides. |
| `conforming_upcast` | The named `reference` operand and the `type_argument` member resolve to the same type node, or the operand's object type conforms to the member's object type, in that direction, as "Reference conformance" below decides. |
| `reference_edge` | The `field` member is a reference edge between the two named `reference` operands, as "Reaches over a field" above decides. |
| `same_dimension` | Operand 0's unit and the `type_argument` member's unit carry the same `dimension_node_id`. |
| `inner_type` | Operand 1's family is the element family of collection operand 0 and, when operand 1 names a type, the same element type node, or, when that element type is a record type, a record type node that conforms to it ("Record conformance"). |
| `member_of` | Operand 0 resolves to the member's declaring type, or, when that type is a record type, to a record type that conforms to it ("Record conformance"). |
| `member_family` | The member's type family is the named family or a member of the named group. |
| `bound_family` | The bound of binder operand n has the named family or group. |
| `bound_is_member` | The bound of binder operand n resolves to the same type node as the `type_argument` member. |
| `carried_member` | The `type_argument` member resolves to a `scalar_type`/`carried_quantity` node. The constraint names no operand (its `operands` list is empty) and no family (`family` `null`). |
| `exact_conversion` | FR-149 classifies operand 0's type to the member type as exact. |
| `range_narrowing` | FR-149 classifies it as range narrowing: a checked obligation that the value lies in the target range (`unproved-range` when not proved), never rounding; `mode` is `null`. |
| `rational_narrowing` | FR-149 classifies a rational-to-rational conversion as rational narrowing: a checked obligation that the reduced numerator and denominator lie in the target bounds (`unproved-range`); `mode` is `null`. |
| `scale_reduction` | FR-149 classifies it as scale reduction to a decimal; among exact-numeric conversions this is the only one that rounds, and it requires a `rounding` mode. An FR-478 `filament.op.text.to_decimal` or `filament.op.string.to_decimal` conversion also rounds, under its target's non-`exact` mode. |
| `promotes_exact` | Every named operand is in `rational_promotable` and is promoted exactly to its rational value before the operation. |
| `uniform_rest` | Every rest argument has the same family. |
| `union_arms` | The rest arguments are exactly one arm per member of operand 0's union, in member declaration order, each with as many binders as that member's payload arity, each binder typed by its payload position ([FR-440](FR-440-checked-package-union-and-case-nodes.md)). |

FR-149 classifies a conversion from declared bounds alone, first match wins:
**exact** when every source value is a target value (an integer range into
`integer` or a containing range; a range into rational or decimal bounds whose
numerators, denominators or coefficients at the minimum scale contain it;
contained rational bounds; a decimal into rational bounds covering its
coefficients and `10^scale_max`; a decimal into a decimal whose scale range
contains its own and whose coefficients contain its own, zero included when the
minimum scale widens); **scale reduction** when the target is `decimal` and the
source is a decimal of larger maximum scale, an unbounded decimal or rational,
or a rational whose maximum denominator exceeds 1; **rational narrowing** for
any other rational-to-rational conversion; **range narrowing** for any other
conversion from `integer`, from a decimal to a rational or decimal, from a
bounded rational to an integer type or (denominator bound 1) a decimal, or from
a decimal of scale 0 to an integer
type. Every other pair has no conversion. `filament.op.numeric.convert` requires
exact, `filament.op.numeric.narrow` range narrowing,
`filament.op.rational.narrow` rational narrowing and
`filament.op.numeric.convert_rounding` scale reduction.

A mode kind in `type_pinned_modes` (`rounding` for `decimal`, `float32`,
`float64` and `quantity`; `text_profile` for `text`) is pinned by each operand
type (a binder's bound) and the result type, or by the result type alone for a
`convert`; a type without a `rounding` binding pins `exact`. The pins must be
one value equal to `mode.value`, else `operation-mode-type-mismatch`. So
`filament.op.quantity.convert`, `filament.op.collection.sum.quantity` and
`filament.op.collection.sum.carried_quantity` carry a `rounding` mode that must
agree with the quantity types, and
`filament.op.collection.set`, `bag`, `ordered_set`, `map`, `flat_map`, `flatten`
and `filament.op.collection.convert` carry the text leaves of a keyed result's
element type.

**Carried-quantity conversion.** A `filament.op.quantity.convert` application
whose `result_type` is a `scalar_type`/`carried_quantity` node (FR-142 "Carried
quantity") is admitted when operand 0 is a `quantity` typed by a unit node or by
a `carried_quantity` node, the unit of operand 0 and the `unit` of the result
carry the same `dimension_node_id`, and its `rounding` mode equals the result
node's `rounding`. A `mode` that differs from that value, or is `null`, refuses
`invalid_package`/`operation-mode-type-mismatch` at the application, decided before a result of
another dimension, which refuses `ill_typed`/`operator-ineligible`. The application
publishes no rounding other than the node's: the node pins the mode, so a
conversion to a unit node pins `exact`. A carried quantity as an operand of
any other quantity operation refuses `ill_typed`/`operator-ineligible`;
`filament.op.collection.sum.carried_quantity` below is the one exception.
At evaluation, under mode `exact`, a value off the carrier's grid refuses
`inexact_conversion`/`inexact-conversion` at the application (FR-142 "Carried
quantity"); a `rational_range` carrier has no grid, so a conversion into it
never refuses `inexact_conversion` and a value outside its numerator or
denominator bounds refuses `rational_out_of_domain`/`outside-domain`.

**Carried-quantity sum.** `filament.op.collection.sum.carried_quantity` is the
`sum<N>` of FR-142 "Carried quantity sum", whose `N` is a carried type. Its
catalog entry is: operator `collection`; operands `collection_kind` then
`binder`, with no rest; result `member`; no law; mode kind `rounding`; member
`type_argument`; the constraints `member_family` `quantity`,
`carried_member`, which names no operand, and `bound_is_member` over operand 1; and no leaves. It
differs from the entry of `filament.op.collection.sum.quantity` only by
`carried_member`, so the catalog itself, not prose alone, sends a carried
`type_argument` to this identity. A reader SHALL admit an application of it
when all of the following hold:

- its `type_argument` member names a `scalar_type`/`carried_quantity` node
  `Q`;
- the bound of its binder operand is the node `Q` itself, so that the summand
  has the unit, carrier, carrier bounds and mode of `Q`;
- its `result_type` is `Q`; and
- its `mode` is `{kind: rounding, value: m}` with `m` the `rounding` of `Q`.

A reader SHALL refuse such an application at the application, in the order of
`filament.native.diagnostics/v1` step 6 (operation refusals), as follows:

- a `laws` entry: `invalid_package`/`operation-law-mismatch`;
- a `null` mode: `invalid_package`/`operation-mode-mismatch`, the entry naming
  the mode kind `rounding`;
- a `rounding` mode that is not the one value the binder bound and the
  `result_type` pin, or a binder bound and `result_type` that pin two values
  (a carried node pins its `rounding`, a unit node `exact`):
  `invalid_package`/`operation-mode-type-mismatch`, by the type-pinned mode
  rule above, which reads the binder bound and the result type and not the
  `type_argument`;
- with the pinned mode agreeing, a `type_argument` that names no
  `carried_quantity` node (a unit, compound-unit or bounded-quantity node
  included): `ill_typed`/`operator-ineligible`, the `carried_member`
  constraint failing;
- with the pinned mode agreeing, a binder bound that is not the
  `type_argument` node `Q` (a carried quantity of another unit, of another
  carrier kind, of another carrier bound or of another `rounding`, or a unit
  node): `ill_typed`/`operator-ineligible`, the `bound_is_member` constraint
  failing; and
- with the pinned mode agreeing, a `result_type` that is not `Q`:
  `ill_typed`/`operator-ineligible`, the `member` result form failing.

`filament.op.collection.sum.quantity` whose `type_argument` names a
`carried_quantity` node refuses `ill_typed`/`operator-ineligible`, so each
carried sum has exactly one identity. Evaluation is FR-142's: the exact sum of
the magnitudes, never rounded under any `rounding`, with the carrier's bounds
decided after each addition and FR-145's located undefined outcome for a
running total outside them. The wire carries no evaluation result.

`filament.op.quantity.negate` is the unary quantity negation of FR-142 "Quantity
negation": one `quantity` operand, result `operand:0` (the operand's own unit
type), and no law, mode, member, constraint or leaves. It takes no `rounding`
mode, because negation is exact, and its operand is a non-affine unit's
quantity.

**Quantity scaling.** `filament.op.quantity.scale` and
`filament.op.quantity.scale_div` are FR-142 "Quantity scaling", the product and
the quotient of a quantity and an exact number. Each is an application of
operator `binary` with exactly two arguments, in the order quantity, factor,
whatever the source order (`2 * d` and `d * 2` are one node): argument 0 is a
`quantity` typed by a `scalar_type`/`unit` node of a non-affine unit or by a
`scalar_type`/`compound_unit` node, and argument 1 is of the `exact_numeric`
group (`integer`, `rational` or `decimal`). The catalog entry of each is operator
`binary`, operands `["quantity", "exact_numeric"]`, no rest, result `operand:0`
(the quantity operand's own unit type), and no law, mode, member, constraint or
leaves; it takes no `rounding` mode, because scaling is exact. A third or a
missing argument, a factor of another family (a `float64`, a `quantity`), a
quantity argument that is a carried quantity or of an affine unit, and a
`result_type` other than argument 0's type each refuse
`ill_typed`/`operator-ineligible` at the application; a `mode` value refuses
`invalid_package`/`operation-mode-mismatch` and a `laws` entry
`invalid_package`/`operation-law-mismatch`. The catalog and the V2 schema's
`OperationIdentity` enumerate the two identities together, directly after
`filament.op.quantity.pow` (FR-322-AC-17).

**Quantity integer power.** `filament.op.quantity.pow` is the integer power of
FR-142 (source `e ^ n`, the shared grammar's complete-V1 `power` production):
an application of operator `binary` with exactly two arguments, in the order
base, exponent, and no law, mode, member, constraint or leaves.

- Argument 0, the base, is a `quantity` typed by a `scalar_type`/`unit` node
  whose unit is not affine (FR-142: a nonzero composed offset to its root) or
  by a `scalar_type`/`compound_unit` node.
- Argument 1, the exponent, is an integer literal: a `reference` to a
  `value`/`literal` node of `value_kind` `integer` typed by the builtin Integer
  node, written as a graph child as "Integer literal operands" requires of a
  literal outside the six integer operations. Its `value` is the canonical
  decimal-integer text of "Scalar literal values", of any magnitude: no machine
  width bounds it (FR-142: `2 m ^ 18446744073709551616` is a well-formed
  power). The exponent is a literal because it fixes the result type.
- `result_type` is the `scalar_type`/`compound_unit` node of FR-142's power
  result unit for exponent `n`: the root-unit terms a multiplication forms for
  the base (the base's own terms when it is typed by a compound unit), each
  exponent multiplied by `n`, zero exponents dropped, in the node's term
  order. The result is that compound-unit node for every `n`: for `n = 0` it
  is the dimensionless node `["scalar_type", "compound_unit"]`, and for
  `n = 1` over `Quantity<ms>` it is the node of `s` to the power 1, never the
  unit node of `ms` or of `s`. `2 m ^ 2` and `2 m * 2 m` name one result node.
  A declared unit with an equal base-dimension map is reached only by an
  explicit `filament.op.quantity.convert`.
- A third or a missing argument; a base that is not a `quantity`, is a
  carried quantity or is of an affine unit; an exponent that is an inline
  `literal`, a reference to any node other than such a `value`/`literal` node
  (a parameter, an application, a literal of another `value_kind` or type);
  and a `result_type` other than that node each refuse
  `ill_typed`/`operator-ineligible` at the application. A `mode` value refuses
  `invalid_package`/`operation-mode-mismatch` and a `laws` entry
  `invalid_package`/`operation-law-mismatch`, in the reader order of
  "Operation families, groups and constraints".
- Evaluation is FR-142's: the base in its canonical root raised to `n`, with
  `x ^ 0` exactly one for every `x`, a zero base under a negative exponent
  undefined, and applies the FR-142 value limits to each semantic operand and
  result. The wire carries no evaluation result.

## Identity and validation

A checked package is identified by its `name` and its contents compared
structurally (`name` above). Runtime inputs, backend availability, filesystem
paths, display ordering and diagnostic rendering are not part of the package. A
strict reader first validates the `contract_version` document-type tag, closed
wire shape and canonical bytes, then admits the graph. A domain package's
identity names the document the reader reads and is recorded by its `model_root`
node. A model carries no digest and the reader makes no content check of that
document ("Model-owned members" step 1). A document whose `contract_version` is not
`filament.checked-package/v2` is not a checked package. Such a document, missing or duplicate
members, out-of-domain values, cross-domain substitutions,
unknown required features and non-canonical encodings refuse before consumption.
An unknown object member is a V2 refusal. An unrecognized `node_tag` refuses
as `unsupported_node_tag` (FSL ADR-013 O-14, QC-19). QSpec revises the closed
`node_tag` set in place; a reader refuses a `node_tag` outside the set
explicitly with `unsupported_node_tag` rather than admitting or inferring it.
A reader refuses a document with any other `contract_version` as
`unknown_contract_version`, the refusal that the document is not a checked
package, and infers nothing from its content. Exact selected resource limits are admitted;
one-over-limit input returns an incomplete resource disposition without a
partial checked package.

**Versions of this contract.** `contract_version` is the document type, not a
revision number. A revision of the closed sets and rules above, including an
in-place revision of the `node_tag` set, is published as a release of the
standard, and because the reader is closed every such extension is a breaking
release ([FR-660](../../functional/ecosystem/FR-660-version-the-wire-the-published-files-and-the-consumer-facades.md)).
The document type changes only when bytes admitted under it would be read with
a different meaning. A producer writes, and a reader admits, the document type
of the standard release it pins through Cargo; the facts a consumer reads from a
producer's public API about an admitted package are listed in the consumer-fact
inventory (FR-661, consumer fact `CF-IR-01` for the document type).

**Integers.** An integer *value*, meaning a literal's `value` of `value_kind`
`integer` and so every range or cardinality bound, is an `IntegerString`, the
canonical decimal string, at every magnitude. A *counter*, meaning an
`operation.member` `position`, is a JSON number when its value is at most
2^53-1 (9007199254740991), and its canonical decimal string otherwise
(FSL ADR-013 O-09). A `node_id.ordinal` is always a JSON number and has the one
bound 2^53-1 ("Structural node identity").

### Source-byte integrity (removed)

A source reference names a source document by its `authority` and `identity`
pair alone, wherever the package names one: each `lock.sources` entry, the
`source` of each `source_map` region, of each `refinement_step_rows` region and
of each `diagnostics.entries` locus. The package carries no digest, claim or
hash of any source's bytes, and the reader verifies no source byte. A
`source_integrity` member on any of these references is an unknown member of a
closed object. FR-322-AC-319 to FR-322-AC-341, which once specified such a
claim, are retired. The owner join and source-map
agreement check (FR-322-AC-52) are unchanged.

### Temporal clock bindings

`temporal_bindings` carries the typed clock selection for each occurrence of a
temporal declaration whose selected profile requires a clock configuration. A
*temporal declaration* is a `temporal`/`temporal_clause` node or a
`protocol`/`compensation` node (operator `compensate`, FR-466), whose
`within` window is a selected temporal declaration with its own clock name, or a
`protocol`/`control` node of operator `await` (FR-466), whose `clock` and
`within` window make it a clocked declaration of its own, or a
`claim`/`hyperproperty` node (FR-402), whose traces each read their own
clock ("Hyper clause rows" below). It is a
top-level checked-package member, not a semantic-graph node. When no
`temporal`/`temporal_clause` node selects one of the clock-configured profiles,
no `compensation` or `await` node selects one in its own body, and no
`claim`/`hyperproperty` node has a
clock-configured profile, the member is absent; when present, it is a non-empty array. Absence never
supplies a default clock or configuration for a temporal declaration that
requires one.

The clock **name** and the selected `temporal_profile` law are arguments of the
clause body, so they belong to the node and are the same for every occurrence
of it. The clock **configuration** is not in the body: structurally equal
clauses share one node, and each source declaration selects its own
configuration (period, epoch, unit, sequence authority or timestamp unit).
For clauses, the binding is therefore keyed by claim occurrence, one row for
each claim occurrence of a clause node; two claim occurrences of one clause
node may carry different configurations. Compensation and await rows bind
declaration occurrences, as stated below.

Each row is exactly the closed object below; the selected profile is not
repeated in the row. A row keyed by a `temporal`/`temporal_clause` node also
carries `source_unit` ("Clause source unit" below), and a hyper row carries
`trace` ("Hyper clause rows" below):

```json
{
  "declaration": {"package": "<package>", "path": ["<segment>"], "ordinal": 0},
  "occurrence": 0,
  "clock": {"kind": "event_position", "sequence_authority": "<name>"},
  "clock_name": "<name>",
  "source_unit": {"authority": "<authority>", "identity": "<identity>"}
}
```

`declaration` is a structural `NodeRef` equal to the `node_id` of exactly one
`temporal`/`temporal_clause` declaration node (FR-370), of exactly one
`protocol`/`compensation` node (FR-466), or of exactly one `protocol`/`control`
node of operator `await` (FR-466), or of exactly one `claim`/`hyperproperty`
node (FR-402). A compensation window is keyed by the
compensation node's own `node_id`, and an await's window by the await's own
`node_id`; no `attempt` or other control node keys a row. A hyper clause's
rows are keyed by its `hyperproperty` node, never by its body wrapper
("Hyper clause rows" below). It is not the referenced `temporal`/`formula` expression node,
the model root, or a `timed_model` node: those identities do not identify the
temporal declaration's selected clock. `occurrence` is the ordinal of one
occurrence of that node: a `claim` occurrence of a clause or of a
`hyperproperty` node, the `declaration`
occurrence of a compensation or of an await. The row is read by its exact key: (`declaration`, `occurrence`) for every
row except a `hyperproperty` node's, and (`declaration`, `occurrence`,
`trace`) for a hyper row ("Hyper clause rows" below). A reader never selects
a row by array position, clock name, formula contents, or path-name
inference. Rows are in ascending order of structural `NodeRef`, then
`occurrence`, then, for hyper rows, the trace's position in the node's
`quantifiers` order, and each key occurs at most once.

`clock_name` is the exact non-empty text value of the clause body's `clock`
argument (the second argument of `filament.op.temporal.clause`, FR-370), or, for a
compensation row, of the compensation node's `clock` text argument (the fifth
argument of `compensate`, FR-466), or, for an await row, of the await's `clock`
text argument (its second argument, FR-466), or, for a hyper row, the clock
name "Hyper clause rows" gives it; every row of one node carries the same
`clock_name`, except that the rows of a finite-domain hyper clause agree per
occurrence (below). A reader uses this typed member directly; it never parses a
legacy `clock:` prefix or derives the name from the profile identity.

`clock` is exactly one closed alternative, with no omitted or extra members:

| `kind` | Remaining members | Selected `temporal_profile` definition |
| --- | --- | --- |
| `event_position` | `sequence_authority`: non-empty name | `filament.temporal.event-position.false-extension/v1` |
| `fixed_sample` | `epoch` and `period`: exact typed numbers; `period` is positive; `unit`: non-empty name | `filament.temporal.fixed-sample.false-extension/v1` |
| `timestamped_event` | `timestamp_unit`: non-empty name | `filament.temporal.timestamped-event.finite-window/v1` |
| `timed` | `unit`: non-empty name | `filament.temporal.timed/v1`, for a clause over a trace subject only (below) |

For a `temporal`/`temporal_clause` node, the reader resolves `declaration`,
reads the `temporal_profile` law on its `filament.op.temporal.clause`
application, and requires that law to equal the matching
`lock.profile_selections` entry.
A compensation node and an await have no `temporal_profile` law of their own
(FR-464 "An `await` or a `compensate` reads a clock role"): each instead
selects its governing definition through its required body member
`temporal_profile`, as "Control temporal-profile selection" below specifies.
The member is not a second operation law. A `hyperproperty` node's profile is
its body wrapper's law under a
`behaviours` domain and the `temporal_profile` member of its own body aggregate
under a finite domain ("Hyper clause rows" below); each value must equal a
matching lock selection. The
selected definition determines exactly the `clock.kind` above. The profile's
trust and identity are provided by that existing lock selection and the
referenced law, control-body member or typed hyper-body member;
`temporal_bindings` adds no revision, history, artifact
provenance, or separate authentication record. The reader exposes the admitted
row by reference as typed clock configuration data, without reparsing the wire
or rechecking the profile selection during later reads.

**Control temporal-profile selection.**

Every `protocol`/`compensation` node and every `protocol`/`control` node of
operator `await` SHALL carry `temporal_profile` in its application body,
including when its profile requires no clock configuration. The member is
one closed `DefinitionRef` `{authority, identity}` with both texts non-empty.
FR-464 defines its place in the closed body. The producer SHALL write the
control's actual source-selected temporal definition. The member is not an
argument, an operation law or a `NodeRef`; it adds no dependency or operand
slot. It is the one carrier of this selection. A `temporal_bindings` row
SHALL NOT repeat it: the existing closed row shapes remain unchanged.

The member is required even when the profile requires no row. A body without
it has no admitted earlier shape. Strict wire validation refuses a missing member,
`null`, a non-object, a reference object missing either child or carrying an
extra child as `malformed_wire` at
`/semantic_graph/nodes/{n}/body/temporal_profile`. A non-string or empty
`authority` or `identity` refuses `malformed_wire` at that child's pointer.
The member on another application is `malformed_wire` at that body's pointer.
These member-specific loci qualify FR-464's node-level locus for its other
protocol layout refusals. A copy on a temporal row is an extra row member and
refuses `malformed_wire` at that row, as AC-359 requires.

Within the existing coverage traversal, before deciding coverage for each
compensation or await, the reader SHALL perform these joins in order:

1. If the lock has no row of role `temporal_profile`, refuse the existing
   `missing_declaration`/`missing-selection` at
   `/semantic_graph/nodes/{n}` (FR-464-AC-11).
2. Otherwise require exactly one lock row whose role is `temporal_profile`
   and whose `definition` equals the body's member in both `authority` and
   `identity`. Zero or multiple equal matches refuse
   `invalid_package`/`operation-law-unselected` at
   `/semantic_graph/nodes/{n}/body/temporal_profile`. A selected label with
   an authority that no matching lock row carries refuses here. Another
   clause's or control's reference is not a substitute.
3. Resolve the matched member's native interpretation: its `identity` must
   equal one of [FR-250](../temporal/FR-250-temporal-semantic-profile.md)'s five
   labels byte for byte, as
   [FR-370](FR-370-checked-package-temporal-clause-body.md#profile-check) states.
   An unknown label refuses `unknown_profile`/`unsupported-selection` at
   the member, before coverage or clock-kind comparison.

The label fixes the interpretation; the complete reference identifies the
selection. Different authorities with the same native label therefore remain
different selected references of the same kind when each is selected by the
lock. A typed reader SHALL retain and lend the complete admitted reference
with its control, including when the control requires no clock row. It SHALL
NOT replace that reference with a profile-kind enum. The member is canonical body
material, so changing either text changes the node's body and the checked
package's structural value under the existing node-identity rules.

Neither lock order nor clock kind nor the number of clock-configured profiles
elsewhere in the lock supplies a missing association. No profile is inferred
from a row, a clock name, another declaration or a default. Row coverage is
then decided from this control's authenticated profile alone: each declaration
occurrence under event-position, fixed-sample or timestamped-event has exactly
one row; an occurrence under infinite-trace or timed has none. A missing
required row has CB-03's `invalid_package`/`timed-node-reference` refusal at
the node's `/semantic_graph/nodes/{n}/body`. A row for a control whose profile
requires none refuses that same code and cause at
`/temporal_bindings/{i}/clock/kind`, before
per-row name and kind checks. In particular, a timestamped-event row whose
control selects infinite-trace is such a forbidden row. The first failing
control in the existing coverage traversal decides the one refusal; this is
not a new global pass over unrelated protocol-body checks.

After coverage succeeds, row `clock_name` is compared with that control's
own clock text before configuration kind is compared with that same
authenticated profile, preserving CB-05 and CB-06 and their loci below.
The existing original strict-admission work and storage allowance pays each
new selection visit, comparison and retained-reference allocation before it
proceeds; denial publishes no partial profile fact and starts no new budget.

`epoch` and `period` use the closed tagged exact-number form `{kind:
"integer", decimal}` or `{kind: "rational", numerator, denominator}`;
integer components use canonical decimal strings and rational denominators are
positive. The rational components are in lowest terms. `period` is a strictly
positive exact number. The authority and unit values are non-empty strings
compared byte-for-byte; no trimming, normalization or alias resolution occurs.

`filament.temporal.timed/v1` has two cases, decided by the clause's subject.

- **Timed-model subject: no row.** A timed clause over a model subject takes
  its time binding from the model and never has a `temporal_bindings` row; its
  `clock_name` is `model-time`. The checked package's `timed_model` root and its
  `time_source` provide the model time binding and exact time unit (FR-415); the
  reader joins that source to the clause's model subject. Such a clause without a
  matching timed-model source refuses `invalid_package`/`timed-node-reference` at
  its clause body, and a `temporal_bindings` row for it refuses the same code and
  cause at that row.
- **Trace subject: one `timed` row.** A timed clause over a trace subject has
  exactly one `temporal_bindings` row per occurrence whose `clock_name` is the
  clause's clock role (FR-090 "Clock names") and whose `clock` is `{kind:
  "timed", unit}`, the time unit the caller's clock selection binds the role to
  ([FR-540](../../functional/temporal/FR-540-supply-clock-configurations-by-clock-role.md)).
  The time-stamped positions and their admitted order remain inputs to the
  temporal profile at run time ([FR-541](../../functional/temporal/FR-541-evaluate-timed-claims-over-a-recorded-timed-trace.md)),
  not configuration in the package. A missing row, a `timed` row whose
  `clock_name` is `model-time` or `model-steps`, and a `timed` row for a clause
  over a model subject each refuse `invalid_package`/`timed-node-reference` at
  the clause body or the row.

The other three profile kinds retain their existing row requirements unchanged.

**Clause source unit.** A temporal clause's clock row names the source unit
that declares the clause. A row whose `declaration` is a
`temporal`/`temporal_clause` node SHALL carry `source_unit`, the source owner
identity of that unit, in the (`authority`, `identity`) form of a
`lock.sources` entry. A reader SHALL resolve the row's `timestamp_unit`, and
every other unit name the clause owns, in that unit (FR-778). It SHALL NOT
infer the declaring unit from the clause's subject, the source map, the order
of `lock.sources` or the position of any node. A clause over a `Reference` to
a model declaration that another unit's selected model declares is still
declared by its own unit, and resolves its unit names there. A unit name that
is not the FCD identity of a unit an admitted domain package declares (such as
`ix://acme/rpc/unit/ms`, which resolves to that package's model-owned node,
FR-778-AC-2), and that the declaring unit does not declare, refuses
`missing_declaration`/`missing-name` at the unit name (FR-778), even when
another unit of the package declares it.

In the row visit, after the occurrence join and before the repeated-key
check, the reader SHALL check `source_unit`. A `source_unit` that is not one
of the package's `lock.sources` refuses `invalid_package`/`invalid-value` at
`/temporal_bindings/{i}/source_unit`. FR-322 uses that cause where a source
reference disagrees with the lock or the source map (FR-322-AC-52). A clause
row without `source_unit` refuses `invalid_package`/`timed-node-reference`
at `/temporal_bindings/{i}`. So does a `source_unit` on a row whose
`declaration` is a compensation, an await or a `hyperproperty` node.

A temporal clause is declared in exactly one source unit, so every
`temporal_bindings` row of one clause node SHALL name the same `source_unit`.
In the same row visit, after its lock join, a clause row whose `source_unit`
differs from that of the clause node's first row, in the rows' ascending
(`declaration`, `occurrence`) order, refuses
`invalid_package`/`timed-node-reference` at that row, `/temporal_bindings/{i}`. The clause's aggregate bounds and every other unit name
the clause owns resolve in that one unit.

**Hyper clause source unit.** A hyper clause may carry duration bounds and
other unit names of its own, under a finite domain as under `behaviours`, so
it has a unit scope like a temporal clause: one source unit declares it, and
every unit name it owns resolves there. Its clock rows are per trace and are
keyed by the `hyperproperty` node, and they carry no `source_unit`: the
unit belongs to the clause, not to a trace, and one unit per clause is
written once. The carrier is the clause's own occurrence record, its
`claim_names` row ("Claim declaration names"): a `claim_names` row whose
`declaration` is a `claim`/`hyperproperty` node SHALL carry `source_unit`,
the source owner identity of the declaring unit in the (`authority`,
`identity`) form of a `lock.sources` entry, and a row of any other
declaration SHALL NOT carry it. A reader SHALL resolve each unit name the
hyper clause owns, the `timestamp_unit` of each of its `temporal_bindings`
rows and the unit of every duration bound in its body wrapper or its
finite-domain body, in that unit, exactly as "Clause source unit" and FR-778
resolve a clause's, and SHALL NOT infer the unit from the clause's subjects,
the source map, its `declaration_region`, the order of `lock.sources` or
the position of any node. A `source_unit` that is not one of the package's
`lock.sources` refuses `invalid_package`/`invalid-value` at
`/claim_names/{i}/source_unit`; a hyper row without it refuses
`invalid_package`/`timed-node-reference` at `/claim_names/{i}`, and a
`source_unit` on a row of any other declaration refuses the same at that
row. Every `claim_names` row of one `hyperproperty` node SHALL name the same
`source_unit`; a later row that differs refuses
`invalid_package`/`timed-node-reference` at `/claim_names/{i}`. These checks
run in the `claim_names` row visit, after the occurrence join and before the
repeated-key check. A hyper clause's units SHALL be resolved only after
its `claim_names` rows pass these checks: the reader resolves no
`timestamp_unit` of the clause's `temporal_bindings` rows and no duration
bound of its body while its `source_unit` is missing or refused, so those
refusals come before any unit refusal of the clause. A hyper clause whose body or rows read a unit name the
declaring unit does not declare, and that is not the FCD identity of a unit
of an admitted domain package, refuses `missing_declaration`/`missing-name`
at the unit name (FR-778), even when another unit of the package declares
it. A unit name of a `behaviours` row derived from a model (`step`,
FSL FR-640) is a non-empty name checked as FR-778 checks a row with no
duration window, unless the clause holds a duration bound.

**Hyper clause rows: one per quantified trace.** A hyper clause relates
several traces, and each trace's positions are its own: under a `behaviours`
domain they are the steps of the model the trace's alias selects, and under a
finite domain (FR-191) they are the states of one trace of the supplied
population (FR-739), read in lockstep. Each trace therefore has its own clock
row. The rows are keyed by the clause's `claim`/`hyperproperty` node
(FR-402): for each `claim` occurrence of the node, one row per quantifier
Group, carrying the extra member `trace`, the Group's `variable` text exactly.
The key of a hyper row is (`declaration`, `occurrence`, `trace`); hyper rows
ascend by `declaration`, then `occurrence`, then the Group's position in the
node's `quantifiers` order. A row of any other declaration carries no `trace`
member.

The `hyperproperty` node, not its body wrapper, keys the rows because its
identity holds the quantifier prefix and the wrapper's does not. The wrapper
holds the body's formula, a slot parameter, the fixed clock and activation,
and empty captures and fairness (FR-402 "Body wrapper"), so two hyper clauses
with equal bodies and different prefixes (reversed quantifiers, another alias
for one variable, a variable only the `match` block reads) are two
`hyperproperty` nodes that share one wrapper, and each node's rows follow its
own Groups in its own order. A body wrapper therefore has no
`temporal_bindings` row of its own: its `claim` occurrences are covered by
the rows of the `hyperproperty` nodes that reference it, and a row whose
`declaration` is a body wrapper refuses `invalid_package`/`timed-node-reference`
at `/temporal_bindings/{i}/declaration`, as a wrong-kind declaration does.
The rows never read the wrapper's `over` target: a wrapper whose body reads
no slot parameter ranges over the `model`/`model_root` node of the clause's
first subject (FR-402 "Body wrapper"), and its node keeps one row per
quantifier Group under each `claim` occurrence, keyed and ordered exactly as
above, whether or not the clause has an object parameter.

- **Behaviours domain.** The node has rows when its wrapper's
  `temporal_profile` law selects one of the three clock-configured profiles,
  and that law is the profile a row's `clock.kind` is checked against; under
  any other profile the node has no rows. Every row of the node carries the
  wrapper's clock text as its `clock_name` (`model-steps`), and its `clock` is
  the configuration derived for that trace from the model subject the Group's
  alias selects, by the rule the producer applies to a single-trace clause
  over that model (the event-position `sequence_authority` is that model's
  declaration identity text).
- **Finite domain.** A finite-domain clause selects a finite-trace profile
  (FR-191), each of which is clock-configured, so the node always has rows.
  Its body is a Boolean expression and it has no wrapper or clock argument
  (FR-402). The `hyperproperty` node's body aggregate SHALL carry a top-level
  `temporal_profile` member with the selected definition's exact
  `{"authority": <authority>, "identity": <identity>}` value. The reader
  SHALL require that definition to equal exactly one `lock.profile_selections`
  entry whose `role` is `temporal_profile`, and SHALL check every row's
  `clock.kind` against that definition. It SHALL refuse an absent lock match as
  `invalid_package`/`operation-law-unselected` at
  `/semantic_graph/nodes/{N}/body/temporal_profile`, and a row with a kind that
  does not match as `invalid_package`/`timed-node-reference` at
  `/temporal_bindings/{i}/clock/kind`. A missing member, or a member matching
  more than one `temporal_profile`-role lock selection, refuses
  `invalid_package`/`operation-law-unselected` at the same member pointer. The
  member is absent under a `behaviours` domain, whose wrapper law remains
  authoritative: a `behaviours`-domain hyperproperty body that carries
  `temporal_profile` refuses `invalid_package`/`invalid-value` at the member. As
  FR-322-AC-462 does for a misplaced `boundary` member, a `temporal_profile`
  member on any node other than a `claim`/`hyperproperty`, a
  `protocol`/`compensation` of operator `compensate` or a `protocol`/`control`
  of operator `await` refuses `malformed_wire` at that node's body
  (`/semantic_graph/nodes/{N}/body`). The `temporal`/`temporal_clause` of
  TCB-20 remains refused here. The two protocol forms use their own member
  joins ("Control temporal-profile selection"), not the hyperproperty joins.
  A member that is not
  exactly a DefinitionRef is a closed-schema failure and refuses
  `malformed_wire` (no cause) at the failing schema pointer: the member
  (`/semantic_graph/nodes/{N}/body/temporal_profile`) for a non-object or an
  extra field, and its `/authority` or `/identity` child for an empty value.

  These hyperproperty member checks apply to every package, whether or not it has
  `temporal_bindings`, and run in this order, each before any later check of
  the same node or of the rows: (1) shape and placement are schema-level
  (`malformed_wire`, above), checked as the node body is read; (2) a `behaviours`-domain hyperproperty
  carrying the member refuses `invalid-value`; (3) the lock join refuses
  `operation-law-unselected` for a missing, unmatched or ambiguous member.
  Checks (1) to (3) all precede the FR-402 hyperproperty step, because the
  reader runs the whole binding check before that step; (4) the row-coverage
  and row checks, including the row `clock.kind` join, follow it.

  Its traces are
  trace subjects, so its clock name is a clock role
  (FR-090 "Clock names"): the domain binder `t` of `t in Q bounded N`, the one
  role every trace of the clause reads. Every row of one occurrence carries
  that role as its `clock_name` and the one configuration the caller binds
  the role to as its `clock`. The binder is not an argument of the node, so
  two occurrences of one node may carry different roles, and the reader checks
  the rows of one occurrence for agreement instead of against a node argument.

The rows of one occurrence may hold equal configurations (two traces of one
model, a finite-domain clause, or a fixed-sample clause whose derived
configuration does not depend on the model) or distinct ones (traces of two
models under event-position), and they are written all the same, so a
consumer reads each trace's clock by its key and never by inference from
another trace. Deriving a configuration from a model is the producer's rule:
the reader compares no `clock` with a model, a subject or a population, and
admits distinct configurations within one occurrence as it admits equal ones.

The reader SHALL require, for every `claim` occurrence of a `hyperproperty`
node that has rows, exactly one row per quantifier Group, keyed by its
variable. It refuses `invalid_package`/`timed-node-reference` at
`/temporal_bindings/{i}/trace` a hyper row with no `trace` member, a `trace`
naming no Group variable of that node, and a `trace` on a row whose
declaration is not a `hyperproperty` node; `invalid_package`/`conflicting-definition`
at the later row `/temporal_bindings/{i}` a repeated (`declaration`,
`occurrence`, `trace`) key; `invalid_package`/`timed-node-reference` at
`/temporal_bindings/{i}/trace` a hyper row out of quantifier order, one whose
`declaration` and `occurrence` equal its predecessor's and whose `trace` comes
earlier in the node's `quantifiers` order than the predecessor's; `invalid_package`/`timed-node-reference` at the
node's `/semantic_graph/nodes/{N}/body` a missing trace row; and, for a
finite-domain node, `invalid_package`/`timed-node-reference` at
`/temporal_bindings/{i}/clock_name` a row whose `clock_name` differs from the
first row of its occurrence. A replay recompile serves each trace from its own
row, so a relation between traces of two models replays under exactly the
configurations it was proved under.

A row for an absent or wrong-kind declaration, an `occurrence` that is not an
occurrence of the stated role, a repeated key, a row out of order, a missing row
for a clock-configured temporal declaration, a mismatching clock name, or a kind
inconsistent with its selected profile is refused; no clock, parameter or profile
is substituted. After aggregate order validation and before per-node joins, the
reader visits the rows in array order and checks each row in full before the
next: first its declaration join, then its occurrence join, then its
`source_unit` ("Clause source unit" above), then whether its key repeats an
earlier row, then whether it is in order. An absent or wrong-kind
declaration refuses `invalid_package`/`timed-node-reference` at
`/temporal_bindings/{i}/declaration`; an `occurrence` that is not a `claim`
occurrence of a clause or a `hyperproperty` node, or the `declaration` occurrence of a compensation or an
await, refuses the same code and cause at `/temporal_bindings/{i}/occurrence`; a repeated
key ((`declaration`, `occurrence`), or (`declaration`, `occurrence`, `trace`)
for a hyper row) refuses `invalid_package`/`conflicting-definition` at the
later row `/temporal_bindings/{i}`; a row that sorts before its predecessor
refuses `invalid_package`/`timed-node-reference` at
`/temporal_bindings/{i}/declaration` when its declaration sorts first, at
`/temporal_bindings/{i}/occurrence` when the declarations are equal, and at
`/temporal_bindings/{i}/trace` when both are equal and its trace comes
earlier in the quantifier order.
The reader then requires exactly one row for every
clock-configured temporal declaration occurrence, and for a `hyperproperty` node
exactly one row per trace of each occurrence: every `claim` occurrence of
every clock-configured `temporal_clause` that is not a body wrapper, every `claim`
occurrence of every `hyperproperty` node that has rows (one row per quantifier
Group), and the `declaration` occurrence of
every `compensation` node and of every `await` control node whose own body's
authenticated `temporal_profile` is one of the three clock-configured profiles (a
compensation always carries its `within` window, and an await its `clock` and
`within`, FR-466). A missing row refuses `invalid_package`/`timed-node-reference`
at the first such node's own `/semantic_graph/nodes/{N}/body`, where `N` is its
graph index and "first" is the lowest graph index among clauses,
`hyperproperty` nodes, compensations and awaits. After coverage, the reader checks rows in array order. For each row
it compares `clock_name` before checking the configuration kind against the
selected profile: a name mismatch refuses
`invalid_package`/`timed-node-reference` at
`/temporal_bindings/{i}/clock_name`; a profile/configuration kind mismatch
refuses with the same code and cause at `/temporal_bindings/{i}/clock/kind`.
Clause, hyper, compensation and await rows share one array in one ascending order and
these checks apply to a compensation row and to an await row unchanged: two
compensations, or a compensation and an await, sharing a model, profile and
clock name have two rows. The closed schema refuses a row without
`occurrence`, and an `occurrence` that is not a non-negative integer, as
`malformed_wire`, at the row and at the member respectively.

`temporal-clock-binding-vectors.json` publishes one full checked-package
positive for each configuration kind and the schema-invalid unknown-kind,
missing-member and wrong-type cases. Its schema-valid semantic refusals cover a
missing required row, absent and wrong-kind declaration references, and a
repeated row. Further semantic refusals cover a clock-name mismatch and a
profile/configuration kind mismatch, with their exact row loci and check order.
Its `finite_hyper_profile_cases` publish one finite-hyper acceptance and the
profile-not-selected and clock-kind refusal in FR-322-AC-464 (TC-2028), and the missing, ambiguous, misplaced and malformed member refusals (TCB-17 to TCB-24).
The multi-clause positive has two distinct declaration `NodeRef`s with the same
model, selected profile and clock name; their formula references distinguish
the structural keys, and the rows are in ascending `NodeRef` order. Its `compensation_cases` (`CB-01` to `CB-08`,
FR-322-AC-305) publish a clause beside two compensation windows, compensations
alone, and the missing-row, repeated-row, clock-name, clock-kind and wrong-kind-declaration
refusals of a compensation row; the wrong-kind declaration is a `send` control.
Its `await_cases` (`AW-01` to `AW-06`, FR-322-AC-305) publish an await beside a
compensation sharing its model, profile and clock name, an await alone, and the
missing-row, repeated-row, clock-name and clock-kind refusals of an await row,
which are `CB-03` to `CB-06` applied to an await. Its `source_unit_cases`
(`SU-01` to `SU-05`, FR-778-AC-8 to FR-778-AC-12) publish a clause over a
`Reference<Order>` of a selected model and a clause over a source record, both
resolving `ms` in their own unit, and the refusals of a unit declared only by
the subject's unit, of a `source_unit` that is no lock source, and of two rows of one clause naming different units. The selected
profile, configuration kind, and clause clock name agree in every single- and
multi-clause positive. `temporal-clock-occurrence-vectors.json` publishes the
per-occurrence cases `BO-P1` to `BO-R9`: twins of one node with different and
with equal configurations, the schema-invalid `occurrence`, and the reader
refusals for an uncovered and an unowned occurrence, a repeated key, a row
out of order, the per-row order, and the clock name and kind of a second
occurrence. The vector files are the
machine-readable form consumed by the QSpec qualification test.

### Temporal clause names

A `temporal`/`temporal_clause` node is identified by its structure: its body
holds the clock, activation, captures, fairness, formula and profile, and no
name (FR-370). Two source clauses that are structurally equal therefore share
one node, and each is one `claim` occurrence of it with its own ordinal and its
own source region. The declared name of a clause belongs to the occurrence, not
the node, so a checked package carries it in `temporal_clause_names`. The
member is not a graph node and changes no `node_id`, as `temporal_bindings`
and `schedulability_claims` do not. A name is never stored in the node's
`declaration` member: the schema refuses a `declaration` on every `temporal`
node, and a reader refuses one on a `temporal_clause` node as
`invalid_semantic_graph` at `/semantic_graph/nodes/{N}/declaration`, as before.

`temporal_clause_names` is absent when the graph has no `temporal_clause`
node and otherwise is a non-empty array with one row for every `claim`
occurrence of every `temporal_clause` node that is not a body wrapper.
A body wrapper (FR-402) is the `temporal_clause` node a
`claim`/`hyperproperty` node's `body` references. It has no row. The hyper
clause's declared name and declaration region are carried by the
`claim_names` rows of its `hyperproperty` node ("Claim declaration names"),
because that node's identity holds the quantifier prefix and the wrapper's
does not: two hyper clauses with different prefixes share one wrapper, so a
name on the wrapper could not tell them apart. A body wrapper's `claim`
occurrences are covered by those rows, as its clock is covered by the
node's `temporal_bindings` rows. Each row is exactly:

```json
{
  "declaration": {"package": "<package>", "path": ["<segment>"], "ordinal": 0},
  "occurrence": 0,
  "name": "<identifier>",
  "declaration_region": {"source": {"authority": "<authority>", "identity": "<identity>"}, "start": 0, "end": 0}
}
```

`declaration` is the local structural `NodeRef` of the `temporal`/`temporal_clause`
node; `occurrence` is the ordinal of one of that node's `claim` occurrences;
`name` is the clause's declared name, one identifier of the identifier
grammar of `declaration.qualified_name` segments, matched byte for byte. The
name is the identifier the source writes at the clause's declaration; it is
never derived from a source region, a source map entry, a `NodeRef` path, a
requirement label or the formula. Rows are unique by (`declaration`,
`occurrence`) and sorted by structural `NodeRef` and then occurrence, the order of
`schedulability_claims`. A name is not a node-identity input: renaming a clause
changes no `node_id` and no node, and two clauses that differ only in name
remain one node with two occurrences. Two occurrences of one node may carry
any two names, equal or distinct; the package does not enforce the uniqueness of
declared names and the reader does not compare names across rows; uniqueness is a
rule of the source language.

The closed schema refuses a row with a missing `declaration`, `occurrence` or
`name` member as `malformed_wire` at the row, a row with any other member as
`malformed_wire` at the row, and a `name` that is not an identifier (an empty
string, a qualified path such as `a::C`, or any other JSON kind) or an
`occurrence` that is not a non-negative integer as `malformed_wire` at that
member. After the clock-binding checks above and before the FR-370 clause-body
joins, the reader visits rows in array order and checks each row in full before
the next: first its declaration join, then its occurrence join, then whether its
key repeats an earlier row, then whether it is in order. A `declaration` that
names no node of the graph, a node that is not a `temporal_clause` or a body wrapper refuses
`invalid_package`/`invalid-value` at `/temporal_clause_names/{i}/declaration`;
an `occurrence` that is not one of that node's `claim` occurrences, whatever
role it holds under another, refuses the same code and cause at
`/temporal_clause_names/{i}/occurrence`; a repeated key refuses
`invalid_package`/`conflicting-definition` at the later row; a row out of
canonical order refuses `invalid_package`/`invalid-value` at the later row. A row
that repeats a key and a later row with an absent declaration therefore refuse at
the repeated key, and a row that repeats a key and also descends refuses as a
repeated key. After every row has passed, a `claim` occurrence with no row, or a
missing member in a graph that holds a clause, refuses
`invalid_package`/`invalid-value` at `/temporal_clause_names`; a descent in the
rows is therefore reported before an uncovered occurrence.
Each visited row consumes one validation visit from the caller's finite reader
budget, as for `schedulability_claims`.

The reader exposes each admitted row by reference as the typed declared name of
the (`declaration`, `occurrence`) pair. A consumer reads the name of an occurrence
only from this member and never from the claim occurrence's source region,
which covers only the name token and carries no text.

**What is per node and what is per occurrence.** Per node, because they are
arguments of the clause body and so part of its structural identity: the clock
name, the selected `temporal_profile` law, the activation, captures, fairness and
formula. Per occurrence, because each source declaration supplies its own: the
declared name (this member) and the clock configuration (`temporal_bindings`,
"Temporal clock bindings"). Two structurally equal clauses are one node with two
occurrences, two names and two bindings, which may differ in configuration.
`temporal_bindings` and `temporal_clause_names` both cover every `claim` occurrence
of every clause, and are checked by the same per-row rules.

`temporal-clause-name-vectors.json` publishes, over
`fixtures/positive-timed-clause-nodes.json`, the admitted single named clause,
the admitted shared node with two occurrences and two distinct names, each with
its own binding row, and a rename that changes no node; the schema-invalid rows;
and the schema-valid reader refusals for an absent row member, an uncovered
occurrence, an absent and a wrong-kind declaration, an unowned occurrence, a
repeated key, an out-of-order pair, the per-row order and the order of repeated
key, order and coverage. The vector file is the machine-readable
form consumed by the QSpec qualification test; the reader that decides it is
filament-contract-ir's.

### Claim declaration names

A state clause, a refinement, a component composition and a non-temporal claim are named by the
source that declares them, and an analyze or replay request names the claim
it asks about by that name. The graph does not carry the name for every such
node: a `state`/`state_clause` node is an application node identified by its
structure (FR-341), so two structurally equal clauses outside every
recursion group share one node, and a
`claim` node's `declaration` member holds no alias-free path for a claim
declared inside a nested scope. A consumer that holds only the package bytes,
such as the analysis of a selected package, could therefore not resolve
`{"claim": "NotAboveThree"}` to a node. `claim_names` carries the names, so
the package alone resolves every claim a source request can name, and
analysis over the package resolves the same claims as analysis over its
source. Like `temporal_clause_names`, which keeps naming temporal clauses,
the member is not a graph node, changes no `node_id`, no node and no
`source_map` entry, and is no digest or hash input (FR-201): a package that
holds no claim-bearing node is unchanged, and the member is added beside the
existing rows.

`claim_names` is absent when the graph has no name-eligible `state`/`state_clause`,
`relation`/`refinement`, `correspondence`/`component_composition` or `claim` node other than a `claim`/`value_validity` or `claim`/`operation_contract`
node (a compiler-derived requirement record that no source declaration
introduces and no request names, FR-825), and otherwise is a non-empty array
with one row for every `declaration` or `claim` occurrence through which a
source declaration introduces such a node. A state clause carrying FR-341's
`imported_operation` is not name-eligible: it has no unit declaration, is
excluded from name-row coverage and lookup, and a supplied `claim_names`
row targeting it refuses `invalid_package`/`invalid-value` at that row's
`declaration`. Its authenticated claim occurrence remains directly eligible
for consuming-use coverage as defined above. Each ordinary name row is exactly:

```json
{
  "declaration": {"package": "<package>", "path": ["<segment>"], "ordinal": 0},
  "occurrence": {"role": "claim", "ordinal": 0},
  "name": "<identifier>",
  "qualified_name": ["<scope>", "<identifier>"],
  "declaration_region": {"source": {"authority": "<authority>", "identity": "<identity>"}, "start": 0, "end": 0}
}
```

A row whose `declaration` is a `claim`/`hyperproperty` node also carries
`source_unit`, `{"authority": "<authority>", "identity": "<identity>"}`, the
unit that declares the hyper clause ("Hyper clause source unit"); no other
row carries it.

`declaration` is the local structural `NodeRef` of the claim-bearing node;
`occurrence` is the `{role, ordinal}` key of one of that node's `declaration`
or `claim` occurrences; `name` is the identifier the source writes at the
declaration, one identifier of the `declaration.qualified_name` segment
grammar, matched byte for byte; `qualified_name` is the declaration's
package-local path from the package root, its segments the declaring scopes
and its last segment `name`, written with no model or import alias, so two
declarations in different scopes that share a `name` are told apart. The name
and path are those the source writes; they are never derived from a source
region, a `NodeRef` path, a requirement label or the clause body. Rows are
unique by (`declaration`, `occurrence`) and sorted by structural `NodeRef` and
then occurrence key, the order of `temporal_clause_names`. The package writer
(S8) writes the member from the checked unit's declarations.

**Composition declaration names.** A
`correspondence`/`component_composition` node SHALL carry its declared
composition name in `declaration.qualified_name` and exactly one
`claim_names` row, keyed to its `declaration` occurrence at ordinal 0. The
row's `qualified_name` SHALL equal the node's
`declaration.qualified_name`, and its `name` SHALL be that path's last
segment. Its `declaration_region` SHALL be the whole composition
declaration, equal to the single region of that declaration occurrence.
The node's `node_id.path` SHALL equal this declaration path under
"Structural node identity": a top-level `compose Sys` has path `["Sys"]`,
not a derived correspondence path. No other `correspondence` form becomes
eligible for `declaration` or `claim_names` under this rule.

A consumer SHALL resolve a composition by these admitted names. For
default source-order selection, the consumer SHALL order composition
declarations by their `declaration_region` source's position in
`lock.sources`, then start byte, then end byte. The consumer SHALL NOT
derive a composition name from a structural path, expression-origin label
or source text. The member coordinates in
[FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md)
give the source order of the composition's members separately from this
declaration order.

**Composition fixed-point profile.** A `correspondence`/
`component_composition` body's required `composition_profile` is `null` when
the source composition has no `using` profile, or the exact
`{authority, identity}` `DefinitionRef` selected by that source alias. The
reader SHALL require a non-null value to equal exactly one
`lock.profile_selections` row with role `composition_profile`; the only
definition in this slice is `{authority: "agent-ix", identity:
"filament.composition.guarantee-powerset/v1"}`. A wrong role, unselected,
ambiguous or differing identity refuses `invalid_package`/
`operation-law-unselected` at the body's `/composition_profile`. A body with
`null` cannot authorize a cyclic fixed-point composition, even if the lock
contains an unused composition profile. The selected DefinitionRef is part of
the composition item's request identity, so a result for another profile
cannot be reused. The V2 schema requires this member and admits only `null` or
a closed `DefinitionRef`.

**Rows of one declaration.** Names are unique per source declaration, not
per row. One declaration can introduce several occurrences: a step relation
has a `declaration` and a `claim` occurrence of its node; a hyper clause has a
`claim` occurrence of its `hyperproperty` node (its body wrapper has no name
row, "Temporal clause names"); and a producer that conjoins several clauses
into one derived `state_clause` node gives that node one `claim` occurrence
per contributing clause declaration, so a contributing declaration has rows
on its own node and on the derived node. A row's *declaration key* is its
`declaration_region`, compared as (`source`, `start`, `end`): every row a
declaration introduces carries the region of that whole declaration, and two
distinct declarations never span the same bytes. The `declaration` `NodeRef`
cannot be the key, because structurally equal declarations share one node and
one declaration's rows can name several nodes. Rows with one declaration key
SHALL carry one `name` and one `qualified_name`; rows with different
declaration keys SHALL NOT carry one `qualified_name`.

A node's *declaration set* is the set of declaration keys of its
`claim_names` rows. A name's *own node* is the node, among the nodes its
rows name, whose declaration set is strictly contained in the declaration
set of every other node the name's rows name. A name whose rows name one
node, as in most cases, has that node as its own node. A derived conjunction
node carries a row for every declaration of every clause it conjoins, and at
least two clauses with distinct nodes contribute. So its declaration set
strictly contains the declaration set of each contributing clause's node,
which holds only the declarations that check to that node. The own node is the node a request that
names the declaration asks about. The declaration's *claim row* is its row on
its own node of least occurrence key whose role is `claim`, or else its least
row there.

The closed schema refuses a row with a missing or extra member as
`malformed_wire` at the row (`source_unit` is a member the schema admits;
the reader decides on which rows it is required), a `name` that is not an identifier, a
`qualified_name` that is empty or holds a non-identifier segment, and an
`occurrence` whose `role` is not `declaration` or `claim` or whose `ordinal`
is not a non-negative integer, as `malformed_wire` at that member. The reader
visits rows in array order and checks each in full before the next:

1. A `declaration` that names no node of the graph, or a node that is not a
   `state`/`state_clause`, `relation`/`refinement`,
   `correspondence`/`component_composition` or `claim` node, or that
   is a `claim`/`value_validity` or `claim`/`operation_contract` node
   (FR-825: no source declaration
   introduces it), is *dangling* and refuses `invalid_package`/`invalid-value` at
   `/claim_names/{i}/declaration`.
2. An `occurrence` that is not one of that node's `declaration` or `claim`
   occurrences refuses `invalid_package`/`invalid-value` at
   `/claim_names/{i}/occurrence`.
3. A `qualified_name` whose last segment is not `name` refuses
   `invalid_package`/`invalid-value` at `/claim_names/{i}/qualified_name`; a
   `relation`/`refinement` row whose `name` differs from its node's
   `body.name` (FR-322-AC-200) refuses the same code and cause at
   `/claim_names/{i}/name`. A `correspondence`/`component_composition`
   row whose `qualified_name` differs from its node's
   `declaration.qualified_name` refuses the same code and cause at
   `/claim_names/{i}/qualified_name`.
4. A key that repeats an earlier row refuses
   `invalid_package`/`conflicting-definition` at the later row; a row out of
   canonical order refuses `invalid_package`/`invalid-value` at the later row.
5. A row whose declaration key equals an earlier row's and whose `name` or
   `qualified_name` differs from it refuses `invalid_package`/`invalid-value`
   at `/claim_names/{i}/name`: one declaration has one name.
6. A `qualified_name` equal to the `qualified_name` of an earlier row whose
   declaration key differs is a *duplicate name* and refuses
   `ambiguous_declaration`/`ambiguous-name` at
   `/claim_names/{i}/qualified_name`, naming both rows: a name that resolves
   to two declarations would make the claim a request names depend on row
   order. Rows with one declaration key are one declaration and never
   duplicates of each other.

After every row has passed, a name-eligible claim-bearing node occurrence with no row, or
a missing member in a graph that holds a name-eligible claim-bearing node, refuses
`invalid_package`/`invalid-value` at `/claim_names`. Then, for each
`qualified_name` in order of its first row, a name whose rows name two or more
nodes and that has no own node (no node's declaration set is strictly
contained in every other's, so the sets do not nest) refuses
`ambiguous_declaration`/`ambiguous-name` at `/claim_names/{i}/qualified_name`
of the name's last row, naming its first and last rows. Without an own
node the name would resolve to two nodes, as a duplicate name resolves to two
declarations. This checks the nesting that a producer's conjunction
guarantees.

**Clause declaration regions.** A clause occurrence's `source_map` region
covers only the clause's name token. The checked clause a source route builds
carries the whole declaration's span, from its first keyword to its closing
byte, and a consumer that analyses a clause from the package alone must build
the same clause, span included, or its records differ from the source route's.
So every `temporal_clause_names` row and every `claim_names` row SHALL carry
`declaration_region`: exactly one `SourceRegion`, the half-open UTF-8 byte
interval of the whole source declaration that introduced that occurrence,
under the same source-document identity as the occurrence's `source_map`
region. A composition row also SHALL equal its declaration occurrence's
single region, rather than merely contain it; a mismatch refuses
`invalid_package`/`invalid-value` at
`/claim_names/{i}/declaration_region` in the same region-check step. The
package writer (S8) writes it from the checked declaration's span.
The region is provenance, like `refinement_step_rows`: it is not a
node-identity input, changes no `node_id` and no node,
and is no digest or hash input (FR-201). A layout change inside a declaration
moves this region, and the `source_map` regions of the tokens after it, but no
`node_id` and no node. The closed row schema refuses a row without
`declaration_region`, or with one that is not a `SourceRegion`, as
`malformed_wire` at that member. In each table's row visit, after the
occurrence join and before the repeated-key check, the reader SHALL refuse
`invalid_package`/`invalid-value` at
`/temporal_clause_names/{i}/declaration_region` or
`/claim_names/{i}/declaration_region` a region whose source differs from the
source of the occurrence's `source_map` region, or which does not contain
every byte of that region. The reader exposes the region beside the row's
name, and a consumer reads a clause's declaration span only from it.

**One claim namespace.** `claim_names` and `temporal_clause_names` are two
tables of one namespace, not two namespaces. A request names its claim by
name alone (`{"claim": "X"}`), with no table or kind, and the lookup below
resolves it against the rows of both tables to exactly one row; a
`temporal_clause_names` row carries no qualified path, so a temporal clause is
reachable only by its bare `name`. A `claim_names` row whose `name` equals
the `name` of a `temporal_clause_names` row would make that bare name resolve
to two claims, or leave the temporal clause unreachable, so once both members
have passed their own row checks the reader SHALL visit the `claim_names`
rows in array order and refuse the first such row
`ambiguous_declaration`/`ambiguous-name` at `/claim_names/{i}/name`, naming
that row and the first `temporal_clause_names` row with the same `name`.
Every row of one declaration is in one table: a temporal clause's rows are
`temporal_clause_names` rows, and the rows of every other claim-bearing
declaration, a hyper clause included, are `claim_names` rows. So a
`claim_names` row and a `temporal_clause_names` row always belong to distinct
declarations, and the reader refuses the shared name whatever their
declaration regions. A
writer never writes such a pair: the source language refuses two
claim-bearing declarations that share a declared name before a package
exists. Each visited row
consumes one validation visit from the caller's finite reader budget, as for
`temporal_clause_names`.

The reader exposes each admitted row by reference as the typed declared name
and qualified path of its (`declaration`, `occurrence`) pair, and a lookup
from a qualified path to the claim row of the one declaration that carries
it ("Rows of one declaration"). A consumer resolves a request's claim
name against `qualified_name` (a bare `name` matching the last segment of
the rows of exactly one declaration, a qualified `a::Name` matching the whole
path), byte for byte, and the lookup returns that declaration's claim row.
For a step relation this is its `claim` occurrence row. For a clause that a
derived conjunction node also names, it is the row on the clause's own node,
never the row on the derived node. A name no row carries is not a claim of the package, and a consumer
reports it as its own `unknown-claim`. A consumer never resolves a claim name
from source text, a source region or a `NodeRef` path.

### Schedulability claim carrier

`schedulability_claims` is the typed checked-package index for the
`claim`/`schedulability` body defined by FR-482. It is absent when no such
claim occurrence exists and otherwise contains one row for every occurrence.
Each row is a closed object with exactly these five members:

```json
{
  "declaration": {"package": "<package>", "path": ["<segment>"], "ordinal": 0},
  "occurrence": 0,
  "task_set": "Ctl",
  "release_bindings": [],
  "mode_switch_bindings": []
}
```

`task_set` is the nonempty source task-set `Identifier` whose checked task
body is carried by this claim occurrence. `release_bindings` is an array of
zero or more closed objects, each exactly
`{task_name, selected_model_identity, operation_declaring_identity,
operation_member}`. `task_name` is an `Identifier` in the claim's FR-482
`tasks`; `selected_model_identity` is the nonempty package identity of a
model selected by this checked package; `operation_declaring_identity` is
the exact structural `NodeRef` of the selected model's declaring model node
(for example, model type `M` in member `M::go`); `operation_member` is the
separate exact operation-member `Identifier`. Model operations have no graph
node of their own, so `operation_declaring_identity` never names a synthetic
operation path or operation node.
`mode_switch_bindings` is an array of zero or more closed objects, each
exactly `{selected_model_identity, operation_declaring_identity,
operation_member}` with the same types and meanings. Both arrays are present
even when empty. A release row binds one claim task to one operation in one
selected model; a mode-switch row binds one operation in one selected model
to this claim's task set.

The local `declaration` resolves to a `claim` node with
`semantic_form: "schedulability"`; `occurrence` resolves to one of that
node's occurrences with role `claim`. Claim rows sort by structural
declaration identity and then occurrence and contain no duplicate pair.
Every `claim`/`schedulability` occurrence has exactly one row. Within each
claim row, release bindings sort ascending by the tuple `(task_name,
selected_model_identity, operation_declaring_identity, operation_member)`;
mode-switch bindings sort ascending by `(selected_model_identity,
operation_declaring_identity, operation_member)`. Identifiers compare by
Unicode scalar value, selected model identities by UTF-8 byte order, and
operation declaring identities by canonical structural `NodeRef` order.
Rows are not deduplicated across distinct `(declaration, occurrence)` keys,
even when those occurrences share one claim node and body.

After the FR-482 body step, strict admission checks each release `task_name`
against the exact task names in that row's claim body and each
`selected_model_identity` against the package's selected timed models. It
then resolves each `operation_declaring_identity` and `operation_member`
pair in that selected model and requires the member to name an operation
declared by that exact identity. A task name absent from its claim body
refuses `invalid_package`/`invalid-value` at
`/schedulability_claims/{i}/release_bindings/{j}/task_name`; an unselected
model identity or an operation identity/member that does not resolve as
specified refuses `invalid_package`/`invalid-value` at its exact field
pointer. These checks do not infer or reconstruct a relation from raw graph
bytes after admission.

A missing index or missing occurrence row refuses
`invalid_package`/`invalid-value` at `/schedulability_claims`. A row naming an
absent, foreign, wrong-kind or non-schedulability node refuses
`invalid_package`/`invalid-value` at `/schedulability_claims/{i}/declaration`;
an occurrence not owned by that node refuses the same code and cause at
`/schedulability_claims/{i}/occurrence`. A repeated key refuses
`invalid_package`/`conflicting-definition` at the later row. A row out of
canonical order refuses `invalid_package`/`invalid-value` at the later row.
The closed schema refuses a missing row or binding member, a non-integer or
negative occurrence, an empty or malformed identifier, or an extra member as
`malformed_wire` at the row or member that breaks the schema.

After aggregate-order validation and before the FR-482 body checks, the reader
visits rows in array order. For each row it checks the declaration join before
the occurrence join. It then checks repeated keys before canonical order, and
checks total occurrence coverage last; missing coverage refuses at
`/schedulability_claims`. Each visited row consumes one validation visit from
the caller's finite reader budget before inspection. Exhaustion returns the
reader's `incomplete` result at the first uncharged row without a partial
typed claim view.

This index is an authenticated handle, not a second copy of the FR-482 task
body. The IR reader validates the row join, the complete FR-482 body, the
claim-scoped task-set and release/mode-switch relation rows, and their joins
to selected timed models. It exposes the admitted body and relations through
borrowed typed reads. It does not create task-product states or compute task
successors. The FSL checker consumes `claim.task_set`, selects release and
mode-switch rows by that task-set identity and selected model, binds the exact
operation declaring identity/member (and the release task name), then
recomputes the source-plus-scheduler product and each finite
`TaskTransitionTemplate` successor under FR-418. The template and
`TaskProductCertificate` remain in `backend-provider-v1`; neither is a
checked-package member. Exact `TaskTransitionIdentity` values remain replay
evidence and are never substituted by finite certificate templates.

`schedulability-claim-vectors.json` publishes positive one-occurrence and
shared-node/two-occurrence handles, schema-invalid rows and schema-valid
reader mutations for absent, foreign, wrong-kind and non-schedulability
declarations, an unowned occurrence, a duplicate key, missing coverage and
out-of-order rows. The positive handles name the FR-482/TC-967 claim form; the
vector file is the machine-readable contract consumed by the QSpec
qualification test.

### Operation-effect carrier

`operation_effects` carries
[FSL FR-103](https://github.com/agent-ix/filament-spec-language)'s
`OperationMemberRecord.effect`: what each model operation may modify, create and
delete. A model operation member has no graph node and a `state`/`frame` node
(FR-340) exists only where a clause, protocol attempt, transition or refinement
step binds that operation through a `state`/`operation_anchor` (FR-342), so
neither is a complete per-operation record. The carrier is therefore a
separate member and the frame nodes are unchanged. Each row is exactly:

```json
{
  "document": "acme/orders",
  "declaring": {"package": "acme/orders", "path": ["model", "object_type", "ix://acme/orders/Order"], "ordinal": 0},
  "operation": "settle",
  "effect": {"modifies": [], "creates": [], "deletes": [], "deletes_scoped": []},
  "provenance": {"origin": "model_document_operation_frame", "member": "ix://acme/orders/Order/settle"}
}
```

`effect` has FR-340's frame-body members with the same entry shapes, scopes,
canonical order and entry checks (`FrameModifiesEntry`, `NodeRef`,
`FrameDeletesScopedEntry`), minus `term`, and with the row's `effect` as the
locus root; a process or state-machine row refuses the receiver forms as
FR-340 does. All four members are required and any may be the empty array: an
operation with no frame entries has a row of four empty arrays, which is not an
absent row. A `persistence_interface` declares operations but has no FR-013
frame (FR-340 admits only an object type, process or state machine as a frame
context), so it has no row, and as a declaring node of a row it refuses
`ill_typed`/`operator-ineligible` at `declaring`. No effect kind is dropped, collapsed or inferred: `modifies`
(field entries with their `receiver` or `every-object` scope, and relationship
entries), `creates`, type-wide `deletes` and the `deletes_scoped` receiver and
parameter entries are each carried as the selected document's frame states
them. `provenance.origin` is one of two values. For a model-declared declaring
node it is `model_document_operation_frame`, and `provenance.member` is the IR
node identity of the operation member in `document`, `<declaring owner
node>/<operation>`. For a source-declared declaring node it is
`source_declaration_operation_frame`, `document` holds the declaring node's
`SourceOwner` identity, and `provenance.member` is the source identity
`<type>::<operation>` (item 6 of the source-declaration rules above). A
reader refuses any other `origin`, and a row whose `origin` disagrees with
its declaring node's ownership (a model origin on a source-declared node or
the reverse) refuses `invalid_package`/`invalid-value` at `provenance.origin`. Identity is the key and the
provenance only: a reader never infers either from a path, a display name or
the position of a frame node, and the same `operation` name under another
declaring node or another document is another row.

The reader checks rows in array order after aggregate-order validation. For
each row it checks, in order: `document` is a lock selection
(`missing_declaration`/`missing-selection` at `document`); `declaring` names a
node of a selected package (`invalid_package`/`invalid-value` at `declaring`
when its package is not selected), names a node of the package
(`missing_declaration`/`missing-name`) and is an eligible `model` node
(`ill_typed`/`operator-ineligible`, so a relationship or `systems_interface`
node refuses) at `declaring`; the declaring node's owner document equals
`document` (`invalid_package`/`invalid-value` at `document`); `operation`
exactly names an operation the declaring node itself declares, so a field, an
undeclared name and an operation only inherited refuse `ill_typed`/
`operator-ineligible` at `operation` (FR-322-AC-30); `provenance.member` equals
the member identity above (`invalid_package`/`invalid-value` at
`provenance/member`); each `effect` entry joins as FR-340 states
(`missing_declaration`/`missing-name`, `invalid_model_binding`/
`malformed-declaration`, at the entry's FR-340 locus under `effect`); the
`deletes_scoped` parameter entry names a parameter the operation declares
(`missing_declaration`/`missing-name` at the entry's `name`); the four `effect`
arrays are in FR-340's canonical order (`invalid_semantic_graph` at the member
array, no cause, as FR-340; `deletes_scoped` is the receiver entry, then
parameter entries by name in UTF-8 bytes); and finally `effect` equals the lift of the
selected document's operation frame member by member, in the order `modifies`,
`creates`, `deletes`, `deletes_scoped`, the first differing member refusing
`invalid_package`/`invalid-value` at `effect/{member}`. A dropped, added,
altered or wrong-owner entry is that difference; a frame node of FR-340 for the
same operation, when present, is the same lift and so agrees. After the row
joins it visits each later row in array order and checks its key against every
earlier key (`invalid_package`/`conflicting-definition` at that row) before
against its predecessor's (`invalid_package`/`invalid-value` at that row). Key
order compares `document` as UTF-8 bytes, then `declaring` by structural
`NodeRef` order, then `operation` as UTF-8 bytes. Coverage is checked last: an operation with no row refuses `invalid_package`/
`invalid-value` at `/operation_effects`. The closed schema refuses a missing or
extra row member, a missing `effect` member (so no kind is silently omitted),
an unknown effect member or entry kind, a duplicate entry, an unknown
`provenance.origin` and a non-identifier `operation` as `malformed_wire` at the
object or member that breaks the schema. Each visited row and each effect entry
consumes one validation visit from the caller's finite reader budget before
inspection; exhaustion returns `incomplete` at the first uncharged row with no
partial effect view.

The split is: FSL emits the carrier from its admitted model documents (the
emission ticket follows this specification), and the IR strict reader admits or
refuses it as above and exposes the admitted effect by `(document, declaring,
operation)`. The IR neither mirrors the effect in a type of its own nor reads it
from a frame node, a name or a path.
`operation-effect-vectors.json` publishes the positive cases (each effect kind
alone, empty effect, several members of one object, one member name under
different documents and objects), the schema refusals and the schema-valid
reader refusals with exact codes, causes and loci; TC-977 consumes it.

### Operation-body carrier

`operation_bodies` carries, for each model operation member, whether the member
has an authored body and which checked body function node it is. FSL FR-576
owns the content and its emission; this section owns the wire shape, the closed
row schema and the reader joins. A model operation member has no graph node, so
the body function node (FSL FR-094) is reached only from a row. Each row is
exactly:

```json
{
  "document": "acme/orders",
  "declaring": {"package": "acme/orders", "path": ["model", "object_type", "ix://acme/orders/Order"], "ordinal": 0},
  "operation": "settle",
  "body": {"kind": "function", "node": {"package": "acme/orders", "path": ["function", "pure_function", "ix://acme/orders/Order/settle/body"], "ordinal": 0}}
}
```

An operation without an authored body has `"body": {"kind": "no_body"}`. A
`reward` clause function owned by the operation member (FR-640) gives the
operation no body: only a `body` clause function does, so a rewarded
operation with no body keeps its `no_body` row. The
row is never omitted and `body` is never omitted, `null`, empty or a default,
so absence is stated and never implied. The member is not a `checked_term_data`
array, which FR-322-AC-288 closes. A producer that emits the member emits a row
for every operation member, built and checked, or refuses the compile; it never
emits a partial member. Identity is the key only: a reader never infers either
from a path, a display name or the position of a node, and the same `operation`
name under another declaring node or another document is another row. An
operation that a type only inherits has no row.

**Whether an operation has a body.** A domain document (FR-154) carries no
`has_body` flag for an operation, so the IR derives it from the package graph
and from nothing else: an operation member has a body exactly when the graph
holds a `function` node whose `owner` is the `ModelOwner` naming the member and
whose `clause` binding (FSL FR-094) is `body`. The derivation is the rule; no
document member, name or path states it.

**Source-declared operations.** A source-declared `object_type` node
("Source-declared object types" item 9) has no `ModelOwner` member identity:
its operations are named by the node and the operation name, and its clause
functions carry the unit's `SourceOwner` and a `declaration`. For its rows
the reader joins `document` to the declaring node's `SourceOwner` `identity`
(an `operation_effects` source row's join, with its codes, causes and loci),
derives "has a body" from a `function` node with that `SourceOwner` and the
`declaration` `[<type>, <operation>, "body"]`, and requires `body.node` to be
that node, `invalid_package`/`invalid-value` at `body/node` for any other
node (another operation's body, a precondition, another owner's function).
Every other check, the candidate join, the key order and coverage are as for
a model row, so a dispatch candidate of a source table joins the source row
of the type that declares its effective operation (FR-790).

**Check order.** The reader runs the graph stages of "One total order of the join
stages" first, so every owner-bearing node, a clause function included, has
already joined its owner (stage 2); then the `operation_effects` carrier; then
the `operation_bodies` carrier; then FR-640's `probabilistic` reader
checks; then FR-825's requirement-record step (`path_condition_frames`,
`claim`/`value_validity` and `claim`/`operation_contract` nodes, then
`requirement_items`); then the
`checked_term_data` records, with clause population domains before clause
bound links and admitted dispatch tables before selected function names and
body location rows; then the `type_invariant_forms` rows and coverage
([FR-832](FR-832-carry-checked-type-invariant-facts.md)); then the
`protocol_requirement_occurrences` rows and coverage
([FR-464](FR-464-checked-package-protocol-node-bodies.md) "Authored temporal
requirement admission"); then the `protocol_correlation_occurrences`
rows, the last carrier step ([FR-831](FR-831-carry-the-authored-correlation-clauses-of-protocol-controls.md)). The owner
join therefore outranks every carrier check: a clause function whose owner names
no declared operation member refuses `missing_declaration`/`missing-selection` at
its `node_id` and is never reached as a body, so the carrier meets only functions
whose owner is a declared member. Because the member identity
`<declaring owner node>/<operation>` names its document, an owner `node` that
equals the row's member already has the row's document as `identity`; the carrier
compares the owner `node` only.

The reader checks rows in array order after aggregate-order validation. For
each row it checks, in order, the `operation_effects` joins for `document`,
`declaring` and `operation` with the same codes, causes and loci (a document not
selected, a declaring node of an unselected package, absent or ineligible, a
declaring node owned by another document, and a field, an undeclared name or an
only-inherited operation); then `body` is a `function` exactly when the
operation has a body as derived above (`invalid_package`/`invalid-value` at
`body`, so `no_body` for an authored body and a body for a bodiless operation
both refuse); then `body.node` names a node of the package
(`missing_declaration`/`missing-name` at `body/node`) that has tag `function`
(`ill_typed`/`operator-ineligible` at `body/node`) and is the operation's own
body clause function: its `owner` is the `ModelOwner` whose `node` is the
operation member identity `<declaring owner node>/<operation>` and its clause
kind is `body` (`invalid_package`/`invalid-value` at `body/node`), so the body
of another operation, a precondition or invariant clause function and a node of
another package each refuse; and finally the dispatch candidates joined to the
row agree with it.

**Candidate join.** A `checked_term_data` dispatch candidate joins a row through
its `selection_key`, never through `selected_operation` alone: the candidates of
one dispatch table share the table's `selected_operation`
`{declaring, operation}` and each carries its own `operation_body`. The candidate
is **in the family** of the selected operation when all of these hold:
its receiver, the declaration `selection_key.original`, conforms to the
selected `declaring` type (the receiver is that type or a declared supertype
chain leads from it to that type, FR-151); `declaring` declares exactly one
operation named `operation`, the family anchor; the receiver has one effective
operation of that name (FR-154 and FR-150: a same-named operation without
`Operation.redefines` is a second member of that name and leaves the name
ambiguous, so the receiver is then not in the family); and that effective
operation reaches the anchor through `Operation.redefines` links, each link from
an operation of a type to an operation of a distinct declared supertype of it,
with no repeated operation (the effective operation is the anchor itself when the
receiver only inherits it). The candidate joins the row whose `document` is the
receiver's package, whose `declaring` is the type that declares that effective
operation, and whose `operation` is the selected `operation`. A candidate that is
not in the family, or whose effective operation has no row, is not the carrier's
to refuse: the carrier skips it and the dispatch join of FR-322-AC-290 refuses it
(`invalid_package`/`invalid-value` at its `selection_key`). Every candidate
joined to a row requires the row's `body` to be a `function` whose node equals
the candidate's `operation_body` (`invalid_package`/`invalid-value` at `body`), so
a `no_body` row refuses when a joined candidate carries a body, and a candidate
that carries another candidate's body refuses at its own row. The carrier
compares the `NodeRef` only; whether the candidate's handle joins the admitted
package is the dispatch join's.

After the row joins it visits
each later row in array order and checks its key against every earlier key
(`invalid_package`/`conflicting-definition` at that row) before against its
predecessor's (`invalid_package`/`invalid-value` at that row), with the key
order of `operation_effects`. Coverage is checked last: an operation with no row
refuses `invalid_package`/`invalid-value` at `/operation_bodies`, as does an
empty member while an operation exists. The closed schema
refuses a missing or extra row member, a `body` that is `null`, a bare node
reference, of an unknown `kind`, a `function` without its `node` or a
`no_body` with one, an extra `body` member, a malformed node reference and a
non-identifier `operation` as `malformed_wire` at the row, or at `operation` or
`body` when that member breaks the schema. Each visited row consumes one
validation visit from the caller's finite reader budget before inspection;
exhaustion returns `incomplete` at the first uncharged row with no partial body
view.

The split is: FSL emits the carrier (FSL FR-576), the IR strict reader admits or
refuses it as above and exposes the admitted body by `(document, declaring,
operation)`, and filament-driver's typed read and CG's subject emission consume it.
The IR neither mirrors the body in a type of its own nor reads it from a name or
a path. `operation-body-vectors.json` publishes the positive cases (a body, no
body, mixed members, one member name under different documents and objects, a
dispatch candidate, several candidates of one dispatch table each joined to its
own row, and the empty member), the schema refusals and the schema-valid reader refusals with exact
codes, causes and loci; TC-987 consumes it.

### Clock-reading predicate expression

A `clock_predicate` is a closed Boolean `expression` form with exactly one
required `parts` binding. `parts` is a nonempty aggregate of nonempty
aggregates in disjunctive normal form. Every part begins with exactly one
`predicate` binding whose value is a `reference` to a Boolean expression or
Boolean literal node that does not itself have the `clock_predicate` form;
the remaining members are one or more bare `reference` terms to
`clock_constraint` nodes. This is the same flat part shape used by
`clock_guard.parts`: the constraints are not wrapped in a nested aggregate.
Each constraint is a closed FR-322 `clock_constraint` body. Its quantity is
normalized exactly into the canonical unit/value spelling before identity is
computed, while its comparison and bound remain identity-bearing values.
Within each part, constraints are strictly ordered by the structural
`clock_constraint` key defined by FR-322-AC-265; DNF parts are strictly
ordered by the structural key of their predicate and ordered constraints.
The producer canonicalizes source order before emission. The reader rejects
noncanonical wire ordering. Structural identity therefore equates `1 s` and
`1000 ms`, and reversed source constraint/part order, but distinguishes
different comparisons or bounds.

The derived identity path begins `["expression", "clock_predicate",
"parts"]`:
for each part in canonical order it appends `"predicate"`, an operand segment
naming that part's predicate node, `"constraints"`, one operand segment for
each constraint in canonical order, and `"next_part"` between parts. For a
single-part predicate `P` with constraint `C`, the path is
`["expression", "clock_predicate", "parts", "predicate", {"operand": p},
"constraints", {"operand": c}]`, where `p` and `c` are the assigned operand-row
slots for `P` and `C`. This path includes normalized constraint node
identities and the predicate node identity; it does not depend on source
order.

### Timed-model nodes

CheckedPackage V2 carries admitted timed models in `semantic_graph.nodes`.
The node tag is `timed_model`; its closed structural forms are `timed_model`,
`time_source`, `clock_place`, `clock_reset`, `clock_guard`, `time_invariant`,
`urgency` and `clock_constraint`. The `timed_model` root is owned by the
declared state model and references, in canonical order, its one source and
all places and timed clauses. It also carries the exact nominal dimension node
that authorizes time. A source carries dense/tick kind, that dimension's
resolved unit node, and for tick the declaring model, operation anchor and
exact positive rational period. A `timed_model` body has exactly the ordered
bindings `model`, `time_dimension`, `source`, `clock_places`, `resets`,
`guards`, `invariants`, `urgencies`, `constraints`;
the five clause bindings are ordered reference aggregates. A `time_source`
body is exactly `kind`, `unit` for `dense`, and exactly `kind`, `unit`,
`model`, `operation`, `period` for `tick`; the operation reference is to a
`state`/`operation_anchor`, and that anchor's `context` is the tick model. The
source model equals the root model.

For a selected model with an explicit timed owner (FR-415), the root's
`model` names that owner's exact object-type model node; it does not replace
the authenticated selected model that owns the state world. A `clock_place`
SHALL keep that root `model` binding, while the first `resolved_path` row
SHALL name the object type that actually declares its first member. The
reader SHALL join that declaring type through the root's authenticated
selected-model resolution, then check the remaining member/type chain by
the existing row rules. This permits clocks declared by another object
type of the same selected model without discarding them. It does not
admit a declaring type solely because its URI has a matching package
spelling: imported or composed declarations SHALL pass the existing
authenticated model resolution, and a declaration of a foreign or
unselected model SHALL refuse `invalid_package`/`malformed-clock-place` at
its row. Original valid joins, including joins through admitted imported
record/tuple/union types, remain valid.

A `clock_place` body is exactly `model`,
`path`, `resolved_path`: it has no `guards` field, the guards that constrain a
place being the `clock_guard` nodes of the root and the predicate expressions of
their parts, which a place cannot list without a cycle in a graph whose nodes
depend on their dependencies; `resolved_path` is an ordered table with
one row for each path step, carrying the declaring object/record type,
resolved member identity, declared member type, collection kind and bounds
where applicable, and the terminal `Clock` marker. It is checked package data,
not information recovered by reopening the selected model document. The
reader joins every row to its path step and to the root model's selected
declaration, or, for a source timed model, to the package's source
declarations at the strict read and to the identity rows at the
identity-row join of "Source-declared object types" item 8; absence, disagreement or an undeclared member is a malformed
clock place. Its nonempty path has ordered `field(name)`,
`tuple(index)`, `union(case)` or `slot(collection, selector, minimum,
maximum)` entries.

A `clock_place` is a **template**: one node for each distinct clock path of
the model, however many elements a collection holds in a state, and its identity is
that of its complete body. The `selector` of a `slot` step is therefore the
**symbolic element selector**, a `reference` to the type node of the selector's
domain: the package's `Integer` type node for a `Sequence`, `Set`, `Bag` or
`OrderedSet` (the element's zero-based position, FR-415 "Element places"), and
the node of the key type for a `Map`. A map's key type is a scalar key type, because
FR-154 "Map types" refuses every other key type `ill_typed`/`operator-ineligible` at
intake (a clock-bearing, record, tuple, union, option, collection, map or reference key),
so the selector is a reference to that scalar type's node, and a reader that cannot
resolve it refuses the place `malformed-clock-place`.
A `Map` that is the element of a `Sequence`, `Set`, `Bag` or `OrderedSet` adds
a second slot step, so a path may carry several. A slot step whose selector is
an integer literal, a reference to any other node, or a reference to the type
node of another domain refuses `invalid_package`/`malformed-clock-place` at that
path step; the integer literal arm of the `selector` binding stays in both
closed schemas for wire compatibility and is not admitted in a `clock_place`.
The concrete position or key exists only on a place instantiated at analysis or
run time, which no node represents: every instance of a template shares its
node, and no node field depends on how many elements a state holds. Identity is the
complete body and a place has no field but `model`, `path` and `resolved_path`,
and the rows of `resolved_path` are a function of the path and the selected
declaration (FR-322-AC-124), so two `clock_place` nodes of one model and path
whose rows all join are one body and one node. A second node of a path
therefore exists only with a row that differs from the declared one, a forged
row. The timed-model step joins the rows of every `clock_place` node to its
path and to the selected declaration, in ascending node-id order,
after the aggregate order check (FR-322-AC-260) and before the repeated-path
determination (`duplicate-clock-place`), so the second node is refused
`invalid_package`/`malformed-clock-place` at its first differing row
`/semantic_graph/nodes/{i}/body/members/2/value/members/{j}` (`TM-12`,
`GD-02`) and is never admitted as a second place. Precedence: the order check
comes first, so a twin whose order key equals its predecessor's (`AO-10`) is
`invalid_semantic_graph` by order and never reaches its row. This reverses the
earlier rule (STD-559, QSpec #496) that a second place node of a path is
`invalid_package`/`duplicate-clock-place` before any row is joined: that rule
cannot hold, because no valid second node of a path exists. `duplicate-clock-place` is
kept for a repeated path whose every row joins, which a conforming package
cannot contain: it would repeat the body of the earlier node, and one
node listed twice repeats its order key and is the FR-322-AC-260 order refusal
(`TM-30`). The `guards` aggregate of the `timed_model` root may be empty; it
is empty exactly when the model has no guard to list. A guard that exists is
never absent from its aggregate: a `clock_guard` node that the root's `guards`
does not list refuses `invalid_package`/`timed-node-reference`, and a producer
that cannot write the guards of a model refuses to emit that model rather
than write an empty aggregate.

The refusal locus of an unlisted guard is the unlisted node itself: the
`clock_guard` node's `body`, `/semantic_graph/nodes/{i}/body` with `i` the
graph index of the first unlisted `clock_guard` node in ascending node-id
order. Like a missing timed root, a node the root omits has no reference to
point at, and the node is the defect. `GD-03` of the slot vectors carries the
`locus` and the `locus_suffix` `body`.

**Aggregate order.** Each reference aggregate of a timed root (`clock_places`,
`resets`, `guards`, `invariants`, `urgencies`, `constraints`) lists its members in **declared order**: strictly
ascending by the member node's **order key**: the minimum of the triples
(`source.identity`, `start`, `end`) over every region of every `source_map`
entry of the node, compared in that order (the identity as UTF-8 bytes, the
positions as integers). A node with one entry and one region has that region
as its key; the minimum makes the key a total order when a node has several
entries or regions, and two members that share a start are ordered by their
end. A `clock_place` that has no region of its own (the model document of a
`model_root` node is a host-supplied document, not a source artifact of
`source_map`: its bytes are not a source and no region
points into it) carries the region of its model's declaration, which a
`source_map` entry must give it, so several places can have one minimum
triple, and the order key of a `clock_place` is the pair (that triple, its
**place path key**). The path key compares the steps of `path` in order and
ends the comparison at the shorter path when it is a prefix of the other: a
step is ordered first by its kind (`field`, `tuple`, `union`, `slot`), then a
`field` step by the UTF-8 bytes of its `name`, a union step by those of its `case`, a `tuple` step by its
index, and a `slot` step by the UTF-8 bytes of its `collection`, then its
`minimum`, then its `maximum`, `unbounded` above every integer. The `selector`
of a slot step is a reference to a node and the `resolved_path` is derived from
the path and the document, so neither enters the key; a member that is not a
`clock_place` is ordered, when it shares its minimum triple with a neighbour,
by a member key and never by a source region of a shared term. A
**term** (an owner, a slot, a binder, a condition, a predicate) is keyed by its
**structure**: its semantic form, then the shape of its body, a reference
replaced by the key of its target (a `self` or a binder by its name and level, a
deref or alias chain, a field, union case, tuple index or slot by the rules of
the place path key), a literal by its kind and value; the `type` reference of a
literal and every region are not read, so a term shared by many
nodes keys each of them the same wherever else it is used and a node's position
never changes when another member uses the term. The member keys, compared
element by element, are: a `clock_constraint` of kind `place`, (0, the place
path key, owner, slots in order, comparison, bound); of kind `parameter`, (1,
operation name, parameter name, comparison, bound); a `clock_reset` of kind
`place`, (0, the place path key, operation name, condition, binders in order,
owner, slots in order, value); of kind `parameter`, (1, operation name,
parameter name, value); a `time_invariant`, (every bound's key in order, then
its predicate); a `clock_guard`, its operation name; an `urgency`, its kind and
operation name. The comparison ranks `lt`, `le`, `eq`, `ge`, `gt`, bounds and
values compare as rationals, and a shorter list is below a longer one it is a
prefix of. The key is a
function of the source region, the declared path and the member's own structure (the structure of its terms, its operation and parameter names, comparison, bound and value). Two places with one triple and one path
are one repeated path and are refused as out of order, before
`duplicate-clock-place`. The same strict order holds in the lists the clause
forms nest: the `constraints` of each `parts` entry of a `clock_guard` and the
`bounds` of a `time_invariant`, whose members are `clock_constraint` nodes
ordered by the same order key, the minimum triple of their regions and then the
member key above. No node
id enters the order, so a node's position
in an aggregate does not change when another member is added or changed and
two compilations of one source list a model's members identically; a
one-member or empty aggregate is in order. A member whose order key is not
strictly above its predecessor's (out of order, or equal) refuses
`invalid_semantic_graph`, with no cause, at that member,
`/semantic_graph/nodes/{i}/body/members/{b}/value/members/{j}` for a root
(`b` the index of the binding, `j` the index of the first such member) and
`/semantic_graph/nodes/{i}/body/members/1/value/members/{p}/members/{j}`
for the constraints of the part `p` of a guard (`j` the index in the part, from
1) and `/semantic_graph/nodes/{i}/body/members/1/value/members/{j}` for the
`bounds` of an invariant. It is the noncanonical order that FR-322-AC-10 refuses and is
reported before `duplicate-clock-place` and the unlisted-guard refusal of the
same node. A producer writes this order and a reader refuses every other, so a
node's aggregate has one encoding whatever the order its members were
collected in. The second place of `GD-02` starts after every published place,
so `GD-02`, which appends it last, is in order and refuses only at its forged
row.

**Selected timed package.** The slot vectors do not stand alone: they name a
complete selected package (`selected_package`), its selected document
(the one `selected-documents.json` pairs with that package, a full FCD semantic IR 2.0.0 document of `acme/orders`
built as in FR-322-AC-151, carrying no digest member) and the identity of the package's `model_root` owner
(`selection_identity`). The package is the dense timed fixture with the places
of `SL-01` to `SL-07`, the places `v` and `q` of the presence section, their
parameters and `PR-01` and `PR-03` added before the model root, every place
listed by the timed root. Each resolved row of a place is derived from the
document alone. A collection whose element is a collection is declared by an FCD
type definition of kind `sequence` (`items`) or `map` (`values`) that names the
element type; the field names that definition as its `typeRef`, its
multiplicity gives the outermost level, and the type renders as the definition
wraps it (`Sequence<Sequence<ix://filament/native/Clock>>` for `g` below). A
`sequence` definition carries no bounds, so the level it declares is unbounded.
A `map` definition carries its `keys` and its `bound` (FR-154 "Map types"): the
level it declares renders `Map<K, V>`, `K` a native key by its name and any
other key by its `keys` reference (`Map<Text, ix://filament/native/Clock>`,
`Map<ix://acme/maps/Small, ...>`), `V` as an `items` element renders, and its row's minimum and maximum are
the `bound`'s `lower` and `upper` (`unbounded` when `upper` is absent).

**Presence.** `present(p)` over a clock place is a derived Boolean predicate
and is the application of `filament.op.option.present` (form `presence_read`,
result type Boolean). The existing form over one Option-typed operand is
unchanged, with the same body and so the same node; the place form has the
arguments, in order: a reference to the
`clock_place` template node of `p`; the owner term, an expression of the
place's owner object type (`self`, another object such as `other`, a parameter,
a bound variable such as a population binder, or a path term such as
`self.peer`), written directly as the `Reference<O>`-typed term with no
`filament.op.model.deref` wrapper
(operand group `place_owner`, [FR-829](FR-829-carry-a-clock-place-reference-as-a-place-id-term.md) "Owner terms"); and one term for each `slot` step of the path in path
order, of the selector's domain (an Integer position, or a key for a `Map`).
The owner, the `clock_place` node id and the slot terms are the whole operand,
and outside a `Map` they are the place identity (FSL FR-230 "Place identity");
a place under a `Map` value is selected by its key term and has no place id
(FR-415 "Element places"). Presence is read from that operand, so no record, tuple, model, type or
`clock_place` node carries a presence bit or an `Option<Boolean>`, and the
`object_type` node of the owner, a function of its `owner` and its empty body, is the
same node with or without an `Option<Clock>` member. A quantifier over a clock
collection (`forall(e in p: ...)`, `exists`) binds `e` as a `parameter` of the
selector's domain (the one case in which a parameter's `semantic_type` is the
slot's selector domain and not the element's value type), and `present(e)` and every other read of the element place
take that parameter as the slot term. The indexed read of an element (`self.q[i]`) is not a presence form in this version: no vector or criterion publishes it. The reader refuses
`ill_typed`/`operator-ineligible` at `/body/arguments` an argument count other
than two plus the number of slot steps, and at `/body/arguments/0` a first
argument that is neither a `clock_place` node nor an Option-typed term; and
`ill_typed`/`type-mismatch` at the argument an owner term not of the owner type
or a slot term not of the selector's domain. An `Option` or `?` wrapper adds no
path step: the `resolved_path` row of the field carries the rendered declared
type `Option<T>`, and the terminal row is the one whose type is `Clock` once
the wrapper is removed.

**Size.** In a timed-model predicate, `size(p)` over a clock collection place is the application of
`filament.op.collection.size` in the place form `size_read`, parallel to
`presence_read`. Its arguments are, in order: a reference to the
`clock_place` template node of the element place of `p`, whose path is the
path to `p` followed by its element `slot` step (a collection has no
`clock_place` of its own: each clock path ends in its element slot); the
owner term; and one term for each enclosing `slot` step, every `slot` step of
the template's path except its last, in path order. The element slot of `p`
takes no term, because a size reads the whole collection. Argument order and slot-term rules are those of
`presence_read` above. A `size_read` is a recorded data predicate of the timed
model and reads no clock: the number of elements of a collection is data,
whatever its elements hold. Its result type is the non-negative integer range
that the collection's bounds give: the `bounded_domain`/`integer_range` node
`[0, max]` when the collection declares a maximum `max`, and the
non-negative integers when it declares none.
The reader refuses `ill_typed`/`operator-ineligible` at `/body/arguments` an
argument count other than two plus the number of `slot` steps of the
template's path minus one. It refuses `ill_typed`/`type-mismatch` at the argument an owner term not
of the owner type or a slot term not of the selector's domain, as for
`presence_read`. A collection whose element holds data is not a clock member
("Data part of a clock-bearing record, tuple or union"), so its size is an
ordinary `filament.op.collection.size` over a data read of the field. A
`field` application that resolves to a clock collection still refuses
`invalid_timed_model`/`clock-read-outside-constraint` in every value position
other than these place forms (`presence_read` and `size_read`).

An executable expression outside that timed-predicate form uses
[FR-772](FR-772-range-a-presence-quantifier-over-the-slot-domain-of-its-clock-collection.md):
ordinary unary `filament.op.collection.size` directly references the
admitted `filament.op.option.slots` application as operand 0. This use
takes its live count from the admitted observation.

**Clause nodes.** The five clause forms are closed, and every field is
authored on the wire: no member is derived from another node and no node
carries a field that only a reader can fill. A `time_invariant` is exactly
`predicate`, `bounds`; a `clock_guard` is exactly `operation`, `parts`; an
`urgency` is exactly `kind`, `predicate` for `when`, or `kind`, `model`,
`operation_name` for `operation` (an urgency of kind `operation` keeps its
published layout and is not changed here: it names its operation by the model
and the operation's name because it reads no frame, while the guard, the reset
and the parameter constraint read the frame or the operation's parameters
through the anchor; reconciling the two names is open); a `clock_reset` and a `clock_constraint` each
have two kinds, selected by their first binding `kind` (a `text` literal):

| form | `kind` | exact bindings, in order |
| --- | --- | --- |
| `clock_constraint` | `place` | `kind`, `place`, `owner`, `slots`, `comparison`, `bound` |
| `clock_constraint` | `parameter` | `kind`, `operation`, `parameter`, `comparison`, `bound` |
| `clock_reset` | `place` | `kind`, `operation`, `place`, `owner`, `slots`, `binders`, `condition`, `value`, then an optional `point_anchor` |
| `clock_reset` | `parameter` | `kind`, `operation`, `parameter`, `value`, then an optional `point_anchor` |
| `clock_guard` | none | `operation`, `parts`, then an optional `point_anchor` |
| `time_invariant` | none | `predicate`, `bounds` |

`comparison` is a `text` literal, one of `lt`, `le`, `eq`, `ge`, `gt` (one
word for each relation of a clock constraint; `eq` is the relation FR-415
writes `=`, admitted in a guard because a guard may test equality, and excluded from an invariant, which bounds a delay from above and refuses an equality as `time-invariant-shape`), and `bound` and `value` are quantity literals of the root's unit
node, nonnegative and in lowest terms. `operation` is a `reference` to a
`state`/`operation_anchor` node of the root's model with no execution point
(FR-342-AC-11), the one node that stands for the operation in every clause
that names it. For an explicitly selected timed owner, the operation
anchor's `context` SHALL resolve within the same authenticated selected
model as the root; it need not equal the owner's object-type node. Thus a
root selecting `Pair` can retain a `Node::fire` guard or reset in that
world. An operation urgency's `model` and `operation_name` SHALL resolve
by that same world membership rule. A foreign or unselected operation
context SHALL still refuse `invalid_package`/`timed-node-reference` at
the reference. The tick source is different: its operation anchor's
context SHALL still equal its explicit root model (FR-415).
`point_anchor`, present exactly when the guard or reset comes
from a source clause bound to an execution point, is a `reference` to the
point-qualified `state`/`operation_anchor` node of the same context and
operation, `pre{operation}` for a guard and `post{operation}` for a reset
(FR-342 "Point-bound timed clauses"); it is the only optional field of the
clause forms, it is part of the body and the node identity, and the V2
schema admits each of the three layouts with and without it. `place` is a `reference` to a `clock_place` template; `owner`
and `slots` are the owner term and the slot terms of the place identity
exactly as `present(p)` carries them (Presence, above), so a constraint or a
reset of an element place names its element by terms, not by a position stored
in the template. `binders` is the ordered aggregate of `parameter` references
that the reset quantifies (`for e in p`), each one of the reset's own `slots`,
in slot order; `condition` is a Boolean `expression` reference, the
condition under which the reset happens.
`parameter` is a `text` literal naming a parameter of the referenced
operation whose declared type is `Clock`: a `Clock` parameter is bound by
place (FR-415 "Clock parameters"), so the `parameter` constraint bounds the
clock the call supplies and the `parameter` reset sets it to `value`, over the
places of the clock fields the operation's frame names (a frame that names no
clock field is the source refusal `clock-write`, and a package that carries
such a reset refuses as below). The `Clock` parameter is the only parameter
form: it is an inline `text` name, not a node, and the root gains no member. `parts` is a nonempty aggregate whose members
are aggregates, each beginning with the binding `predicate` (a Boolean `expression`
reference), optionally followed by the binding `binders` (an aggregate of
ordered `parameter` references) and, on an atomic family part, the binding
`quantifier` (see "Quantified guards and invariants"), or followed by
`families` (see the mutually exclusive layouts in "Scoped guard families"),
then the bare `reference` members to
`clock_constraint` nodes, the constraints that hold in the operation when the
predicate does, in order (a member of a part after `predicate`, optional
`binders`, optional `quantifier` or optional `families` is a bare reference, not a
binding). A top-level part SHALL have an own constraint or a nonempty
`families` binding; a child in an authenticated family scope may have only
its predicate. The guard-only recursive schema SHALL NOT widen the generic
`SemanticTerm` or the `clock_predicate` part shape. `bounds` is a nonempty
aggregate of references to `clock_constraint` nodes of kind `place` whose
`comparison` is `lt` or `le`, optionally preceded in the invariant body by its
`binders` binding: an invariant is an upper bound, which FR-415 states with
`<` and `<=` only.

**Clause membership is derived on the clause side.** A `clock_place` carries
no clause node and no `guards` field: a place cannot list the `clock_guard`
nodes that reach it through their constraints, which would be a cycle in a graph
whose nodes depend on their dependencies, and a list of their predicate expressions
would only repeat what the parts already say, unchecked. The field is removed
from the place, and the root's `guards` (FR-322-AC-243) is the only list of
`clock_guard` nodes. A clause is a member of
the model by the root aggregate that lists it, a `clock_constraint` is a member
through the guard part or invariant that names it, and the root's
`constraints` lists exactly the constraints that a part or an invariant names,
no other: a listed constraint that nothing names refuses
`invalid_package`/`timed-node-reference` at its member of the root,
`/semantic_graph/nodes/{i}/body/members/8/value/members/{j}/target`. **Every
timed node that the root does not list**, a reset, an invariant, a constraint or
a place as much as a guard, refuses `invalid_package`/`timed-node-reference` at
that node's own `body`, `/semantic_graph/nodes/{i}/body`, `i` the graph index of
the first such node in ascending node-id order (the rule of the unlisted
guard, FR-322-AC-243). A model has at most one `clock_guard` for each operation
anchor, every `parts` entry of the operation being one member of it: a second
guard for one anchor refuses at that second guard node's own `operation`
binding, `/semantic_graph/nodes/{i}/body/members/0/value/target`, `i` the graph
index of the second guard in the root's `guards`. A guard and a reset name the
same anchor node, and a reset of the place `p` in the operation `o` requires
`o`'s frame (FR-340) to modify the object field that begins `p`'s path, so
`size()` cannot reset a clock it does not write. A reset of kind `parameter` has
no `condition`: a conditional reset of a `Clock` parameter does not exist in
this version, and a `condition` binding on one is a schema refusal (`CL-28`).

**Quantified guards and invariants.** A quantified `clock_guard` part carries
an optional `binders` binding immediately after `predicate` and before its
constraint references; a quantified `time_invariant` carries an optional
`binders` binding between `predicate` and `bounds`. Each value is an aggregate
of ordered references to the clause's **place binders**, the quantified
`value`/`parameter` nodes, using the same identity and ordering rule as
`clock_reset.binders`. A place binder is not a hyperproperty slot parameter
([FR-402](FR-402-hyperproperty-obligation-identity.md) "Slot parameters"): its
name is the source binder's, which is never in FR-402's reserved slot form. The guard-part binders
scope that part's predicate and constraints. The invariant binders scope its
predicate and all its bounds. Unquantified forms keep their existing layout.
For each quantified clause, every binder is a slot term in the corresponding
place constraint, in slot order; a non-slot, duplicate, or out-of-order binder
refuses `invalid_package`/`timed-node-reference` at that binder target. This
preserves the quantified source scope in the package instead of replacing it
with an unquantified approximation.

The flat guard-part layouts in this paragraph and the following atomic
family-part rule govern the existing atomic case (FR-322-AC-479 and
FR-415-AC-24); a grouped body uses "Scoped guard families" instead.

A **family part** is a quantified guard part whose `binders` include the slot
of a collection with no declared maximum, a family of guard entries indexed by
the collection's size. It carries one more binding, `quantifier`, immediately
after `binders` and before its constraint references: a `text` literal,
`each` or `some`. On the wire a part is a family part when it has `binders`
and one of its constraint places has a slot step whose `maximum` is
`unbounded`. In a state, an `each`
part is enabled when its predicate and constraints hold with its binder at
every held slot of the collection (every held key, for a `Map`) in that state
(enabled when the collection is empty), and a `some` part when they hold at
some held slot or key (not enabled when it is empty). The binding exists because
a `forall` and an `exists` over such a collection write the same binder and the
same constraints, and only the binding tells them apart. It is part of the
guard node's body, and it is part of the guard's derived id path: a
`clock_guard` path is `["timed_model", "clock_guard", "operation", <anchor>,
"parts", "predicate", <the predicate and constraint operands of every part, in
part order>]`, which holds no binder, and for each family part, in part order,
the producer appends the three string segments `"quantifier"`, the part's
zero-based position in `parts` in decimal, and the quantifier text (`"each"`
or `"some"`). So a `forall` guard and an `exists` guard over one collection
have different node ids (`CL-65`, `CL-66`), a guard with no family part writes
no such segment, and a reader still derives no id from a body: the segments
are the producer's identity label, as every derived path is. A part over
bounded collections only enumerates its slots instead (one part per live
length for a `forall`, one per selectable slot for an `exists`) and carries no
`quantifier`, so its layout and node id do not change. A `time_invariant` never
carries `quantifier`: its bounds hold at every live place. The closed schema gives the part a third layout, `predicate`, `binders`,
`quantifier`, then the constraint references, and admits only the texts
`each` and `some`: any other text, such as `all`, and a `quantifier` without
`binders` fail the schema (`malformed_wire`, `CL-63`). The reader rules refuse
the rest `invalid_package`/`timed-node-reference`: a `quantifier` on a part
whose constraint places have no slot step with maximum `unbounded`, at the
`quantifier` binding's value (`CL-64`), and a family part without
`quantifier`, at the part.

**Scoped guard families.** A guard part MAY carry exactly one `families`
binding immediately after `predicate`, before its own bare constraint
references. The closed layouts SHALL be:

- A top-level legacy part without `families`: `predicate`, optional
  `binders`, optional atomic `quantifier` when authorized by the atomic
  family-part rule, then at least one constraint reference. The atomic
  `quantifier` requires `binders`, as before.
- A top-level scoped part: `predicate`, `families`, then zero or more own
  constraint references. In particular, `predicate` plus `families` alone
  is valid; `predicate` alone is not valid at top level.
- A child part inside a scoped family: `predicate`, optional `families`,
  then zero or more constraint references. `predicate` alone is valid here.

A part with `families` SHALL NOT carry part-local `binders` or an atomic
`quantifier`. A child part SHALL NOT carry either part-local binding,
including when it has no `families`; it uses its enclosing family's
selectors. Further quantification inside a child SHALL use a nested
family's own `domain`, `binders` and `quantifier`. These restrictions fail
the closed schema as `malformed_wire`; they do not change existing
top-level atomic or bounded rows. The value of `families` SHALL be a nonempty
aggregate of family aggregates. Each family SHALL contain exactly these
four bindings, in order:

| Binding | Value |
| --- | --- |
| `domain` | A reference to the existing typed `expression`/`presence_read` application of `filament.op.option.slots`. |
| `binders` | A nonempty ordered aggregate of distinct selector-`parameter` references. |
| `quantifier` | A text literal `each` or `some`. |
| `parts` | A nonempty aggregate of guard parts, recursively in this same guard-only shape. |

The strict reader SHALL authenticate the domain using
[FR-772](FR-772-range-a-presence-quantifier-over-the-slot-domain-of-its-clock-collection.md):
the actual collection prefix through the last slot step of the domain's
clock-place path, its declared selector type and bounds, its owner term,
and every outer selector term. Trailing field, tuple or union steps name a
descendant clock and SHALL NOT change that collection prefix. For a domain
with `s` slot steps, a family's `binders` SHALL contain exactly `s`
references: the identities of all `s - 1` outer selector arguments, in
path order, followed by one fresh final selector parameter. Every outer
selector SHALL already be bound in the enclosing family scope. A top-level
independent collection has `s = 1` and exactly its one fresh selector.
For `self.groups[i].us`, the nested domain carries outer argument `i` and
requires exactly `[i, j]`, where `j` is fresh; `[j]` is invalid even when
every child is predicate-only. A too-short or too-long nonempty binder
aggregate SHALL refuse `invalid_package`/`timed-node-reference` at the
family's `binders` binding value's `members` array, since an omitted
reference has no target. Each binder's
semantic type SHALL equal its corresponding selector type. The final
binder SHALL be fresh in the enclosing scope. The domain is retained even
when all child parts have no clock constraints; the reader SHALL NOT infer
it, its owner, its bounds or its selectors from the children.

Every child constraint or data read that uses a scoped binder SHALL join to
the same authenticated collection prefix, owner and outer selectors at
that scope. Equal selector types or equal field names alone establish no
join. A different collection or owner, a free, repeated or out-of-order
binder, or a domain that is not the typed slot-domain application SHALL
refuse `invalid_package`/`timed-node-reference` at the first bad reference
target; binder-count failures use the array locus specified above.
Independently ill-typed domain applications SHALL fail FR-772's argument
checks first, before family identity joins. A well-typed domain at owner
`A` and a child read at a distinct same-typed owner `B` SHALL instead fail
the family join at that child read's first offending reference target;
equal owner types do not discharge the identity join. Constraint membership,
operation-anchor joins and strict
structural constraint ordering SHALL apply recursively to all child parts;
the root's `constraints` SHALL list exactly the constraints named at any
depth or by an invariant.

For a fixed enclosing assignment a part SHALL mean its discrete predicate
AND its own constraints AND every family it carries. For each selected
slot, a family's body SHALL mean the union (OR) of its child parts. `each`
SHALL conjoin that body over the domain's live selectors; `some` SHALL
disjoin it. Empty domains therefore make `each` true and `some` false.
Nested families SHALL evaluate within the enclosing selector assignment,
without flattening scopes or distributing the quantifier across child
alternatives. A predicate-only child SHALL be admitted only within an
authenticated family scope. Empty `families`, family `binders` or family
`parts` SHALL fail the closed schema as `malformed_wire`. A top-level part
with neither a constraint nor a family SHALL remain malformed.

Families and child parts SHALL retain authored aggregate order; each
family's binding order above is fixed. The guard's derived identity path
SHALL retain its existing prefix and atomic-quantifier segments and then,
only when `families` is present, append `families` and a depth-first walk:
`part`, the part's zero-based index, then for each family in order `family`,
its zero-based index, `domain`, its domain operand segment, `binders`, its
binder operand segments, `quantifier`, its text, `parts`, and for each child
`part`, its zero-based index, `predicate`, its predicate operand segment,
`constraints`, its constraint operand segments, followed by the child's
families recursively and `end_part`; each family ends with `end_family`.
Child-local atomic binders and quantifiers have no encoding because their
layouts are excluded above. Every admitted nested family's quantifier is
encoded at its own recursive position: changing its `each` to `some`
SHALL change the guard identity, including for child 0 under distinct
families. The legacy top-level atomic-quantifier suffix SHALL NOT encode
nested quantification.
All indices are decimal string segments; operand segments use the guard's
existing operand row. Every nested domain, binder, predicate and constraint
reference SHALL participate in dependencies and operand rows under the
existing structural rules. A guard without `families` SHALL write no new
identity segment and SHALL preserve its member order, occurrences, operand
rows, canonical bytes and node ids. The atomic family-part rules and
FR-322-AC-479 are unchanged. This extension adds no alias, alternate carrier
or finite expansion.

**Forms the package excludes.** Three forms are excluded from the checked
package by rule. For each, the producer refuses `unsupported_construct`/`expression-form`
at the form, naming the construct (an unscoped guard disjunct that reads no clock, a clock
write that is not a reset to a constant, a selection reset whose condition reads
element data); it writes no clause node for the operation and no approximation
of the form, and a reader never meets one. The
reader rules do not change: each exclusion is the closed layout or the join
written above, pinned by a package row. The producer-level cases are the
`excluded_forms` of `timed-clause-node-vectors.json`.
- **A guard disjunct that reads no clock** (`GJ-01`:
  `self.x >= 1 ms or self.versionNumber > 0`). A legacy top-level part with
  no `families` pairs a predicate with at least one constraint
  (FR-322-AC-261, `CL-20`). A top-level part with `families` needs no own
  constraint, and a scoped family's child may be predicate-only, under
  "Scoped guard families" above. Neither case permits a predicate-only
  top-level disjunct or inserts a fabricated clock constraint.
  Every disjunct that reads a clock is built, one part
  each (`GJ-02`, the guard of node 47), and a disjunct whose source writes the
  constraint `self.x >= 0 ms` builds it as written (`GJ-03`): the producer
  never inserts a constraint to give a data-only disjunct one.
- **A clock write that is not a reset to a constant.** The one write node is
  the `clock_reset`, of kind `place` or `parameter`, whose `value` is a required
  quantity. A drop is not a reset (`CW-03`: `self.v = absent`), so a reset
  without a `value` is refused by the V2 schema (`CL-55`). A whole-collection write
  (`CW-01`: `self.ts = sequence[Timer { x: 0 ms, n: 1 }]`; `CW-02`:
  `self.ts = filter(e in self.ts: e.n > 1)`) creates, carries and removes slots,
  and a reset names one place by its owner and exactly the slot terms its path
  has slot steps for, so no reset names a collection as a whole (`CL-56`, the
  slot count). The class is a write whose value is a collection of clock-bearing
  elements: a `sequence[...]`, `set[...]`, `bag[...]` or map literal, `filter`,
  `flatten`, concatenation, slicing, reordering, and a collection element
  written as a literal (a map entry `self.m[k] = Timer { ... }` or an ordered
  element `self.ts[i] = Timer { ... }`). Every member of the class but the
  ordered element creates, carries or removes slots (the map entry creates a slot
  when its key is absent). The ordered element (`CW-06`) is excluded for a
  different reason:
  an element write to a slot that exists creates, carries and removes none, but
  it replaces the element at a slot chosen by a dynamic term `i`, data part and
  clocks together, and the package has no indexed element-write form. A reset
  names a place and writes only a constant to its clock, carries no data
  component, and FR-415 gives the ordered element write no language rule (no
  criterion or vector of FR-415-AC-12, FR-415-AC-14 or TC-367 CK-15 to CK-17
  and CK-20 publishes one).
  The producer therefore refuses `self.ts[i] = Timer { ... }` instead of
  lowering it to a slot reset and a data write; the built forms that reach the
  same slot are the reset `self.ts[i].x = 0 ms` (FR-415-AC-12) beside ordinary
  data writes. A write of a non-collection composite is not in the
  class: `self.o = Timer { x: 0 ms, n: 3 }` is the reset of the place `o.x` to
  `0 ms` (making an `Option<Timer>` place present) together with an ordinary data
  write of `n`, and is built. The drop is the write `absent` to an `Option<Clock>`
  place (or a slot of `Sequence<Option<Clock>>`), whose presence is a runtime
  bit; `self.o = absent` over `o: Option<Timer>` is not that drop, because the
  presence of `o.x` is derived from the data case of `o` (Presence, above), so it
  is an ordinary data write that builds no clause node and ends the presence of
  `o.x` with it. A constant write to a guarded place is a reset and makes the
  place present (`CW-04`, node 82). A presence requirement is not a write
  (`CW-05`): `present(p)` in a postcondition is a `presence_read` expression of
  the postcondition and not a clause, so the package carries no node for it; a
  place absent in the pre-state meets it only when a reset of the operation
  writes the place (FR-415 "No implicit reset on a presence change"; `FP-01`,
  `FP-09`, `FP-11`), and the source refusal `clock-presence-unwritten` is as
  FR-415 states. An unwritten clock keeps its value, so a frame that names a
  clock field imposes no write.

  These exclusions concern what a package-producing frontend builds. The
  language rules of FR-415 (AC-7, AC-11, AC-12, AC-14) are unchanged: they say
  what the source forms mean, and a frontend that produces a checked package
  refuses the forms listed here instead of building them.
- **A selection reset whose condition reads element data** (`SD-01`:
  `forall(e in self.ts: e.n > 1 implies e.x = 0 ms)`). A binder is a
  `parameter` node among the reset's slots, bound by slot position only (the
  index of a `Sequence` or `OrderedSet`, the key of a `Map`, the canonical
  position of a `Set` or `Bag`) and typed by the selector's domain (`CL-10`,
  `CL-12`; no published row pins a read of element data, because no package can
  carry one). The package has no expression that reads the data part of the
  element at a binder, and the package defines none, so a `condition` reads no element data: it is a Boolean
  expression over the owner, the operation's parameters, the state data of the
  owner and the presence of the binder's place (`SD-02`, node 84:
  `present(e)`), evaluated in the pre-state at each live slot.

**Reader joins.** The reader checks, in this order: the aggregate order below
for every aggregate of the package; the unlisted timed nodes; then each timed
node in ascending node-id order, and within a node the joins of its form
in the order written here; then the model-wide rules (one guard for each
anchor, each listed constraint named). A refusal is
`invalid_package`/`timed-node-reference` at the target of the binding named
(`/body/members/{k}/value/target`, `k` the index of that binding; a `parameter`
name, a literal, refuses at the literal itself, `/body/members/2/value`)
unless another code is written.
- `clock_place`: the rows of `resolved_path` join the path and the selected document (FR-322-AC-148); it has no clause to join.
- `clock_constraint` of kind `place`: `place` is a `clock_place`; then an
  `owner` that is not of the owner type refuses `ill_typed`/`type-mismatch` at
  `/body/members/2/value`; a `slots` count other than the number of `slot` steps
  refuses `ill_typed`/`operator-ineligible` at `/body/members/3/value`; a slot
  term not of the selector's domain refuses `ill_typed`/`type-mismatch` at that
  slot (the rules of `present(p)`).
- `clock_constraint` of kind `parameter`: `operation` is a `state`/`operation_anchor`
  of the root's model with no execution point; then `parameter` names a
  parameter the operation declares, then one declared with type `Clock`.
- `clock_reset` of kind `place`: `operation` as above; `place` and the owner and
  slot typing of the constraint, at binding indexes 2, 3 and 4; then the
  operation's frame modifies the field that begins the place's path; then each
  `binders` member is a `parameter` node among the reset's `slots`, in slot
  order; then `condition` is a Boolean `expression`.
- `clock_reset` of kind `parameter`: `operation` as above; then `parameter` as
  for a constraint; then the operation's frame modifies a clock field of the model.
- `clock_guard`: `operation` as above; then for each part, `predicate` is a
  Boolean `expression`; then each constraint is a `clock_constraint`, and a
  constraint of kind `parameter` names the guard's own anchor.
- `time_invariant`: `predicate` is a Boolean `expression`; then each bound is a
  `clock_constraint` of kind `place` whose `comparison` is `lt` or `le` (`eq`,
  `ge` and `gt` are not upper bounds).
A constraint that is not above its predecessor in a part, or a bound not above
its predecessor in an invariant, refuses `invalid_semantic_graph` with no cause
by the aggregate order, and that check comes first. The `urgency` of kind
`operation` and the `Clock` parameter named by a constraint or a reset are the
only places a clause names an operation other than by its anchor, and the
urgency keeps its published layout (above).

Closed layouts, counts and orders are in the V2 schema; all terms have their declared reference or literal type.
These closed layouts reject omitted, extra, reordered, wrongly typed and
wrong-count children before semantic graph checks (an empty `parts`, a part
without a constraint, an empty `bounds` and a `comparison` outside the five
words are schema refusals). Reset nodes carry the normalized nonnegative
quantity; guard nodes carry the constraints they bound and invariant nodes
their upper bounds; urgency carries either its data predicate or operation
reference; each clock constraint carries its comparator, normalized quantity
and unit reference. `Clock` is not a
value or scalar type node, and
clock fields do not appear as data fields in record/model nodes.

The `TimedModelNode` variant in `schema.json` fixes each node's closed outer
shape, tag and semantic form. Timed nodes occur once in graph
order and each has a structural `node_id`. The timed root's `time_dimension` is the selected base
dimension `Time`; the source unit's `dimension_node_id` MUST equal that exact
node identity. A base `Length` dimension, a derived non-Time dimension and a
nominal derived-Time dimension are not interchangeable with that root even
when their dimension terms are equivalent. The reader validates node shape,
ownership, dependency closure, path canonicality, unit dimension and exact
rational encoding in ascending node-id order. A tick source cannot own any clock
place. It refuses missing members, unknown members, dangling
references, wrong node kinds, duplicate places, malformed paths and invalid
quantities with these paired diagnostic causes: a missing root is
`invalid_package`/`missing-timed-model`, an unresolved or wrong-kind target is
`invalid_package`/`timed-node-reference`, a repeated place whose
rows all join is `invalid_package`/`duplicate-clock-place` (a second node of a
path carries a forged row and is `malformed-clock-place`, `GD-02`), a malformed path is
`invalid_package`/`malformed-clock-place`, a clock place under a tick source
is `invalid_package`/`clock-without-dense-time` at that place's `model`
reference, and a source unit whose dimension node does not equal the root's
base `Time` node is `ill_typed`/`invalid-time-quantity` at the source's `unit`
reference. The source-unit rule applies to both dense and tick sources. An
invalid or non-time timed quantity is also `ill_typed`/`invalid-time-quantity`.
The `TimedModelNotEmitted` condition is not a valid package-read
outcome for an S3-admitted model. I2 reconstructs the checked timed model from
the graph and verifies the same normalized constraints.

### Probabilistic-model nodes

CheckedPackage V2 carries admitted random parameters, workloads, rewards and
delay distributions as nodes with `node_tag: "probabilistic"` and the semantic
forms `random_parameter`, `workload`, `reward` and `delay_distribution`.
[FR-640](FR-640-carry-probabilistic-model-declarations-in-the-checked-package.md)
owns their bodies, emission, reader checks and typed read; the closed schema
admits exactly those bodies. A probability certificate over these
declarations, including the timed-product certificate of FR-725, is never a
checked-package node: it travels in the FR-331 terminal record, and its checker
rebuilds the product from these nodes (FR-751).

### Tick-monitor plan nodes

A tick-monitor plan is one `temporal` node of `semantic_form` `monitor_plan`
over a `temporal_clause`: a state record, four state-passing entries `init`,
`on_event`, `on_watermark` and `on_gap` over the ordinary expression contract, the
`Outcome` union, and the premises `counter_width_bits`,
`max_reading_gap`, `max_event_rate`, the `counter` name, the `tick_unit`, the `uncertainty`, the `activation_capacity` and the per-subformula buffer capacities.
The body, its signatures, reader order and refusals are owned by
[FR-487](FR-487-checked-package-monitor-plan-body.md); this specification owns
the node form, node keys and `dependencies` it reuses. Buffer extension is
expressed with the existing `filament.op.collection.flatten` and
`filament.op.collection.sequence` identities, so the operation catalog is
unchanged (FR-322-AC-308).

### Synthesis-request nodes

A checked `synthesis` declaration ([FR-194](../../functional/analysis/FR-194-synthesize-bounded-candidates.md)
"Source form") is one node with `node_tag: "claim"` and `semantic_form:
"synthesis_request"`. It is the only carrier a synthesizer or a planner reads
the declaration from ([FR-807](../../functional/analysis/FR-807-read-the-checked-package-and-stay-apart-from-settlement.md)),
so it holds everything the search needs and nothing the source text alone
holds:

- **body** — `{term: "aggregate", members: [binding("grammar", …),
  binding("domain", …), binding("candidate", …), binding("objective", …),
  binding("satisfies", …), binding("symmetry", …)]}`, in this order:
  - `grammar` — a `reference` to `G`: a type node (record, enum, union,
    tuple, alias or scalar) for a value synthesis, a `model`/`object_type`
    node for a plan synthesis (FR-650), or a `hybrid`/`hybrid_model` node
    for a hybrid plan synthesis (FR-819). The node tag of this target is the
    synthesis kind; no other member states it, so the kind and the grammar
    can never disagree;
  - `domain` — a `reference` to `D`'s type node (for a plan synthesis the
    `bounded_domain`/`integer_range` node of the admitted lengths);
  - `candidate` — a `reference` to the `value`/`parameter` node the
    declaration's own name binds inside the block and the objective: its
    `name` the declaration's name, its `level` `0`, and its `semantic_type`
    `D`'s node for a value synthesis and the generated plan-record type node
    for a state-model or hybrid plan synthesis, whose members
    [FR-800](../../functional/analysis/FR-800-define-the-plan-and-goal-model.md)
    lists. The plan candidate is not typed by `G`; the `grammar` binding
    still references the actual `G` node (`model`/`object_type` or
    `hybrid`/`hybrid_model`, respectively). "Plan-record type" below defines
    the referenced record and its applicable extensions;
  - `objective` — the empty aggregate when the declaration has no objective;
    otherwise `aggregate{[binding "direction" = literal text, binding
    "expression" = reference, binding "text" = literal text]}`: `direction`
    `minimize` or `maximize`, `expression` the objective's root node, and
    `text` the objective expression's source text, its tokens joined by one
    space with comments dropped, which an outcome writes as
    `objective.expression`;
  - `satisfies` — a `reference` to the root node of the `satisfies` block;
  - `symmetry` — the `literal` text `identity`, the symmetry rule of a
    source-written synthesis (FR-194 "Source form"), recorded so the
    canonical enumeration the result reports names its symmetry rule
    (FR-194-AC-4).
- **semantic_type** — the `scalar_type`/`boolean` node.
- **declaration** — the synthesis declaration: the node is a declared node,
  its `node_id.path` the declaration path, so two synthesis declarations are
  two nodes even when their checked content is equal (each binds its own
  name as the candidate). It has exactly one occurrence, role `declaration`,
  ordinal `0`.
- **dependencies** — exactly the nodes the body references: `G`, `D`, the
  candidate parameter, the objective root when present, and the block root.
- **identity row** — exactly one `claim_names` row ("Claim declaration
  names"), on the node's `declaration` occurrence, carrying the
  declaration's `name`, `qualified_name` and `declaration_region`. That row
  is how a request names the declaration from the package alone; no other
  carrier table exists for it. FR-290 gives the node no declaration family,
  so it derives no verification item and no premise slot (FR-807).

**Plan-record type.** The producer emits the plan record and its supporting
state, step and arguments records using the existing `composite_type`/`record`
form: an aggregate body with one named binding referencing each field's type
node. These are generated declared records, not model object-type nodes.
They carry generated `declaration`s, the source unit's `SourceOwner` and
`declaration` occurrences source-mapped within the generating synthesis
declaration.
The ordinary "Structural node identity", "Owner member schema", dependency
and source-map rules apply, including declaration paths and producer-assigned
ordinals; this rule reserves no name, path or package literal for a plan
record. Supporting types are emitted when referenced, under their existing
node-form rules, with their ordinary declaration identity rows where required.

The candidate's `semantic_type` is the exact reference identifying the plan
record. A reader resolves that reference and checks the referenced record's
field bindings and their type references as follows; it never finds a record
by a display name or substitutes another record with equal fields:

- The required plan fields are `length` of builtin `Integer`, `initial` and
  `final` referencing the same model-state record type, and `steps` of
  `Sequence` of the step-record type. These fields have required presence.
- For a state-model plan, the step record has required fields `index` of
  builtin `Integer`,
  `operation` of the model's operation enum, `arguments` of the arguments
  record type, and `before` and `after` referencing the same state type as
  the plan's `initial` and `final`.
- The shared arguments record compares each repeated parameter name's
  normalized semantic parameter type under FR-154/FR-151. In this record
  typing, optional `X` and required `Option<X>` have the same `Option<X>`
  type; required `X` and optional `X` differ. This does not change whether
  a native call may omit an argument: the original operation's omission
  flag remains authoritative. A name missing from another operation makes
  the shared field optional under the ordinary record rules. If normalized
  types disagree, S3 reports `unsupported_construct`/`not-yet-implemented`
  at the synthesis's `grammar` name, exit `21`, before producing a checked
  package or reading a plan request, as FR-806 states. The diagnostic's
  existing message names the parameter and both conflicting operations;
  FR-272's existing cause retains the feature, owning synthesis declaration
  and selected profile. Scan operations in declaration order and parameters
  in parameter order; report the first new declaration differing from the
  first earlier declaration of that name. This fixes the named pair when
  three or more declarations conflict. The source model remains admitted;
  no implicit widening, renaming or per-operation union is inferred.
  The exact unbuilt feature name is
  `parameter {parameter} has conflicting types or declared presence in operations {first_operation} and {operation}`,
  replacing the braces with the parameter identifier and the selected
  operation names byte for byte as declared. This existing unsupported-form
  string is the feature retained under FR-272's cause-equivalence rule and
  appears unchanged after the diagnostic message's ordinary prefix; it
  introduces no additional diagnostic member. TC-2037 pins the concrete
  feature strings for the collision vectors.
- A state-model step's `receiver` field, when any operation has a receiver,
  has a generated `composite_type`/`union` type under
  [FR-440](FR-440-checked-package-union-and-case-nodes.md), with exactly one
  single-payload case per distinct declared receiver type `Reference<T>`.
  Case identifiers are generated unique declaration identifiers; the
  payload type references, rather than a display name, establish the cases'
  correspondence to receiver types. Existing generated-declaration,
  identity, ownership and source-map rules above apply. No fixed case name
  or union path is reserved. The field is optional exactly when the model
  also has receiverless operations; if every operation is receiverless,
  the step record has no receiver field. The operation selects its one
  permitted case and receiver type, and the field is absent for a
  receiverless invocation. FR-805's wire receiver is the case payload's
  typed reference; constructing the source plan value injects that payload
  into the uniquely selected case. Reader, replay and certificate checks
  reject an operation/receiver mismatch, including a different union case
  whose reference would be valid for another operation. Mixed receiver
  types are supported.
- A state-model step has an optional builtin `Integer` field
  `outcome_ordinal`, present in a value only for a native invocation with
  more than one distinct outcome. Its value and absence obey FR-804 and
  FR-805; this field is not a new numeric type or a frame-trial counter.
- For a state-model plan, the state record represents the whole model state
  of `G`: one sequence
  field per model population, named by that population, whose element record
  carries that population's object-type attributes, and direct attribute
  fields of `G` with their declared types and presence. A direct attribute
  already represented by a population field is not repeated. The same state
  type is used at all four state positions above.
- These records have exactly the members of
  [FR-800](../../functional/analysis/FR-800-define-the-plan-and-goal-model.md)
  for the selected model, with the applicable timed and probabilistic
  extensions of FR-808 and FR-809. A hybrid plan uses the same record forms
  with [FR-819](../../functional/analysis/FR-819-plan-over-hybrid-models.md)'s
  schedule/enclosure semantics. Its generated `scalar_type`/`enum` of modes
  has `ordered: false` and lists exactly the source mode identifiers of
  the selected hybrid model's referenced mode nodes, in their declaration
  order. The reader joins those exact mode references under FR-481. It
  uses the existing enum body and generated nominal-node identity/ownership
  rules. It has no
  new node form or reserved declaration name. The step has required
  `index` of builtin `Integer`, `operation` of that mode enum (the target
  mode), `arguments` of the empty record type, `before` and `after` of
  the same hybrid-state record type as `initial` and `final`, and `delay`
  of the builtin `scalar_type`/`rational` node. The hybrid-state record has
  `mode` of that same enum and one field per declared hybrid variable of
  its declared type, joined through the selected hybrid model's variable
  references. Hybrid `elapsed` references that same builtin Rational node,
  as `dwell_grid` does. FR-819 owns the hybrid time override and
  trajectory-local execution and proof semantics.
  Hybrid transitions have neither receivers nor native invocation outcome
  ordinals. Extension
  field types are those the owning requirement specifies; no field is
  typed by guessing its name.

The field bindings follow the generated record declarations' order under
the ordinary record rules; the plan check constrains their names, presence
and types, without imposing another fixed field order. A plan candidate
whose referenced type fails these requirements takes the existing
`invalid_package`/`invalid-value` refusal at the `candidate` binding in
reader step 3 below. A value-synthesis candidate remains typed by `D`.

The reader visits every `claim`/`synthesis_request` node in ascending
node-id order as the body step after the schedulability step, and for one
node the first failing check is its defect:

1. **Shape.** The body is an aggregate of exactly the six bindings in order,
   and `objective` is the empty aggregate or exactly its three bindings in
   order, else `invalid_semantic_graph` at the first aggregate, in body
   order, that breaks the rule.
2. **Literals.** `direction` is `minimize` or `maximize`, `text` is a
   non-empty text literal and `symmetry` is `identity`, else
   `invalid_package`/`invalid-value` at that literal.
3. **Joins**, in body order: `grammar` references a type node, a
   `model`/`object_type` node or a `hybrid`/`hybrid_model` node, else
   `ill_typed`/`operator-ineligible` at the `grammar` binding; `candidate`
   references a `value`/`parameter` node whose `name` equals the node's
   `claim_names` row `name`, whose `level` is `0` and whose `semantic_type`
   is the node this list requires, else `invalid_package`/`invalid-value` at
   the `candidate` binding; the `satisfies` root's `semantic_type` is the
   `scalar_type`/`boolean` node, else `ill_typed`/`non-boolean-root` at the
   `satisfies` binding; the objective root's `semantic_type` is a numeric
   type, else `ill_typed`/`type-mismatch` at the `expression` binding.
4. **Bound.** `D`'s value set is finite by FR-194 "The bound" (for a plan
   synthesis, an integer range with both bounds and no negative value), else
   `unsupported_projection`/`unbounded-extent` at the `domain` binding,
   naming the first component with no finite bound. The package repeats the
   source rule because a synthesizer reads only the package: a package from
   any producer that reaches a synthesizer states a finite search space.

A `dependencies` list other than the one above is FR-322's graph-shape
refusal, `invalid_semantic_graph` at the node's `/dependencies`, which
precedes this step. A node with no `claim_names` row is refused as "Claim
declaration names" states.

### Protocol step identity reads

A step identity read ([FR-828](../../functional/protocol/FR-828-read-a-protocol-step-s-message-delivery-and-effect-identity-in-an-obligation.md))
is carried by two `protocol` node forms.

- **Identity type.** A `protocol` node with
  `semantic_form: "step_identity_type"` stands for one of the three
  intrinsic identity types. Its body is exactly
  `{term: "step-identity-type", kind: "message"|"delivery"|"effect-occurrence"}`.
  It has no `declaration`, `owner` or occurrence, and its node id is the
  derived id `{package, path: ["protocol", "step_identity_type", <kind>], ordinal: 0}`,
  so a package holds at most one per kind, present exactly when a read, a
  capture or another identity type node of the package names that type.
  All three kinds have the family `step_identity` ("Operation families,
  groups and constraints"); no kind is a record, so no model record rule
  (`filament.op.record.project`, record conformance, the record leaf walk)
  applies to them. Only the `type` of a temporal clause capture
  ([FR-370](FR-370-checked-package-temporal-clause-body.md)) and the
  `semantic_type` of a read carrier or of an application over one may name an
  identity type node or a `composite_type`/`option` node over one; a model
  member, an operation parameter or result, a channel's `carries` type, a
  binder, a collection element, a map key or value, and an alias that names
  one refuse `ill_typed`/`operator-ineligible` at the naming member.
- **Delivery shape.** A `delivery` value is the pair (message, index). Its
  two components are read only by `filament.op.step_identity.project`, whose
  operand 0 is a term typed by the `delivery` identity type node and whose
  `member` is `message` or `index`; the result is the `message` identity type
  node or the `scalar_type`/`integer` node respectively, and the member
  resolves by that name alone, with no declaration lookup. Any other operand
  type or member name refuses `ill_typed`/`operator-ineligible` at the
  application. `message` and `effect-occurrence` values have no member.
- **Read carrier.** A `protocol` node with `semantic_form: "step_read"` is
  the sole carrier of a read. Its body is exactly
  `{term: "step-read", field: "message"|"delivery"|"effect", target: NodeRef}`,
  where `target` is the local node id of a `protocol`/`control` node of the
  same `semantic_graph.nodes` collection: a `send` or `receive` node for
  `message`, a `receive` node for `delivery`, an `effect` node for `effect`.
  Its `semantic_type` is the `composite_type`/`option` node over the identity
  type node of its field (`message` for `message`, `delivery` for
  `delivery`, `effect-occurrence` for `effect`), and its `dependencies` are
  exactly `[target]`. It has one or more `expression` occurrences, one per
  source read, each with its own `source_map` entry keyed (`node_id`,
  `expression`, `ordinal`), and no other role; no `declaration`, `owner` or
  `nominal_structure`. Its node id is the derived id
  `{package, path: ["protocol", "step_read", <field>, target node_id], ordinal: 0}`:
  the field and the target are its identity and the occurrences are not, so
  every read of one field of one node shares one carrier.
- **Where a carrier may be reached.** A temporal clause has three kinds of
  **read roots**: its formula (the `temporal`/`formula` node it references),
  each capture's value term, and its activation guard term
  ([FR-370](FR-370-checked-package-temporal-clause-body.md)). A carrier is
  admitted when every node whose body references it is reachable from a read
  root of some temporal clause through references between application and
  expression nodes (for example a `present` application, a
  `filament.op.step_identity.eq` or `filament.op.structural.eq` application,
  a `holds` application), and no such node is reachable from any other root:
  a state clause, a predicate or function body, an operation body, a
  protocol node's body, a refinement row, a graph, hyper or relation clause, a
  synthesis declaration or a verification plan. The read roots that reach a
  carrier depend on it, so its field and target enter the package identity
  and the obligation identity of every item over that clause; the clause's
  and formula's declared node ids do not change, as no declared node id
  carries body content. The target protocol node does not depend on the
  carrier, so a read changes no protocol node id.
- **No cycle through `requires temporal`.** A protocol clause that requires
  a temporal clause ([FR-465](FR-465-checked-package-protocol-declaration-bodies.md)
  `requires temporal`) whose read roots reach a carrier targeting a node of
  that same protocol closes the cycle protocol, required clause, carrier,
  target node, protocol. The reader refuses it
  `invalid_package`/`definition-cycle` at the requiring member, as FSL
  FR-218 refuses a protocol that requires a clause reading back into it. A
  clause that reads a protocol's steps is checked over that protocol's
  subject by request, not by that protocol's `requires temporal`.
- **Equality.** The family `step_identity` is a member of `any_value` and of
  no other group, and is equality-stable. It has the identities
  `filament.op.step_identity.eq` and `filament.op.step_identity.ne`, two
  operands of one identity type node, result `boolean`; no ordering,
  arithmetic or `field` application admits it. Two `message` or
  `effect-occurrence` values are equal exactly when their instance, node,
  thread path and ordinal are equal; two `delivery` values exactly when
  their messages and indices are equal. In the structural leaf walk a
  `step_identity` leaf compares by `filament.op.step_identity.eq`, so
  `filament.op.structural.eq` over two `Option<Delivery>` operands compares
  message identity and index.
- **Reader checks**, at the declaration step after the protocol-reference
  carrier join, carriers in ascending node-id order, the first failure
  reported: an absent target refuses `missing_declaration`/`missing-name`;
  a target that is not a `protocol`/`control` node of the kind the field
  admits, or a `semantic_type` that is not the option over the field's
  identity type node, refuses `ill_typed`/`operator-ineligible`, each at the
  carrier's `/body/target` or `/semantic_type` pointer; a node referencing
  the carrier that is reachable from a root other than a read root refuses
  `ill_typed`/`operator-ineligible` at that node's referencing term. A
  `dependencies` list other than `[target]` is the graph-shape refusal
  `invalid_semantic_graph` at `/dependencies`. A non-conforming body or an
  extra member fails the V2 schema.

### Model-correspondence literal type table

A `correspondence`/`model_correspondence` node uses a closed body with
`term: "model_correspondence"`, `literal_types` and `members`. `literal_types`
is a nonempty array of distinct `NodeRef` values, ordered by ascending byte
order of each reference's encoded NodeRef object. Each member is a closed
`{type_ref, value}` object: `type_ref` is a zero-based `u32` index into
`literal_types`, and `value` has the same meaning as the payload of a literal
semantic term. The kind of a member's value is the kind of the type its
`type_ref` names. Every table entry is used by at least one member. A reader
resolves each member's exact type through its table entry and checks the value
against that type. The body does not use the generic aggregate form with a
repeated `type` on each literal. That old body fails the V2 schema and is
refused by a strict reader with its existing typed wire refusal. The strict
read charges table lookup and per-member value validation to the caller's read
budget, as the checked-package reader's budgeted-read requirement specifies.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-322-AC-1 | Every admitted semantic occurrence maps to at least one original source region. | Analysis |
| FR-322-AC-2 | Changing backend capability availability cannot change package admission or the contents of the package. | Analysis |
| FR-322-AC-3 | Changing a meaning-affecting lock member changes the package: the recompiled value is not structurally equal to the one before the change. | Analysis |
| FR-322-AC-4 | The public reader refuses a document that is not a checked package (`unknown_contract_version`), malformed/duplicate members, cross-domain substitutions, unknown required capabilities and non-canonical bytes before exposing an admitted package. | Test (TC-217) |
| FR-322-AC-5 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-6 | Exact selected limits admit the boundary vector; one-over-byte, node, edge, locus, diagnostic and work inputs return a typed resource stop naming the limit, its bound and setting, and no partial checked package. | Test (TC-217) |
| FR-322-AC-7 | A consumer obtains the complete closed semantic graph through the public schema and never through a native parser/CST/package implementation type. | Inspection |
| FR-322-AC-8 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-9 | The reader result is exactly admitted, refused or incomplete; malformed input and the first exhausted measured limit remain distinguishable and carry their specified typed provenance and stop record. | Test (TC-217) |
| FR-322-AC-10 | Non-normalized rationals, invalid owner joins and every other noncanonical member or term order this artifact refuses -- including an application node's `dependencies` list -- refuse as `invalid_semantic_graph`, except a `state`/`frame` node's own `modifies`/`creates`/`deletes` canonical order, which [FR-340-AC-4](FR-340-checked-package-frame-location.md) owns. | Test |
| FR-322-AC-13 | The published V2 checked-package schema admits its positive fixture carrying all 15 closed node tags with an exact source-map entry for every occurrence, and refuses each authored document-type and node mutation. | Test |
| FR-322-AC-14 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-15 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-17 | The published operation catalog (`contracts/checked-operation-catalog-v1.json` of `agent-ix/filament-verification-contracts`) is closed: the V2 wire schema `proposals/checked-package-v2/schema.json` enumerates exactly its identities (`OperationIdentity`), law roles, mode kinds and values, member kinds and operator classes, and an identity, class or kind present on one side and absent from the other fails; every law-role `DefinitionRef` names a complete-value lock definition by authority and identity; every entry's operands, rest, result form, laws, mode, member, leaf source and constraints use only catalogued families, groups and kinds; integer `div`/`rem` require the integer-division law and `mod` none, IEEE operations require the IEEE profile and have no `eq`, `ne` or ordering identity, and `negate` per width takes one float and returns the operand's type; text comparisons and size require the text profile law and mode; the six FR-478 text conversions carry the `text_profile` law, the six string conversions do not, IEEE conversion targets also carry `ieee_profile`, each conversion names its target with a `type_argument` member and `member_family` constraint, and `rounding` is pinned by decimal, IEEE and quantity result types while integer and rational conversions have no mode; `all_instances` takes one population, `lookup` requires an absence mode, `navigate` and `reaches` a relationship end, `reaches_field` a `field` member and the `reference_edge` constraint, `filament.op.state.clause` the `state_clause` member kind and no law, and the record, tuple and index projections, numeric/total-order/bit-identical IEEE comparisons, `deref` and `dispatch_call` are present. | Test (TC-233) |
| FR-322-AC-18 | Withdrawn: the published operation vectors and their mutation file it checked are removed. | Withdrawn |
| FR-322-AC-19 | Withdrawn: the published operation mutations it checked are removed. | Withdrawn |
| FR-322-AC-21 | Every node of each published V2 package carries a `declaration` member exactly when it declares; the schema refuses a declaring node without it and an expression with it; a name duplicated on two nodes refuses as `ambiguous-name` at the node later in node-id order; and a source nominal node whose `node_id.path` differs from its `declaration.qualified_name` refuses as `declaration-nominal-mismatch` before any ambiguity. | Test (TC-233) |
| FR-322-AC-22 | Every clause application of the published clause package carries exactly one profile law of its catalogued role equal to the lock's `profile_selections` row, and every clause application other than `filament.op.temporal.clause` (FR-370) a `profile_operator` member the profile defines; removing the law refuses as `operation-law-missing`, a protocol profile in the temporal role as `operation-law-mismatch`, a lock without the temporal profile row as `operation-law-unselected`, and an undefined, other-profile or absent operator as `operation-member-mismatch`; for a `filament.op.temporal.clause` law naming no FR-250 profile, the full reader reports FR-370's earlier profile check (`unknown_profile`) before the operation step's `operation-law-mismatch`. | Test |
| FR-322-AC-23 | Every application carries a `result_type` and every literal a `type`; a root `result_type` differing from the node `semantic_type`, a `result_type` the operation cannot produce, and a literal whose `type` family its `value_kind` does not admit each refuse as `operator-ineligible`, while the same literal with its declared type is admitted. | Test (TC-233) |
| FR-322-AC-24 | The FR-149 conversion classification is decided from declared bounds: an integer range into a containing integer or rational range is exact, an integer range whose scaled bounds exceed a decimal range is range narrowing, a decimal of scale 3 into scale 2 is scale reduction and a rational into narrower rational bounds is rational narrowing; `filament.op.rational.div` over integer-range operands carries `promotes_exact` and its published vector is admitted, while a decimal operand refuses as `operator-ineligible`. | Test |
| FR-322-AC-25 | An `operation` member resolves only against a declaring `model` node of `semantic_form` `object_type`, `process`, `state_machine` or `persistence_interface`; every other model form, including `systems_interface`, refuses `operator-ineligible`/`ill_typed`. | Test |
| FR-322-AC-26 | A reference to a dependency package's node is carried as `PackageNodeRef{package, node}`, `package` the dependency's identity and `node` the node's structural `node_id`; a reader resolves it only against the named dependency's admitted package, refusing a `package` absent from `dependency_selections` as `missing_declaration`/`missing-selection`. | Analysis |
| FR-322-AC-27 | An unrecognized `node_tag` refuses as `unsupported_node_tag`, and QSpec revises the closed `node_tag` set in place. | Analysis |
| FR-322-AC-28 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-29 | A model declaration node carrying `Order`'s `ModelOwner` resolves to `Order`. A node whose owner identity is not lock-selected refuses `missing_declaration`/`missing-selection` in the owner join, and a current `model`/`object_type` node whose owner names the relationship `Order-order-Order` refuses `missing_declaration`/`missing-selection` in the owner join. A node whose `semantic_type` is not its own id, that carries a `recursion_group`, or whose body has members refuses `invalid_package`/`invalid-derived-shape` (MW-04, MW-05). A model declaration node that carries a `declaration` beside its `ModelOwner`, or carries no `owner`, fails the V2 schema and refuses `malformed_wire`. | Test |
| FR-322-AC-30 | A model-owned `field` or `operation` member resolves among the declaring type's exposed effective members, own and inherited. A field declared by a supertype resolves on the subtype's node, and an operation redefined through `Operation.redefines` (FR-154) resolves to the most derived redefinition. An operation on a `systems_interface` node refuses `ill_typed`/`operator-ineligible`. Two exposed fields of one name refuse `ambiguous_declaration`/`ambiguous-name`, and so do a supertype's operation and a subtype's operation of one name when the subtype's operation has no `redefines` naming it. An undeclared name, a name of the other member kind and a relationship declaring node each refuse `ill_typed`/`operator-ineligible`. | Test |
| FR-322-AC-31 | A resolved model member's type follows the declared-type, multiplicity and presence tables. The derived types are `Int[0, 9]` from an integer value type, `Integer` from a constrained native `Integer`, `Option<Boolean>`, `Set<Integer>[0, 3]`, `Sequence<Integer>[0, 5]`, `Set<Integer>[0, 1]`, `Set<Integer>` for `[0, unbounded]`, `String`, `UUID`, `Timestamp`, `Float32` and `Float64` from their native declared types (`String` distinct from `Text`), `Reference<Invoice>` and an operation's `Integer` result. A bare `Text` field (no `Text[min, max; profile]` value type), a `[1, unbounded]` field and an operation with no result each refuse `ill_typed`/`operator-ineligible`. So does a call whose receiver is not a reference to the declaring node, or whose arguments differ in number from the operation's parameters or in type node from them, unless a record argument conforms to its record parameter ("Record conformance"). | Test |
| FR-322-AC-32 | A domain package document named by a `model_root` node is checked as evidence before graph admission: a document supplied under the root's identity with that identity passes the selection admission checks, no document refuses `missing_import`/`missing-selection` and a document whose identity differs from the root's `invalid_model_binding`/`wrong-model-selection`. | Test |
| FR-322-AC-33 | `filament.op.reference.eq` and `filament.op.reference.ne` admit two references to selected object types of which one conforms to the other along declared supertypes: two of one type, a subtype and its supertype in either operand order, a subtype two levels down, and a type with two supertypes against either. A systems interface with no declared supertype against an unrelated object type, two unrelated object types, a reference to a relationship, even compared with itself, and an operand of family `object` refuse `ill_typed`/`operator-ineligible`. An operand whose owner is not selected refuses `missing_declaration`/`missing-selection`, even compared with itself. | Test |
| FR-322-AC-34 | `filament.op.record.project` over a `filament.op.model.deref` result reads a field of a model object: the `deref` result has family `object`, the projection resolves the field on the declaring object type, own or inherited, and its result is the field's member type. Its field member carries `read_form: bare` for `view.total` and `read_form: explicit_deref` for `deref(view).total`; otherwise identical operand, field and result data yield distinct member values, and a reader preserves each value. A missing `read_form`, an inapplicable `read_form` (including one on an undereferenced reference operand or an ordinary record projection), and an unrecognized value refuse `malformed_wire`. A projection over a reference that is not dereferenced, a `field` member naming a node other than the operand's object type, a `deref` whose `result_type` is not the operand's object type, a `deref` result of a relationship, and a projection whose `result_type` is not the field's member type refuse `ill_typed`/`operator-ineligible`. | Test |
| FR-322-AC-35 | A `dependency_selections` entry is a closed `DependencySelection` `{identity}`: the published package carrying two such direct entries, one per identity in ascending identity order in its lock, is admitted by the V2 schema; an entry with a `Selection` or `DefinitionRef` shape, no `identity`, any member beside `identity` or an extra `version` member fails the schema at the mutated entry, and a lock with a `model_selections` member fails the schema; a reader refuses a `DependencySelection` carrying `version` `unknown_member`, since a library binds by its `name` and a model by the identity of its `model_root`. Entries ordered by UTF-8 bytes where UTF-16 code-unit order differs are admitted; a second entry of one identity refuses `invalid_package`/`conflicting-definition` with both entries as loci, and an entry not strictly after its predecessor refuses `invalid_package`/`invalid-value` at its pointer. | Test (TC-233) |
| FR-322-AC-36 | A `{term: "dependency_reference", package, node}` term whose `package` is a dependency identity string and whose `node` is a `NodeId` whose `path` holds only strings is admitted by the V2 schema as an application argument; an empty `package`, a missing `node`, an extra member and a `node` whose `path` holds an operand slot (`NI-07`) each fail the schema. | Test |
| FR-322-AC-37 | A package whose function calls a dependency `function` declaration over `Int[0, 9]` returning `Boolean`, through a `dependency_reference` callee, with the Boolean node as `result_type` and no `dependencies` entry for the target, is admitted when the dependency's admitted package is supplied. With no dependency package supplied it refuses `missing_import`/`missing-selection` at the selection entry; with the callee's `package` absent from `dependency_selections`, `missing_declaration`/`missing-selection`; with `node` naming a node that carries no `declaration`, `missing_declaration`/`missing-name`; with `node` naming a declared record, a function returning a declared record, a function over `Set<R>` or over a tuple holding `R` for a declared record `R`, a function over `Reference<M::T>` for a model type `M::T`, or with the term as a non-callee argument or as a node body root, `ill_typed`/`operator-ineligible`; with the target listed in `dependencies`, `invalid_semantic_graph` at the node's `dependencies`. The published `fixtures/positive-dependency-library.json`, `fixtures/positive-dependency-call.json` and `dependency-call-vectors.json` carry the library, the importer and each mutation with its refusal and locus. | Test (TC-233) |
| FR-322-AC-38 | `filament.op.model.reaches_field` admits a field edge of the owner's own reference type: `Order.parent` (`Option<Reference<Order>>`), `Order.prior` (`Sequence<Reference<Order>>[0, 3]`) and `Order.origin` (`Reference<Order>`), the inherited `parent` read on `Sub`, and a target of a subtype of `Order`. A set edge, an unbounded sequence edge, an edge to another object type, a non-reference field, a target of an unrelated type, an operand 0 of a type other than the member's declaring node, an undeclared field name and an operand of family `object` refuse `ill_typed`/`operator-ineligible`; an ambiguous field name refuses `ambiguous_declaration`/`ambiguous-name`, and a declaring node owned by a domain package identity the lock does not select `missing_declaration`/`missing-selection`. | Test (TC-281) |
| FR-322-AC-39 | Every node body of every published V2 package conforms to the five-stratum body grammar, and the V2 schema admits exactly that grammar. | Test |
| FR-322-AC-40 | A body carrying an application inside an application's arguments, an application or a binding of an aggregate inside an aggregate's members, or an aggregate inside a Group's members fails the V2 schema and is refused `malformed_wire`, and the same meaning with each composite subterm as its own referenced node is admitted. | Test |
| FR-322-AC-41 | A package holding a 100,000-deep expression has the same JSON nesting depth as a package holding a one-level expression, is emitted, read back and admitted under node, edge and byte limits sized for its node count, and no reader limit or effective-limit record names a depth. | Test |
| FR-322-AC-42 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-44 | A field typed by a value type bound as `Text[min, max; profile]` has type `Text[min, max; profile]` over a `text_bounds` node; a value type bound as `Text` with `min > max` or with a profile outside FR-141's six (a negative `min` is not a document: `minLength` is a non-negative integer) gives the member no type and refuses `ill_typed`/`operator-ineligible`. | Test |
| FR-322-AC-45 | `filament.op.structural.eq` over two `Label` values of `union Label { Named(Text[0,8;nfc]), Tagged(Integer, Text[0,8;nfc]), Empty }` carries exactly the leaves `["member:Named", "position:0"]` and `["member:Tagged", "position:1"]` in that order, each with the `nfc` text law and mode, and none for `Empty`; the V2 schema admits the `member:<Ident>` segment. | Test |
| FR-322-AC-46 | `filament.op.structural.eq` over two values of `union List { Cons(Integer, List), Nil }`, whose cycle names one `recursion_group`, is admitted with empty `leaves`, and a record whose field's type cycles back to the record through a union is likewise admitted; neither refuses `operator-ineligible`. Over `Node`, `Cell`, `Chain` and `Option<Chain>` of the "Structural leaf walk" examples it is admitted with exactly the listed leaves in that order, each recursion leaf with `laws` `[]` and `mode` `null`; the V2 schema admits the `recursion:<d>` segment. | Test |
| FR-322-AC-47 | The V2 `Diagnostic` schema admits `type-mismatch` and `non-boolean-root` only with `ill_typed`, `missing-selection` only with `missing_import` or `missing_declaration`, `unsupported-selection` and `wrong-selection-role` only with `unknown_language`, `unknown_edition` or `unknown_profile`, and `declaration-form`, `expression-form` and `not-yet-implemented` only with `unsupported_construct`. | Test (TC-233) |
| FR-322-AC-48 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-49 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-50 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-51 | Every owner-bearing node of every published V2 package carries `owner`: a `SourceOwner` on a node with a `declaration` and on a `dimension_equivalence` node, and the `ModelOwner` that admitted it on a model declaration node, clause function or model-owned nominal unit or dimension; no other node carries one. The V2 schema refuses, and a reader refuses `malformed_wire`: a declared record without `owner`, a declared record with a `ModelOwner`, a model declaration node without `owner` or with a `SourceOwner`, an `owner` on the builtin `Integer` node and on an application node, a `DefinitionOwner`, a `SourceOwner` with an extra member and a `ModelOwner` with `version`. | Test |
| FR-322-AC-52 | The owner join joins each node's `owner` to the lock before the derived-shape semantic checks: a `SourceOwner` whose (`authority`, `identity`) is no `lock.sources` entry's, and a `ModelOwner` whose `identity` is that of no `model_root` owner, refuse `missing_declaration`/`missing-selection` at that node's `node_id` (`/owner` for a `ModelOwner` on a tuple or variant model type, FR-322-AC-169), and are reported ahead of a derived-shape refusal at a node of lower node-id order. A declared node's `owner` and its source map agree: changing the `source` of the region of a declared node's `declaration` occurrence to another lock source refuses `invalid_package`/`invalid-value` at that occurrence's `source_map` entry. | Test |
| FR-322-AC-53 | The two-owner fixtures `positive-two-owners-a.json` and `positive-two-owners-b.json` declare the same records `Point { x: Integer; }` and `List { next?: List; }`, with the qualified names FSL emits for them, `["Point"]` and `["List"]` (FSL FR-092 D1), in both, with identical bodies, under the `SourceOwner`s (`agent-ix`, `example-a`) and (`agent-ix`, `example-b`). Both are admitted. Both also carry the same anonymous `expression`/`binary` `filament.op.integer.add` application for `1 + 2`, with inline literal arguments and no `owner`. Their `Point`, `List` and `three` application nodes have different `node_id`s, since their `package` differs, and the two packages are structurally unequal. | Test |
| FR-322-AC-54 | The derived-shape semantic checks leave every `correspondence`/`abstraction_relation` node untouched: `positive-clause-operations.json`'s `correspondence`/`abstraction_relation` node passes the stage and the full reader admits the package. | Test |
| FR-322-AC-55 | The owner join resolves every `ModelOwner` against the selected document, whether or not anything reaches the node: a model declaration node whose owner `node` the document does not declare, and a `model`/`object_type` node whose owner names the relationship `Order-order-Order`, each refuse `missing_declaration`/`missing-selection`; a precondition clause function owned by the operation member `Order/size` (MW-11, and the `clause-precondition-operation-owner` function of `positive-all-families.json`), an invariant owned by the object type `Order` (MW-12) and a body clause function owned by `Order/size` (MW-17) pass the join, while a clause function owned by an undeclared member `Order/missing` (MW-13), one owned by the field `Order/total` (MW-14), a precondition owned by the object type `Order` (MW-16, `clause-precondition-owned-by-object-type`), an invariant owned by the operation member `Order/size` (MW-18, `clause-invariant-owned-by-operation-member`), an invariant owned by the systems interface `Flow` (MW-22, `clause-invariant-owned-by-systems-interface`), a `postcondition` kind (MW-19, `clause-kind-postcondition`), a clause function with two `clause` bindings (MW-20, `clause-two-kind-bindings`) and one with none (MW-21, `clause-without-kind`) refuse `missing_declaration`/`missing-selection` at the clause function's `node_id`. The `clause-*` ids are the `adverse.json` `clause_owner_cases`. | Test |
| FR-322-AC-56 | A `relationship_end` member of a model-owned relationship resolves to one of the relationship's named ends, `sourceEnd.role` or, when the document declares one, `targetEnd.role`, and refuses `missing_declaration`/`missing-name` for any other name. The `Order-invoiced-Invoice` relationship of the published document declares no `targetEnd.role`, so it names only `invoiced`: `invoiced` resolves (`relationship-end-forward-without-inverse` in `adverse.json` `relationship_end_cases`, admitted by the full reader) and `next` refuses (`relationship-end-names-missing-inverse`; RE-ends-4 and RE-ends-5). `Order-order-Order` is `bidirectional` and names `order` and `next`. `Order-follows-Order` is `source-to-target` and names `follows` and `followedBy`: `follows` resolves (RE-ends-7) and `followedBy`, a named inverse traversed from target to source against that direction, refuses `ill_typed`/`operator-ineligible` at `member.name` (`relationship-end-inverse-against-direction`; RE-ends-8). `Order-twin-Order` names `twin` as both its source and its target role, so `twin` refuses `ambiguous_declaration`/`ambiguous-name` at `member.name` (`relationship-end-names-ambiguous-role`; RE-ends-9). A `relationship_end` whose `declaration` is not a relationship refuses `ill_typed`/`operator-ineligible` at `member.declaration`, after owner recovery and before role lookup (RE-ends-6). A missing role refuses at `member.name`. | Test |
| FR-322-AC-57 | `filament.op.model.navigate` has operator class `query`. `filament.op.model.navigate` and `filament.op.model.reaches` over a model-owned relationship end apply the checks in this order, each refusing at its recorded application pointer: declaration kind (`member.declaration`), role lookup (`member.name`: missing-name, ambiguous-name), receiver effective endpoint (`arguments/0`, and for `reaches` `arguments/1`: an operand conforms to the receiver endpoint type directly or through a supertype, else `ill_typed`/`operator-ineligible`), direction (FR-152; `member.name`), destination multiplicity (for `navigate`, a destination end that declares no multiplicity is `ill_typed`/`operator-ineligible` at `member.name`; an unbounded upper bound and an ordered destination are admitted; `reaches` admits every destination multiplicity, declared or not), then the operation's own type comparison (`navigate`: `result_type` equals the canonical `Reference<U>`, `Option<Reference<U>>`, `Set<Reference<U>>[l,u]`, `Bag<Reference<U>>[l,u]`, `OrderedSet<Reference<U>>[l,u]` or `Sequence<Reference<U>>[l,u]` of FR-152, with no cardinality bound for an unbounded end, else `ill_typed`/`operator-ineligible` at `result_type`; `reaches`: a destination end of the receiver endpoint's own type, single-valued (`[0,1]`, `[1,1]`) or multi-valued (finite or unbounded, ordered or not, unique or not, or with no declared multiplicity), else `ill_typed`/`operator-ineligible` at `member.name`; a `reaches` has no result type to compare, so a multi-valued destination end admits exactly as a single-valued one does). The published `relationship_navigation_cases` RN-01 to RN-27 record each. | Test |
| FR-322-AC-58 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-59 | Structural equality and inequality over U1–U7 require exactly their complete ordered leaf lists. U2's member rename, member reorder, payload swap and source arm reorder have exactly the effects stated with the vectors; U2 requires all three text leaves even when both operands select `Empty`. A missing final leaf refuses `invalid_package`/`operation-law-missing`; reordered leaves or a recursion leaf with a text law refuse `invalid_package`/`operation-law-mismatch`. | Test |
| FR-322-AC-60 | For each `K` of `set`, `bag` and `ordered_set`, equality over `K<Choice>` (U2) requires U2's leaves with one leading `inner` per path; `contains` over that collection (`inner:0`) and a catalogued `result_inner` operation yielding `K<Choice>` require U2's leaves without that prefix. A `result_inner` operation yielding `sequence<Choice>` requires `[]`, while equality over `sequence<Choice>` requires U2's leaves with one leading `inner`. | Test |
| FR-322-AC-61 | The V2 schema admits `member:Right`, `member:_item2`, `position:0`, `position:12`, `recursion:0` and `recursion:12`; it refuses `member:`, `member:1Right`, `position:01`, `position:-1`, `recursion:`, `recursion:01` and `recursion:-1`. The shared catalog includes `union` in `structural_kind`, so equality and inequality admit eligible Union operands under the existing `same_type` constraint and `operand:0` leaf source. | Test |
| FR-322-AC-62 | The settled derived type forms forward aliases to their resolved node without an `alias` node; `Reference<Order>` is an anonymous self-typed `composite_type`/`reference` over `Order`'s model declaration; `Population<Order>[3]` is an anonymous `bounded_domain`/`model_population` whose `semantic_type` is `Set<Reference<Order>>` and whose body binds integer `max = 3`; and a formed `metre / second` quantity is an anonymous self-typed `scalar_type`/`compound_unit` with ordered unit/exponent terms over targetless canonical nominal unit roots whose semantic type is their dimension node, and whose path embeds each term's root-unit node id and exponent text, so a formed `metre^2` and a formed `metre^-1` are two nodes with different paths. | Test
| FR-322-AC-63 | A selected domain package with `Address { street: Text[0, 64; nfc] }` and object `Account { address: Address }` admits a self-typed `model`/`record_value_type` declaration node owned by `Address`; `Account.address` derives the `Address` node as its type and a `field` projection on an `Address` value resolves `street` to `Text[0, 64; nfc]`. The record node has family `record`, and an invariant clause function owned by `Address` passes the owner join. | Test |
| FR-322-AC-64 | A record field whose `typeRef` names another record, including a field inherited by a record subtype, derives the named record node. A record-typed field with `optional` presence derives `Option<Address>`, and one with multiplicity `[0, 3]`, ordered and non-unique, derives `Sequence<Address>[0, 3]`; both retain the declared record node at their innermost element. A finite recursive record reached through an optional field retains the same record declaration node at every level. None derives `Reference<Address>` or an object identity. | Test |
| FR-322-AC-65 | A `model`/`record_value_type` node owned by a selected object type or a node absent from the selected document refuses `missing_declaration`/`missing-selection` in the owner join; one with a missing `owner` refuses `malformed_wire`. An unknown field name on a valid record node refuses `ill_typed`/`operator-ineligible`. A record field whose `typeRef` names an event type, state machine, process, persistence interface or namespace refuses `invalid_model_binding`/`malformed-declaration` at FR-154 intake before member derivation; a record node used as an object reference target refuses `invalid_package`/`invalid-derived-shape`. | Test |
| FR-322-AC-66 | A package with a `protocol`/`protocol_reference` carrier to its local, conforming `protocol_clause` target is admitted with one graph collection; its body target, sole dependency and semantic type bind that exact protocol node. With the body target and sole dependency changed together, a missing local target refuses `missing_declaration`/`missing-name` even when a selected dependency contains that node, and a present non-protocol target or unequal semantic type refuses `ill_typed`/`operator-ineligible`. A non-reference body or extra carrier member fails the V2 schema; a dependency target is not admitted as a protocol reference. The same package with two source references to that protocol is admitted with one carrier node carrying two `expression` occurrences, ordinals 0 and 1, each with its own `source_map` entry, and has the same carrier `node_id` as with one occurrence. A carrier with no occurrence or with an occurrence whose role is not `expression` fails the V2 schema; two `source_map` entries with one (`node_id`, `expression`, `ordinal`) key refuse `invalid_source_map` at the later entry's `/source_map/{i}` pointer, and a carrier whose `occurrences` array repeats an `expression` ordinal refuses `invalid_source_map` at the later occurrence's `/semantic_graph/nodes/{n}/occurrences/{j}` pointer (`n` the carrier's node index, `j` the later occurrence's index); two nodes with one `node_id` refuse `invalid_semantic_graph`. | Test |
| FR-322-AC-67 | The six identities `filament.op.string.eq`, `filament.op.string.ne`, `filament.op.uuid.eq`, `filament.op.uuid.ne`, `filament.op.timestamp.eq` and `filament.op.timestamp.ne` are enumerated by the V2 schema and catalogued as binary `boolean` comparisons with no law or mode, and the V2 schema admits `string`, `uuid` and `timestamp` as a literal `value_kind`. An application of each identity over two operands of its own family, with result `boolean`, no law, no mode and no member, is admitted. An operand of another family (`string` against `text`, `uuid` against `string`, `timestamp` against `uuid`) and an ordering or arithmetic identity over these families (`filament.op.integer.lt` and `filament.op.integer.add` over `uuid` operands) each refuse `ill_typed`/`operator-ineligible`. A `text_profile` law on a `string`, `uuid` or `timestamp` identity refuses `invalid_package`/`operation-law-mismatch`, a `text_profile` mode `invalid_package`/`operation-mode-mismatch`, and a `string` operand of `filament.op.text.eq` `invalid_package`/`operation-mode-type-mismatch`. A literal of `value_kind` `string`, `uuid` or `timestamp` whose `type` is not its own family refuses `ill_typed`/`operator-ineligible`, and a `string`, `uuid` or `timestamp` literal `value` in a non-canonical spelling, on a literal of the right family, refuses `invalid_package`/`invalid-value`. | Test |
| FR-322-AC-68 | A selected domain package whose document declares the event type `OrderPlaced` (`filament.meaning.model.event-type/v1`, with fields `order_id` and `occurred_at`) admits a self-typed `model`/`event_type` declaration node owned by `OrderPlaced`, with a `ModelOwner`. The node has family `record`, a `filament.op.record.project` over a value of its type resolves a field of `OrderPlaced` (own or inherited) to its step 4 type, and an invariant clause function owned by `OrderPlaced` passes the owner join. A `filament.op.structural.eq` or `filament.op.structural.ne` over two `OrderPlaced` operands, or over two `Option<OrderPlaced>`, tuple-holding-`OrderPlaced` or `Set<OrderPlaced>` operands, refuses `ill_typed`/`operator-ineligible`; the same applications over `Money` operands are admitted. A `model`/`event_type` node owned by a record value type, an object type or a node absent from the selected document refuses `missing_declaration`/`missing-selection` in the owner join, one with no `owner` or with a `SourceOwner` and no `declaration` fails the V2 schema (`malformed_wire`), and the V2 schema enumerates the form in the owner-presence rule and the model forms. | Test |
| FR-322-AC-69 | With record value types `Money` and `TaxedMoney` (supertype `Money`) and `GiftTaxedMoney` (supertype `TaxedMoney`) of one selected document, a `filament.op.function.call` argument (the parameter read from the callee's body `parameters` binding) or an operation-call argument of type `TaxedMoney` or `GiftTaxedMoney` at a `Money` parameter is admitted with the argument taken by `ref` and no conversion node; a `Money` argument at a `TaxedMoney` parameter, an argument of an unrelated record, and a `Sequence<TaxedMoney>` argument at a `Sequence<Money>` parameter each refuse `ill_typed`/`operator-ineligible`, as does an argument whose count differs from the parameters' (a callee with no `parameters` binding takes none). A `function` node typed `Money` whose `body` binding references a root expression node typed `TaxedMoney`, and a `case` whose arm bodies are typed `Money` and `TaxedMoney` with result type `Money` (FR-440-AC-4), are admitted; a `Money` body root at a `TaxedMoney` function, and an unrelated record (`Voucher`) body root at a `Money` function, each refuse `ill_typed`/`type-mismatch` at the function node. A `filament.op.record.project` over a `GiftTaxedMoney` or `TaxedMoney` operand whose `field` member names `Money` as `declaration` reads `Money`'s field with the type `Money` gives it, and one naming `GiftTaxedMoney` over a `TaxedMoney` operand refuses `ill_typed`/`operator-ineligible`. `filament.op.collection.contains` over a `Set<Money>` and a `TaxedMoney` operand, and `filament.op.collection.set` over `TaxedMoney` rest arguments with a `Set<Money>` result, are admitted, and a `Set<TaxedMoney>` operand of a `Set<Money>` slot refuses. A `value`/`union_value` node whose `Money` payload position holds a `TaxedMoney` term is admitted. A `filament.op.structural.eq` or `filament.op.structural.ne` over two `Money` operands is admitted with `Money`'s leaves, including when the values are `TaxedMoney` values whose subtype-only text field has no listed leaf. | Test |
| FR-322-AC-70 | A `function` node whose body is an `aggregate` with the first binding `parameters`, an `aggregate` of `reference` terms to `value`/`parameter` nodes in parameter order, (FSL FR-092 builds it, including a parameter the body never reads). A `function.call` application over that callee has arguments counted against that binding and typed against the `semantic_type` of its referenced parameter nodes; a callee without the binding takes none. | Test |
| FR-322-AC-71 | A selected domain package that declares the variant type `Tier` (cases `Gold`, `Standard`) and the object `Account` with field `tier: Tier` admits a self-typed `model`/`variant_type` declaration node owned by `Tier`, with a `ModelOwner`, family `enum`. `Account.tier` derives the `Tier` node as its type, an `optional` field `Option<Tier>` and an ordered non-unique `[0, 3]` field `Sequence<Tier>[0, 3]`, never `Reference<Tier>`. `filament.op.enum.eq` and `filament.op.enum.ne` over two `Tier` operands are admitted; `filament.op.structural.eq` over them, and an ordering application (`filament.op.enum.lt`, `le`, `gt` or `ge`), refuse `ill_typed`/`operator-ineligible`. An `enum_value` node whose `semantic_type` is the `Tier` node and whose case is `Gold` or `Standard` is admitted, and one whose case is not a case of `Tier` in the selected document refuses `invalid_semantic_graph`. The `node_id` is a function of the selected document and the node alone: two units that select the package under different model aliases derive one `Tier` node and one node for each case. A `model`/`variant_type` node owned by a record value type, an object type or a node absent from the selected document refuses `missing_declaration`/`missing-selection` in the owner join, and one with no `owner` or with a `SourceOwner` and no `declaration` fails the V2 schema (`malformed_wire`); the V2 schema enumerates the form in the owner-presence rule and the model forms. | Test (TC-940) |
| FR-322-AC-72 | A selected domain package that declares the process `Flow` (`filament.meaning.model.process/v1`, field `n`, operation `go`) and the state machine `Gate` (`filament.meaning.model.state-machine/v1`, field `open`, operation `toggle`) admits a self-typed `model`/`process` declaration node owned by `Flow` and a self-typed `model`/`state_machine` declaration node owned by `Gate`, each with a `ModelOwner`, family `object`; `Flow.n` and `Flow.go` resolve through step 3 as an object type's members do, and `Reference<Flow>` and `Reference<Gate>` derive `composite_type`/`reference` nodes over the two declaration nodes. A `model`/`persistence_interface` node owned by a declared persistence interface passes the owner join. A process node owned by an object type, a state machine owned by a process, or either owned by a node absent from the selected document refuses `missing_declaration`/`missing-selection` in the owner join, and either carrying no `owner` fails the V2 schema (`malformed_wire`); the V2 schema enumerates the three forms in the owner-presence rule. | Test (TC-233, TC-280) |
| FR-322-AC-73 | A `filament.op.model.reaches` application whose `relationship_end` member carries `population`, the id of a `bounded_domain`/`model_population` node over `Set<Reference<Order>>` where `Order` is the type of the end the member's role names, validates against the V2 schema, lists the population node in its `dependencies`, and is admitted by the full reader, for a `max` of `3` and of `0`. `population` naming a `bounded_domain`/`integer_range` node, or a `model_population` node over another model declaration, refuses `ill_typed`/`operator-ineligible`; `population` naming a node absent from the graph is a listed dependency entry that names no node, refused at stage 4 of FR-322-AC-275 as `invalid_semantic_graph` with no cause at that `dependencies` entry (`/semantic_graph/nodes/6/dependencies/2` in the published vector); a `dependencies` list without the population node is refused `invalid_semantic_graph`; the published `adverse.json` `reaches_population_cases` record each. | Test |
| FR-322-AC-398 | A `filament.op.model.reaches_field` application whose `field` member carries `population`, the id of a `bounded_domain`/`model_population` node over `Set<Reference<Order>>` where `Order` is the object type that owns the field (field type `Reference<Order>`, `Option<Reference<Order>>` or `Sequence<Reference<Order>>[l, u]`), validates against the V2 schema, lists the population node in its `dependencies`, and is admitted by the full reader, for a `max` of `3`, of `0` and with `max` absent, including when the member's `declaration` is a proper subtype of `Order` and the node is over `Order`. `population` naming a `bounded_domain`/`integer_range` node, or a `model_population` node over a model declaration other than the field's owner (the member's `declaration` `D` when `D` is a proper subtype of the owner included), refuses `ill_typed`/`operator-ineligible` at `member.population`; `population` naming a node absent from the graph is refused at stage 4 of FR-322-AC-275 as `invalid_semantic_graph` with no cause at the `dependencies` entry that names no node; a `dependencies` list without the population node is refused `invalid_semantic_graph`; a set-typed or unbounded-sequence field edge with a valid `population` refuses `ill_typed`/`operator-ineligible` at the application; a `population` on the `field` member of a field projection fails the V2 schema, and on a `navigate` application refuses `ill_typed`/`operator-ineligible`; the published `adverse.json` `field_population_cases` record each except the `navigate` refusal. | Test |
| FR-322-AC-399 | A selected timed document whose tuple `Slot` has position `p0` typed `ix://filament/native/Clock` and `p1` typed `Integer`, and whose variant type `Phase` has the cases `Armed` with `payloadType` `ix://filament/native/Clock` and `Idle` with none, is admitted (`TK-08` and `TK-09` admitted): a field `s: Slot` has the clock place whose path is `field(s)`, `tuple(0)` and a field `p: Phase` the clock place whose path is `field(p)`, `union(Armed)`, each with a `resolved_path` row per step ending at the `Clock` terminal; no node stands for either clock; `Phase::Armed` is a `union_value` with the empty payload `aggregate`; the `Armed` place is live exactly while `p` is `Armed`, carries no presence bit, and a postcondition writing `self.p = Phase::Armed(0 ms)` records a `clock_reset` of it; `filament.op.tuple.project` of position `0` in a value position refuses `invalid_timed_model`/`clock-read-outside-constraint`; `Set<Slot>[0, 2]` is a clock collection (FR-415); and a map type keyed by `Slot` or `Phase` refuses `ill_typed`/`operator-ineligible` at its key type. | Test (TC-1361) |
| FR-322-AC-74 | A `bounded_domain`/`model_population` node over `Set<Reference<Order>>` whose body is the empty `aggregate`, with the `max` member absent, is the unbounded population: it validates against the V2 schema and is admitted by the full reader, as the `population` of a `filament.op.model.reaches` application, as a node distinct from the same node with `max` `3`; the node with `max` `3` stays admitted as a bounded population. A `max` of `-1`, a `max` that is not an integer, and a second member beside `max` each refuse `invalid_package`/`invalid-derived-shape` at the population node, and the unbounded node is distinct from the same node with `max` `0`. The three `max` refusals are made by join stage 3 of FR-322-AC-275 (the derived-shape semantic checks, `RM-POP-MAX`), at the population node's `node_id`, and no later stage restates or reaches them. The absent `max` is admitted all the way through the `reaches` application and is not refused `ill_typed`/`operator-ineligible` at `member.population`; the consumer projection of the unbounded node is `AdmittedUnbounded` with no finite extent (Contract IR FR-038-AC-279, FR-053-AC-4). The published `adverse.json` `unbounded_population_cases` record each. | Test |
| FR-322-AC-75 | A diamond with two direct dependencies whose recursively derived closures reach one library identity as structurally unequal packages refuses `invalid_package`/`conflicting-definition`, with both importer-rooted selection-path JSON pointers as loci. A `dependency_reference` naming a transitive-only package refuses `missing_declaration`/`missing-selection` even when that package is in the derived closure. | Test |
| FR-322-AC-551 | A package `P` whose derived closure holds its own `name` refuses `invalid_package`/`definition-cycle` with one locus. Each dependency named below is supplied and admits on its own read, and the package named `P` that a library selects has no selections of its own. With `P` directly selecting `P`, supplied with such a package, the locus is `/lock/dependency_selections/0`. With `P` selecting `L`, whose lock selects `P`, the locus is `/lock/dependency_selections/0/lock/dependency_selections/0`. With `P` selecting `L`, `L` selecting `M` and `M` selecting `P`, the locus is `/lock/dependency_selections/0/lock/dependency_selections/0/lock/dependency_selections/0`. With `P` selecting `A` and `B`, whose locks select `P` supplied as two structurally unequal packages, `P` refuses `invalid_package`/`definition-cycle` at `/lock/dependency_selections/0/lock/dependency_selections/0`, never `invalid_package`/`conflicting-definition`. With `P` directly selecting `P` and no package supplied under `P`, `P` refuses `missing_import`/`missing-selection` at `/lock/dependency_selections/0`. | Test (TC-233) |
| FR-322-AC-552 | For the `own-name-before-diamond` closure vector of `dependency-selection-vectors.json`, supplied as it records, in which the depth-first walk reaches an entry naming the importing package before a later entry that conflicts with an earlier one under `test/x`, the checked-package reader refuses exactly `invalid_package`/`definition-cycle` with the one locus `/lock/dependency_selections/0/lock/dependency_selections/0/lock/dependency_selections/0`, and the ContractPackage reader refuses the same code and cause at `/package/source/lock/dependency_selections/0/lock/dependency_selections/0/lock/dependency_selections/0`. | Test (TC-233, TC-937) |
| FR-322-AC-76 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-77 | The lock of a package whose unit has a non-empty refinement internal list carries `refinement_internals` in canonical order and the member is absent when every list is empty; two compilations of the same sources, one with a non-empty list and one without, recompile to structurally unequal packages through the refinement nodes' `abstract_internal` alone. A member that is `[]` or `null`, an object with an empty `internal` or a third key fails the schema at that value; objects or spellings out of byte order refuse `invalid_package`/`invalid-value` at the later entry's pointer; a repeated `refinement` or spelling refuses `invalid_package`/`conflicting-definition` with both entries as loci. | Test (TC-233) |
| FR-322-AC-78 | The cause `unsupported-wire` is paired only with `unknown_wire`, `unsupported-feature` only with `unknown_required_feature`, and `stale-node-key` only with `invalid_package`, in the FR-272 rows and the `Diagnostic` schema alike; the FR-272 rows of `unknown_contract_version` and `unknown_required_capability` list no cause. | Test (TC-233) |
| FR-322-AC-79 | A `literal` of `value_kind` `quantity` typed by a `scalar_type`/`unit` node is admitted with family `quantity`, the V2 schema enumerates `quantity` as a literal `value_kind`, a quantity literal typed by another family and an integer literal typed by a unit node each refuse `ill_typed`/`operator-ineligible`, and a magnitude not in the canonical spelling refuses `invalid_package`/`invalid-value`. | Test (TC-233) |
| FR-322-AC-80 | A field, operation parameter or operation result `typeRef` of the form `ix://filament/unit/<name>` has the type of the named unit of the checked package, under the multiplicity and presence tables; a name that matches no unit refuses `missing_declaration`/`missing-name`, and an argument of another unit or family refuses `ill_typed`/`operator-ineligible`. | Test (TC-280) |
| FR-322-AC-81 | A unit, a dimension and a record that carry one `declaration` name are admitted, and two units, or two types, that carry one name refuse `ambiguous_declaration`/`ambiguous-name` at the later node in node-id order. A unit, a dimension and a record of one admitted domain package that share a name are admitted with distinct `node_id`s, the paths of the model-owned unit and dimension being `[node_tag, semantic_form, <FCD identity>]`. | Test (TC-233) |
| FR-322-AC-82 | A selected domain package that declares the populations `counters` and `archive` (`filament.meaning.model.population/v1`) admits a self-typed `relation`/`population` declaration node owned by each, with a `ModelOwner`, an empty `aggregate` body; the two `node_id`s differ, and a changed `owner.identity` changes the node's `package`. The owner join admits the node when the document declares a population whose `identity` equals `owner.node` and refuses `missing_declaration`/`missing-selection` for a population owned by an object type, by an undeclared node, and for a `model`/`object_type` or `relation`/`relationship` node owned by a population. A `relation`/`population` node with no `owner` fails the V2 schema (`malformed_wire`) The V2 schema enumerates `population` in the owner-presence rule. A selected document whose `populations` entry lacks an `identity` string, or carries a `node` member, refuses `invalid_model_binding`/`malformed-declaration` at `package_read`, at the owner of the package's `model_root` node, before any graph check, and no population of it is joined; each condition refuses alone (`population-entry-without-an-identity-refused`, `population-entry-with-a-node-member-refused` and `population-entry-lacking-only-an-identity-refused`). The published `adverse.json` `selected_document_populations` holds the `counters` and `archive` entries. | Test (TC-233, TC-280) |
| FR-322-AC-83 | A `filament.op.model.all_instances` and a `filament.op.model.lookup` application whose operand 0 references a population reference are admitted by the full reader, list the node in their `dependencies` and carry no maximum or member type of the population; the reads of `counters` and of `archive` have different population nodes and application nodes, and one population read by both operations is one node. A population reference as the `collection_kind` operand of `filament.op.collection.contains` and as the declaring node and as the `population` link of a `filament.op.model.reaches` `relationship_end` member each refuse `ill_typed`/`operator-ineligible`. The published operation fixture's operand 0 is a `value`/`parameter` binding typed by `Population<Order>[2]`, and the full reader admits it. A population reference as the declaring node of a `filament.op.record.project` `field` member and of a `filament.op.model.dispatch_call` `operation` member each refuse `ill_typed`/`operator-ineligible`. The published `adverse.json` `population_reference_cases` record each case. | Test (TC-233) |
| FR-322-AC-84 | Supply of `dependency_selections` is checked entry by entry in lock order, and the first failing entry is reported alone: two unsupplied entries refuse `missing_import`/`missing-selection` at entry 0; entry 0 supplied and entry 1 unsupplied refuse at entry 1; entry 0 supplied and entry 1 unsupplied refuse at entry 1 alone, never at entry 0. | Test (TC-233) |
| FR-322-AC-85 | A `dependency_reference` refusal's locus is the term's `package` member for `missing-selection`, its `node` member for `missing-name` and the term itself for `operator-ineligible`, each under the pointer of the term in its node's `body`. | Test (TC-233) |
| FR-322-AC-86 | The signature type nodes of a dependency function are the `semantic_type` of each node its `parameters` binding references and the function's own `semantic_type`: a dependency function with a parameter of a declared record type is ineligible (`ill_typed`/`operator-ineligible`), while one whose body only references a declared record is eligible. | Inspection (TC-233) |
| FR-322-AC-87 | A refinement owner with step rows `R0`, `R1` (in `steps` declaration order) from which the compiler derives one node per row has, for the node derived from `R1`, an occurrence with role `generated`, ordinal 1 and a `source_map` region equal to the region of `R1`'s source row; swapping the source order of the two rows swaps their `steps` positions, and so their ordinals. | Test (TC-233) |
| FR-322-AC-88 | A proof-eligible refinement owner with step rows `R0` and `R1` in `steps` order, whose source regions are `[10,20)` and `[30,40)` and whose `declaration` region is `[0,50)`, is admitted when its `source_map` holds a `declaration` occurrence at ordinal 0 and `generated` occurrences on its own node at ordinal 0 with region `[0,50)`, at ordinal 1 with region `[10,20)` and at ordinal 2 with region `[30,40)`, and entries of other nodes do not affect it (`RS-01`). | Test (TC-233) |
| FR-322-AC-89 | With the same two rows written in the other source order (`RS-02`), `steps` lists them in that order, so ordinal 1 holds the region of the row now written first and ordinal 2 that of the row written second. | Test (TC-233) |
| FR-322-AC-90 | A proof-eligible refinement owner with two step rows refuses `invalid_package`/`invalid-value` at the offending `source_map` entry for a `generated` occurrence at ordinal 3, for a second entry with the key of an existing occurrence, for a `generated` occurrence at ordinal 1 that carries `R1`'s region, for an `expression` occurrence at ordinal 1 and for a `declaration` occurrence at ordinal 1; and at `/source_map` for a package that omits the `declaration` occurrence, the `generated` ordinal 0 or the `generated` ordinal 2. | Test (TC-233) |
| FR-322-AC-91 | A refinement owner that is not proof-eligible, with a history field, with an `any` step target or with an abstract field that has no field row, is admitted with its `declaration` occurrence alone and refuses `invalid_package`/`invalid-value` at the first `generated` entry on its node when one is present (`RS-12` to `RS-15`). The hidden field is derived from the abstract model's fields against the `objects` entries' field rows, whatever their order (`RS-14`, `RS-16`, `RS-17`). | Test (TC-233) |
| FR-322-AC-92 | In every published producer-output package (every published positive package except the reader-admission fixture `positive-integer-literal-references.json` of FR-322-AC-93), each operand of a `filament.op.integer.add`, `sub`, `mul`, `negate`, `eq` or `ne` application that is an integer literal typed at the builtin Integer node is an inline `literal` term with `value_kind` `integer` and that type, and no such operand is a `reference` to a `value`/`literal` node of `value_kind` `integer`, whatever the node's type. In `positive-two-owners-a.json` and `-b.json` the `three` `expression`/`binary` application holds the inline operands `1` and `2` and has empty `dependencies`; in `positive-operation-identities.json` the `integer.mul` and `integer.add` hold `7` and `-2` inline, and the `value`/`literal` nodes `7` and `-2` are present for the nodes that reference them. | Test (TC-233) |
| FR-322-AC-93 | The reader admits the reference form of an integer literal operand under the six operators: `positive-integer-literal-references.json` carries the `three` `expression`/`binary` application of `filament.op.integer.add` over references to two `value`/`literal` nodes, with no `declaration` and one `expression` occurrence; it validates against the V2 schema and passes every reader check, and its `three` node has a different `node_id` from that of `positive-two-owners-a.json`, which holds the inline form. A `value`/`literal` node has only a literal body and no dependencies (FR-322-AC-39), so this application is an expression node. | Test (TC-233) |
| FR-322-AC-94 | `filament.op.reference.upcast` admits an operand `Reference<S>` with `type_argument` `Reference<T>` exactly when `S` and `T` are selected object types of one document and `S` conforms to `T` along declared supertypes: one type to itself, a subtype to its supertype, a subtype two levels down to its root, and a type with two supertypes to either. A supertype to its subtype (a downcast), two unrelated object types, a systems interface with no declared supertype to an object type, a reference to a relationship at either end and an operand of family `object` refuse `ill_typed`/`operator-ineligible`. An operand or member whose owner is not selected refuses `missing_declaration`/`missing-selection`. | Test |
| FR-322-AC-95 | The full reader admits each published positive fixture whose graph holds no `recursion_group`, both as published and with its `semantic_graph.nodes` reversed and sorted ascending by node-id order. The shared-reader route retains its thirteen fixtures, with `positive-dependency-call.json` read with `positive-dependency-library.json` supplied; its two existing exclusions, `positive-timed-clause-nodes.json` and `positive-timed-slot-nodes.json`, retain the timed-model checks of TC-367. The additional `positive-guard-families.json` fixture uses the capable strict-reader route for all three forms; it is excluded only from the shared-reader route, not from this criterion's reorder controls. The `operand_rows` move with the nodes and each row entry and each document-held index segment is rewritten to its node's new graph index (a dependency-position entry is unchanged). A reversed graph names later nodes through its operand rows, and it is admitted. Each reorder that changes the node sequence yields a structurally unequal package whose nodes have the same structural keys and the same bytes as published, and the reader reports no refusal for the order of the nodes. | Test (TC-233) |
| FR-322-AC-96 | Every node of every published positive fixture carries exactly the `dependencies` list that FR-322 `dependencies` rules 1 to 4 rebuild from the node as written, or, for a node form whose body artifact states its own list, that list: in `positive-all-families.json` the `expression`/`reference` node and the `correspondence`/`source_locus` node each list their body target, and the `bounded_domain`/`integer_range` node lists its `semantic_type`; in `positive-operation-identities.json` the `bounded_domain`/`model_population` node lists its `semantic_type` alone, not its `max` literal's `type`. The full reader refuses `invalid_semantic_graph` at the node's `/dependencies` for the `expression`/`reference` node with `[]`, the `integer_range` node with `[]`, the `model_population` node with the Integer node added, and a `value`/`parameter` node listing its `semantic_type`. | Test (TC-233) |
| FR-322-AC-97 | The V2 schema admits a `value`/`parameter` node whose body binds `name` then `level`, and a `scalar_type`/`compound_unit` node; a parameter body with `level` before `name`, or with a third member, fails the V2 schema (`malformed_wire`). The full reader admits every published positive fixture, and each `value`/`parameter` node of one is distinct by `name` and `level`. | Test (TC-233) |
| FR-322-AC-98 | Step 1 over a selected document that carries `dimensions` and `units` (FR-154-AC-19's `Time`, `Rate`, `s` and `ms`) and an object type with a clock field reads every dimension and unit node and the clock field into the declarations steps 2 to 4 read, in authored order; the same document with `dimensions` and `units` absent reads as one with both lists empty; a selected document whose `units` holds a unit with `scale` `0` refuses at stage `package_read` with FR-154's `invalid_model_binding`/`malformed-declaration` and its loci. | Test (TC-280) |
| FR-322-AC-99 | With the unit of compilation declaring `dimension Time; unit s : Time = 1; unit ms : Time = 1/1000 * s;` and the admitted domain package `acme/rpc` declaring base dimension `Rate`, root unit `us` of `Rate` and its own unit `ms` of `Rate` (`target` `us`, `scale` `1000`), a field typed `ix://filament/unit/ms` has type `Quantity<ms>` over the source unit's node and a field typed `ix://filament/unit/acme/rpc/ms` has type `Quantity<M::ms>` (with `model M = "acme/rpc"`) over the package unit's node, two distinct `scalar_type`/`unit` nodes with no `ambiguous_declaration`; the package unit node carries no `declaration`, its `owner` is `{kind: "model", identity: "acme/rpc", node: "ix://acme/rpc/unit/ms"}`, its `node_id.path` is `["scalar_type", "unit", "ix://acme/rpc/unit/ms"]` and its `node_id` is distinct from the source `ms` node's, and it depends exactly on the package `Rate` node and the package `us` node; a field typed `ix://filament/unit/rpc/ms` refuses `missing_declaration`/`missing-name`. A field typed `ix://filament/native/Clock` resolves as a `field` member to the clock type with no checked-package node; a `field` application over it in a value position refuses `invalid_timed_model`/`clock-read-outside-constraint`, while the same clock as the operand of an atomic clock constraint in a guard or time invariant raises no such refusal. | Test (TC-280) |
| FR-322-AC-100 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-101 | A `literal` of `value_kind` `reference` typed by the `composite_type`/`reference` node over a `model`/`object_type` node, with `value` `7331`, is admitted with family `reference`, and the V2 schema enumerates `reference` as a literal `value_kind`. The same literal with `value` `7G31`, `733`, `73A1` or empty text refuses `invalid_package`/`invalid-value` at `value`; typed by the reference node over a `model`/`process` node, or by an integer node, it refuses `ill_typed`/`operator-ineligible`. | Test (TC-965) |
| FR-322-AC-114 | A `rational` literal typed by a `scalar_type`/`rational` node with value `0`, `1`, `-3`, `1/2` or `-7/2` is admitted with family `rational`, and one with value `2/2`, `1/1`, `02`, `+1`, `2/4`, `1/0`, `0/5`, `1/-2`, `2.5` or empty text refuses `invalid_package`/`invalid-value`. | Test (TC-233) |
| FR-322-AC-102 | A field typed `ix://filament/native/Bytes` has the type `Bytes` over a `scalar_type`/`bytes` node, a field typed `ix://filament/native/JsonObject` has the type `JsonObject` over a `scalar_type`/`json_object` node, and a field with a `maxLength` constraint typed `Bytes` has the type `Bytes`; with multiplicity `[0, unbounded]` and unordered unique they give `Set<Bytes>`. Two fields typed `Bytes` name one node. `Bytes` and `JsonObject` are equality-stable types, and a `Bytes` is distinct from a `String` and from a `Text`. | Test (TC-280) |
| FR-322-AC-103 | An application of `filament.op.bytes.eq`, `filament.op.bytes.ne`, `filament.op.json_object.eq` or `filament.op.json_object.ne` over two operands of its own family has result `boolean` with no law, mode or member; `filament.op.bytes.length` over one `bytes` operand has result `integer`; `filament.op.bytes.concat` over two `bytes` operands has result `bytes`. A `bytes` against a `string`, `text` or `json_object` operand, `filament.op.bytes.concat` over a `json_object` operand, an ordering identity (`filament.op.integer.lt`) over `bytes`, and any `filament.op.integer.add` or member-access identity over `json_object` each refuse `ill_typed`/`operator-ineligible`. A literal of `value_kind` `bytes` with `value` `""`, `"00ff"` or `"deadbeef"` is admitted, and with `value` `"00FF"`, `"0"`, `"0x00"` or `"00 ff"` refuses `invalid_package`/`invalid-value`; a literal of `value_kind` `json_object` with `value` `"{}"`, `"[]"`, `"3"`, `"null"` and `"{\"a\":1,\"b\":[true,null]}"` is admitted, and with `value` `"{\"b\":1,\"a\":1}"`, `"{\"a\": 1}"`, `"{\"a\":1.0}"`, `"{\"a\":9007199254740993}"`, `""`, `"{"` or `"{\"a\":1,\"a\":2}"` refuses `invalid_package`/`invalid-value`. A `bytes` or `json_object` literal whose `type` is not its own family refuses `ill_typed`/`operator-ineligible` even when its `value` is also non-canonical. The V2 schema lists `filament.op.bytes.eq`, `.ne`, `.length`, `.concat`, `filament.op.json_object.eq` and `.ne` in `OperationIdentity`, and a package applying each validates against the V2 schema. | Test (TC-280) |
| FR-322-AC-104 | With the unit of compilation declaring `dimension Time; unit s : Time = 1; unit ms : Time = 1/1000 * s;` and no selected package declaring `s`, a field typed `ix://filament/native/Duration` has the type `Quantity<s>` over the node of `s`, the same node as a field typed `ix://filament/unit/s`, and `Duration` against `Quantity<s>` is one type; a `Duration` against a `Quantity<ms>` compares only after FR-142's explicit conversion, and `1500 ms` converted to `s` equals the `Duration` `3/2`. A `Duration` field of an object type of an admitted domain package `acme/rpc` that declares base dimension `Time` and root unit `s`, with a unit of compilation declaring no `s`, has the type `Quantity<s>` over that package unit's node. With neither declaring `s` the field refuses `missing_declaration`/`missing-name`; with `unit s : Length = 1` and no dimension `Time`, or with `s` typed by a derived dimension named `Time`, the member has no type and the application refuses `ill_typed`/`operator-ineligible`. | Test (TC-280) |
| FR-322-AC-105 | With the unit of compilation declaring `dimension Time; unit s : Time = 1; dimension Speed = R::Time ^ -1; unit tenth : R::Time = 1/10 * R::s;` and the admitted domain packages `acme/rpc` (alias `R`) and `acme/flow` (alias `F`) each declaring base dimension `Time` and root unit `s` of it, the unit graph holds three `scalar_type`/`dimension` nodes named `Time` with pairwise distinct `node_id`s: the source node under a `SourceOwner`, and two package nodes with no `declaration`, `owner` `{kind: "model", identity: "acme/rpc", node: "ix://acme/rpc/dimension/Time"}` and `{kind: "model", identity: "acme/flow", node: "ix://acme/flow/dimension/Time"}`, each `node_id.path` `["scalar_type", "dimension", <its FCD identity>]`, with no `ambiguous_declaration` among them; each package root `s` depends on exactly its own package `Time` node; the source `Speed` node is self-typed and its `terms` hold the `acme/rpc` `Time` node id with exponent `-1` and depend on exactly that node; `tenth` has `dimension_node_id` the `acme/rpc` `Time` node id and `target_unit_node_id` the `acme/rpc` `s` node id; the strict reader admits the package. | Test (TC-280) |
| FR-322-AC-106 | A selected document whose object type `Call` has a clock field `x`, a record value type `Timer` with a clock field `x` and a data field `n`, a field `t` typed `Timer`, an optional clock field `w`, an operation `reset` with a parameter `c` typed `ix://filament/native/Clock` and an operation `clk` with a result typed `ix://filament/native/Clock` reads each as a clock member; the `Timer` `record_value_type` node lists `n` only, no node stands for `c`, the result of `clk`, `x`, `t.x` or `w`, and `w` is `Option<Clock>`. A `field` application that resolves to `x`, `t.x` or `w` in a value position refuses `invalid_timed_model`/`clock-read-outside-constraint`. | Test (TC-280) |
| FR-322-AC-107 | With the unit `ms` of `acme/rpc`, an alias `D` whose `target` is `ix://filament/unit/acme/rpc/ms`, a sequence type whose `items` is that reference, a map type whose `keys` is `ix://filament/native/Text`, whose `values` is that reference and whose `bound` is `{lower: 0}`, and a field typed `D` have the types `Quantity<M::ms>`, `Sequence<Quantity<M::ms>>`, `Map<Text, Quantity<M::ms>>` and `Quantity<M::ms>`, over the one `scalar_type`/`unit` node of `ms`, and introduce no node of their own. | Test (TC-280) |
| FR-322-AC-108 | A literal of `value_kind` `float32_bits` typed by a `float32` type with `value` `3f000000`, `00000000`, `80000000` or `7fc00000` and a literal of `value_kind` `float64_bits` typed by a `float64` type with `value` `3fe0000000000000`, `0000000000000000`, `8000000000000000` or `7ff8000000000001` is admitted; a `float32_bits` literal with `value` `3F000000`, `0x3f000000`, `3f00000`, `3f0000000`, `0.5` or the JSON number `1056964608`, and a `float64_bits` literal with `value` `3FE0000000000000`, `0x3fe0000000000000`, `3fe000000000000`, `3fe00000000000000`, `0.5` or the JSON number `4602678819172646912`, each refuses `invalid_package`/`invalid-value` at the literal's `value`; a `float32_bits` literal typed by a `float64` type and a `float64_bits` literal typed by a `string` type refuse `ill_typed`/`operator-ineligible` even when the `value` is also non-canonical. The `value` of every `float32_bits` and `float64_bits` literal in `positive-operation-identities.json` is in this spelling. | Test (TC-233) |
| FR-322-AC-109 | A selected document whose object type `Call` has a field `s` typed `ix://filament/native/Clock` with multiplicity `{0, 3, true, false}`, a field `b` typed `Clock` with `{0, 3, false, false}`, a record value type `Timer` with a clock field `x` and a data field `n`, a field `ts` typed `Timer` with `{0, 3, true, false}`, a sequence type `CS` whose `items` is `Clock` and a map type `CM` whose `keys` is `Text`, whose `values` is `Clock` and whose `bound` is `{lower: 0}` reads `s`, `b`, `CS` and `CM` as clock collections with no node, and `ts` as the `bounded_domain`/`collection_bounds` node with bounds `0` and `3` over the `composite_type` node of form `sequence` over the `Timer` node that lists `n` only; a `field` application over `s`, `b` or `ts` in a value position other than the shape reads the `Clock` row admits (`size`, `present`, an index or key being in range), which are recorded data predicates and read no clock, refuses `invalid_timed_model`/`clock-read-outside-constraint`; `size(self.ts)` (a data read, the element holding data) and `size(self.s)` (a `size_read`) are such shape reads and are admitted (FR-322 "Size"); and a clock constraint over `ts`'s elements raises no such refusal. | Test (TC-280) |
| FR-322-AC-110 | The `Timer` data part node of AC-109 is the same node whether `Timer` is held by a field of multiplicity `{1, 1}`, `{0, 3, true, false}` or `{0, 3, false, true}`; a clock collection written in two models with equal element types, bounds and kinds has equal types, and a model that changes only a clock collection's declared maximum yields a structurally unequal package. | Test (TC-280) |
| FR-322-AC-116 | With the unit of compilation declaring `dimension Time; unit s : Time = 1;` and the admitted domain package `acme/rpc` declaring base dimension `Time` and root unit `s`, a `Duration` field of an object type of `acme/rpc` has the type `Quantity<s>` over the package unit's node (`ix://filament/unit/acme/rpc/s`), never ambiguous with the source `s`, and a `Duration` field declared by the unit of compilation has the type `Quantity<s>` over the source unit's node; the two types are different (FR-142), so comparing them without conversion refuses `ill_typed`. A package declaring base dimension `Time` and units `s` (root) and `min` (scale 60 to `s`) gives `Duration` the root `s`; a package declaring `Time` with root `sec` and `s` of scale 60 to `sec` (a minute) refuses the `Duration` field `ill_typed`/`operator-ineligible`, as does `s` with scale 1 and offset 5 to its root; `s` that reaches the root through `t` with scale 60 from `s` to `t` and 1/60 from `t` to the root (composed scale 1) is admitted. A package that declares `s` while the unit of compilation declares its own base dimension `Time` and `s` gives the package member the package's own `s` of the package's own `Time`; the source `Time` is never the package member's `Time`. A package declaring no `s` with the unit of compilation declaring `s` gives its `Duration` member the source `s`. | Test (TC-280) |
| FR-322-AC-111 | `filament.op.ieee.float64.negate` over one `float64` operand typed `Float64[nearest-even]` has `result_type` the operand's type node, the law `ieee_profile` selecting the lock's IEEE definition, mode `null`, no member and no leaves; the same over `float32` with `filament.op.ieee.float32.negate`. A `float32` operand of the `float64` identity, a `float64` operand of the `float32` identity, two operands, a `result_type` of another type node (`Float64[toward-zero]` over a `Float64[nearest-even]` operand), an `integer` or `decimal` operand, a `rounding` mode on the node and a missing `ieee_profile` law refuse as the reader order states (`operator-ineligible` for the operand, arity and result, `operation-mode-mismatch` for the mode, `operation-law-missing` for the law); a lock that selects no `ieee_profile` refuses `operation-law-unselected`. The identities `filament.op.ieee.float64.eq`, `filament.op.ieee.float64.ne` and `filament.op.ieee.float64.lt` refuse `unknown-operation`. | Test (TC-233) |
| FR-322-AC-112 | `filament.op.structural.eq` and `.ne` over `record R { x: Float64[nearest-even]; t: Text[0,8;nfc]; }` are admitted with the leaves `["field:x"]` (laws `[ieee_profile]`, mode `null`) and `["field:t"]` (the `nfc` law and mode) in field order; over `Option<Float64[nearest-even]>` with the leaf `["inner"]`; over `union U { V(Float32[exact]), N }` with `["member:V", "position:0"]`; over `Sequence<Float64[nearest-even]>` with `["inner"]`; over a record holding no float and no text, none. A `filament.op.collection.set` whose result is `Set<Float64[nearest-even]>` lists the leaf with no path segment under `result_inner`. A float leaf missing from `leaves`, one listing no law, one listing the text profile law or a mode, and a lock without the `ieee_profile` selection refuse as a text leaf does. The occurrences `filament.op.ieee.numeric_equal` over two `float64` operands, and `filament.op.boolean.not` over it, are admitted as the lowering of `=` and `!=`. | Test (TC-233) |
| FR-322-AC-113 | A literal of `value_kind` `decimal` typed by `Decimal[0, 1000; 0, 2; nearest-even]` with `value` `"1.25"`, `"0.05"`, `"10"`, `"0.00"`, `"1000"`, `"0.5"`, `"1000.00"` and `"1.250"` is admitted because each is a member by value, and with `value` `".5"`, `"1."`, `"+1.5"`, `"01.5"`, `"-0.0"`, `"1e2"`, `"1/4"` and `""` (not canonical spellings), and `"1.255"` (membership scale 3 above the scale bound), `"1001"`, `"1000.01"` (membership coefficient above the bound) and `"-1"` refuses `invalid_package`/`invalid-value`; `"1.0"` and `"1.00"` are two literals. Typed by `Decimal[-1000, 1000; 1, 2; nearest-even]`, `"-0.5"`, `"5"` (membership scale 1, coefficient 50) and `"100"` are admitted and `"1001"` refuses `invalid-value`. A `decimal` literal typed by an `integer` or `string` node refuses `ill_typed`/`operator-ineligible` even when its value is also malformed. | Test (TC-233) |
| FR-322-AC-117 | `filament.op.collection.sequence.drop_first` over a `Sequence<Integer>[0,9]` operand and `filament.op.collection.ordered_set.drop_first` over an `OrderedSet<Integer>[0,9]` operand are admitted with a `result_type` of the operand's family (`Sequence<Integer>[0,8]` and `OrderedSet<Integer>[0,8]`), no law, no mode, no member and no leaves; `filament.op.collection.remove_one` over `Bag<Text[0,8;nfc]>[0,9]` and a `Text[0,8;nfc]` value is admitted with the one leaf of the empty path (`inner:0` adds no `inner` segment) carrying the `nfc` law and mode as `contains` lists it, over `Set<Float64[nearest-even]>[0,9]` and a `Float64[nearest-even]` value with the empty-path float leaf carrying `ieee_profile` and mode `null`, and over `Sequence<Integer>[0,9]` with no leaf. A `drop_first` identity over a `Set` or `Bag` operand, a `drop_first` whose family differs from its operand's, a `remove_one` whose value is not the element type, one operand, or a `result_type` of another family, and a `drop_first` or `remove_one` listing a law, a mode or a member refuse as the reader order states (`operator-ineligible` for the operand family, arity, constraint and result type; `operation-law-mismatch`, `operation-mode-mismatch` and `operation-member-mismatch` for the rest). | Test (TC-233) |
| FR-322-AC-118 | Withdrawn: the dimension-equivalence vectors it checked are removed. | Withdrawn |
| FR-322-AC-119 | An `application` of `filament.op.quantity.negate` with one `quantity` operand typed by the unit node of `m` is admitted with result type the unit node of `m`, no laws, `mode` `null` and no member; a second operand or a non-`quantity` operand (an `integer`) refuses `ill_typed`/`operator-ineligible`, a `mode` value refuses `invalid_package`/`operation-mode-mismatch` and a `laws` entry refuses `invalid_package`/`operation-law-mismatch`; the V2 schema enumerates `filament.op.quantity.negate` in `OperationIdentity` directly after `filament.op.quantity.sub`, and the catalog entry of `filament-verification-contracts` carries it. | Test (TC-187) |
| FR-322-AC-120 | A timed state model has one owned `timed_model` root and one `timed_model`-tagged node per source, clock place, reset, guard, invariant, urgency and clock constraint; their references resolve to correctly typed nodes, their required data enter each node's body, and the reader reconstructs the producer's checked timed model and normalized constraints. The semantic refusal vectors identify the first defect at these JSON pointers (`i` is the indexed graph node and `j` the indexed aggregate member): a missing root is `invalid_package`/`missing-timed-model` at `/semantic_graph/nodes`; a dangling or wrong-kind tick operation is `invalid_package`/`timed-node-reference` at `/semantic_graph/nodes/{i}/body/members/3/value/target`; a dangling clock-place reference is `invalid_package`/`timed-node-reference` at `/semantic_graph/nodes/{i}/body/members/3/value/members/{j}/target`; a second place node of one path (`TM-12`) can carry only a forged `resolved_path` row, so its row join, which follows the aggregate order check (FR-322-AC-260) and precedes the repeated-path determination (`duplicate-clock-place`), refuses it `invalid_package`/`malformed-clock-place` at the first differing row `/semantic_graph/nodes/{i}/body/members/2/value/members/{j}` (the repeated-path cause `duplicate-clock-place` is reachable only for a repeated path whose every row joins, which a conforming package cannot contain), while one place node listed twice (`TM-30`) repeats its order key and refuses `invalid_semantic_graph`, with no cause, at the repeated member (FR-322-AC-260); an unlisted `clock_guard` node is `invalid_package`/`timed-node-reference` at `/semantic_graph/nodes/{i}/body` (FR-322-AC-243); a noncanonical path order is `invalid_package`/`malformed-clock-place` at `/semantic_graph/nodes/{i}/body/members/1/value/members/{j}`; and a non-time unit or nonpositive period is `ill_typed`/`invalid-time-quantity` at `/semantic_graph/nodes/{i}/body/members/1/value` or `/semantic_graph/nodes/{i}/body/members/4/value/value`, respectively. Reader checks use ascending node-id order. | Test (TC-233, TC-367; semantic vectors TM-09..TM-14) |
| FR-322-AC-121 | The reader runs body steps in the order state-graph, temporal, abstraction, implementation-guarantee, composition, refinement, terminal, step-relation, hyperproperty, hybrid, timed-model, protocol, schedulability, after state checks and before operation checks. In a schema-valid package with independent abstraction, refinement and terminal defects and no earlier defect, the abstraction step reports first; repairing only that defect reports refinement, and then repairing only the refinement defect reports terminal. When a schema-valid package has a defect in its timed-model graph and protocol graph but no earlier defect, the timed-model step reports first, when that timed defect is repaired the protocol step reports, and when a hybrid defect is added the hybrid step reports before the timed-model step. | Test (TC-233) |
| FR-322-AC-122 | A checked package containing each of the eight `timed_model` structural forms is admitted with each node's self `semantic_type`; removing, adding, reordering or changing the type/count of any required child is refused by the published wire schema. | Test (TC-367; `proposals/checked-package-v2/fixtures/positive-timed-model-nodes.json`, `timed-model-node-vectors.json`) |
| FR-322-AC-123 | The timed root's `time_dimension` reference and source unit's `dimension_node_id` name the same nominal node, and that node is the selected base dimension `Time`. A dimension-name lookup, dimension equivalence, derived dimension or declaration-order inference never substitutes a different node. A mismatched root/unit reference or a unit of another dimension refuses `ill_typed`/`invalid-time-quantity`; changing the explicit binding changes the timed root's body. | Test (TC-367; TM-06, TM-07) |
| FR-322-AC-124 | Every clock-place path step has exactly one matching `resolved_path` row; rows identify owner, member identity and declared type, and collection rows carry kind and bounds. The final row is the `Clock` terminal. The reader resolves rows against the authenticated selected model without reopening source; for an explicit timed owner, the first declaring type may differ from that root owner while resolving within the same selected model, as FR-415-AC-32 requires. An absent row, mismatched path, undeclared member, coherently forged member chain, foreign/unselected declaring type, wrong terminal type, or wrong collection bound refuses `invalid_package`/`malformed-clock-place` at the affected path step `/semantic_graph/nodes/{i}/body/members/1/value/members/{j}` or resolved-path row `/semantic_graph/nodes/{i}/body/members/2/value/members/{j}`. The positive `Order.clockMap["key"]` vector records the selected `Order` field as `Map<Text, Clock>`, its map-value slot, and terminal Clock. | Test (TC-367; TM-07, TM-15..TM-19, TM-22; CK-43) |
| FR-322-AC-125 | A tick source's `operation` reference targets a `state`/`operation_anchor`; its anchor context equals both the tick source's `model` and the timed root's `model`, and its operation resolves as a declared operation of that model. A function node or an anchor of another model refuses `invalid_package`/`timed-node-reference` in the timed-model step. An unresolved name on a model-owned operation anchor is refused earlier by FR-342 as `missing_declaration`/`missing-name` at the operation member. A valid anchor advances time by the exact positive period per occurrence. | Test (TC-367; TM-08, TM-11, TM-20, TM-21) |
| FR-322-AC-131 | `ExecutionPoint` has exactly `initialization{name: AnchorName}`, `handler{name: AnchorName}`, `pre{operation: AnchorName}` and `post{operation: AnchorName}` variants; each rejects unknown tags, missing/extra members and empty names. The state-clause application and operation-anchor body carry it at the locations FR-341/FR-342 specify, so a point is part of that node's body; omitting it is distinct from every point. | Test (TC-233) |
| FR-322-AC-126 | I2 refuses a tick source that owns any clock place as `invalid_package`/`clock-without-dense-time` at the offending place node's `model` binding pointer `/semantic_graph/nodes/{place}/body/members/0/value/target`. A tick source with no places remains admissible; TM-23 starts from the positive tick fixture, adds the positive dense fixture's valid clock-place node to its root, and reports the appended place node's model pointer. | Test (TC-367; TM-23) |
| FR-322-AC-127 | The timed root names the exact base `Time` dimension node and the source unit's `dimension_node_id` equals that node by identity. I2 refuses a source unit in base `Length`, a derived non-Time dimension, or a nominal derived-Time dimension as `ill_typed`/`invalid-time-quantity` at `/semantic_graph/nodes/{source}/body/members/1/value/target`, for both dense and tick sources. Dimension equivalence, matching dimension terms, names and declaration order do not substitute for this identity equality. | Test (TC-367; TM-24..TM-29) |
| FR-322-AC-128 | A checked package with refinement steps carries one closed `refinement_step_rows` entry for every step of every refinement owner, keyed by that owner's retained node id and zero-based step position in declaration order; its regions are part of no node body. The reader admits the `RS-01` and `RS-02` row regions, each keyed by (owner, ordinal) for its own source order, and refuses an absent or incomplete sidecar at `/refinement_step_rows`, and a wrong owner, out-of-range ordinal or duplicate pair at the offending entry. | Test (TC-233) |
| FR-322-AC-129 | A proof-eligible refinement owner with source rows `R0` and `R1` is admitted only when generated occurrence ordinals 1 and 2 each carry exactly the region of the corresponding `refinement_step_rows` entry; changing either generated region or its row-region carrier alone leaves every node unchanged but refuses `invalid_package`/`invalid-value` at that `source_map` entry. A refinement that is not proof-eligible still carries every row-region entry and no generated occurrence. | Test (TC-233, TC-310) |
| FR-322-AC-130 | The closed V2 schema admits a refinement `class_catalog` with ordered concrete and abstract declared classes (local `NodeRef` versus local-or-dependency `RefinementKey`), typed binders and source-default memory classes, and refuses a missing or extra class-entry member or a wrong key shape. A `memory drain` entry carries `drain: store-buffer-flush`; the catalog includes `memory drain` for each of `sc`, `tso` and `ra` that occurs as a source default, and `memory flush` for `tso` when it occurs, without a `drain` member. In an admitted protocol refinement, removing a local class node or binder type from `dependencies` refuses in graph shape before class joins. A model-only refinement retains its nine-member body with no catalog. Each V2 `protocol_clause` with `owner_model` carries that exact target in `dependencies` and in the final path operand described by "Protocol clause owner identity"; a `protocol_clause` without `owner_model` retains only its declaration path. Other node forms do not use the path exception. | Test (TC-233, TC-310, TC-946) |
| FR-322-AC-132 | For each selected domain-package identity, a package contains exactly one self-typed `model`/`model_root` node with the closed `{kind: "model_root", identity}` owner, one `generated` occurrence at ordinal zero mapped to the existing model-selection source region; this form exists regardless of declaration count and its `node_id` is determined by the selected identity, never by a model alias or representative declaration. The V2 schema rejects a root without `ModelRootOwner`, a `ModelRootOwner` on another node form and an extra owner member; the join of the owner's identity to a supplied document is a reader rule, not a schema rule (FR-322-AC-135). The reader admits it without a new FCD declaration or selection field. | Test |
| FR-322-AC-133 | A refinement `class_catalog` is unique and ordered by catalog key (FR-375): a declared class by its alias-free `class` spelling, a memory class by (`class`, `memory_model`), compared by `class` bytes then `memory_model` bytes. The closed V2 schema admits three `memory drain` entries for `sc`, `tso` and `ra` (schemas cannot state order or uniqueness); the reader refuses a drain entry reordered from `ra`, `sc`, `tso`, or a repeated (`class`, `memory_model`) pair, as `invalid_semantic_graph` at the offending array entry in refinement step 2. A concrete or abstract declared entry `activate <protocol>` is admitted as an ordinary declared class (`node` and `binder_types`), with no schema change. | Test (TC-233, TC-310) |
| FR-322-AC-134 | Every published positive package that selects a domain package carries exactly one `model`/`model_root` node per selected identity, appended after its other nodes, equal to the node derived from the identity alone, with its `node_id`, owner, empty aggregate body, empty dependencies and self `semantic_type`, and one `source_map` entry for it (role `generated`, ordinal zero) appended after the other entries; packages with equal rows carry the same root node. | Test (TC-310) |
| FR-322-AC-135 | The V2 schema rejects a root without an owner, with an extra owner member and a `ModelRootOwner` on an object type, and admit a root whose owner names no supplied document. The reader refuses the first three `malformed_wire`, an owner naming no supplied document `missing_import`/`missing-selection` at `/semantic_graph/nodes/{i}/owner/identity` and a repeated root `invalid_semantic_graph` at the second node's `owner`. | Test (TC-310) |
| FR-322-AC-136 | Each root has one source-map entry, role `generated`, ordinal zero, with at least one non-empty region, each naming a `lock.sources` entry. The entry is the producer-asserted selection-to-source relation; no reader verifies that a region is the selecting occurrence and the published one-byte regions are placeholders. | Test (TC-310) |
| FR-322-AC-137 | Every published selected-model package contains the node and source-map entry a producer derives from each selected identity, last in graph order and last in the source map; a producer conformance run compares its emitted root for an identity with that node. | Test (TC-310) |
| FR-322-AC-138 | `model-root-vectors.json` publishes the controls `MR-00` (unmutated, admitted), `MR-01` to `MR-03` (schema-invalid, `malformed_wire`), `MR-04` (unjoined owner, one defect) and `MR-09` (repeated root) as RFC 6902 patches with schema validity and the refusal code, cause and pointer; the QSpec test runs them from the file. | Test (TC-310) |
| FR-322-AC-139 | Withdrawn: the dimension-equivalence wire vectors it checked are removed. | Withdrawn |
| FR-322-AC-140 | A selected domain package that declares the tuple value type `Pair` (positions `p0: Boolean`, `p1: Integer`) admits a self-typed `model`/`tuple_value_type` declaration node owned by `Pair`, with a `ModelOwner` whose `node` is `ix://acme/shapes/Pair`, no `declaration`, the empty aggregate body and empty `dependencies`; its family is `tuple`, and no position is a node, an owner or a `source_map` key. The V2 schema enumerates `tuple_value_type` in the owner-presence rule and the model forms. A `tuple_value_type` node with no `owner`, with a `SourceOwner` and no `declaration`, with a `declaration` beside a `ModelOwner` or with a `version` in its owner fails the V2 schema (`malformed_wire`), one with a non-empty body refuses `invalid_package`/`invalid-derived-shape` at `/semantic_graph/nodes/{n}/node_id` as any model declaration node does (`TW-27`), and one owned by a record value type, an object type, a variant type or a node the document does not declare refuses `missing_declaration`/`missing-selection` in the owner join. | Test (TC-940) |
| FR-322-AC-141 | `filament.op.tuple.project` over a value of the `Pair` node with the member `{kind: "position", declaration: Pair, position: 0}` has result type the `Boolean` node and with position `1` the `Integer` node; a position equal to or above the number of positions, and a `declaration` that is not the operand's tuple node, refuse `ill_typed`/`operator-ineligible`. A position whose `typeRef` names a tuple, a variant type or a record value type has that type's declaration node as its type (a tuple `Nest` with positions `Pair` and `Shape` projects the `Pair` node and the `Shape` node), a position is never typed `Option`, a collection or a `Reference`, and a `field` field typed `Pair` derives the `Pair` node, never a `composite_type`/`tuple` node. | Test (TC-940) |
| FR-322-AC-142 | The tuple `node_id` is a function of `owner` alone. Swapping the position types of `Pair` (positions `Integer`, `Boolean`) leaves the `node_id` of the `Pair` node unchanged and changes the selected document, and leaves the `model_root` node unchanged; two tuples with equal positions and different names have different `node_id`s; the same package selected under two model aliases derives one `Pair` node. The type identity of a tuple node is the pair of its `node_id` and its owner's `identity`. | Test (TC-940) |
| FR-322-AC-143 | A variant type `Shape` with the nullary case `Empty` and the payload cases `Flag(Boolean)` and `Both(Pair)` is admitted as the same self-typed `model`/`variant_type` declaration node and owner join as an enumeration, and its family is `union`: its members are `Both`, `Empty`, `Flag` in ascending UTF-8 byte order of case name regardless of the order of `variants`, with payload arities 1, 0, 1 and payload types the `Pair` node, none and the `Boolean` node. A `case` over `Shape` has the arms `Both`, `Empty`, `Flag`; the same arms in the order `Flag`, `Empty`, `Both` refuse `ill_typed`/`operator-ineligible`. A variant type none of whose cases carries a `payloadType` keeps family `enum`. A field, parameter, result, tuple position or payload typed `Shape` derives the `Shape` node. The `Shape` node's `node_id` is the same whether `Shape` declares only `Empty` or also `Flag`; the two documents differ. | Test (TC-940) |
| FR-322-AC-144 | The package fixture carries a `value`/`union_value` over the body-less `Shape` node for `Empty`, `Flag` and `Both`, a `union_value` over `List`, an `enum_value` over `Color`, two `filament.op.tuple.project` over `Pair`, a `case` over `Shape` and the equalities over `Shape`, `List` and `Color`, and the full reader enforces the rules below on them. A `value`/`union_value` node whose `semantic_type` is the `Shape` node is admitted with the case `Empty` and the empty payload `aggregate`, with `Flag` and one `Boolean` payload term, and with `Both` and one `Pair` payload term; the case `Flag` with an `Integer` payload term, with no payload term or with two, and a case `Missing`, refuse `ill_typed`/`type-mismatch`. A `union_value` over the enumeration `Color` refuses `ill_typed`/`type-mismatch`, and an `enum_value` over `Shape` naming `Empty` or `Flag` refuses `invalid_semantic_graph` at the node. `filament.op.structural.eq` over two `Shape` operands is admitted and `filament.op.enum.eq` refuses `ill_typed`/`operator-ineligible`, as does `filament.op.structural.eq` over two `Color` operands; a `case` over a `Shape` operand has one arm per member in the member order above, and an arm missing refuses `ill_typed`/`operator-ineligible`. A `filament.op.tuple.project` over `Pair` at position `2`, at the beyond-safe `KeyOrdinal` string `9007199254740993` or with the tuple `Swap` as its `declaration` refuses `ill_typed`/`operator-ineligible`, and one whose position is a string that is no `KeyOrdinal` fails the V2 schema. | Test (TC-940) |
| FR-322-AC-145 | A selected document with a tuple that has no position, a gap in its position ordinals, a position without `typeRef`, or a field, identity field, operation, supertype or clause refuses `invalid_model_binding`/`malformed-declaration` at stage `package_read`; a position `typeRef` naming no package type refuses `missing_declaration`/`missing-name`; two positions with one ordinal refuse `invalid_model_binding`/`conflicting-binding`; a variant case whose `payloadType` is unresolved refuses `unsupported_construct`/`declaration-form`, while a position `typeRef` or `payloadType` of `ix://filament/native/Clock` is admitted as a clock member (FR-322-AC-399). Each is the first refusal in FR-154's report order, in the order "Intake refusal order" states, and precedes every graph refusal. | Test (TC-940) |
| FR-322-AC-146 | `model-tuple-union-vectors.json` publishes the declarations, the cases of FR-322-AC-141 to FR-322-AC-145, the recursion cases of FR-322-AC-147 and the wire cases of FR-322-AC-140 and FR-322-AC-144; and `fixtures/positive-model-tuple-union.json` is a schema-valid package with one `model_root` per selection and a tuple node and a payload-bearing variant node whose owners join the published document. The QSpec test runs all three from the files. | Test (TC-940) |
| FR-322-AC-147 | A selected document in which the tuple `Cell` (positions `Integer`, `List`) and the variant type `List` (cases `Nil`, `Cons(Cell)`) refer to one another is admitted by intake. The `Cell` and `List` nodes carry no `recursion_group`, each `node_id` is a function of its owner alone, and `List` has family `union` and `Cell` family `tuple`. The structural walk out of `List` has the one step `member:Cons`, `position:0` to `Cell`, and out of `Cell` the steps `position:0` to `Integer` and `position:1` to `List`; `filament.op.structural.eq` over two `List` operands, which re-enters `List` and reaches no text, has no leaf and is admitted with the empty `leaves`, and one that supplies a leaf refuses `invalid_package`/`operation-law-mismatch`. A `union_value` of `List` with the case `Cons` and a `Cell` payload term, and with `Nil` and none, is admitted. | Test (TC-940) |
| FR-322-AC-148 | The slot selector of a template step is symbolic. For `ts: Sequence<Timer>[0, 3]` with `Timer { x: Clock; n: Int }`, the place `ts.0.x` is the one `clock_place` whose path is `field(ts)`, `slot(sequence, <Integer type node>, 0, 3)`, `field(x)`; `Set`, `Bag` and `OrderedSet` differ only in the `collection` literal, the declared field (`c`, `b` and `o`: one model declares one field of each name once) and the resulting path, `Sequence<Sequence<Clock>>` carries one Integer-typed slot step for each level, and `Map<Text, Clock>` carries the Text type node (the published fixture place). A slot selector that is an integer literal, a reference to the Text type node under a `Sequence`, a reference to an expression node, or a reference to the Integer type node under a `Map<Text, _>` refuses `invalid_package`/`malformed-clock-place` at the path step `/semantic_graph/nodes/{i}/body/members/1/value/members/{j}`. | Test (TC-367; CK-26; SL-01..SL-06, SR-01..SR-04) |
| FR-322-AC-149 | One template node serves every instance. The places `ts.0.x`, `ts.1.x` and `ts.2.x` of AC-148 are instances of the one node of `SL-01`; no node carries an index and no node field depends on how many elements a state holds. Two `clock_place` nodes with one path can differ only in the derived `resolved_path`, and a row that differs from the selected declaration is forged (FR-322-AC-124), so the second node refuses `invalid_package`/`malformed-clock-place` at its first differing row, after the order check and before the repeated-path determination (this replaces the earlier `duplicate-clock-place` refusal of a second node, STD-559); `duplicate-clock-place` is kept for a repeated path whose every row joins, which a conforming package cannot contain. | Test (TC-367; CK-26; SL-01, SL-07, GD-02) |
| FR-322-AC-150 | A `clock_place` has no `guards` field (`SL-07` is exactly `model`, `path` and `resolved_path`), and an empty `guards` aggregate is admitted on a `timed_model` root (the published tick fixture) when the model has no guard. A `clock_guard` node that the root's `guards` does not list refuses `invalid_package`/`timed-node-reference` and is never read as absent (`GD-03`), and a second place node of one path refuses `invalid_package`/`malformed-clock-place` at its forged `resolved_path` row (`GD-02`); the vectors publish both as replayable package mutations, RFC 6902 patches (FR-322-AC-242), and `GD-03` refuses at the locus of FR-322-AC-243. | Test (TC-367; CK-26; GD-01..GD-03) |
| FR-322-AC-151 | The selected document of the published `acme/shapes` package is `domain-package-acme-shapes.json`, a full FCD semantic IR 2.0.0 document (`contractVersion`, `package.identity`, `constructs`, `types`) with `Holder` an object type, `Pair`, `Swap`, `Nest` and `Cell` tuple value types with ordered `positions` (the tuple construct uses FCD's `tuple` shape and each position carries its schema-required `origin`, per filament-core-data FR-147-AC-2 and FR-147-AC-3), and `Shape`, `Color` and `List` variant types with `variants`; `domain_package` in `model-tuple-union-vectors.json` is exactly the view of it that intake reads (types in document order, lists in declared order, multiplicity bounds as decimal strings, a tuple position's ordinal its index) and is not versioned. `selection_identity` is the identity of the fixture's `model_root` owner. Swapping the position types of `Pair` in the document, or reordering two declarations in its `types`, changes the document and leaves the `model_root` node unchanged. | Test (TC-940) |
| FR-322-AC-152 | A wire case of `model-tuple-union-vectors.json` whose `filament.op.tuple.project` application names a position that is not a position of the tuple, a `declaration` that is not the operand's tuple node, or a beyond-safe `KeyOrdinal` string refuses `ill_typed`/`operator-ineligible` at the locus of the application node, `/semantic_graph/nodes/<i>`, and not at `/semantic_graph/nodes/<i>/body/operation/member`, `/member/position` or `/member/declaration`; one whose position is no `KeyOrdinal` is `malformed_wire` at the same application node. | Test (TC-940) |
| FR-322-AC-153 | A wire case of `model-tuple-union-vectors.json` states a `cause` exactly when its refusal code carries one: a case refused `invalid_package`, `ill_typed`, `ambiguous_declaration`, `missing_declaration` or `invalid_model_binding` states its cause, and an admitted case and a case refused `malformed_wire` or `invalid_semantic_graph`, codes that carry no cause (FR-272), state none. | Test (TC-940) |
| FR-322-AC-154 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-200 | A `relation`/`refinement` node's closed `RefinementBody` requires `name`, an `Identifier`, in the V2 schema; the node's body, and so its path, includes it. Two refinement nodes that differ only in `name` are two nodes; a body without `name` fails the V2 schema; two nodes of one package with an equal `name` refuse `ambiguous_declaration`/`ambiguous-name` at the later node's `body/name`. | Test (TC-310) |
| FR-322-AC-155 | `present(other.v)` over `v: Option<Clock>`, and the body `present(e)` of `forall(e in self.q: ...)` over `q: Sequence<Option<Clock>>[0, 2]` are each one `presence_read` application of `filament.op.option.present`, typed Boolean, with the arguments the place template, the owner term (`other`, `self`) and, for `q`, one slot term (the binder parameter `e`); the two nodes are distinct, the place nodes are the same templates for every owner, and no place, parameter or model node carries a `presence` member or an `Option<Boolean>`. | Test (TC-367; CK-27; PR-01, PR-03) |
| FR-322-AC-156 | A `presence_read` with no slot term over `q` refuses `ill_typed`/`operator-ineligible` at `/body/arguments`; one whose owner term is an Integer parameter refuses `ill_typed`/`type-mismatch` at `/body/arguments/1`; one whose first argument is no `clock_place` node refuses `ill_typed`/`operator-ineligible` at `/body/arguments/0`. | Test (TC-367; CK-27; PR-04..PR-06) |
| FR-322-AC-157 | The `clock_place` of `v: Option<Clock>` has the single path step `field(v)` and one `resolved_path` row whose member type is `Option<ix://filament/native/Clock>`, and the `Option` wrapper adds no step. The row joins the declared field `v` of the `Order` declaration by identity, declared presence `optional` and type `Clock`, and terminates at `Clock` once the wrapper is removed; the `object_type` node of `Order` is the same node with and without `v`, and its declared members are exactly the declared fields. The place of `q: Sequence<Option<Clock>>` has a `field` and a `slot` step whose row type is that `Option` type and is checked for its schema and symbolic selector only. | Test (TC-367; CK-27; PR-01..PR-03, model_join) |
| FR-322-AC-160 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-161 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-162 | Withdrawn: the content-hash identity (package id, node key or digest) and package-wide stale comparison this criterion tested are removed; the targeted protocol-clause `owner_model` key-consistency check is separately specified by FR-322-AC-538. | Withdrawn |
| FR-322-AC-163 | Withdrawn: the `refinement-row-node-vectors.json` file it checked is removed. | Withdrawn |
| FR-322-AC-164 | Withdrawn: the `refinement-row-node-vectors.json` file it checked is removed. | Withdrawn |
| FR-322-AC-165 | Withdrawn: the `refinement-row-node-vectors.json` file it checked is removed. | Withdrawn |
| FR-322-AC-166 | Withdrawn: the `refinement-row-node-vectors.json` file it checked is removed. | Withdrawn |
| FR-322-AC-167 | Withdrawn: the `refinement-row-node-vectors.json` file it checked is removed. | Withdrawn |
| FR-322-AC-168 | Withdrawn: the `catalog_delta` vector file it checked is removed. | Withdrawn |
| FR-322-AC-169 | Withdrawn: the nominal rekey vectors and join-stage ordering vectors it checked are removed. | Withdrawn |
| FR-322-AC-170 | Withdrawn: the nominal rekey vectors it checked are removed. | Withdrawn |
| FR-322-AC-171 | A `node_id.ordinal` of 0 and of 9007199254740991 is admitted and compares numerically (9007199254740991 after 9); an `ordinal` of 9007199254740992, of -1, of `1.5`, of `1e2` or the string `"1"` is refused `malformed_wire` at `/semantic_graph/nodes/{i}/node_id/ordinal`. | Test (TC-233) |
| FR-322-AC-180 | `contract-package-selection-vectors.json` publishes the typed source-selection rows `T`, `D`, `U` and `A` of TC-935 (`selections`, each an exact FR-322 `Selection` with its `role` and closed `{authority, identity}` `definition`; `A` is the `assurance_profile` selection for `filament.assurance.certified/v1`) and the four compatibility cases `matching`, `missing`, `differing identity` and `unrelated selection` (`compatibility_cases`, each stating its `required_source_selections` and `lock_profile_selections` as ordered label lists). It is the authoritative machine-readable form: a consumer reads it (for example through `FILAMENT_SPECIFICATION_DIR`) and neither copies nor redefines the rows. The fenced JSON block and the case table of TC-935 equal it exactly, and the QSpec test fails when either differs in any row, role, authority, identity, case name or label order. | Test (TC-935) |
| FR-322-AC-181 | A variant case whose `payloadType` is the native `Rational`, the native `Decimal`, the native `Text` (bare), or a package value type bound as `Text` without `min`, `max` and `profile`, refuses `unsupported_construct`/`declaration-form` at `Variant.payloadType` in step 1, at stage `package_read`, with FR-154's code and no graph refusal; a package value type bound to `Decimal[0, 9]`, a Rational value type with no `constraints` (FR-154 "Rational value types") or a value type bound to `Text` without bounds refuses the same (`TK-14`, `TK-21`, `TK-22`), and so does an FR-154 alias declaration whose `target` is one of the four types, directly or through a chain of aliases that each resolve (`TK-27` to `TK-29`, `TK-33`). The cases whose `payloadType` is an alias of `Float64`, also through a chain of aliases (`TK-34`, `TK-35`), `Float32`, `Float64`, `Bytes`, `JsonObject`, `String`, `UUID`, `Timestamp`, `Duration`, a `Text[0, 8; nfc]` value type, or a declared tuple or variant type are admitted, so unbounded `Bytes` and `JsonObject` are not refused (`TK-20`, `TK-26`). These Decimal refusals are of a walk with no decimal policy: a payload typed by a value type whose `scalar` is `decimal` with policy `(5, 2)`, `min` `"0"` and `max` `"1"`, or by an alias of `ix://filament/native/Decimal` carrying that policy, is admitted with the decimal subject row's `Decimal[0, 100; 2, 2; exact]` (FR-322-AC-478). | Test (TC-940) |
| FR-322-AC-182 | A tuple position whose `typeRef` is the native `Rational`, the native `Decimal`, a bare native `Text`, or a package value type bound as `Text` without bounds refuses `invalid_model_binding`/`malformed-declaration` at the position in step 1, at stage `package_read`, ahead of the `missing-name` check of a later position; a position typed `Float32`, `Float64`, `String`, `UUID`, `Timestamp`, `Duration`, `Bytes` or a `Text[0, 8; nfc]` value type is admitted, a package value type bound to `Decimal[0, 9]`, or a Rational value type with no `constraints`, is refused (`TK-18`, `TK-23`, `TK-24`), and so is an FR-154 alias whose `target` is `Rational`, `Decimal` or a bare `Text` (`TK-30` to `TK-32`); a bounded Rational value type as a position and as a payload is admitted (`TK-36`); an alias of `Float64` is admitted (`TK-34`, `TK-35`). The other refused positions are `TK-15` to `TK-17` and `TK-19`, and `TK-25` is admitted. These Decimal refusals are of a walk with no decimal policy. A position typed by a policy-bearing decimal subject (a value type whose `scalar` is `decimal`, or an alias carrying the policy) is admitted with the decimal subject row's type (FR-322-AC-478). A position or payload carries no policy of its own, because filament-core-data closes their member lists, so one typed `ix://filament/native/Decimal` is always refused. | Test (TC-940) |
| FR-322-AC-183 | A field, an operation parameter or an operation result typed `Rational`, `Decimal` reached with no decimal policy on its walk, or bare `Text` is admitted by FR-154 intake and gives the member no type: the application that resolves it refuses `ill_typed`/`operator-ineligible`, never a mapping to a `scalar_type` node, whether the declared type is the native or a package value type bound as `Decimal[...]`, or a Rational value type with no `constraints`. The four types of FR-322-AC-181 have no node mapping and no identity rule, and no operation lookup is reached for them. A member whose walk passes a decimal policy is the decimal subject of FR-322-AC-478 and has a type; a `target`-bound Decimal value type, which can carry no policy, keeps no type. | Test (TC-280) |
| FR-322-AC-240 | The slot vectors name a complete selected package. `domain-package-acme-timed-slots.json` is a full FCD semantic IR 2.0.0 document of `acme/orders` (built as FR-322-AC-151: the whole document, with no view substituted) declaring the object type `Order` with the fields `sku`, `v`, `ts`, `c`, `b`, `o`, `g`, `s`, `q` and `clock`, the record value type `Timer` (clock field `x`, data field `n`), the `sequence` type `ClockRow` and the `map` type `ClockMap`. `Order` also declares, copied unchanged from `domain-package-acme-orders.json`, the relationship `ix://acme/orders/relationship/Order-order-Order` and the operation `ix://acme/orders/Order/size`, so every model-owned node of the package (the relationship node, the `size` clause function and the `Order` object type) is declared by the selected document (the strict FR-322 owner join; no node is added or removed). `fixtures/positive-timed-slot-nodes.json` is the dense timed fixture with `SL-01` to `SL-05`, `SL-06` (the published place) and `SL-07`, the places `v` and `q`, the parameters `other`, `i` and `e` and `PR-01` and `PR-03` added before the model root and every place listed by the timed root. The vectors' `selection_identity` and the owner identity of its `model_root` are the document's identity; each `package_node` index of a vector names the published node; the rows of every place are derived from the document alone. The Bag and OrderedSet places `SL-03` and `SL-04` declare the fields `b` and `o`. | Test (TC-367; CK-28; SL-01..SL-07, PR-01, PR-03) |
| FR-322-AC-241 | The nested collection `g: Sequence<Sequence<Clock>>` of `SL-05` is declared by FCD members alone: the `Order` field `g` has `typeRef` `ix://acme/orders/ClockRow`, presence `required` and multiplicity `{lower: 0, ordered: true, unique: false}` (no `upper`), and `ix://acme/orders/ClockRow` is a type definition of kind `sequence` whose `items` is `ix://filament/native/Clock`. The `sequence` definition gives the inner `Sequence<ix://filament/native/Clock>` and the multiplicity the outer level, so the member type renders `Sequence<Sequence<ix://filament/native/Clock>>` and the rows 0, 1 and 2 of the place are `g` (kind `sequence`, bounds `0` and `unbounded`), `Sequence<Sequence<ix://filament/native/Clock>>[slot]` (declaring type `Sequence<ix://filament/native/Clock>`, member type `Sequence<ix://filament/native/Clock>`, kind `sequence`, `0`, `unbounded`) and `Sequence<ix://filament/native/Clock>[slot]` (declaring type and member type `ix://filament/native/Clock`, kind `none`). The map place `clock` is declared the same way by the `map` definition `ClockMap` (`keys` `ix://filament/native/Text`, `values` `Clock`, `bound` `{lower: 0}`) under multiplicity `{1, 1}`, so its row is kind `map`, bounds `0` and `unbounded`, read from `bound`; a `ClockMap` whose `bound` has `upper` `2`, or whose `keys` is `Integer`, fails the join. A `typeRef` that is a rendered string, a type definition without `items` or `values`, a `map` definition without `keys` or `bound`, and a bound on a `sequence` definition are not FCD members and no encoding is read from them (FR-154 refuses a `keys` or `bound` on a definition that is not a `map`). | Test (TC-367; CK-28; SL-05, SL-06) |
| FR-322-AC-242 | `GD-02` and `GD-03` publish `patch`, an RFC 6902 array of `add`, `remove` and `replace` operations on `fixtures/positive-timed-slot-nodes.json`. The patched package is valid under the V2 schema; the reader refuses it with the vector's `expected_code`, `expected_cause` and `locus` and no other. The unmutated package is the control and is admitted. | Test (TC-367; CK-29; GD-02, GD-03) |
| FR-322-AC-243 | A `clock_guard` node that no timed root's `guards` lists refuses `invalid_package`/`timed-node-reference` at `/semantic_graph/nodes/{i}/body`, `i` the graph index of the unlisted node (the first in ascending node-id order when several are unlisted), not at the root's `guards` aggregate; `GD-03` refuses at `/semantic_graph/nodes/47/body` with `locus_suffix` `body`. The second place of `GD-02` (a twin of `SL-07`'s path whose last `resolved_path` row names a member the selected declaration lacks) refuses `invalid_package`/`malformed-clock-place` at `/semantic_graph/nodes/72/body/members/2/value/members/1`, its forged row. The aggregate order check (FR-322-AC-260) runs first, the row join of each place node (FR-322-AC-124) second and the repeated-path determination (`duplicate-clock-place`) third. The `GD-02` patch appends the twin last in the root's `clock_places` and is in order; this criterion asserts no aggregate order. | Test (TC-367; CK-29; GD-02, GD-03) |
| FR-322-AC-260 | The slot vectors' `aggregate_order` section publishes the order rule and the cases `AO-01`..`AO-10` over `fixtures/positive-timed-slot-nodes.json`: `AO-01`, the selected package, lists `clock_places`, `resets`, `guards`, `invariants`, `urgencies` and `constraints` in ascending order key (the nine places in the order of their source regions, which is not their node-id order); `AO-02` swaps two adjacent places, `AO-03` lists the places in ascending node-id order (an order by node id is not canonical) and `AO-04` swaps the two urgencies; `AO-05` and `AO-06` give two places one start and order them by their end (in order, and out of order), `AO-07` gives the second place a further `source_map` entry that starts earlier, so its minimum key falls below its predecessor's, and `AO-08`..`AO-10` give two places one region and order them by the place path key (FR-322-AC-265): `AO-08` lists them in path order (admitted), `AO-09` out of it, `AO-10` gives a twin of a path the same region as the place it repeats (equal keys, refused as out of order, because the order check runs before the row join of the twin, which would otherwise refuse it `malformed-clock-place`). The order key is the minimum triple (`source.identity`, `start`, `end`) over every region of every `source_map` entry of the node and, for a `clock_place`, its place path key after it (FR-322-AC-265). Each of `AO-02`..`AO-04`, `AO-06` and `AO-07` is an RFC 6902 `patch`, is schema-valid, and refuses `invalid_semantic_graph`, with no cause, at the first member whose order key is not above its predecessor's (`locus`), and no other refusal; `AO-05` is admitted. A repeated path is a distinct place node in order (`TM-12`, `GD-02`), never one node listed twice (`TM-30`), which would repeat its order key and refuse `invalid_semantic_graph`, with no cause, at the repeated member. `GD-02`, which appends its second place last, is in order. | Test (TC-367; CK-30; AO-01..AO-10) |
| FR-322-AC-261 | The five clause forms are closed layouts with every field authored on the wire (`proposals/checked-package-v2/timed-clause-node-vectors.json`, `forms`): a `clock_constraint` of kind `place` is exactly `kind`, `place`, `owner`, `slots`, `comparison`, `bound` and of kind `parameter` exactly `kind`, `operation`, `parameter`, `comparison`, `bound`; a `clock_reset` of kind `place` is exactly `kind`, `operation`, `place`, `owner`, `slots`, `binders`, `condition`, `value` and of kind `parameter` exactly `kind`, `operation`, `parameter`, `value`; a `clock_guard` is exactly `operation`, `parts`, each legacy top-level part without `families` is `predicate`, optional `binders`, then at least one constraint reference (atomic `quantifier` remains governed by AC-479; scoped parts and their children by AC-568..570); a `time_invariant` is exactly `predicate`, optional `binders`, `bounds` with at least one bound; a `clock_place` is exactly `model`, `path`, `resolved_path` (a `guards` binding is refused, `CL-27`); `comparison` is one of `lt`, `le`, `eq`, `ge`, `gt`. An empty `parts` (`CL-17`), an empty `bounds` (`CL-18`), a comparison outside the five words (`CL-19`) a legacy top-level part with neither constraint nor family (`CL-20`) and a place with a `guards` binding (`CL-27`) are refused by the V2 schema at the node's `body`, before any semantic check. | Test (TC-367; CK-32; CL-01, CL-17..CL-20, CL-27) |
| FR-322-AC-262 | The references of a clause are joined in ascending node-id order and refuse `invalid_package`/`timed-node-reference` at the member: an `operation` that is a frame and not an `operation_anchor` (`CL-02`) or an anchor with an execution point (`CL-03`), an invariant bound compared with anything but `lt` or `le` (`CL-07`), a `parameter` the operation does not declare (`CL-14`) or declares with a type other than `Clock` (`CL-15`), refused at the literal, `/body/members/2/value`; an operation anchor of another model whose own context, frame and `semantic_type` agree, so that every state-step join holds (`CL-25`; the same rebinding that leaves the frame on the first model is refused earlier by the state step, `CL-54`); a guard part that names a `parameter` constraint of another operation (`CL-21`); a predicate that is not Boolean, in a guard part (`CL-22`) or an invariant (`CL-23`); an invariant bound compared with `eq` (`CL-24`); the `Clock` parameter form is the inline `kind: parameter` of a reset and a constraint, with no new node form and no new member of the root. A conditional reset of a `Clock` parameter does not exist: a `parameter` reset has no `condition` binding and `CL-28` adds one and is refused by the V2 schema. `CL-03` is schema-valid: the V2 schema admits the optional `execution_point` binding on an `operation_anchor`, while the timed-model reader still requires a no-point anchor for these timed clauses. | Test (TC-367; CK-33; CL-02, CL-03, CL-07, CL-14, CL-15, CL-21..CL-25, CL-28) |
| FR-322-AC-263 | Clause membership is derived on the clause side. The root lists every guard, reset, invariant and constraint and is the only list of `clock_guard` nodes; a constraint is a member through the guard part or invariant that names it; a `clock_place` has no `guards` field (it could only list the `clock_guard` nodes that reach it, a cycle in the graph, or repeat their predicates unchecked; `CL-27`). Every timed node the root does not list refuses `invalid_package`/`timed-node-reference` at that node's own `body`, first in node-id order (`CL-05`, a constraint; `CL-26`, a reset). A model has at most one `clock_guard` for each operation anchor (`CL-04` refuses the second at that guard node's own `operation` binding), and a constraint the root lists that no part and no invariant names refuses at the root's `constraints` member (`CL-06`). Quantified clauses carry ordered place binder `parameter` references in the part or invariant binder aggregate and are never approximated as unquantified clauses. | Test (TC-367; CK-34; CL-04..CL-06, CL-26) |
| FR-322-AC-264 | The terms of a place clause are typed as the terms of `present(p)`: an `owner` that is not of the place's owner type refuses `ill_typed`/`type-mismatch` at `/body/members/{k}/value` (`CL-08`), a slot term of another type than the selector's domain `ill_typed`/`type-mismatch` at that slot (`CL-10`), a `slots` count other than the number of `slot` steps `ill_typed`/`operator-ineligible` (`CL-09`); a reset of a place whose first field the operation's frame does not modify (`CL-11`), a `binders` member that is not a slot term or is out of slot order (`CL-12`) and a non-Boolean `condition` (`CL-13`) refuse `invalid_package`/`timed-node-reference`. | Test (TC-367; CK-35; CL-08..CL-13) |
| FR-322-AC-265 | The strict aggregate order of FR-322-AC-260 holds in the lists the clause forms nest, the constraints of a guard part and the bounds of an invariant, under the same order key (`CL-16` swaps two constraints of one part and refuses `invalid_semantic_graph` with no cause at the second). Members that share a minimum region triple are ordered by a structural key and never by a source region of a shared term: a `clock_place` by its place path key (field by name bytes, union by case bytes, tuple by index, slot by collection bytes then minimum then maximum with `unbounded` last; neither the selector nor `resolved_path` is read), a `clock_constraint` by (the place path key, owner term, slot terms, comparison `lt`, `le`, `eq`, `ge`, `gt`, bound), a `clock_reset` by (the place path key, operation name, condition, binders in order, owner, slots, value), a `parameter` constraint or reset by operation name, parameter name, then the same, a `time_invariant` by (every bound's key in order, predicate), a `clock_guard` by its operation name and an `urgency` by kind and operation name; a term is keyed by its structure (its form and the shape of its body, a reference replaced by the key of its target). `AO-08` lists two places of one region in path order and is admitted, `AO-09` lists them out of path order and `AO-10` repeats a path with its region, and both refuse `invalid_semantic_graph` at the member; `CL-29` lists three constraints of one region in key order (admitted) and `CL-30` in region order only (refused), `CL-31` and `CL-32` do the same for two invariants. `CL-33` and `CL-34` give two constraints of one place and region the comparisons `le` and `eq`, `CL-35` and `CL-36` one comparison and the bounds `9/1` and `10/1` (numeric, not text, order), `CL-37` and `CL-38` differ only in the owner term (`other`, `self`), `CL-39` and `CL-40` only in the slot term (`e`, `i`), `CL-41` and `CL-42` two resets only in the operation (`arm`, `touch`), `CL-43` and `CL-44` only in the condition, `CL-48` and `CL-49` only in the value, `CL-50` and `CL-51` only in the binders, `CL-45` and `CL-46` three invariants of one first bound only in the second bound, `CL-52` and `CL-53` two invariants only in the predicate; the first id of each pair is admitted in key order and the second, the reverse, refuses at the second member. `CL-47` is `CL-37` with an earlier region added to the shared term `other`, so that the order of the two terms' minimum regions flips: the package stays admitted, because a node's position does not change when another node uses a term it shares. The model document of a `model_root` node is not a source artifact, so no location in it orders a place. | Test (TC-367; CK-30, CK-36; AO-08..AO-10, CL-16, CL-29..CL-53) |
| FR-322-AC-266 | The clause fixture `fixtures/positive-timed-clause-nodes.json` selects `domain-package-acme-timed-clauses.json` (which declares the entity `Gadget` with the one operation `ping()` only so that `CL-25` can name an anchor of another model) and carries the clause forms in both kinds; its dependencies are the sorted references of its body. The dense timed fixtures `positive-timed-model-nodes.json` and `positive-timed-slot-nodes.json` carry the same forms. The vectors `CL-01`..`CL-62` are replayed as RFC 6902 patches on the clause fixture. | Test (TC-367; CK-32..CK-36; CL-01..CL-62) |
| FR-322-AC-267 | The checked package excludes three source forms by rule, each refused by the producer `unsupported_construct`/`expression-form` at the form and naming the construct (`proposals/checked-package-v2/timed-clause-node-vectors.json`, `excluded_forms`): an unscoped guard disjunct that reads no clock and carries no scoped family (`GJ-01`; every disjunct that reads a clock is built, `GJ-02`, `GJ-03`), a clock write that is not a reset to a constant, namely a whole-collection write (`CW-01`, `CW-02`), the drop `self.v = absent` (`CW-03`) and the ordered element write `self.ts[i] = Timer { ... }` (`CW-06`), and a selection reset whose condition reads element data (`SD-01`). A constant write to a guarded place is a built reset (`CW-04`), a presence requirement is a postcondition predicate with no clause node (`CW-05`) and a condition over the binder's presence is built (`SD-02`). The reader rows are `CL-20` (a top-level part with neither constraint nor family, refused by the V2 schema), `CL-55` (a place reset with no `value`, refused by the V2 schema at the node's `body`) and `CL-56` (a reset of a collection place with no slot term, `ill_typed`/`operator-ineligible` at `/semantic_graph/nodes/84/body/members/4/value`); these exclusions retain their reader rules outside the scoped-family extension of AC-568..570. | Test (TC-367; CK-32, CK-38; CL-20, CL-55, CL-56, GJ-01..GJ-03, CW-01..CW-06, SD-01, SD-02) |
| FR-322-AC-268 | The two dimension operands of a dimension equivalence may belong to different packages, a foreign one carried as a package operand `PackageNodeRef{package, node}` (FR-322-AC-299): a consistent graph of equivalences over the `Time` dimensions of three packages is admitted, with the root ratio of each pair fixed by the base roots and the product around the cycle exactly one. A pair in descending order, a pair of one node twice, a pair repeated by a second equivalence node, a pair naming a node that is not a dimension, a cycle whose root-scale product is not one and a schema-valid unreduced `root_scale`, an equivalence of derived dimensions whose normalized maps are unequal (`XP-08`) and one whose scale is inconsistent with the base roots (`XP-09`) each refuse `invalid_semantic_graph` at the later equivalence node in node-id order, except that a pair naming a node that is not a dimension refuses at that operand, `.../dimension_node_ids/{k}` (`XP-05`, operand 1) (`proposals/checked-package-v2/dimension-equivalence-vectors.json`, `XP-01` to `XP-10`, each operand written in the vectors as its exact wire form; the reader that decides them is filament-contract-ir's, FR-063, and the vectors are authoritative for it). | Test (TC-280) |
| FR-322-AC-269 | A source `enum`, `dimension` and `unit` node carries the closed body of FR-322 "Nominal nodes" (`enum` `{term, ordered, members}`, `dimension` `{term, base, terms}`, `unit` `{term, dimension_node_id, target_unit_node_id, scale, offset}`), and the V2 schema refuses, as `malformed_wire`, an empty `aggregate` body on one of them (`NB-01`), an enum with no members (`NB-02`), a unit without `scale` (`NB-03`), an extra member on a unit body (`NB-04`), a non-integer dimension exponent (`NB-05`), a dimension without `base` (`NB-07`) and terms on a base dimension (`NB-08`); an enum with `ordered` true (`NB-06`) is admitted and is `ordered_enum`. | Test (TC-233) |
| FR-322-AC-270 | The `relationship_end` member carries `destination_type`, a producer-supplied structural `NodeId` that the reader returns verbatim without resolving or deriving it (FR-322 "Destination type of a relationship end"). `fixtures/positive-operation-identities.json` names a destination type node absent from the graph, is admitted by the full reader, and lists no `destination_type` among the node's `dependencies`; `DT-05` of `adverse.json` `destination_type_mutations`, a destination naming a node present in the graph, is admitted and kept verbatim. | Test (TC-233) |
| FR-322-AC-271 | A `relationship_end` member with no `destination_type` (`DT-01`), a `destination_type` that is a string (`DT-02`), one with a member beyond `package`, `path` and `ordinal` (`DT-03`) or one whose `ordinal` is a string (`DT-04`) fails the V2 schema, which a reader reports `malformed_wire`. | Test (TC-233) |
| FR-322-AC-272 | A node `ordinal` is producer-assigned. Nodes sharing one `package` and `path` at ordinals that are not `0` (`NO-05`: one sibling at `7`), not contiguous and in neither ordinal nor graph order (`NO-06`: siblings at `3` then `2` placed before the node at `0`) are admitted by the full reader; the reader neither requires `0`, contiguity or sibling order nor derives an ordinal. | Test (TC-233) |
| FR-322-AC-273 | Two nodes of an equal `{package, path, ordinal}` refuse `invalid_semantic_graph` at the second node's `node_id`, `/semantic_graph/nodes/{i}/node_id`: a sibling at the original's ordinal `0` (`NO-07`) and two siblings both at ordinal `4` (`NO-08`, refused at the second). A recursion-group member's `ordinal` is held to the same uniqueness rule. The reader that decides these refusals is filament-contract-ir's, and the vectors (`proposals/checked-package-v2/node-ordinal-vectors.json`, `NO-07`, `NO-08`) are authoritative for it; the test here checks them with a standalone duplicate-id helper, not with the shared model oracle's own refusal. | Test (TC-233) |
| FR-322-AC-274 | A recursion-group member never carries a path derived from operands. A member with a `declaration` keeps its declaration path, so a group may hold several declared members with distinct paths (the Flow, joinPred and Holder cycle of TC-946 K14); an anonymous derived member carries the path of the group's declared member where there is exactly one, and a producer-chosen path, admitted, where there is none or several. Nodes sharing `package` and `path` are told apart by their producer-assigned `ordinal`, unique among nodes sharing them. Group membership is the shared `recursion_group` label alone: no node carries a group-position member. The `positive-recursive-records`, `positive-two-owners-a`, `positive-two-owners-b` and `positive-integer-literal-references` fixtures, each group of which has one declared member, hold this for every group member, and the K14 node set holds it for three declared members. | Test (TC-233) |
| FR-322-AC-275 | The join stages run in the order "One total order of the join stages" states, each over every node before the next starts: a package whose `model`/`tuple_value_type` node `Pair` has a `ModelOwner` naming a node its selected document does not declare, and whose `Pair`-typed parameter carries a `semantic_type` naming a node the graph lacks, refuses `missing_declaration`/`missing-selection` at `/semantic_graph/nodes/0/owner` (stage 2, the owner join), never the dangling edge of stage 4 (`TW-28`). Stage 4 refuses an edge entry that names no node, for a node of tag `scalar_type`, `composite_type`, `bounded_domain`, `value`, `expression`, `function` or `model`, as `invalid_semantic_graph` with no cause at that `dependencies` entry or `semantic_type` member, so an `expression` whose `reaches` `population` names no node is refused there (`reaches-population-names-absent-node`, `/semantic_graph/nodes/6/dependencies/2`); the `dependencies` entries of a `scalar_type` node of form `dimension`, `unit` or `dimension_equivalence` are exempt (its `semantic_type` is not), the reader refusing an absent operand of such a node at the operand of its body. | Test (TC-940) |
| FR-322-AC-276 | The derived deadlock-freedom, time-lock-freedom and race-freedom items add no node to `semantic_graph` and have no `node_tag`, `semantic_form` or derived path. Each is keyed by its `subject`, its anchor `node_id` and its `item_kind`. In the `derived-items-request` vector, the model subject's deadlock-freedom and time-lock-freedom items both have claim node `{package: "acme/orders", path: ["model", "model_root"], ordinal: 0}` (`model`/`model_root`, occurrence `generated` 0). The protocol subject's deadlock-freedom and race-freedom items both have claim node `{package: "example", path: ["Example", "Handshake", {"node": 44}], ordinal: 0}` (`protocol`/`protocol_clause`, occurrence `declaration` 0). Each node resolves in the package the request carries. The two items that share a node have one `subject` and differ only in `item_kind`. No node of the package other than the anchor has a `semantic_form` that names the item's kind. A copy of the package that adds a `model`/`deadlock_freedom` node over the `model_root` anchor fails the checked-package schema. If the model subject's deadlock-freedom claim is retargeted to the protocol clause node, to item 0's `temporal`/`formula` node or to a `node_id` absent from the graph, the reader refuses the item before consumption. | Test (TC-431 BP-51) |
| FR-322-AC-277 | A derived item whose claim names its correct anchor node with an occurrence other than the one FR-368 picks is refused before consumption: the model subject's deadlock-freedom item of `derived-items-request` with `claim.occurrence` `{role: "declaration", ordinal: 0}` in place of `{role: "generated", ordinal: 0}` is admitted by the schema and refused by the reader. | Test (TC-431 BP-51) |
| FR-322-AC-278 | No published V2 package, fixture or vector holds a `node_id` object inside a `node_id.path`: every operand of a node-held id is an operand slot `{"operand": k}` and every operand of a document-held id an index segment `{"node": i}`. An FR-830 original node key is not a `node_id`, and this criterion does not cover it: the value of a model-tuple row's `node_key`, of a model-union row's `type_handle` or `settled_key` or of a case's `member.declaration`, and a key inside a case payload's `original_type`, in a positive row or a refusal patch value, may nest a key inside a key's `path` (FR-830, at most 32 keys deep). A row's `structural_node` and a payload's `node` are `node_id`s and stay covered. Over `fixtures/positive-dependency-call.json`, the V2 schema refuses as `malformed_wire`, at the patched segment, a path segment that is a nested `node_id` object (`NI-01`), `{"operand": -1}` (`NI-02`), `{"operand": "0"}` (`NI-03`), `{"operand": 1.5}` (`NI-04`), `{"operand": 0, "ordinal": 0}` (`NI-05`) and `{}` (`NI-06`), and a `dependency_reference` `node` whose path holds an operand slot (`NI-07`). | Test (TC-233; NI-01..NI-07) |
| FR-322-AC-279 | A schema-valid operand segment that names no node refuses `malformed_wire`, with no cause, at its member, before every `semantic_graph` check: an operand slot not below the length of its holding node's operand row, in a node's own `node_id` (`NI-08`, slot `1` of a one-entry row, at `/semantic_graph/nodes/2/node_id/path/3/operand`) and in a literal's `type` (`NI-09`, slot 9007199254740991, at `/semantic_graph/nodes/3/body/arguments/1/type/path/3/operand`); an index segment not below the length of `semantic_graph.nodes` in a `source_map` entry's `node_id` (`NI-10`, at `/source_map/2/node_id/path/3/node`); and an operand row entry not below that length (`NI-18`, entry `4` of four nodes, at `/semantic_graph/operand_rows/2/0`). | Test (TC-233; NI-08..NI-10, NI-18) |
| FR-322-AC-280 | A cycle through own-path operand slots refuses `malformed_wire`, with no cause, at the first slot by holding node's graph index and then path position whose named node reaches the holding node: a node whose row names itself (`NI-11`, at `/semantic_graph/nodes/2/node_id/path/3/operand`) and two nodes that name each other (`NI-12`, at node `0`'s slot `/semantic_graph/nodes/0/node_id/path/2/operand`). An operand slot that names a later node without a cycle is admitted (the reversed fixtures of FR-322-AC-95). | Test (TC-233; NI-11, NI-12) |
| FR-322-AC-281 | A graph holding the Integer node and a left-nested chain of 100,000 derived `expression`/`application` nodes, each naming the previous one through one operand slot (`NI-13`), writes its node ids in at most 200 bytes per node, at the same maximum JSON nesting depth as a chain of 100, and its text is parsed by a JSON reader with a nesting limit of 128. The operand checks admit it, every chain node has the same bytes, and its rebuilt structural keys are 100,001 distinct keys, the key of each chain node holding its predecessor's key as its last path element. | Test (TC-233; NI-13) |
| FR-322-AC-282 | A segment resolves against the graph of the document the id belongs to, never the graph of the id's `package`: in `fixtures/positive-dependency-call.json` with its nodes reversed (FR-322-AC-95), the importer's id of the imported `Int[0, 9]`, `package` `test/predicates`, written as a document-held id with `{"node": 3}` naming the importer's Integer node into a document about the importer (`NI-14`), rebuilds against the importer's graph to the structural key of `fixtures/positive-dependency-library.json`'s `Int[0, 9]`; resolved against that library's own graph, where index `3` is `Int[0, 9]` itself, it would name itself and refuse as a cycle. | Test (TC-233; NI-14) |
| FR-322-AC-283 | A cyclic predicate join that includes its `protocol_reference` carrier is admitted when every member, the carrier included, carries one `recursion_group` (TC-946 `K16`): the Flow, joinPred and Holder cycle of `K14` closed through a carrier `R` whose body target is `Flow`'s `node_id`, whose only dependency is `Flow`, and whose single `expression` occurrence keeps its `source_map` entry; `R` is an anonymous derived member whose `path` is a producer-chosen path (the group holds three declared members; `K16` uses `["R"]`) and whose `ordinal` is producer-assigned, so changing `R`'s ordinal to another unused value, or its path to another producer-chosen path, is admitted and no other node id changes. The V2 schema admits `recursion_group` on `R`. | Test (TC-946; K16) |
| FR-322-AC-284 | An acyclic carrier keeps its derived id `{package, path: ["protocol", "protocol_reference", target node_id], ordinal: 0}` and the single-target behaviour of FR-322-AC-66 (TC-946 `K17`). A lone `recursion_group` label on it is admitted, with the same package otherwise unchanged and no refusal, because the label constrains cycles only; the closed V2 schema no longer refuses it `malformed_wire`. | Test (TC-946; K17) |
| FR-322-AC-285 | Malformed membership of a cyclic component refuses `invalid_semantic_graph`, with no cause, in the graph-shape step, before the owner join and before the carrier join (TC-946 `K18` to `K21`, over the `K16` node set, whose members in node-id order are `Flow`, `Holder`, the carrier `R` and `joinPred`): `R` with no label while the others carry one (`K18`) is refused at `/semantic_graph/nodes/{n}` of `R`; `R` with a label other than the others' (`K19`) at `R`'s `/recursion_group`; `Holder` with no label while `R` and the rest carry one (`K20`) at `Holder`'s node, the first deviating member; and every member unlabelled (`K21`) at `Flow`, the component's first member. A component with no cycle through the carrier, and an acyclic carrier alone, are not refused (FR-322-AC-284). No group is refused for its size, and two disjoint cyclic components that reuse one label are both admitted (`K22`, with each component labelled consistently). | Test (TC-946; K18 to K22) |
| FR-322-AC-286 | Two `protocol_reference` carriers with one body target refuse `invalid_semantic_graph`, with no cause, at the later carrier's `/semantic_graph/nodes/{n}/node_id`, in node-id order, in the graph-shape step before the cycle check: `K23`, the `K16` node set plus a second carrier of `Flow` at path `["R"]`, ordinal `1`, is refused at that second carrier even though its `node_id` differs from the first's. A grouped carrier and an acyclic carrier to different targets are not refused. | Test (TC-946; K23) |
| FR-322-AC-244 | TC-971 resolves OV-01 and OV-02's option element type and checked-payload selectors against the published integer-literal fixture. The closed body has exactly one `value` binding to a payload reference; changing the selected type or payload changes the node. OV-SR1..OV-SR4 (empty members, wrong binding name, inline literal instead of a reference, and multiple bindings) fail the closed body schema. The strict reader admits each positive package and refuses OV-R1's non-composite semantic type and OV-R2's non-option composite semantic type as `invalid_semantic_graph` at `semantic_type`; OV-R3's boolean payload and OV-R4's option-type node used as a payload as `ill_typed`/`type-mismatch` at `body/members/0/value`; and OV-R5's dependency list with an extra target as `invalid_semantic_graph` at `dependencies`. | Test (TC-971) |
| FR-322-AC-287 | A source that declares the dimension equivalences `E0` = `B ~ C` then `E1` = `A ~ B` (so source order is the reverse of the order of their node ids) is emitted with two `scalar_type`/`dimension_equivalence` nodes, each with exactly one occurrence, role `anchor`: `E0`'s at ordinal `0` and `E1`'s at ordinal `1`, each with its own declaration's region. A third equivalence declared between them in the source moves the later one's ordinal to `2`. | Test (TC-233) |
| FR-322-AC-288 | `checked_term_data` has the required arrays listed in its field definition when present, including the clause population arrays. Every required family has its complete coverage even in a package with no finite bounds. `use_locations` and `selected_function_names` follow their own presence rules. Each equality record identifies the exact equality application `NodeRef` and occurrence; its `term_path` is empty because every composite application is a separate graph node. When an equality occurs beneath an `and`, `or`, aggregate or binding form, that parent body references the equality application node by its `NodeRef`, and the equality row is keyed to that child node. Positive equality vectors include the four TC-1070 Fixture E expressions at rows 8, 12, 15 and 17 as four separate equality rows. Records preserve operator, ordered operand positions, source types, nullable conversion targets and selected schedule. The enum record carries the compared enum's exact declaration and member identities, case, ordinal and ordered flag. Quantity records carry normalized dimension terms and either a declared unit's exact root and conversion-edge path or a compound unit's canonical root terms and exponents. A dispatch record preserves the selected operation witness `{declaring, operation}`, receiver context and candidates in producer order. Every candidate carries that same exact selected-operation witness, its FR-150 structural `EffectiveId` selection key, operation-body handle and nullable effective-precondition body handle. A protocol location preserves its application/occurrence, per-term ordinal, named type-declaration or protocol-attempt origin and child-index path. A probabilistic-claim row preserves the local claim declaration `NodeRef` and its exact `claim` occurrence. These records do not alter semantic graph nodes or ids, and readers do not infer identity from path, name or source span. A top-level pair of one float type carries the `float` schedule with no conversion target, unit row or enum member (`EQ-11-float32`, `EQ-12-float64`), and a float leaf of a composite stays `plan`; a float pair under `plan`, and `float` over a composite, over two different float types or over a non-float pair, refuse `invalid_package`/`invalid-value` at `schedule` (`EQ-R8` to `EQ-R11`). | Test (TC-1926) |
| FR-322-AC-289 | The reader joins each equality row to exactly one local equality application `NodeRef` and source occurrence. The row has an empty `term_path`, which selects that application node as the equality root; a non-empty path refuses `invalid_package`/`invalid-value` at the first path segment. The reader does not follow a `reference` term to another graph node and does not infer an equality identity from a path or name. It checks the selected operator, both original argument positions and source types. A row targeting an absent or foreign node, non-application root, missing/wrong occurrence, non-empty path, different operator, or changed operand/type refuses `invalid_package`/`invalid-value` at the first mismatching sidecar member. Duplicate (`application`, `occurrence`, `term_path`) keys refuse `invalid_package`/`conflicting-definition` at the later row with both loci. An equality application without a captured row remains admitted and has no fabricated decision. | Test |
| FR-322-AC-290 | A dispatch record joins to exactly one local call application and its exact occurrence, selected-operation witness and receiver context; the witness is `{declaring: <eligible model NodeRef>, operation: <original member name>}`, where `declaring` resolves to an admitted `model` node whose `semantic_form` is `object_type`, `process`, `state_machine` or `persistence_interface` (FR-322-AC-25), and `operation` exactly names an operation member exposed by that type under FR-322-AC-30 and FR-154. A relationship declaring node, absent or foreign declaring type, field or absent operation member, or invented operation-path `NodeRef` is refused at the operation witness with the applicable typed outcome; identity is never inferred from a name or path. Each candidate row repeats the exact `SelectedOperationWitness` as `selected_operation`; it must be wire-equal to its table's `operation`. This explicit per-candidate witness forms the producer-owned mapping `(selected_operation, selection_key) -> (operation_body, effective_precondition)`, tying each candidate-specific body and nullable precondition to both the selected operation and candidate. Every handle joins to the admitted package, and each candidate selection key is the exact FR-150 structural `EffectiveId` (`owner_effective_type`, `original`) supplied by the producer and matches the candidate's admitted effective declaration identity. It is not a `NodeRef` and is never inferred from a name or reverse-mapped from a graph node. Selection keys are unique. The reader preserves candidate array order. A foreign context/body/effective identity, mismatched effective identity or selected-operation witness, wrong call application or occurrence, duplicate dispatch key or duplicate selection key refuses with a named typed outcome at the first mismatching row; it neither selects a candidate nor evaluates a precondition. An absent table is unavailable, while a present empty table is the captured empty candidate set. | Test |
| FR-322-AC-291 | Each protocol location row joins to one local expression/application node and one of its exact source occurrences; two terms sharing that application and occurrence have distinct `term_ordinal` values and preserve their different semantic locations. Each captured application/occurrence group has consecutive ordinals starting at zero. PL-01-root's lone ordinal-zero row admits; PL-R2's lone ordinal-one row witnesses the missing ordinal-zero mapping and refuses `invalid_package`/`invalid-value` at `/checked_term_data/protocol_locations`. A foreign or absent node, non-application, missing occurrence, duplicate per-term key, duplicate term ordinal or malformed origin refuses at the first mismatching row; no location is inferred from a source region, display name or selected dependency. | Test |
| FR-322-AC-292 | `checked-term-data-vectors.json` publishes positive top-level text, enum, declared-quantity, compound-quantity and plan equality records, plus two equalities beneath one `and` parent, an equality beneath `or`, aggregate-member and binding-value forms. The parent forms reference each child equality application by its exact `NodeRef`; each equality record names that child node and has an empty `term_path`. The four TC-1070 Fixture E expressions at rows 8, 12, 15 and 17 remain four separate equality rows. Positive metadata demonstrates these parent-to-child references without adding a wire member. The vectors also include two protocol terms at one application occurrence, ordered and empty dispatch candidate sets, and probabilistic claim rows whose declaration identities differ despite equal display names and source spans. Every dispatch candidate repeats the table's typed selected-operation witness, joining it with the structural FR-150 `EffectiveId` key to its body and nullable precondition. Schema-invalid cases include a checked-package `NodeRef` used as an effective identity, an invented operation-path `NodeRef` (`DT-S5`), missing identity members, a missing equality `term_path`, missing probabilistic-claim occurrence and extra identity fields. Schema-valid reader mutations cover wrong operator/operand/type/occurrence, a non-empty equality path ending at a reference to a distinct non-equality application, foreign application and effective identity, mismatched effective identity, a non-member selected operation (`DT-R6`), a candidate witness differing from its table, duplicate equality application/occurrence key, protocol key and dispatch key, duplicate selection key, missing protocol-term mapping, absent precondition join, and absent/foreign/wrong-kind/mis-mapped probabilistic claim identities. Duplicate declaration-occurrence keys refuse at the later row. Reader-level mutations have the expected refusal code, cause and exact JSON pointer. Read work charges every sidecar row and each nested unit, enum and candidate entry before inspection. The vectors contain 23 sidecar rows, 3 unit facts, 2 enum facts and 2 dispatch candidates, with zero equality `term_path` segments, for an exact 30-unit boundary; admission succeeds at 30 units. A 29-unit limit refuses `resource_exhausted` at `/checked_term_data/probabilistic_claims/1`, the final charged row, with no partial data view. | Test (TC-233) |
| FR-322-AC-293 | A `fairness` member carries a closed `target` union: model operation (`declaration` node id and `name`), protocol root, attempt node or compensation template (each an exact structural `node` id), parallel branch (`parallel` node id and `branch` label), or hybrid transition (`declaration` node id and `name`). `temporal-fairness-target-vectors.json` publishes one positive member per variant and malformed members with a missing/unknown discriminant, missing required identity, extra identity field and invalid node ordinal; each positive satisfies the V2 `OperationMember` schema and every malformed member fails it. Eleven schema-valid reader cases distinguish absent, foreign-package and wrong-kind parallel ids, a missing branch label, wrong-kind protocol-root, attempt and compensation targets, and root, attempt, parallel and compensation targets owned by another protocol clause in the same package; each records the required refusal code, cause and exact target or label JSON pointer from FR-370-AC-15. | Test (TC-303) |
| FR-322-AC-294 | Each clock-configured `temporal`/`temporal_clause` that is not a hyper clause body wrapper has exactly one `temporal_bindings` row per `claim` occurrence; each `protocol`/`compensation` or `protocol`/`control` of operator `await` whose own body selects a clock-configured profile has exactly one row per `declaration` occurrence (FR-322-AC-305). A `claim`/`hyperproperty` node with a clock-configured profile has one row per quantified trace of each `claim` occurrence, ordered by trace position (FR-322-AC-453); a body wrapper has no row of its own. Each row is keyed by its declaration's structural `NodeRef` and the ordinal of that form's stated occurrence role, with hyper rows keyed also by `trace`; each row has its declaration's exact non-empty clock name and one closed `ClockConfiguration` whose kind and parameter set match the temporal profile selected by the clause law, compensation/await body's `temporal_profile` member, behaviours wrapper law, or finite-hyper body `temporal_profile` member as applicable. The clause identity distinguishes declarations even when their model, profile and clock names agree; the multi-clause positive proves two distinct clause keys with the same model, selected profile and clock name, distinguished by their formula references, and ascending structural `NodeRef` row order. The three matching profile/configuration pairs (event-position, fixed-sample and timestamped-event) are complete checked-package positives; an unknown kind, a missing parameter or wrong-typed parameter is `malformed_wire`. A schema-valid row whose declaration `NodeRef` is absent or is neither a temporal clause, a `hyperproperty` node, a compensation nor an await control, or is a body wrapper, refuses `invalid_package`/`timed-node-reference` at `/temporal_bindings/{i}/declaration`; a repeated (`declaration`, `occurrence`) key, or a repeated (`declaration`, `occurrence`, `trace`) key on hyper rows, refuses `invalid_package`/`conflicting-definition` at its second row; two hyper rows of one occurrence with distinct `trace` members are not a repeat. A missing row for a clock-configured clause, compensation, await control or `hyperproperty` node with rows refuses `invalid_package`/`timed-node-reference` at the first such node's `/semantic_graph/nodes/{N}/body`, where `N` is its graph index. These row-coverage checks follow aggregate order validation and precede per-node joins. After declaration resolution, rows are checked in ascending structural `NodeRef` order: clock-name mismatch refuses `invalid_package`/`timed-node-reference` at `/temporal_bindings/{i}/clock_name`, before a profile/configuration kind mismatch refuses with the same code and cause at `/temporal_bindings/{i}/clock/kind`. No profile identity is repeated in the row: the reader resolves its profile source as stated above, and checks it against the matching `lock.profile_selections` entry. When no clock-configured temporal clause, compensation, await control or `hyperproperty` node with rows exists, `temporal_bindings` is absent, so an await alone whose body selects a clock-configured profile has its row (`AW-02`); its absence never defaults a required clock configuration. Each temporal-clause row names the `claim` occurrence it binds, so structurally equal temporal clauses that share one node have one row per `claim` occurrence (FR-322-AC-359..370). | Test (TC-134; TC-233) |
| FR-322-AC-295 | A quantified guard part and a quantified invariant may carry `binders`, an aggregate of references to the quantified place binder `parameter` nodes. Each binder resolves in the package, is a `parameter`, occurs in the place constraint slot terms in declared order, and appears at most once; a binder that is not a slot or a repeated/out-of-order binder refuses `invalid_package`/`timed-node-reference` at the first bad binder target (`CL-58`, `CL-60`, `CL-62`). The schema admits the positive guard and invariant carrier forms (`CL-57`, `CL-59`); `CL-62` reverses two individually valid binders of a nested sequence place and refuses at the second; the closed forms omit `binders` when unquantified. | Test (TC-367; CL-57..CL-60, CL-62) |
| FR-322-AC-479 | A guard `forall(e in self.us: e.x < 5 ms)` over `us: Sequence<Timer>` with no declared maximum is one family part with `binders` `[e]`, `quantifier` `each` and one constraint whose slot term is `e`; the same guard with `exists` is the same part with `quantifier` `some`, and the two guard nodes have different ids. With `us` empty the `each` part is enabled and the `some` part is not; with clocks at 3 ms and 7 ms the `each` part is not enabled and the `some` part is. A bounded `forall` over `ts: Sequence<Timer>[0, 3]` keeps its per-length parts with no `quantifier` and its node id. Removing `quantifier` from the family part refuses `invalid_package`/`timed-node-reference` at the part, and adding `quantifier` `each` to a bounded part refuses the same at the binding's value (`CL-64`); writing `quantifier` `all` fails the closed schema, `malformed_wire` (`CL-63`). Over `um: Map<Text, Timer>` with no declared maximum the `each` part holds at every held key. | Test (TC-2063) |
| FR-322-AC-484 | Over the clause fixture with `Order.ts` declared with no maximum and the place `ts.x` writing slot-step maximum `unbounded`, the guard whose part 0 is the family part of binder `i` with `quantifier` `each` is admitted (`CL-65`) and its node id path ends `"quantifier", "0", "each"`, in its own `node_id`, its `semantic_type`, the timed root's `guards` reference and dependency, and its `source_map` entry; the same guard with `some` is admitted (`CL-66`) with the path ending `"quantifier", "0", "some"` and a different node id; the bounded guard of `CL-57` has no `quantifier` segment. | Test (TC-2063) |
| FR-322-AC-296 | Every nonempty dispatch candidate carries a required `selected_operation` witness equal to the parent table's `{declaring, operation}` witness, so the strict reader can key the handle mapping by `(selected_operation, selection_key)` without an operation-member `NodeRef`; a differing candidate witness refuses `invalid_package`/`invalid-value` at `/checked_term_data/dispatch_tables/{i}/candidates/{j}/selected_operation`. Positive `DT-01` has two candidates with distinct FR-150 keys and the same exact operation witness; a schema-valid candidate witness mutation is published with its refusal and locus. Empty `DT-02` remains valid with no candidate witnesses. | Test (TC-233) |
| FR-322-AC-297 | Each probabilistic claim has exactly one `probabilistic_claims` row naming its exact local `claim`/`probabilistic_claim` declaration `NodeRef` and one declared `claim` occurrence. Rows sort by structural declaration identity then occurrence. A second row for one declaration refuses `invalid_package`/`conflicting-definition` even when it names a different valid occurrence (`PC-R4`); a repeated `(declaration, occurrence)` key refuses at the later row (`PC-R5`) with the same typed code/cause. Missing occurrence fails the closed schema; absent-local, foreign, wrong-kind and non-probabilistic declarations or an occurrence not owned by the named declaration refuse `invalid_package`/`invalid-value` at the first mismatching member (`PC-R1`..`PC-R3`, `PC-R6`). Reversing two otherwise valid rows refuses `invalid_package`/`invalid-semantic-graph` at the second row (`PC-R7`). PC-01 and PC-02 have equal display names and source spans but distinct declaration nodes and remain distinct; no name, span or declaration-order inference is permitted. | Test (TC-233) |
| FR-322-AC-298 | An option value type `OptInt` over `ix://filament/native/Integer` and an option value type `OptUnit` over `ix://filament/unit/ms`, a field `a` typed `OptInt` with presence `required`, a field `b` typed `ix://filament/native/Integer` with presence `optional`, a field `c` typed `OptUnit`, a field `d` typed `OptInt` with multiplicity `[0, 3]`, ordered and not unique, and an operation parameter and result typed `OptInt` have the types `Option<Integer>`, `Option<Integer>`, `Option<Quantity<ms>>`, `Sequence<Option<Integer>>[0, 3]`, `Option<Integer>` and `Option<Integer>`; `a` and `b` derive the same `composite_type`/`option` node over the `Integer` node. | Test (TC-280) |
| FR-322-AC-299 | A `dimension_node_ids` operand is a local `NodeRef` of a dimension node of the importing graph or a package operand `{package, node}` naming a dimension node of a direct dependency, resolved by lookup in that dependency's admitted package and never minted into the importing graph (`XP-01` to `XP-10` write every foreign dimension as a package operand and are decided as before). An operand whose `package` is not in the direct `dependency_selections` refuses `missing_declaration`/`missing-selection` at `/semantic_graph/nodes/{i}/body/dimension_node_ids/{k}/package`: a package only in the derived closure (`XP-11`), a package in no selection (`XP-12`) and the importing package itself (`XP-15`). A `node` absent from the dependency's admitted package refuses `missing_declaration`/`missing-name` at `.../{k}/node` (`XP-13`). A `NodeRef` naming a foreign package (self-minted) refuses `invalid_semantic_graph` at `.../{k}` (`XP-14`). | Test (TC-280) |
| FR-322-AC-301 | A `scalar_type`/`carried_quantity` node over the unit node of `m` and a `decimal_range` carrier `Decimal[-100, 100; 2, 2; exact]`, one over an `integer_range` carrier `Int[-2, 2]` with `rounding` `exact`, and one over `Int[-2, 2]` with `rounding` `nearest-even` are admitted, self-typed, of family `quantity`, with the path of "Derived type forms and forwarding", and the three are three nodes; the V2 schema enumerates `carried_quantity` among the `scalar_type` forms. Their refusals are `RM-CQ-UNIT`, `RM-CQ-CARRIER` and `RM-CQ-MODE`, each `invalid_package`/`invalid-derived-shape` at the node (`CQ-W01` to `CQ-W08`). | Test (TC-280) |
| FR-322-AC-302 | A `filament.op.quantity.convert` application whose operand 0 is typed by the unit node of `in` and whose `result_type` is a carried quantity node over `m` with a `Decimal[-100, 100; 2, 2; exact]` carrier is admitted with `mode` `{kind: rounding, value: exact}`, and one with the carrier's mode `nearest-even` with that mode; a `mode` differing from the result node's `rounding`, `null` included, refuses `invalid_package`/`operation-mode-type-mismatch`; a result over a unit of another dimension refuses `ill_typed`/`operator-ineligible`; a carried quantity as an operand of `filament.op.quantity.add` refuses `ill_typed`/`operator-ineligible` (`CQ-W09` to `CQ-W15`; `CQ-W15` converts a carried quantity into another). | Test (TC-280) |
| FR-322-AC-300 | A package with no `claim`/`schedulability` occurrence omits `schedulability_claims`; each occurrence has exactly one closed row with required `declaration`, `occurrence`, `task_set`, `release_bindings` and `mode_switch_bindings` members. The two binding arrays may be empty and otherwise use the closed binding objects and types of FR-322 "Schedulability claim carrier". The exact `(declaration, occurrence)` pair is the row key, including two rows for shared-node claim occurrences. Missing/extra members and malformed values are `malformed_wire`; malformed claim joins, missing coverage, unowned occurrence, repeated key and non-canonical ordering have the exact refusals and loci in TC-976. | Test (TC-976) |
| FR-322-AC-303 | A package carries `operation_effects` or omits it; when omitted the effects are unavailable, not empty, and no other member changes. When present it has exactly one closed `{document, declaring, operation, effect, provenance}` row per operation member of every admitted `object_type`, `process` and `state_machine` declaring node, keyed and sorted by `(document, declaring, operation)`, with all four `effect` members always present. Each of `modifies`, `creates`, `deletes` and `deletes_scoped` is carried exactly as the selected document's operation frame lifts under FR-013-AC-13 and FR-340, so no effect kind is dropped, and an operation with no frame entries has an all-empty row. One member name under another declaring node or document is another row. The positive vectors OEC-01 to OEC-07 are schema-valid and read back; the exact `malformed_wire`, `missing_declaration`, `ill_typed`, `invalid_model_binding`, `invalid_semantic_graph` and `invalid_package` refusals and loci for missing/extra members, unknown effect or entry kinds, wrong provenance, a field or undeclared operation, a dropped or invented effect, a repeated key, key order and missing coverage are in TC-977. FSL emits the carrier and the IR strict reader admits or refuses it; the IR does not mirror it. | Test (TC-977) |
| FR-322-AC-304 | A `text` literal typed by `Text[min, max; profile]` is admitted exactly when its `value` is already normalized under `profile` (`nfc`, `nfd`, `nfkc`, `nfkd`; the reader normalizes nothing) and its length (scalar count, or UTF-8 byte count under `binary-utf8`) lies in `[min, max]`, both bounds inclusive. A length below `min`, a length above `max` and a `value` not in the profile's normal form each refuse `ill_typed`/`type-mismatch` at `/semantic_graph/nodes/{n}/body/value`; under `binary-utf8` a two-scalar, four-byte `value` against `Text[1, 3; binary-utf8]` refuses while the same `value` against `Text[1, 3; unicode-scalars]` is admitted (`proposals/checked-package-v2/text-literal-vectors.json`, `TX-01` to `TX-14`). | Test (TC-233) |
| FR-322-AC-305 | A `temporal_bindings` row may be keyed by the `node_id` of a `protocol`/`compensation` node (operator `compensate`) or of a `protocol`/`control` node of operator `await` as well as of a `temporal`/`temporal_clause` node; an await row follows every rule below for a compensation row, its `clock_name` being the await's `clock` text (`AW-01` an await beside a compensation sharing model, profile and clock name, `AW-02` an await alone, both admitted; `AW-03` to `AW-06` the `CB-03` to `CB-06` refusals of an await row, at the same loci); its `clock_name` is the compensation's `clock` text and its configuration kind is the one its own body's required `temporal_profile` `DefinitionRef` determines after exact lock authentication. Each declaration occurrence of a compensation or await whose own authenticated profile is clock-configured has exactly one row; a control under a profile with no row configuration has none. The body's reference is authenticated before this coverage decision (AC-668 through AC-672). A compensation requiring a row but lacking it refuses `invalid_package`/`timed-node-reference` at `/semantic_graph/nodes/{N}/body` (`CB-03`); a repeated compensation key at the second row `/temporal_bindings/{i}` as `conflicting-definition` (`CB-04`); a compensation row whose `clock_name` differs from the node's `clock` at `/temporal_bindings/{i}/clock_name` (`CB-05`) before a configuration kind inconsistent with the control's authenticated selection at `/temporal_bindings/{i}/clock/kind` (`CB-06`); a row naming a node that is neither a temporal clause, a compensation nor an await, a `send` control included, at `/temporal_bindings/{i}/declaration` (`CB-07`). A clause beside two compensations sharing model, profile and clock name (`CB-01`), compensations alone (`CB-02`) and the same controls whose required body member selects a profile with no row configuration (`CB-08`, no rows, `temporal_bindings` absent) are admitted. A compensation row names the compensation's `declaration` occurrence, ordinal 0 in every published package (`proposals/checked-package-v2/temporal-clock-binding-vectors.json`). | Test (TC-233, TC-1925) |
| FR-322-AC-306 | A `bounded_domain`/`text_bounds` node is admitted only with the complete body `aggregate{min, max, text_profile}` (`min`, `max` nonnegative integer literals, `min <= max`, `text_profile` one of FR-141's six): `Text[0, 64; nfc]` and `Text[2, 2; binary-utf8]` are admitted. A profile-only node (`Text[nfc]`), a node missing `min`, a node missing `max`, a node missing `text_profile`, a member beside the three, `min` above `max` and a profile outside the six each refuse `invalid_package`/`invalid-derived-shape` at `/semantic_graph/nodes/{n}`, before any literal typed by the node is checked for membership; no unbounded `Text[profile]` exists (`proposals/checked-package-v2/text-bounds-shape-vectors.json`, `TS-01` to `TS-10`). | Test (TC-233) |
| FR-322-AC-307 | `filament.op.ieee.float64.fma` over three `float64` operands typed `Float64[nearest-even]`, and `filament.op.ieee.float32.fma` over three `float32` operands typed `Float32[toward-zero]`, are admitted as applications of operator `call` with three `reference` arguments a, b, c, `result_type` of the operands' width, the law `ieee_profile` and a `rounding` mode, no member and no leaves (the catalog entry of QVC `checked-operation-catalog-v1.json`). Two arguments, four arguments, a `float32` operand of the `float64` identity (mixed width included), an `integer` operand and a `float32` `result_type` of the `float64` identity refuse `ill_typed`/`operator-ineligible`; a node with mode `null` refuses `invalid_package`/`operation-mode-mismatch` and one with no `ieee_profile` law `invalid_package`/`operation-law-missing` (`proposals/checked-package-v2/fma-application-vectors.json`, `FM-01` to `FM-12`). | Test (TC-233) |
| FR-322-AC-308 | A `temporal`/`monitor_plan` root is admitted by the reader only with the seventeen ordered bindings, the entry signatures, the `Outcome` union and the premises of FR-487, and refuses with the codes and loci of FR-487 otherwise; buffer extension adds no operation identity to the closed catalog or to the V2 schema (`proposals/checked-package-v2/monitor-plan-vectors.json`, `MP-01` to `MP-82`). | Test (TC-978) |
| FR-322-AC-309 | A declaration-less `function` node has the derived path `["function", <semantic_form>, <decimal parameter count>, <parameter index segments in order>, <body root index segment>, <measure index segment if any>]`: equal parameters, body root and measure give an equal path, and a changed body root, a changed or reordered parameter or an added measure gives a different one; two nodes with equal `package`, `path` and `ordinal` are refused as a duplicate `node_id`, and a model-owned accessor with an owner-chosen label is admitted unchanged (`proposals/checked-package-v2/entry-key-vectors.json`, `EK-01` to `EK-08`). A declared helper `function` (a node with a `declaration`) keeps its declaration path as its `node_id` and is not given this derived path, so a swapped helper body does not change the helper's key; a tick-monitor plan root covers the body roots of the helpers its entries, atoms and guard call by its call closure (FR-487-AC-13), and the helper remains a declared node. | Test (TC-979) |
| FR-322-AC-310 | `protocol_locations` is application-only: every `value` node form of the schema's `ValueNode` and `expression`/`reference` is a leaf that takes its semantic location from its own admitted node, never from a row, and does not inherit an enclosing application's row location. A row naming a leaf is refused `invalid_package`/`invalid-value` at that row's `application` member; no other node kind receives a code from this rule (they stay under FR-322-AC-291). | Test (TC-233) |
| FR-322-AC-311 | A row naming an admitted leaf node refuses `invalid_package`/`invalid-value` at `/checked_term_data/protocol_locations/{i}/application`, `i` the row index, for each of PL-R3-leaf-literal, PL-R3-leaf-local and PL-R3-leaf-reference (each graph holds two schema-valid `SemanticNode`s, the admitted leaf and an admitted `expression`/`call` application, and the row is otherwise valid); every `ValueNode` form and `expression`/`reference` refuses the same way, and no other form is asserted. The same refusal holds for PL-R3-leaf-copies-enclosing-location, whose valid application row at index 0 does not admit the following leaf row at index 1 that copies its location. These isolate the leaf rule: the node exists and is local, unlike the absent or foreign node of FR-322-AC-291. | Test (TC-233) |
| FR-322-AC-312 | A row naming the admitted `expression`/`call` application node of those graphs is not refused by the leaf rule, and every positive row PL-01-root, PL-02-child and PL-03-declaration names an `["expression", "call", ...]` node, the same form the PL-R3 graphs use, none a leaf. | Test (TC-233) |
| FR-322-AC-313 | A protocol slot expression's `protocol_locations` row carries a `type_declaration` origin whose `name` is the slot's site name from the site-name registry in the `protocol_locations` clause, never a `protocol_attempt` origin: PL-01-root and PL-02-child both name `protocol Handshake compensate undo trigger-guard 0`. | Test (TC-233) |
| FR-322-AC-314 | A protocol location's `path` is empty exactly when it locates the slot's root term and is the child-index path of the term otherwise: PL-01-root carries `[]` and PL-02-child, the same slot's child term, carries `[2, 0]`, so the two rows share one origin and differ in location. | Test (TC-233) |
| FR-322-AC-315 | Each protocol-location row of the PL-R2 and PL-R3 reader-refusal vectors carries the same `type_declaration` site-name origin as PL-02-child, so each refuses for the defect it isolates and not for its origin. | Test (TC-233) |
| FR-322-AC-316 | A `protocol_attempt` origin appears in no positive protocol-location row and in the reader-refusal vectors only in the two rows of PL-R1-duplicate-term. | Test (TC-233) |
| FR-322-AC-317 | A protocol declaration's own location, PL-03-declaration, carries the `type_declaration` origin named `protocol Handshake`, the checker's declaration-site form. | Test (TC-233) |
| FR-322-AC-318 | No positive protocol-location row carries a bare declared-type name as its origin: every positive row's origin `name` is a spaced `protocol ...` site name. | Test (TC-233) |
| FR-322-AC-319 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-320 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-321 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-322 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-323 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-324 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-325 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-326 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-327 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-328 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-329 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-330 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-331 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-332 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-333 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-334 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-335 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-336 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-337 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-338 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-339 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-340 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-341 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement; see "Source-byte integrity (removed)". | Test (TC-233), retired |
| FR-322-AC-342 | A `temporal`/`temporal_clause` node carries no `declaration` member: the schema refuses a `declaration` on every `temporal` node, and a reader refuses one on a `temporal_clause` node as `invalid_semantic_graph` at `/semantic_graph/nodes/{N}/declaration`, before any row check (CN-G1). | Test (TC-233) |
| FR-322-AC-343 | Replacing the `name` of a row changes no node and no `node_id` of the package: the clause's identity is not a function of its declared name (CN-P3). | Test (TC-233) |
| FR-322-AC-344 | Two structurally equal clauses share one `temporal_clause` node with two `claim` occurrences, and the package carries two name rows, one per occurrence ordinal, with distinct names (CN-P2). | Test (TC-233) |
| FR-322-AC-345 | `temporal_clause_names` is absent exactly when the graph has no `temporal_clause` node: every published positive package with a clause carries it and every other omits it. | Test (TC-233) |
| FR-322-AC-346 | A `claim` occurrence of a `temporal_clause` node with no name row refuses `invalid_package`/`invalid-value` at `/temporal_clause_names`, a shared node with two occurrences and one row included (CN-R2). | Test (TC-233) |
| FR-322-AC-347 | A package that holds a `temporal_clause` node and no `temporal_clause_names` member refuses `invalid_package`/`invalid-value` at `/temporal_clause_names` (CN-R1). | Test (TC-233) |
| FR-322-AC-348 | A name row without `declaration`, `occurrence` or `name` is refused by the closed schema as `malformed_wire` at the row (CN-S1..CN-S3). | Test (TC-233) |
| FR-322-AC-349 | A name row with a member the closed row does not declare is `malformed_wire` at the row (CN-S4). | Test (TC-233) |
| FR-322-AC-350 | A `name` that is an integer, the empty string or a qualified path, and a negative `occurrence`, are `malformed_wire` at that member (CN-S5..CN-S8). | Test (TC-233) |
| FR-322-AC-351 | A name row whose `declaration` names no graph node, or a node that is not a `temporal_clause`, refuses `invalid_package`/`invalid-value` at `/temporal_clause_names/{i}/declaration` (CN-R3, CN-R4). | Test (TC-233) |
| FR-322-AC-352 | A name row whose `occurrence` is not a `claim` occurrence of its node refuses `invalid_package`/`invalid-value` at `/temporal_clause_names/{i}/occurrence` (CN-R5). A clause carries `claim` occurrences only (FR-370), so an ordinal the node lacks is the way the join fails in a schema-valid package. | Test (TC-233) |
| FR-322-AC-353 | A second name row with one (`declaration`, `occurrence`) key refuses `invalid_package`/`conflicting-definition` at the later row (CN-R6). | Test (TC-233) |
| FR-322-AC-354 | Name rows out of (`NodeRef`, occurrence) order refuse `invalid_package`/`invalid-value` at the later row (CN-R7). | Test (TC-233) |
| FR-322-AC-355 | Name rows are checked in full one at a time: a repeated key at row 1 is reported although row 2 has an absent declaration (CN-R9). | Test (TC-233) |
| FR-322-AC-356 | Within one name row the repeated key is reported before the order: a third row that repeats a key and descends refuses `conflicting-definition` at that row (CN-R10). | Test (TC-233) |
| FR-322-AC-357 | A descent in the name rows is reported before an uncovered occurrence: rows (clause, 1), (clause, 0) over three occurrences refuse `invalid-value` at row 1, not at `/temporal_clause_names` (CN-R11). | Test (TC-233) |
| FR-322-AC-358 | A name row's declaration join is reported before the coverage check: an absent declaration with an uncovered occurrence refuses at the row's `declaration` (CN-R8). | Test (TC-233) |
| FR-322-AC-359 | A `temporal_bindings` row is the closed `{declaration, occurrence, clock, clock_name}`, with `source_unit` on a clause row and `trace` on a hyper row; the selected temporal profile is read from the applicable clause law, compensation/await body member, wrapper law or hyper-body member and matching lock selection, not repeated in the row. A row without `occurrence` or with any extra member is refused by the schema as `malformed_wire` at the row (BO-S1). | Test (TC-233) |
| FR-322-AC-360 | A `temporal_bindings` `occurrence` that is negative or not an integer is `malformed_wire` at that member (BO-S2, BO-S3). | Test (TC-233) |
| FR-322-AC-361 | The clock configuration is per occurrence: one shared node with two `claim` occurrences carries two binding rows, which are admitted with different configurations (BO-P1) and with equal ones (BO-P2), and every published positive package has one row per claim occurrence of each clock-configured clause, each with `occurrence` 0 where the clause has one. | Test (TC-233) |
| FR-322-AC-362 | A `claim` occurrence of a clock-configured clause with no binding row refuses `invalid_package`/`timed-node-reference` at the node's `/semantic_graph/nodes/{N}/body` (BO-R1). | Test (TC-233) |
| FR-322-AC-363 | A binding row whose `occurrence` is not a `claim` occurrence of its clause refuses `invalid_package`/`timed-node-reference` at `/temporal_bindings/{i}/occurrence` (BO-R2). A clause carries `claim` occurrences only (FR-370), so an ordinal the node lacks is the way the join fails in a schema-valid package. | Test (TC-233) |
| FR-322-AC-364 | A second binding row with one (`declaration`, `occurrence`) key refuses `invalid_package`/`conflicting-definition` at the later row, for a clause and for a compensation, and a second hyper row with one (`declaration`, `occurrence`, `trace`) key refuses the same, while hyper rows `s` and `n` of one occurrence are admitted (BO-R3, CB-04, TCB-10). | Test (TC-233) |
| FR-322-AC-365 | Binding rows out of (`NodeRef`, occurrence) order refuse `invalid_package`/`timed-node-reference` at the later row's `occurrence` when the declarations are equal (BO-R4). | Test (TC-233) |
| FR-322-AC-366 | Within one binding row the repeated key is reported before the order: a row that repeats a key and descends refuses `conflicting-definition` (BO-R5). | Test (TC-233) |
| FR-322-AC-367 | Binding rows are checked in full one at a time: a repeated key at row 1 is reported although row 2 has an absent declaration (BO-R6). | Test (TC-233) |
| FR-322-AC-368 | A descent in the binding rows is reported before an uncovered occurrence (BO-R7). | Test (TC-233) |
| FR-322-AC-369 | The clock name of the second occurrence's row is compared with the body's clock name: a differing name refuses `invalid_package`/`timed-node-reference` at `/temporal_bindings/{i}/clock_name` (BO-R8). | Test (TC-233) |
| FR-322-AC-370 | The configuration kind of the second occurrence's row is compared with the selected profile: a kind the profile does not determine refuses `invalid_package`/`timed-node-reference` at `/temporal_bindings/{i}/clock/kind` (BO-R9). | Test (TC-233) |
| FR-322-AC-371 | Every refusal in the published tuple/union intake and wire vectors (`model-tuple-union-vectors.json`) carries a `stage` member beside its code, cause and locus, drawn from the closed set `schema` (the V2 closed-schema check; `malformed_wire`), `graph` (the join stages 1 to 5 of FR-322-AC-275, in that order) and `reader` (every declaration, frame, state, operation and later step, including FR-154 intake). The vector's `stage` is the stage that raises the refusal under the order of FR-322-AC-275; it is not the `Diagnostic` `stage` member of a `ReadResult`, which stays `package_read` for the reader. A replay oracle compares admission or refusal, code, cause, RFC 6901 locus and this `stage`; an admitted case is compared by admission, and an omitted case, a refusal without a `stage` or a refusal whose stage differs from the vector's is a replay failure. Admitted-package equality is not part of the oracle: the admitted package is the published fixture itself. The stage applies to every refusal case of every section of the file (`position_cases`, `union_value_cases`, `enum_value_cases`, `equality_cases`, `intake_cases` and `wire_cases`). The `schema` wire cases are `TW-01` to `TW-04`, `TW-10`, `TW-26` and `TW-35`; `TW-06` to `TW-09`, `TW-21`, `TW-22`, `TW-27`, `TW-28` (owner join before the dangling edge) and `TW-29` to `TW-33` (stage 5) are `graph`; the `ill_typed` query cases (`TP-03`, `TP-07`, `TU-04` to `TU-08`, `TQ-02`, `TQ-04`) and every intake refusal are `reader`; `TE-02` to `TE-04` (`invalid_semantic_graph`) are `graph`. | Test (TC-233; TC-940) |
| FR-322-AC-380 | A field, an operation parameter, an operation result and a plain alias typed by the Rational value type `Ratio` (FR-154-AC-42: `Rational[-3, 7; 1, 12]`, no `unit`) each have the type `Rational[-3, 7; 1, 12]` and name one `bounded_domain`/`rational_range` node over the `scalar_type`/`rational` node with bindings `numerator_min` `-3`, `numerator_max` `7`, `denominator_min` `1` and `denominator_max` `12`; a second value type of equal bounds names the same node and one with `maxDenominator` 13 names another; the accepted FR-154 operand encodings (a JSON integer within `[-2^53, 2^53]` or a canonical signed-64 decimal string) denote exact integer bounds, and the `rational_range` body's `IntegerString` values and structural path retain them exactly, including `i64::MIN`; `Ratio` as a tuple position `typeRef` and as a variant case `payloadType` is admitted (`TK-36`), while a Rational value type with no `constraints` there is refused as FR-322-AC-181 and FR-322-AC-182 state and a member of it has no type as FR-322-AC-183 states. | Test (TC-981) |
| FR-322-AC-381 | `Ratio` with `unit` `ix://filament/unit/m` types its members `Quantity<m, Rational[-3, 7; 1, 12]>`, the `scalar_type`/`carried_quantity` node over `m`'s unit node, the `rational_range` node of FR-322-AC-380 and `rounding` `exact`; a second value type of equal bounds and unit `m` names that node, and `Ratio` without a unit and a value type of equal bounds with unit `cm` name two other nodes; a `unit` of `ix://filament/unit/nosuch` refuses `missing_declaration`/`missing-name` at the value type node and `TypeDefinition.unit`. | Test (TC-981) |
| FR-322-AC-382 | A `scalar_type`/`carried_quantity` node whose carrier is a `rational_range` node and whose `rounding` is `exact` is admitted; the same node with `rounding` `nearest-even` and a node whose carrier is the unbounded `scalar_type`/`rational` node each refuse `invalid_package`/`invalid-derived-shape` at the node; a `filament.op.quantity.convert` application into it with `mode` `{kind: rounding, value: exact}` is admitted and one with any other `mode` or `null` refuses `invalid_package`/`operation-mode-type-mismatch` (`CQ-W06`, `CQ-W16` to `CQ-W19`). | Test (TC-981) |
| FR-322-AC-383 | `filament.op.quantity.pow` (TC-187 QP-01 to QP-10): `2 m ^ 2`, an application of operator `binary` with arguments `[reference(L), reference(N)]`, `L` the `quantity` literal node of `2 m` and `N` the `value`/`literal` node of `value_kind` `integer` and value `"2"` typed by the builtin Integer node, with `result_type` the compound-unit node of `m` to the power 2 (the node `2 m * 2 m` also names), no laws, `mode` `null`, no member and no leaves, is admitted; so are `d ^ 0` over `Quantity<ms>` with the dimensionless compound-unit node, `d ^ 1` over `Quantity<ms>` with the node of `s` to the power 1, `x ^ -1` over `Quantity<m2>` with the node of `m` to the power -2, and `2 m ^ 18446744073709551616` with the node of `m` to that power. A third argument, a missing exponent, an exponent that is an inline literal, a reference to an Integer `value`/`parameter` node or a `decimal` literal, a base typed `integer`, a carried-quantity base, a base of the affine unit `degC`, `d ^ 1` with `result_type` the unit node of `ms`, and `2 m ^ 2` with the node of `m` to the power 3 each refuse `ill_typed`/`operator-ineligible`; a `mode` value refuses `invalid_package`/`operation-mode-mismatch` and a `laws` entry `invalid_package`/`operation-law-mismatch`. | Test (TC-187) |
| FR-322-AC-384 | `bounded_quantity` is the anonymous self-typed `scalar_type` form for `Quantity<u>[min,max]`; it retains the exact unit and inclusive exact magnitudes directly, and its structural path changes with either endpoint or unit. Equal bounds through an alias produce the same node; changing the unit or either bound produces a distinct node. A bounded quantity is admitted by `quantity.add`, `quantity.convert` and `quantity.lt` under their existing dimensional rules; `add` returns the ordinary unit type, while a conversion to a bounded result refuses an out-of-range exact value as `rational_out_of_domain`/`outside-domain` at `/semantic_graph/nodes/{n}/body/result_type` and retains `expected` as `Quantity<unit-identity>[min, max]` with the exact FR-154 unit identity and FR-140 canonical reduced rational spellings, without the converted magnitude. This diagnostic spelling is not source syntax. Bare unit and compound-unit parameter forms remain `RequiresBound`. Reversed or noncanonical endpoints refuse `invalid_package`/`invalid-derived-shape`. `bounded-quantity-vectors.json` publishes the accepted, boundary, identity, operator and refusal cases; the `carried_quantity` CQ-W and CQ-E cases remain unchanged. | Test (TC-280; BQ-01..BQ-10) |
| FR-322-AC-385 | `composite_type`/`map` is the anonymous structural pair of scalar key type node and admitted value type node, with body members `key`, `value` and path operands in that order; bounds remain separate. Equal operand identities produce one node, and changing either produces another. A non-scalar key and body/path disagreement refuse as stated in the derived-type rule. Every bounded numeric endpoint is repeated once in body and once in path: the Braking2 `Rational[0,20;1,1]` vector carries both `denominator_min` and `denominator_max` in each, consistent with decimal `scale_min` and `scale_max`. `map-type-vectors.json` is the Map arm; existing Braking2 vectors are the rational-range control. | Test (TC-233; MT-01..MT-07; TC-966) |
| FR-322-AC-386 | A clause selected under `filament.temporal.timed/v1` carries no `temporal_bindings` row and uses `clock_name: "model-time"`. A checked timed-model subject gets its exact time binding from the joined `timed_model`/`time_source`; a trace subject supplies time-stamped positions and admitted order to the selected temporal profile. A missing source for a model subject and an extra clock row for a timed clause refuse `invalid_package`/`timed-node-reference` at the published loci. Event-position, fixed-sample and timestamped-event rows and their three profile/configuration pairs remain unchanged. | Test (TC-134; TN-01..TN-05) |
| FR-322-AC-387 | A source dimension body is the closed `{term: "dimension", base, terms}` form with a boolean `base` copied from the source declaration: `true` requires `terms: []`; `false` admits both a non-empty derived term vector and an empty vector for a dimensionless derived dimension. The positive nominal fixture and dimension-form vectors distinguish `{base: true, terms: []}` from `{base: false, terms: []}`. Both keep their declaration-path `node_id`; `base` is neither an identity operand nor a hash input. The schema refuses a missing or non-boolean flag and a base dimension with terms (`NB-07`..`NB-09`). | Test (TC-233) |
| FR-322-AC-388 | A case guard's rows are under `protocol P run <path> case <label> guard` and a `related` end's under `protocol P run <path> related <k> from` or `... to`, `k` the record's zero-based position in the node body's emitted `related` array; only a `visible` entry is named `... decision <start>..<end>`. In a `choice` whose cases `yes` (written first) and `no` have guards that are one graph node, the two guards' rows are under the distinct origins `... case yes guard` and `... case no guard`, each locating its own case's guard, and renaming the labels renames the origins with them; in a control whose records 0 and 1 have `from` ends that are one graph node, the rows are under `... related 0 from` and `... related 1 from`. No case guard or `related` end row is under a span-named origin. The positive protocol-location vectors carry `PL-04-case-guard` and `PL-04b-case-guard-shared`, two rows of one application occurrence under `... case yes guard` and `... case no guard`, and `PL-05-related-end` and `PL-05b-related-end-shared`, two rows of one application occurrence under `... related 0 from` and `... related 1 from`; within each pair the `term_ordinal` values are 0 and 1 and the origins differ, and no positive `run` row's origin name holds a span. | Test (TC-233) |
| FR-322-AC-389 | `filament.op.collection.sum.carried_quantity` (TC-187 CS-01): `sum<Li>(x in q: x)` with `Li` the `scalar_type`/`carried_quantity` node `Q` over `m`'s unit node, an `integer_range` carrier `Int[-5, 5]` and `rounding` `exact`, an application of operator `collection` with arguments `[reference(q), binder x bounded by Q]`, `type_argument` member `Q`, `result_type` `Q`, `mode` `{kind: rounding, value: exact}`, no laws and no leaves, is admitted, and so are the same sum over a carried node with the carrier `Decimal[-500, 500; 2, 2; nearest-even]` and mode `nearest-even` and over a carried node with the carrier `Rational[-3, 7; 1, 12]` and mode `exact`; the V2 schema enumerates the identity in `OperationIdentity`, and its catalog entry differs from that of `filament.op.collection.sum.quantity` only by the `carried_member` constraint. | Test (TC-187) |
| FR-322-AC-390 | Over the application of FR-322-AC-389, each refuses `invalid_package` at the application (TC-187 CS-02, CS-03): a `rounding` mode other than the one the binder bound and `result_type` pin, a binder bound or a `result_type` of another `rounding` than the other, and a unit-node binder beside a non-`exact` carried `result_type`, with `operation-mode-type-mismatch`; a `null` mode with `operation-mode-mismatch`; a `laws` entry with `operation-law-mismatch`. | Test (TC-187) |
| FR-322-AC-391 | Over the application of FR-322-AC-389, with the pinned mode agreeing, each refuses `ill_typed`/`operator-ineligible` at the application (TC-187 CS-04 to CS-06): a binder bound of another carrier bound, of another unit, of another carrier kind, or the unit node of `m`; a binder bound and `result_type` of another `rounding` than the `type_argument` under that rounding's mode; a `result_type` other than the `type_argument`; a `type_argument` that is a unit, compound-unit or bounded-quantity node; and `filament.op.collection.sum.quantity` over a carried `type_argument`. | Test (TC-187) |
| FR-322-AC-392 | A node's bytes hold no graph index of its own graph (a foreign `{package, node}` key holds its dependency's indexes, which no declaration of the importing unit changes) and do not depend on any node it does not name. Every published V2 package carries `semantic_graph.operand_rows`, one row per node, each numbered by first occurrence. `fixtures/positive-dependency-call.json` with an unrelated node inserted at graph index `0` and another appended (`NI-24`), every row entry and document-held index segment rewritten to the new indexes, passes the operand checks, and each original node has the bytes it has as published and the structural key it has as published; only `operand_rows`, the new nodes and the document-held index segments differ. | Test (TC-233; NI-24) |
| FR-322-AC-393 | Over `fixtures/positive-dependency-call.json`, the operand checks refuse `malformed_wire`, with no cause, before every `semantic_graph` check: an `operand_rows` with one entry fewer than the nodes, at `/semantic_graph/operand_rows` (`NI-15`); an index segment in a node-held id, at `/semantic_graph/nodes/2/node_id/path/3/node` (`NI-16`); and an operand slot in a document-held id, at `/source_map/2/node_id/path/3/operand` (`NI-17`). | Test (TC-233; NI-15..NI-17) |
| FR-322-AC-394 | An operand row not numbered by first occurrence refuses `malformed_wire`, with no cause, before every `semantic_graph` check: node `2`'s only slot written `1` over the row `[1, 0]`, at `/semantic_graph/nodes/2/node_id/path/3/operand` (`NI-19`); node `2`'s path extended with slot `1` over the row `[0, 0]`, a repeated entry, at `/semantic_graph/operand_rows/2/1` (`NI-20`); and node `2`'s row `[0, 1]`, whose entry `1` no slot of node `2` names, at `/semantic_graph/operand_rows/2/1` (`NI-21`). | Test (TC-233; NI-19..NI-21) |
| FR-322-AC-395 | Node bytes are not identity, and a reader follows a node-held reference only through its holding node's row. A node appended with node `2`'s bytes and the row `[1]` (`NI-22`) has a structural key different from node `2`'s and passes the operand checks and the duplicate-`node_id` check; appended with the row `[0]` (`NI-23`) it has node `2`'s key and refuses `invalid_semantic_graph` at `/semantic_graph/nodes/4/node_id`. In the published fixture, the literal `type` that node `3` holds and node `2`'s own `node_id` have equal bytes and, each resolved through its own holding node's row, the same key, so the reference names node `2`. | Test (TC-233; NI-22, NI-23) |
| FR-322-AC-396 | A field typed by the map type `M` of FR-154-AC-48 (`keys` `ix://filament/native/Text`, `values` `Timer`, `bound` `{lower: 0, upper: 2}`) with multiplicity `{1, 1}` has the member type `Map<Text, Timer>[0, 2]`, its row rendering `Map<Text, ix://acme/maps/Timer>` with minimum `0` and maximum `2`, and with `bound` `{lower: 0}` the maximum `unbounded` (`PM-01`, `PM-02`); the `ClockMap` place `clock` of the selected timed package carries kind `map` and bounds `0` and `unbounded` read from its `bound`, a `ClockMap` with `upper` `2` or `keys` `Integer` failing the join. | Test (TC-367, TC-234) |
| FR-322-AC-397 | A package carries `operation_bodies` or omits it; when omitted the bodies are unavailable, not empty, and no other member changes. When present it has exactly one closed `{document, declaring, operation, body}` row per operation member of every admitted `object_type`, `process` and `state_machine` declaring node, keyed and sorted by `(document, declaring, operation)` as `operation_effects`, and is an empty array only when no selected document and no source-declared object type declares an operation member (source rows: FR-790). `body` is `{"kind": "function", "node"}` naming a package `function` node exactly when the operation has a body, derived from the package graph alone (for a model row, a `function` node whose `owner` is the operation member and whose `clause` binding is `body`, a domain document carrying no `has_body`; for a source row of a source-declared declaring node, the `function` node whose `SourceOwner` is the declaring node's and whose `declaration` is `[<type>, <operation>, "body"]`, FR-790), and `{"kind": "no_body"}` otherwise; no row or `body` is omitted, null or defaulted, the `function` node is the operation's own body clause function (for a model row its `owner` node is the operation member and its clause kind is `body`; for a source row it is that FR-790 clause function), and each dispatch candidate in the family of its table's selected operation (its receiver `selection_key.original` conforms to the selected declaring type and its effective operation reaches the selected one through `Operation.redefines`) joins the row of the type that declares that effective operation, never a row by `selected_operation` alone, and a candidate outside the family is left to the dispatch join (OBD-01), and requires a `function` row whose node equals the candidate's `operation_body`, so two candidates of one table with different bodies are each admitted against their own row. The owner join of every owner-bearing node precedes `operation_effects`, which precedes this carrier, which precedes `checked_term_data` validation, so a clause function whose owner names no declared member refuses in the owner join. The positive vectors OBC-01 to OBC-07 are schema-valid and read back; the exact `malformed_wire`, `missing_declaration`, `ill_typed` and `invalid_package` refusals and loci for missing or extra members, a malformed `body`, an unselected, absent, ineligible or foreign declaring node, a field or inherited operation, a body that disagrees with the document, an absent, non-function, other-operation, precondition or other-package body node, a candidate mismatch, a candidate carrying another candidate's body or a `no_body` row for a joined candidate that carries a body, a repeated key, key order and missing coverage are in TC-987. FSL emits the carrier and the IR strict reader admits or refuses it; the IR does not mirror it. | Test (TC-987) |
| FR-322-AC-450 | A timed clause over a trace subject with one `{kind: "timed", unit}` row naming its clock role is admitted, and the `timed` alternative is closed with a required non-empty `unit`; the same clause without a row, a `timed` row whose `clock_name` is `model-time`, and a `timestamped_event` row for it each refuse `invalid_package`/`timed-node-reference`; a timed clause over a timed-model subject has no row and the clock name `model-time`, and a `timed` or `event_position` row for it refuses at that row. | Test (TC-1164) |
| FR-322-AC-451 | An `application` of `filament.op.quantity.scale` with arguments `[reference(Q), reference(N)]`, `Q` a `quantity` typed by the unit node of `ms` and `N` an `integer`, is admitted with result type the unit node of `ms`, no laws, `mode` `null` and no member, and so is `filament.op.quantity.scale_div` with a `decimal` or `rational` factor; a third argument, a `float64` or `quantity` factor, the arguments in the order factor then quantity, a carried-quantity argument 0 and a `result_type` other than the unit node of `ms` each refuse `ill_typed`/`operator-ineligible`, a `mode` value refuses `invalid_package`/`operation-mode-mismatch` and a `laws` entry refuses `invalid_package`/`operation-law-mismatch`; the V2 schema enumerates `filament.op.quantity.scale` and `filament.op.quantity.scale_div` in `OperationIdentity` directly after `filament.op.quantity.pow`, and the catalog entry of `filament-verification-contracts` carries them. | Test (TC-1326) |
| FR-322-AC-452 | A package whose library unit declares a timestamped-event clause on clock `lib-ms`, compiled with the request configuration `{"kind": "timestamped_event", "timestamp_unit": "ms"}` for `lib-ms`, carries `lock.dependency_clock_selections` `[{"clock_name": "lib-ms", "clock": {"kind": "timestamped_event", "timestamp_unit": "ms"}}]`, and a package whose closure takes no clock from the request omits the member. The reader refuses `[]` and an entry with a third key at the schema; two entries out of `clock_name` order `invalid_package`/`invalid-value` at the later entry; a repeated `clock_name` `invalid_package`/`conflicting-definition` with both entries as loci; a `clock_name` of `model-steps` `invalid_package`/`invalid-value` at that entry's `clock_name`; and an entry for a clock name the package's own `temporal_bindings` row also names, with a different configuration, `invalid_package`/`conflicting-definition` naming the entry and the row. Two compilations differing only in the `lib-ms` configuration give structurally unequal packages. | Test (TC-1661) |
| FR-322-AC-453 | A hyper clause whose two trace variables `s` and `n` range over two model aliases selecting packages `example/device-saving` and `example/device-normal`, under event-position, is written with two rows keyed by its `claim`/`hyperproperty` node for its one `claim` occurrence, in quantifier order, with `trace` `s` and `n` and `clock` `{"kind": "event_position", "sequence_authority": A}` where `A` is each trace's model's declaration identity text, both with `clock_name` `model-steps`, and its body wrapper has no row; a hyper clause with two traces of one model has two rows with equal configurations. The reader compares no configuration with a model: over one model, rows `s` and `n` with two distinct `sequence_authority` texts are admitted as rows with equal texts are. Removing the `n` row refuses `invalid_package`/`timed-node-reference` at the `hyperproperty` node's body; a row whose `trace` is `x` refuses at `/temporal_bindings/1/trace`; a third row repeating `s` refuses `conflicting-definition` at that row; the two rows written `n` then `s` refuse `timed-node-reference` at `/temporal_bindings/1/trace`; a `trace` member on a single-trace clause's row refuses at its `trace`; a row whose `declaration` is the body wrapper refuses at its `declaration`. | Test (TC-1680) |
| FR-322-AC-454 | The clause forms `clock_guard`, `clock_reset` of kind `place` and `clock_reset` of kind `parameter` are admitted with and without a final `point_anchor` binding naming the point-qualified anchor of their operation (`pre` for the guard, `post` for the reset), and the two spellings of one guard have different node ids; a `point_anchor` before another binding, on a `clock_constraint`, a `time_invariant` or an `urgency`, or naming a node that is not that anchor, refuses `invalid_package`/`timed-node-reference` at the binding (FR-342-AC-13); the published V2 schema admits exactly these layouts. | Test (TC-1722) |
| FR-322-AC-455 | The operation catalog of `filament-verification-contracts` and the V2 schema's `OperationIdentity` enumerate `filament.op.collection.only`, `filament.op.collection.seq` and `filament.op.refinement.history` together, with the `history` kind in `OperationMember`, each entry exactly as "Operation catalog" of the population forms states (`only`: operator `collection`, operands `collection_kind` and `binder`, result `member`, member `type_argument`, constraint `bound_is_member` on operand 1). The reader admits, in a clause function body and in a refinement row, `only(x in P where c: e)` lowered as `filament.op.collection.only` over the `filament.op.collection.filter` of the `all_instances` value with binder body `e`, `type_argument` and `result_type` the type node of `e`; a `result_type` or member other than the binder body's type, and a second operand that is not a binder, refuse `ill_typed`/`operator-ineligible` at `/semantic_graph/nodes/{n}`; and a reader that does not hold the entries refuses the identity `unknown-operation`. | Test (TC-1921) |
| FR-322-AC-456 | For a package compiled from a unit with `schedulable CtlFp on Ctl under fixed_priority;`, `schedulable CtlEdf on Ctl under edf;` and `response R on Ctl.c <= 12 ms under fixed_priority;`, the request items written from its `schedulability_claims` rows are three `schedulability` items in row order, each keyed by its row's `{declaration, occurrence}`, extent `bounded`, with the policy `fixed_priority`, `edf` and `fixed_priority` read from each FR-482 body; a package with no `schedulability_claims` gives no such item. | Test (TC-2007) |
| FR-322-AC-457 | The package of a unit declaring the invariant state clause `NotAboveThree`, and the state-graph claim `ReachThree` (`possible`) carries `claim_names` with one row each, `qualified_name` `["NotAboveThree"]` and `["ReachThree"]`, sorted by `NodeRef` then occurrence; two structurally equal state clauses `A` and `B` share one node and carry two rows with distinct occurrences; renaming `NotAboveThree` changes no `node_id` and no node; a unit with none of these nodes has no `claim_names` member. | Test (TC-2011) |
| FR-322-AC-458 | A `claim_names` row whose `declaration` names no node, a `temporal_clause` node, or a non-name-eligible imported-operation clause (FR-341), refuses `invalid_package`/`invalid-value` at `/claim_names/{i}/declaration`; an `occurrence` the node lacks refuses at `/claim_names/{i}/occurrence`; a `qualified_name` whose last segment is not `name` refuses at `/claim_names/{i}/qualified_name`; two rows of distinct declarations (different `declaration_region`) with one `qualified_name` refuse `ambiguous_declaration`/`ambiguous-name` at the later row's `qualified_name`; a repeated key refuses `conflicting-definition`; a name-eligible claim-bearing node with no row, or a package with such a name-eligible node and no member, refuses `invalid-value` at `/claim_names`; imported-operation clauses have no such row obligation; a row with an extra member fails the schema `malformed_wire`. | Test (TC-2011) |
| FR-322-AC-459 | The package of FR-322-AC-457 with its `ReachThree` `claim_names` row renamed `Bounded` (name and `qualified_name` `["Bounded"]`), beside a temporal clause whose `temporal_clause_names` row is named `Bounded`, refuses `ambiguous_declaration`/`ambiguous-name` at `/claim_names/{i}/name` of that row, naming both rows; the same with the row's `qualified_name` `["Scope", "Bounded"]` refuses the same; with the claim row named `ReachThree` and the temporal row `Bounded` the package is admitted and the lookup resolves `Bounded` to the temporal row and `ReachThree` to the claim row. | Test (TC-2012) |
| FR-322-AC-460 | The package of a unit declaring the temporal clause `Bounded` and the invariant state clause `NotAboveThree` carries, on the `Bounded` `temporal_clause_names` row and the `NotAboveThree` `claim_names` row, a `declaration_region` whose bytes are the whole declaration from its first keyword to its closing `}` and which contains the occurrence's name-token `source_map` region; the same unit, with `Bounded` declared last, with whitespace added right before `Bounded`'s closing `}` changes no `node_id` or node. | Test (TC-2015) |
| FR-322-AC-461 | AC-460's package with the `Bounded` row's `declaration_region` removed refuses `malformed_wire` at the row (`/temporal_clause_names/0`), as the closed schema refuses any missing member; with it shrunk to one byte that does not contain the name token, or naming another source, refuses `invalid_package`/`invalid-value` at `/temporal_clause_names/0/declaration_region`; the same edits on the `NotAboveThree` row refuse at `/claim_names/{i}/declaration_region`. | Test (TC-2015) |
| FR-322-AC-462 | A package whose protocol declares `observe role Auditor on Orders::Order;` and `observe sequence Review { ... }` carries the `boundary` member `observe-only` as the last body argument of exactly the `Auditor` role node and the `Review` control node; removing the `observe` mark changes those two nodes' bodies and no other node's body, and leaves every `node_id` unchanged; and a `boundary` member on any node that is not a `protocol`/`role` or `protocol`/`control` node refuses `malformed_wire`. | Test (TC-2018) |
| FR-322-AC-463 | Two hyper clauses with equal bodies, `Fwd` over `forall trace s of S forall trace n of N` and `Rev` over `forall trace n of N forall trace s of S`, are two `claim`/`hyperproperty` nodes that share one body wrapper; under event-position each node has its own two rows in its own quantifier order (`s` then `n` for `Fwd`, `n` then `s` for `Rev`), the wrapper has none, and the package is admitted. `Rev`'s rows written in `Fwd`'s order refuse `invalid_package`/`timed-node-reference` at the later row's `trace`. A clause with a third quantifier `forall trace m of N` that only its `match` block reads has three rows, and omitting the `m` row refuses `invalid_package`/`timed-node-reference` at that node's body. | Test (TC-2027) |
| FR-322-AC-464 | `hyper Det using ep over t in Obs bounded 3 forall trace a forall trace b { (a.in = b.in) -> (a.out = b.out) }`, with lock `profile_selections` `[T, D]` (TC-935; `T` is `infinite-trace/v1`, `D` is `event-position.false-extension/v1`) and the hyperproperty body's `temporal_profile` equal to D, with role `t` bound to `{"kind": "event_position", "sequence_authority": "obs"}`, has two rows keyed by its `claim`/`hyperproperty` node and its one `claim` occurrence, `trace` `a` then `b`, each with `clock_name` `t` and that configuration, and is admitted. With the same body member D but lock selections `[T]`, it refuses `invalid_package`/`operation-law-unselected` at `/semantic_graph/nodes/{N}/body/temporal_profile` (TCB-15). With the admitted `[T, D]` lock and a `fixed_sample` row, it refuses `invalid_package`/`timed-node-reference` at `/temporal_bindings/0/clock/kind` (TCB-16). Removing the `b` row refuses `invalid_package`/`timed-node-reference` at the node's body; a row whose `trace` is `c` refuses at that row's `trace`; a second row whose `clock_name` is `u` refuses at `/temporal_bindings/1/clock_name`. The member checks run in this order, with or without `temporal_bindings`: shape and placement (`malformed_wire`), then the behaviours-domain `invalid-value`, then the lock join (`operation-law-unselected`), all three before the FR-402 hyperproperty step, then the rows. A finite hyperproperty body with no `temporal_profile` member (TCB-17), or with a member matching two `temporal_profile`-role lock selections (TCB-18), refuses `invalid_package`/`operation-law-unselected` at `/semantic_graph/nodes/{N}/body/temporal_profile`. A `behaviours`-domain hyperproperty body (TCB-19) carrying the member refuses `invalid_package`/`invalid-value` at the member. The member on a node other than a `claim`/`hyperproperty`, a `protocol`/`compensation` of operator `compensate` or a `protocol`/`control` of operator `await` refuses `malformed_wire` at that node's body `/semantic_graph/nodes/{N}/body`; TCB-20's `temporal`/`temporal_clause` remains refused. The two protocol forms use AC-668 through AC-672, not the hyperproperty member joins. A member that is a non-object or has an extra field (TCB-21, TCB-22) refuses `malformed_wire` at `/semantic_graph/nodes/{N}/body/temporal_profile`, and an empty `authority` or `identity` (TCB-23, TCB-24) refuses `malformed_wire` at that child's pointer. | Test (TC-2028) |
| FR-322-AC-465 | FR-322-AC-457's package with a second `claim` occurrence on the `AtMostTwo` node, whose `claim_names` row carries the `NotAboveThree` name, `qualified_name` and `declaration_region` (a derived conjunction node naming a contributing clause), is admitted, and `NotAboveThree` resolves to the row on its own node, the node whose declaration set `{NotAboveThree}` is strictly contained in the other node's `{AtMostTwo, NotAboveThree}`, never to the row on that other node. The same package with a second `claim` occurrence on the `NotAboveThree` node, under the same name and `declaration_region` (one declaration with two occurrences, as a step relation's `declaration` and `claim` occurrences are), is admitted, and `NotAboveThree` resolves to its least `claim` row. That second row renamed `Other` refuses `invalid_package`/`invalid-value` at its `/claim_names/{i}/name`. Two rows of one `qualified_name` with different `declaration_region`s still refuse `ambiguous_declaration`/`ambiguous-name` (FR-322-AC-458). A name whose two nodes have declaration sets that do not nest (`{NotAboveThree, B}` and `{AtMostTwo, NotAboveThree}`) refuses `ambiguous_declaration`/`ambiguous-name` at its last row's `/claim_names/{i}/qualified_name`, naming its first and last rows. | Test (TC-2035) |
| FR-322-AC-466 | A hyper clause's body wrapper has no `temporal_clause_names` row, and its `claim`/`hyperproperty` node has one `claim_names` row per `claim` occurrence, carrying the clause's name, `qualified_name` and the whole hyper declaration's `declaration_region`. A `temporal_clause_names` row whose `declaration` is a body wrapper refuses `invalid_package`/`invalid-value` at `/temporal_clause_names/{i}/declaration`. A `claim_names` row and a `temporal_clause_names` row with one `name` refuse `ambiguous_declaration`/`ambiguous-name` at `/claim_names/{i}/name`, even when their `declaration_region`s are equal. | Test (TC-2036) |
| FR-322-AC-467 | Over `type Digit = Int[0, 9];`, `synthesis Pick using p grammar Digit domain Digit satisfies { Pick * Pick = 49 };` is one `claim`/`synthesis_request` node whose path is `["Pick"]`, with one `declaration` occurrence, `semantic_type` the `scalar_type`/`boolean` node, and a body of exactly `grammar` and `domain` (both the `Digit` node), `candidate` (a `value`/`parameter` node named `Pick` at level `0` typed `Digit`), `objective` the empty aggregate, `satisfies` (the block's root) and `symmetry` `identity`; its `dependencies` are the three nodes `Digit`, the candidate and the block root, and one `claim_names` row names it `Pick`. With `minimize Pick` the `objective` binding is `direction` `minimize`, `expression` the candidate node and `text` `Pick`. A second declaration `Pick2` with the same grammar, domain and block is a second node. For plan synthesis `Reach` over `Config::ConfigVersion` with domain `Lengths`, `grammar` references the actual `ConfigVersion` `model`/`object_type` node, `domain` references the `Lengths` `bounded_domain`/`integer_range` node, and `candidate` references the `value`/`parameter` node named `Reach` at level `0`, whose `semantic_type` references the generated FR-800 plan-record type node; the reader admits the package and returns that same candidate and plan-record type reference, grammar, domain, objective and block. Retyping the plan candidate to the `ConfigVersion` grammar node refuses `invalid_package`/`invalid-value` at the `candidate` binding. | Test (TC-2037) |
| FR-322-AC-468 | Fed to the reader, each edit of `Pick`'s node refuses with the code at the locus stated: `domain` and `grammar` swapped in order, `invalid_semantic_graph` at the body; `symmetry` `lexicographic`, `invalid_package`/`invalid-value` at that literal; `direction` `least`, `invalid_package`/`invalid-value` at that literal; `grammar` referencing a `temporal`/`temporal_clause` node, `ill_typed`/`operator-ineligible` at the `grammar` binding; `candidate` named `Other`, `invalid_package`/`invalid-value` at the `candidate` binding; `satisfies` referencing an Integer-typed node, `ill_typed`/`non-boolean-root` at the `satisfies` binding; `domain` and the candidate retyped to the builtin `Integer`, `unsupported_projection`/`unbounded-extent` at the `domain` binding naming `Integer`; the `claim_names` row removed, `invalid_package`/`invalid-value` at `/claim_names`. | Test (TC-2037) |
| FR-322-AC-469 | Over FR-154-AC-51's package, the fields typed `Flag`, `Count`, `Name`, `Reading` and `Sample` have the element types `Boolean`, `Integer`, `String`, `Float64` and `Float32` with those natives' `scalar_type` nodes and no node of the value type, a value of `Count` and an `Integer` compare under `Integer` equality, and the fields typed `Memo`, `Ratio` and `Amount` have no type, so a read of `memo` refuses `ill_typed`/`operator-ineligible`; a tuple position typed `Ratio` refuses `invalid_model_binding`/`malformed-declaration` at the position as one typed `Rational` does; the field typed `Watch` is a `Clock` member by the Clock row, and a `reference` whose `target` is `Watch` is `Reference<Clock>`. | Test (TC-2048) |
| FR-322-AC-470 | During compile and temporal evaluation, the SHA-256 digest used for filament-observation package selection is absent from all written documents and files. A consumer digest is neither package identity nor version and never decides package sameness: two packages whose JSON values are equal member by member are the same package, and the reader's and the comparison's answers are unchanged when the consumer's digest is removed. | Test (TC-2050) |
| FR-322-AC-471 | In FR-640-AC-1's `Service` package, the `duration` reward's `function` node carries the `clause` binding `"reward"` and the `ModelOwner` of the operation member `Server/attempt`, and the owner join admits it; `Server::attempt`, which has no body, keeps its `operation_bodies` row `{"kind": "no_body"}` and the reader admits the package; the precondition clause functions read for `Server::attempt` hold no function whose `clause` is `reward`. Each mutation refuses `missing_declaration`/`missing-selection` at the clause function's `node_id`: the reward function owned by the object type `Server` instead of its operation member, and the same function owned by a field member of `Server`. The function with its `clause` binding rewritten to `"precondition"` is admitted by the owner join but refuses FR-640 reader rule 4 (`invalid_package`/`invalid-value` at the `reward` node's `/body/expression`), because a reward's expression is a `reward` clause function; with the binding rewritten to `"body"` it refuses `invalid_package`/`invalid-value` at `/operation_bodies/{i}/body` of `Server::attempt`'s row, because a `body` clause function gives the operation a body and the row says `no_body`; the `operation_bodies` carrier runs before FR-640's reader, so rule 4 is not reached and no `/body/expression` refusal is reported. | Test (TC-1563) |
| FR-322-AC-472 | Over `Service` with a second workload `Burst` and two claims both named `A`, written identically except that one is `under Steady` and the other `under Burst`, the producer emits two `probabilistic_claim` nodes whose paths differ only in the `scheduler` operand, each at ordinal 0, and two `probabilistic_claims` rows in the order of the `Steady` and `Burst` workload nodes' structural keys; the same rows reversed refuse `invalid_package`/`invalid-semantic-graph` at the second row (`PC-R7`'s rule). A `probabilistic_claim` node with an empty body refuses `invalid_package`/`invalid-value` at `/semantic_graph/nodes/{i}/body` (FR-640 reader rule 6), and so a producer cannot satisfy the reader with a name-only claim node. In a package of the same unit with only the claim `A` under `Steady` (so no other claim node shares its path), that node's path rewritten to hold `Burst`'s node in place of `Steady`'s, its body unchanged, is admitted, because a derived node's path is an identity label the reader does not compare with its body; the producer vectors of FR-640-AC-3 and FR-640-AC-8 therefore hold the identity rule. | Test (TC-1563) |
| FR-322-AC-473 | The requirement-record step runs between FR-640's reader and `checked_term_data`: it validates the path-condition table, both record-node forms, then rows. Existing AC-1's value-validity defect still refuses at its owner binding; a row/record defect in either record form refuses with FR-825's code and pointer. Record nodes are excluded from `claim_names`; a row naming either record node as a declaration refuses `invalid_package`/`invalid-value`. A package with both record kinds and valid rows is admitted, with the shared frame table used only by value-validity records. | Test (TC-2053) |
| FR-322-AC-474 | Over `Service` under `Steady`, two claims both named `A`, `probability >= 0.5 [always[0,2] holds(true)]` and the same with `0.6`, emit two `probabilistic_claim` nodes whose paths differ only in the FR-640 `bound` `value` segment (`"1/2"` and `"3/5"`), each at ordinal 0, and two `probabilistic_claims` rows with the `1/2` claim's first, by structural key; the same rows reversed refuse `invalid_package`/`invalid-semantic-graph` at the second row (`PC-R7`'s rule). With the second claim's threshold written `rational(2, 4)` instead, the two claims have equal bodies and one path, and take ordinals 0 (the claim written `0.5`) and 1 (the one written `rational(2, 4)`), by FSL FR-498's written-content ranking. A claim node whose `bound` `value` literal is spelled `2/4` refuses `invalid_package`/`invalid-value` at that literal's `value` ("Scalar literal values"), before FR-640's reader runs, so two spellings of one threshold can never stand as two bodies. | Test (TC-1563) |
| FR-322-AC-475 | Over FR-322-AC-399's package with a tuple `Trio` added (`p0` `Integer`, `p1` `ix://filament/native/Clock`, `p2` `Boolean`), a tuple `Ticks` whose only position `p0` is a clock, and a variant type `Mode` whose document declares the case `Zed` (`payloadType` `ix://filament/native/Clock`) before the case `Alpha` (no payload): the data part of `Slot` is one `Integer` at data index `0`, of `Trio` an `Integer` at data index `0` and a `Boolean` at data index `1`, and of `Ticks` the empty tuple; `filament.op.tuple.project` of `Trio` carries `position` `2`, has the `Boolean` node as its type and reads data index `1`, and one carrying `position` `1` in a value position refuses `invalid_timed_model`/`clock-read-outside-constraint`; the clock place of a field `t: Trio` has the path `field(t)`, `tuple(1)`; a postcondition that writes `self.t` with `4` at `p0`, `0 ms` at `p1` and `true` at `p2` writes a `tuple_value` with the two terms `4` and `true` and records a `clock_reset` of that place, and a `tuple_value` of `Trio` carrying the three terms `4`, `0 ms` and `true` refuses `ill_typed`/`type-mismatch` at that node. The data part of `Phase` has the members `Armed` and `Idle`, and that of `Mode` the members `Alpha` then `Zed` (ascending byte order, not declaration order), each of payload arity 0 and distinct; a `union_value` of `Mode` naming `Zed` with a payload term refuses `ill_typed`/`type-mismatch`. A record value type `Timer` with fields `x: Clock` and `n: Integer` has the data part of `n` alone, and a field `o: Option<Timer>` is an `Option` of that data part. Each data part is typed by its declaration node's type identity, and no node, type node or value type is added for a clock or a data part. The data consumer's refusals of a clock-shaped value are filament-semantic-value FR-133-AC-2's. | Test (TC-1361) |
| FR-322-AC-476 | Over TC-2054's `test/refunds` unit, the `value`/`parameter` node binding `secondApprover` in `NoteSame` (`pre NoteSame using v on R::Order::note { secondApprover = secondApprover }`, which checks under either presence) has as its `semantic_type` the `composite_type`/`option` node over the `composite_type`/`reference` node of `Staff`, and the node binding `firstApprover` has that reference node. Recompiling a unit that keeps only the `NoteSame` clause (`NoteBy` and `NoteVal` apply `present` and `value` and do not check over a required parameter), with only `secondApprover`'s presence changed to `required`, gives a `secondApprover` parameter node with another `node_id` and leaves the `node_id` of the `Order` model declaration node and of the `NoteSame` clause node unchanged; recompiling with `secondApprover` typed `OptStaff` and presence `required` gives the `secondApprover` parameter node the same `node_id` and `semantic_type` as the `optional` spelling. The `Desk` invariant's call `deref(self.order).note(self.staff)` is one `dispatch_call` with three operands, the third the `literal` of `value_kind` `none` typed by the option node, and the package has `semantic_graph` nodes (`node_id`, body, `dependencies`, `semantic_type`) and `checked_term_data` equal to those of the package from `deref(self.order).note(self.staff, absent)`, only the source regions (`declaration_region`, the call's `source_map` entries) differing; the reader admits both. A hand-edited package that drops the third operand from the call's body, from its `operand_rows` row and from its `node_id.path` operand segments, every reference to the call node following its new id, so that every wire, operand-row and path check still holds, refuses `ill_typed`/`operator-ineligible` at the call by FR-322-AC-31's argument-count rule. | Test (TC-2054) |
| FR-322-AC-478 | Over a domain package with value type `Soc` (`scalar` `decimal`, policy `(5, 2)`, `min` `"0"`, `max` `"1"`), `Price` (`scalar` `decimal`, policy `(10, 2)`, no bound), `Margin` (`(4, 1)`, `exclusiveMin` `"-1"`, `exclusiveMax` `"1"`), an alias `Rate` of `ix://filament/native/Decimal` carrying `(7, 4)`, `min` `"0.0001"` and `max` `"1"`, an alias `Half` of `Soc` carrying `max` `"0.5"`, and a field `fee` typed `ix://filament/native/Decimal` with the field policy `(6, 2)`: members typed `Soc`, `Price`, `Margin`, `Rate`, `Half` and `fee` have the types `Decimal[0, 100; 2, 2; exact]`, `Decimal[-9999999999, 9999999999; 2, 2; exact]`, `Decimal[-9, 9; 1, 1; exact]`, `Decimal[1, 10000; 4, 4; exact]`, `Decimal[0, 50; 2, 2; exact]` and `Decimal[-999999, 999999; 2, 2; exact]`. Each names the `bounded_domain`/`decimal_range` node over `scalar_type`/`decimal` with those coefficient bounds, `scale_min` and `scale_max` equal to the policy scale, and rounding `exact`. A `Soc` member and a source `Decimal[0, 100; 2, 2; exact]` annotation name the one node, and `Half` names a different node. The same holds as an operation parameter, an operation result, a tuple position and a variant case payload. A `target`-bound value type `Amount` of `ix://filament/native/Decimal` with no policy gives its member no type, as FR-322-AC-183 states. | Test (TC-2056) |
| FR-322-AC-480 | Step identity read carriers (FR-828). A package whose temporal clause holds `filament::protocol::delivery(Echo::Rcv)` twice is admitted with one `protocol`/`step_read` node: body `{term: "step-read", field: "delivery", target: <Rcv node id>}`, node id `{package, path: ["protocol", "step_read", "delivery", <Rcv node id>], ordinal: 0}`, `dependencies` `[<Rcv node id>]`, `semantic_type` the `composite_type`/`option` node over the `protocol`/`step_identity_type` node of kind `delivery`, and two `expression` occurrences; removing one occurrence leaves its node id unchanged. Changing the field to `message`, or the target to another receive node, changes the carrier node id, the package identity and the obligation identity of an item over the clause, and leaves the temporal clause's declared node id and the `protocol`/`protocol_clause` node id of `Echo` unchanged. | Test (TC-2068) |
| FR-322-AC-481 | Step identity read refusals. With AC-480's carrier: a target absent from the graph refuses `missing_declaration`/`missing-name` at `/body/target`; a `delivery` carrier whose target is a `send` node and an `effect` carrier whose target is a `receive` node refuse `ill_typed`/`operator-ineligible` at `/body/target`; a `delivery` carrier whose `semantic_type` is the option over the `message` identity type refuses `ill_typed`/`operator-ineligible` at `/semantic_type`; the carrier referenced from a `present` application that is reached from the clause formula through a `holds` application is admitted, and the same `present` application also reached from a `state`/`state_clause` body refuses `ill_typed`/`operator-ineligible` at its referencing term; `dependencies` `[]` refuses `invalid_semantic_graph` at `/dependencies`. `filament.op.step_identity.eq` over two `message` identity operands is admitted with result `boolean`; an integer ordering application and a `field` application over a `message` identity operand refuse `ill_typed`/`operator-ineligible`; `filament.op.structural.eq` over two `Option<Delivery>` operands is admitted. | Test (TC-2068) |
| FR-322-AC-482 | Identity type uses. `filament.op.step_identity.project` with member `index` over a `delivery`-typed capture reference is admitted with result `scalar_type`/`integer`, and with member `message` with the `message` identity type node; member `ordinal`, or operand 0 typed by the `message` identity type, refuses `ill_typed`/`operator-ineligible`; `filament.op.record.project` over a `delivery` operand refuses `ill_typed`/`operator-ineligible`. A capture typed `Option<Message>` is admitted; a model member, an operation parameter, a channel `carries` type and a `Set<Message>` element naming an identity type each refuse `ill_typed`/`operator-ineligible` at the naming member. Protocol `Fill` with `requires temporal Due;`, where `Due` holds `filament::protocol::delivery(Fill::Rcv)`, refuses `invalid_package`/`definition-cycle` at the requirement; the same `Due` required by a protocol `Drain` that it does not read is admitted. | Test (TC-2068) |
| FR-322-AC-483 | A `claim`/`probabilistic_claim` node whose body is FR-640's nine bindings, with a `form` of `kind` `probability` over a `compare` event whose `measure` is a `fraction` with a `weighting` of `kind` `none`, passes the V2 schema and the IR reader's body grammar check, and its weighting `kind` literal is at `/semantic_graph/nodes/{i}/body/members/5/value/members/1/value/members/1/value/members/3/value/members/0/value`, nineteen pointer steps below the package root; the generic Body production refuses that body, and the same body on a `verification_claim` node fails the schema. Each mutation of it fails the schema, and the IR reader refuses each `malformed_wire` at the offending term: that `kind` literal wrapped in one more aggregate (an aggregate inside five others), the `activation` `kind` binding's value replaced by a binding, and the measure's `predicate` replaced by an inline application. A claim body that is a Leaf passes the schema and the IR reader's grammar check, and the IR reader refuses it `invalid_package`/`invalid-value` at `/semantic_graph/nodes/{i}/body` by FR-640 rule 6, not `malformed_wire`. A reader that admits a claim body deeper than four aggregates below its own, or refuses one of FR-640's nine-binding bodies as `malformed_wire`, fails this criterion. | Test (TC-427, against the V2 schema and the IR reader) |
| FR-322-AC-485 | In every published positive package, each model declaration node (`model`/`object_type`, `relation`/`relationship`, `model`/`tuple_value_type`, `model`/`variant_type` and every other `ModelOwner`-owned `model` or `relation` node) has `occurrences` exactly `[{role: generated, ordinal: 0}]` and exactly one `source_map` entry with that key, whose `regions` equal the `regions` of the `generated` ordinal-zero entry of the `model_root` of its owner identity; in `positive-model-tuple-union.json` the tuple value types `Pair`, `Swap`, `Nest` and `Cell` and the variant types `Shape`, `Color` and `List` each carry the root's region `[0,1)` of `example`, and in `positive-all-families.json` the object type `Order` and the relationship `Order-order-Order` carry the root's region. The reader admits every such entry. The producer side, a `Phase` variant type and `Slot` tuple named only by `clock_place` `resolved_path` rows, is FSL FR-094's. | Test (TC-2085) |
| FR-322-AC-486 | Over `positive-model-tuple-union.json` (`model-tuple-union-vectors.json` wire cases, each schema-valid and with that one defect), the reader refuses `invalid_package`/`invalid-value`: at `/source_map` when the `Shape` variant type node has no `source_map` entry (`TW-29`, a model declaration node with no located occurrence); at `/source_map/3` when its occurrence and entry take the role `expression` (`TW-30`), the ordinal 1 (`TW-31`), or a region of their own, `[1048,1052)`, instead of the root's (`TW-32`); and at `/source_map/38` for a second entry of the node appended after every other entry (`TW-33`). Moving the root's entry and every model declaration node's entry together to `[5,9)` is admitted (`TW-34`), so the rule is equality with the selecting region, not a fixed value. | Test (TC-2085) |
| FR-322-AC-490 | `checked-term-data-vectors.json` carries `body_locations` vectors over the package of `function f(p: Float64[nearest-even], q: Float64[nearest-even], r: Float64[nearest-even]): Boolean pure { sqrt(p) <= sqrt(q) }` (`r` is declared and never read, so the two `#ieee_operand` `let`s bind at levels 3 and 4). BL-01, the positive package, holds one row per term of `f`'s body walk, each with origin `{kind: "function_body", function: <f's NodeRef>, name: "f", index: 0}`, the root composition at path `[]`, the first `sqrt` at `[0]` and the second at `[1]` (not `[1, 0]`, its position in the lowered body), written as `{up: 0, down: [0]}`, `{up: 1, down: [1]}`, `{up: 1, down: []}` for the root `and` and `{up: 0, down: []}` for each later composition term, and is admitted, the typed read returning the rebuilt paths. BL-02 is BL-01 with the second `sqrt`'s path `[0]`, written in its least form `{up: 0, down: []}`: it is admitted with node ids and `name` equal to BL-01's, and its typed read returns `[0]` for that row, because the reader keeps the captured path and never recomputes it. BL-03 is the package of `function h(p: Float64[nearest-even], q: Float64[nearest-even]): Boolean pure { (p + q) <= (p + q) }` (its two `#ieee_operand` `let`s bind at levels 2 and 3), whose one `+` application node is reached through both `#ieee_operand` `let`s: it is admitted with two rows for that node, one per lowered position, keyed to its `expression` occurrences 0 and 1 (the checker records one occurrence of the node per position) with `term_ordinal` 0 each and paths `[0]` and `[1]`, and refuses at `/checked_term_data/body_locations` with the occurrence-1 row removed, so a reader that walks `dependencies` or counts a node reached twice once fails it. Each refusal vector refuses `invalid_package`/`invalid-value` at the stated locus: BL-R1 removes the second `sqrt`'s row (`/checked_term_data/body_locations`); BL-R2 names a `value`/`parameter` node as a row's `application` (that row's `application`); BL-R3 sets the last row of the array to `name` `g` (that row's `name`); BL-R4 sets the last row of the array to `index` `1` (that row's `index`); BL-R5 names a `scalar_type` node as a row's `function` (that row's `function`); BL-R6 duplicates the last row with `term_ordinal` one higher (the added row's `application`). A `checked_term_data` object holding the four other arrays and no `body_locations` is `malformed_wire` at the carrier, and BL-01 with the whole carrier removed refuses at `/checked_term_data/body_locations`. The packages of BL-01 and BL-03 carry the `#ieee_operand` binder's `value`/`parameter` node, and each of their two `#ieee_operand` `let`s (nodes 18 and 19 of package `f`, 17 and 18 of package `h`) carries "The binder link": its binding term's `binder` names the `#ieee_operand` parameter node of its level, which is among the `let`'s `dependencies`, validate against the root V2 schema and are admitted; the same name on any other node (an `Identifier`, such as a refinement's `name`) and any other `#`-prefixed parameter name are `malformed_wire` (BL-S3, BL-S4). | Test (TC-2090) |
| FR-322-AC-491 | Named type arguments, producer. A unit declaring `type Small = Int[0, 4]` (its `SourceOwner` identity `I`) and a field `xs: Sequence<Int[0, 9]>[0, 4]` emits for `count<Small>(x in c.xs: x > 1)` a `filament.op.collection.count` application whose `type_argument` member is `{kind: "type_argument", declaration: <the Int[0, 4] node>, alias: {package: "I", node: "ix://I/Small"}}`, and for `count<Int[0, 4]>(x in c.xs: x > 1)` one whose member is `{kind: "type_argument", declaration: <the same node>}` with no `alias`; the two applications have two distinct `node_id`s and the one `Int[0, 4]` node. With `type Small = Tiny; type Tiny = Int[0, 4];` the `alias` is `ix://I/Small`. The same holds for `sum<Small>`, `fold<Small>`, `reduce<Small>` and `convert<Small>`; a population `count`, `sum` or `only` carries no `alias`; no emitted byte spells `ix://source/`. | Test (TC-2098) |
| FR-322-AC-492 | Named type arguments, reader. Each case of `type-argument-alias-vectors.json` has its outcome and locus: TA-01 and TA-02 admitted; TA-03 (an extra `name` member) and TA-04 (an `alias` on a `field` member) `malformed_wire` at the member's `alias`; TA-05 (`package` `acme/other`) `missing_declaration`/`missing-selection` at `.../member/alias/package`; TA-06 (`node` `Money`) and TA-07 (`node` `ix://source/example/Money`) `invalid_package`/`invalid-value` at `.../member/alias/node`; TA-08 (a `model_root` key naming no alias type) `missing_declaration`/`missing-name` at `.../member/alias/node`; TA-09 (one key on two members naming different nodes) `ill_typed`/`type-mismatch` at node 7's `.../member/alias`, naming nodes 5 and 7. Over a domain package declaring the alias `Small` with target `Int[0, 4]`, a `model_root` key for `Small` on a member whose `declaration` is the `Int[0, 9]` node refuses `ill_typed`/`type-mismatch` at `.../member/alias`. | Test (TC-2098) |
| FR-322-AC-493 | Named type arguments never change checking. The TA-01 package and the base package are both admitted and every application of each evaluates to the same value with the same charges; removing `alias` from every member of AC-491's package, or replacing each source key with an admitted source key that no other member carries, leaves every admission decision, every refusal of an otherwise defective variant (an operator-ineligible `result_type`, a `bound_is_member` mismatch) and every evaluated value unchanged. | Test (TC-2098) |
| FR-322-AC-494 | Body location names carry no check-time package. In the package of FSL FR-531-AC-40's unit (a precondition clause function of an operation of a source object type, the unit's `SourceOwner` identity `I`), every `body_locations` row of that clause function has a `name` beginning `ix://I/`, the name the checker gave the body with its check-time source-model package replaced by `I`; no row's `name` begins `ix://source/`; a declared function `f`'s rows keep `name` `f` (BL-01). | Test (TC-2090) |
| FR-322-AC-495 | Integer containment at a function result. In `integer-containment-vectors.json`, IC-01, the package of `function c1 using v(x: Int[0, 9]): Int[0, 10] pure { x }` (FSL FR-093-AC-4), whose `c1` node has `semantic_type` the `Int[0, 10]` node and whose `body` binding is a `reference` to `x`'s `value`/`parameter` node typed by the `Int[0, 9]` node, with no `convert` node in the graph, is admitted. | Test (TC-2099) |
| FR-322-AC-496 | IC-02, IC-01 with `c1`'s `semantic_type` the builtin `Integer` node and no `convert` node, is admitted. | Test (TC-2099) |
| FR-322-AC-497 | A result integer type that does not contain the root's is not widened. IC-03, IC-01 with `c1`'s `semantic_type` an `Int[0, 8]` node and no `convert` node, and IC-04, the package of a function with parameter `x: Integer` and result `Int[0, 10]` whose `body` binding references `x`'s parameter node with no `convert` node, each refuse `ill_typed`/`type-mismatch` at the function node. | Test (TC-2099) |
| FR-322-AC-498 | A call argument keeps the exact match. Over `function g using v(a: Int[0, 10]): Boolean pure { true }` and a caller parameter `x: Int[0, 9]`, IC-05, the call `g(x)` whose argument is one `filament.op.numeric.convert` application over `x` with member `type_argument` and `result_type` the `Int[0, 10]` node (FSpec FR-149), is admitted; IC-06, the same call with the argument the bare `reference` to `x`'s parameter node, and IC-07, IC-06 with `g`'s parameter `Int[0, 8]`, each refuse `ill_typed`/`operator-ineligible` at the `filament.op.function.call` application. | Test (TC-2099) |
| FR-322-AC-499 | Containment is not applied through a constructor. IC-08, the package of a function with parameter `x: Sequence<Int[0, 9]>[0, 3]` and result `Sequence<Int[0, 10]>[0, 3]` whose `body` binding references `x`'s parameter node with no `convert` node, refuses `ill_typed`/`type-mismatch` at the function node. | Test (TC-2099) |
| FR-322-AC-500 | Integer containment at control results. With parameters `c: Boolean` and `x: Int[0, 9]`, each of these is admitted with no `convert` node over `x`: IC-09, `if c then x else 10` as the body of a function of result `Int[0, 10]`, its `filament.op.control.if` application's `result_type` the `Int[0, 10]` node, its then-branch the `reference` to `x` and its else-branch the `filament.op.numeric.narrow` application over the literal `10` with member `type_argument` and `result_type` the `Int[0, 10]` node (FSL FR-093-AC-4); IC-10, a `case` over a union `U { A(Int[0, 9]), B(Int[0, 20]) }` whose arm bodies are the two binder reads, with result type the builtin `Integer` node (FR-146 "Case result type"); IC-11, `let y = x in y`, the `filament.op.control.let` application itself the node under test (no enclosing function node), its `result_type` the `Int[0, 10]` node and its body the `reference` to the binder `y`, an `Int[0, 9]` `value`/`parameter` node. IC-12, IC-09 with the literal `8` and the else-branch narrow's `type_argument` and `result_type`, the `if`'s `result_type` and the function's result all the `Int[0, 8]` node, so that only the then-branch fails, refuses `ill_typed`/`operator-ineligible` at the `if` application; IC-13, IC-10 with result type an `Int[0, 9]` node, refuses `ill_typed`/`operator-ineligible` at the `case` node. | Test (TC-2099) |
| FR-322-AC-502 | Both branches of an `if` are checked. With parameters `c: Boolean`, `x: Int[0, 9]`, `y: Int[5, 20]` and `w: Int[0, 1000]`: IC-16, `if c then 10 else x` as the body of a function of result `Int[0, 10]`, its then-branch the `filament.op.numeric.narrow` over the literal `10` to the `Int[0, 10]` node, its else-branch the `reference` to `x` and its `result_type` the `Int[0, 10]` node, is admitted; IC-17, `if c then x else y` as the body of a function of result `Int[0, 20]`, its `result_type` the `Int[0, 20]` node, the hull of its branches, which equals neither branch's type node, is admitted with no `convert` node; IC-18, IC-16 with the else-branch the `reference` to `w`, typed by the `Int[0, 1000]` node, and no `narrow` node over it, refuses `ill_typed`/`operator-ineligible` at the `if` application. | Test (TC-2099) |
| FR-322-AC-501 | Integer containment at an annotated `let`. Over `function g using v(a: Integer): Boolean pure { true }` and a parameter `x: Int[0, 1000]`, IC-14, the package of `let y: Integer = x in g(y)` (FSpec FR-149-AC-30), whose `let` binder `y` is a `value`/`parameter` node typed by the builtin `Integer` node bound to the `reference` to `x`, and whose call argument is the `reference` to `y`, with no `convert` node, is admitted; IC-15, IC-14 with `y` and `g`'s parameter typed by an `Int[0, 999]` node, so that only the binder fails, refuses `ill_typed`/`operator-ineligible` at the `let` application; (the reader finds the binder by its "The binder link" `binder`, so the refusal holds whether or not the body reads `y`); IC-19, IC-14 with `y` typed by the `Int[0, 1000]` node of its bound value, so that the call argument is a bare `Int[0, 1000]` term at the `Integer` parameter, refuses `ill_typed`/`operator-ineligible` at the `filament.op.function.call` application. IC-20, the package of `let r: Money = mint_taxed(receiver) in r`, the `filament.op.control.let` application itself the node under test (no enclosing function node), bound to a `filament.op.model.dispatch_call` of `mint_taxed` over a `Ledger` receiver parameter whose result is `TaxedMoney`, a record subtype of `Money`, and whose binder (a `value`/`parameter` node named `y`) is typed by the `Money` node, is admitted. | Test (TC-2099) |
| FR-322-AC-503 | Every `temporal_bindings` row keyed by a `temporal`/`temporal_clause` node carries `source_unit`, a `lock.sources` entry naming the unit that declares the clause, and every published positive fixture's clause row names `{"authority": "agent-ix", "identity": "example"}`. The same row without `source_unit` refuses `invalid_package`/`timed-node-reference` at `/temporal_bindings/{i}`; a compensation row (`CB-01`'s `k1`) with a `source_unit` added refuses the same at its row; a clause row whose `source_unit` is `{"authority": "agent-ix", "identity": "other"}`, no lock source, refuses `invalid_package`/`invalid-value` at `/temporal_bindings/{i}/source_unit` (`SU-04`), after the occurrence join and before the repeated-key check. | Test (TC-233, TC-1890) |
| FR-322-AC-504 | Over a selected timed document whose object type `Call` has a field `ts` typed by the record value type `Rec` with multiplicity `{1, 4, true, false}`, where `Rec` declares a data field `n: Integer` and a field `ys` typed `ix://filament/native/Clock` with multiplicity `{0, 3, true, false}`, the predicate `size(self.ts) >= 1 and size(self.ts[0].ys) >= 2` is admitted. `size(self.ts)` is an ordinary data read: `filament.op.collection.size` over the `field` application of `ts`, whose element holds data. `size(self.ts[0].ys)` is one `size_read` application of `filament.op.collection.size` with the arguments the `clock_place` template node of the element place of `ys`, path `ts`, `slot`, `ys`, `slot`, the owner term `self` and one slot term for the enclosing slot of `ts`, the Integer literal `0` (the element slot of `ys` takes none); its result type is the `integer_range` node `[0, 3]`, it reads no clock, and it is recorded as a data predicate of the timed model. A `field` application over `self.ts[0].ys` used as the operand of an ordinary `filament.op.collection.size` refuses `invalid_timed_model`/`clock-read-outside-constraint` at that application. | Test (TC-367) |
| FR-322-AC-505 | FR-322-AC-504's `size_read` with no slot term, or with two slot terms (a term added for the element slot of `ys`), refuses `ill_typed`/`operator-ineligible` at `/body/arguments`; with the slot term the Boolean literal `true` it refuses `ill_typed`/`type-mismatch` at `/body/arguments/2`. | Test (TC-367) |
| FR-322-AC-506 | In a plain clause `over (p: Pulse)` with origin activation, levels follow where a `seq` sits relative to a `let`. In the leaf `holds(let s = seq(i in 0 .. 2: i) in p.w >= 0)` the `seq` is the `let`'s value, typed without the `let` binder: `p` has `level` 0, the `seq` index `i` `level` 1, and `s` `level` 1 for the body. In the leaf `holds(let s = p.w in size(seq(i in 0 .. 2: i)) >= s)` the `seq` is in the `let` body: `p` has `level` 0, `s` `level` 1 and the `seq` index `i` `level` 2. | Test (TC-303) |
| FR-322-AC-507 | In a clause `over (p: Pulse)` activated `on each (q: Pulse) when (q.w > p.w)` with one capture `n: Int[0, 9] = q.w` and the leaf `holds(let xs = seq(i in 0 .. n: i) in true)`, `p` has `level` 0, the trigger `q` `level` 1 and the capture `n` `level` 2; the guard reads only levels 0 and 1, the capture initializer reads `q` at level 1, and the first leaf binder, the `seq` index `i`, has `level` 3, as does `xs`. | Test (TC-303) |
| FR-322-AC-508 | A hyperproperty body wrapper whose slot scope holds the two slots `slot_sv_sa` and `slot_sv_sb` (FR-402 "Wrapper slot scope") and whose leaf reaches a `let`, a `forall` quantifier, a `seq` application or a `fold` application is admitted with the first binder of that form at `level` 2 (a `fold` step's accumulator at 2 and its element at 3), and with no `operator-ineligible` refusal at the form; the same wrapper whose leaf reaches none of them is admitted. | Test (TC-303) |
| FR-322-AC-509 | One package holding `always[0,2] holds(p)` and `always[0,3] holds(p)` over the same `p` holds two `temporal`/`formula` nodes for the two `always` applications, with paths that differ in the interval operand after `filament.op.temporal.always` (`steps:0..2` and `steps:0..3`), so both may have `ordinal` 0; the one `holds(p)` node is shared. A timed `eventually[0, 21/2]` has the operand `time:[0..10.5]`, an unbounded `always` has none, and every published fixture and vector whose formula has a bounded operator carries the operand (`steps:0..3` in the seven fixtures, `steps:0..10`, `time:[0..10.5]` and `steps:0..2` in `hybrid-node-vectors.json`). | Test (TC-233) |
| FR-322-AC-510 | Body locations are relative and linear. In `checked-term-data-vectors.json`, BL-03's rows for the `+` node's occurrences 0 and 1 are `{up: 0, down: [0]}` and `{up: 1, down: [1]}` and its root `and` row `{up: 1, down: []}`; BL-R9, BL-01 with the second `sqrt` row's `up` set to `2` (the previous path `[0]` has one entry), refuses `invalid_package`/`invalid-value` at `/checked_term_data/body_locations/8/location/up`; BL-R10, BL-02 with that row written `{up: 1, down: [0]}`, which rebuilds the same path `[0]` with a larger `up` than its least form, refuses the same at the same member; BL-S5, a row location `{origin, path: []}` in the earlier form, and BL-S6, one with `up` and no `down`, are `malformed_wire` at the location. BL-D1, the package the vector's `deep_body` rule builds for `function d(x: Integer): Integer pure { x + x + ... + x }` with 100,000 `+` applications nested on the left, holds 100,000 rows whose `up` and `down` entries number at most 200,000 together, where whole paths would hold 4,999,950,000, and is admitted, the typed read returning for the `k`-th term of the walk the path of `k` zeros; BL-D2, the body `let x1 = x + 1 in let x2 = x1 + 1 in ... in x100000` of 100,000 nested `let`s, holds one row per `+` with `up` `1` and `down` `[1, 0]` after the first (`{up: 0, down: [0]}`), at most three entries per row, and is admitted with the `k`-th row's path `k` ones then a zero. | Test (TC-2090) |
| FR-322-AC-513 | Composite values preserve the body walk and compact canonicality. In `checked-term-data-vectors.json`, BL-04 references BL-01's body in both stored record fields `z`, then `a`; BL-05 references that body in both tuple positions 0, then 1. Both are admitted with eighteen rows: each application's first component visit pairs with occurrence 0, `term_ordinal` 0, and its second with occurrence 0, `term_ordinal` 1. In component `c` (0 or 1), the two `sqrt` paths are `[c, 0]` and `[c, 1]`, followed by composition paths `[c]`; the composite values have no rows. The first `sqrt` of component 1 follows the last composition of component 0, using `{up: 1, down: [1, 0]}` from `[0]`, never resetting the previous path. BL-R11 changes only BL-04's second `sqrt` row in component 0 to `{up: 2, down: [0, 1]}` instead of its least form `{up: 1, down: [1]}`, rebuilding the same path, and refuses `invalid_package`/`invalid-value` at `/checked_term_data/body_locations/16/location/up`. | Test |
| FR-322-AC-511 | Hyper clause source unit. A finite-domain hyper clause `Fast` over `t in Pulse bounded 2 forall trace a forall trace b` whose body holds a `duration` bound `5 ms` typed by `example`'s source `ms` node, declared in unit `example`, which declares `Time`, `s` and `ms`, under the timestamped-event profile with the role `t` bound to `{"kind": "timestamped_event", "timestamp_unit": "ms"}`, writes its `hyperproperty` node's `claim_names` row with `source_unit` `{"authority": "agent-ix", "identity": "example"}` and its two `temporal_bindings` rows with no `source_unit`, and the reader resolves `ms` in `example` and admits the package. Each refuses at the stated place: the row without `source_unit`, `invalid_package`/`timed-node-reference` at `/claim_names/{i}`; `source_unit` naming `agent-ix/other`, not a lock source, `invalid_package`/`invalid-value` at `/claim_names/{i}/source_unit`; a `source_unit` added to a state clause's `claim_names` row, `invalid_package`/`timed-node-reference` at that row; a `source_unit` added to one of the clause's `temporal_bindings` rows, `invalid_package`/`timed-node-reference` at that row; two occurrences of the node whose rows name `example` and `acme/orders`, `invalid_package`/`timed-node-reference` at the second row; and, with `Time`, `s` and `ms` declared only by `acme/orders`, `missing_declaration`/`missing-name` at the rows' `timestamp_unit`, the reader never resolving `ms` in another unit or from the source map. | Test (TC-1890) |
| FR-322-AC-512 | The `let` binder link. In IC-14, the `let` binding term carries `binder`, the `NodeRef` of `y`'s `value`/`parameter` node, which is among the application's `dependencies`, and the package is admitted. Each refuses `invalid_package`/`invalid-value` at the stated place: IC-14 with `binder` removed, at `/semantic_graph/nodes/{n}/body/arguments/0`; with `binder` naming a `value`/`parameter` node named `z`, at `.../arguments/0/binder`; with `binder` naming a node outside the application's `dependencies`, at the same member; with `binder` added to a binding of a node body aggregate, at that `binder`; and with the call argument retargeted to a second `value`/`parameter` node named `y` at the binder's level and another type, at that reference. IC-21, the package of `let y: Int[0, 999] = x in true` over `x: Int[0, 1000]`, whose binder the body never reads, refuses `ill_typed`/`operator-ineligible` at the `let` application, as IC-15 does. | Test (TC-2099) |
| FR-322-AC-514 | An admitted package for top-level `compose Sys` carries `declaration.qualified_name` `["Sys"]`, `node_id.path` `["Sys"]`, one declaration occurrence at ordinal 0 and one `claim_names` row with `name` `Sys`, `qualified_name` `["Sys"]` and the exact whole declaration region. Strict readback resolves bare `Sys` to that occurrence without source text or expression-origin names. Two compositions whose node-id order reverses their declaration-region source order retain source-order default selection by locked source-unit position and byte interval. Another correspondence form remains ineligible for declaration metadata and a claim-name row. | Test |
| FR-322-AC-515 | Mutate AC-514's otherwise admitted composition package independently: remove its naming row and omit `claim_names` when no other claim-bearing node remains; give the row a different `qualified_name` with matching last-segment `name`; change its declaration region to a larger containing interval; and introduce a distinct declaration with the same qualified name. The missing row/member refuses `invalid_package`/`invalid-value` at `/claim_names`; the differing path refuses the same at the row's `/qualified_name`; the larger interval refuses the same at its `/declaration_region`; the distinct duplicate name refuses `ambiguous_declaration`/`ambiguous-name` at the later row's `/qualified_name`. Existing source-map and declared-node path checks remain in force. | Test |
| FR-322-AC-516 | The optional top-level `protocol_correlation_occurrences` member (FR-831) sits beside `claim_names`, is closed to rows `{control, occurrence, canonical_index, alias, source_ordinal}` and is read last among the carriers, after every protocol node and the `checked_term_data` records. Its absence means the authored correlation provenance is unavailable, not empty; its presence is complete. It is outside every identity preimage and adds no node, node id, `source_map` entry, `checked_term_data` row or `protocol_locations` row, and it is not in the identity sidecar; a package that carries it differs in bytes from one that does not, so a whole-package byte comparison (for example FR-322-AC-473's golden comparison) is scoped to packages without it. The `protocol_locations` `related <k>` end sites and the source-map key are unchanged; the member's source context is the whole admitted `source_map` entry of the full key `(control, declaration, ordinal)` with all its regions, never the occurrence alone; a control carries no `owner`, so no owner coherence applies to a row; and a dependency control is read from its own package's member and entry. Its charges are made on the strict read's one `NativeJoinBudget` of filament-contract-ir FR-358 (FR-322 defines no budget counter; FR-831 takes the work and read-storage counters from FR-358), interleaved with a single row pass and a metered coverage pass, with no new limit field. | Test (TC-2113) |
| FR-322-AC-517 | TC-2037's shared-argument vectors admit equal normalized signatures, including optional `X` versus required `Option<X>`, without changing native argument-omission flags. Different normalized types give S3 `unsupported_construct`/`not-yet-implemented`, exit `21`, at the synthesis grammar name, no checked package or plan request; the existing diagnostic names the parameter and deterministic first conflicting operation pair and retains FR-272's declaration/profile context and the exact instantiated feature string defined above. | Test (TC-2037) |
| FR-322-AC-518 | FR-819-AC-1's tank generates the mode enum `[Fill, Drain]` in that order; hybrid step `operation` and state `mode` reference that exact enum, `index` is `Integer`, `arguments` is an empty record, and `before`/`after`/`initial`/`final` share the trajectory-local state type with `h` of its declared type. Hybrid `delay` and `elapsed` reference the exact builtin `scalar_type`/`rational` node used by `dwell_grid`; no invented time-unit node, receiver or native invocation ordinal is present. FR-819's universal trajectory semantics and FR-193 enclosure evidence represent initial-set and parameter uncertainty. | Test (TC-2037) |
| FR-322-AC-519 | Operations whose receivers are `Server` and `Worker` generate a receiver union with one payload case for each distinct `Reference<Server>` and `Reference<Worker>` type; an additional receiverless operation makes the field optional. Both receiver types remain supported. Operation/case mismatches or a receiver on the receiverless operation give FR-650's plan-substitution method failure (exit `30`, no outcome document), or reject the internal certificate's `closure` rule at the tampered entry. | Test (TC-2037, TC-1955) |
| FR-322-AC-520 | A `composition` item's component ids resolve against the component's graph. In a request-style document about `fixtures/positive-dependency-call.json` (package `example`) carrying `fixtures/positive-dependency-library.json` in `dependencies`, whose `composition` item's slot `0` derives from a guarantee whose `component` names the `components` entry `{name: "B", package: "test/predicates"}`, the `component-guarantee` key's `claim` node `{"package": "test/predicates", "path": ["composite_type", "set", {"node": 6}], "ordinal": 0}` rebuilds, against the library's graph, to the structural key of library node `8` (`Set<Lib::Point>`, operand row `[6]`) (`NI-25`), and an `interface-mismatch` counterexample whose `component` is `B` and whose `interface` is `{"package": "test/predicates", "path": ["composite_type", "reference", {"node": 14}], "ordinal": 0}` rebuilds to the key of library node `15` (`NI-26`). The NI-25 claim written with `{"node": 19}`, not below the library's 19 nodes, refuses `malformed_wire` at `/items/0/premises/0/key/claim/node/path/2/node` (`NI-27`). The NI-25 key whose guarantee `component` names no `components` entry, and the one whose subject identity carries a package other than `test/predicates`, each refuse `invalid_runtime_input`/`invalid-value` at `/items/0/premises/0/key`, before any range check (`NI-28`). `positive-dependency-call.json` with a `correspondence`/`component_composition` node appended at index `4` whose `guarantees[0].clause` is the node-held id of the library's `Int[0, 9]` (operand slot `0`, row `[0]` naming the importer's Integer node), which names no temporal clause node of `test/predicates`, refuses `missing_declaration`/`missing-name` at `/semantic_graph/nodes/4/body/guarantees/0/clause` (`NI-29`). No byte of any published fixture changes. | Test (TC-233; NI-25..NI-29) |
| FR-322-AC-521 | A `component_composition` node's operand row entry may be a dependency position. `fixtures/positive-dependency-call.json`, read with `fixtures/positive-dependency-library.json` supplied as its direct dependency `test/predicates` (19 nodes), with a `correspondence`/`component_composition` node appended at index `4` whose `guarantees[0].clause` and `dependencies` entry are `{"package": "test/predicates", "path": ["composite_type", "set", {"operand": 0}], "ordinal": 0}` and whose row is `[{"package": "test/predicates", "node": 6}]`, passes the V2 schema and the operand checks; the clause rebuilds to the structural key of library node `8` (`Set<Lib::Point>`), and no node of the importer's graph has that key or library node `6`'s (`NI-30`). A component clause whose operand the importer also holds is written with the importer's graph index and resolves by its rebuilt key to the component package's clause node: a library temporal clause over library node `0` (Integer), named with the row `[0]` (the importer's Integer node), is admitted with no `missing-name` refusal (`NI-37`). Each of these refuses `malformed_wire`, with no cause, at `/semantic_graph/operand_rows/4/0`: the entry's `package` `no/such-package` (`NI-31`); its `node` `19`, not below the library's 19 nodes (`NI-32`); and its `package` `other/lib`, a package the reader is supplied that no `lock.dependency_selections` entry names (`NI-40`). A dependency position in the row of node `3`, a `function` node, refuses at `/semantic_graph/operand_rows/3/0` (`NI-38`). With node `4`'s own `node_id` path extended by `{"operand": 0}`, which names the dependency position, it refuses `malformed_wire` at `/semantic_graph/nodes/4/node_id/path/2/operand` (`NI-33`), also when that position is out of range, because the slot precedes the row entry in canonical bytes (`NI-39`). The V2 schema refuses, as `malformed_wire`, the entry with an extra member (`NI-34`), the entry whose `node` is an object (`NI-35`), and the clause's slot written as the path segment `{"package": "test/predicates", "node": 6}` (`NI-36`). No byte of any published fixture changes. | Test (TC-233; NI-30..NI-40) |
| FR-322-AC-522 | For one expression node reached in two function bodies whose owners have declaration source-map order `a` then `b`, the package-wide owner walk assigns its expression occurrences 0 and 1 respectively; the second owner does not restart at 0. In one body, a Boolean parameter visited first as an expression and later read as an `if` guard has occurrences 0 and 1, so the guard occurrence is 1. Omitting a requirement record does not renumber either source occurrence. A termination measure is walked after its owner's body, so its visits take ordinals before the next owner's first visit. | Test (TC-2053) |
| FR-322-AC-523 | In `function sum(): Integer pure { 1 + 2 }`, the root `expression`/`binary` application uses `filament.op.integer.add`, operator `binary`, and the builtin Integer node as both its `result_type` and its own `semantic_type`. Its structural path ends with two equal operand-slot segments in order, each naming the Integer node: first the application's `result_type`, then the expression node's `semantic_type`. Both positions remain in the path even though the operand row holds the shared Integer node once; removing either occurrence or deduplicating the two path segments changes the identity. | Test (TC-233) |
| FR-322-AC-524 | Every schedulability row has exactly the five required members `declaration`, `occurrence`, `task_set`, `release_bindings` and `mode_switch_bindings`; a missing or extra row member, or a missing or extra release/mode-switch binding member, refuses `malformed_wire` at the exact row or member. | Test |
| FR-322-AC-525 | `task_set`, each release `task_name`, and each `operation_member` use the `Identifier` schema; a value outside that grammar refuses `malformed_wire` at its exact field. | Test |
| FR-322-AC-526 | Each `selected_model_identity` is a nonempty string; an empty or non-string value refuses `malformed_wire` at its exact field. | Test |
| FR-322-AC-527 | Each `operation_declaring_identity` is a well-formed structural `NodeRef` with exactly `package`, `path` and `ordinal`; an invalid or extra-member identity refuses `malformed_wire` at that field. | Test |
| FR-322-AC-528 | A `Ctl` row with no release or mode declarations retains `task_set: "Ctl"`, `release_bindings: []` and `mode_switch_bindings: []`; both empty arrays remain present in strict read and complete read/encode/read. | Test |
| FR-322-AC-529 | For `Ctl` with tasks `a` and `b`, selected model `acme/model`, and `release Ctl.a on M::go;`, the admitted row carries `task_set: "Ctl"` and exactly `{task_name: "a", selected_model_identity: "acme/model", operation_declaring_identity: {package: "acme/model", path: ["M"], ordinal: 0}, operation_member: "go"}` in `release_bindings`. The declaring identity is the selected model node `M`; it is not a synthetic operation node. | Test |
| FR-322-AC-530 | For `Ctl` with tasks `a` and `b`, selected model `acme/model`, and `mode Ctl hi on M::enter_hi;`, the admitted row carries exactly `{selected_model_identity: "acme/model", operation_declaring_identity: {package: "acme/model", path: ["M"], ordinal: 0}, operation_member: "enter_hi"}` in `mode_switch_bindings`, with no `task_name`; the declaring identity is the selected model node `M`. | Test |
| FR-322-AC-531 | A release whose `task_name` is not in the claim's task set refuses `invalid_package`/`invalid-value` at `/schedulability_claims/0/release_bindings/0/task_name` and exposes no admitted row or package. | Test |
| FR-322-AC-532 | A release or mode-switch binding whose `selected_model_identity` is not one of the package's selected timed models refuses `invalid_package`/`invalid-value` at its exact `/selected_model_identity` field and exposes no admitted row or package. | Test |
| FR-322-AC-533 | A release or mode-switch binding whose `operation_declaring_identity` does not resolve to the exact declaring model node in the named selected model refuses `invalid_package`/`invalid-value` at its exact `/operation_declaring_identity` field and exposes no admitted row or package. The identity denotes the declaring model node; a synthetic operation-path identity is not accepted. | Test |
| FR-322-AC-534 | A release or mode-switch binding whose `operation_member` is not an operation declared by its exact `operation_declaring_identity` in the selected model refuses `invalid_package`/`invalid-value` at its exact `/operation_member` field and exposes no admitted row or package. | Test |
| FR-322-AC-535 | Release rows sort by `(task_name, selected_model_identity, operation_declaring_identity, operation_member)` using the comparisons defined in “Schedulability claim carrier”; a descending release array refuses `invalid_package`/`invalid-value` at `/schedulability_claims/{i}/release_bindings/{j}`, where `j` is the first out-of-order row. | Test |
| FR-322-AC-536 | Mode-switch rows sort by `(selected_model_identity, operation_declaring_identity, operation_member)` using the comparisons defined in “Schedulability claim carrier”; a descending mode-switch array refuses `invalid_package`/`invalid-value` at `/schedulability_claims/{i}/mode_switch_bindings/{j}`, where `j` is the first out-of-order row. | Test |
| FR-322-AC-537 | When one shared schedulability node has claim occurrences 0 and 1, the package carries two rows keyed by those exact pairs and retains each row's task-set identity and binding arrays independently, even when the claim body is equal. | Test |
| FR-322-AC-538 | For an admitted `protocol_clause` with node-level `owner_model` target `M`, its dependencies contain `M` and its path is the exact `declaration.qualified_name` prefix followed by one final `{"operand": k}` segment whose ordinary operand-row entry is the local graph index resolving to `M`. Changing the edge to another valid model node `N` and replacing `M` by `N` in dependencies in canonical order, while the same path slot continues to resolve to `M`, refuses `invalid_package`/`stale-node-key` at `/semantic_graph/nodes/{i}/owner_model` with the clause as graph-node locus; the reader returns no package. Changing the edge, dependency and row target at slot `k` together to `N` admits, provided the ordinary owner checks pass. The reader does not derive any other protocol-clause path component from its body. | Test (TC-233) |
| FR-322-AC-539 | For a function whose body walk reaches an `option_value` node `O`, the reader follows `O`'s sole payload reference and continues the same pre-order walk through nested `option_value`, `record_value` and `tuple_value` nodes. In the admitted checked graph where `f`'s body reaches `O`, whose payload subtree reaches application `A` at child-index path `[0]`, the typed read returns `A`'s captured location and rebuilds path `[0]`; `O` itself receives no `body_locations` row. | Test (TC-2090) |
| FR-322-AC-540 | For the same admitted function body whose option payload subtree reaches application `A` at child-index path `[0]`, the producer emits exactly one `body_locations` row for each visited application term, paired with that term's application occurrence and `term_ordinal`; option-value nodes emit no row. Repeated visits to a shared application produce distinct rows for their walk visits. | Test (TC-2090) |
| FR-322-AC-541 | In a package whose function `f` body reaches option value `O`, and whose payload subtree reaches application `A` at `[0]`, the term/occurrence pairing and row cardinality are exact: each walk visit to `A` has one row keyed by its application occurrence and term ordinal, and no additional row is emitted for `O`. | Test (TC-2090) |
| FR-322-AC-542 | In the same package, removing the row for `A`'s visit refuses `invalid_package`/`invalid-value` at `/checked_term_data/body_locations`; the typed read returns no package. | Test (TC-2090) |
| FR-322-AC-543 | A direct or nested option value whose payload subtree contains no application term contributes no `body_locations` row. | Test (TC-2090) |
| FR-322-AC-544 | For a source-declared operation with exactly one authored precondition clause, labelled `L`, a source-route dispatch candidate with that effective precondition names in `effective_precondition` a local `function` node declared `[<type>, <operation>, "effective_precondition"]`, a node distinct from the authored clause function declared `[<type>, <operation>, "precondition", L]`. | Test (TC-2090) |
| FR-322-AC-545 | For a tuple `Pair` whose positions 0 and 1 are both `Integer`, `filament.op.tuple.project` nodes over the same tuple value have paths `["expression", "query", {"operand": 0}, "filament.op.tuple.project", {"operand": 1}, "0", "query", {"operand": 2}, {"operand": 2}]` and `["expression", "query", {"operand": 0}, "filament.op.tuple.project", {"operand": 1}, "1", "query", {"operand": 2}, {"operand": 2}]`, respectively, at equal package and ordinal. Slot 0 names the tuple value, slot 1 the declaring `Pair` node and slot 2 `Integer`; the paths differ at the canonical decimal position segment immediately after the declaring tuple node, despite equal result types. | Test |
| FR-322-AC-546 | For otherwise identical model field projections of `on` declared by `Switch`, with the same dereference operand and Boolean result, the `read_form: bare` and `read_form: explicit_deref` paths are `["expression", "query", {"operand": 0}, "filament.op.record.project", {"operand": 1}, "on", "bare", "query", {"operand": 2}, {"operand": 2}]` and `["expression", "query", {"operand": 0}, "filament.op.record.project", {"operand": 1}, "on", "explicit_deref", "query", {"operand": 2}, {"operand": 2}]`; the wire values appear after the field name. The record projection in `positive-state-transition.json` has `read_form: bare` and its path contains `bare`; an ordinary record projection without `read_form` omits that path segment. | Test |
| FR-322-AC-547 | For `filament.op.model.reaches` with reference operands at slots 0 and 1, relationship end `successor` declared by `R` at slot 2, population `P` at slot 3 and Boolean result `B` at slot 4, the path is `["expression", "reaches", {"operand": 0}, {"operand": 1}, "filament.op.model.reaches", {"operand": 2}, "successor", {"operand": 3}, "reaches", {"operand": 4}, {"operand": 4}]`. The `destination_type` member remains in the wire member and is returned verbatim but adds no path segment whether its node resolves in the graph or not; the optional `population` segment remains after the end name. | Test |
| FR-322-AC-548 | In `positive-state-transition.json`, the `state`/`transition` node path is `["state", "transition", "anchor", {"operand": 8}, "subject", {"operand": 10}, "inputs", {"operand": 7}, "pre", {"operand": 11}, "post", {"operand": 12}, "filament.op.state.transition", "filament.protocol.finite-global/v1", "transition", "state_transition", {"operand": 4}]`: the five binding names and operands precede operation identity, selected profile definition, member operator, operator and one `result_type` operand. There is no additional `semantic_type` segment for a `state`/`transition` node. | Test |
| FR-322-AC-549 | A `record_value` node whose sole value edge targets itself is a body-walk-only cycle. Even if the node has `recursion_group: "G"`, admission refuses `invalid_semantic_graph`, with no cause, in the graph-shape step at `/semantic_graph/nodes/{i}` for that node, and returns no package. | Test |
| FR-322-AC-550 | A two-node body-walk-only cycle in one `recursion_group: "G"`, where a `tuple_value` node's element targets an `option_value` node and that option's payload targets the tuple, refuses `invalid_semantic_graph`, with no cause, in the graph-shape step at `/semantic_graph/nodes/{i}` for the lower-`node_id` cycle member, and returns no package. | Test |
| FR-322-AC-553 | A `correspondence`/`model_correspondence` body has `term: "model_correspondence"`, a nonempty `literal_types` table of distinct `NodeRef` objects in ascending encoded-NodeRef byte order, and `members` with exactly `type_ref` and `value` fields. Every `type_ref` is in range, every table entry is used, and each member's literal value is validated against the exact type named by its table entry; the kind of a member's value is the kind of the type its `type_ref` names. The V2 schema admits the positive compact body and refuses the old aggregate body that repeats `type` on each literal, a missing or extra body/member field, and a duplicate table entry. A strict reader refuses a non-canonically ordered or unused table entry, an out-of-range reference, and a value inconsistent with its resolved type. | Test |
| FR-322-AC-554 | The checked-package V2 schema admits a Boolean `clock_predicate` expression with one required nonempty `parts` aggregate, each part beginning with one `predicate` binding whose value is a reference term and followed by one or more bare reference terms. | Test (TC-1767-CP-01; TC-353-PF-29) |
| FR-322-AC-555 | The V2 schema refuses an empty `parts` aggregate, an empty part, a missing or duplicate `predicate` binding, a bare or nested predicate term, a part with no constraint reference, a nested constraint aggregate and extra fields; the schema qualification test does not resolve reference targets. | Test (TC-1767-CP-04; TC-353-PF-31) |
| FR-322-AC-556 | The producer normalizes clock-constraint quantities and emits constraints and DNF parts in structural-key order; the later FSL reader refuses noncanonical wire order. Equivalent units and source order produce one body and identity, while different comparisons or bounds change expression and dependent claim identities. | Test (TC-1767-CP-02..CP-03; FSL reader route) |
| FR-322-AC-557 | The closed `UseSemanticLocation`, `UseLocationRoot`, `UseLocationSlot` and `UseLocation` schema definitions admit the published `use_locations` row and all eleven slot shapes in UL-S01..S11. They refuse unknown slots, missing/wrong slot coordinates, extra fields, absent visit/region, a claim role for the row's expression occurrence and the old whole-path location; UL-S12..S29 state the exact structural cases. Canonical wide path ordinals remain strings; existing source occurrence ordinal range is unchanged. | Test |
| FR-322-AC-558 | UL-P01's formula visits and shared nested expression slots preserve their explicitly captured descending occurrence order [1,0] and selected regions; UL-P02 preserves two reaches of one application/occurrence with visit and term ordinals [0,1]. No occurrence rank, distinct-node rank, source order, text equality or first/last occurrence supplies an association. | Test |
| FR-322-AC-559 | UL-P03 and UL-P04 cover every admitted slot kind and root join, including aggregate threshold, probabilistic formula event/activation guard, behaviours hyper ownership through a shared body wrapper, both domains' match conjuncts and a finite hyper Boolean body. Formula coordinates count all wire-preorder visits before dedup; absent components create no slot, and callee functions keep their existing body rows. | Test |
| FR-322-AC-560 | Every UL-R01..R18 construction refuses at its stated member/array locus with `invalid_package` and its stated cause; root, occurrence, selected region, visit and row-order checks precede the final missing-visit coverage check. Missing whole `use_locations` or `checked_term_data` never permits covered visits without facts. No refusal returns an admitted package. | Test |
| FR-322-AC-561 | UL-P05 returns the explicitly selected source-map region even when the occurrence has several regions. UL-P06 keeps its changed captured source-relative path with unchanged wire visits, ids, occurrence and region; UL-R14/R15 reject excessive/nonleast deltas. Each root's previous path begins empty; record/tuple/option component visits never reset it. Existing body-location origins and paths remain unchanged. | Test |
| FR-322-AC-562 | UL-W01..W03 exercise deep and shared DAG use walks, exact finite-work boundary denial, decimal/path/storage charges before allocation, lending only the current full path, and drop/restart without package mutation. Exhaustion reports attempted work and the first uncharged locus without a partial package/view; an active-path cycle refuses `invalid_semantic_graph` at its first repeated node in root/walk order. | Test |
| FR-322-AC-563 | Checked-package V2 has no independent `relation`/`membership` node: the schema refuses that node form as `malformed_wire` at `/semantic_graph/nodes/0` in schema stage (TW-35); population member types are domain declarations, while current `Membership{P, k}` and `AnyMembership{P}` are runtime model-state locations. | Test (TC-233) |
| FR-322-AC-564 | UL-O-P01 preserves the authored Q1/Q2 and derived conjunction's contributing claim-name rows and regions, while consuming roots cover only each declaration's own node. UL-O-P02 retains every actual claim occurrence of equal authored declarations sharing an own node. UL-O-P03 proves eligibility is per declaration/claim row when one node is an own node for one declaration and a contributing node for another; neither node-wide exclusion nor least-claim selection loses a root. All genuine row regions and visit/term ordinals are unchanged. | Test |
| FR-322-AC-565 | UL-O-R01..R06 preserve strict admission: a known non-own root is invalid at root/declaration, an unknown named ordinal at root/occurrence, a bad selected region at region, and missing authored coverage at /checked_term_data/use_locations. A supplied contributing row is refused before final missing coverage even when both defects occur. Earlier own-declaration ambiguity retains its claim-name refusal. No positive is obtained by deleting derived name rows, widening declaration regions or manufacturing source associations. | Test |
| FR-322-AC-566 | UL-O-F01 requests a known derived contributing root from an admitted package with a present channel and receives typed missing_root after paid setup, while exact authored roots lend their own rows. UL-O-P04/F02 distinguish an absent channel's existing unavailable outcome from a present empty channel's eligible empty cursor and a non-own root's missing_root. Work denial and paid prefixes remain governed by AC-562; no factory or admission path substitutes a name/rank guess or resets a caller allowance. | Test |
| FR-322-AC-567 | Native-source coverage contains only operation identities and node forms mapped from complete-V1 source by an FSpec source requirement. It excludes the intentionally no-producer forms listed in "Native source production scope" and `state`/`snapshot`; those exclusions do not alter package-reader conformance and do not block full qualification. Adding a source mapping makes its form coverage-required. | Inspection (FR-339; FR-350) |
| FR-322-AC-568 | A scoped `families` guard for `forall(e in self.us: e.x < 5 ms or e.x > 7 ms)` over unbounded `us`, with one authenticated domain, selector binder and two child parts, is schema-valid and admitted; its meaning admits the valuation `[3 ms, 9 ms]`, unlike two flat atomic `each` parts. `some` has the same per-slot union and existential outer reduction; empty domains give true for `each` and false for `some`. A predicate-only child within that scope and a recursively nested family are admitted without inferring or discarding the original domain. | Test |
| FR-322-AC-569 | A family whose binder or scoped read names another selector collection or same-typed distinct owner refuses `invalid_package`/`timed-node-reference` at the first bad reference target, after independently ill-typed domain arguments have failed their earlier typed checks; so do a wrong domain node, a free binder, a duplicate binder and a reversed binder prefix. A nested domain `self.groups[i].us` requires exactly `[i,j]`; `[j]` with a predicate-only child refuses that code/cause at the family's `binders` value's `members` array. Empty `families`, empty family `binders`, empty family `parts`, unknown or reordered family members, a child-local `binders` or atomic `quantifier`, a part combining `families` with either local binding, and a top-level predicate-only part fail the schema as `malformed_wire`. A top-level `predicate` plus `families` part with no own constraint is admitted. Child constraints retain exact operation-anchor, root membership and structural-order checks. | Test |
| FR-322-AC-570 | Every existing bounded guard row without `families` retains byte-identical canonical encoding, member and operand order, occurrence rows and node ids; existing atomic `each`/`some` rows continue to satisfy AC-479 and AC-484. Changing a scoped family's domain, binders, quantifier, predicate, constraint or nesting changes its guard identity according to "Scoped guard families", including changing a nested family under child 0 from `each` to `some` independently beneath either of two outer families. Child-local atomic layouts are excluded, so they have no recursive identity encoding. Generic `SemanticTerm` and `clock_predicate` schemas still refuse the new guard-only carrier. | Test |
| FR-322-AC-662 | The existing source-map entry's closed `temporal_intervals` pairs and the `temporal_interval` consuming slot retain every authored temporal interval's exact original region, selected whole-operator association and source-arena ordinal. Formula rows continue to name whole operators. Original source/embedding resolution and producer source verification establish the captured fact; strict bytes admission checks the explicit map/use joins without source-text reconstruction. | Test |
| FR-322-AC-663 | TC-2090's UL-I-P01 bytes-only punctual case lends exactly the authored `[2 ms, 2 ms]` region, distinct from its operator and declaration, and yields the source route's Unsupported/PunctualInterval locus. UL-I-P02 retains BoundedWindow horizon 2 and supplied timed-trace semantics. | Test |
| FR-322-AC-664 | UL-I-P03/P04 retain distinct equal declarations, equal intervals at different formula visits, repeated reaches, original-source embedded offsets and captured source-arena ordinals. First unsupported punctual selection follows those ordinals even when graph, visit, row and region orders differ. Written intervals normalized to an unbounded operator retain their authored association. | Test |
| FR-322-AC-665 | Each UL-I-R construction refuses with its stated existing typed code/cause/pointer, before unsupported classification and without a package or partial interval fact. The selected member-map join rejects whole-operator substitution; coordinated structurally consistent edits remain subject to the producer's source-faithfulness boundary. No inference or default region supplies an absent fact. | Test |
| FR-322-AC-666 | UL-I-W01 prepays interval capture/publication, strict admission and typed lending on their respective original caller work/storage owners. Exact allowance succeeds; one short reports the first unpaid native locus and original provider outcome without a partial fact. Paid setup is retained, a denied cursor fuses and dropping/retrying preserves the package; no fresh default ledger, interval quota or refunded prefix is introduced. | Test |
| FR-322-AC-667 | An admitted induction declaration is retained as the typed relation/induction node of "Induction declarations", preserving its property, base, step and order references through canonical writing and strict reading. Malformed role bindings, mismatched identity operands, wrong function kinds or incompatible domain/arity/order-result signatures refuse invalid_semantic_graph at its body. The reader charges the original work and storage allowance before work or allocation and publishes no partial induction on exhaustion. | Test |
| FR-322-AC-661 | The producer emits FR-640-AC-16's mixed-profile package with both selected definitions as `temporal_profile` lock selections and with the exact infinite-trace `DefinitionRef` as canonical material of `Claim` itself, participating in its canonical structural reference semantics independently of `Other`'s event-position definition. Canonical visitation visits the selected reference, the typed read exposes it and emission retains it as part of `Claim`; a sidecar or external lookup keyed only by claim node identity fails this criterion. Neither lock order nor claim order changes which definition belongs to which claim. A lock containing the two definitions without that canonical per-claim contribution does not supply a readable LongRun selection. | Test |
| FR-322-AC-659 | A `value`/`map_value` node names an admitted map type and carries an ordered aggregate of two-term entry aggregates (key, value); each literal or reference has the corresponding declared type, its dependency list is exactly the unique node-id-ascending referenced-target set, and its structural path carries the map type and referenced targets in entry order. Empty map values are admitted. The reader refuses an entry with a non-aggregate body, other than two terms, a key/value term whose literal `type` or target `semantic_type` differs from the map type, a wrong dependency set, or a path disagreement at the map-value node; body walks visit referenced keys then values in entry order and omit the map container as a term. | Test (TC-2091) |
| FR-322-AC-660 | The V2 schema requires each `component_composition` body to carry `composition_profile`, either null or a closed DefinitionRef. A source composition selecting `filament.composition.guarantee-powerset/v1` carries that exact ref in the body and one matching lock `profile_selections` row with role `composition_profile`; the reader admits it. A missing member or malformed ref is `malformed_wire`; a non-null body ref without exactly one equal lock row of that role refuses `invalid_package`/`operation-law-unselected` at the body member. Existing node-index vectors carry explicit null when no profile is selected. | Test (TC-233, TC-985) |
| FR-322-AC-668 | Every compensation and await application body carries exactly one closed `temporal_profile` `DefinitionRef`, under event-position, fixed-sample, timestamped-event, infinite-trace and timed alike; its operation still has exactly one `protocol_profile` law and its arguments keep their original positions. The old body without the member, `null`, a non-object, a missing child or an extra child refuses `malformed_wire` at `/semantic_graph/nodes/{n}/body/temporal_profile`; a non-string or empty `authority` or `identity` refuses at that child. The member on another application refuses `malformed_wire` at that body; a duplicate copy on a temporal row refuses `malformed_wire` at the row. | Test |
| FR-322-AC-669 | Before deciding one control's row coverage, its complete body reference matches exactly one `temporal_profile`-role lock row. A reference to an unselected profile, a selected label with an unselected authority, or two equal matching lock rows refuses `invalid_package`/`operation-law-unselected` at `/semantic_graph/nodes/{n}/body/temporal_profile`; a lock with no temporal-role selection instead preserves FR-464-AC-11's `missing_declaration`/`missing-selection` at the node. A matching reference with a label outside FR-250 refuses `unknown_profile`/`unsupported-selection` at the member. These refusals precede that control's missing or forbidden row. | Test |
| FR-322-AC-670 | Two timestamped-event compensations on `line-clock` beside an infinite-trace temporal clause on `model-steps` carry the timestamped definition in each compensation body and the infinite-trace definition in the clause law. With both exact references selected, both lock orders admit the same control references and clock rows. The corresponding await construction behaves identically. Neither first-selection order nor a global count of clock-configured definitions decides a control's profile. | Test |
| FR-322-AC-671 | With both timestamped-event and infinite-trace definitions selected, in either lock order: a compensation or await whose body selects the infinite-trace definition and has no row admits; a control whose body selects the timestamped-event definition but lacks its required row refuses CB-03's `invalid_package`/`timed-node-reference` at its `/semantic_graph/nodes/{n}/body`; a row keyed by the infinite-trace control refuses that code and cause at `/temporal_bindings/{i}/clock/kind`. Existing CB-08 control bodies now carry their selected reference while `temporal_bindings` stays absent. Coverage follows each authenticated control reference, not another clause's selection. | Test |
| FR-322-AC-672 | After coverage, a control row with a name differing from its own control's clock text refuses CB-05's `invalid_package`/`timed-node-reference` at `/temporal_bindings/{i}/clock_name`, before CB-06's kind mismatch at `/temporal_bindings/{i}/clock/kind`. A timestamped-event row whose control selects the event-position definition is a kind mismatch; one whose control selects infinite-trace is the forbidden-row coverage refusal of AC-671 at the same kind pointer. An unselected control reference wins before either row comparison, and a clock-name mismatch under a clock-configured profile wins before a simultaneous kind mismatch. | Test |
| FR-322-AC-673 | Let A and B be two lock `temporal_profile` selections whose `definition.identity` is `filament.temporal.timestamped-event.finite-window/v1` and whose non-empty authorities differ. Two controls may name A and B respectively, each with its own timestamped-event row, in either lock order; admission and typed lending preserve each full authority/identity pair. Replacing only one body's authority with an unselected one refuses AC-669. Changing a body's reference from A to selected B changes its canonical body and package value even though the native interpretation and row configuration kind agree; no row copy or profile-kind enum replaces that identity. | Test |
| FR-322-AC-674 | A protocol application whose sole `protocol_profile` operation law names B, with lock selections of that role A then B or B then A, resolves B by the full reference in both orders. An unrelated selection of that role does not change its envelope, member checks or temporal fairness interpretation. No matching selection preserves `invalid_package`/`operation-law-unselected`; a temporal-role operation law still refuses as FR-464 states. The control's separate body `temporal_profile` does not replace or add an operation law. | Test |
| FR-322-AC-675 | Governing-profile capture, strict authentication, coverage and typed lending use their original caller work/storage owners. Selection visits, comparisons and retained-reference allocations are paid before work or storage; exact allowance admits, one short reports the first unpaid native locus and original outcome without publishing a partial profile reference or row; an already admitted package retains its facts. No fresh profile budget or refunded prefix is introduced. | Test |
| FR-322-AC-676 | A covered occurrence with no finite bounds carries an admitted empty `bounds` group. Missing carrier, array, group and finite row give their specified refusals. Substituting a population outside the exact authority set, duplicating a population, or linking a valid node whose type or maximum differs from the entry's own authority refuses at the offending entry. Two distinct eligible populations may have the same type and maximum. Reversing their complete rows still admits and the typed read returns the supplied order; the evaluator still reports the smallest exceeded `DeclarationKey`. The source/package controls keep the checker-authored bounds order independently of FR-825 record order and, when labels sort opposite to declaration keys and both bounds are exceeded, select the same smaller key on both routes. | Test |
| FR-322-AC-677 | The required census accounts for every admitted population of a standalone temporal clause or a state constraint at its exact occurrence and distinguishes finite from unbounded declarations. Deleting a population from the census, deleting the census group, or removing a required bound link while keeping its finite declaration refuses. Changing a census declaration to unbounded in every occurrence and removing its links admits when all other joins hold, recording a different package contract. An invariant and a constraint with equal conditions have separate bound groups and authority. The constraint has no FR-825 requirement record. | Test |
| FR-322-AC-682 | For a state constraint anchored at `Base`, declare four populations: one over `Base`, one over its subtype `Child`, a mixed population over `EarlierUnrelated` and sibling `Other`, and one over `EarlierUnrelated` alone. Give the first two populations maximum one and leave the other two unbounded. In the mixed population, `EarlierUnrelated` has the smallest original member identity and only `Other` covers a concrete type `Both` that conforms to `Base`. For a condition with no population reads, the admitted census has exactly the two finite populations and the mixed population, with their original model and population identities and maxima in declaration-key order. Omitting any of the three refuses at the applicable `domains` list. The `bounds` list is empty. When the admitted condition also walks or names the population over `EarlierUnrelated` alone, the census includes it once under the same ordering rule and the `bounds` list remains empty. | Test |
| FR-322-AC-683 | The state-constraint bound-link vector below admits an anchor-only finite entry without a link and a condition-read finite entry with a link. It refuses an extra anchor-only link, a missing condition-read link, and conflicting maxima for the same original population pair at the specified member or list. | Test |
| FR-322-AC-678 | With distinct emitting-unit and selected-model identities, all admitted executable candidate body and guard handles receive their checker name, including a body with no terms. The typed read gives the selected body or guard's original location, and base and override produce different results. Deleting all term rows of a body or guard with terms refuses at `/checked_term_data/body_locations` and names the handle and its independently stored name. Wrong handles, swapped names, extra rows and duplicate term keys refuse. A foreign body reaches an emitting-package application twice and shares it with another function. All three visits require distinct rows and retain their owners' ranks and paths. A dependency listed beside that edge and a reference to an application with a third package key each contribute no visit to that body. Removing an eligible visit refuses even with the excluded dependencies present. | Test |
| FR-322-AC-679 | In the two-variable `Braking` model, the source and package reads return the same node, role, ordinal and construct region for each rational-zero use in `Moving`'s invariant and rate of `a`, the guard and first reset value of its sole authored transition, and `Stopped`'s invariant and both rates. The ordinals are distinct within each construct and increase in the listed slot order. | Test |
| FR-322-AC-680 | Remove the highest-ordinal rational-zero occurrence of that `Braking` package from both the node's occurrences and the source map. With the remaining occurrence keys still valid, the selected hybrid read refuses with `hybrid-occurrence-count` for the rational-zero node in `Stopped`, expected three and observed two. | Test |
| FR-322-AC-681 | In that `Braking` package, exchange the first `Moving` mode zero's occurrence ordinal with the last `Stopped` mode zero's ordinal in the source map and restore canonical row order. The node's occurrence set and the two regions' row counts are equal to the original package's. The selected read associates `Moving`'s invariant zero with the ordinal previously used for its rate of `a`. | Test |
| FR-322-AC-684 | Two checked function bodies reference one local protocol at distinct source occurrences of the same carrier. A third body reaches that carrier with occurrence ordinals 0, 1 and 0, the first and last through one shared subgraph. Each body lends its original captured visits in order, with full function handle, carrier, expression occurrence, term ordinal and semantic path. A body whose visits use occurrence ordinals 1 then 0 also lends them in that order. An authored expression slot lends a row for each visit under its own root and visit ordinals. Recompiling with one reference bound to a different conforming local protocol changes that binding's selected target and the checked package content identity. Both bindings satisfy AC-66. | Test |
| FR-322-AC-685 | Removing an eligible carrier visit refuses at the applicable `body_locations` or `use_locations` array. A row naming the wrong reached carrier refuses at its `application` member. If two rows of one carrier name distinct expression occurrences and both carry rank zero, the later row `i` in canonical array order refuses at `/checked_term_data/body_locations/{i}/term_ordinal`. A gap refuses at the first nonconsecutive rank in owner and walk order. At typed selection, substituting another expression ordinal of the same carrier, another term ordinal of the same expression occurrence, or another owning body, root or visit refuses without issuing a target. | Test |
| FR-322-AC-686 | An admitted dependency's callee uses one shared protocol carrier at two genuine expression occurrences. The checked call lends both visits from the exact callee body in that dependency instance, each with its own occurrence and term ordinal. Selecting either visit returns its local target. Swapping the two visit selections or substituting a different dependency instance with an equal carrier, function key or target key refuses the original selection. A carrier with a missing local target in its own graph still refuses at `/semantic_graph/nodes/{n}/body/target` under AC-66, even when another selected dependency carries the target key. | Test |
| FR-322-AC-687 | The source-object identity join retains a query's `result` without an operation anchor when its body row records `no_body` or `operation_bodies` is absent. An unknown or non-type node in a data result, a type or presence that contradicts the exact same-operation signature, and explicit `null` for that operation when its signature has a return each refuse at the identity entry's `result` member, including when the body carrier is absent. A present result entry also refuses there when the same-operation signature confirms there is no return. | Test |
| FR-322-AC-688 | Over a `Map<Text[0, 8; nfc], Text[0, 12; nfd]>[0, 2]`, the checked `size` application admits its Integer-family `type_argument` result and has no leaves. The checked `contains` application admits the original bounded key type as operand 1, has a Boolean result and has one `nfc` text leaf at the empty path. Substituting a probe of `Text[0, 12; nfc]` or a probe typed by the value node refuses `ill_typed`/`operator-ineligible` at `/body/arguments/1`. Removing the text leaf refuses `invalid_package`/`operation-law-missing` at `/body/operation/leaves`, and changing its mode value to `nfd` refuses `invalid_package`/`operation-mode-type-mismatch` at `/body/operation/leaves/0/mode/value`. A map in a `collection_kind` operand, such as operand 0 of `filament.op.collection.remove_one`, refuses `ill_typed`/`operator-ineligible` at that argument. | Test |


### FR-322-AC-683

Use two state-constraint occurrences with the same anchor in one selected
model, with first and later determined by census group order. The
populations `AnchorOnly` and `Read` both overlap that anchor.
The first occurrence's condition names `Read` in an `allInstances` read.
The later occurrence's condition has no population reads. Both occurrences
include both populations in `domains` with maximum `"1"`. Only the first
occurrence has a canonical bound link for `Read` with maximum `"1"`. All
other joins are valid. Apply each variant independently to that package.

- The baseline admits. The census retains both finite maxima for the first
  occurrence. The evaluator's bound list for that occurrence contains only
  `Read`.
- Adding a canonical link for `AnchorOnly` with maximum `"1"` to the first
  occurrence refuses `invalid_package`/`invalid-value` at the added link's
  `population` member.
- Removing the link for `Read` while keeping its finite census entry refuses
  `invalid_package`/`invalid-value` at the first occurrence's `bounds` list.
- Changing the later `AnchorOnly` census entry to `"2"` or `null` refuses
  `invalid_package`/`invalid-value` at that entry's `maximum`. Independently,
  replacing the first occurrence's `Read` link with a valid bound node whose
  maximum is `"2"` refuses the same code and cause at the link's `bound`.

### FR-322-AC-467

The plan-synthesis case uses the admitted `example/config-version` domain
package and this complete source unit; `Lengths` is the declared finite
length domain, and the constant goal keeps the negative case independent
of candidate field-projection typing:

```fsl
language "ix:native" edition "1-draft";
profile p = "filament.model.complete/v1";
model Config = "example/config-version";
type Lengths = Int[0, 3];
synthesis Reach using p grammar Config::ConfigVersion domain Lengths
  satisfies { true };
```

Its objective is the empty aggregate and its block root has Boolean type.
Read-back preserves the exact candidate reference and its referenced
`composite_type`/`record` plan type, including the FR-800 field schema and
the ordinary generated-record identity, ownership and source-map rules of
"Plan-record type" above. It does not substitute a record with the same
display name or field list. TC-2037 constructs the wrong-grammar-type
candidate with valid structural keys and references so the expected defect
is the synthesis reader's candidate-type check.

### FR-322-AC-513

BL-06 (`shared_parents`) is also admitted. Its graph holds exactly one
`expression`/`binary` application of `filament.op.integer.sub` to the inline
Integer literals `0` and `1` (node 1). Two distinct `value`/`record_value`
parents (nodes 3 and 4, the same path at node ordinals 0 and 1) each hold
field `n` referencing that application. Tuple value node 6 references those
parents in positions 0 and 1; function `f` (node 7) references that tuple as
its body. The shared application's occurrence is
`{ordinal: 2, role: "expression"}`, with its matching `source_map` entry.
The first and second visits through the distinct parents pair with that
occurrence's rows of `term_ordinal` 0 and 1, in that order. Their rebuilt
paths are `[0, 0]` and `[1, 0]`, encoded canonically as
`{up: 0, down: [0, 0]}` then `{up: 2, down: [1, 0]}`. No row belongs to a
record or tuple value. Counting the shared application only once, walking
parents in reverse order or resetting the previous path between parents
fails these row-pairing and path assertions.

### FR-322-AC-554

The checked-package V2 schema admits a Boolean `clock_predicate` expression
body with exactly one required `parts` binding whose value is a nonempty
aggregate. Each nonempty part begins with one `predicate` binding whose value
is a reference term, followed by one or more bare reference terms.

Verification: Test (TC-1767-CP-01; TC-353-PF-29).

### FR-322-AC-555

The V2 schema refuses an empty `parts` aggregate, an empty part, a missing or
duplicate `predicate` binding, a bare or nested predicate term, a part with no
constraint reference, a nested constraint aggregate and extra fields. This
repository's qualification test covers these closed-shape refusals; it does
not resolve reference targets.

Verification: Test (TC-1767-CP-04; TC-353-PF-31).

### FR-322-AC-556

The producer normalizes clock-constraint quantities into the model's
canonical unit and emits constraints by structural key and DNF parts by their
structural key. The semantic reader refuses noncanonical constraint order at
`/semantic_graph/nodes/{i}/body/members/0/value/members/{p}/members/{c}` and
noncanonical part order at
`/semantic_graph/nodes/{i}/body/members/0/value/members/{p}`, both
`invalid_semantic_graph` with no cause at the first descending member.
Equivalent quantities (`1 s` and `1000 ms`) and reversed source order produce
one `clock_predicate` body and id; different comparisons or bounds produce
different expression ids. This structural identity and strict-reader rule
belongs to the later FSL reader qualification route.

Verification: Test (TC-1767-CP-02..CP-03; FSL reader route).

## Dependencies

- [interface_004](./interface_004-checked-package.md) owns the operation boundary.
- FR-132 owns the behavior that produces or consumes this value.
- [FR-468](../../functional/analysis/FR-468-certify-per-step-refinement-obligations.md)
  owns the per-step proof obligations a refinement owner's `generated`
  occurrences number.
- [FR-195](../../functional/ir-proof/FR-195-lower-complete-contract-ir.md)
  consumes this boundary for exact Contract IR lowering.
- [FR-201](../foundation/FR-201-canonical-identity-domain.md) owns comparison of
  the distinct identity domains.
- [FR-154](../../functional/type-model/FR-154-admit-domain-package-model.md)
  owns domain package admission, and
  [FR-150](../../functional/type-model/FR-150-preserve-model-normalization-provenance.md)
  owns the effective view a model-owned member resolves in.
- [FR-610](../../functional/type-model/FR-610-declare-object-types-in-native-source.md)
  owns the meaning of a native `object` declaration, its member types and the
  identity rows "Source-declared object types" reads.
- [FR-153](../../functional/type-model/FR-153-query-closed-model-environments.md)
  owns the population binding a population reference names, and FSL FR-391
  the state-clause population name that lowers to it.

## Status

Accepted complete-V1 boundary value contract.

## References

- Tickets: Linear STD-613, STD-614, STD-615, STD-620 and STD-623 (the shared
  checked-term-data carrier for equality decisions, protocol semantic locations,
  dispatch candidate tables and probabilistic claim identities).
- Tickets: Linear QSL-290, QSL-638 (the node `owner` member), QSL-659 (record-valued model fields) and
  QSL-692 (settled derived type forms for StateModel lowering).
