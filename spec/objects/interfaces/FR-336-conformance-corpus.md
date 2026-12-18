---
id: FR-336
title: "Independent complete-V1 conformance corpus"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/interface_019
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-311
    type: references
  - target: ix://agent-ix/filament-contract-ir/FR-018
    type: references
  - target: ix://agent-ix/filament-contract-codegen/FR-005
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-350
    type: references
  - target: ix://agent-ix/filament-specification/FR-323
    type: references
  - target: ix://agent-ix/filament-specification/FR-660
    type: references
  - target: ix://agent-ix/filament-specification/FR-522
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-567
    type: references
  - target: ix://agent-ix/filament-specification/FR-520
    type: references
  - target: ix://agent-ix/filament-specification/FR-425
    type: references
  - target: ix://agent-ix/filament-specification/FR-433
    type: references
  - target: ix://agent-ix/filament-specification/FR-368
    type: references
---

# FR-336: Independent complete-V1 conformance corpus

## Description

When the complete-V1 conformance corpus is published or executed, the producer SHALL use the immutable ConformanceCorpus contract below rather than an untyped map, display string or implementation-local structure.

The closed Draft 2020-12 schema and its example fixture are published in
[conformance-corpus-v1](../../../proposals/conformance-corpus-v1/README.md).
The schema's `$id` is `urn:filament:conformance-corpus:v2`.

## Corpus members

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| contract_version | String | 1..1 | exactly `filament.conformance-corpus/v2` |
| vectors | CorpusVector | 1..many | ordered; every vector names one primary capability |
| results | QualificationResult | 0..many | prior outcomes only; consumers preserve these rows |
| coverage | CorpusCoverage | 1..1 | primary capability inventory and rollups |

- `contract_version` — exactly `filament.conformance-corpus/v2`.
- `vectors` — an ordered array of vectors. Each vector has `id`,
  `capability_id`, `class`, `subject`, `applicability`, `input` and
  `expected`. `input.files` lists source, model, operation-input, call,
  object-context, population, replay-request or bytes files by `kind` and path relative to
  the corpus root. Consumer requirements assign meanings to these file kinds;
  they do not add members to the corpus vector or to their existing request
  wires. `expected.disposition` is
  either `value` or `refusal` and is the vector's independently authored
  oracle: `value` carries the operation's
  typed JSON result; `refusal` carries `code` and `cause`, with optional
  operation-defined `details`.
- `class` — exactly one of `positive`, `lower-boundary`, `upper-boundary`,
  `just-outside`, `refusal`, `incomplete` or `metamorphic`. A metamorphic
  vector names the vector it mutates in `mutation_of`. The classes `positive` and
  `refusal` are required for every capability with a `coverage.primary` entry;
  no schema member declares them, and the other classes are required where
  applicable (FR-311).
- `subject` — the `consumer_type` and operation the vector exercises.
  The consumer type is one of `language`, `runtime`, `monitor`,
  `analyzer/backend`, `tool` or `consuming-system`.
- `applicability` — each `coverage.primary` capability entry lists its
  required `consumer_types` and `semantic_profiles`; each vector lists the
  `consumer_types` to which it applies. Its `subject.consumer_type` SHALL
  appear in the vector's applicability.
- `results` — prior subject/run/vector outcomes (`passed`, `failed`,
  `unsupported` or `unexecuted`) and artifact references. A consumer
  executing the corpus SHALL NOT rewrite this member.
- `coverage` — `primary` contains exactly one capability entry for each
  inventory capability; `criteria_rollups` and `consumer_rollups` provide
  the criterion and consumer views. Each vector SHALL name a capability
  from `coverage.primary`.

The `kind` vocabulary of `input.files` is `source`, `model`, `input`, `call`,
`object-context`, `population`, `replay-request` and `bytes`. A consumer
interprets only the file kinds assigned to its subject by its own requirement.
The following test-harness files are owned by corpus-v1. They are adapters to
existing typed operations, not product request formats. A consumer's
requirement states the field mapping to its existing typed API.

### Tagged input value

The closed tagged input-value union reuses the tagged Boolean, Integer and
Reference values used in typed corpus results, and adds a harness-only named
Population reference:

| Tag | Closed fields | Meaning |
| --- | --- | --- |
| `boolean` | `kind`, `value` | `value` is a JSON boolean. |
| `integer` | `kind`, `decimal` | `decimal` is FR-038's canonical signed decimal integer string. |
| `reference` | `kind`, `universe`, `type`, `object_identity` | Reuses FR-100's canonical typed Reference form: `universe` and `type` are node ids `{package, path, ordinal}` (FR-322); `object_identity` is nonempty UTF-8. |
| `population` | `kind`, `name` | Harness-only reference to the `population` member's declaration identity in this vector's `population` file. It is resolved by that consumer's adapter after population admission; the file does not carry or mint a `PopulationId`. |

Every tag is a closed object; no other tag or member is admitted. The JSON
Schema publishes these forms as `$defs.InputValue`.

### Call input file

A `call` file is a closed JSON object matching `$defs.CallInput` in the
published schema:

| Field | Type | Constraint |
| --- | --- | --- |
| `function` | String | Existing function identity spelling assigned by the consumer requirement. |
| `arguments` | Array | Each item is one `$defs.InputValue`. Items are positional: item at zero-based index `i` supplies the function's declared parameter at index `i`. |
| `accounting` | Object | Required; any subset of the eleven `filament.value.accounting/v2` counter names, each a canonical nonnegative decimal string. The adapter parses it as `u64` before constructing the call; an omitted counter uses its operation's existing default. |

No other call-file field is admitted. The consumer resolves the declared
parameter names from the selected function signature, pairs each item with the
parameter at the same zero-based index, and maps each pair and limit onto the
existing typed Call API; it does not add a product call wire. If an item has
no corresponding declared parameter, the consumer reports an input-adapter
refusal rather than dropping or reassigning it. A shorter array remains a
prefix call and the typed operation settles the unbound declared parameters.

### Accounting identity of expected stops

Calls and expected stops use the single
`filament.value.accounting/v2` schedule. The corpus format does not select an
accounting policy, and consumers do not infer one from missing members. A
stop comparison uses the schedule's event descriptor and public stop record;
the prior accounting format string is unknown and cannot be used as a
fallback.

### Population file

A `population` file is a `filament.state.snapshot/v1` document as defined by
FSL FR-106. Its `populations` array and each population's `objects` array
retain their authored order. An object fixture's name is its existing `key`;
its `fields` use FR-106's closed tagged value grammar. A call input value
tagged `population` names exactly one `populations[*].population` declaration
identity in that file. The consumer admits the snapshot and resolves that
name to the admitted binding's opaque `PopulationId`. The harness file and
tagged name never mint, decode or substitute a PopulationId. This is the
corpus harness's Population encoding; native-run/1 has no Population argument
wire encoding (FSL FR-100).

