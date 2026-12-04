# Complete-V1 conformance corpus v1

This proposal defines the wire shape owned by QSpec FR-336. `schema.json` is
the closed Draft 2020-12 structural schema identified by
`filament.conformance-corpus/v1`.
`fixtures/complete-v1.json` contains the formatter example and positive and
refusal source vectors for the 13 section-1 V1-SRC capabilities and the 34
section-2 V1-TYPE capabilities. Section 3 has pairs for 27 grounded V1-EXPR
capabilities and records two missing public routes below. Section 4 has 21
monitor/source pairs with five gaps listed below.
Grounded backend/tool pairs cover V1-BACK-005,
V1-BACK-025, V1-TOOL-002, V1-TOOL-004 and V1-TOOL-010. The Protocol section
lists the seven grounded protocol pairs.

The corpus has four top-level members:

- `contract_version` selects this exact contract.
- `vectors` contains each vector's `id`, `capability_id`, `class`,
  `subject`, `applicability`, `input` and `expected` members. `subject`
  names a consumer type and its operation. `input.files` names source,
  model, operation-input, `call`, `object-context`, `population`,
  `replay-request` or `bytes` files by path relative to the corpus root. The
  corpus-owned `$defs.InputValue` and `$defs.CallInput` define test harness
  input values and calls; a subject's requirement maps those values to its
  existing typed API and does not add fields to a product request wire.
  `accounting` limits use canonical unsigned decimal strings so the corpus's
  canonical JSON does not round large `u64` values; the adapter parses and
  range-checks them before constructing the typed call.
  `$defs.InputValue` is a closed tagged union of Boolean, canonical Integer,
  canonical Reference, and named Population values. The `population` file is
  the consuming API's object-context document; FSL binds it to FR-106's
  `filament.state.snapshot/v1` document and resolves Population names only after
  admission. A `replay-request` adapter uses `$defs.ReplayRequest`, a closed
  request adapter whose 14 members map one-to-one to `ReplayRequestWire`.
  FR-323 source, target and result members are reused; other nested types have
  closed structural encodings with `snake_case` Rust fields, tagged variants,
  decimal-string integers and no unknown members.
  `obligation_identity.model` is required and nullable: `null` preserves the
  absence of an owning model (`None`), while a non-empty string preserves that
  exact model identity (`Some`). Missing, empty or differently typed values
  are refused; the adapter never invents a model identity.
  `$defs.ReplayProvisionPath` rows carry the document's `authority` and
  `identity` and a `bytes_path` to a sibling `bytes` file. The consumer reads
  raw file bytes into its typed provision. These are harness adapters, not
  product wires.
  `expected.disposition` is either `value` or `refusal`. `value` carries the
  operation's typed JSON result; `refusal` carries the typed code and cause,
  and may carry operation-defined details. A vector class of `incomplete`
  still expects the operation's typed refusal when that is the expected
  result. A `metamorphic` vector also names its `mutation_of` vector.
- `results` records prior subject/run/vector outcomes and artifact references.
  A consumer executing the corpus leaves this authored member unchanged.
- `coverage` contains `primary` capability entries, `criteria_rollups` and
  `consumer_rollups`. A primary entry's `applicability` declares the consumer
  types and semantic profiles required for that inventory capability.

## Source vector tracking

The following metadata tracks the current source-vector gap. Expected refusal
details contain only fields defined by the compiler outcome.

| Vector | Gap reference |
| --- | --- |
| `V1-SRC-004-positive` | `G-205/QSL-1998` |

The SRC-016 missing-member refusal now passes its expected input-locus check
against FSL 0.3.0: `invalid_package` / `missing-member` returns the
`/typed_node_schema` pointer in the named extension-definition input. The
complete-v1 run in `results` records the passing vector. The overall corpus
remains not qualified because 10 other capabilities still fail.

## Type and model vectors

Type cases list their source, model, snapshot and call inputs. Sibling CLI
requests resolve source paths relative to the request file. Functions compare
typed values; clauses compare complete outcomes. Corpus model labels use
`filament` authority and domain identity; CLI models retain explicit labels.

Inheritance reads an original field backed by its redefinition. Systems inputs admit all five declaration kinds and bind Port
roles; retained derivations and Connection/Allocation binder checks remain
outside these cases.

