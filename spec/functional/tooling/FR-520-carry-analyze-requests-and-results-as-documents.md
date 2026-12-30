---
id: FR-520
title: "Carry an analyze request and its result as one document pair"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-836
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-570
    type: references
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-300
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-301
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-331
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-833
    type: references
  - target: ix://agent-ix/filament-specification/FR-196
    type: references
  - target: ix://agent-ix/filament-specification/FR-352
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-382
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-001
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-322
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-521
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-739
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-267
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-663
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-620
    type: traces_to
  - target: ix://agent-ix/filament-spec-language/FR-621
    type: traces_to
  - target: ix://agent-ix/filament-spec-language/FR-1052
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-710
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-286
    type: depends_on
  - target: ix://agent-ix/filament-spec-language/FR-640
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-660
    type: references
  - target: ix://agent-ix/filament-specification/FR-484
    type: references
  - target: ix://agent-ix/filament-specification/FR-363
    type: depends_on
---
# FR-520: Carry an analyze request and its result as one document pair

## Description

When a tool decides claims over every behaviour of a subject from a file, the
tool SHALL read an ordinary request as a `native-analyze/1` document or an
explicit supplied native closure request as a `native-analyze-closure/1`
document. The tool SHALL write the result as one `filament-outcome/1`
document with `operation` `analyze`.

## Inputs

A `native-analyze/1` document `{"format": "native-analyze/1", "request": {...}}`
or the supplied native closure request defined below.

## Outputs

One `filament-outcome/1` document and its exit status (FR-301).

## Document members

A `native-analyze/1` request document. Its `request` object has these
members:

| Member | Multiplicity | Meaning |
| --- | --- | --- |
| `program` | 0..1 | The program source selection `{source: {file, authority, identity, document, formal_revision}}`, the source selection the native run request uses (FR-323): `file` is resolved against the request document's directory, and `authority` and `identity` are the source labels the checked package records. Required unless `package` is present. |
| `package` | 0..1 | A selection `{directory}` naming the checked-package handoff directory (FSL FR-517) that holds an existing `filament.checked-package/v2` artifact (FR-322), resolved against the request document's directory. The analysis admits the directory's `checked-package.json` with the checked-package reader, with no source compiled, and attaches the identity rows of its required `identities.json` and the equality rows of its optional `equality.json`, each read by its strict reader; those rows are the identity witness a package read from its bytes needs, and they come from those files only, never from the package bytes (FSL FR-531). A directory, `checked-package.json` or `identities.json` that is absent refuses the request `invalid_package`, `missing-file`, naming the path; an identity file its reader refuses refuses `invalid_package` with `malformed-file`, `unknown-format`, `unjoined-row` or `native-witness`, and a present equality file its reader refuses with `refused-file`, each naming the file (FSL FR-850). |
| `models` | 0..* | Domain model selections `{format, source}`, each `source` a source selection as for `program`, as the native run request carries them (FR-323): `format` `semantic-ir/2.0.0` selects a domain package document, and `native-model-unit/1` an FSL model unit that FSL compiles to its domain package document before admission (FSL FR-710); any other format refuses `invalid-request`, exit `20`, naming `models` and the format. |
| `libraries` | 0..* | `{identity, source, refinement_internals?, integer_division?}` library selections: `identity` is the library's package identity, `source` a source selection as for `program`, `refinement_internals` that library's refinement internals (below), and `integer_division` that library's integer-division law name (below), as the native run request's dependency entries carry them (FR-323 `DependencyEntry`). |
| `clocks` | 0..1 | The clock configurations the program compiles under, an object keyed by clock name, in FSL FR-640's `Inputs` form. Allowed only with `program`; beside `package` it refuses the whole request `invalid-request`, exit `20`, naming `clocks`. |
| `extensions` | 0..* | Request-supplied extension definitions, in FSL FR-660's form. Admitted with `program` and with `package`: on the package route they supply the definition catalog the package is read against. |
| `refinement_internals` | 0..1 | The program's own refinement internals: one JSON value naming, for each refinement the program declares, the internal names its abstract side reads (FR-375), handed to compilation unchanged. Absent means the empty list. The same member on a `libraries` entry names that library's refinements only. |
| `integer_division` | 0..1 | The program's integer-division law name, `euclidean`, `floor` or `truncating`, as the native run request carries it (FR-301, FR-570): it selects the law for every program unit's `div` and `rem`, composes with a header law as FR-570 states, and never reaches a library, which takes only its own `integer_division`. An unknown name refuses `unknown_profile` `unsupported-selection` before any source is read; a member beside `package` refuses `invalid-request`. |
| `documents` | 0..* | `{file}` or `{file, identity}` selections of supplied documents: initial-state snapshots (`filament.state.snapshot/v1`), supplied finite protocol traces (`trace`, below) and FR-737 protocol recordings (`recording`, below). Each is provisioned under the `{authority, identity}` it declares for itself; a stated `identity` must equal it, and binds a recording that declares none (FR-821). A second document under one identity refuses `invalid-request`. |
| `memory` | 0..* | FR-331's `request.memory` weak-memory selections, one per weak `parallel` of the subject (FR-439). |
| `diagnostics` | 0..1 | Exactly `{load_buffering: <grant>}`, reusing FR-331's `request.diagnostics.load_buffering` grant and closed-member rules. The grant contains `retained_bytes`, the eight `scalar_limits` value limits and `expansion_limits.max_candidates`, each in FR-331's canonical `U64String` spelling, including zero. Required before dispatch on a route requiring the load-buffering pre-check; no omitted-member default. |
| `boundary` | 0..1 | The run's observe boundary, `model-state` or `observe-only` ([FR-822](../protocol/FR-822-declare-observe-only-protocol-boundaries-and-typed-recommendations.md) "Run-wide observe mode"). Absent means `model-state`: FR-182's run-wide boundary alone. `observe-only` treats every role and the whole `run` control of each protocol the request steps as observe-only and refuses the run at each offending action before any step. Another value refuses `invalid_runtime_input`/`invalid-value` at `/request/boundary`. The member is part of the request identity. |
| `subject` | 0..1 | The default model subject `{initial_states, universes, proof_bounds}` in FR-331's `temporal.subject` spelling; each reference names a provisioned document by `{authority, identity}`. It, and an item's `temporal.subject`, may carry `protocol`, a protocol binding `{protocol, over, roles, capacities}` in FR-433's `protocol-subject` spelling without `type`: the subject is then the protocol subject of that clause over the model subject (FR-425), its outermost `parallel` controls resolved by `memory` (FR-434). `protocol` names a protocol clause by qualified name; `over` is required and binds the clause's `over` parameter to exactly one object reference of its population universe (FR-425, FR-433); `roles` binds each static role on a model type to `{"type": "model-binding", "selection": <identity>}`; `capacities` is FR-785's capacity binding. The binding is closed, and the request writer carries it into the item's FR-331 `temporal.subject` as the member `protocol`. |
| `items` | 0..* | The analysis items below. |
| `limits` | 0..1 | `{accounting, observation, normalization}`, each optional: `accounting` is any subset of the eight semantic value-limit settings (`integer_bits`, `decimal_digits`, `scale_expansion`, `text_input_bytes`, `text_scalars`, `normalized_scalars`, `unit_edges`, `value_occurrences`), each a JSON integer from 0 to 2^53 - 1, an omitted limit taking its finite published default (FR-461); `observation` and `normalization` are the observation and model-normalization limits FR-461 names, each with its published default. The `native-generate/1` request reuses these members and additionally admits its two operation-specific dotted setting names as direct members of this object, as specified by FR-834; those names are not members of a `native-analyze/1` request. |
| `deadline_ms` | 0..1 | The run's deadline in milliseconds, a JSON integer from 0 to 2^53 - 1 (9007199254740991), the largest integer every JSON reader holds exactly. Absent means the route's finite monotonic default deadline; a caller may shorten it. An explicitly trusted local run may disable its default for a long offline job. |
| `engine_set` | 0..1 | Analyze-only starting registry selector: `linked` selects the linked engines; `empty` starts with no linked engines. The external providers supplied by the caller register beside the selected starting set. Absent preserves the entry caller's starting registry, with `linked` as the public CLI default. The selector does not change provider limits and is not a shared prove or generate request member. A present null, non-string or unknown value refuses `invalid-request` naming `engine_set`, exit 20. |
| `evidence` | 0..1 | The exact JSON string `checked` opts into independent verification and its evidence. Omission selects ordinary execution with no independent proof check or cross-check replay. Other supplied values refuse `invalid-request` naming `evidence`, exit 20, before item dispatch. External portable export remains a separate explicit action. This execution option is part of the effective request meaning. |
| `invocation` | 0..1 | The caller-selected four-label invocation `DocumentRef` (FR-012) carried by any analyzer-generated function replay. When an item can produce a function-target replay, FSL FR-620 requires this member. It is provenance only: it does not supply or replace arguments, and FSL does not derive it from the package, source identity, request id, snapshot or transcript. |
| `require_certified` | 0..1 | Boolean. When absent, the default is `true` if the selected program or checked package lock contains the `assurance_profile` selection for `filament.assurance.certified/v1` (FR-001, FR-322), and `false` otherwise. An explicit `true` or `false` overrides that default. When true, a proof whose `certification` would be `uncertified` or `trusted` settles `inconclusive`, `proof-not-certified{basis, certification}` (FR-331 "Certification", FSL FR-1052). Any other JSON value refuses the whole request `invalid-request`, exit `20`, naming `require_certified`. The member is part of the request identity. |

