# Complete-V1 conformance corpus v1

This proposal defines the wire shape owned by QSpec FR-336. `schema.json` is
the closed Draft 2020-12 structural schema identified by
`filament.conformance-corpus/v1`.
`fixtures/complete-v1.json` contains the formatter example and positive and
refusal source vectors for the 13 section-1 V1-SRC capabilities and the 34
section-2 V1-TYPE capabilities. Section 3 has pairs for 27 grounded V1-EXPR
capabilities and records two missing public routes below.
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

The type vectors use independently authored typed results and refusals.
Cases select `runtime` / `run` or `language` / `compile` for their public
operation. The source programs, model units, snapshots and calls
are listed in each vector's inputs. The sibling `type-*-request.json` files
also provide public CLI requests for checking the same source cases. Clause
cases compare the complete public outcome envelope, including its item axes.
Legacy function-run file loci use the listed source path. Public CLI requests
resolve source paths relative to their request file.
Corpus model files use the anonymous model-unit source label: authority
`filament`, with identity equal to the authored `domain`. The public CLI
requests retain their explicitly supplied model-source labels. Declaration
keys remain selected by domain identity and declaration identity.

The multiplicity case admits two objects: one omits an optional field whose
lower multiplicity is one, and the other supplies one member. Population
counting requires both objects to survive admission. The reference case uses
two objects with equal `amount` fields and distinct identities. Lookup
uses the supplied closed population, and reachability uses an explicit
two-object cycle.

The inheritance case reads an original owner's field through a supertype
reference while the object stores its differently named redefining field.
This observes the original-to-effective correspondence; it does not compare
the complete retained derivation. The systems case admits Interface, Part,
Port, Connection and Allocation declarations, binds protocol roles to Ports,
and consumes a model object's field through a closed population. Its negative
substitutes an Object for a Port's required Interface. These pairs do not
observe Connection-condition admission or explicit Allocation-binder checks.

The frozen QSL-2855 candidate differs from two normative refusal oracles:
`V1-TYPE-029-refusal` accepts an ordinary Object where a Port requires an
Interface; `V1-TYPE-027-refusal` returns `ill_typed` / `subsetting-type` but
omits the imported field's retained source location. STD-701 tracks these
differences. Expected outcomes retain the standard's requirements.
The latter refusal occurs during S3 model conformance after structural
assembly, rather than I1 model-unit compilation. Its location identifies the
imported field origin, without substituting the selecting program's region.

Language compilation refuses through its `native-run-result/2` command-error
contract: native source locations use flat `details.path`, `details.source`
and `details.span`; imported locations use flat `details.path`,
`details.sourceIdentity` and a line/column-only `details.span` (FR-267).
The sibling CLI requests render the same semantic locations in outcome
diagnostic `locus` objects. Both representations retain their authored identity.
Refusal expectations select named members of the typed subject result, so
`expected.details.details` selects the command-error envelope's `details`
member; `expected.details.locus` selects a result with a top-level locus.

The Section 7 inventory currently has 25 V1-BACK rows; only V1-BACK-005 and
V1-BACK-025 have primary rows and vectors here. BACK-005 records the current
named `prove` refusal before source reading; BACK-025 records the TLA+ export
pair. The other 23 Section 7 capabilities are not claimed as covered.

## Expressions, queries and contracts

The EXPR cases exercise lexical bindings, checked predicate/function calls,
termination measures, exact arithmetic, IEEE relations and collection queries.
Model-backed cases distinguish reference identity from equal field values,
navigate an explicitly listed relationship extent, and bind state clauses to
their selected observations. Pre and post values differ: the pre value is one,
the post value three, and the immutable operation argument two. The capture
case must retain its pre object while reading the post receiver separately.
Frame inputs record actual writes and exact creation/deletion inventories.
The frame refusal supplies one valid field under conflicting every-object and
receiver scopes. Its semantic-IR input is an independently authored variant of
the standard's counter fixture; both references resolve before the conflicting
grant is refused (FR-013). It does not claim native-model missing-field
diagnostic coverage.

State comparisons are authored as pure predicate calls over the selected
values. FSL FR-265 ends its witness walk at that call, so FR-266 assigns the
result `closed-scope` without a separating record. The predicates still read
the selected amount and arguments: changing the current amount or the
invocation result produces a false boundary. No witness is discarded and no
producer-assigned expression identity is copied into an expected result.

Clause cases select the existing public `native-run/1` operation and compare
the complete outcome envelope. Source refusals use a typed runtime or compile
result with its operation-defined location. The stage cases assert the
native compile result's `source` or `check` stage and the execute envelope's
`S6a`; those cases do not establish every admission, lowering or observation
phase in the inventory's wider stage contract.

The state refusals check forbidden historical reads during compilation.
They do not claim runtime wrong-anchor rejection. That negative remains a
consumer gap: native-run mode returns a full outcome whose refusal is inside
`diagnostics`, while `RefusalDisposition` matches top-level `code` and `cause`.
Freezing unconstrained diagnostic messages or hints in a complete value oracle
would not supply a standard-owned refusal projection.

`V1-EXPR-027` covers concrete unbounded-collection value evaluation under
FR-346-AC-7. A finite supplied value is tested by visiting its occurrences;
that result is never presented as proof over the declared unbounded domain.

Two pairs remain explicit STD-702 gaps and have no primary coverage claim:

- `V1-EXPR-028`: the general authored induction base/step/order input and its
  native carrier are ungrounded. Temporal k-induction and a terminating
  recursive function do not substitute for FR-347's obligation.
- `V1-EXPR-029`: the public analyze route negotiates composition, but the
  frozen production registry has no composition backend for the required
  success and interface-mismatch pair. The runtime corpus adapter does not
  admit analysis negotiation. FR-1044's provider test fixture is not a
  production provider and is not copied into this corpus.

## Section-8 evidence-backed vectors

The current fixture has runnable CLI pairs for V1-TOOL-002 (the analyzer's
successful result and the named `prove` unsupported result), V1-TOOL-004
(format success and its syntax refusal), and V1-TOOL-010 (analysis success and
the named `generate` unsupported result). The refusal for `prove` or `generate`
happens before a source is read, so its `details.locus` records the CLI
invocation as vector metadata; it is not presented as an output source locus.
The expected code and cause remain the CLI's emitted values. A CLI `--example`
request is only scaffolding and is not recorded as an execution result.

Remaining pairs await the source-backed inputs and outcomes tracked by
STD-758: V1-EVID-001/003/004/006/007/008/009 and V1-TOOL-001/003/005/006/007/
008/011/012. The known flip references are VER-4 and OBS-6 for V1-EVID-001,
and IR-92 and VER-4 for V1-EVID-006. No flip key is recorded here for
V1-EVID-003/004/007/008/009 because the cited `_fsl-audit/09-gap-register.md`
is unavailable. Those rows are not represented by guessed vectors.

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
type sections, plus the listed backend, tool and protocol pairs. Other rows
remain outside primary coverage until grounded vectors are added.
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
