# Complete-V1 conformance corpus v1

This proposal defines the wire shape owned by QSpec FR-336. `schema.json` is
the closed Draft 2020-12 structural schema identified by
`filament.conformance-corpus/v1`.
`fixtures/complete-v1.json` contains the formatter example and positive and
refusal source vectors for the 13 section-1 V1-SRC capabilities and the 34
section-2 V1-TYPE capabilities. Section 3 has pairs for all 29 V1-EXPR
capabilities. Section 4 has positive and refusal vectors for all 26 temporal
capabilities. The temporal section identifies the result labels covered.
Captured backend pairs cover V1-BACK-001, 002, 004, 010, 011, 014 and 021;
the existing backend/tool pairs cover V1-BACK-015, V1-BACK-016,
V1-BACK-025, V1-EVID-003, V1-EVID-004, V1-EVID-007, V1-EVID-008 (collection
and protocol), V1-EVID-009, V1-TOOL-002, V1-TOOL-004, V1-TOOL-011 and
V1-TOOL-012. All 18 section-8 capabilities have a primary coverage row; seven
remain recorded gaps without vectors. V1-TOOL-003 has a CST pair.
V1-TOOL-010 has its analysis positive
and a refusal vector for an empty `generate` item list; its generate positive
remains a recorded gap. The Protocol section lists the grounded pairs;
V1-PROT-003 includes its language compile pair and distinct-package
linked-assembly tool pair.

FR-336 publishes the separate `native-frame-replay/1` mapping as
`$defs.FrameReplayRequest`. The [structural examples](fixtures/frame-replay-structural/README.md)
exercise its packet and change shapes. The [captured frame replay vectors](fixtures/frame-replay-captured/README.md)
exercise the public CLI against retained backend evidence. The generic
`runtime/replay` adapter still accepts `ReplayRequest`.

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

## Source vectors

Expected refusal details contain only fields defined by the compiler outcome.

The SRC-016 missing-member refusal expects `invalid_package` /
`missing-member` with the `/typed_node_schema` pointer in the named
extension-definition input.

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

Four sibling requests check TYPE-027 and TYPE-029 through the `fsl` CLI
without changing the authored vectors or their expected code, cause, value or
location.

Run these commands from `proposals/conformance-corpus-v1/fixtures/inputs`:

```sh
fsl run type-027-positive-request.json --format json
fsl compile type-027-refusal-request.json --format json
fsl run type-029-positive-request.json --format json
fsl run type-029-refusal-request.json --format json
```

The `fsl` CLI returns these outcomes:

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

The Section 7 inventory has 25 V1-BACK rows. Ten have authored pairs:
BACK-001, 002 and 014 command captures, BACK-004 typed runtime values,
BACK-010 and 011 TLA+/Lean export results, BACK-015 and 016 result-reader
pairs, BACK-021 abstraction compilation, and BACK-025's TLA+ export pair.
Fifteen rows remain recorded gaps or
no-vector decisions in the Backend section, including deferred BACK-005.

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
`malformed-declaration` at the induction name. These compile vectors make no
induction-proof claim.

### Assume-guarantee composition vectors

`V1-EXPR-029` and `V1-PROT-029` analyze one composition context: the program
`composition-system.native`, the component libraries `test/part-a` and
`test/part-b`, the Counter model and the `test`/`start` snapshot and universe.
Both components state `always holds(c.value <= 3)` over the one shared Counter
subject. Each request selects composition items only; the analysis adds the
premise items itself. Each expected value is the complete `filament-outcome/1`
document, compared whole.

Run these commands from `proposals/conformance-corpus-v1/fixtures/inputs`:

```sh
fsl analyze composition-context-analyze.json --format json
fsl analyze composition-absent-analyze.json --format json
fsl analyze composition-cycle-analyze.json --format json
```

| Vectors | Request | Exit | Expected |
| --- | --- | --- | --- |
| `V1-EXPR-029-positive`, `V1-PROT-029-positive` | `composition-context-analyze.json`, `SysAGRely` | 0 | Composition `proved` by backend `fsl-composition`, certification `uncertified`. The discharge record has rule `assume-guarantee` and slot order `[0, 1]`. Slot 0 (`PA::Bounded`, assumptions `[]`) and slot 1 (`PB::Capped`, assumptions `[0]`) are discharged by their own premise items. The `rely PB::Capped on PA::Bounded` slot 2 is discharged by peer slot 0. Both premise items are `proved` in the same outcome (FR-176-AC-1, FR-348-AC-1). |
| `V1-EXPR-029-refusal` | `composition-absent-analyze.json`, `SysAbsent` | 10 | Composition `refuted`, settlement `decisive-counterexample`, with an `interface-mismatch` counterexample: reason `absent`, component `PA`, premise slot 1 and the `test/part-a` `Bounded` clause node. `SysAbsent` relies on `PA::Bounded` but declares no such guarantee (FR-348-AC-2, FR-492 "Interface mismatch"). The `Capped` premise is still `proved`. |
| `V1-PROT-029-refusal` | `composition-cycle-analyze.json`, `SysCycleAG` and `Local` | 21 | Composition `unsupported`, `unsupported_projection` / `unsupported-requested-capability`, detail kind `composition`, form `fixed-point`, cycle `[PB::Capped, PA::Bounded]`; no premise justifies the cycle. The independent `Local` item is `proved` (FR-176-AC-3). |

The settlement requests for the FR-492 planner boundary, including the
assumption and subject mutations, stay with the
[protocol residual candidates](drafts/protocol-residuals/README.md); no public
`fsl` verb reads a `filament.planner-settlement/v1` request.

## Temporal vectors

Temporal cases compare complete outcomes for operators, clocks, captures,
progress, closure, late data and partial valuations.
Source refusals cover profile, clock-role, capture and atom admission.
False traces are violations; unresolved prefixes stay pending.
Infinite-profile trace success is tested, never proved.

Completeness uses record traces. Uncertainty controls cover bounded points,
half-open counter covers and interval overrides. Runtime binding-refusal
projection remains a gap.

`V1-TEMP-019` uses `runtime/run` to lower [clause C](fixtures/inputs/temp019.native).
The [closed-trace request](fixtures/inputs/temp019.json) yields the bounded-future
formula `G[0,3] p0` with atom `holds(c.level <= 2)` (exit 0). The
[origin-complete-history request](fixtures/inputs/temp019-unsupported.json)
retains the closed-trace classification, reports `unsupported` for direction
and omits the formula and atoms (exit 21). Both expectations preserve the
complete `native-tl-lowering-result/1` document.

`V1-TEMP-025` uses `runtime/analyze` over the same
[counter](fixtures/inputs/temp-025/workflow.fsl) for five FR-521-AC-2 controls.
Each expectation is the complete `filament-outcome/1` document, including
the original accounting, evidence and result axes.

| Request | Item result | Activation / execution / truth / settlement | Exit |
| --- | --- | --- | --- |
| [Bounded](fixtures/inputs/temp-025/proved.json) | proved | active / completed / true / closed-scope | 0 |
| [BelowTwo](fixtures/inputs/temp-025/refuted.json) | refuted | active / completed / false / decisive-counterexample | 10 |
| [Depth 1](fixtures/inputs/temp-025/horizon.json) | inconclusive | active / completed / null / unsettled | 22 |
| [One state](fixtures/inputs/temp-025/resource.json) | incomplete | active / failed / null / unsettled | 22 |
| [Empty engine set](fixtures/inputs/temp-025/unsupported.json) | unsupported | unavailable / null / null / unavailable | 21 |