Compile refusals use `native-run-result/2`. Native locations contain
`details.path`, `details.source` and `details.span`; imported locations use
`details.sourceIdentity` and line/column spans. CLI outcomes use diagnostic
`locus`. `expected.details.details` selects the command-error details member;
`expected.details.locus` selects a top-level locus.

The Section 7 inventory currently has 25 V1-BACK rows; only V1-BACK-005 and
V1-BACK-025 have primary rows and vectors here. BACK-005 records the current
named `prove` refusal before source reading; BACK-025 records the TLA+ export
pair. The other 23 Section 7 capabilities are not claimed as covered.

## Expressions, queries and contracts

State cases distinguish pre one, post three and immutable argument two. Capture retains the pre object. Frame inputs record writes and
creation/deletion inventories; a refusal grants one field under conflicting
receiver and every-object scopes.

Pure predicates read the selected state values. Their authored call ends
witness derivation with `closed-scope`; changed values supply false boundaries.
Clauses compare complete `native-run/1` outcomes. Source refusals cover forbidden
historical reads. Runtime wrong-anchor refusals remain a consumer gap because
full outcomes nest code/cause in diagnostics. Stage cases cover `source`,
`check` and `S6a`.

`V1-EXPR-027` evaluates concrete supplied collections without proving the
unbounded domain. Two pairs have no primary coverage:

- `V1-EXPR-028`: no grounded native carrier for general induction's base,
  step and order.
- `V1-EXPR-029`: no production composition provider for the required success
  and interface-mismatch pair.

## Temporal vectors

Temporal cases compare complete outcomes for operators, clocks, captures,
progress, closure, late data and partial valuations.
Source refusals cover profile, clock-role, capture and atom admission.
False traces are violations; unresolved prefixes stay pending.
Infinite-profile trace success is tested, never proved.

Lineage and runtime binding-refusal projection remain gaps. Completeness uses record traces;
uncertainty controls cover bounded points, half-open counter covers and interval
overrides.

Five pairs have no primary coverage:

- `V1-TEMP-017`: the CLI omits the repair ledger and predecessor identity.
- `V1-TEMP-019`: the corpus consumer does not admit the public TL-lowering
  result family.
- `V1-TEMP-023`: a normative model-proof envelope and package-consumer pair
  remain unserved; public analysis exists.
- `V1-TEMP-025`: controlled inputs and independent oracles for every analysis
  result label remain unserved.
- `V1-TEMP-026`: no public configuration for the conditional empty liveness
  registry is grounded.

## Section-8 evidence-backed vectors

The current fixture has runnable CLI pairs for V1-TOOL-002 (the analyzer's
successful result and the named `prove` unsupported result), V1-TOOL-004
(format success and its syntax refusal), and V1-TOOL-010 (analysis success and
the named `generate` unsupported result). The refusal for `prove` or `generate`
happens before a source is read, so its `details.locus` records the CLI
invocation as vector metadata; it is not presented as an output source locus.
The expected code and cause remain the CLI's emitted values. A CLI `--example`
request is only scaffolding and is not recorded as an execution result.

These three rows are historical route snapshots, taken when `prove` and
`generate` returned `unsupported_operation` / `operation-not-routed`. They are
not the current driver behavior: driver main routes both verbs (an
unrequested `fsl prove` or `fsl generate` now returns `invalid-request`, exit
20). The route keys have flipped, so the expected outcomes of these vectors no
longer match driver main. A follow-up under STD-707 (and STD-706 for BACK-005)
regrounds them from the `native-prove/1` and `native-generate/1` contracts;
this change does not assert their replacement outcomes.

| Vector | Historical snapshot | Flipped by |
| --- | --- | --- |
| `V1-BACK-005-positive`, `V1-BACK-005-refusal` | `unsupported_operation` / `operation-not-routed` (`prove`) | `QSL-4095` (Done) |
| `V1-TOOL-002-refusal-prove-unrouted` | `unsupported_operation` / `operation-not-routed` (`prove`) | `QSL-4095` (Done); `QSL-66` is only the umbrella |
| `V1-TOOL-010-refusal-generate-unrouted` | `unsupported_operation` / `operation-not-routed` (`generate`) | `QSL-4100` (spec `STD-759`) |