For the FR-412 stationary-survival native probability profile, `computed` is
not a certified proof. If `require_certified` is false, a required item whose
`computed.verdict` is `proved` satisfies aggregate success; a `refuted` verdict
does not. If `require_certified` is true and checking was omitted, a `computed` result settles
`inconclusive` with `proof-not-certified` carrying the `stationary-exact-value`
basis and `uncertified` certification on the native probabilistic
`probabilistic-satisfaction` item. An explicitly selected successful check
of supplied evidence preserves the checked claim verdict: a holding value
settles `proved` with the checked `exact-value` certificate and `certified`,
while a refuting value settles `refuted` with its `computed` payload retaining
the checked exact value and `refuted` verdict. A
selected check that rejects evidence settles `inconclusive` with the existing
`certificate-rejected` cause. Checking supplied evidence does not request
evidence writing, and evidence writing alone does not request checking. Other
profiles retain the existing aggregate and certification rules.

An analysis item has these members:

| Member | Multiplicity | Meaning |
| --- | --- | --- |
| `claim` | 0..1 | The declared qualified name of the checked declaration the item decides: a temporal or state clause, a state-graph claim, a hyper clause, a refinement declaration, a schedulability or response claim, a probabilistic claim, a protocol clause, a function with a `Boolean` result, for a `value-validity` item, which denotes the function's body root ([FR-484](../ir-proof/FR-484-check-value-validity-items.md) "Claim"; FR-290), or, for a derived item, the declaration the derived item anchors at (FR-368 "Claim and anchor of a derived or refinement item"). Absent only for a `simulation` item. |
| `kind` | 0..1 | The FR-290 kind, or `simulation` for a simulation item (below). Absent means the one kind FR-290 admits for the claim's declaration family; absent on a family that admits several refuses the item `invalid-request` `absent-kind`. |
| `backend` | 0..1 | A `BackendId` the caller names. |
| `required` | 0..1 | Boolean, default `true`: whether the result's `aggregate` counts this item, so that complete aggregate success needs it settled `proved` or `measured`. |
| `temporal`, `probabilistic`, `hybrid`, `check`, `options`, `reductions`, `correspondence`, `premises`, `assessed_root` | 0..1 each | FR-331's members, with its spellings and its rule for which kinds carry each. `temporal.item_kind` is `formula` (the default), `deadlock-freedom`, `time-lock-freedom`, `race-freedom`, `loop-invariant`, `loop-termination` or `refinement`, as FR-331 places it. `temporal.subject` is optional and defaults to the request's `subject`. `reductions` names a constraint by its declared name, which the reader writes as FR-382's node key. |
| `state_constraint` | 0..1 | Prove-only selector admitted by FR-833: the exact `{node, occurrence}` of a checked state constraint on an eligible linked-Kani bound-code `operation-contract` invariant item, for its preservation obligation. A `native-analyze/1` request refuses this member. FR-196 defines its binding and proof semantics; it is independent of `check.limits` and `reductions.constraint`. |
| `trace` | 0..1 | For a `finite-replay` item only, the `{authority, identity}` of a provisioned `filament.protocol-trace/v1` document defined by [FR-836](../../objects/interfaces/FR-836-supplied-protocol-trace-document.md). This supplied finite execution is distinct from an FR-433 counterexample. The trace is replayed step by step through the protocol system and the clause is evaluated on it; a step that is stale or not enabled declines the item `invalid-input` naming the step's position. An item of another kind that carries `trace`, or a `trace` naming no provisioned document, refuses `invalid-request`. |
| `recording` | 0..1 | For a `global-conformance` item only, the `{authority, identity}` of a provisioned FR-737 protocol recording, assessed in replay mode (FR-059); its binding and refusals are FR-821's. |
| `execution_instance` | 0..1 | For an origin recording-mode `global-conformance` item only, the FR-287 typed workflow key `{authority, kind: "workflow-instance", identity: [byte, ...]}` selected by the original runtime binding. Required for origin activation, forbidden on on-each, retained in request identity and echo, and compared with the FR-737 origin header before assessment. This is a supplied subject binding, never inferred from document identity. |
| `workflow_bindings` | 0..1 | For an on-each recording-mode `global-conformance` item only, the closed selected carrier `{authority, entries:[{observation, instance, activation}]}` admitting external workflow keys to original-prefix activation occurrences/lifetimes, as below. Forbidden on origin and every nonrecording route. It supplies identity relationships only, never raw workflow-start fact coverage. |
| `simulation` | 0..1 | For a `simulation` item only: `{mode, seed, samples, max_steps, max_states, max_state_key_bytes}`. `mode` is `enumerate` or `sample`; `seed` (a 64-bit unsigned integer) and `samples` (a positive count) belong to `sample` only; each bound is a positive count with FR-181's published default. A simulation item settles no claim and is not negotiated; its result carries traces, coverage and the unexplored frontier in FR-181's exploration contract. |

