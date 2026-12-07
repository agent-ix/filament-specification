# Complete-V1 conformance corpus v1

This proposal defines the wire shape owned by QSpec FR-336. `schema.json` is
the closed Draft 2020-12 structural schema identified by
`filament.conformance-corpus/v1`.
`fixtures/complete-v1.json` contains the formatter example and positive and
refusal source vectors for the 13 section-1 V1-SRC capabilities and the 34
section-2 V1-TYPE capabilities. Section 3 has pairs for 27 grounded V1-EXPR
capabilities and records two missing public routes below. Section 4 has 21
monitor/source pairs with five gaps listed below.
Grounded backend/tool pairs cover V1-BACK-015, V1-BACK-016,
V1-BACK-025, V1-EVID-003, V1-EVID-004, V1-EVID-007, V1-EVID-008 (collection
and protocol), V1-EVID-009, V1-TOOL-002, V1-TOOL-004, V1-TOOL-011 and
V1-TOOL-012. All 18 section-8 capabilities have a primary coverage row; seven
remain recorded gaps without vectors. V1-TOOL-003 has a CST pair.
V1-TOOL-010 has its analysis positive
and a refusal vector for an empty `generate` item list; its generate positive
remains a recorded gap. The Protocol section lists the grounded pairs;
V1-PROT-003 includes its language compile pair and distinct-package
linked-assembly tool pair.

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

### TYPE-027 and TYPE-029 public-route checks

The published `filament-driver` v0.2.0 Linux x86-64 archive supplies FSL
revision `3243b38f6a5eaab3d05705817a9a3b4d1ce34109`. Its released
`SHA256SUMS.txt` verifies the archive. The four sibling requests below clear
the two remaining producer mismatches without changing the authored vectors
or their expected code, cause, value or location.

Run these commands from `proposals/conformance-corpus-v1/fixtures/inputs`:

```sh
fsl run type-027-positive-request.json --format json
fsl compile type-027-refusal-request.json --format json
fsl run type-029-positive-request.json --format json
fsl run type-029-refusal-request.json --format json
```

The released public route returns these outcomes:

| Vector | Exit | Required observation |
| --- | --- | --- |
| TYPE-027 positive | 0 | Completed Boolean `true`. |
| TYPE-027 refusal | 20 | `ill_typed` / `subsetting-type`; imported model location 4:29. |
| TYPE-029 positive | 0 | Completed Boolean `true`. |
| TYPE-029 refusal | 20 | `invalid_model_binding` / `wrong-export`; selecting model region 132..165. |

The TYPE-027 diagnostic identifies `type-027-refusal-model.native` and
`ix://agent-ix/conformance/inheritance-model`, with both span endpoints at
line 4, column 29. TYPE-029 identifies the `agent-ix` source
`inputs/type-029-refusal.native`. Its first diagnostic rejects the outlet's
non-Interface export; a second diagnostic rejects the invalid connection end.

These are public CLI producer checks. The CLI writes `filament-outcome/1`,
whereas the compile corpus adapter writes `native-run-result/2`. These
receipts do not claim a new whole-corpus or linked `xtask qualify` verdict.
The corpus keeps its existing qualification results separate from these
released-driver observations.

The Section 7 inventory currently has 25 V1-BACK rows; only V1-BACK-025 has a
primary row and vectors in the language-consumer section. BACK-025 records the
TLA+ export pair. Every other row of 001 to 024 except the result-reader pairs
BACK-015 and 016 is a recorded gap in the Backend gaps section, including
V1-BACK-005.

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
unbounded domain. `V1-EXPR-028-positive` uses the public `native-compile/1`
request and compares its complete package, including the typed induction
property/base/step/order references and declaration region. The refusal case
omits the order member and checks `invalid_model_binding` /
`malformed-declaration` at the induction name. QSL-4289 supplies the carrier;
these compile vectors make no induction-proof claim. One pair has no primary
coverage:

- `V1-EXPR-029`: no production composition provider for the required success
  and interface-mismatch pair. Register row `G-043`. Vector owner `STD-702`.

## Temporal vectors

Temporal cases compare complete outcomes for operators, clocks, captures,
progress, closure, late data and partial valuations.
Source refusals cover profile, clock-role, capture and atom admission.
False traces are violations; unresolved prefixes stay pending.
Infinite-profile trace success is tested, never proved.

Lineage and runtime binding-refusal projection remain gaps. Completeness uses record traces;
uncertainty controls cover bounded points, half-open counter covers and interval
overrides.

Four pairs have no primary coverage; the other 22 capabilities have published
positive and refusal vectors:

- `V1-TEMP-017`: the CLI omits the repair ledger and predecessor
  identity needed by FR-160-AC-3. The counterexample `lineage` consumer does
  not expose observation repair or its affected result region. Register rows
  `G-086` to `G-090`. Vector owner `STD-703`.
- `V1-TEMP-019`: the corpus consumer does not admit the public TL-lowering
  result family and FR-259 correspondence record. Register rows `G-086` to
  `G-090`; `QSL-4219` is Done, but its consumer operations include no temporal
  lowering subject. Vector owner `STD-703`.
- `V1-TEMP-023`: a normative model-proof envelope and package-consumer pair
  remain unserved; public analysis exists. Register row `G-158`; `QSL-1976` (Done) is
  the analyze verb; `QSL-4097` is Done and supplies native-run request
  consumption, not this model-proof oracle.
  Vector owner `STD-703`.
- `V1-TEMP-025`: controlled inputs and independent oracles for every analysis
  result label remain unserved. No flip key yet; the completed `QSL-4097`
  native-run request adapter does not supply these analysis oracles.
  Vector owner `STD-703`.

`V1-TEMP-026-positive` selects `engine_set: "empty"` through the public
`native-analyze/1` request. Its full outcome retains Driver's default hybrid registry row,
contains no ordinary liveness candidate, and has one
`unsupported-requested-capability` disposition and an incomplete aggregate.
`V1-TEMP-026-refusal` supplies an unknown selector and checks the complete
`invalid-request` outcome before analysis. QSL-4289 supplies this route; neither
vector claims the temporal assertion was proved.

## Section-8 evidence-backed vectors

The current fixture has runnable pairs for V1-TOOL-011, V1-TOOL-012, V1-EVID-003
and V1-EVID-004 (the gate and corpus-qualification section below) and runnable
CLI pairs for V1-TOOL-002 (the analyzer's successful result and the `prove`
wrong-wire refusal), V1-TOOL-004 (format success and its syntax refusal), and
the analysis positive for V1-TOOL-010. TOOL-010's `generate` refusal is a
complete CLI outcome value backed by the FSL `fsl` binary at revision
`7e681c203281fed2700296de07188f7789f7ea4d`. A CLI `--example` request is only
scaffolding and is not recorded as an execution result.

`prove` and `generate` were once unrouted and returned
`unsupported_operation` / `operation-not-routed` (FR-522). Both are now routed
on the driver (`QSL-4095` `native-prove/1`, `QSL-4100` `native-generate/1`), so
FR-522's refusal no longer applies to them, and the corpus carries no vector
for it. The unrouted-route snapshots were replaced under STD-706 and STD-707.
The prove refusal below is grounded in FR-833-AC-21. The generate refusal
uses the complete typed outcome returned for the FR-834 empty-items request;
FR-834 specifies the invalid-request disposition and exit status but no
diagnostic cause or source locus.