The remaining section-8 rows have no vectors and no primary coverage. Each is a
recorded gap, not a guessed pair. Every recipe in the inventory states that it
claims no execution, and no corpus consumer operation exists for the subject
named below (the corpus has `language` compile/export, `runtime` run/analyze
and `tool` analyze/format/prove/generate only). The `_fsl-audit` register is
absent, so no register row is cited.

| Capability | Why there is no vector | Tracking |
| --- | --- | --- |
| V1-EVID-001 | SPEC DECISION: FR-310 and TC-230 define no attachment constructors or input wire for the typed graph entities. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `VER-4` owns the ledger breadth (`OBS-6` is not a direct flip) |
| V1-EVID-003 | The refusal mutates the corpus copy (drops `class` of vector 0) and the qualification-boundary missing-vector gap; the corpus has no consumer operation that validates a corpus or runs `xtask qualify`. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `VER-4`; `QSL-2049` is CI coverage |
| V1-EVID-004 | The scope/report comparison boundary takes typed statuses (`passed`, `unexecuted`, `unsupported`); the corpus has no scope-report subject or input kind. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `VER-4`; `QSL-603` Done |
| V1-EVID-006 | SPEC DECISION: FR-312 defines no lineage attachment constructors or wire. `replay-request.json` is a closed-shape example, not an executable lineage fixture. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `VER-4`, `IR-92` |
| V1-EVID-007 | Direct strict-reader input (the protocol-analysis `realizability-refuted` `expected` object, JCS-encoded) has no corpus subject; the clause-result adapter is unfinished. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `QSL-4097` (adapter dependency, not a semantic flip) |
| V1-EVID-008 | Same reader boundary for the protocol, collection (state-result case D) and temporal families; case D and the temporal constructor are Rust test builders, not corpus bytes. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `QSL-4097` |
| V1-EVID-009 | Case Z and its two reader refusals are Rust builders consumed by a direct reader; no corpus subject. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `QSL-4097` |
| V1-TOOL-001 | Rust library API (typed predecessors, compile-fail wrong-artifact case); not a corpus consumer. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `QSL-4095` is prove routing only |
| V1-TOOL-003 | The outcomes are assigned by FR-302-AC-1/2 (byte-identical CST; recovery edits and located spans, no package); the corpus has no CST parse subject or adapter. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-005 | SPEC DECISION: FR-304 defines no query constructors, renderer identities or request construction; `render` is unrouted in the inventory snapshot. No open owner exists for the decision itself. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-006 | Needs the driver's third-party process provider executable and its frame protocol; the corpus has no provider-configuration input kind. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-007 | FR-306-AC-4 assigns the outcomes (unknown argument exit 20, unsupported backend exit 21); the corpus has no `tool` run-with-engine subject or adapter, and its refusal form needs a code and cause the recipe does not spell. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-008 | Needs three sources under supplied library identities `L`, `Z` and main; the corpus input has no identity-labelled library kind. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-011 | Typed gate over two designated source provisions with `document_identity`; the corpus has no gate subject. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-012 | Typed gate over a child/parent profile edge; the compile half alone would not exercise the gate. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |


The Section 7 inventory has 25 V1-BACK rows. The remaining 23 pairs await
row-specific inputs and outcomes tracked by STD-758; they are not included in
the primary coverage or language rollup in the fixture.

Structural validation is not the entire admission rule. Before executing
any vector, a reader also checks that object keys are unique, identifiers are
in-domain and unique where they identify records, each vector names one
primary capability, its subject is included by its vector applicability,
rollups refer to listed capabilities, and the JSON document uses its
canonical encoding. A valid path whose file is absent is reported as that
vector's execution failure, as FR-350 requires; it is not a corpus preflight
refusal. These checks do not rewrite `results` or `coverage`.