### Supplied native closure request

`native-analyze-closure/1` adds an explicit supplied-proof route to the
ordinary Analyze command. Its document has exactly three members.
`format` is the version string above, `request` is the intact
`native-analyze/1` request object and `closure` is a closed object
containing `mode: "check"` and `artifact: {"file": "<path>"}`. The path is
a nonempty input file path resolved through the ordinary request path
rules. This selection asks to check supplied evidence. It grants no
evidence export or producer execution. A `native-analyze/1` document
carrying `closure` refuses at that member.

Version 1 admits one explicitly selected source-backed EN-1 safety item
with one resolved instance and a native FR-338 closure proof form.
Resolve the embedded request, provider selection, source and dependency
bytes, logical input identities, subject, claim and effective options
through ordinary request admission. Before starting checker traversal,
refuse a request outside that fragment. Derive the complete original
request-meaning digest by FSL FR-620's bounded canonical recovery-meaning
operation and compare it with the envelope's binding. The wrapper
version, mode and artifact path stand outside
the original request meaning. The original meaning and proof content
remain separate. A matching binding supplies no proof credit.

The artifact SHALL be the native-closure arm of the versioned compact
certificate envelope. The route SHALL read it under the applicable
dependent-intake and proof-byte limits and SHALL use only the reader
for its supplied version and family. Unknown versions, wrong families,
ill-typed, unknown or duplicate wrapper members, malformed paths and
wrong bindings retain the owning typed input refusal and locus.
An available alternative format or producer result cannot remedy failed
admission. The admitted route SHALL run FR-363's independent FR-338
check with producer execution unreachable through admission, checking,
failure recovery and terminal settlement.

## Behavior

- **Request members.** The request carries the program or checked-package
  selection, domain packages, libraries and refinement internals in the
  native run request's spelling; supplied `documents` (snapshots and finite
  protocol traces) provisioned under their own identities; `clocks` and
  `extensions` in FSL FR-640's and FR-660's spelling; `memory`
  selections, `diagnostics`, a default `subject`, `items`, shared `limits` and
  an optional `deadline_ms`, spelled as the tables in "Document members" state.
- **Diagnostic grant and ownership.** The tool SHALL admit `diagnostics`
  using FR-331's "Independently bounded load-buffering diagnostics" contract,
  unchanged for both source and checked-package requests. If the grant is
  malformed, then the tool SHALL refuse the whole request `invalid-request`,
  exit `20`, naming `diagnostics` and the offending member. If a route requires
  the pre-check and the grant is missing, then the tool SHALL refuse the whole
  request `invalid-request`, exit `20`, before applicable dispatch; eligible RA
  protocol items require this pre-check. The tool SHALL construct one
  request-wide diagnostic owner from the explicit grant
  before applicable dispatch and share it across all items, invocations and
  contexts, preserving FR-331's retained-byte reservation and per-expansion
  candidate bound. The tool SHALL apply FR-331's stream presence,
  completion, usage, structured cause and warning endpoint rules to each
  result item's accounting. A legacy request without required diagnostic
  work may omit the grant; missing streams establish no completion fact.
  Nonapplicable and disposition-settled items have no stream. The tool SHALL
  exclude diagnostic grants, cancellation, streams and usage from verdict,
  obligation and request semantic identities. The tool SHALL preserve verdict
  accounting, proof basis, counterexample and evidence across diagnostic work
  and stops, as FR-331 requires.
- **Certification default.** Resolve the certification policy after the
  program has been compiled or the checked-package lock has been read. If that
  lock selects `filament.assurance.certified/v1` under role
  `assurance_profile`, an absent `require_certified` selects
  `RequireCertified`; an explicit boolean is used as written. Without that
  profile, absence selects `AdmitAny`. Source-free/internal requests have no
  source profile and keep their explicit policy input (FSL FR-1052).
- **Items.** An item carries the request-item members of FR-331 (`kind`,
  `temporal` with `item_kind`, `probabilistic`, `hybrid`, `check`, `options`,
  `reductions`, `correspondence`, `premises`, `assessed_root`, `backend`) with
  FR-331's spellings and rules, names its claim by declared name, and never
  carries `request_index`, `extent` or `candidates`, which the reading tool
  computes from the checked package and its registry. A `finite-replay` item
  names a supplied trace in `trace`; a `simulation` item carries its bounds in
  `simulation` and settles no claim; its result reports the invariant
  violations its traces meet as findings (FR-181), never as a settlement.
- **Reductions.** An item selects reductions in FR-382's `reductions` member,
  over what the unit declares (`symmetric` populations, `constraint`
  clauses); a selection the preservation table does not admit settles that
  item `inconclusive` with `reduction-not-preserving` (FR-385).
- **Result items.** Each result item carries its request index, the declared
  claim name, the admitted FR-331 request item with every default explicit,
  its category, its FR-331 terminal record, the certificate identity and
  checker verdict when there is one, the FR-331 counterexample for a
  refuted record, the replay target when independent replay reproduced it,
  its FR-331 accounting record, its exploration counts (states, transitions and
  automaton states) for an item whose engine explores states, and the four
  outcome axes of FR-521 when the item has an activation scope. A
  `finite-replay` item also carries its FR-352 `disposition`, and a
  `global-conformance` item its per-obligation `obligations`, its `closure`,
  its `global` verdict, its `projections` and, when it assessed one, its
  `recording` identity (FSL FR-990, FR-1032). Its record also carries
  `settled_by`, `backend` exactly when a result settled it, and, where the
  run states them, `non_zeno`, `memory_bound` (FR-439) and, for a replayed
  trace, `trace` and `steps`. A `simulation` item carries no record: it carries `request_index`, `kind`
  `simulation`, its admitted `simulation` settings (`mode`, `seed` and
  `samples` for `sample`, `max_steps`, `max_states`, `max_state_key_bytes`),
  its `category`, for a `sample` run its `seed`, its `traces`, its
  `coverage` (`states`, `transitions`, `choices`), its `findings`, always
  present and an empty array when the traces meet no invariant violation,
  its unexplored `frontier`, and `cause` when the run stopped at a limit or
  could not simulate (FSL FR-634, FR-181). A `seed` is written as FR-331's
  `U64String`. The result also carries the root
  `aggregate` (`status` and `gaps`) and `registry` (FSL FR-621, FR-635).
  An analyze or run item record tags a cause's kind with `kind`; a result or planner cause record (FR-331, FR-492) tags it with `type`.
- **Kinds.** Every category label in the result is one FR-301 lists, and
  every temporal disposition is FR-352's `disposition.temporal` with one of
  its seventeen kinds and exactly that row's `category`, `truth`, `basis` and
  `outcome` (FR-352-AC-10, AC-11, AC-16, AC-17); a writer never emits another
  kind. An item's `axes.settlement` equals its disposition's `basis`.
- **Values.** Every value in a counterexample, assignment, witness or
  simulation trace uses FR-181's typed canonical forms; the result has no
  value spelling of its own.
- **Engine roles.** An item settled by the bounded Kani engine is `refuted`
  or `incomplete` at its bound and never `proved`.
- **Several items.** `items` is ordered; each entry gives exactly one result
  item in that order, and one entry's refusal settles only that entry, as a
  multi-item run does.