| Vector | Expected | Owning criterion |
| --- | --- | --- |
| `V1-TOOL-002-refusal-prove-wrong-wire` | Refusal `unknown_wire` / `unsupported-wire`, exit `20`, for `fsl prove` given the `native-analyze/1` request document in `inputs/tool-analyze-request.json`. | `FR-833-AC-21` (FR-833 "Inputs": another `format` refuses `unknown_wire`/`unsupported-wire`, exit `20`) |
| `V1-TOOL-010-refusal-generate-empty-items` | `fsl generate` receives `native-generate/1` with an empty `items` array and returns an operation-`generate` `filament-outcome/1` refusal, code `invalid-request`. The expected value is the complete outcome document; no cause or source locus is specified. | `FR-834` "Inputs" and "Request members" (items is required and nonempty; exit `20`) |

FR-833-AC-21 defines no locus and no payload member naming the received
format for this refusal, so the vector carries no `details.locus` and asserts
only `details.exit_code`; a consumer compares code, cause and exit code and no
locus.

Gap left by this regrounding. It is documented, not a guessed value:

| Capability or vector | Why no value is grounded | Key |
| --- | --- | --- |
| `V1-TOOL-010` generate positive | FR-834-AC-1 requires FR-331 artifact bytes and source map for a supported target; no AC fixes those bytes for a corpus source. | `STD-707`; `QSL-4219` |

The following seven section-8 rows have primary coverage but no vectors. Each
remains a recorded gap, not a guessed pair. Every recipe in the inventory
states that it claims no execution, and no corpus consumer operation exists for
the subject named below (the corpus has `language` compile/export, `runtime`
run/analyze and `tool` analyze/format/prove/generate only). The `_fsl-audit`
register is absent, so no register row is cited.

| Capability | Why there is no vector | Tracking |
| --- | --- | --- |
| V1-EVID-001 | Decided in FR-310 (STD-778, FR-310-AC-4 to AC-6): `evidence-attachment/1`. No verb reads it (`unknown verb`, exit 20 on driver 5472f909), so no vector; the decided-contract fixtures are held below. | `QSL-4237` (consumer); `VER-4` owns the ledger breadth (`OBS-6` is not a direct flip) |
| V1-EVID-006 | Decided in FR-312 (STD-778, FR-312-AC-4 to AC-6): `counterexample-lineage/1`. No verb reads it, so no vector; `replay-request.json` stays a closed-shape example. Fixtures held below. | `QSL-4237` (consumer); `VER-4`, `IR-92` |
| V1-TOOL-001 | Rust library API (typed predecessors, compile-fail wrong-artifact case); not a corpus consumer. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done); `QSL-4095` is prove routing only |
| V1-TOOL-005 | Decided in FR-304 (STD-778): `view-request/1` selects an FR-298 view kind and form. No consumer runs it: `fsl render` and `fsl query` return `unknown verb` (exit 20, no outcome document) on driver 5472f909, and `render` is a library operation of `fsl-inspect` with no request wire. A vector would need a corpus `view` operation and adapter; the positive result needs a real package render, so none is hand-derived. | `QSL-4219` (open: subject kinds and adapters) plus `QSL-4237` (consumer for `view-request/1`); recipe source STD-758 (Done) |
| V1-TOOL-006 | Needs the driver's third-party process provider executable and its frame protocol; the corpus has no provider-configuration input kind. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-007 | FR-306-AC-4 assigns the outcomes (unknown argument exit 20, unsupported backend exit 21); the corpus has no `tool` run-with-engine subject or adapter, and its refusal form needs a code and cause the recipe does not spell. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |
| V1-TOOL-008 | Needs three sources under supplied library identities `L`, `Z` and main; the corpus input has no identity-labelled library kind. | `QSL-4219` (open: subject kinds and adapters); recipe source STD-758 (Done) |


## Gate and corpus-qualification vectors (QSL-4219)

Two `tool` operations carry typed documents as `input` files, selected by
their `format` member, and add no schema member.

- `refinement-gate` (`refinement-gate/1`) runs the FR-340 versioning gate or
  the FR-345 layering gate over `entries`, each the gate's existing
  `pair.json` or `entry.json`. The expected value is the gate's complete
  report: every case result, the verdict and its exit code. A regression or
  a tool failure is a typed value of this operation, not a refusal code, so
  those vectors are class `refusal` with disposition `value`. For `layering`
  the report holds only the supplied entries; missing-edge, distinguishing
  and witness coverage failures for entries the request does not supply are
  omitted.
  - `V1-TOOL-011-positive`: both revisions hold function `test` (`x >= 0`)
    over identity `example/compat`, argument 0: `holds`, exit 0.
    `-refusal-regression` replaces only the superseding `>=` with `>`: the
    argument-0 case is a `regression` (exit 10) and the argument-1 case
    still `holds`. `-refusal-identity-changed` supplies a different document
    identity: tool failure, exit 30, no case run. The unresolved exits 21 and
    22 name no concrete input and have no vector.
  - `V1-TOOL-012-positive-refusal-preserved`: both sides refuse with
    `missing_declaration` / `missing-name` (`absentName`): `holds`, both
    codes retained. `-positive-admitted-not-applicable`: both sides admit:
    `not applicable`. `-refusal-renamed-child` renames the child function:
    tool failure, exit 30, before comparison. The distinguishing-unit
    constructor (FR-453-AC-7) is a residual row below.
- `qualify-corpus` (`qualify-corpus/1`) names the listed `complete-v1.json`
  as `corpus`.
  - `mode: admit` removes the listed JSON pointers from a copy and reports
    whether the runner's own corpus preflight admits it (`admitted`, and
    each refusal as structured `instance`, `keyword` and, for a missing
    required member, `missing`). `V1-EVID-003-positive` admits the published
    corpus; `-refusal-class-removed` drops `/vectors/0/class` and is refused
    as `{instance: /vectors/0, keyword: required, missing: class}`. The
    recipe's second half (FR-336-AC-2) is a residual row below.
  - `mode: scope-report` lists, per scope, vectors with a status of `passed`,
    `failed`, `unsupported` or `unexecuted` (FR-311) and reports `complete`
    and the `gaps`. `V1-EVID-004-positive` selects `V1-SRC-001-positive` and
    `V1-SRC-001-refusal` (language) as `passed` and a separately named
    monitor scope with one required `unexecuted` vector. The label
    `V1-EVID-004-monitor-required` is authored here because the corpus holds
    no monitor vector (`"source": "supplied"`). `-refusal-positive-unsupported`
    changes the language positive to `unsupported`: the language scope keeps
    that gap and is not complete.

Residuals of the grounded rows above. Each is the part of the recipe that has no
vector, kept as a tracked row:

| Capability | Residual | Tracking |
| --- | --- | --- |
| V1-EVID-003 | FR-336-AC-2 and FR-311-AC-2: remove a required positive vector (for example `V1-SRC-001-positive`) from a corpus copy while keeping its primary row, and expect the retained missing-vector gap. The required-class rule (`missing-required-vector`) is specified in FR-311-AC-5 and FR-336-AC-18; the runner implements it in `QSL-4233`, and this residual remains until that lands. | `QSL-4233` (rule specified in #1006); `QSL-4219` (open) |
| V1-TOOL-012 | FR-453-AC-7: the distinguishing-unit constructor (`time M dense unit ms;`, parent prohibition is declaration-form, child admits) edge result has no concrete expected value in the recipe. | `QSL-4219` (open); recipe source STD-758 (Done) |

## Backend gaps V1-BACK-001 to 024

The Section 7 inventory has 25 V1-BACK rows. V1-BACK-025 has a pair, and
V1-BACK-015 and 016 have result-reader pairs. All other 22 rows (BACK-001 to
024 except 015 and 016) were assessed against their inventory recipes and the
current FSL qualification adapters at `e1d29e4612a65d01c4d4846ec312b9c9aea4a34a`.
No missing row has both an
executable consumer route and a disposition grounded in normative behavior or
a current typed result, so no vector is authored for them. Each row below
records the concrete missing route, input or outcome and its owner. In
particular, the FSL `tool/prove` adapter accepts `native-prove/1` documents but
rejects requests that negotiate claim items; its available route therefore
does not execute the backend capability cases in BACK-001, BACK-002, BACK-014
or BACK-019. The ordinary `language/export` adapter accepts only the TLA+
output profile, so it cannot ground Verus emission in BACK-020 or the
implementation-binding decision in BACK-022. BACK-021 has a `language/compile`
route and a normative malformed-path refusal, but its positive expectation is
the complete checked-package value and no exact output oracle is available in
the corpus; inventing that value would not be a conformance vector. A refusal
before the selected capability runs does not establish that capability's
negative case.

| Capability | Gap and key |
| --- | --- |
| V1-BACK-001 | The recipe's `VV-01` (`x + 1 > x` over `Int[0,255]`) needs a `native-prove/1` request selecting a backend (FR-833-AC-7). Although the FSL adapter accepts that wire, it rejects claim-item negotiation before backend selection, so neither positive execution nor its disposition is available. QSL-4219's prove route is Done; remaining vector work is tracked by STD-706. |
| V1-BACK-002 | Needs the BACK-001 source and a two-item ordered prove request with an unknown-backend sibling (FR-833-AC-9); the adapter rejects claim-item negotiation before sibling results exist. The exhaustion case also needs an independently enumerated charge fixture. Remaining request/oracle work is tracked by STD-706. |
| V1-BACK-003 | The recipe is a contract-ir library reader/lowerer pair over `positive-all-families.json` with `CompleteLoweringProfileV2`; the corpus has no lowering subject, and the `invalid_semantic_graph` refusal has no authored locus. IR-172 and IR-173 are Done; no flip key is inferred. Tracked by STD-706. |
| V1-BACK-004 | Engine selection (`--engine`) is not a corpus input, the unlinked `aot`/`jit` refusal has no authored code, and the recipe states that no universal CLI refusal spelling exists. IR-94 and IR-95 are Done. Tracked by STD-706. |
| V1-BACK-005 | Kani contract and harness generation from model domains. The two earlier vectors were `prove` route snapshots of FR-522's pre-read refusal, which no longer applies, and a refusal before the capability runs does not establish its negative case. The routed forms are `generate` with target `proof-harness` (FR-834-AC-19/20, `TC-2119`) or `prove` selecting `BoundedCounter` as an `operation-contract` invariant (FR-833, "Conformance-vector applicability"). The ACs fix the request shape and the context passed to the Kani generator, not the generated bytes or a proved/bounded settlement for a corpus source, and the only typed refusal they define (FR-834-AC-24/25, `unsupported_projection`/`unsupported-requested-capability`) needs a test registry advertising Kani and a declaration locus the spec does not give for a corpus source. Tracked by STD-706; QSL-4219's prove route is Done. |
| V1-BACK-006 | Needs the generated frame harness, installed Kani retained playback and the Twin model; no receipt is captured. Key IR-92. |
| V1-BACK-007 | Needs the OCL mapper's measured output regions and the typed unrepresented disposition at the mapper; no mapper adapter or measured refusal exists. Keys IR-99 and IR-91. |
| V1-BACK-008 | Needs the SysML/KerML mapper's measured output and the typed `unrepresented` mapping result; no adapter exists. Keys IR-98 (its project is halted, so the gap may not flip) and IR-91. |
| V1-BACK-009 | Needs a FRETish mapper adapter; the adverse oracle is the allowed set `{unrepresented, refused}`, which a single `expected` disposition cannot hold. Key IR-97. |
| V1-BACK-010 | Needs a package-assembly subject (reassembly under changed ambient time and an out-of-range region); the corpus has no assembler operation. Key IR-91. |
| V1-BACK-011 | Needs an assembler subject with an empty `records` request; the assembler failure has no authored code or locus. Key IR-91. |
| V1-BACK-012 | The recipe is an authority-chain audit verdict with no executable subject, code or locus. Key IR-91. |
| V1-BACK-013 | NFR-061/TC-147 audit verdicts need the BACK-010 output package and dependency manifests; the recipe assigns no CLI code or locus. Key IR-91 (common breadth). |
| V1-BACK-014 | The recipe is a `native-prove/1` request over the `VV-01` source (`x + 1 > x` over `Int[0,255]`) with a registered backend advertising `operation-contract` alone. The adapter rejects claim-item negotiation before backend negotiation, so the required `unsupported_projection` / `unsupported-requested-capability` is not a current typed outcome. QSL-4219's prove route is Done; remaining request/vector work is tracked by STD-706. |
| V1-BACK-017 | SPEC DECISION in the inventory: no owning decomposition declaration, executable encoding or FR-290 kind rule. Key VER-2 (implementation owner, Backlog). |
| V1-BACK-018 | Registry-seam registration (provider vector `kani-hello`) has no corpus adapter or CLI route. Key QSL-46 (registry, Done; the adapter is the gap). |
| V1-BACK-019 | The positive recipe is a `native-prove/1` request against an SMT backend registration (cvc5 with Z3 cross-check); the adapter rejects claim-item negotiation, no cvc5 backend is registered and no request document is authored. Key IR-34 (cvc5 backend, Backlog). |
| V1-BACK-020 | The ordinary `language/export` adapter requires `filament.output.tla2/v1`; no public Verus export profile or request exists. The ConfigVersion Verus emission and missing-binding disposition therefore have no consumer route. Key IR-32 (Verus breadth, Backlog). |
| V1-BACK-021 | `language/compile` can consume the SHOP construction, and FR-450 grounds the malformed `9lives` refusal, but the positive result is the complete checked-package value. No exact checked-package oracle is available in the corpus, so a positive value cannot be authored without guessing. Key STD-706; QSL-36 (binding, Done). |
| V1-BACK-022 | The ordinary `language/export` adapter requires `filament.output.tla2/v1`; it does not expose item-local implementation-binding results or a Verus emission route. Thus it cannot return the FR-353 `ExportRefusal::Unbound` result for the ParentOrder implementation item. Key QSL-36 (Done; adapter route is the gap). |
| V1-BACK-023 | The refinement certificate check is a Rust test construction (`World::new`, `certificate(request, 7)`); no adapter or input bytes. Key QSL-662 (core checking, Done; the adapter is the gap). |
| V1-BACK-024 | The comparator's 256 recorded member verdicts have no corpus form or adapter; the `VV-01` model exists only as a provider vector. Key IR-33 (differential corpus, Backlog). |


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

## Protocol analysis and CST subjects

`tool/protocol-analysis` runs one listed source-backed `native-analyze/1`
request with exactly one `local-projection` or `realizability` item. The
public-request mapping is specified in
[FR-520](../../spec/functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md#protocol-analysis-conformance-bridge).
The six V1-PROT-027/028 inputs combine the shared
[`protocol-analysis` prelude](../protocol-analysis/context/prelude.native)
with that corpus's corresponding `protocol_source`. They select the model
and initial snapshot unchanged, with source namespace `pkg`, protocol `Flow`,
roles Buyer, Seller and Warehouse, and the complete `cells/c` and empty
`idles` universes. Bounds are explicit. Realizability's JSON-encoded string
options distinguish unstated `"null"` from explicitly empty `"[]"` premises.

The compared value is a harness projection of the public outcome's sole
item, with every member required and absent optional data represented by JSON
`null`:

| Member | Public outcome member |
| --- | --- |
| `label` | `items[0].record.result` |
| `counterexample_kind` | `items[0].counterexample.kind` |
| `deciding_element` | `items[0].counterexample.separating_witness.deciding_element` (canonical node-identity JSON text) |
| `trace_position` | `items[0].counterexample.separating_witness.trace_position` (decimal string) |
| `cause` | `items[0].record.cause` |

This projection contains no producer version, artifact key, exploration count
or diagnostic prose. It compares the existing public outcome rather than the
separate `ProtocolAnalysisArtifact::record()` writer document. The full
`protocol-analysis/vectors.json` documents remain separate strict-reader
fixtures; this corpus does not equate their complete bytes with native
analysis output.

The oracles follow FR-174 and FR-175 and the independent derivation in the
[protocol-analysis README](../protocol-analysis/README.md):

| Capability and class | Required projection |
| --- | --- |
| PROT-027 positive | `proved`; no counterexample or cause. Warehouse can distinguish compatible next visible actions in the repaired exactly-once protocol. |
| PROT-027 refusal | `refuted`, counterexample kind `projection`; the hidden choice requires incompatible Warehouse actions. The decisive receive is `Flow::run::Main::Decide::Ship::PickedUp`; the path is `PickIt`, then `PickedUp`, so its zero-based position is `"1"`. |
| PROT-027 incomplete | `inconclusive` with `{kind: "bound-reached", depth: 1}` at the explicit depth bound, without a substitute graph (FR-174-AC-3). |
| PROT-028 positive | `proved`; the repaired protocol has a winning strategy under explicitly empty, stated premises. No counterexample or cause. |
| PROT-028 refusal | `refuted`, kind `indistinguishable-histories`; the hidden choice prevents a strategy satisfying `Flow::finish::Done`. Its two-step play reaches the finish obligation at `"2"`. |
| PROT-028 incomplete | `inconclusive` with `{kind: "premise-not-stated"}` when role knowledge is unstated, while the environment remains explicitly empty (FR-175-AC-3). |

Here `refusal` is the corpus's adverse class, and `expected.disposition` is
`value`: a semantic refutation is a successful analysis result, not a request
admission refusal. The `incomplete` class likewise expects a value. No row
expects `unsupported_projection` for on-each activation; FR-174-AC-3 requires
projection rules for checked dynamic constructs.

`tool/parse-cst` takes exactly one `source` file and calls the parser's bytes
entry point. Its compared value is
`{round_trip_identical, recovered, recovery_loci_valid}`, where
`round_trip_identical` compares rendered CST bytes to the input and
`recovered` reports whether explicit recovery edits exist. Each recovery
retains the input's source identity and path; `recovery_loci_valid` requires
that ownership and ordered spans with `0 <= start <= end <= input length`. The
positive source retains a comment and whitespace and round-trips with no
recoveries (FR-302-AC-1). The adverse source removes only the final brace and
its trailing newline: the retained bytes round-trip and expose recoveries
with valid owned loci (FR-302-AC-2). The oracle does not prescribe an insertion
or deletion algorithm or a predetermined edit range. Its class is
`refusal` with disposition `value`. The projection does not claim the
checked-package part of FR-302-AC-2; that remains a compiler-route check.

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

Three further pairs were authored for STD-704 against the same candidate. V1-PROT-003 is a native-compile pair: a role on an object type is admitted (two roles may bind one type and stay distinct slots, FR-050-AC-5), and a role on a record type refuses `invalid_model_binding`/`malformed-declaration` at the role's target name (FR-465-AC-1). V1-PROT-008 and V1-PROT-015 are native analyze pairs over a request/response sequence with a return channel: the in-order closed recording settles `proved`, and the recipe's receive-before-send recording settles `refuted` with `causal-order` obligations `violated`/`misordered`, the `Placed` to `Got` communication at witness positions `[0,3]` (FR-059-AC-2). V1-PROT-015 reverses the observation array and remaps `local_order` and `correlations` (FR-737-AC-2): it settles the same outcomes, and the refuted witness positions are the same two observations under the remap, `[3,0]`. The obligation list and `basis` spelling in these results follow the V1-PROT-026 candidate form and inherit the owner-held obligation basis ruling listed under RUN003; STD-779 decides the recording-obligation verdict wire. The analyze results also carry no FR-331 per-item accounting, as V1-PROT-026 omits it; the two analyze pairs (008 and 015) inherit that omission and fall under the same correction PR as 026, and no accounting is authored here. The V1-PROT-008 positive is a closed in-order recording, not the recipe's FR-052-AC-1/AC-6 linear-extension oracle, which no corpus operation returns. V1-PROT-003 covers the compile-time role type rule (FR-465-AC-1, FR-050-AC-5) and now has an additional tool pair for linked semantic assembly: distinct package-owned ports are preserved in the admitted result, and an unresolved port refuses with its owning source and span (FR-050-AC-2, AC-4). The linked pair is available to the `tool/linked-assembly` subject; the original language pair remains unchanged.

Draft native linked-role inputs and typed ownership/refusal expectations are
listed with the [protocol residual candidates](drafts/protocol-residuals/README.md).
The `tool/linked-assembly` pair is promoted into `fixtures/complete-v1.json`
with materialized inputs under `fixtures/inputs/`; the draft expectations remain
its independent source record.

V1-PROT-002, 026 and 031 are grounded by their runtime analyze pairs.
V1-PROT-012 is now an executed public `fsl analyze` pair. Its positive
`test/fill` request uses a replicated `Cell` role with `max 1 lifetime
workflow` and an incrementing attempt; complete deadlock freedom is proved.
Its adverse request gives the replicated role an empty `idles` population and
blocks its send at `Main/Tx` with `no-role-instance` for role `w`; the outcome
includes a replayable deadlock and full protocol-state key.

V1-PROT-013 is an executed public `fsl analyze` capacity pair. The fixed
`test/fill` model sends two messages without a receive: capacity 1 refutes
deadlock freedom with a `full-queue` deadlock at `P::ch` after the first send,
while capacity 2 proves deadlock freedom. Both full outcomes are stored; only
the three FR-336 exploration counts use comparison placeholders.

The inventory rows with a gap row below are explicit input gaps and have no primary
coverage entry. The missing facts are:

| Capability | Inputs and oracle still needed |
| --- | --- |
| V1-PROT-006 | Missing: a corpus subject for the recording and a qualified recording result. The message/delivery identity and `channel-premise` wires are specified. The identity-contradiction refusal now has its deterministic RFC 6901 pointer under STD-781; the earlier duplicate-receive producer defect was absorbed into QSL-4281. Supplied by: STD-704 vector and subject work. |
| V1-PROT-007 | Missing: the model input. The recipe's `test/fill` model document (`Cell` with the `owns` relationship, the `PeerAttempt` record and a snapshot carrying the relationship rows) exists only as Rust fixture code (`fill.rs` `document()` with `related_by_support::add_owns_relationship`); no corpus model file materializes it, so the native analyze request cannot name it. FR-051-AC-9 does fix the refusal (`invalid_runtime_input`/`invalid-value`, naming the node and annotation) but not its detail text. Supplied by: materializing that model and snapshot as corpus inputs (no spec decision) and an FR-051-AC-9 detail form; the remaining vector gap is recorded in STD-704. |
| V1-PROT-017 | The verdict wire is decided: see "Decided recording-obligation wires" below (`channel-premise` entry, FR-059-AC-8 to AC-14). Not published: the corpus has no qualified recording result on main. QSL-4282's five-family work is Done; vector promotion remains with STD-704. |
| V1-PROT-018 | Missing: a producer-owned path from authored files through the admitted activation relation, selected trigger and genuine immutable capture result to the selected/offered assessment inputs. A legacy Binding JSON, capture identifier or Boolean activation carries no such authority. Inactive versus recovered recording scope remains distinct. Supplied by: QSL-4273 (producer path and activation subject); STD-785 decided the recording facts. |
| V1-PROT-019 | The `window` entry wire is decided: see "Decided recording-obligation wires" below. Per-observation `clocks` are FR-737. Native protocol capture-order and await exploration outcomes use FR-336's comparison rule below. Recording-mode vectors still need a qualified result on main; QSL-4282's five-family work is Done and vector promotion remains with STD-704. |
| V1-PROT-020 | The `compensation` entry wire and `limit-reached` refusal are decided and implemented (FR-056-AC-6). Not published: no qualified recording result on main. QSL-4282's five-family work is Done; vector promotion remains with STD-704. |
| V1-PROT-021 | The identity-contradiction pointer and `retry-bound-exceeded` violation wire are decided and implemented (FR-737-AC-3, FR-051-AC-8, FR-058-AC-7, AC-11, AC-12). Not published: no qualified recording result on main. QSL-4282's five-family work is Done; vector promotion remains with STD-704. |
| V1-PROT-022 | The ordering-violation names and the `pending`/`awaiting` result are decided and implemented (FR-057-AC-9); FR-737 `commit` and `recovery` observations provide the route. Not published: no qualified recording result on main. QSL-4282's five-family work is Done; vector promotion remains with STD-704. |
| V1-PROT-023 | FR-059-AC-15 and FR-736 now specify each compensation attempt outcome and the separate instance recovery summary (STD-785). The wire is no longer a spec gap. Missing: a qualified corpus result for the full untriggered, failed-saga, retry and recovery cases. Vector work is recorded in STD-704; QSL-4282 does not include this capability. |
| V1-PROT-024 | STD-786 specifies the `duplicate-effect` obligation kind, `duplicated` cause and deterministic witness; STD-781 specifies the identity-contradiction refusal pointer. The wire is no longer a spec gap. Missing: a qualified corpus result for duplicate-effect and reused-key cases. Vector work is recorded in STD-704; QSL-4282 does not include this capability. |
| V1-PROT-025 | The FR-520 `finite-replay` request and stale-first-step refusal are defined (FR-433-AC-2, FSL FR-636-AC-3). FR-425/FR-181/FR-331 define the full post-state keys. The separate named trace-document carrier (`filament.protocol-trace/v1`) remains unspecified: FR-433 spells the counterexample, not that document. This gap still prevents the Placed/Got/Ship positive; a refusal alone is not a pair. Finite replay is outside FR-336's exploration-count exclusion. The separately tracked missing `disposition` member remains QSL-4292. |
| V1-PROT-029 | Draft source/model/snapshot inputs, original-context full premise pairs using the genuine public request projection and independent discharge/cycle oracles are authored in [the residual candidates](drafts/protocol-residuals/README.md). Full public request/result shapes pass schema checks. Pending: actual contextual key admission/discharge, including effective policy and original cumulative native accounting, package execution and runtime qualification. Source-derived empty finite context is not a substitute. No primary promotion or execution result is claimed. Key QSL-4273. |
| V1-PROT-030 | Draft CAS/lost-update sources, models, snapshots, existing refinement_internals selections and independent semantic oracles are authored in [the residual candidates](drafts/protocol-residuals/README.md). Missing: native abstract-protocol binding propagation, real source/admitted-package protocol execution and actual typed replay-result writer/reader propagation. No primary promotion or execution result is claimed. Key QSL-4273. |

V1-PROT-014 has primary coverage with five public analyze vectors: proved
invariant and termination, each refuted obligation, a state-limited incomplete
pair and a Boolean variant refusal. TC-1520 exercises each outcome through the
public route.

For native protocol model-check outcomes, follow
[FR-336's comparison rule](../../spec/objects/interfaces/FR-336-conformance-corpus.md#protocol-model-check-comparison):
validate the complete outcomes, then exclude only the values of the three
exploration counts. Keep the verdict, bounds, capacity bindings, full protocol
state keys, witness steps and claim anchors in the compared value. The standard
fixes that rule; the FSL qualifier applies it to protocol analyze outcomes. This
change publishes five active vectors and coverage. TC-969 supplies the comparison
mutation cases for consumers.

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

The corpus now authors ten runtime pairs: RUN001, RUN005, RUN008,
RUN009, RUN010, RUN012, RUN013, RUN015, RUN017 and RUN018, with two extra RUN010 boundary rows,
plus the RUN014 pair and the RUN019 pair.
All 26 runtime vectors select the existing `run` or `analyze` operation and compare the
native value under `expected.value`: the `filament-outcome/1` envelope, or for the
specialized RUN017 and RUN019 positives the public native result record
(the verification-plan record, the synthesis outcome).
The packet exit codes (RUN017 22 and 20, RUN019 0 and 20, RUN014 positive 10 and refusal 20) are not vector members; they follow from the category
(FR-301, FR-824-AC-1: the highest severity wins, so refuted alone is 10 and refuted with a blocked step is 22). The root `result` is
present, including `null` when the operation has no value. Clause refusals and item dispositions carry their own causes;
a native request-reader diagnostic may have null cause and locus.

RUN002, RUN004, RUN007 and RUN011 have dedicated packets under `fixtures/inputs/` but no vectors: each row below says what holds it. Their expected files are checked by `tests/conformance_runtime.rs` and, for the monitor packets, against a real run of the QSL-2855 candidate, which is not a corpus consumer.

The input constructors and owning requirements for all twenty pairs remain in
[the runtime recipes](../../docs/protocol-runtime-conformance-inputs.md#runtime-pairs).
The following table distinguishes authored pairs from remaining work. A primary
row records authored applicability; it does not record a candidate pass or
qualification of every criterion in that capability family.

| Capability | Owning contract and authored observation | Remaining boundary |
| --- | --- | --- |
| RUN001 | FR-180-AC-5; complete model-identity state clause is true from inherited=3 and effective field=7. Missing required self declines with `wrong_snapshot` / `wrong-observation`, without truth. | Additional semantic-false cases are outside this pair. |
| RUN002 | FR-364, FR-323, FR-114-AC-1; held, not published. Dedicated packet (`run-002-*`): bounded counter 0,1,2, `eventually[0,2]` true and `eventually[0,1]` false, plus a native bad-snapshot refusal. | Owner disposition required (QSL-4158): a real run of the QSL-2855 candidate (FSL `be0b9e5e`, before #4815) matches the packet for the false formula and the bad snapshot except that its summary writes `"ledger": null`, where FSL FR-644 and AC-7 say a finite summary has no ledger; for the positive it also omits the record-1 event that FR-644-AC-7 requires. Whether the vector records the standard (no ledger, record-1 event) or the producer is the owner's ruling. The typed missing-snapshot and empty-loop cases have no native record form. |
| RUN003 | FR-059-AC-1, AC-2, AC-5; held by the owner, not published. | Its obligation-count and identity ruling is owner-held: the reused PROT026 recording yields a duplicate causal-order obligation and a basis (`observed` against `recording`) that disagrees with V1-PROT-026. No RUN003 vector, input or primary row is published until that ruling lands. |
| RUN004 | FR-114-AC-1, AC-2, AC-5; held, not published. Dedicated packet (`run-004-*`): record-sample Reaches/Never settling at the third sample, and a late-stamp covered-watermark refusal. | Held on the same finite-summary ledger ruling as RUN002 (QSL-4158): the positive differs from the candidate run only in `"ledger": null`. The refusal matches the candidate run exactly; its sample fingerprints equal the sha256 of the canonical sample bytes. Pending dispositions carry no `truth` member (FR-352-AC-16); the packet wrote `null` and was corrected. Publish both vectors once the ruling lands. |
| RUN005 | FR-521-AC-2; proved maps to active/completed/true/closed-scope, an unsupported item maps to unavailable/null/null/unavailable, while the generated successful deadlock item remains unchanged. | This pair reuses the RUN015 inputs and expected values byte for byte (only the vector and capability ids differ); it adds no RUN005-specific input. Not covered: the refuted mapping (active, completed, false, decisive-counterexample), incomplete mappings, function-without-axes and the FR-061 AxisOmitted and scope-axis API cases. |
| RUN006 | FR-115-AC-1 through AC-7 and FR-061-AC-3, AC-7, AC-15, AC-16; guide constructors preserve actual authority and typed read evidence. | NativeJoin authority consumer integration remains; a plain protocol recording is not its replacement. |
| RUN007 | FR-112-AC-1 to AC-7, FR-113-AC-5, AC-6; held, not published. Dedicated protocol-membership packet (`run-007-*`): two admitted members and a duplicate-member refusal. | Held on the obligation basis and identity ruling that also holds RUN003: the candidate run writes basis `recording` and a different obligation order where the packet writes `observed`, and the candidate (before #4815) writes no per-item accounting. The half-open window and closed-snapshot authority packet (181 files) needs a compiled-artifact ABI confirmation and is not in the repository; it stays on STD-705. |
| RUN008 | FR-180-AC-5, FR-049-AC-2, AC-8; o1 has reservations2+2 and distinct refunds2+2; d1,d2 reference r1 and d3 references r2. The function completes Boolean true: effect total4, not receipt total6 or amount-deduplicated2. Incomplete refunds refuse `incomplete_population` / `incomplete-scope` at the source population query. | Authored native execute pair. The frozen candidate's earlier reference-conversion refusal does not qualify this oracle. Official selection must include the already merged conversion fix. |
| RUN009 | FR-111-AC-1, AC-2, AC-4 through AC-8; declared Order-hasRefund-Refund links o1 to r1 and o2 to r2, despite their shared provider. Native refunds(o1) completes canonical Option(Some(r1)). Marking only that extent incomplete refuses `incomplete_population` / `incomplete-scope` at order.refunds even though its known edge remains. | Authored native execute pair. Required-slot correlation outcomes and optional complete-empty navigation remain distinct; no full criterion-family qualification is claimed. |
| RUN010 | FR-180-AC-1, AC-4, AC-5; ParentOrder is true for 0<1 and 999<1000. Values -1 and 1001 refuse at their exact snapshot object/member pointers. The structural expression identity is preserved across bounds. | No feature staging is asserted. |
| RUN011 | FR-180-AC-2, AC-5, FR-111-AC-1, AC-2, AC-4 to AC-8, FR-113; held, not published. Dedicated timed-refund packet (`run-011-*`): ten-object relationship world, inclusive deadline, amount-9 adverse. | The compiler does not run the guide source: the candidate refuses at S3 with `unsupported_construct` / `declaration-form` for `clock "plant-ms"` over a model subject (a model claim takes `model-steps` or `model-time`). No ticket or register row names that refusal, so no refusal vector is recorded. The adverse is a temporal violation, not a refusal, and the relationship-admission refusal has no authored oracle. |
| RUN012 | FR-180-AC-3, AC-5; the full Pay branching/compensated world has80 states,237 proper edges and1 carried automaton state. The native deadlock proof is exhaustive/certified with a structural Pay certificate identity; its request holds Cell at graph index19. Changing only the receiver key to absent declines `invalid_runtime_input` / `invalid-value`, with unavailable axes and no exploration. Naming the absent receiver is not part of the contract: FR-180-AC-3 and AC-5 and the FR-058 and FR-061 text require only the code and cause, so the expected value carries no receiver name. | Authored native analyze pair; official whole-envelope qualification remains separate. Recovery-false and retry-boundary paths remain the distinct semantic recipe cases. |
| RUN013 | FR-181-AC-21 and the finite simulation contract; the independent four-state 0→1→2→3 oracle has three inc transitions, no choice, no frontier and current effective receiver identities. The zero-step sample refuses at the outer native reader with `invalid-request`, null cause/locus and no items. | The frozen candidate writes old NodeId `receiver.object_type`; this is the existing QSL-4008/#4654 conversion boundary. The normative oracle remains intact pending an official candidate containing that fix. |
| RUN014 | FR-190-AC-6 and AC-32's four-increment counterexample, plus AC-9's zero-case refusal, are both published. The positive packet's absent presence-optional `next` field uses the FR-181 record form `null`; its refuted result exits 10 under FR-301-AC-2. | The packet now matches the normative record encoding and refuted exit classification. The shared AC26 guard still rejects the `model_based_test` selector, so a consumer needs an explicit result mapping. |
| RUN015 | FR-191-AC-6, FR-395; the only counter-step behaviour is 0→1→2→3→0, so universal lockstep equality is proved. HP4 exists-before-forall is the intentionally outside fragment of FR-396-AC-2 and returns `unsupported_projection` / `unsupported-requested-capability`; its generated deadlock item still proves. | This is intentional fragment admission, not a staged feature or a future flip. Finite supplied traces belong to RUN016. |
| RUN016 | FR-191-AC-7, FR-739: three canonical finite traces, all nine ordered tuples satisfy determinism (exhaustive, uncertified); a fourth trace with duplicate identity `a` is refused at `/traces/3/identity`. | Both vectors are held, not published. A real run of candidate fsl QSL-2855-main-5472f909 refuses both inputs identically with the legacy population reader (`invalid_runtime_input` / `invalid-value`, detail trace `a`, aggregate incomplete): no exhaustive basis, no uncertified certification, no accounting, no item `diagnostics[]` carrier. Keys STD-774 (exhaustive/uncertified mapping) and STD-772 (item-diagnostic carrier), both Done; the producer owner is QSL-4166. The input and oracle packet stays in `fixtures/inputs/run-016*`. |
| RUN017 | FR-192, FR-824-AC-1, AC-3, AC-6, AC-7; guide fixes Release and its exact missing/wrong-member diagnostic. | Published as a pair, both matching a real run of candidate fsl QSL-2855-main-5472f909 (positive: `safe` refuted, `tested` tested, `timely` blocked, exit 22; refusal: string `seed`, `invalid_runtime_input` / `wrong-value-kind` at `/request/verification_plan/seed`, exit 20). The shared AC26 guard rejects the `verification_plan` selector; it needs its own public result/closure mapping. The FR-753-AC-5 negotiation control is a separate case. |
| RUN018 | FR-193-AC-7, AC-23 and FR-652; the actual linked reference provider's first lower-corner candidate has v=0,a=1 at time0, refuting TooSlow by exact replay. | Authored full native refutation and all-rate-one Timer admission refusal. The older S4/use_locations receipt remains an observed frontend deviation; it does not qualify hybrid analysis. Official producer qualification remains pending. |
| RUN019 | FR-194-AC-6: candidate7 validated by the independent checker is published as the positive vector (exit 0). FR-823-AC-3: selecting the undeclared synthesis `Nope` is published as the refusal vector (`missing_declaration` / `missing-name` at `/request/synthesis/declaration`, exit 20; the `last_stage` S5 member is FSL's FR-1037-AC-3). | Both vectors match a real run of the Driver at `1688649` (FSL `eb8212a9`, which contains QSL-4232's fix #4815/#5021): positive exit 0, refusal exit 20 with `last_stage` S5. The earlier candidate 5472f909 wrote `null` (QSL-4232, Done). Bounded synthesis at S2 (G-145), objective, plan and exhausted-search cases remain separate; QSL-4169 owns the shared specialized-result mapping. |
| RUN020 | FR-182-AC-1 through AC-5, FR-329-AC-1 through AC-3; accepted fixture-only I11 adapter policy is complete in the guide. | No implemented external-effect consumer for that fixture boundary. No external effect was attempted or qualified. |

Function-call rows use the native `execute` result: a completed value or a
located diagnostic, with no analysis items or manufactured accounting. The
public completed value uses FR-181's tagged canonical form; RUN008 is
`{"type":"boolean","value":true}`. The other state and simulation expectations
are constructed from their source
expression trees and small model mathematics. Relational equality is fixed by
the deterministic cycle; the unsupported HP4 prefix is fixed by the admitted
fragment table. Candidate output is an execution receipt checked against those
expectations. The candidate binary is not their semantic oracle. Refusals
carry a locus only where the standard or compiler gives one: RUN008, RUN009 and RUN010 do. The RUN005, RUN012 and RUN015 refusals carry code and cause with no locus, because no requirement fixes one; RUN013 is a reader diagnostic with null cause and locus. `tests/conformance_runtime.rs` checks canonical bytes, schema,
complete inputs and these independent observations (including the RUN012 and RUN018 values). It does not execute the
product or replace the shared qualification consumer.

Terminal analysis items include FR-331 accounting under its item-owned
producing-configuration scope. The linked default host identifies its tool as
`fsl-analyze` version `0.3.0`. Model and universal hyper exploration use the
published state, transition, automaton and per-expansion candidate limits; the
hyper equality uses copy-swap reduced exploration. Its HP-3 witness-set and HP-1 relation-tuple
defaults are outside that HP-2 run. Recording assessment consumes no search
limits in these cases, and an HP-4 negotiation disposition has identity-only
accounting. Clause-run, simulation and itemless refusal contracts remain
distinct. These expected fields await official producer qualification; the
original missing-field receipts remain observed deviations.

RUN012's whole-world count follows the finite phase/history partition of its
original input, including both failure records and each legal interleaving.
Its request and certificate use different FR-322 representations. The request's
held Cell index19 follows the original dependency-first, structural-key emitter:
before Cell are three scalar nodes, one Level domain, two Due formula nodes,
four literal nodes, six Boolean parameters, two empty controls and the finish
obligation. Integer equality literals and interval/name/level metadata are
inline terms; they add no nodes. Cell sorts before the other reachable model
declarations. The certificate keeps Cell's complete structural model identity.
The successful run consumes the four exploration limits above. The missing
receiver refuses before the protocol system enters search, so its accounting
has only the request/result identity and linked tool. No hidden certificate
state payload, guessed resource usage or producer-output oracle is added.
Both RUN012 requests explicitly select the caller's four-label invocation
`test` / `run-012-call` / `corpus` / `1`, as the current native request contract
requires before a replay-capable item runs. Neither expected branch produces a
replay, so that caller context adds no replay or item-echo member. Historical
receipts without the newer caller field remain observed evidence.

RUN018 retains the original braking source and explicitly selects the reference
provider's published solver budgets and options. Its source-derived first
candidate is the Moving lower corner v=0,a=1 at time0, where TooSlow is false;
the provider and core both exact-replay it, with no certificate or invented
resource usage. The original dependency-first emitter has 34 own nodes; the
request's held operands are Boolean0, Text3, TooSlow formula30 and over h31.
The actual provider installs and checks the item-owned solver time and Picard
attempt caps, so both belong in accounting. The negative source is the
all-rate-one Timer admission case, refused at its own declaration name before
items run. Its raw a/u source region is bytes386..391. The normative request
echo retains `hybrid.limits` and `requirements` even though the original native
writer drops them. Those original-source deviations await producer qualification.

RUN004's dedicated [packet](fixtures/inputs/run-004-expected.json) uses the
existing native `observation.sample` records. Reaches and Never stay pending
over levels0,1, settle true/false at2, and retain those reports over1,0.
The real negative is a sample stamped2 after complete watermark2: it refuses
before becoming a witness, preserving the pending report and complete
two-position progress ledger. The later timestamp order7,6 under watermark5
is admitted and is not mislabeled as the refusal. The packet derives the
ledger's structural clause binding and content fingerprints from its actual
input and original owners. It preserves the normative finite-summary absence
of `ledger`, whose existing producer/schema reconciliation remains pending.
These seven dedicated files add no common vector, consumer/global declaration
or qualification result. Native checkpoint byte equality remains a separate
typed-session assertion; the batch packet asserts the retained report/ledger.

RUN007's dedicated [membership packet](fixtures/inputs/run-007-expected.json)
uses the existing native recording-mode analyze request. Each of two explicitly
supplied members completes both branches; sixteen obligations are satisfied
and the closed recording proves. Repeating one supplied member refuses the
admitted item before assessment, with its exact population diagnostic.
The packet preserves the recording identity, complete request echo and actual
tool accounting. Publication follows checked structural subjects, member
selectors and observation occurrences; it retains the public `control` kind.
The six files cover this protocol-membership witness only. Full RUN007
observation authority and half-open event windows remain unmaterialized.
The common corpus, global declarations and qualification results are unchanged.

RUN011's dedicated [packet](fixtures/inputs/run-011-expected.json) preserves the
complete model, ten-object snapshots and declared payment/refund relationships.
The refund linked to o1 compensates its captured payment. Its amount10 and
done1 at the inclusive deadline120 settle the positive before the later
progress record. Changing only that refund amount to9 settles a violation
when complete progress reaches120. The complete expectations retain native
events, settlements, observed counterexample and snapshot progress ledger.
The source uses reference navigation for `o.refunds.compensates`; dereferencing
the refund is reserved for its fields. The guide has that same syntax repair.
These nine dedicated files add no common vector or global declaration.

RUN019's dedicated [packet](fixtures/inputs/run-019-expected.json) uses the
public native synthesis selector. Digit0..9 reaches candidate7 for square49
after eight evaluations; the separate package checker validates it. The
complete thirteen-member synthesis document retains exact limits, typed value,
lineage and nullable fields. Selecting `Nope` instead preserves the public
Execute refusal envelope, exact diagnostic hint and synthesis request path.
Its refusal retains S5, reached by strict package admission before selection.
These files add no shared result partition or global declaration. Objective, plan and exhausted-search cases remain separate.

RUN014's dedicated [packet](fixtures/inputs/run-014-positive-expected.json)
uses the public native model-based-test selector and complete Counter model.
Its eight-step walk covers increment and reset; the minimized counterexample
retains four increments to the first invariant violation. The complete native
record preserves nine evaluated points, actual partitions, operation coverage,
typed references and canonical post-state octets. The adjacent refusal
partitions remain ungenerated. A zero case bound produces the separate
[refusal](fixtures/inputs/run-014-refusal-expected.json) before source intake.
These seven files are the RUN014 packet; both its refusal and positive vectors are published (see the RUN014 row). Shared
specialized-value admission and official host qualification remain separate.

RUN017's dedicated [packet](fixtures/inputs/run-017-positive-expected.json)
executes the actual linked Release plan. Its explicit model has no operations:
the input replaces only ConfigVersion.operations with an empty array, retaining
all fields and the complete initial population. The false `safe` claim refutes
on its first zero-step case; independent `tested` completes twenty cases.
The `requires` edge blocks `timely` without dispatching it. The complete native
plan value retains each result, checked clause identity and applicable metadata.
A string seed produces the separate early member-kind refusal. These seven
files and the matching guide step are published as the RUN017 vector pair.

RUN016's dedicated [packet](fixtures/inputs/run-016-positive-expected.json)
supplies three finite traces as complete canonical records. All nine ordered
tuples satisfy determinism, giving exhaustive, uncertified proof with explicit
`require_certified:false`. Adding a fourth trace with duplicate identity `a`
produces the separate [refusal](fixtures/inputs/run-016-refusal-expected.json).
Its single native item diagnostic retains the admission owner's exact message,
selected document identity, caller path and population-relative identity pointer.
The terminal cause remains closed and the root receives no diagnostic copy.
These seven files are the RUN016 packet; both vectors are held, not published (see the RUN016 row). Canonical reader,
proof mapping and diagnostic producer qualification remain separate.

This batch leaves the global consumer/criterion rollups and prior results to
the integration owner. It records no new qualification result, generic feature
unsupported row, invented flip ticket or spec decision. The remaining typed API
or adapter work above has defined product semantics; absent corpus integration
is not a missing normative rule.

## Result-reader vectors (`tool/read-result`)

V1-BACK-015, V1-BACK-016 and V1-EVID-007, 008 and 009 are vectors of the
subject `tool` / `read-result`. The vector lists exactly one `input` file: a
typed result document whose bytes are given to the strict
`native-run-result/2` reader as supplied, with no new input kind. The
documents are the recipe constructions: case D and case Z are the writer
output of the state-result construction, and the protocol document is the
`.expected` object of `realizability-refuted` in
[`../protocol-analysis/vectors.json`](../protocol-analysis/vectors.json).
Each refusal input differs from its positive input in exactly the one member
the recipe names.

Admission is read-back equality (FR-352-AC-14, FR-352-AC-30): the expected
value of every positive is the whole admitted document, so the deciding
integer, index, quantifier, value path and trace position (a decimal string)
are all asserted as the recipes name them, and nothing is relabelled.

The wrong or absent identifier is `unknown_wire` / `unsupported-version`
(FR-014-AC-3, FR-352-AC-2). **Harness projection:** `details.member` is a
projection of the harness for every refusal of this subject, including the
`unknown_wire` ones (`format` there); the criteria require only that the
refusal name the member. Every other refusal expects code
`invalid_runtime_input`, the member the recipe names, and the cause
`read-refused`. That cause is a harness constant: the library's error kinds
are not catalog causes and no criterion assigns a cause to these refusals, so
a conforming reader is compared on code and member only. V1-EVID-009's
disagreement refusal pins member `witness`; a reader could equally name
`basis`, so the harness projects the disagreement onto `witness`.

Residual rows for the recipes' remaining parts:

| Part | Why there is no vector | Key |
| --- | --- | --- |
| V1-EVID-008 temporal family | The written temporal violation record (position 2, element 0, index 1, `counterexample` under `disposition.temporal`) is built by a Rust test constructor; no authored `native-run-result/2` document exists. | QSL-4219 (author the document) |
| V1-EVID-007 request-side refusal | Removing `assessed_root.observation` from the request gives `invalid_runtime_input` / `missing-member`; this belongs to the request reader, not the result reader. | QSL-4219 (request-reader owner) |

## Decided-contract fixtures held for QSL-4237 (STD-778)

STD-778 decided the wires of V1-EVID-001 (`evidence-attachment/1`, FR-310-AC-4
to AC-6) and V1-EVID-006 (`counterexample-lineage/1`, FR-312-AC-4 to AC-6).
No compiler verb reads either document: on driver 5472f909 `fsl attach-evidence`
and `fsl lineage` are `unknown verb` (exit 20, no outcome document), `fsl export
--example-evidence` is an export request and `fsl replay` reads
`native-replay/1` only. A vector records what the standard requires only where
the compiler already meets it, so neither row has a vector, primary row or
rollup entry. The input documents in `fixtures/inputs/evid-001-*.json` and
`evid-006-*.json` are the decided-contract fixtures held for `QSL-4237`, which
adds the consumers. Their expected values below are hand-derived from the FR
wire text, not from a run; the consumer confirms or corrects them before they
become vectors.

| Fixture | Differs from the positive in | Expected (hand-derived) |
| --- | --- | --- |
| `evid-001-positive.json` | (claim, assumption, subject, method, run, artifact, evidence, decision) | claim `c1` `discharged`, decision `d1`, evidence `e1` |
| `evid-001-refusal.json` | edge 0 `to` is the `run` identity | `invalid_evidence_attachment` / `kind-mismatch`, member `/edges/0/to` |
| `evid-001-unresolved-cycle.json` | `e1` also `derived-from` the claim it supports | `c1` `unresolved`, reason `no-independent-evidence` |
| `evid-006-positive.json` | (r0 original, r1 shrink, r2 replay) | `replay_qualified` true, no limitations |
| `evid-006-positive-redacted.json` | r1 is a `redact` removing `y`; no later revision replays it | `replay_qualified` false, limitation `{claims [even-holds], fields [y], revision r1}` |
| `evid-006-refusal-verdict.json` | r1 `failure` differs from r0 | `invalid_counterexample_lineage` / `verdict-changed`, `/revisions/1/failure` |
| `evid-006-refusal-domain.json` | r1 `domain_valid` false | `invalid_counterexample_lineage` / `domain-invalid`, `/revisions/1/domain_valid` |

The `FR-197-AC-20` replay-request refusal in the V1-EVID-006 recipe is a
`native-replay/1` check and stays with the replay owner (`IR-92`).

V1-TOOL-005 keeps its recorded gap: FR-304 now defines `view-request/1` over
FR-298's view kinds and forms, but its positive result is bytes rendered from a
real checked package and `fsl render` is `unknown verb`. Key `QSL-4237`.

## Decided recording-obligation wires held for STD-704 (STD-779, STD-780)

STD-779 and STD-780 decided how the verdicts of V1-PROT-017, 019, 020, 021 and
022 are serialized: FR-059 "Recording obligation entries on the wire"
(FR-059-AC-8 to AC-14, FR-056-AC-6, FR-057-AC-9, FR-058-AC-11, AC-12). The
entries extend FSL FR-990's `obligations` of a recording-mode
`global-conformance` item of `filament-outcome/1`; no diagnostic code is added.
No qualified vectors for these five capabilities are published on main. The
completed QSL-4282 scope covered these five families, and draft PR #1029 holds
[candidate inputs and oracles](drafts/recording/README.md) outside
`complete-v1.json`; this section records the remaining STD-704 vector work
without promoting or duplicating that draft. These rows have no primary row
or rollup entry. For these five capabilities the row below is the current row:
it replaces the earlier input-gap row of the same capability in the table
above, including the "Missing:" wording of the gap rows (PR #1013 rewrites
those rows and its text yields to this section where they differ).

| Capability | Decided wire (held, no vector) | Tracking |
| --- | --- | --- |
| V1-PROT-017 | `channel-premise` entry at the channel's checked identity: `pending` (open), `satisfied` (closed, premise held), or `violated` with `duplicated`, `misordered`, `unexpected`, `missing` or `wrongly-correlated` by FR-059's precedence, witness ordered `[receiving, sending]`. | STD-704; draft candidates remain in PR #1029 |
| V1-PROT-019 | `window` entry: inside the inclusive interval `satisfied`, outside `violated` with `unexpected`, witness the one observation index; no reading `pending` (open) or `violated`/`missing` (closed). | STD-704; draft candidates remain in PR #1029 |
| V1-PROT-020 | One `compensation` entry per registration key; replay adds no entry; no `created` flag. The definitions-population refusal is `limit-reached` with `limit` `max_compensation_definitions`, setting `conformance.max_compensation_definitions`. | STD-704; draft candidates remain in PR #1029 |
| V1-PROT-021 | `violations` `retry-bound-exceeded` with `cause` `unexpected`; the six algebra limits as `limit-reached` over `temporal.limits.max_compensation_*`. | STD-704; draft candidates remain in PR #1029 |
| V1-PROT-022 | `violations` `registration-after-commit`, `compensation-before-forward-effect`, `compensation-after-commit` with `cause` `misordered`; an open recording with a missing input is `pending` with `awaiting`, a closed one settles by absence. | STD-704; draft candidates remain in PR #1029 |