### Replay request file

A `replay-request` file is a closed JSON adapter document matching
`$defs.ReplayRequest`. It is corpus-owned, not a product wire. The product
`native-replay/1` request file of the `replay` command (FR-715) carries the
same member mapping as its `request` member, so one encoding of the replay
request serves both; the corpus file itself stays corpus-owned, and its
schema is not a product schema. Its top-level
members map one-to-one to the corresponding `ReplayRequestWire` fields in the
consuming requirement. Member values use FR-323 `NativeRuntimeEnvelope`
shapes for replay source, target and result; all other nested typed values use
the corpus-owned structural encoding below. A structural object has exactly
one member per Rust field, uses that field's `snake_case` spelling and refuses
unknown members. Integers and limit values are canonical decimal strings.
Every Rust enum is a closed object tagged by `kind`, with the Rust variant's
`snake_case` name and exactly that variant's fields. Arrays retain vector
order; object maps retain their string keys.

#### Top-level field mapping

| JSON member | Rust field and value mapping |
| --- | --- |
| `accounting_policy` | `ReplayRequestWire.accounting_policy`: required fixed identity `filament.value.accounting/v2`, binding the request to the sole accounting contract, not a selector. |
| `profile_selections` | `ReplayRequestWire.profile_selections`: ordered `ProfileSelection` objects `{profile, value}`. |
| `invocation` | `ReplayRequestWire.invocation`: present only when `replay_target.members` selects `function`, where it is the actual invocation `DocumentRef`, exactly `{authority, identity, revision_namespace, revision}` as FR-012 defines it; it maps unchanged to FR-323's product `replay.invocation`. It SHALL equal `source.invocation`, which independently selects the invocation represented by the source arm. Neither value is inferred from another request field. Function requests require both references; `frame_operation` and `state_clause` requests omit both and the closed adapter refuses either on those arms. |
| `observation` | `ReplayRequestWire.observation`: present only when `replay_target.members` selects `function`, where it is the caller-selected FR-207 `ObservationIdentity` `{authority, identity}` for the observation selected as the replay source; it maps unchanged to FR-323's product `replay.observation`, is compared with the independently resolved selected observation identity, and is never inferred from `invocation`, `request_id` or another request field. Function requests require it; `frame_operation` and `state_clause` requests omit it and the closed adapter refuses it on those arms. |
| `package` | `ReplayRequestWire.package`: the whole proved checked-package document (`urn:filament:checked-package:v3`, `contract_version` the constant `filament.checked-package/v3`); the wire's package name is `package.name`, its sources are `package.lock.sources` and its refinement internals are `package.lock.refinement_internals`. |
| `dependencies` | `ReplayRequestWire.dependencies`: ordered `DependencyEntryWire` objects, the schema's `$defs.DependencyEntry`: the closed top-level `{identity, sources}` entries plus an optional `refinement_internals` (a non-empty list of the checked-package `RefinementInternal` rows, the dependency lock's value; absent is the empty list), each source an `{authority, identity}` `SourceRef`. |
| `replay_target` | `ReplayRequestWire.replay_target`: FR-323 target members under `members`, plus request fields `arguments`, `occurrence_key` and `over`. |
| `source` | `ReplayRequestWire.source`: the FR-323 `ReplaySource`, one `witness` or `input` arm. For a function target that arm carries the source-selected four-label `invocation` `DocumentRef`; it is provenance metadata and does not supply or replace the transcript or assignments. It maps unchanged to the product `replay.source.invocation`. Non-function targets omit it. |
| `obligation_identity` | `ReplayRequestWire.obligation_identity`: the structural obligation identity `{node_id, model, ordinal}` ([FR-201](../foundation/FR-201-canonical-identity-domain.md)); the required `model` member is `null` for no owning model or the non-empty owning-model identity string. |
| `backend` | `ReplayRequestWire.backend`: FR-323 backend identity string, unchanged. |
| `state_environment` | `ReplayRequestWire.state_environment`: ordered `[name, value]` string pairs, preserving the stored tuple order. |
| `accounting_limits` | `ReplayRequestWire.accounting_limits`: complete FR-255 `ScalarLimits` with all eleven required members; every numeric member is an unsigned decimal string, including the explicit `projection_bytes` limit. |
| `stage_limits` | `ReplayRequestWire.stage_limits`: string-keyed map of FR-255 setting names to unsigned decimal strings. |
| `supplied_limits` | `ReplayRequestWire.supplied_limits`: `null` or complete FR-323 `limits.supplied` object `{admission_work_units, conversion_work_units, numeric_magnitude_bits}`. |
| `object_environment` | `ReplayRequestWire.object_environment`: `null` or FR-106 reference `{identity}`; identity is the closed two-member `{authority, identity}`, the FR-001 labels. |
| `declared_domains` | `ReplayRequestWire.declared_domains`: ordered `DeclaredDomain` objects as specified below. |
| `byte_provision` | `ReplayRequestWire.byte_provision`: ordered `$defs.ReplayProvisionPath` rows `{authority, identity, bytes_path}`; all three members are required. The adapter reads each referenced sibling file as raw bytes and constructs `(authority, identity, bytes)`. |

The corpus adapter SHALL map `obligation_identity.model: null` to the existing
typed obligation identity's absent owning model (`None`). It SHALL map a
non-empty string to the present owning-model identity (`Some`), preserving
that string exactly. The member remains required: omission, an empty string
or any other JSON type is refused. In particular, the adapter SHALL NOT infer
a model from the package, selected function, dependency or another identity.
This is a corpus encoding of the existing optional owning-model component;
it does not change the FR-071 replay request or its product wire.

#### FR-323 replay source and target

