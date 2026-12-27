---
type: reference
---
# Protocol residual candidates

Protocol residual candidates are static inputs and semantic expectations for
linked protocol roles, contextual composition and protocol refinement. They
extend the existing corpus subjects without supplying replacement package,
invocation or replay authority.

Unless a section below names a promotion, these files are draft material, absent from `fixtures/complete-v1.json`,
its primary coverage and its results. Authored bytes and schema checks do not
establish execution or qualification. Promotion requires the matching producer's
native source and admitted-package checks, the expected-value mutations below,
and independent review.

The CAS and lost-update source requests are now promoted as the complete
public `fsl analyze` pair for V1-PROT-030, with materialized files under
`fixtures/inputs/`. Their independent semantic expectations below remain the
source record; the admitted-package checks remain separate.

## Linked role ownership

The `linked-compile.json` request lists source units `a` and `b`, preserving
source authority `test`, their separate source identities, document labels and
revision 1. Both units spell `N`, `Sys` and `PumpOut`; their model selections are
`test/plant-a` and `test/plant-b`. The complete model documents preserve each
Port's original package and declaration identity.

The proposed `tool/linked-protocol` subject compiles that actual native request,
then admits the resulting package with evidence built from the listed models.
It reads the package's protocol role occurrences and projects
`{status, roles:[{protocol,role,model_member:{package,node}}]}`. Rows are ordered
by protocol then role. The package and node strings are the public Port member's
original values; there is no additional kind tag or identity codec.

| Input | Expected candidate | Meaning |
| --- | --- | --- |
| [linked-compile.json](inputs/linked-compile.json) | [linked-positive.json](expected/linked-positive.json) | Each role retains its own Port. |
| [linked-missing-compile.json](inputs/linked-missing-compile.json) | [linked-missing.json](expected/linked-missing.json) | Only unit `a` selects `N::MissingPort`. |

The adverse expectation projects the actual typed missing-role-type refusal,
role `r`, context `N::MissingPort`, original source owner and byte span. The
14-byte token occupies `[217,231)` in the authored adverse source. No serialized
universal diagnostic code is invented. An aggregate refusal supplies no partial
package result.

Required execution checks also reverse source/model listing order, substitute
a foreign Port package or node in the expected value, and change the offered
source owner. Equal local names never permit another unit's model selection.

## Contextual composition

The composition context and cycle requests, their sources, model and snapshot
are promoted: `V1-EXPR-029` and `V1-PROT-029` in `fixtures/complete-v1.json`
read them from `fixtures/inputs/` and compare complete `fsl analyze` outcomes.
The expectations below remain their independent source record. The three
planner-settlement inputs stay draft material; no public `fsl` verb reads a
`filament.planner-settlement/v1` request.

The complete [composition context](../../fixtures/inputs/composition-context-analyze.json)
selects `SysAGRely`, its two source libraries, the Counter model, initial
snapshot and complete universe. The declaration derives, in order:

1. `PA::Bounded` from `test/part-a`, with no peer assumptions.
2. `PB::Capped` from `test/part-b`, assuming component slot 0.
3. The rely `PB::Capped on PA::Bounded`.

Both clauses state `always holds(c.value <= 3)` over the finite domain `0..=3`.
Initial zero and every admitted increment preserve that bound. Independently
supplied complete premise results can therefore be `proved`, `uncertified`.
Guarantee pool 0 is the slot-0 pair and discharges rely slot 2. The settlement
request sets `limits.max_steps` to `100000`. The context explicitly permits
uncertified proof.

[The positive expectation](expected/composition-positive.json) retains the
planner label, basis, certification, every slot outcome and every identity
discharge. Component slots use their own results; rely slot 2 uses pool 0.
The `source` objects `{type:"own-result"}` and `{type:"pool",index:0}` are
harness projections of the existing discharge-source variants.

The proposed `tool/planner-settlement` subject retains the admitted analyze
operation and selects its effective composition request before reading FR-492
input. Full subjects and settings come from that original invocation. Dedicated
slot metadata `component_package` and `assumptions` remains outside the closed
FR-331 temporal subject. Admission and discharge retain the same bound declaration,
effective certification policy and original spent native accounting owner.

The [static settlement request](inputs/composition-settlement.json) carries
the complete original effective component request echoes, slot keys and claim
occurrences. Its `documents` member lists the one document both component subjects
name, `test`/`start` (the initial-state snapshot and the universe), with the
content digest of the exact bytes of `composition-start.json`; the two
mutation inputs carry the same member. Its input identities come from structural encoding of this exact
context's native admission, with the original declaration and accounting owner;
that authoring path calls neither settlement nor a result producer. Source,
model and snapshot bytes are unchanged. The two premise entries are independently
authored `proved` with basis `exhaustive` and certification `uncertified`: the
complete domain is `0..=3`, the initial value is zero, and every admitted increment
preserves the bound. Backend `en-1` is the original effective request's candidate,
not evidence that a backend produced either supplied entry. Pool entry 0 repeats
the complete slot-0 pair, and the explicit discharge names rely slot 2 and pool 0.

The original request echoes retain all six effective temporal limits and their
original request indices 1 and 2. Dedicated component package and assumption
metadata occurs only on the slot identities. A source-derived key with empty
initial-state/universe arrays is not a substitute.