The depth bound yields `bound-reached`. The state limit yields `limit-reached`
with `model_check.max_states` set to 1. Its `failed` execution axis supplies
no evidence for a `failed` item result. The separate FSL owner control is
`a_request_whose_clause_root_does_not_resolve_settles_failed` in
`fsl-analyze/tests/it/closure_certificate.rs`. Verification of that control
is pending. The five public vectors claim no `failed` item result.

`V1-TEMP-017` exercises revisioned replay of one finite-window obligation
(FR-160-AC-3). [Seen](fixtures/inputs/temp-017-positive.native) requires a
level of 2 within the inclusive window from 0 to 5 ms. The records at stamps
0 and 4 both have level 0. Two out-of-order samples arrive at 6 ms, after
the allowed lateness of 2 ms for their stamps of 3 and 2. The
[original outcome](fixtures/inputs/temp-017-original-expected.json) refutes
the clause at lineage 0. Its first item's `evidence_ledger` is the complete
[shared ledger](fixtures/inputs/temp-017-evidence-ledger.json). Both repair
requests name that item's `result_identity` in `relation.superseding`.

Run these commands from `fixtures/inputs/` with the cohort E binary recorded
under [Runtime vector inputs](#runtime-vector-inputs).

| Command | Exit | Result |
| --- | --- | --- |
| `fsl run temp-017-original-request.json --format json` | 10 | Shared predecessor, refuted. |
| `fsl run temp-017-positive-request.json --format json` | 0 | Admit the sample at stamp 3, level 2. The clause holds and the result is `tested`. |
| `fsl run temp-017-refusal-request.json --format json` | 10 | Admit only the sample at stamp 2, level 1. The clause remains `refuted`. |

Only `admit_late[0]` changes between the repairs. In event-time order
0, 2, 3, 4 the admitted samples have indices 2 and 1 respectively. Both
repairs retain the obligation key and replace the original result at lineage
1. The corpus class `refusal` identifies the adverse replay. Its complete
`filament-outcome/1` value records a violation and the observed counterexample.

`V1-TEMP-023` has independently executed infinite-trace model-analysis
requests over the Counter cycle 0,1,2,3,0. `Bounded` (`always value <= 3`)
is proved exhaustive and certified; `TooSmall` (`always value <= 2`) is
refuted with its reproduced counterexample. Each complete public outcome is
stored. This is source-route evidence; a separate package-route comparison
and unsupported formula forms are outside these two cases.

`V1-TEMP-026-positive` selects `engine_set: "empty"` through the public
`native-analyze/1` request. Its full outcome retains Driver's default hybrid registry row,
contains no ordinary liveness candidate, and has one
`unsupported-requested-capability` disposition and an incomplete aggregate.
`V1-TEMP-026-refusal` supplies an unknown selector and checks the complete
`invalid-request` outcome before analysis. Neither
vector claims the temporal assertion was proved.

## Section-8 evidence-backed vectors

The current fixture has runnable pairs for V1-TOOL-011, V1-TOOL-012, V1-EVID-003
and V1-EVID-004 (the gate and corpus-qualification section below) and runnable
CLI pairs for V1-TOOL-002 (the analyzer's successful result and the `prove`
wrong-wire refusal), V1-TOOL-004 (format success and its syntax refusal), and
the analysis positive for V1-TOOL-010. TOOL-010's `generate` refusal is a
complete `fsl` CLI outcome value. A CLI `--example` request is only
scaffolding and is not recorded as an execution result.

The `fsl` CLI routes `prove` (`native-prove/1`) and `generate`
(`native-generate/1`), so FR-522's `unsupported_operation` /
`operation-not-routed` refusal does not apply to them, and the corpus carries no
vector for it.
The prove refusal below is grounded in FR-833-AC-21 and is the complete
typed outcome `fsl prove` returns for a `native-analyze/1` request. The generate refusal
uses the complete typed outcome returned for the FR-834 empty-items request;
FR-834 specifies the invalid-request disposition and exit status but no
diagnostic cause or source locus.

| Vector | Expected | Owning criterion |
| --- | --- | --- |
| `V1-TOOL-002-refusal-prove-wrong-wire` | `fsl prove` receives the `native-analyze/1` request document in `inputs/tool-analyze-request.json` and returns an operation-`prove` `filament-outcome/1` refusal, code `invalid-request`, exit `20`, with `details` `{"path": "/format", "accepted": ["native-prove/1"]}`. The expected value is the complete outcome document; no cause or source locus is specified. | `FR-833-AC-21` (FR-833 "Inputs": another `format` refuses `invalid-request`, exit `20`, naming `/format` and the accepted format) |
| `V1-TOOL-010-refusal-generate-empty-items` | `fsl generate` receives `native-generate/1` with an empty `items` array and returns an operation-`generate` `filament-outcome/1` refusal, code `invalid-request`. The expected value is the complete outcome document; no cause or source locus is specified. | `FR-834` "Inputs" and "Request members" (items is required and nonempty; exit `20`) |

This gap is documented, not a guessed value:

| Capability or vector | Why no value is grounded |
| --- | --- |
| `V1-TOOL-010` generate positive | FR-834-AC-1 requires FR-331 artifact bytes and source map for a supported target; no AC fixes those bytes for a corpus source. |

The following seven section-8 rows have primary coverage but no vectors. Each
remains a recorded gap, not a guessed pair. Every recipe in the inventory
states that it claims no execution, and no corpus consumer operation exists for
the subject named below (the corpus has `language` compile/export, `runtime`
run/analyze and `tool` analyze/format/prove/generate only). The `_fsl-audit`
register is absent, so no register row is cited.

| Capability | Why there is no vector |
| --- | --- |
| V1-EVID-001 | FR-310 (FR-310-AC-4 to AC-6) defines `evidence-attachment/1`. No `fsl` verb reads it (`unknown verb`, exit 20), so no vector; the decided-contract fixtures are held below. |
| V1-EVID-006 | FR-312 (FR-312-AC-4 to AC-6) defines `counterexample-lineage/1`. No verb reads it, so no vector; `replay-request.json` stays a closed-shape example. Fixtures held below. |
| V1-TOOL-001 | Rust library API (typed predecessors, compile-fail wrong-artifact case); not a corpus consumer. |
| V1-TOOL-005 | FR-304 defines `view-request/1`, which selects an FR-298 view kind and form. No consumer runs it: `fsl render` and `fsl query` return `unknown verb` (exit 20, no outcome document), and `render` is a library operation of `fsl-inspect` with no request wire. A vector would need a corpus `view` operation and adapter; the positive result needs a real package render, so none is hand-derived. |
| V1-TOOL-006 | Needs the driver's third-party process provider executable and its frame protocol; the corpus has no provider-configuration input kind. |
| V1-TOOL-007 | FR-306-AC-4 assigns the outcomes (unknown argument exit 20, unsupported backend exit 21); the corpus has no `tool` run-with-engine subject or adapter, and its refusal form needs a code and cause the recipe does not spell. |
| V1-TOOL-008 | Needs three sources under supplied library identities `L`, `Z` and main; the corpus input has no identity-labelled library kind. |


## Gate and corpus-qualification vectors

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
vector:

| Capability | Residual |
| --- | --- |
| V1-EVID-003 | FR-336-AC-2 and FR-311-AC-2: remove a required positive vector (for example `V1-SRC-001-positive`) from a corpus copy while keeping its primary row, and expect the retained missing-vector gap. The required-class rule (`missing-required-vector`) is specified in FR-311-AC-5 and FR-336-AC-18. |
| V1-TOOL-012 | FR-453-AC-7: the distinguishing-unit constructor (`time M dense unit ms;`, parent prohibition is declaration-form, child admits) edge result has no concrete expected value in the recipe. |

## Backend coverage and decisions V1-BACK-001 to 024

The corpus publishes 46 captured vector rows for BACK-001, 002, 004, 010, 011,
014 and 021, from 40 selected command invocations. All input bytes are the original
executed requests and their complete file closures. Source/package outputs
were compared byte-for-byte. BACK-001 and 014 share the same two supported
and two known-unsupported captures; BACK-002 reuses those supported baselines
and adds the two ordered sibling requests. Shared output is not counted as
another command execution. BACK-015 and 016 retain their existing result-reader
pairs, separate from these captures. The remaining 15 rows in the 001..024
range have no vector; the table records their gaps or ruled library, audit
and IR-phase decisions. BACK-025 retains its existing pair outside this range.

The original 44 captured rows from 38 command invocations used the cohort-C
public `fsl` command: Driver
`b7f168da0d4033b3c90c143819b8f9eecca69375`, FSL
`5e04406c27aefdfc097c138bf22664d4cd7e2044`, Codegen
`be9aeb1511fef5c72fdf905adcdddec6fcf9d549`, model/IR
`d5da7359dd0a1ba37658c351474f144eddc7cfde`, schema
`45b47fdca9d82dbd99530faaa734cca63ddb6e21`; binary SHA256
`f8f1c9db536bd3a8f12145d0dfc26effb83ccc8cfe642a433b7cabef64cceec9`.
The commands are `fsl prove inputs/backend-prove/<request>.json --format json`,
`fsl run inputs/backend-values/<request>.json --format json` and
`fsl export inputs/backend-{export,fidelity}/<request>.json --format json`.
No provider configuration, observer or external prover/solver process was used.

BACK-021 adds two rows from two command invocations on cohort E: Driver
`e863fce536dcca0e8a70d06b07a71db3f486ed0a`, FSL
`0a7e855b7d339e94c5845d81459372b3c7600022`, Codegen
`6922de2ac8178b49fc6d1d5872003c1cec4e564f`, model/IR
`a6398b2c092fcd9b08204c1e53d25fc201dc4123`, standard/schema
`6ae176ebd8d8812aa8bc53dde311b9b34210d7d2`, eval
`84326a0eab4f6bf5d961f37e9056f7cf1ee1b232`; binary SHA256
`3a482c1acfce9fb69a12aa8c60ac9fd9a412943126472dc63fb7e08f271b4029`.
In each `inputs/backend-abstraction/{positive,refusal}` directory the command
is `fsl compile compile.json --output checked.json --format json`.
The positive oracle is the complete checked-package artifact, including its
source map and checked term data. It was captured from cohort E as a 53,656-byte
artifact; the schema has since made the field `view` and the empty
`clause_population_*` groups required (FR-322, FR-451-AC-9), which the cohort-E
binary did not emit, so the published value carries them by hand edit (the
relation node's view operand precedes its Order operand) until the cohort is
recaptured. Stdout only reports lifecycle
and package path/length metadata. The refusal oracle follows the existing
`language/compile` code/cause/locus contract. Raw stdout, empty stderr, actual
exits 0/20, inputs, artifact and lock provenance were archived before authoring
the expectations. Cohort E retains the separately recorded Codegen fixture
and configured JIT helper failures; these captures claim no whole-suite pass.

The prove and run expected values are the complete printed
`filament-outcome/1` documents. Export values are the complete printed
`result` objects, including the entire export package, text, records and
refusal: the existing `language/export` adapter selects that value when the
outer diagnostics list is empty. No accounting, identity, generated region
or semantic output is masked. Original CLI envelopes remain the capture
evidence; this publication does not add execution results to `results`.

Public command evidence is distinct from official corpus qualification.
FSL FR-350-AC-44 intentionally excludes negotiated requests from its
`tool/prove` adapter, so it does not execute BACK-001/002/014; that subset is
recorded on QSL-4728 and is not a route defect. FR-350-AC-26's runtime adapter
accepts the source function requests, but its current subset excludes the
package arm; BACK-004 package rows remain public command evidence. The
operation owner's current unsupported classifier (Driver `src/outcome.rs`
22–42, wired by `src/qualification.rs` 78–83) does not classify
`tool/prove` whole values or `language/export` result values, so the authored
policy remains unbound for these captures and grants no unsupported
exemption or qualification PASS. Both required vector classes being present
does not establish their execution or eliminate that qualification gap.

The ordinary exporter admits TLA+ and Lean, without introducing a Verus
profile for the other rows. A refusal before a selected capability runs does
not establish its negative case. Typed incomplete results and the exact
unsupported capability/fidelity outcomes below retain their own meanings.

| Capability | Evidence or disposition |
| --- | --- |
| V1-BACK-001 | Captured source/package `prove` pairs over `VV01` (`x + 1 > x`, `Int[0,255]`): `value-checker` proves exhaustively and uncertified (exit 0); selecting known `contract-checker` retains the claim and settles `unsupported_projection` / `unsupported-requested-capability` (exit 21). Whole command outputs are stored. FR-350-AC-44 excludes their negotiation from the official prove adapter. Cohort C's Driver classifies expected values only for `runtime/analyze`; these adverse values are published command output, not policy-qualified, and an empty policy grants nothing. |
| V1-BACK-002 | Captured standalone supported terminals and ordered supported-plus-`absent` backend requests, on source/package routes. The first complete item equals its standalone item; the second settles `invalid_capability` / `unknown-backend`, with ordered accounting and aggregate exit 20 (FR-833-AC-9). The exhaustion variant is not covered and no charge fixture is manufactured. The prove adapter restriction remains explicit. |
| V1-BACK-003 | No command vector: whole-package lowering under `CompleteLoweringProfileV2` is a Contract IR library operation; the standard defines no command request. Existing `tests/it/checked_package_v2_lowering.rs::tc_050_every_family_lowers_with_its_exact_closure_and_identity` carries IR TC-050, whose artifact references FSpec TC-217. Strict reader mutations are separate evidence in `tc_044_reader_refuses_strict_wire_and_identity_mutations` and `tc_048_fspec_adverse_mutations_refuse_as_recorded`; these tests were not rerun here. |
| V1-BACK-004 | Captured default-engine source/package function results for Boolean, large Integer, reduced Rational and Sequence. Source and package Sequence outcomes use FR-550's exact `{"sequence":[...]}` run-value form, with elements in FR-650's run-value form; their typed outcomes compare exactly. Zero-work accounting requests are excluded because work-accounting qualification cases were retired; this corpus makes no claim about front-end limit settings. No engine operand or AOT/JIT claim. A function-context graph operation is not admitted by the checked profile, so no graph function is credited; temporal/protocol execution remains with the TEMP/PROT vectors. Source adapter and public package-command evidence are distinguished above. |
| V1-BACK-005 | No vector: Kani proof-harness work is deferred with the IR phase by the 2026-12-13 decision, existing QSL-4266. FR-834-AC-22/23 retain their planned/unrun clause-harness boundary; cohort C's generator reports `V2ValueClauseNotRendered`. An unrelated pre-read or unsupported-only output does not establish generated harnesses. |
| V1-BACK-006 | [Captured CLI vectors](fixtures/frame-replay-captured/README.md) reproduce the Kani Twin counterexample (exit 10) and refuse an envelope target collision (exit 20). The permitted sibling settles Inconclusive (exit 0). Official `runtime/replay` qualification still needs retained-frame adapter support. |
| V1-BACK-007 | Needs the OCL mapper's measured output regions and the typed unrepresented disposition at the mapper; no mapper adapter or measured refusal exists. |
| V1-BACK-008 | Needs the SysML/KerML mapper's measured output and the typed `unrepresented` mapping result; no adapter exists. |
| V1-BACK-009 | Needs a FRETish mapper adapter; the adverse oracle is the allowed set `{unrepresented, refused}`, which a single `expected` disposition cannot hold. |
| V1-BACK-010 | Captured TLA+/Lean `Low` exports through source/package routes; four repeated exports under changed cwd/timezone are byte-identical, including package/text/records. Target lengths are 2621/5307 UTF-8 bytes; request-local `export.output_bytes` of 2620/5306 yields the exact typed output-byte incomplete result (exit 22), no partial package/text. The region-overrun mutation remains library evidence: Contract IR `tests/it/output_mapping.rs::tc_043_candidate_regions_dependencies_and_work_fail_closed`, not a command vector or a mutation of these outputs. |
| V1-BACK-011 | Captured source/package TLA+/Lean `SlowEnough` accounting: `minimum_fidelity:any` assembles one actual unrepresented record; removing only that member selects the conditional floor and refuses `below-fidelity-floor`, naming the same obligation (exit 21). `Low`'s preserved accounting remains in BACK-010. No record is omitted or relabelled as preserved. The omitted-record/region control is FSL `fsl-export/src/map.rs::an_obligation_with_no_record_or_no_region_fails_the_mapper`; its private test is not a vector. Cohort C's Driver classifies expected values only for `runtime/analyze`; these genuine floor values are published command output, not policy-qualified. The empty policy grants no exemption. |
| V1-BACK-012 | No command vector: integrity method is audit. AD-003's native-authority boundary and FR-122-AC-5/FR-124-AC-5 prohibit external generated text or parser acceptance gaining native authority; TC-155 prescribes the inspection. No automated complete authority-graph promotion audit was found in the inspected FSpec tests and cohort-C exporter/guard paths; no audit execution is claimed. |
| V1-BACK-013 | No command vector: NFR-061 and TC-147 prescribe runtime-containment inspection. The inspected Rust `fsl-export/Cargo.toml` sets `publish = false`; existing observer-refusal tests include `an_observer_the_build_cannot_run_is_unsupported`. These are not a complete containment audit or an observer-removal package-byte comparison; no such automated audit was found in the inspected scope, and TC-147 was not executed here. |
| V1-BACK-014 | Captured the same genuine source/package supported and known-unsupported `prove` command outputs as BACK-001. The requested kind/backend and checked claim are retained; no provider result is manufactured. FR-350-AC-44 excludes negotiation, and cohort C's Driver classifies expected values only for `runtime/analyze`. These adverse values are published command output, not policy-qualified; the empty policy grants no exemption or qualification PASS. |
| V1-BACK-017 | Not built; deferred with the IR deductive phase. The inventory's decision requires declared assumptions and child clause formulas to imply the parent clause formula over one identical checked subject; results are never premises, unsatisfiable assumptions never settle `proved`, and no new claim kind is introduced. |
| V1-BACK-018 | No vector: real process registration and the bounded Kani provider are deferred with the IR phase. Cohort-C Driver `cli/commands.rs` accepts process engines only for unbounded value-validity/temporal-satisfaction (or the corresponding hybrid arm), excluding a bounded-only Kani hello. Existing internal `backend_provider::tests::invalid_domains_reach_fsl_admission_without_driver_reclassification` checks `invalid_capability` / `invalid-domains` with `[quantity]`, not the recipe's empty-array mutation or a real provider process. |
| V1-BACK-019 | The positive recipe is a `native-prove/1` request against an SMT backend registration (cvc5 with Z3 cross-check); the adapter rejects claim-item negotiation, no cvc5 backend is registered and no request document is authored. |
| V1-BACK-020 | No public Verus export profile or request exists. The ConfigVersion Verus emission and missing-binding disposition therefore have no consumer route. |
| V1-BACK-021 | Captured native-compile pair (the positive value carries the required `view` and `clause_population_*` fields by hand edit, see above) over the SHOP model and singleton `Link` object binding: Order maps to Rust `store::Order`, field `id` to `id`, with no population/frame bindings. Paid has its own `pre(self.id) > 0 implies self.id = pre(self.id) - 1` guard: a model's kept CanPay gives no facts to kept Paid under FR-146 item 6. Changing only the quoted Rust type to `9lives` refuses `invalid_model_binding` / `malformed-declaration` at source `test:abstraction-rust-unit` region `[153,159)`, naming that segment; no checked artifact is emitted. This covers FR-450-AC-5 lexical binding and FR-353-AC-1's object portion, not triple/duplicate bindings or proof emission. |
| V1-BACK-022 | The ordinary `language/export` adapter does not expose item-local implementation-binding results or a Verus emission route. Thus it cannot return the FR-353 `ExportRefusal::Unbound` result for the ParentOrder implementation item. |
| V1-BACK-023 | The refinement certificate check is a Rust test construction (`World::new`, `certificate(request, 7)`); no adapter or input bytes. |
| V1-BACK-024 | The comparator's 256 recorded member verdicts have no corpus form or adapter; the `VV-01` model exists only as a provider vector. |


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
type sections, 29 grounded Expression and 23 grounded Temporal capabilities,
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

The pairs establish declaration admission and rejection, not execution of runtime
bindings, delivery premises or recovery. No protocol capability is represented
by a generic unsupported operation or by an empty protocol.

Three further pairs use the same candidate form. V1-PROT-003 is a native-compile pair: a role on an object type is admitted (two roles may bind one type and stay distinct slots, FR-050-AC-5), and a role on a record type refuses `invalid_model_binding`/`malformed-declaration` at the role's target name (FR-465-AC-1). V1-PROT-008 and V1-PROT-015 are native analyze pairs over a request/response sequence with a return channel: the in-order closed recording settles `proved`, and the recipe's receive-before-send recording settles `refuted` with `causal-order` obligations `violated`/`misordered`, the `Placed` to `Got` communication at witness positions `[0,3]` (FR-059-AC-2). V1-PROT-015 reverses the observation array and remaps `local_order` and `correlations` (FR-737-AC-2): it settles the same outcomes, and the refuted witness positions are the same two observations under the remap, `[3,0]`. These older V1-PROT-008/015 values retain the V1-PROT-026 candidate form and are not regenerated here. The former RUN003 obligation-basis question is closed by current FR-059-AC-7 and FSL FR-990; the newly captured RUN003 values below preserve distinct projected obligations with recording basis `observed`. The analyze results also carry no FR-331 per-item accounting, as V1-PROT-026 omits it; the two analyze pairs (008 and 015) inherit that omission, and no accounting is authored here. The V1-PROT-008 positive is a closed in-order recording, not the recipe's FR-052-AC-1/AC-6 linear-extension oracle, which no corpus operation returns. V1-PROT-003 covers the compile-time role type rule (FR-465-AC-1, FR-050-AC-5) and has an additional tool pair for linked semantic assembly: distinct package-owned ports are preserved in the admitted result, and an unresolved port refuses with its owning source and span (FR-050-AC-2, AC-4). The linked pair is available to the `tool/linked-assembly` subject; the original language pair is separate.

Draft native linked-role inputs and typed ownership/refusal expectations are
listed with the [protocol residual candidates](drafts/protocol-residuals/README.md).
The `tool/linked-assembly` pair is promoted into `fixtures/complete-v1.json`
with materialized inputs under `fixtures/inputs/`; the draft expectations remain
its independent source record.

V1-PROT-002, 026 and 031 are grounded by their runtime analyze pairs.
V1-PROT-012 is an executed public `fsl analyze` pair. Its positive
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

V1-PROT-029 is an executed public `fsl analyze` pair over the composition
context in "Assume-guarantee composition vectors" above. The positive shares
`V1-EXPR-029-positive`'s request: the acyclic `SysAGRely` proves with its
discharge record. The adverse request selects the mutual-rely `SysCycleAG`
with the independent `Local`; the cycle settles `unsupported`, form
`fixed-point`, and `Local` stays `proved`. The pair has no vector for a
supported cyclic composition under the guarantee-powerset profile
(FR-176-AC-4, AC-6, AC-7) or for a `weaker` interface mismatch. The FR-492
planner-settlement inputs remain draft candidates because no public `fsl`
verb reads them.

The PROT-006 and RUN003 recording values preserve the original authored
runtime binding, qualified recording, program and model. The communication
case retains one message and two distinct receiving deliveries. The additional
PROT-006 attempt/effect case replays one complete effect key beside its
successful establishing attempt without creating a duplicate effect. Changing
that key's relationship facts declines at `/observations/1/record`. These
cases do not claim the separately ignored failed-attempt/retry fixture ran.

PROT-030 promotes the original CAS and lost-update source requests from the
residual candidates. The CAS result is exhaustive and uncertified. The
lost-update result is refuted and carries its reproduced counterexample and
replay; the four concrete actions leave value 1 where the abstract two-increment
protocol requires 2. Complete post-state keys and all output members are kept.
An admitted-package comparison remains separate.

These five newly published capability pairs (PROT-006, PROT-030, RUN002,
RUN003 and TEMP-023), including the additional attempt/effect positive, use
complete stdout captured with Driver
`b7f168da0d4033b3c90c143819b8f9eecca69375`, Codegen
`be9aeb1511fef5c72fdf905adcdddec6fcf9d549` and FSL
`5e04406c27aefdfc097c138bf22664d4cd7e2044`. The model/IR owner is
`d5da7359dd0a1ba37658c351474f144eddc7cfde` and the schema owner is
`45b47fdca9d82dbd99530faaa734cca63ddb6e21`. The public CLI binary's SHA256
is `f8f1c9db536bd3a8f12145d0dfc26effb83ccc8cfe642a433b7cabef64cceec9`.
Expected values are those whole printed JSON documents, serialized as JCS;
no counter, diagnostic, identity or source member is masked. Prior results and
criterion rollups are unchanged; these receipts add no qualification verdict.

Run from `proposals/conformance-corpus-v1/fixtures/inputs`:

| Command (`--format json`) | Exit | Published observation |
| --- | --- | --- |
| `fsl analyze prot-006/communication/analyze.json` | 0 | PROT-006 and RUN003 positive: closed Flow proved, recording basis `observed`. |
| `fsl analyze prot-006/attempt-replay/analyze.json` | 0 | PROT-006 additional positive: equal effect-key replay, no duplicate effect. |
| `fsl analyze prot-006/identity-contradiction/analyze.json` | 20 | PROT-006 refusal: conflicting business-effect relationship facts. |
| `fsl analyze run-003/wrongly-correlated/analyze.json` | 20 | RUN003 refusal: wrong message correlation, exact diagnostic pointer. |
| `fsl analyze refinement-cas-analyze.json` | 0 | PROT-030 positive: proved, exhaustive, uncertified. |
| `fsl analyze refinement-lost-analyze.json` | 10 | PROT-030 adverse: refuted, replay reproduced. |
| `fsl run run-002-positive-run.json` | 0 | RUN002 positive: tested true. |
| `fsl run run-002-refusal-run.json` | 10 | RUN002 adverse: refuted false, not malformed input. |
| `fsl analyze temp-023-positive-analyze.json` | 0 | TEMP-023 positive: proved, exhaustive, certified. |
| `fsl analyze temp-023-refusal-analyze.json` | 10 | TEMP-023 adverse: refuted with decisive counterexample. |

V1-PROT-025 adds a supplied finite protocol trace pair through public
`fsl analyze prot-025/positive.json --format json` (exit 0) and
`fsl analyze prot-025/refusal.json --format json` (exit 20), from the inputs
directory. The positive replays three genuine `Placed`, `Got` and finish
steps through the `Ship` branch; required temporal clause `Holding` settles
`holds`, with trace identity `test/order-trace` and bounded-complete depth 3.
The adverse retains the complete genuine `Got` wrapper as its first step:
it declines `invalid_runtime_input` / `invalid-value` at position 0. It is
well-formed input with a stale transition, rather than a carrier-shape refusal.
The steps and post-state keys came from a public counterexample over the same
authored source, model and source identity; no encoded state keys were authored.
Omitted and explicit initial-state index 0 produce equal complete outcomes;
both pair members also retain identical outcomes under changed relative
request paths and working directories, without path normalization.

These two complete printed outcomes use Driver
`e863fce536dcca0e8a70d06b07a71db3f486ed0a`, FSL
`0a7e855b7d339e94c5845d81459372b3c7600022`, Codegen
`6922de2ac8178b49fc6d1d5872003c1cec4e564f`, model/IR
`a6398b2c092fcd9b08204c1e53d25fc201dc4123`, standard/schema
`6ae176ebd8d8812aa8bc53dde311b9b34210d7d2` and checked/eval
`84326a0eab4f6bf5d961f37e9056f7cf1ee1b232`. The frozen CLI SHA256 is
`3a482c1acfce9fb69a12aa8c60ac9fd9a412943126472dc63fb7e08f271b4029`.
The request explicitly selects the provisioned `s0` source observation, as
required by the current public replay route. This source-route pair does not
claim admitted-package parity, exhaustive protocol proof, full strict-reader
qualification or a whole-envelope qualification verdict. The producer cohort
retains its recorded Codegen fixture and Driver configured JIT helper failures.
Existing results and criterion rollups remain unchanged.

V1-PROT-007 exercises the `related by` guard in FR-051-AC-9 through
`runtime/analyze`. Both [positive](fixtures/inputs/prot-007/positive/positive.json)
and [refusal](fixtures/inputs/prot-007/refusal/positive.json) requests retain
the captured filename `positive.json` and the same request-local trace identity
`test/order-trace`. Each directory supplies its own snapshot and trace. Both
traces record the same `Main/Placed` send and payload with distinct post-state
keys. The declared relationship is `Owns = M::owns`, whose model identity is
`ix://test/fill/relationship/Cell-owns-Cell`.

With the complete extent containing `(c, c)`, the one-step replay is proved
and certified at bounded-complete depth 1 (exit 0). With the complete extent
empty, replay declines the send with `invalid_runtime_input` / `invalid-value`
(exit 20). The item diagnostic identifies position 0, node `Main/Placed` and
relationship `Owns`. The stale transition in V1-PROT-025 reports position
alone. The corpus retains the two complete command-library outcomes. This
source replay pair leaves successor enumeration, annotation order and
checked-package equivalence to their separate controls.

The inventory rows with a gap row below are explicit input or route gaps and have no primary
coverage entry. The missing facts are:

| Capability | Inputs and oracle still needed |
| --- | --- |
| V1-PROT-017 | The verdict wire is decided: see "Decided recording-obligation wires" below (`channel-premise` entry, FR-059-AC-8 to AC-14). Not published: the corpus has no qualified recording result. |
| V1-PROT-018 | Missing: a producer-owned path from authored files through the admitted activation relation, selected trigger and genuine immutable capture result to the selected/offered assessment inputs. A legacy Binding JSON, capture identifier or Boolean activation carries no such authority. Inactive versus recovered recording scope remains distinct. |
| V1-PROT-022 | The ordering-violation names and the `pending`/`awaiting` result are decided and implemented (FR-057-AC-9); FR-737 `commit` and `recovery` observations provide the route. Not published: no qualified recording result. |
| V1-PROT-023 | FR-059-AC-15 and FR-736 specify each compensation attempt outcome and the separate instance recovery summary. Missing: a qualified corpus result for the full untriggered, failed-saga, retry and recovery cases. |
| V1-PROT-024 | The `duplicate-effect` obligation kind, `duplicated` cause, deterministic witness and identity-contradiction refusal pointer are specified. Missing: a qualified corpus result for duplicate-effect and reused-key cases. |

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

The corpus covers 20 runtime capabilities in 48 vectors. RUN006 and RUN007
use seven typed qualification packets described below. RUN011 uses five
batch monitor requests and compares the complete `filament.monitor-run/1`
document under `expected.value`. RUN004 adds two incremental stream vectors
and RUN021 adds two policy-plan vectors. The other 32 vectors
cover RUN001, RUN002, RUN003, RUN005, RUN008, RUN009, RUN010, RUN012, RUN013, RUN014, RUN015,
RUN016, RUN017, RUN018 and RUN019, including two extra RUN010 boundary rows.
These 32 vectors select the existing `run` or `analyze` operation and compare the
native value under `expected.value`: the `filament-outcome/1` envelope, or for the
specialized RUN017 and RUN019 positives the public native result record
(the verification-plan record, the synthesis outcome).
The packet exit codes (RUN017 22 and 20, RUN019 0 and 20, RUN014 positive 10 and refusal 20) are not vector members; they follow from the category
(FR-301, FR-824-AC-1: the highest severity wins, so refuted alone is 10 and refuted with a blocked step is 22). In a `filament-outcome/1` envelope the root `result` is
present, including `null` when the operation has no value. Clause refusals and item dispositions carry their own causes;
a native request-reader diagnostic may have null cause and locus.

The command vectors for RUN004, RUN021, TEMP019 and TEMP025 retain the
complete public command-library outputs. The independent captures under
[`tests/fixtures/command-routes`](../../tests/fixtures/command-routes)
serve as comparison oracles outside the listed inputs. Publication leaves
prior results and criterion rollups unchanged and makes no qualification claim.

RUN002 now uses the admitted finite clause-run request.
Its older monitor packets remain separate. The table identifies the remaining gaps.

The input constructors and owning requirements are in
[the runtime recipes](../../docs/protocol-runtime-conformance-inputs.md#runtime-pairs).
The following table distinguishes authored pairs from remaining work. A primary
row records authored applicability; it does not record a candidate pass or
qualification of every criterion in that capability family.

| Capability | Owning contract and authored observation | Remaining boundary |
| --- | --- | --- |
| RUN001 | FR-180-AC-5; complete model-identity state clause is true from inherited=3 and effective field=7. Missing required self declines with `wrong_snapshot` / `wrong-observation`, without truth. | Additional semantic-false cases are outside this pair. |
| RUN002 | FR-364, FR-323, FR-114-AC-1: two native clause-run requests over the supplied Counter observations 0,1,2. `eventually[0,2]` is tested true (exit 0); `eventually[0,1]` is refuted (exit 10), preserving the complete witness and axes. | The adverse vector is semantic false, not an input-admission refusal. Typed missing-snapshot and empty-loop cases are not claimed by this pair. |
| RUN003 | FR-059-AC-1, AC-2, AC-5, AC-7: the closed qualified Flow recording proves; changing the message correlation declines with `invalid_runtime_input`/`invalid-value` at `/observations/1/keys/message`. | Separate communication and checked message-edge obligations retain equal public projections, as FR-059-AC-7 requires; recording basis is `observed` (FSL FR-990). No merging or relabeling is performed. |
| RUN004 | FR-114-AC-1, AC-2, AC-5 and FR-311-AC-7, AC-8. Reaches and Never settle true and false on the third sample (exit 10). The covered-watermark case refuses record index 4 and preserves two ledger positions (exit 0). | The `runtime/monitor` pair checks the exact event stream and summary. Batch execution and checkpoint equality are separate checks. |
| RUN005 | FR-521-AC-2; proved maps to active/completed/true/closed-scope, an unsupported item maps to unavailable/null/null/unavailable, while the generated successful deadlock item remains unchanged. | This pair reuses the RUN015 inputs and expected values byte for byte (only the vector and capability ids differ); it adds no RUN005-specific input. Not covered: the refuted mapping (active, completed, false, decisive-counterexample), incomplete mappings, function-without-axes and the FR-061 AxisOmitted and scope-axis API cases. |
| RUN006 | FR-115 and FR-061. Typed `plan-authority` vectors retain the original emission and read evidence, reject a changed claim ordinal and refuse an empty progress request. | Library capability with public FSL entries, qualified through FR-1060 to FR-1063. The standard defines no command request for it. |
| RUN007 | FR-112 and FR-113. Typed `closed-population-query` vectors count two adjacent windows and an explicit snapshot, and refuse a foreign population identity. | Library capability with public FSL entries, qualified through FR-1060 to FR-1063. The standard defines no command request for it. |
| RUN008 | FR-180-AC-5, FR-049-AC-2, AC-8; o1 has reservations2+2 and distinct refunds2+2; d1,d2 reference r1 and d3 references r2. The function completes Boolean true: effect total4, not receipt total6 or amount-deduplicated2. Incomplete refunds refuse `incomplete_population` / `incomplete-scope` at the source population query. | Authored native execute pair. The `fsl` CLI completes the positive with Boolean `true` and refuses the incomplete input with `incomplete_population` / `incomplete-scope`. |
| RUN009 | FR-111-AC-1, AC-2, AC-4 through AC-8; declared Order-hasRefund-Refund links o1 to r1 and o2 to r2, despite their shared provider. Native refunds(o1) completes canonical Option(Some(r1)). Marking only that extent incomplete refuses `incomplete_population` / `incomplete-scope` at order.refunds even though its known edge remains. | Authored native execute pair. Required-slot correlation outcomes and optional complete-empty navigation remain distinct; no full criterion-family qualification is claimed. |
| RUN010 | FR-180-AC-1, AC-4, AC-5; ParentOrder is true for 0<1 and 999<1000. Values -1 and 1001 refuse at their exact snapshot object/member pointers. The structural expression identity is preserved across bounds. | No feature staging is asserted. |
| RUN011 | FR-180-AC-2, AC-5, FR-111-AC-1, AC-2, AC-4 to AC-8 and FR-113. The refund for the selected payment must match its amount by the inclusive 120 ms deadline. The five vectors cover success, wrong amount, late arrival, an open prefix and a reversed relationship. | A reversed endpoint refuses the second record and leaves the clause pending. The two violations retain their observed counterexamples. |
| RUN012 | FR-180-AC-3, AC-5; the full Pay branching/compensated world has80 states,237 proper edges and1 carried automaton state. The native deadlock proof is exhaustive/certified with a structural Pay certificate identity; its request holds Cell at graph index19. Changing only the receiver key to absent declines `invalid_runtime_input` / `invalid-value`, with unavailable axes and no exploration. Naming the absent receiver is not part of the contract: FR-180-AC-3 and AC-5 and the FR-058 and FR-061 text require only the code and cause, so the expected value carries no receiver name. | Authored native analyze pair; official whole-envelope qualification remains separate. Recovery-false and retry-boundary paths remain the distinct semantic recipe cases. |
| RUN013 | FR-181-AC-21 and the finite simulation contract; the independent four-state 0→1→2→3 oracle has three inc transitions, no choice, no frontier and current effective receiver identities. The zero-step sample refuses at the outer native reader with `invalid-request`, null cause/locus and no items. | The `fsl` CLI writes `receiver.object_type` in the effective-type form (`original` package and node), and refuses the zero-step sample with `invalid-request`, null cause and locus, and no items. |
| RUN014 | FR-190-AC-6 and AC-32's four-increment counterexample, plus AC-9's zero-case refusal, are both published. The positive packet's absent presence-optional `next` field uses the FR-181 record form `null`; its refuted result exits 10 under FR-301-AC-2. | The packet matches the normative record encoding and refuted exit classification. The shared AC26 guard rejects the `model_based_test` selector, so a consumer needs an explicit result mapping. |
| RUN015 | FR-191-AC-6, FR-395; the only counter-step behaviour is 0→1→2→3→0, so universal lockstep equality is proved. HP4 exists-before-forall is the intentionally outside fragment of FR-396-AC-2 and returns `unsupported_projection` / `unsupported-requested-capability`; its generated deadlock item still proves. | This is intentional fragment admission, not a staged feature or a future flip. Finite supplied traces belong to RUN016. |
| RUN016 | FR-191-AC-7 and FR-739. All nine ordered pairs of three finite traces satisfy determinism. A fourth trace repeating identity `a` is refused at `/traces/3/identity` with the caller's file name (FR-520-AC-15 and FR-739-AC-3). | The exhaustive proof is uncertified. Both requests set `require_certified` to `false`. |
| RUN017 | FR-192, FR-824-AC-1, AC-3, AC-6, AC-7; guide fixes Release and its exact missing/wrong-member diagnostic. | Published as a pair, both matching the `fsl` CLI (positive: `safe` refuted, `tested` tested, `timely` blocked, exit 22; refusal: string `seed`, `invalid_runtime_input` / `wrong-value-kind` at `/request/verification_plan/seed`, exit 20). The shared AC26 guard rejects the `verification_plan` selector; it needs its own public result/closure mapping. The FR-753-AC-5 negotiation control is a separate case. |
| RUN018 | FR-193-AC-7, AC-23 and FR-652; the actual linked reference provider's first lower-corner candidate has v=0,a=1 at time0, refuting TooSlow by exact replay. | Authored full native refutation and all-rate-one Timer admission refusal. |
| RUN019 | FR-194-AC-6: candidate7 validated by the independent checker is published as the positive vector (exit 0). FR-823-AC-3: selecting the undeclared synthesis `Nope` is published as the refusal vector (`missing_declaration` / `missing-name` at `/request/synthesis/declaration`, exit 20; the `last_stage` S5 member is FSL's FR-1037-AC-3). | Both vectors match the `fsl` CLI: positive exit 0, refusal exit 20 with `last_stage` S5. Bounded synthesis at S2, objective, plan and exhausted-search cases are separate. |
| RUN020 | FR-182-AC-1 through AC-5 and FR-329-AC-1 through AC-3. The I11 authorize-and-reconcile adapter lives in [filament-integration at 43d75d82](https://github.com/agent-ix/filament-integration/tree/43d75d82/tests). Its five `i11_native` cases, `effect_adapter` manifest rejection tests and `i11_full_value` cover the adapter, including a wrong grant subject, changed amount and dropped pending store. | FSL FR-1061-AC-6 keeps this fixture out of the default corpus. Without a bound, approved isolated caller, qualification exits 2 before producing a verdict or coverage report. |
| RUN021 | FR-650-AC-4. The [NotFour policy](fixtures/inputs/run021.json) yields a certified optimal plan through 1, 2, 3, 6, 7, 8 with an accepted potential certificate (exit 0). The [missing policy](fixtures/inputs/run021-refusal.json) yields `missing_declaration` / `missing-name` at `/request/synthesis/policy/0` (exit 20). | The `runtime/run` pair retains the complete synthesis wrapper around `filament.plan-outcome/v1` and the original refusal envelope. Both requests resolve the captured model at [its listed relative path](fixtures/inputs/plan-counter.semantic-ir.json) with authored identity unchanged. |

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

RUN004's [positive](fixtures/inputs/run-004-positive-stream.json) and
[refusal](fixtures/inputs/run-004-refusal-stream.json) requests omit the batch
`records` member. Each lists its source, request and original JSONL records
as `source`, `input` and `bytes`. The stream operation consumes the records
directly. Its `expected.value` contains exactly `exit_code` and `jsonl`.
Comparison covers every UTF-8 byte, including the LF after each canonical
event and the final summary. Four events precede the positive summary and
two precede the refusal summary.

RUN004's separate [batch packet](fixtures/inputs/run-004-expected.json) uses the
existing native `observation.sample` records. Reaches and Never stay pending
over levels0,1, settle true/false at2, and retain those reports over1,0.
The real negative is a sample stamped2 after complete watermark2: it refuses
before becoming a witness, preserving the pending report and complete
two-position progress ledger. The later timestamp order7,6 under watermark5
is admitted and is not mislabeled as the refusal. The packet derives the
ledger's structural clause binding and content fingerprints from its actual
input and original owners. It preserves the normative finite-summary absence
of `ledger`, whose existing producer/schema reconciliation remains pending.
Native checkpoint byte equality remains a separate typed-session assertion.

RUN006 and RUN007 use the `runtime` / `run` qualification adapters in
`xtask qualify` linked at FSL `564077e8aeb1c63993b2b40624bf539e1ddc6191`.
The producer read a scoped corpus with `--capability V1-RUN-006`,
`--capability V1-RUN-007` and `--limit i2.work_units=100000000`.
Driver `ff51033e` rejects both descriptors at the public `fsl run` boundary.
The adapter reports only mismatches in detail. A separate capture with empty
comparison values exposed each full `actual` for `expected.value`. These
receipts establish the packet outputs only. They confer no qualification
verdict on this corpus.

The [RUN006 inputs](fixtures/inputs/plan-authority/) bind the original model,
monitor, claim and progress request. The model retains its original
`AGPL-3.0-only` license and the [FSL fixture's receiver-frame adaptation](https://github.com/agent-ix/filament-spec-language/blob/564077e8aeb1c63993b2b40624bf539e1ddc6191/fsl-conformance/tests/fixtures/runtime_authority_packet/proposal.md).
The admitted value includes the emitted package bytes, order, checked tick
period, association, progress and read budget. Against the FSL
`runtime_authority_packet/positive-original` fixture, the only difference
was `budget.read_storage_consumed`. The linked producer reported 84,177,406
against the fixture's 84,175,558. This corpus retains the full reported
value. These budget counters are regression checks. Changing only the
claim ordinal from 0 to 1 refuses the claim. A separate empty progress
request fails at request admission before any join charge.

The [RUN007 inputs](fixtures/inputs/closed-population-query/) retain the
original observation bytes. The windows `[0,30)` and `[30,60)` in nanoseconds
count records at 0 and 29, then at 30. The snapshot counts its two declared
members at −100 and 100. Changing only the population selection in the first
query gives `foreign-authority`. The compared value includes the native
query bytes, external identity and all seven usage fields. All three
positive outputs match the independently authored FSL
`runtime_query_packet` observations.
The older [protocol-membership packet](fixtures/inputs/run-007-expected.json)
remains separate. Its analyze requests lack the required execution instance.

RUN011's [RefundDue clause](fixtures/inputs/run-011.native) selects the dense
time owner with `time Workflow::Order dense unit ms;`. At the origin, order
`o1` identifies payment attempt `p1` and refund `r1` through declared
relationships. The clause captures `p1` and its amount of 10. Under
`clock "model-time"`, `eventually[0 ms,120 ms]` includes the deadline.
The refund must be complete, equal the captured amount and compensate that
same payment attempt. Exact observation stamps supply the clock readings.

Driver `db39f7350c18235e1af3e77fb8079d8dd3883cb1` produced the original
captures. The [RUN011 packet](fixtures/inputs/run-011-expected.json)
keeps each exit code alongside the complete batch document. Each vector
compares the ordered events and final summary from `fsl run` (FR-350 and
FSL FR-644).

Repeating the five commands below from `fixtures/inputs/` with cohort E
reproduced every JSON document and exit code exactly. Build `r1392` produced
the `fsl` binary with SHA-256
`b91cffcd39c01a897211c53b024264d9d33b81e502905841aef28774904aa899`.

| Cohort E component | Revision |
| --- | --- |
| Driver | `e863fce536dcca0e8a70d06b07a71db3f486ed0a` |
| Codegen and process runner | `6922de2ac8178b49fc6d1d5872003c1cec4e564f` |
| FSL | `0a7e855b7d339e94c5845d81459372b3c7600022` |
| Contract model and Contract IR | `a6398b2c092fcd9b08204c1e53d25fc201dc4123` |
| Standard and schemas | `6ae176ebd8d8812aa8bc53dde311b9b34210d7d2` |
| Checked and eval | `84326a0eab4f6bf5d961f37e9056f7cf1ee1b232` |

```sh
fsl run run-011-positive-monitor.json --format json
fsl run run-011-wrong-amount-monitor.json --format json
fsl run run-011-late-monitor.json --format json
fsl run run-011-pending-monitor.json --format json
fsl run run-011-refusal-monitor.json --format json
```

Every case starts pending at stamp 0. The records that follow distinguish
the five outcomes.

| Case | Class | Observation and result | Exit |
| --- | --- | --- | --- |
| `positive` | `positive` | A refund of 10 at 120 ms satisfies the clause. After `{"through":"120"}`, the summary records `finish` at step 3 with `settled:false`. | 0 |
| `wrong-amount` | `metamorphic` | Only the refund amount changes to 9. Progress through 120 ms decides a violation at step 3. | 10 |
| `late` | `just-outside` | The positive snapshot arrives at 121 ms. Its stamp decides a violation at step 2, before the progress record. | 10 |
| `pending` | `incomplete` | The origin is the only record. The clause finishes pending at step 1 with no truth value. | 0 |
| `refusal` | `refusal` | Reversing the first `Refund-compensates-PaymentAttempt` instance places `p1` at the source end. S6a refuses record 1 with `invalid_runtime_input` / `wrong-value-kind`. The summary counts one refusal and the clause remains pending at step 1. | 0 |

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

RUN016 uses the public Driver CLI at `06872fbe0734f800dc116fc592672528c5e7be91`
with FSL `3cdcd38167ab7e449686ffa68057616968d740ee` (cohort D).
Run both commands from `fixtures/inputs/`.

```sh
fsl analyze run-016-positive-analyze.json --format json
fsl analyze run-016-refusal-analyze.json --format json
```

Each vector carries its finite trace population as `bytes`. FR-336 reserves
`population` for state snapshots. The [positive outcome](fixtures/inputs/run-016-positive-expected.json)
reports `Det` as `proved` with basis `exhaustive` and certification `uncertified`.
The [refusal](fixtures/inputs/run-016-refusal-expected.json) declines the item
with `invalid_runtime_input` / `invalid-value`. Its single native diagnostic
names `run-016-refusal-population.json` and points to `/traces/3/identity`.
The terminal diagnostic carries that pointer in `detail.path`. The root
diagnostics array stays empty.

The runtime consumer rollup includes RUN006, RUN007, RUN011 and RUN016. The criterion rollups
and prior results are unchanged. This records no new qualification result, generic feature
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
disagreement refusal pins member `witness`; the stop-bound omission refusal
pins member `bound`. A reader could name `basis` for the disagreement, so the
harness projects that refusal onto `witness`.

Residual rows for the recipes' remaining parts:

| Part | Why there is no vector |
| --- | --- |
| V1-EVID-008 temporal family | The written temporal violation record (position 2, element 0, index 1, `counterexample` under `disposition.temporal`) is built by a Rust test constructor; no authored `native-run-result/2` document exists. |
| V1-EVID-007 request-side refusal | Removing `assessed_root.observation` from the request gives `invalid_runtime_input` / `missing-member`; this belongs to the request reader, not the result reader. |

## Decided-contract fixtures

The standard defines the wires of V1-EVID-001 (`evidence-attachment/1`, FR-310-AC-4
to AC-6) and V1-EVID-006 (`counterexample-lineage/1`, FR-312-AC-4 to AC-6).
No compiler verb reads either document: `fsl attach-evidence`
and `fsl lineage` are `unknown verb` (exit 20, no outcome document), `fsl export
--example-evidence` is an export request and `fsl replay` reads
`native-replay/1` only. A vector records what the standard requires only where
the compiler already meets it, so neither row has a vector, primary row or
rollup entry. The input documents in `fixtures/inputs/evid-001-*.json` and
`evid-006-*.json` are the decided-contract fixtures for a consumer of these
wires. Their expected values below are hand-derived from the FR wire text, not from a run; the consumer confirms or corrects them before they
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
`native-replay/1` check and belongs to the replay recipes.

V1-TOOL-005 is a recorded gap: FR-304 defines `view-request/1` over
FR-298's view kinds and forms, but its positive result is bytes rendered from a
real checked package and `fsl render` is `unknown verb`.

## Decided recording-obligation wires

The verdicts of V1-PROT-017, 019, 020, 021 and 022 are serialized by FR-059 "Recording obligation entries on the wire"
(FR-059-AC-8 to AC-14, FR-056-AC-6, FR-057-AC-9, FR-058-AC-11, AC-12). The
entries extend FSL FR-990's `obligations` of a recording-mode
`global-conformance` item of `filament-outcome/1`; no diagnostic code is added.
No qualified vectors for V1-PROT-017 and 022 are published. V1-PROT-019 and V1-PROT-021 have cohort-E qualified source/package pairs: PROT-019 publishes the inclusive-bound and one-over window rows, and PROT-021 publishes the retained retry labels and typed retry-bound refusal. The third-distinct-attempt vector has a contradictory lifecycle binding and retains closure, all known obligations and recording identity under the typed evidence refusal of FR-059-AC-21. FR-059-AC-17 separately specifies `declined`/`incomplete-input` for unknown activation or unavailable fully covered final lifecycle authority. V1-PROT-020 has qualified positive and adverse vectors below.
[Candidate inputs and oracles](drafts/recording/README.md) are kept outside
`complete-v1.json`. The adverse-vector-class column records the generic
protocol corpus rule: `refusal` by default, or the vector class explicitly
decided for a capability. The corpus class and captured CLI outcome category
are separate fields; PROT-019's `just-outside` case, for example, captures a
CLI outcome category of `violation`. These rows take precedence over any
general class assumption.

| Capability | Adverse vector class | Decided wire |
| --- | --- | --- |
| V1-PROT-017 | `refusal` | `channel-premise` entry at the channel's checked identity: `pending` (open), `satisfied` (closed, premise held), or `violated` with `duplicated`, `misordered`, `unexpected`, `missing` or `wrongly-correlated` by FR-059's precedence, witness ordered `[receiving, sending]`. |
| V1-PROT-019 | `just-outside` | The just-outside vector's captured CLI outcome category is `violation`; its `window` entry is inside the inclusive interval `satisfied`, outside `violated` with `unexpected`, witnessing the one observation index. Do not read `pending` (open) or `violated`/`missing` (closed). |
| V1-PROT-020 | `incomplete` | One `compensation` entry per registration key; replay adds no entry; no `created` flag. One definition over `max_compensation_definitions` is `incomplete` with `limit-reached`, naming `conformance.max_compensation_definitions` (FR-059-AC-11). |
| V1-PROT-021 | `refusal` | `violations` `retry-bound-exceeded` with `cause` `unexpected`; the six algebra limits as `limit-reached` over `temporal.limits.max_compensation_*`; the third-distinct-attempt binding refuses with `invalid_runtime_input`/`invalid-value` at `/lifecycle/bindings/7/transition` and retains closure, all known obligations in order and recording identity (FR-059-AC-21). |
| V1-PROT-022 | `refusal` | `violations` `registration-after-commit`, `compensation-before-forward-effect`, `compensation-after-commit` with `cause` `misordered`; an open recording with a missing input is `pending` with `awaiting`, a closed one settles by absence. |