`source` is the closed FR-323 `ReplaySource` subset:
`{"kind":"witness","transcript":STRING,"invocation":REF}` or
`{"kind":"input","assignments":[...],"invocation":REF}` for a function
target, where `REF` is exactly `{authority, identity, revision_namespace,
revision}`. A frame-operation or state-clause target uses the same closed
Witness/Input arm without `invocation`. The source reference independently
identifies the invocation represented by its transcript or assignments; it is
not derived from their contents and does not supply or replace them. A witness
transcript is the admitted, trimmed assertion-block transcript; decoded values
are not stored beside it. An input assignment is keyed by parameter node id,
never by position: `{"parameter": NODE_ID, "value": VALUE}`. `NODE_ID` is a node id
`{package, path, ordinal}` (FR-322). Every node id of a corpus document (a
replay `parameter` key, an `occurrence_key` or `obligation_identity`
`node_id`, a `DomainKey` node, a `reference`'s `universe` and `type`) has the
checked-package `NodeId` shape: the corpus schema's `$defs.NodeId` is
`urn:filament:checked-package:v3#/$defs/NodeId`, so a path segment is a string or
an index segment `{"node": i}` and never a nested node id. Every such id is
document-held (FR-322 "Operand index segments"): an operand slot
`{"operand": k}`, which the shared shape admits, is misplaced there and
refuses `malformed_wire` at its `operand` member. A corpus document
holds no semantic graph, so each index segment of a corpus node id resolves
against the `semantic_graph.nodes` of the checked package the document is
about, written as a document-held id of that package (FR-322 "Operand index
segments"): for a replay request, the checked package of its top-level
`package` member (`ReplayRequestWire.package`), never a `dependencies` entry;
for any other corpus vector, the checked package its `input` compiles to. A
node id's own `package` member names the node's owner and selects no graph: an
imported node's id resolves against the importing package's graph, where the
imported node sits. `VALUE` uses the structural `WitnessValue` tagged union
below because replay assignments may contain complete-V1 values beyond the
corpus call `InputValue` forms. No other replay-source arm is admitted by
this adapter.

`replay_target.members` is exactly one FR-323 target member: `function` with
its FR-323 `QualifiedName`,
`frame_operation` with `{object, operation}`, or `state_clause` with a
qualified name. Absent target members are omitted, never null. The containing
`replay_target` object has exactly `members`, `arguments`, `occurrence_key`
and `over`. `arguments` is boolean; `occurrence_key` is null or the FR-322
`{node_id, role, ordinal}` key with decimal-string ordinal; `over` is null or
`{population, key}`. FR-323's target validity rules still apply, including
the function-only occurrence key and the frame/state-clause absence rules.

The expected replay value is the FR-323 result envelope, a closed
`{"results":[RESULT]}` with exactly one result for this request's one
obligation. `RESULT` uses FR-323's typed result disposition and the matching
FR-072 replay-result arm. It is compared as a typed result, never rendered
debug text. It remains an independently authored expected value and is never
copied from actual replay.

#### Structural nested types

| Rust type | Closed structural fields |
| --- | --- |
| `ProfileSelection` | `{profile, value}`; both strings. |
| `DependencyEntryWire` | `{identity, sources}` plus the optional `refinement_internals`; identity string and source entries use the FR-323 shapes. |
| `ScalarLimits` | `integer_bits`, `decimal_digits`, `scale_expansion`, `text_input_bytes`, `text_scalars`, `normalized_scalars`, `unit_edges`, `value_occurrences`, `work_units`, `result_units`, `projection_bytes`; each is an unsigned decimal string. |
| `RequestTargetWire` | `{members, arguments, occurrence_key, over}` as described above. |
| `ReplayOverBinding` | `{population, key}`, both strings. |
| `DeclaredDomain` | `{domain, kind, bound}`; `domain` is tagged `node` `{node, path}` or `population` `{member_type, ordinal}`, `kind` is null or tagged `DomainKind`, and `bound` uses `FiniteBound`. |
| `DomainKind` | tagged variants `collection`, `population`, `integer`, `recursive`, `loop`, `infinite_trace` or `quantity`; each has only its `kind` tag. |
| `FiniteBound` | tagged `cardinality` `{maximum}`, `integer_range` `{lower, upper}`, `depth` `{maximum}` or `variants` `{members}`; integral values are decimal strings and arrays preserve order. |
| `WitnessValue` | closed tagged variants `boolean(value)`, `integer(decimal)`, `exact_integer(decimal)`, `enum(declaration, member)`, `text(value)`, `uuid(value)`, `timestamp(decimal)`, `string(value)`, `rational(numerator, denominator)`, `decimal(coefficient, scale)`, `float32(bits)`, `float64(bits)`, `quantity(magnitude, unit)`, `reference(universe, object_type, identity)`, `option(value)`, `record(declaration, fields)`, `tuple(declaration, components)`, `union(declaration, member, components)`, `sequence(elements)`, `ordered_set(elements)`, `set(elements)`, and `bag(elements)`. `option.value` is null or another `WitnessValue`; record fields are ordered `{name, slot}` objects whose slot is tagged `present(value)`, `absent` or `null`; quantity magnitude is tagged `rational(numerator, denominator)` or `decimal(coefficient, scale)`. |
| `StateEnvironment` | ordered `[name, value]` pairs of strings, matching its stored tuples. |

Arbitrary byte
vectors use lowercase hexadecimal; signed integers use canonical signed
decimal strings and unsigned integers use canonical unsigned decimal strings.
All object and enum forms are closed. `$defs.ReplayRequest` and its referenced
structural definitions publish these rules in the JSON Schema.

Each adapter `byte_provision` row is exactly
`{authority, identity, bytes_path}`. `authority` and `identity` are the exact
source identity pair used for the provided bytes, as in FR-322 `lock.sources`;
neither field is inferred from the package, path, or another source entry. Both
are required and non-empty. Omitting `authority` is a schema refusal; it has no
default or fallback. `bytes_path` is relative to the
vector directory and SHALL resolve to exactly one `kind: bytes` path listed in the same vector. It SHALL be
nonempty, relative and contain no parent traversal. The adapter reads raw
bytes and supplies those bytes for the row's `{authority, identity}` key. The path is not
added to the typed product request.

For a function-target Witness/Input replay, the adapter SHALL supply the
invocation and pre-snapshot artifacts used by
[FR-197's source-observation resolution](../../functional/ir-proof/FR-197-replay-backend-counterexamples.md#function-source-observation-selection)
through these same `byte_provision` rows and listed `kind: bytes` files.
Each row's authority/identity pair SHALL equal the document's own declared
pair. The invocation document's existing `pre.identity` reference selects
the snapshot independently of top-level `observation`; neither file order
nor `bytes_path` supplies identity. These are the existing
`filament.state.invocation/v1` and `filament.state.snapshot/v1` forms;
no corpus input kind, source-arm member, request member or document field
is added. Their identities have two labels and authenticate no revision
labels; the adapter still compares the four-label invocation references
unchanged. The native boundary SHALL apply the same binding and conflict
checks to direct document provisions and corpus byte provisions. Source
resolution failures at product pointer `/replay/observation` map to
`/observation` in the corpus adapter, with the same code/cause; identity
content conflicts retain the FR-004 diagnosis. The corpus adapter SHALL NOT
construct a source observation from the request's `observation` member.

### Separate retained-frame replay request

A retained frame request SHALL use the separate closed document
`{"format":"native-frame-replay/2","accounting_identity":"filament.value.accounting/v2","request":R,"envelope":E}`. All four
members are required. The fixed `accounting_identity` names the single value
accounting contract; it does not select or negotiate accounting. The corpus publishes this shape as
`$defs.FrameReplayRequest`; the product frame entry uses the same mapping.
The corpus schema admits only `native-frame-replay/2`: it refuses
`native-frame-replay/1` and `native-replay/1` format values for this frame
request. It SHALL NOT widen the generic `native-replay/1` function entry.
Schema admission SHALL NOT run a backend or establish replay validity; the
Driver's retained-frame intake owns semantic association and dispatch.
R is the existing `$defs.ReplayRequest` mapping, restricted to:

```json
{"members":{"frame_operation":{"object":"Config.ConfigVersion","operation":"attemptUpdate"}},"arguments":false,"occurrence_key":null,"over":null}
```

The example is R's `replay_target`, not the whole R. Its four members are
required; `object` and `operation` retain the FR-323 qualified-name and
identifier domains. Function-only `invocation` and `observation` keys are
absent. E's target has only the `frame_operation` member. The false/null/null
sentinels do not introduce function arguments or a request occurrence.

E SHALL encode the existing typed
`WitnessPacket<FrameCounterexample>` for reconstruction as
`WitnessEnvelope<FrameCounterexample>` (FSL FR-070/FR-116), not a second
envelope contract. Its exactly eleven required members are:

| Member | Existing typed value mapping |
| --- | --- |
| `obligation_identity` | The existing structural obligation identity, including its explicit nullable owning model. |
| `occurrence_key` | The existing structural occurrence key. |
| `clause_node` | The selected frame's FR-322 document-held NodeId. |
| `replay_target` | Exactly `{frame_operation:{object,operation}}`. |
| `profile_selections` | Ordered existing ProfileSelection objects. |
| `run_limits` | Complete existing ScalarLimits, all eleven decimal-string members. |
| `declared_domains` | Ordered existing DeclaredDomain objects. |
| `backend` | The original backend identity string. |
| `trace_position` | Explicit null for this family; omission is refused. |
| `source` | Existing Witness or Input arm, without a function invocation reference. |
| `family_payload` | The closed FrameCounterexample mapping below. |

All values are present and non-null except the stated trace position and
existing nullable nested members. A Witness retains only the admitted,
trimmed assertion-block transcript, never decoded values beside it. Input
retains the existing ordered canonical parameter-keyed assignments and does
not qualify as backend witness evidence. ModelTrace is not a frame source.
R's required `accounting_limits` and E's `run_limits` remain separate complete
ScalarLimits values; each preserves its own eleven supplied decimal strings.
For an admitted pair their raw values must be equal; a mismatch is a collision
before use. Neither value is inferred from, copied over or substituted for the
other.
Unknown, missing and duplicate members SHALL be refused. Existing structural
identity/value encodings, closed snake_case enum tags, decimal strings and
ordered arrays apply unchanged. NodeIds resolve against R's proved checked
package graph, never a graph selected by their owner labels or a dependency.

`family_payload` has exactly `anchor`, `frame`, `occurrence`, `invocation`
and `change`. Anchor/frame are NodeIds and occurrence is an OccurrenceKey.
Invocation is the FR-106 state reference `{authority,identity}`, not the
four-label function invocation reference. Operation travels in the target;
frame permissions come only from the checked package. `change` is a closed
`kind`-tagged variant with exactly these additional fields:

| Kind | Fields |
| --- | --- |
| `field_write` | `object`, `field` |
| `created`, `deleted` | `object`, `type_name` |
| `retyped` | `object`, `pre_type`, `post_type` |
| `link` | `relationship`, `difference`, `source`, `target` |

A selected object is exactly `{population,key}` with original identity
strings; type/relationship DeclarationKeys are exactly `{package,node}`.
Link difference is `added` or `removed`. Neither effective identities nor
names substitute for these original keys.

The Driver SHALL admit this document and dispatch a new bounded Codegen
retained-frame intake into the existing FSL frame executor. The producer's
FrameReplay constructor remains unchanged: the reader SHALL NOT fabricate
its retained harness, Playback or producer request position. Witness and
Input both use the reader entry without regeneration or an extra selector
file. Before reading E's selection, the intake SHALL independently resolve
R's frame operation and full obligation identity against its admitted
source/proved package through existing operation-site/frame-identity
selection. Missing or ambiguous selection refuses. It SHALL then compare E
with that selected operation, frame, anchor and complete occurrence.

For a pair admitted under the reader ceilings, this intake, not the existing
FSL FR-116 executor, SHALL compare raw R/E obligation identity, ordered
profiles, every scalar limit, ordered declared domains, backend and complete
source arm/content before dispatch. Target comparison SHALL require
R.replay_target.members equal to E.replay_target, including the object and
operation, after independently checking R's false/null/null sentinels.
A matching pair passes this comparison; changing only E's operation refuses.
R accounting limits correspond to E run limits. Witness comparison preserves
admitted transcript bytes; Input comparison preserves ordered parameter keys
and values. A mismatch refuses rather than selecting, inferring, filling or
regenerating one side. On such a refusal, the intake SHALL NOT dispatch, run a
backend or regenerate a packet. R's stage/supplied limits stay R-owned. Only after
these collision checks SHALL existing bounds admission deny requested stage
or accounting budgets exceeding effective caller bounds with its typed owner
failure. Bounded intake comes first: an early byte/read denial stops without
comparing unread data. For an admitted pair, unequal raw scalar limits refuse
as a collision even when clamping would make them equal; equal requested
budgets above the caller grant instead receive typed budget denial.
No min/overwrite may conceal a collision. Admitted R budgets reach
the executor; effective replay-byte bounds reach its existing
ReplayLimits.input_bytes. One operation-local Cancel covers intake through
the final pre-dispatch check. Existing packet/witness, source, model and
document intake limits bound their respective readers and comparisons.
The existing FSL entry receives no caller Cancel; this mapping grants no
cancellation-during-execution guarantee or new FSL cancellation interface.

For this entry, byte-provision paths resolve relative to the request file's
parent, or the corpus vector root, under existing safe-path/root containment
and effective read/byte limits. Each row's admitted raw bytes SHALL populate
both its source-keyed provision and, when a model/state document, the
distinct document channel used by frame replay. Native source text remains
a source entry. State documents retain their declared two-label agreement
with outer row labels. Domain packages are instead keyed solely by
`package.identity`, independent of version and outer authority/identity;
no authority is invented in the package. Duplicate outer source keys refuse
conflicting-definition even for identical bytes. Distinct outer labels
carrying the same package.identity also refuse conflicting-definition,
including identical bytes, before recompilation. One admitted row supplies
one document entry, without silent deduplication or last-write-wins maps.
Unselected packages retain FR-323-AC-26. Existing readers retain malformed
document failures, and the payload invocation plus its referenced pre/post
snapshots resolve through this document channel. Row order supplies no
identity or missing artifact.

Independent request/package association refusal SHALL remain distinct from
evaluated disagreement. FSL FR-116-AC-2 permits reproduction with differing
claimed and found changes and retains both. A permitted change remains
inconclusive/Verdicts; a decoded pre/post delta mismatch remains
inconclusive/NoValue. This mapping adds no claim/found equality or universal
staleness check and does not restore retired FSL FR-116-AC-3/6. Schema and
synthetic controls establish no authentic backend capture; that requires
actual public producer-to-retained-reader evidence.

## Identity and validation

Vector identity covers its complete input bytes and expected oracle; corpus
identity covers the ordered vector set. The schema rejects missing required
members, unknown members and out-of-domain values. Before executing any
vector, a reader SHALL also validate unique member names, unique vector and
primary capability IDs, vector-to-capability and rollup references, and
canonical JSON encoding. Input paths are relative to the corpus root. A
syntactically valid input path whose file cannot be read is a per-vector
execution failure, not a corpus preflight refusal.

## Protocol model-check comparison

When comparing a `runtime`/`analyze` vector's expected value with an
[FR-520](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md)
native analysis outcome, the consumer SHALL validate both complete outcomes
before applying the comparison projection below. This projection applies
only to result items whose admitted request has `kind` `temporal-satisfaction`
and a `temporal.subject.protocol` binding. It applies to proved, refuted and
incomplete explorations alike. It does not apply to simulation, finite replay,
protocol projection, realizability or other model subjects.

The only excluded values are these three exploration counts of each such
item (`*` is its position in `items`, not a recursive name match):

| Outcome path | Excluded value |
| --- | --- |
| `/items/*/exploration/states` | the explorer's state count |
| `/items/*/exploration/transitions` | the explorer's transition count |
| `/items/*/exploration/automaton_states` | the explorer's automaton-state count |

These counts describe the exploration actually performed, not the number
of source nodes, model valuations or steps of one witness. Product construction,
reductions and the point at which a counterexample stops a search can change
them without changing the result's meaning. There is no required traversal
algorithm or fixed count for a proved or refuted protocol item.

For comparison, the consumer SHALL replace just those three values with
JSON `null` in temporary copies of both validated outcomes, then compare the
complete copies as typed JSON values. Their original presence and shape
remain subject to the native outcome contract: where exploration is reported,
all three counts are canonical unsigned decimal strings of the existing
[FR-331](FR-331-backend-provider-envelope.md) `U64String` type, from `"0"`
through `"18446744073709551615"` inclusive. A missing, extra, mistyped,
out-of-range or noncanonical count is a mismatch,
not an excluded value. An item on which no exploration ran retains the native
contract's absence of exploration; the projection creates no member.
Independently authored expected outcomes may use `"0"` for each excluded
count, as a comparison placeholder and not as a claim that no work ran.
The public outcome, the stored oracle and qualification records are not
rewritten. This rule grants no unsupported-result exemption.

The consumer SHALL compare all other members unchanged, including item order,
category, terminal record, outcome axes, obligation and request identities,
proof basis, certification, limits and reached limits, capacity bindings,
replay status, transitions, counterexamples and state keys. A changed bound,
refusal cause, witness or claim anchor remains a mismatch even when the
exploration counts are excluded.

The compared state keys are the complete protocol-state keys of
[FR-425](../../functional/protocol/FR-425-define-protocol-subjects-and-state-keys.md),
serialized by [FR-181](../../functional/runtime/FR-181-simulate-finite-executions.md)
and spelled as unpadded base64url by
[FR-331](FR-331-backend-provider-envelope.md). The `initial_state` and every
`prefix` and `loop` post-state of an
[FR-433](../../functional/protocol/FR-433-replay-protocol-counterexamples.md)
counterexample retain the semantic state and every protocol key component,
including control rest points, binders, counters and queues. They are neither
model-only keys nor search-discovery ordinals. Author them from those contracts
and the fixture's transitions, not from a candidate's result. This comparison
does not equate different replayable witnesses.

For a loop item,
[FR-368](../../functional/temporal/FR-368-negotiate-temporal-model-check-items.md#claim-and-anchor-of-a-derived-or-refinement-item)
already fixes the claim anchor: `claim.node` is the checked `repeat` control
node's complete id, including its path and node ordinal, and
`claim.occurrence` has role `declaration` and ordinal 0. The occurrence ordinal
is local to that node; it is not the repeat's position among the unit's
declarations, the request-item index or the node id's own ordinal. The invariant
and termination items of one repeat share this anchor; distinct repeats retain
distinct node ids. Neither the anchor nor its occurrence is projected away.

This comparison rule specifies the consuming adapter's obligation; it does
not assert that an existing consumer implements it. A protocol vector remains
unexecuted until that consumer applies this rule and executes its inputs.
Publication checks of these written rules alone establish no compiler coverage.

## Required inventory and unsupported-vector policy

The authoritative capability IDs and Required/Integrity classes are authored in
[the V1 inventory](../../../docs/v1-capability-inventory.md) and published by
[FR-660](../../functional/ecosystem/FR-660-version-the-wire-the-published-files-and-the-consumer-facades.md).
Required denotes product scope. Integrity denotes the inventory's required
rejection or authority-preservation behavior. Neither class is inferred from
a vector's name, class, diagnostic or recorded result.

When checking Required coverage, a consumer SHALL enumerate the complete
inventory and retain missing-primary/applicability metadata as the explicit
full-inventory gaps of
[FR-311](../../functional/ecosystem/FR-311-qualify-complete-v1-corpus.md).
Bindings
cannot supply absent inventory entries, primary rows, vectors or execution.
The existing applicability and gap rules of
[FR-311](../../functional/ecosystem/FR-311-qualify-complete-v1-corpus.md) still
apply; publication of the inventory does not claim the corpus covers it.

The standard SHALL publish a separate closed
`filament.conformance-policy/v1` contract at
`proposals/conformance-policy-v1/schema.json` and its authored policy at
`proposals/conformance-policy-v1/policy.json`. Its top-level members are exactly
`contract_version` and ordered `bindings`. The corpus's Capability and
RefusalDisposition remain closed and unchanged; diagnostic details do not carry
policy metadata. The pinned policy is the whole authority for exemptions; the
gate never queries live issue-tracker state. An empty policy grants none and
makes no claim that existing unsupported vectors have been classified.

Each binding has exactly `corpus`, `vector_id`, `capability_id`, `subject` and
`policy`. `corpus` is the exact published corpus path; `vector_id` names exactly
one vector within it; `capability_id` and `subject` equal that vector's members.
`subject` reuses the corpus schema's Subject definition. A binding's identity
is `(corpus, vector_id)`; repeating a ticket on distinct vectors does not merge
their identities or grant another vector permission.

The policy is one of these two closed tagged objects:

| Kind | Exact members | Meaning |
| --- | --- | --- |
| `required-exception` | `kind`, `ticket` | Known unavailable Required product behavior. |
| `intentional-negative` | `kind`, `ticket`, `criterion` | Deliberate unsupported/integrity test, grounded in the named standard criterion. |

Both arms require `ticket` matching `^[A-Z][A-Z0-9]*-[1-9][0-9]*$`.
`criterion` names an existing acceptance criterion in the pinned standard,
matching `^FR-[0-9]+-AC-[1-9][0-9]*$`. A criterion alone cannot exempt a vector.
Authors review the actual input against the named criterion before assigning
intentional-negative intent; a matching diagnostic alone is insufficient.

The consumer SHALL classify unsupported/unserved behavior using the operation's
existing typed outcome and diagnostic catalog. For native operations this is
the unsupported outcome category of
[FR-323](FR-323-native-runtime-envelope.md) and its
[diagnostics catalog](../../../proposals/filament-v1/definitions/native-diagnostics.md).
Code prefixes, an arbitrary semantic refusal, the vector's `class`, and the
capability's Integrity class alone do not establish unsupported behavior.
Ordinary expected invalid-input refusals retain the existing oracle comparison
and require no exception. The policy neither invents new diagnostic codes nor
duplicates the native outcome wire or the consumer's qualification report type.

### Operation-owner preflight classification

For a Driver-owned command outcome, the official Driver host SHALL expose the
sole operation owner's expected-outcome classifier through the host-supplied
preflight callback to the standard's public binding preflight stage. This
includes [FR-522](../../functional/tooling/FR-522-name-every-cli-verb-refusal.md)'s
unsupported/unserved command outcome. The hosting boundary is the official
qualification assembly of
[FR-567](ix://agent-ix/filament-spec-language/FR-567); the consumer receives the
callback through that host rather than depending on Driver or Codegen.

When expected-outcome classification is unavailable, unknown or ordinary
non-unsupported behavior, the consumer SHALL reject the binding before any
bound vector executes. Only the operation owner's affirmative classification
can construct the standard's private preflighted binding wrapper. Raw published
metadata and structural-reference checks do not grant that stage. The callback
reuses its owner's existing typed catalog; a consumer SHALL NOT reproduce a
Driver whitelist, diagnostic code/prefix map, routing rule or subprocess
classifier. The execution-time full-oracle and actual-classification checks
remain required after preflight.

### Native item completeness and exemption granularity

When inspecting a native outcome for Required coverage, the consumer SHALL use
the operation owner's existing complete outcome reader and validate the root
and every item's category against the shared category vocabulary. For the
native reader this includes resolving every item through the owner's
`Category::ALL` vocabulary even when the envelope schema admits a category as
a string. Unknown or missing classification fails closed. A known unsupported
root, the first item, a null result, or a result-label spelling cannot bypass
validation of the remaining items.

When any known native item is unsupported/unserved on a Required capability,
the consumer SHALL report a Required gap naming that vector and item, regardless
of the root's category, item order or result value. The report retains all
items and any known unserved gaps when another category is unknown; unknown
classification additionally prevents qualification or preflight admission.
Neither policy arm erases a known item gap; an intentional-negative
interpretation remains adverse-test evidence only.

A `ValueDisposition` policy binding remains a whole-vector binding whose native
root category is `unsupported`. A mixed native outcome combines known
unsupported/unserved behavior with a known non-unsupported root or item. The
consumer SHALL grant no policy exemption to a mixed outcome, including an
exactly matching ticket-bearing intentional negative. A non-unsupported root
with an unsupported nested item is therefore a Required gap, not a new binding
unit. An unsupported root with no items, or with only known unsupported items,
may use the existing whole-vector policy after complete validation. No new
item-level binding, envelope normalization or oracle projection is implied.

Before execution, a policy reader SHALL reject unknown versions or members,
malformed arms or keys, duplicate binding identities, an unpublished corpus,
an absent vector or inventory ID, cross-wired capability or subject, an absent
criterion, and a required-exception on an Integrity capability. A binding on
an ordinary semantic refusal or a positive completed outcome is invalid; it
cannot create an unsupported classification. A malformed policy is a preflight
failure, not a permitted exception.

When execution differs from the complete authored expected outcome, the
consumer SHALL retain the existing mismatch before applying any exemption.
This includes expected-refusal/actual-success, wrong code, cause, locus or
details, and a stale binding whose previously unsupported outcome now succeeds.
The sidecar does not copy or weaken the independently authored oracle.

When execution matches the expected unsupported outcome exactly, the consumer
SHALL apply this policy:

| Condition | Policy meaning | Coverage consequence |
| --- | --- | --- |
| Required, no binding | Unbound unsupported Required behavior | Prevents the containing Required scope from qualifying. |
| Required, required-exception | Known gap with exact ticket | Retains a gap under FR-311; never establishes complete qualification. |
| Either class, intentional-negative | Ticket-bound deliberate negative | May pass only that adverse test; establishes no positive coverage. |
| Integrity, no binding | No intentional-negative exemption | Existing scoped outcome remains; no exemption is inferred. |

Removing a binding revokes its permission. After implementing formerly
unavailable behavior, authors update the oracle and remove or replace its
binding together. Ticket closure alone never changes gate behavior; keeping an
old expected unsupported result after a fix causes a mismatch deterministically.

## Recording comparison

The `tool/recording-analysis` subject stages exactly one listed
`native-analyze/1` request and its complete file closure through the existing
native analysis operation. It SHALL compare
`{items:[{request_index, claim_name, recording, obligations, instance_recovery}]}`
after the original admitted operation validates its actual recording result.
`recording` is the selected document identity. Items retain native request
order. `obligations` is the actual publication-order subsequence with kinds
`channel-premise`, `window` and `compensation`; complete rows, including equal
public projections, remain distinct. `instance_recovery` is copied once from
the actual result. Optional members retain actual presence/absence. No omitted
fact is repaired with null, an empty array, label or generated key.

The explicit FR-059 recording incomplete-input disposition instead compares
`{request_index, claim_name, recording, obligations, record}`. `record` is the
original native disposition with its actual cause/details, and there is no
instance recovery or global result. This branch cannot qualify a successful
five-family primary. Other refusals preserve their original typed code, cause,
member locus and limit/value/setting. Protocol deviations remain acquired
violated results; comparison mismatches fail both vector and capability.

The same retained-row shape also compares the precisely typed lifecycle-evidence
refusal admitted by the original native owner after ordinary raw admission.
Its unchanged native record has `settled_by: result`, its original backend,
`result: declined`, and `cause: {kind: invalid-input, code: invalid_runtime_input}`.
Its closed terminal diagnostic is `{code, cause, detail}`, with code
`invalid_runtime_input`, cause `invalid-value`, `missing-member` or
`unknown-member`, and closed detail `{pointer}` containing the exact RFC6901
member pointer. The original shared reader must correlate the terminal diagnostic
with the typed item diagnostic, including its exact recording DocumentRef and
member pointer; shape admission cannot establish that provenance. No global or
instance-recovery result accompanies this refusal. Generic code/cause values,
display text or caller markers grant no retained-row exception.

When ordinary admission refuses before any recording item is acquired, the
existing adapter compares the whole unchanged native analyze outcome instead of
manufacturing a recording projection. Its full `filament-outcome/1` admission
remains the production shared reader's obligation before Driver comparison.
The corpus expected-data discriminator recognizes that original envelope and
excludes recording rows and recording authority from that fallback; it does not
define another native outcome schema. The original category, terminal, code,
cause, diagnostics, accounting and limits are preserved. In particular this
covers ordinary invalid recording inputs and compensation-definition ceilings;
it does not turn them into post-admission retained-evidence failures.

The existing corpus schema's `RecordingProjection` definition checks the fixed
comparison structure and closed selected rows. Original outcome admission and
recording-context checks remain the result owner's obligations, including
ordering/ownership rules that a shape schema cannot establish. This projection
is not a new recording-result document or alternate admission path.

Every recording family requires independently authored positive and substantive
adverse inputs over both source and genuine compiler-produced package handoffs.
Source-only execution cannot discharge the package-backed requirement.
Candidate files remain outside active complete-v1, primary and rollups until
both routes qualify. Package handoff identities/equality/dependency files are
actual public compiler output, never invented or reconstructed from a candidate
assessment; the oracle derives from authored observations and normative rules.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-336-AC-1 | Every inventory capability has positive and adverse/boundary vectors where applicable. | Analysis |
| FR-336-AC-2 | Removing or mutating a required vector makes qualification incomplete. | Analysis |
| FR-336-AC-3 | A producer cannot qualify itself solely with an oracle sharing its implementation. | Analysis |
| FR-336-AC-4 | The published schema admits the complete-v1 fixture and refuses a missing required member, an unknown member, and out-of-domain class, consumer-type or expected-disposition values. | Test |
| FR-336-AC-5 | The published schema admits each `input.files[*].kind` in the closed vocabulary `source`, `model`, `input`, `call`, `object-context`, `population`, `replay-request` and `bytes`, and refuses another kind. | Test |
| FR-336-AC-6 | The published schema admits exactly the four tagged input-value forms and the closed call-file object with required `function`, positional `arguments` containing only tagged input values, and `accounting`; it refuses an unknown tag, unknown member, named `{parameter, value}` argument object, malformed decimal or identity, and a malformed accounting decimal. It also admits a replay-provision path row with exactly the required non-empty `authority`, `identity` and `bytes_path` members and refuses a missing or extra member. The consumer adapter refuses a canonical accounting decimal greater than `u64::MAX` before constructing the call. | Test (TC-969) |
| FR-336-AC-7 | A `replay-request` file matches the closed `$defs.ReplayRequest`: its common top-level fields, including the required proved FR-322 checked `package` and required fixed `accounting_policy` equal to `filament.value.accounting/v2`, map to their `ReplayRequestWire` fields; missing or foreign `accounting_policy` is refused, and the field binds the request to the sole accounting identity rather than selecting a policy. Top-level `invocation`, `source.invocation` and top-level `observation` are additionally required exactly for a `function` target and forbidden for `frame_operation` and `state_clause` targets. Each invocation reference is the closed four-label FR-012 `DocumentRef`; the source reference maps unchanged to FR-323's `replay.source.invocation`, the top-level reference maps unchanged to `replay.invocation`, and they must be equal before evaluation. `observation` is the closed two-label FR-207 `ObservationIdentity` carried unchanged to FR-323's `replay.observation` and compared with the independently selected source observation identity. Missing or malformed references are refused at their own decode pointer; two well-shaped but unequal invocation references are refused at `/invocation` in the corpus adapter and `/replay/invocation` in the product request; a missing observation is refused with `invalid_runtime_input`/`missing-member` and a null, malformed, extra-member or source-mismatched observation with `invalid_runtime_input`/`invalid-value`, at `/observation` in the corpus adapter and `/replay/observation` in the product request. No identity is inferred from another member. A request without `package` or with a `package` that is not a checked package is refused, every node id the request names resolves in that package's graph, each nested value follows its FR-323 or structural type mapping, integers use canonical decimal strings, unknown object members and tags are refused, and setting names outside FR-255 are refused by the consumer decoder. The Witness/Input result-arm distinction, FR-323 replay target members and one-result envelope remain; a semantic incomplete row retains its typed semantic cause and FR-207 path separately from an accounting limit. | Test (TC-970) |
| FR-336-AC-8 | For a replay-request input, each `byte_provision[*].bytes_path` resolves relative to the vector directory to exactly a path listed as `kind: bytes` in that vector; an absent, unlisted, absolute or parent-traversing path is refused before request construction. The consumer reads the referenced file as raw bytes and supplies it under the row's `{authority, identity}`. | Test (TC-970) |
| FR-336-AC-9 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `$defs.ReplayRequest` `dependencies[*].sources[*]` entry is `{authority, identity}`. | Test (TC-969), retired |
| FR-336-AC-10 | The published schema keeps `object_environment.identity` the closed two-member `{authority, identity}` and refuses any other member. | Test (TC-969) |
| FR-336-AC-11 | A replay-provision path uses the explicit non-empty `{authority, identity}` source key paired with its `bytes_path`. The present pair is admitted; omission of either member or an empty value for either member is refused by the schema at the row, with no default or inference from the package, path or another source. | Test (TC-969; RP-01..RP-05) |
| FR-336-AC-12 | The required `obligation_identity.model` member admits `null` and maps it to no owning model (`None`), or admits a non-empty string and maps it unchanged to the present owning model (`Some`). A missing member, an empty string, another JSON type or an unknown obligation-identity member is refused; no model identity is inferred or fabricated. | Test |
| FR-336-AC-13 | The published conformance-policy schema admits both closed ticket-bearing arms and an empty policy; it refuses unknown versions or members, malformed ticket/criterion IDs and missing binding members. The package publishes its schema and authored policy without opening Capability or RefusalDisposition. | Test |
| FR-336-AC-14 | A policy reader admits an exact vector-bound intentional negative and a Required exception, and rejects duplicate, missing-vector, unpublished-corpus, absent-inventory, cross-wired capability/subject, unknown-criterion, ordinary-refusal, positive-result and Integrity-exception bindings before execution. Distinct corpus paths give otherwise equal vector IDs distinct identities. | Test |
| FR-336-AC-15 | An exact unsupported match with an intentional-negative binding grants only an adverse-test exemption; a Required exception retains its ticket and gap; an unbound Required unsupported result grants no exemption. Ordinary exact invalid-input refusals need no exception. Missing primary rows or execution remain gaps; expected refusal becoming success and every other oracle mismatch remain mismatches with either arm. No live tracker access occurs. | Test |
| FR-336-AC-16 | The official host's sole Driver operation-owner callback admits the genuine FR-522 unsupported/unserved expected command outcome through public binding preflight; an ordinary invalid-input refusal rejects, and absent or unknown owner classification fails closed before any bound vector executes. The path uses the supplied owner callback without a consumer whitelist/code map, FSL-to-Driver/Codegen dependency or subprocess fallback. | Test |
| FR-336-AC-17 | A complete native envelope with a non-first known unserved item reports that Required item gap under either a success or refusal root, with the same result after item permutation or a null-root-result substitution. An unknown item category beside a known unsupported root or item fails closed while retaining known gaps. A mixed envelope receives no exemption even with an exact ticket binding; only an entirely classified whole-vector unsupported outcome remains eligible for the existing policy. | Test |
| FR-336-AC-18 | A capability with a `coverage.primary` entry requires at least one authored `positive` and one authored `refusal` vector, counted from the corpus whether or not a subject executes them; a corpus copy without one of them for that capability is incomplete and reports the FR-311-AC-5 gap. | Test (TC-231) |
| FR-336-AC-19 | Two otherwise equal complete native protocol exploration outcomes compare equal when only their three well-formed exploration counts differ. Missing, extra, mistyped, out-of-range or noncanonical counts are mismatches before projection; an item with no exploration gains no synthetic counts. Other subjects and operations retain their existing comparison. | Test |
| FR-336-AC-20 | For the symbolic-capacity deadlock and loop-proof cases, comparison retains the full FR-425/FR-433 initial and post-state keys and the FR-368 repeat-node declaration occurrence at ordinal 0. Changing a key component, transition, capacity, request bound, reached limit, verdict, replay status, item order or anchor remains a mismatch; two repeats have distinct anchors while the invariant and termination items of one repeat share theirs. | Test |
| FR-336-AC-21 | A function Witness/Input corpus replay supplies the invocation document and its referenced pre snapshot through ordinary byte_provision rows and listed bytes files, without new fields or input kinds. It produces the same source-observation selection as the direct document provision under FR-197-AC-24 through AC-29. Missing, conflicting, wrongly bound or wrong-role source artifacts and a mismatched request observation refuse before evaluation; failures at the product /replay/observation pointer map to adapter /observation without constructing a request echo as source provenance. | Test |
| FR-336-AC-22 | The recording subject retains actual request/publication order, duplicate-looking rows and optional-member presence after original-owner validation. Independent witness, cause, count, attempt outcome, violation order or summary mutations fail vector and capability. Both source and genuine package positives/adverses must qualify before any five-family primary/rollup is published; uncompiled candidate handoffs remain pending. | Test |
| FR-336-AC-23 | RecordingProjection admits complete selected rows with mandatory empty witnesses, compensation attempts and separately keyed summaries, and explicit incomplete-input retaining known rows. It refuses missing/extra fields, invalid closed labels, textual instances, attempts on another kind, complete results without summaries and incomplete dispositions with summaries. The precisely typed post-admission lifecycle-evidence refusal uses the original declined InvalidRuntimeInput record with a closed three-cause pointer diagnostic and no summaries; original shared admission must establish its exact typed document/diagnostic correlation before projection. Generic invalid-input gains no retained-row exception. Ordinary pre-row refusals instead compare the unchanged native analyze outcome after full original shared-reader admission; projection/normal-envelope hybrids are refused. | Test |
| FR-336-AC-24 | Every schema-admitted FrameReplayRequest has the closed four-member native-frame-replay/2 document with fixed `accounting_identity` `filament.value.accounting/v2`, all eleven existing packet members and explicit null trace_position; the corpus schema refuses `native-frame-replay/1` and `native-replay/1` format values. R.accounting_limits and E.run_limits remain separate complete eleven-member scalar-limit values and preserve their own supplied values. The schema admits each of the five FrameCounterexample change variants. It refuses missing/unknown fields, other formats/families, function-only invocation/observation, malformed identity/value shapes, omitted R target false/null/null sentinels and separately wrongly populated sentinels. E's target contains only frame_operation. Original node/model/declaration/document identities and array order survive the mapping. | Test |
| FR-336-AC-25 | Every fresh-process Witness or Input retained intake independently resolves the operation/item from R's admitted source/proved package and full obligation identity before checking E. After separately checking R's false/null/null sentinels, it requires R.replay_target.members equal to E.replay_target including object and operation: a matching pair passes and changing only E's operation refuses. Missing/ambiguous/wrong association and each admitted raw R/E obligation, ordered profile/domain, backend, scalar-limit or complete source-content mismatch refuse before execution. Witness has no decoded shadow, Input uses no Playback and gains no backend-evidence credit; no backend is run or packet regenerated. | Test |
| FR-336-AC-26 | Direct typed and row-based document provision give the same frame replay, including after row permutation. The genuine ConfigVersion model package needs only its original package.identity, with no invented authority. Missing post, wrong state identity/role, duplicate outer source keys and duplicate package.identity under different outer labels refuse before recompile where applicable, including identical bytes for either duplicate identity domain. Model/state bytes reach the distinct document channel; outer labels never replace package.identity, and unselected packages retain FR-323-AC-26. | Test |
| FR-336-AC-27 | Every retained pair passes bounded intake before collision comparison: an early byte/read denial stops without comparing unread data. For an admitted pair, unequal raw scalar limits refuse as a collision even if clamping would make them equal; equal requested stage/accounting budgets above the effective caller grant receive the existing typed budget denial. No min/overwrite masks a collision. Admitted R budgets and effective ReplayLimits.input_bytes reach existing frame execution. Decode/read/work denial and cancellation at intake's final pre-dispatch check prevent dispatch; no cancellation-during-execution or new FSL Cancel interface is claimed. | Test |
| FR-336-AC-28 | Every retained frame replay preserves FSL FR-116 settlement: a differing claimed/found change can reproduce with both retained, a permitted change is inconclusive/Verdicts and a decoded delta mismatch is inconclusive/NoValue. These are distinct from an independently selected request/package association refusal. No universal staleness or claim/found equality check is introduced; schema/synthetic passing vectors do not count as authentic backend public captures. | Test |
| FR-336-AC-29 | The native-runtime accounting schema admits the complete v2 positive with all eleven limits and the checked-package/v3 fixed root binding. It refuses the former `filament.native-runtime/v1` format, an extra `accounting_policy` member, an omitted limit and an old `charge_point` member on a stop descriptor. No default or fallback is inferred. | Test (tests/native_runtime_accounting_format.rs; TC-431 BP-103) |

## Dependencies

- [interface_019](./interface_019-conformance-corpus.md) owns the operation boundary.
- FR-311 owns the behavior that produces or consumes this value.