The refreshed original component echoes retain both actual unbounded domains:
the clause's `infinite-trace` domain and the original Counter `population`
domain, with `finite_bound_available: false`. The root retains its separately
specified empty-domain composition-rule extent. Genuine source admission and
native compilation with a package handoff produced identical structural keys
and effective requests; neither authoring path called settlement or produced
the supplied result entries. Slot keys are unchanged by this metadata refresh.

The embedded full requests now use the public projection retained by the same
original operation. Its original component WireGraphs encode the claim and
domain NodeIds under the same accounting owner; structural slot keys remain
private identity data and are unchanged. The source and genuinely compiled
handoff routes produce identical public requests, round-tripped to the original
typed records. No node path is translated by fixture authoring, and no root or
package-label fallback supplies a component graph. Both original document
reference labels and all full request settings remain present.

The original root and both public component requests pass the closed FR-331
`RequestItem` schema. Every embedded slot/pool request and every supplied result
in all three static inputs passes its `RequestItem` or `Result` schema, including
the schema-valid subject mutation that semantic admission must reject. These
checks establish shape only. Actual contextual read/settle checks, package
execution, independent review and runtime qualification remain pending;
structural handoff parity supplies no settlement result.

| Input mutation | Expected candidate | Boundary |
| --- | --- | --- |
| [Slot 1 assumptions `[0]` to `[]`](inputs/composition-wrong-assumptions.json) | [wrong-assumptions](expected/composition-wrong-assumptions.json) | `/slots/1` |
| [Embedded slot-1 pair names initial state `test/other`](inputs/composition-wrong-subject.json) | [wrong-subject](expected/composition-wrong-subject.json) | `/slots/1/result` |

The [cycle request](../../fixtures/inputs/composition-cycle-analyze.json) selects `SysCycleAG`
and independent `Local`. Its [expected result](expected/composition-cycle.json)
retains exactly two items. The composition is unsupported by disposition,
without a backend or native terminal proof basis, and names both guarantees in
the fixed-point diagnostic. `Local` remains proved. No derived premise may
justify the cycle. The proposed `tool/composition-analysis` projection retains
the composition's claim name, label, settlement owner, backend, basis and typed
diagnostic; the independent control retains only its claim name and label.

Original document bytes remain bound to native persisted results. Changing a
snapshot's bytes under the same label must make the native reader refuse the
old result at `/meaning`. Independently authored uncertified premise pairs do
not carry historical snapshot bytes or a retained-operation receipt; they
establish exact current references and settings, not historical byte provenance.

## Protocol refinement

The [CAS request](inputs/refinement-cas-analyze.json) and
[lost-update request](inputs/refinement-lost-analyze.json) list complete native
sources, semantic models and snapshots. Their checked correspondence is in the
`CasTwice` source declaration and the existing `refinement_internals` selection.
The abstract subject selects the declared `example/counter-spec` owner,
protocol `Twice`, instance `c`, role `w` and empty capacities. The concrete
subject uses its own original CAS snapshot and complete population.

The proposed `tool/protocol-refinement` subject uses actual native admission,
protocol binding, checking and replay. The admitted-package route must retain
protocol step/internal classes and authenticate the declaration's abstract
owner through its dependency input. A missing external owner is a refusal,
never permission to substitute the concrete/root input or recompile a facsimile.

The [CAS expectation](expected/refinement-cas.json) is `proved`, proof basis
`exhaustive`, certification `uncertified`, settlement basis `closed-scope`.
The compare-and-set guard admits exactly two successful commits matching two
abstract increments; intended concrete terminal value 2 matches the protocol.
No replay is expected for this holding result.

The [lost-update expectation](expected/refinement-lost.json) follows this
four-action prefix, whose initial position is zero:

| Position | Concrete action | Concrete / required abstract value |
| --- | --- | --- |
| 0 | Initial state | 0 / 0 |
| 1 | `beginA` reads 0 | 0 / 0 |
| 2 | `beginB` reads 0 | 0 / 0 |
| 3 | `commitA` writes 1 | 1 / 1 |
| 4 | `commitB` writes 1 | 1 / 2 |

`beginA` and `beginB` map to stutter. Both commits map to the abstract increment.
At position `"4"` no abstract successor matches concrete value 1, so the failure
is `no-abstract-match`. The item is refuted with decisive-counterexample
settlement basis, and its actual replay must reproduce the evaluated witness.
Proof basis and certification absent on a refutation are projected as null.
No state-key bytes, exploration count or result-writer output supplies this oracle.

The compared value is
`{label,proof_basis,certification,settlement_basis,failure,replay}`. The failure
projection uses the actual typed failure kind and decimal-string position.
Replay is null when absent. A present replay retains its actual status:
`reproduced-with-evaluated-witness`, `inconclusive` with its typed cause, or
`stopped` with its reached limit. A Boolean success flag supplies no replay
settlement. Exact cause/limit projection members and package-backed request
artifacts remain pending matching producer/reader implementation; the authored
positive and refutation expectations do not invent those missing records.

Required runtime evidence includes both source and admitted-package results,
abstract owner/role/instance/capacity substitutions, a wrong expected failure
position, actual replay-parity disagreement, replay budget stops and strict
public result read-back. Static source arithmetic alone proves none of these
producer paths.

## Activation authority remains separate

PROT-018 has no candidate vector or primary promotion here. The missing path is
producer-owned admission of the activation relation and trigger, plus a genuine
immutable captured result, into the selected/offered assessment inputs. A JSON
copy of a legacy Binding, capture identifier or Boolean activation supplies no
such authority. Existing ownership remains QSL-4273, STD-785 and QSL-4281/4282.