- **Equivalence.** The same request through the library and through the CLI
  gives byte-equal documents (FR-300).
- **Schema.** The result SHALL validate against the published JSON Schema
  of `filament-outcome/1`, `$id` `urn:filament:outcome:1`.
- **Canonical bytes.** The tool SHALL write the result in its RFC 8785 (JCS)
  canonical encoding.

### Selected on-each workflow relationships

The original runtime binding producer supplies `workflow_bindings` separately
from the recording document. Its `authority` is nonempty exact text identifying
the expected workflow-binding authority, not a value collected or inferred from
observation keys. `entries` is a required array. The carrier and every entry
are closed and reject duplicate JSON members. Each entry has exactly:

| Member | Value |
| --- | --- |
| `observation` | Nonnegative JSON integer indexing the original selected recording's observations before replay folding |
| `instance` | Existing FR-287 `{authority, kind:"workflow-instance", identity:[byte,...]}`; authority equals the independently selected carrier authority and identity is exact nonempty opaque bytes |
| `activation` | Nonnegative JSON integer indexing the same original `lifecycle.prefix`, naming the genuine matched native workflow `StepKind::Activate` occurrence that started this lifetime |

Indices must be exactly representable and fit the existing observation/prefix
indexing and invocation limits. No native ordinal, generation, supplied state,
expected result or extra identity component is admitted. Entry order is retained
in request echo and canonical meaning, but gives no native instance order or
causal edge. Resolve entries by explicit `observation`, never by zipping arrays,
sorting keys or aligning role populations with instances.

`workflow_bindings` is legal only on an on-each recording-mode
`global-conformance` item. Origin requires `execution_instance` and the equal
recording header, and forbids this carrier. On-each forbids selected
`execution_instance` and the origin header. Model-only/global enumeration,
finite replay and other item kinds forbid `workflow_bindings`. Wrong-route or
activation-form placement refuses `invalid-request` at the item member before
execution. Supplied null is malformed, never an absent selection.

Each admitted on-each observation requires its own typed `instance` and exactly
one selected entry, including every original array index of an equal full-key
replay. An empty recording may select `{authority, entries:[]}`; it binds no
workflow and mints no per-instance result. Missing carrier or required entry
leaves relationship authority unavailable: preserve independently decidable raw
rows on incomplete-input with no instance summaries/global proof. It neither
defaults a key nor supplies Pending, and waives no coverage/closure rule.

The expected authority and opaque keys are the original runtime producer's
explicit trusted selection, under the existing runtime-input boundary. This
adds no credential/signature mechanism. Parsing a recording or matching an
activation does not certify who issued its bytes. Neither recording/document
identity, closure, role population, payload, display name nor native ordinal
may fill in or override the selection. Preserve the selected authority and
exact three-field key separately from its validated lifetime relationship.

For `{observation:i, instance:K, activation:a}`, compare the selected and
observed keys exactly, then admit the relationship under the original selected
protocol/model or admitted-package subject, bindings, memory, spent budgets and
cancellation. Uniquely match the existing raw full native steps and computed
concrete state keys; step `a` must be genuine on-each workflow Activate. Its
owner-provided `started_instance()` follows the newly created instance only as
an internal coordinate. The lifetime is that specific activation occurrence,
from its genuine post-state through its removing/finish transition, inclusive,
or through the exact final horizon while live. Exclude every later transition,
even a new activation reusing the ordinal and equal trigger record. Immediate
normalization/removal authorizes no later reused-ordinal action.

Observation `i`'s original lifecycle-bound action/delta must belong to that
lifetime and actual workflow. One complete external key names one lifetime in
this invocation; one lifetime has one complete key. Multiple observations and
replays may select that same pair. Rebinding the key after removal or supplying
two unequal keys for one activation occurrence is contradictory evidence.
Different activations with equal payloads/reused coordinates require their
separately supplied distinct external identities. FR-287 equality is unchanged;
the observation and activation indices are relationships, not key components.

Unavailable prefix, missing/nonunique authentic successor or missing action
coverage leaves authority incomplete. Explicit out-of-range selectors,
non-Activate claims, duplicate entries for one observation, wrong-lifetime
actions or contradictory key/lifetime bindings produce the existing precisely
typed evidence refusal at `/request/items/<item>/workflow_bindings/...`,
retaining independently known rows. Wrong authority/kind points to that key
component; unequal opaque bytes point to the selected entry's
`/instance/identity`. Shape errors use existing `missing-member`, `invalid-value`
or `unknown-member` as applicable. Recording-side contradictions retain their
recording-relative locus and ordinary recording admission rules.

Retain the exact typed selection in the existing item selection/options,
admitted recording request, source/package construction, request echo and
DeclaredMeaning/canonical invocation. Mutating expected authority, opaque key
or either selector changes invocation meaning and prevents reuse of an earlier
persisted result. Preserve original document bytes/provenance: equal index or
payload in a replaced prefix cannot reuse the relationship. The admitted
package route uses its own original package/evaluator/dependency borrows and
bounded matcher, with no source recompilation or facade.

Direct batch, population and incremental recording entry points carry the same
two conditional selections: optional selected origin key and optional selected
workflow carrier. Origin requires the key and no carrier; on-each requires no
origin key and admits its explicit carrier when available. Wrong arms refuse.
Missing on-each selection is not inferred from bytes/population. Direct inputs
without the original native subject/prefix authority can check shapes, key
comparisons and raw obligations but cannot authenticate lifetimes or publish
lifecycle summaries. Incremental assessment retains the original full recording
and binding carrier; not-yet-read entries await evidence rather than rebinding
indices or deriving keys from a shorter prefix. Retain admitted relationships
under the original operation for read-back without rerunning the engine.

**Coverage limit.** This carrier establishes identity-to-lifetime relationships
only. It is not a raw recording fact covering native workflow Activate. No
admitted workflow-start observation arm has yet been identified by this
contract. Compensation `activate.evidence` remains a folded compensation delta
and is not that arm. Unchanged bidirectional coverage therefore keeps actual
on-each summaries unavailable until genuine original-owner workflow-start
evidence is supported. No inferred coverage exception or partial promotion is
introduced; all original effect/template/registration, causal and final-horizon
checks remain required.

### Document admission refusal on a native item