The fixture `fixtures/replay-request.json` is a schema-valid example of the
closed replay adapter shape. Its function obligation has `model: null`
because no model owns that obligation. It is not an executable replay vector and
makes no qualification claim. The main corpus fixture covers the source and
type sections, 27 grounded Expression and 21 grounded Temporal capabilities,
plus the listed backend, tool and protocol pairs. Remaining inventory rows
stay outside primary coverage until grounded vectors are added.
FR-336-AC-1 still requires owners to cover every inventory capability with
positive and adverse or boundary vectors where applicable. The FSL runner
selects a scope from primary rows, then runs only vectors whose applicability
includes the selected FSL consumer, as specified by FSL FR-350/351.

## Protocol vectors

The corpus includes seven grounded declaration pairs: V1-PROT-001, 004, 005,
009, 010, 011 and 016. Their complete native sources compile through the public
`native-compile/1` request route. The positive oracles retain the complete
checked package, including typed roles, channels and controls. The adverse
sources exercise duplicate roles, an object used as a message payload type,
an undeclared channel endpoint, overlapping choice guards, an omitted parallel
join branch, a zero-progress repeat and a direct choice read of the input.
Each adverse oracle names the diagnostic code, cause and exact source region.
The zero-progress repeat's `unsupported_construct` is the required rejection
of that source form; it is not a claim that bounded iteration is unavailable.

The pairs were confirmed against the fixed FSL candidate at revision
`b9b95d3e4999b68859cd81345065fb49a43b9537`, reporting version `0.2.0`.
They establish declaration admission and rejection, not execution of runtime
bindings, delivery premises or recovery. No protocol capability is represented
by a generic unsupported operation or by an empty protocol.

The remaining 24 inventory rows are explicit input gaps and have no primary
coverage entry. The missing facts are:

| Capability | Inputs and oracle still needed |
| --- | --- |
| V1-PROT-002 | Two concrete role-instance/workflow bindings, their exact runtime identities and a located identity-substitution refusal (FR-050). |
| V1-PROT-003 | A complete component/endpoint model and exact role bindings, with an endpoint-substitution refusal (FR-050). |
| V1-PROT-006 | A recording retaining distinct send, receipt, message, delivery and attempt keys, and a kind-substitution refusal (FR-051). |
| V1-PROT-007 | A complete correlation relation, observed events and workflow bindings, plus a mismatching event's node and annotation locus (FR-051-AC-9). |
| V1-PROT-008 | An independently grounded sequence-specific adverse source and its required code/locus; the shared positive exchange alone does not constitute a pair (FR-052). |
| V1-PROT-012 | A finite dynamic role population and lifetime execution, with its bounds refusal (FR-171). |
| V1-PROT-013 | Concrete and symbolic capacity bindings with queue execution and the exact missing/invalid-bound refusal (FR-170, FR-785). |
| V1-PROT-014 | A complete explored subject, invariant/variant and termination/resource claim, with the required adverse outcome (FR-171). |
| V1-PROT-015 | A finite trace with causal edges independent of timestamp order, and a located invalid-edge refusal (FR-052). |
| V1-PROT-017 | Source, model, recording and premises distinguishing delivery cardinality, FIFO and duplicate delivery, with a diagnostic refusal separate from a channel-premise violation (FR-054). |
| V1-PROT-018 | Exact instance, guard and temporal-obligation activation bindings, with an activation-substitution refusal (FR-055). |
| V1-PROT-019 | Ordered immutable captures and an inclusive await-timeout boundary execution; compensation-deadline admission alone does not establish this behavior (FR-172). |
| V1-PROT-020 | Effect and compensation-registration recordings with the required lifecycle result and a malformed-registration diagnostic (FR-056). |
| V1-PROT-021 | Exact effect, action, attempt, retry, commit and recovery identities, with an identity-substitution diagnostic (FR-051, FR-057, FR-058). |
| V1-PROT-022 | A complete model and commit/recovery execution, with an adverse diagnostic; a disabled compensation step alone is not a refusal (FR-057). |
| V1-PROT-023 | Complete failed, timed-out, retried, untriggered and partially recovered executions and their distinct expected results (FR-058, FR-173). |
| V1-PROT-024 | Exact effect-occurrence and effect-key recordings distinguishing duplicate effects from delivery/replay, plus a diagnostic refusal distinct from a duplicate-effect fact (FR-051). |
| V1-PROT-025 | Authored finite trace bytes, full replay context and the stale-step outcome; a trace generated by the same engine is insufficient as the sole oracle (FR-059-AC-4). |
| V1-PROT-026 | Selected protocol, implementation recordings, closure premises and full global result, with an out-of-protocol case distinct from input refusal (FR-059). |
| V1-PROT-027 | An exact public-request bridge for the published projection vectors, preserving their complete context, assessed root, package namespace and full result (FR-174, FR-352). |
| V1-PROT-028 | The corresponding exact realizability bridge, retaining role knowledge, environment premises, bounds and full result (FR-175, FR-352). |
| V1-PROT-029 | A complete production assume-guarantee request and discharge records, including the selected-cycle case; injected-provider success is insufficient (FR-176). |
| V1-PROT-030 | Complete source/model/correspondence/request bytes and expected refinement results, separate from diagnostic refusals (FR-177). |
| V1-PROT-031 | A portable normative model, recommendation workflow, initial snapshot and analyze request, plus the observed-attempt refusal and evidence that recommendation leaves held state unchanged (FR-182, FR-822). |

The projection and realizability vectors already publish full normative
contexts in [`../protocol-analysis/vectors.json`](../protocol-analysis/vectors.json).
Their Rust request interfaces and the native analyze request use different
representations. These pairs remain outside this corpus until that bridge is
explicit: neither witness identities nor expected dispositions may be rewritten
to fit a different subject.

The current `xtask qualify` executes its linked FSL implementation and exposes
no compiler command-prefix operand. Direct candidate receipts therefore do not
establish `xtask` qualification against this candidate. Qualification of these
protocol rows, including the negative expected-code mutation through that
runner, remains outstanding.

## Runtime vector inputs

The twenty runtime, analysis and workflow capabilities, V1-RUN-001 through
V1-RUN-020, still need complete corpus pairs. A pair fixes source, model,
observation and request bytes, the complete expected result, and a diagnostic
refusal with its code, cause and locus. Semantic `false`, `refuted` and
`no-candidate` results retain their value disposition.

The runtime, analysis, monitoring, replay, verification-plan and synthesis
request contracts exist. The missing material is the capability-specific
fixture and oracle bytes described below. V1-RUN-021 is a later inventory
addition outside this twenty-capability scope.

- **V1-RUN-001 — state execution.** FR-323 and FR-550 define the runtime
  envelope and typed values. Supply a state-clause request and complete
  expected result, plus a state-admission refusal input and its locus.
  The compiler's `examples/model-identity` supplies a runnable positive
  example; changing its field value produces semantic false.
- **V1-RUN-002 — temporal replay.** FR-364 and FR-323 define the trace
  binding. Supply one complete request joining the temporal source, model,
  snapshots and finite or lasso trace, plus its result and refusal pair.
  The compiler's counter-monitor source and counter snapshots are separate
  components without that authored request and oracle.
- **V1-RUN-003 — protocol replay.** FR-059, FR-433 and FR-323 require
  exact protocol obligations and recording identities. Supply the complete
  source, model, snapshots, finite recording and replay request, with the
  successful result and a receive-before-send refusal at its trace position.
- **V1-RUN-004 — incremental monitoring.** FR-114 requires temporal and
  protocol monitoring. Supply the source, monitor request, record stream,
  progress and closure inputs, per-record results and unchanged-state refusal.
  Package-level monitor-plan fixtures do not execute that stream.
- **V1-RUN-005 — execution axes.** FR-521 and FR-061 require independent
  execution, truth, activation and settlement. Supply runtime requests and
  complete results that vary settlement independently, plus the invalid
  combination's input, refusal code and locus.
- **V1-RUN-006 — participation and provenance.** FR-115, FR-061, FR-285,
  FR-286 and FR-295 define participation, assumptions, completeness and
  provenance. Supply complete runtime bindings and independent-axis results,
  with an invalid binding's request bytes and diagnostic locus.
- **V1-RUN-007 — finite populations.** FR-112 and FR-113 require explicit
  snapshot and event-time membership. Supply event-window declarations,
  observations, membership and closure, the runtime request and full result,
  plus an unknown, duplicate or unbounded population refusal pair.