When an admitted native analysis item is declined because its selected
[FR-739 finite trace population](../analysis/FR-739-supply-and-read-a-declared-finite-trace-population.md)
fails admission, the tool SHALL carry the admission diagnostic in that item's
existing `diagnostics` array (FSL FR-621), beside its terminal `record`.
The entry SHALL use the existing native `OutcomeDiagnostic` member contract
of [FSL FR-286](ix://agent-ix/filament-spec-language/FR-286), including its
typed `locus`, rather than the provider diagnostic's member contract.
The item's `record.diagnostic` SHALL remain the closed FR-331
`{code, cause, detail}` cause, without a `locus`, `message`, `details` or
other added member. This composition changes neither the item's settlement
owner nor its category, terminal cause, admitted request or accounting.

For this admission refusal, `item.diagnostics` SHALL contain exactly one
native entry for the admission owner's first reported failure. Its `code`
and `cause` SHALL equal the terminal diagnostic's code and cause. Its
`message` SHALL retain the admission owner's original human message
unchanged, and its other members SHALL follow FSL FR-286's existing native
diagnostic rules. In particular, native `details` is not a copy or an
extension of terminal `detail`. The tool SHALL NOT append a second entry
for the same failure or also put it in the document-level `diagnostics`.
The enclosing request remains admitted; unrelated items and independently
reported document diagnostics retain their existing settlement and order.

The native entry's `locus` SHALL be the `document` form of
[FSL FR-267](ix://agent-ix/filament-spec-language/FR-267) and
[FSL FR-663](ix://agent-ix/filament-spec-language/FR-663), with every member
those requirements assign. It SHALL retain the selected population's
provisioned document identity, the actual retained caller path and the
exact RFC 6901 pointer relative to the population document. A retained
path SHALL NOT be replaced with `null` or reconstructed from the document
identity. The writer SHALL use the existing null conditions for `document`,
`path`, `object` and `member`; it SHALL NOT fabricate a source region,
snapshot object, outer-request pointer or `detail.document_pointer`.

When the item has no such admission diagnostic, this rule adds no entry.
FSL FR-290's unusable-provider-counterexample `{code, cause, reason}` item
diagnostic keeps its existing applicability and spelling; it is not converted
to a native admission diagnostic. A population admission decline does not
also claim that a provider returned an unusable counterexample.

### Worked population refusal carrier

An admitted item selects the provisioned population identity
`{"authority":"test","identity":"population"}`, supplied under caller
path `inputs/population.json`. Its second trace repeats the first trace's
identity. Suppose the admission owner reports its first failure as
`invalid_runtime_input`/`invalid-value`, message `duplicate trace identity`,
at `/traces/1/identity`. Its native diagnostic has no other applicable
detail or hint. The exact native entry carried once at
`items[0].diagnostics[0]` is:

```json
{"cause":"invalid-value","code":"invalid_runtime_input","details":null,"locus":{"kind":"document","document":{"authority":"test","identity":"population"},"path":"inputs/population.json","pointer":"/traces/1/identity","object":null,"member":"identity"},"message":"duplicate trace identity"}
```

The example fixes the admission owner's input message for this projection
check; it does not define a new message catalog. The terminal record keeps
its own `declined` result and existing cause/detail, with no locus injected
into `record.diagnostic`. The root `diagnostics` receives no copy. If the
same population was supplied without a caller path, the locus has
`path:null` and otherwise retains the same document identity and pointer.
Changing the selected document, replacing the pointer with a pointer into
the request, dropping the known path, changing the original message, or
duplicating the entry breaks the composition contract even if the result
still says `declined`.

### Protocol-analysis conformance bridge

The conformance corpus's `tool/protocol-analysis` subject uses this public
source-backed request route for FR-174 projection and FR-175 realizability.
It maps the shared context of `proposals/protocol-analysis/vectors.json` as
follows; this mapping adds no product request members:

- `program.source` names the exact prelude followed by the row's
  `protocol_source`, with source identity `pkg`.
- `models` names the context's complete imported model;
  `documents` names its initial snapshot.
- `subject.initial_states` and `subject.universes` both select that snapshot
  by its stated authority and identity. The snapshot's complete populations
  provide the stated `cells/c` and empty `idles` universes.
- `subject.protocol` selects `Flow`, its `over.reference` selects `cells/c`,
  and `roles` maps each context role to its explicit model binding. The
  context's empty capacity bindings, memory selections and proof bounds map
  to `subject.protocol.capacities: {}`, `memory: []` and
  `subject.proof_bounds: []`.
- The sole item's `kind` is `local-projection` or `realizability`, `claim` is
  `Flow`, and `assessed_root` is the row's explicit assessed root. Its
  `temporal.profile` and `max_depth` retain the selected profile and bound;
  realizability also supplies `max_history`. Projection supplies
  `options.role: "Warehouse"`. Realizability supplies `role_knowledge` and
  `environment` as JSON-encoded strings in `options`, preserving `null`
  versus `[]`. The request's `require_certified: false` permits the authored
  exhaustive, uncertified proof result.

The corpus compares a projection of this route's public outcome item, not
the separate native-result writer's bytes. The projection and independently
derived expectations are defined by the
[conformance-corpus bridge](../../../proposals/conformance-corpus-v1/README.md#protocol-analysis-and-cst-subjects).
It retains the result label, counterexample kind, decisive element and
trace position, and settlement cause. Absent optional members are `null`.
Selecting `max_depth: 1` must retain a non-conclusive bounded result, and
unstated realizability role knowledge must remain non-conclusive; neither
may be promoted to `proved` by this mapping.

### Context-bound planner settlement

An admitted native analyze operation may settle a selected composition from
an FR-492 settlement document. The selected request index names an existing
effective composition request, including its original component requests;
it does not authorize a caller-created item. Source and admitted-package
routes retain their original package, dependency and document owners, the
effective profile/override certification policy and the original cumulative
native accounting owner throughout binding, admission and settlement.
FR-492 "Context-bound composition" defines full pair/key matching and the
separate planner work bound.

Canonical request meaning SHALL preserve the authored selections and all
effective request echoes as distinct ordered sets, with their original
resolver provenance. Derived component requests do not make a request invalid
merely because their count differs from the authored selection count.
Required-item status comes from that same derivation provenance, not an
unrelated authored item's array position. The native persisted-result reader
checks actual retained package and document bytes: an older result is refused
at `/meaning` after the bytes of a snapshot or universe change under its
unchanged document label.

### Abstract protocol selection and replay

A native refinement item's `temporal.abstract_subject` may carry `protocol`
in the existing strict protocol-selection spelling `{protocol, over, roles,
capacities}`. The declaration owns the abstract package, protocol clause and
role bindings. Its actual abstract models and documents own admission of the
selected object instance and capacities. The producer SHALL retain the
admitted selection and binding in its request echo, canonical identity,
checking and replay, including after checked-package admission. It SHALL
refuse an unresolved owner, changed declaration role binding or unsupported
override before execution; it cannot substitute the concrete/root model.
Model-only refinement keeps its existing shape when `protocol` is absent.

The native refinement result retains the actual typed replay settlement
according to FR-379 "Native replay result". The public outcome schema and
its strict reader admit the three statuses with their actual cause or limit,
and retain a protocol-refinement target. A synthetic success Boolean is not
replay evidence.

## Result schema

A supplied-closure result SHALL use the ordinary `filament-outcome/1`
Analyze writer and preserve the original admitted item and subject.
FR-338 acceptance settles `proved` with basis `exhaustive`,
certification `certified` and `checking: "checked"`. The checker derives
the certificate identity from the admitted artifact using the compact
envelope's identity rules. The route
SHALL attribute acceptance through the product's existing selected-route
execution receipt. Only the checker acceptance event can authorize
that attribution. The artifact's contents and a producer receipt convey
no acceptance event.

An admitted closure rejected by the checker settles `inconclusive`
with the existing `certificate-rejected` rule and locus. A typed stop
settles `incomplete` with its original limit, deadline or cancellation
cause. A request or artifact admission failure retains its applicable
typed refusal. These outcomes SHALL carry no accepted-check receipt or
certified proof for the supplied artifact. The result SHALL expose
actual checker work and omit producer exploration statistics. The
ordinary output SHALL neither copy the supplied proof into the output
nor publish another proof artifact as a side effect of this route.

The `checking` item member reports `checked` when independent verification
completed, including when the check rejected, and `not-checked` otherwise.
A proof that the ordinary native engine returns without a check is
uncertified. The actual basis, scope, findings and concrete counterexample
remain available. A native provider may still perform validation essential
to deciding the exact answer. The request's certification policy governs
acceptance and never starts evidence construction on its own.

The ordinary native source invariant route may prove its finite model by
induction under FSL FR-951. When the effective policy allows uncertified
proofs, the result uses basis `{"type":"finite-induction"}` and reports
`not-checked` and `uncertified`. When the policy requires certification,
it settles `inconclusive` with the `proof-not-certified` cause carrying
the same basis and `uncertified`. Neither form carries exploration
statistics, a certificate or replay. Selecting `evidence: checked` uses
FR-951's checked route. The FR-331 provider envelope does not admit the
finite-induction basis.

An Analyze request for an FR-363 parameterized safety proof SHALL identify
the original checked source, target claim, strengthening invariant and
universal population binding. It SHALL explicitly select independent
checking to request certification. The result SHALL retain the checked
parameterized scope and the acceptance event when the checker accepts the
derivation. It SHALL distinguish that scope from an inductive result over
one fixed population, even when both use the same target assertion. It
SHALL omit exploration counts for a derivation that explores no states.
FSL FR-1064 owns the checked parameterized proof selection and scope. FSL
FR-620 and FR-621 own their closed, versioned request and result encodings.

The analyze result is a `filament-outcome/1` document, so its schema is the
one published for that format: `urn:filament:outcome:1` (JSON Schema draft
2020-12), which the language implementation publishes with the outcome
document it describes (FSL FR-286 "Published schema"). That schema's
`analyze` branch, selected by `operation` `analyze`, requires the
`aggregate` and `registry` members and describes each result item, the
`simulation` item included, with every member "Result items" lists, in
FR-331's spellings. The native item diagnostic composition above uses that
same outcome schema and native diagnostic definition; it adds no member to
the provider `DiagnosticCause` schema. It closes every object whose member names the format
fixes, and describes a map keyed by names the program declares with
`additionalProperties`. The language implementation's completeness test
fails when a member in a writer's declared member list is absent from the
schema (FSL FR-286-AC-31). It guards the members each writer declares; a
writer that emitted an undeclared member would fail that writer's own
member-list test, not the schema test. A second analyze-only schema is not published: it would
describe the same bytes twice and could drift from the first. A tool that
writes an analyze result conforms only if every result it writes validates
against `urn:filament:outcome:1`; a tool that reads one may validate it
before reading.

For linked proof records, the shared outcome schema SHALL admit exactly the
FR-331 `trust_assumption` and `failure_detail` payloads under the item's
accounting. A native item record uses `kind` for the outer cause tag and
retains the exact inner evaluation-stop payload. Preserve the checked locus
and original FR-272 diagnostic, when present, without converting the stop
to the process-limit arm. Under the existing item artifact projection, retain
the generated member and its source map and recorded rule-premise sites,
including when a later stop leaves the artifact without a verdict. In the
`generate` branch, a linked `requires-bound` item retains the same optional
`bound_site` as its FR-331 disposition under `record`, with no fabricated
diagnostic or artifact. The strict native reader applies FR-331's route and
settlement checks in addition to the schema's closed member shapes.

Text for a proof identifies a rule-only check or names the linked function,
and renders the recorded rule premises as “Required by the rule”. Text for
a record with replay trust states “Replay assumes the user code runs as
written. The runner guards against mistakes and resource overruns. Code
written to deceive the tool can invalidate this observation.”

The result's bytes are its RFC 8785 canonical encoding: at every depth an
object's members are in ascending order of their names' UTF-16 code units.
The member order of the request carries no meaning wherever the result
does not depend on it: an admitted request and any permutation of its object
members give byte-equal results, and so does a refusal whose named defect
does not depend on request order. Two refusals depend on it by their own
rule and legitimately change with a permutation: one that names the first
defect in request order where its requirement says so (FSL FR-1031
refuses a `refinement_transfer` request at its first defective member in
request order), and one that keeps several defects in the order the reader met
them. The key order is UTF-16 code-unit order, which differs from UTF-8
byte order for a key holding a supplementary character against one holding
a character from U+E000 to U+FFFF.

## Finite-replay disposition

When an admitted `finite-replay` item reports a supplied-trace decision, the
writer SHALL include `disposition`, composed from the existing
[FR-352](../foundation/FR-352-mint-native-run-result-witness-wire.md) stage,
category and payload members and the analysis settlement `basis` below.
The item's FR-331 terminal record, trace identity, step count, diagnostic,
counterexample and replay status remain unchanged. The disposition describes
this supplied trace only; it claims neither exhaustive protocol exploration
nor satisfaction of an unevaluated temporal formula.

| Supplied-trace decision | `stage` | `category` | Payload | `basis` |
| --- | --- | --- | --- | --- |
| Bare protocol claim: every supplied step replays and no protocol expression is undefined; no required temporal clause was evaluated | `evaluate` | `success` | `truth: true`; `outcome: {"kind":"completed","value":{"kind":"boolean","value":true}}` | `closed-scope` |
| Trace read or replay declines as invalid input | `admit` | `refusal` | `refusal` with the actual diagnostic `code` and `cause`; its `fields.position`, when present, is the step index as a canonical unsigned decimal string and `fields.path`, when present, is the original trace-document JSON Pointer | `unavailable` |
| A protocol expression is undefined at a replayed state | `evaluate` | `violation` | `truth: false`; `outcome: {"kind":"undefined","reason": <actual FR-100 reason>}` | `decisive-counterexample` |
| A required temporal clause was evaluated and decides the item | the existing evaluated-clause stage | the deciding clause's category | the complete existing FR-352 temporal disposition, including its actual `temporal` row and applicable `truth`, `outcome` or fault | the deciding clause's basis |

The bare-success row applies to the empty trace and to a valid prefix that
ends before the protocol finishes. Its completed Boolean is the result of
checking the supplied prefix, not a temporal evaluator reading. For each of
the first three rows, `temporal` is absent: a writer SHALL NOT synthesize a
`holds`, `violated` or `undefined` temporal row when no temporal clause was
evaluated. `refusal` is absent in the two evaluated non-formula rows;
`truth` and `outcome` are absent in the declined row. Omitted `position` or
`path` stays omitted; no position, pointer or reason is inferred. An undefined
protocol expression retains its actual `where` and complete counterexample
in the terminal record and item respectively.

The existing FR-352 member vocabularies and typed writer remain the wire
authority; this table introduces no new disposition kind or trace format.
Pre-execution document-admission and negotiation failures retain their
existing FR-331 records and diagnostics; the table does not assert that a
trace ran on those paths. A backend fault retains its original typed fault,
never a completed Boolean or invented temporal result. Source and admitted
package routes SHALL use the same rows. The corresponding FSL requirement
is [FR-941](ix://agent-ix/filament-spec-language/FR-941).

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-520-AC-1 | A `native-analyze/1` document with one item naming a holding temporal clause gives one result item whose `request` is a valid FR-331 request item with `request_index` 0 and explicit limits, whose record is `proved`, and whose `accounting` is a valid FR-331 accounting record. | Test (TC-1080) |
| FR-520-AC-2 | An item carrying `request_index`, `extent` or `candidates` refuses the whole request with `invalid-request`, exit `20`. | Test (TC-1080) |
| FR-520-AC-3 | A refuted item carries its concrete counterexample. An independently reproduced counterexample also carries its replay target. Every category and terminal record label in the result is registered by FR-352. | Test (TC-1080) |
| FR-520-AC-4 | An item selecting partial-order reduction for a bounded MLTL claim settles `inconclusive` `reduction-not-preserving` while the request's other items settle as they do alone. | Test (TC-1080) |
| FR-520-AC-5 | A `native-analyze/1` request whose program declares `a div 2` with no law header and carries `"integer_division": "floor"` compiles its program and settles its items; without the member it refuses the whole request `missing_declaration`/`missing-selection` at the `div` with no item settled; with `"integer_division": "ceiling"` it refuses `unknown_profile`/`unsupported-selection` before any source is read. | Test (TC-1654) |
| FR-520-AC-6 | A request whose `subject` carries `protocol` `{"protocol": "SB", "over": O, "roles": {"w": B, "c": B}}` (`O` the `core` object reference, `B` a `model-binding`) and whose `memory` selects `SB::Both` as `tso` gives an item whose FR-331 request item carries `temporal.subject.protocol` with its `over` binding and the effective model; the binding with an unknown member refuses the whole request `invalid-request` naming it; the same claim with no `protocol` member is a model-subject item. | Test (TC-2005) |
| FR-520-AC-7 | A `native-analyze/1` request whose `package` is `{"directory": "handoff"}`, naming a handoff directory holding `checked-package.json` and `identities.json`, is admitted; one whose `package` is `{"file": "package.json"}` refuses `invalid-request` naming `file`; the directory with `identities.json` removed refuses `invalid_package`, `missing-file`, naming `identities.json`; with `identities.json` replaced by `{}` it refuses `invalid_package`, `malformed-file`; with `equality.json` removed it is admitted, and with `equality.json` replaced by `not json` it refuses `invalid_package`, `refused-file`. | Test (TC-2009) |
| FR-520-AC-8 | FR-520-AC-1's result validates against `urn:filament:outcome:1` and equals its own RFC 8785 re-encoding; the same result with `/items/0/request_index` removed fails validation at `/items/0`, with `/items/0/category` set to `"proven"` fails at `/items/0/category`, and with `aggregate` removed fails at the root pointer; FR-520-AC-1's request, and FR-520-AC-2's request whose item carries only `request_index`, each written with the members of every object reversed, give byte-equal results; the result of an FSL FR-990-AC-1 `global-conformance` item (with `obligations`, `closure` and `global`), of an FSL FR-990-AC-3 item with `recording`, and of an FSL FR-634-AC-1 `simulation` request each validate, the simulation item with `findings`, `coverage`, `traces` and `frontier`; the simulation item with `findings` removed fails at `/items/0`. | Test (TC-2096) |
| FR-520-AC-9 | Over FR-652-AC-1's `Braking` item whose `inductive-enclosure` entry carries no certificate: without `require_certified`, and with it `false`, the record is `proved`, `uncertified`; with `true` it is `inconclusive`, `proof-not-certified` with `certification` `uncertified` and no `certification` member on the record; `"require_certified": "yes"` refuses `invalid-request`, exit `20`, naming `require_certified`. | Test (TC-2116) |
| FR-520-AC-10 | Over FR-652-AC-1's `Braking` item, a request using a checked package whose lock contains `{role: "assurance_profile", definition: {authority: "agent-ix", identity: "filament.assurance.certified/v1"}}` or using a `program` that compiles to that lock, an absent `require_certified` settles the uncertified proof `inconclusive` with `proof-not-certified`; explicit `false` settles it `proved`, `uncertified`; explicit `true` settles it `inconclusive`. | Test (TC-2116) |
| FR-520-AC-11 | Source and checked-package `native-analyze/1` requests admit the exact FR-331 `diagnostics.load_buffering` grant, including zero and u64::MAX canonical strings. Missing, extra, numeric, negative, leading-zero or overflowing grant members refuse the whole request `invalid-request`, exit `20`, naming `diagnostics` and the offending member. A required pre-check without the grant refuses before applicable dispatch; a legacy request without required diagnostic work remains admitted without it. | Test |
| FR-520-AC-12 | Two applicable result-settled items share one diagnostic owner across their invocations and contexts: retained storage is reserved and released with its owner, usage snapshots stay within the grant, and only expansion candidates reset per expansion. Each carries FR-331's completion stream and retained-byte snapshot, including incomplete with its actual structured cause when a bound stops work or context is unavailable. Nonapplicable and disposition-settled items have no stream; absence establishes no completion fact. | Test |
| FR-520-AC-13 | Varying the diagnostic grant or stopping only diagnostic work preserves the native verdict, obligation and request semantic identities, verdict usage, proof basis, counterexample, evidence and warning endpoint identities. An exhausted frontier completes; an unexhausted frontier retains validated pairs and reports incomplete even with no warnings. A zero storage or candidate allowance completes only when no corresponding capacity is needed. Genuine verdict-phase cancellation retains its existing authority. | Test |
| FR-520-AC-14 | A `native-analyze/1` request may carry `invocation`, exactly the four labels `authority`, `identity`, `revision_namespace` and `revision` of FR-012's `DocumentRef`. When an analyzed item emits a function-target replay from its counterexample, the request's invocation is carried unchanged as `replay.invocation` and as `replay.source.invocation` on the `Witness` or `Input` source arm; the two replay references are equal. No identity is synthesized from the package, source, request id, snapshot or transcript. A non-function replay carries neither invocation member. This criterion does not change direct `ClaimFree` function replay requests: they carry `replay.invocation` without `replay.source.invocation`, per FSL FR-071. | Test |
| FR-520-AC-15 | The worked population refusal has exactly one native diagnostic at `items[0].diagnostics[0]`, retaining the stated code, cause, original message, selected document identity, caller path and population-relative pointer. No copy appears in root diagnostics and no locus is injected into the closed terminal diagnostic. Independently changing document identity, pointer, known path or message, omitting a required Document-locus member, or duplicating the native entry fails the contract; supplying the same document without a path retains the identity and pointer with `path:null`. A well-formed population adds no admission diagnostic, and an existing unusable-provider-counterexample diagnostic retains its separate `{code,cause,reason}` spelling. | Test |
| FR-520-AC-16 | A `native-analyze/1` source request carrying `clocks` `{"events":{"kind":"event_position","sequence_authority":"events"}}` over `temporal Unused using ep over (s: Sample) clock "events" on origin {...}` compiles the clause with an `event_position` binding named `events` and settles the item; the same request without `clocks` refuses `invalid-request`, exit `20`, `details.cause` `missing-clock-selection`; `clocks` beside `package` refuses the whole request `invalid-request`, exit `20`, naming `clocks`. | Test (TC-2120) |
| FR-520-AC-17 | A request whose `extensions` member supplies one valid FSL FR-660 entry is admitted on the source route, where the unit that selects it compiles, and on the package route, where the entry is the definition catalog the package is read against. Over the checked package of FSL FR-660-AC-1's `retention` unit extended with `function Small using v(n: Int[0, 9]): Boolean pure { n <= 9 }` (which selects `agent-ix`/`ext.retention`), the package request carrying FR-467-AC-1's `retention` entry and the item `{claim: "Small", kind: "value-validity"}` is admitted and settles that item, and the same request without the entry, or with only `agent-ix`/`ext.other`, refuses at the catalog link. An entry missing `file` (FSL FR-660-AC-4) refuses `invalid-request` at stage `request`, naming the member `file` of that entry, on both routes before any file other than the request is read. | Test (TC-2120) |
| FR-520-AC-18 | A selected `SysAGRely` source or admitted-package invocation binds settlement to its original effective component requests, document provision, effective certification policy and spent native accounting owner. Its canonical request includes authored selections and all effective derived echoes despite unequal counts, with required status from resolver provenance. Changing only same-label snapshot/universe bytes causes the native persisted-result reader to refuse the earlier result at `/meaning`; arbitrary uncertified FR-492 premise pairs establish no historical byte provenance. | Test |
| FR-520-AC-19 | A source or admitted-package protocol refinement retains `temporal.abstract_subject.protocol`, its declared owner/clause, exact role bindings, admitted object/capacities and abstract initial states through echo, canonical identity, checking, replay and output generation. Changed owner/clause/role selections refuse before execution, an unsupported package execution path is not replaced with root-model execution, and model-only requests remain valid with no protocol member. | Test |
| FR-520-AC-20 | Source and admitted-package finite replay of an empty or valid nonterminal bare trace publishes the exact bare-success disposition row, without `temporal`. A malformed or stale trace publishes the declined row with its actual code, cause and present position/path fields; an undefined protocol expression publishes the generic violation row with its actual reason, where and counterexample. A deciding temporal clause retains its existing complete disposition. No row fabricates a temporal evaluation or changes the terminal result, replay status, trace or step count. | Test |
| FR-520-AC-21 | The public analyze route over an infinite-trace claim and no external provider, selected with `engine_set: "empty"`, settles `unsupported` and names the missing `temporal-satisfaction` capability. `engine_set: "linked"` retains the linked registry, and an absent selector preserves existing caller options. Invalid selectors refuse `invalid-request` before stage execution. Prove and generate retain their closed shared-member sets and refuse this analyze-only member. | Test |
| FR-520-AC-22 | An origin recording item carries the selected typed execution_instance in request identity/echo and admits only the equal FR-737 header key. Missing binding, wrong authority/kind, opaque-byte substitution and a textual instance refuse at their member; source/package and empty-observation routes never derive an instance from recording identity or closure. | Test |
| FR-520-AC-23 | Source and admitted-package on-each recording items retain selected authority and per-observation opaque keys bound to genuine original-prefix activation occurrences/lifetimes in request echo and canonical meaning. Equal trigger records and reused native ordinals do not merge lifetimes; authority/key/selector mutations prevent reuse of earlier results. Missing selection or native authority retains known rows on incomplete-input, while contradictory selected identity/lifetime evidence refuses at its exact member and wrong-route placement refuses invalid-request. No identity is derived from recording, population, payload, index or ordinal. This relationship carrier does not cover workflow Activate as a raw fact: summaries remain unavailable pending genuine workflow-start evidence under unchanged bidirectional coverage. | Test |
| FR-520-AC-24 | `native-analyze/1` refuses an item carrying the prove-only `state_constraint` member as `invalid-request`, exit `20`, naming `/items/<i>/state_constraint`; `native-prove/1` admission of that member is limited by FR-833-AC-33. | Test (TC-218 SC-08) |
| FR-520-AC-25 | The shared native outcome preserves typed linked stops, their phase and evaluator locus where applicable, replay trust, generated member references and the optional generate bound site. The schema refuses extra fields on the closed arms and the reader refuses them on inapplicable routes or settlements. Text preserves the same checked names, scope and trust assumption. | Test |
| FR-520-AC-26 | For the native FR-412 stationary-survival profile, a required `computed` item with verdict `proved` satisfies aggregate success when `require_certified` is false; verdict `refuted` does not. With `require_certified` true and checking omitted, the result is `inconclusive` with `proof-not-certified`. An accepted explicit check preserves the claim verdict: a holding value is `proved` with a checked `exact-value` certificate and `certified`, while a refuting value is `refuted` with its `computed` payload retaining the checked exact value and `refuted` verdict. A selected evidence refusal is `inconclusive` with `certificate-rejected`, distinct from the unchecked `proof-not-certified` disposition. Evidence writing alone leaves checking off, and checking supplied evidence alone writes no certificate. Other profiles keep the existing aggregate and certification behavior. | Test |
| FR-520-AC-27 | The same native safety request reports its ordinary verdict and `checking: not-checked` without constructing proof evidence or starting its independent checker. With the opt-in it reports the completed check and its actual certification. A native counterexample is returned in either mode, and only a reproduced independent replay carries a replay receipt. An ill-typed option refuses before item dispatch. | Test |
| FR-520-AC-28 | An ordinary source invariant established by native finite induction (FSL FR-951) reports `checking: not-checked`. When the effective policy allows uncertified proofs, it settles `proved` with the closed `finite-induction` basis and `uncertified`. If certification is required, it settles `inconclusive` with `proof-not-certified` carrying that basis and certification. Both omit exploration counts, a certificate and replay. An explicit check uses FR-951's checked route. A provider submission cannot claim the finite-induction basis. | Test |
| FR-520-AC-29 | The ordinary Analyze entry with its producer disabled accepts a valid bound compact native closure through `native-analyze-closure/1` and writes a certified exhaustive proof with the checked artifact identity and checker acceptance event. Changing only the artifact path preserves the original request binding. Changing the selected source, initial state, claim or effective original limit refuses a stale binding before checker traversal. A malformed wrapper, unsupported version or wrong certificate family refuses before proof checking. A `native-analyze/1` request carrying `closure` refuses. | Test |
| FR-520-AC-30 | With producer execution disabled, deleting a required row from an admitted closure yields `inconclusive` with the existing rejection rule and locus. Bound, deadline and cancellation controls give typed incomplete outcomes. None starts an engine search, emits an accepted-check receipt, publishes a proof artifact or reports producer exploration statistics. | Test |
| FR-520-AC-31 | The linked Analyze product reports the accepted universal mutex proof with its original source and claim, a typed universal population scope and checker acceptance event, with no exploration counts. The fixed-population result for the same assertion has its fixed scope. Its reader refuses a universal scope on the fixed route. An invalid parameterized derivation or a request that omits independent checking yields no checked proof receipt. | Test |

## Dependencies


- FR-331 owns the item, record, counterexample and accounting spellings;
  FR-352 owns the kind registry; FR-382 owns `reductions`.
- FSL FR-286 publishes the `filament-outcome/1` schema
  `urn:filament:outcome:1` the result validates against; RFC 8785 fixes its
  canonical bytes.