- **V1-RUN-008 — workflow aggregates.** FR-180 and TC-209 assign the
  cross-workflow aggregate family. Supply order, reservation and refund
  populations, grouping keys, duplicate rules, closure and runtime requests,
  with aggregate results and a diagnostic refusal. A scalar sum does not
  exercise these populations.
- **V1-RUN-009 — workflow relationships.** FR-111 requires explicit
  relationships between order, shipment, payment-attempt and refund instances.
  Supply their declarations, observations and runtime requests, with complete
  results and a wrong-order or ambiguous-relation refusal and locus.
- **V1-RUN-010 — state reference workflow.** FR-180 and TC-209 require
  ConfigVersion cases at 0 and 1000 and refusals at -1 and 1001. Supply the
  materialized current-edition source, domain model, snapshots, requests and
  complete results. The compiler example supplies generators; the historical
  state-core proposal retains an unadopted edition and an unresolved model.
- **V1-RUN-011 — timed-refund workflow.** FR-180 requires exact order,
  payment and refund identities and inclusive deadlines. Supply the current
  source, model, event times, clock, progress, closure and runtime request,
  with complete results and a diagnostic refusal pair.
- **V1-RUN-012 — compensated choreography.** FR-180 requires branching,
  fan-out, join, retry and compensation outcomes. Supply the complete source,
  model, recording and runtime request, with independent attempt/effect and
  recovery results and a diagnostic refusal. Protocol compile vectors do not
  execute this workflow.
- **V1-RUN-013 — finite simulation.** FR-181 requires bounded
  nondeterministic exploration without effects. Supply source, model, initial
  state and simulation request bytes, full traces, coverage and frontier
  results, and a refusal such as `max_steps: 0` with its exact pointer.
- **V1-RUN-014 — generated tests and shrinking.** FR-190 requires
  reproducible generated traces and shrink lineage. Supply the bounded
  counter model, initial state, verification plan and complete request, with
  the four-increment counterexample's shrink result and a diagnostic refusal.
- **V1-RUN-015 — relational analysis.** FR-191 and FR-395 define
  comparisons over model behaviours. The compiler's
  `tests/corpus/refinement/hyper-*.analyze.json` examples bind source,
  counter-step model and initial state. Supply complete authored outcomes
  and an analysis-specific diagnostic refusal pair; the published verdict
  snippets alone do not fix the full result.
- **V1-RUN-016 — finite trace-set hyperproperties.** FR-191 requires
  explicit trace identities, closure, quantifier order and alignment.
  Supply the complete finite population, alignment, source, request and
  expected results, including incomplete closure/alignment cases, and a
  separately grounded diagnostic refusal pair. The compiler's finite-hyper
  source lacks that request; `over behaviours` examples use a different
  trace domain.
- **V1-RUN-017 — verification plans.** FR-192 and FR-824 define linked
  plan execution. Supply source, imports, model, plan and request bytes,
  with complete evidence-obligation results and a refusal such as missing
  `max_trace_length`, including the member pointer.
- **V1-RUN-018 — hybrid dynamics.** FR-193 and FR-652 require a declared
  numeric/time model and certified analysis. The compiler's hybrid-braking
  example supplies source and requests for proved and refuted claims.
  Supply complete authored results and a diagnostic refusal pair, such as
  an all-rate-one hybrid's `invalid_timed_model` / `rate-one-hybrid`, with
  source bytes and locus.
- **V1-RUN-019 — bounded synthesis.** FR-194 and FR-823 distinguish
  validated candidates, exhaustive absence and incomplete search. Supply the
  bounded Digit source, synthesis request and complete candidate/coverage
  results, with an invalid-limit refusal and its pointer. The published
  synthesis source alone does not fix these bytes.
- **V1-RUN-020 — authorized external workflow.** FR-182, AD-008 and
  IT-071 require authority, typed decisions, idempotency, receipts and effect
  observations. Supply those contracts and complete request/result/refusal
  fixtures. Model-only recommendations exercise purity; external effects
  require the authorized adapter's own qualification boundary.

Each pair must be authored from its owning requirements before candidate
execution confirms it. Candidate output is an execution receipt, not an
independently specified oracle. A refusal before the selected capability
runs does not establish that capability's negative case.
