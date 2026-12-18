# Deterministic execution accounting definition

Definition identity: `filament.value.accounting/v2`. This is the single accounting
schedule. Consumers do not select or infer a policy; the prior accounting
format string is unknown.

## Counters and ownership

The `ScalarLimits` object has exactly eleven required fields, each an unsigned
64-bit integer (`u64`) in the caller API and a canonical unsigned decimal
string on the request wire. In field order:
`integer_bits`, `decimal_digits`, `scale_expansion`, `text_input_bytes`,
`text_scalars`, `normalized_scalars`, `unit_edges`, `value_occurrences`,
`work_units`, `result_units`, `projection_bytes`. There is no field-level
default: the native call boundary resolves an omitted caller limit to
`u64::MAX`; a replay wire object must carry all eleven limits. Zero is a real
bound. One work unit pays one admitted event grant below. W amounts are not
compared or transferred across another accounting format because no other
accounting format is supported.

The first eight size counters are per-account high-water maxima: a grant of
`n` updates the consumed value to `max(previous, n)`. `work_units` is the
cumulative sum of committed W grants. `result_units` and `projection_bytes`
are cumulative retained-resource totals. Every proposed amount and cumulative
addition is checked in `u64` before commit; if the amount or sum exceeds
`u64::MAX`, the grant is denied without wrapping, narrowing, allocation or
semantic work. A simultaneous multi-counter grant checks counters in the
field order above and reports the first unavailable counter. `accounting.<field>`
is the only public setting name for each scalar field.

The charge-record stage label of every `ScalarLimits` charge SHALL be
`value-evaluation`, and its accounting contract SHALL be
`filament.value.accounting/v2`. This payload label is independent of the
diagnostic's observing producer stage. The label of every
`ModelNormalizationLimits` charge SHALL be `model-normalization`; the label
of every `PopulationAdmissionLimits` charge SHALL be `population-admission`.
These labels apply to every counter of the respective limit object, including
`ancestor_steps` and `family_steps`, wherever the charge occurs.

`PopulationAdmissionLimits` has the required `population_members`,
`work_units`, and `ancestor_steps` u64 limits, in that order. Its defaults are
not implicit: the owning request supplies every field; zero admits no positive
charge. `population_members` is a high-water maximum, `work_units` is
cumulative, and `ancestor_steps` bounds followed supertypes edges per walk.
Its stage label is `population-admission`, and settings are
`admission.<field>`.

`ModelNormalizationLimits` has the required `declaration_records`,
`derivation_facts`, `effective_declarations`, `dispatch_candidates`,
`work_units`, `ancestor_steps`, and `family_steps` u64 limits, in that order.
The owning request supplies every field; zero is a real bound. The first four
are high-water maxima, `work_units` is cumulative, and `ancestor_steps` and
`family_steps` are per-operation edge ceilings. Its stage label is
`model-normalization`, and settings are `model.<field>`. Neither stage limit
object is part of `ScalarLimits` or its event snapshot; each has its own
counter vocabulary and stage-owned refusal.

The kernel checks and commits only W, R, P and S. It accepts no caller-
supplied route-counter increments. Route counters, their vocabulary,
aggregation scope, setting and denial records stay with the owning FSL engine.
At a route event the FSL owner checks route gates/local caps at rank 4 without
committing. If admitted, it requests the associated kernel W grant. The FSL
owner commits its route increment only if W grants; a denied W does not
consume the route increment. Route denial is reported by the FSL owner.

## Collection sum schedule

`sum<N>(x in c: e)` visits and evaluates the first summand to seed the running
total without an addition. For each later occurrence, it visits the member,
evaluates the summand, and performs one addition in the family of `N`, in that
order. It then retains the total once. An empty source retains the family zero
only when zero belongs to `N`'s domain; otherwise FR-145's existing empty-sum
undefined result applies. A seed or running total outside `N`'s domain ends the
sum with FR-145's located undefined result at that summand or addition, before
any later visit. These family-specific size checks do not add routine W beyond
the event schedule below:

| Family of `N` | Addition's checked semantic work |
| --- | --- |
| `Integer` or `Int[..]` | Check operand and arithmetic result bit bounds, then result retention. |
| `Rational[..]` | Use exact rational arithmetic, normalization and result-bound checks; rational GCD is preflight-gated by the bounded workspace rule below. |
| `Decimal[..]` | Use decimal addition and rounding checks under the rounding mode pinned by `N`; retain the exact loss record when rounding occurs. |
| `Quantity<u>` | Read both identical-unit operands, add their exact rational magnitudes, check the target domain and retain the result; no conversion or rounding is performed. |
| `Quantity<u, C>` | As for `Quantity<u>`, with `C`'s carrier-bound check and retained representation; the sum lies on `C`'s grid, so no rounding loss is recorded. |
| `Float32` or `Float64` | Use the IEEE addition checks under the rounding mode pinned by `N`. |

The checked package records the pinned mode on the sum application and the
reader rejects disagreement with `N` before evaluation. Seed and per-addition
domain membership decisions add no event or counter amount.

## Closed event kinds and order

The owner emits logical events in canonical reference-cursor order,
independent of completion order, host timing, allocation behavior or physical
polling. This event-kind set is closed; adding any event family requires a successor accounting format.

| Event kind | Boundary / owner |
| --- | --- |
| `evaluation.span` | Before each contiguous span of at most 64 checked expression nodes. Scalar arithmetic, comparison, division, modulus, gcd, rounding and normalization add no routine per-operation W; existing S checks remain. |
| `evaluation.call` | Before binding arguments at each reached checked pure-function call. |
| `dispatch.select` | Once before selecting a checked linked entry, after arguments; selected body's call is a separate event. No per-candidate dispatch debit; candidate-set size retains its S gate. |
| `evaluation.collection-visit` | Before each reached input element consumed by a checked traversal, each consumed composite-constructor input slot, and each nested `ValueType` node before inspection. Constructor-element and visit hooks for the same slot in one traversal charge once. |
| `evaluation.member-test` | Once before testing each collection member. |
| `evaluation.child-pair` | Once per additional reached structural child pair for membership or standalone equality, in reference order. The root pair is covered by the member event or enclosing scalar span; leaf scalar comparisons add no pair event. |
| `reference.lookup` | Before each lookup-key traversal. |
| `reference.deref` | Before each model dereference. |
| `reference.navigate` | Before each model navigation hop. |
| `reference.population-visit` | Before each population member visited. |
| `reference.unit-edge` | Before each unit-path edge. |
| `reference.reaches-node` | Before each newly reached node in `reaches`. |
| `reference.adjacency` | Before each examined graph adjacency. |
| `reference.temporal-visit` | Before each temporal evaluator visit. |
| `reference.frame-write` | Before each ordered frame write. |
| `reference.frame-redefines-link` | Before each followed `redefines` link. |
| `model.candidate` | Before caller-declared candidate argument vector, candidate state or evaluated result pair; local candidate cap and cumulative ledger use their owning route. Plain FR-101 expansion adds no scalar W for this event. |
| `search.state-discover` | On first canonical admission of a distinct state key. |
| `search.edge-commit` | After identity/post-state checks and before edge publication. Equal transition identity plus equal post-state coalesces; a distinct edge to a known target counts. |
| `search.candidate-attempt` | Before candidate evaluation in route order, including rejected candidates where that route defines them. |
| `route.automaton-state` | At each owning route's automaton-state admission. |
| `route.witness-sample` | At each admitted witness-sample position. |
| `route.witness-member` | At each admitted witness-set member. |
| `route.walk-step` | At each admitted witness walk step. |
| `route.relation-tuple` | At each route-defined relation tuple. |
| `route.task-expansion` | At each prescribed task-product expansion. |
| `route.plan-invocation` | At each FR-801 plan invocation. |
| `route.policy-read` | At each FR-801 policy read. |
| `route.frontier-comparison` | At each FR-801 frontier comparison. |
| `route.goal-objective` | At each FR-801 goal/objective evaluation. |
| `route.certificate-check` | At each owning route's certificate edge/check step. |
| `route.monitor-step` | At each owning monitor step. |
| `sampler.trace-step` | At each admitted simulation trace step, including a singleton successor; zero successors add no step. |
| `sampler.draw` | At each eligible non-regenerative draw in canonical test/trace order. |
| `sampler.counted-sample` | At each sample eligible for the estimator or completed positive-weight regenerative cycle. |
| `sampler.regenerative-step` | At each admitted regenerative walk step. |
| `checker.declaration` | At the declaration checker's declared work increment. |
| `checker.certificate` | At each checker-owned certificate work unit. |
| `checker.plan` | At each FR-801 plan-check work unit. |
| `plan.key-storage` | Before canonical plan-key storage growth; charge full requested capacity to R and bounded traversal/encoding/comparison/copying work to the established plan/checker ledger. This is not result retention. |
| `stage.work` | At each stage's declared work increment under its own setting and validation order; stage budgets are not scalar W. |
| `solver.iteration` | Before each canonical solver iteration, charged to its owning route counter. |
| `replay.event` | In selected route's canonical replay order; nested evaluation, trial and checker events retain their own counters. |
| `bulk.capacity-grant` | Select bulk from the start if the whole size-derived reference envelope exceeds 256 primitive updates **or** additional evaluation-owned canonical capacity exceeds 512 bytes. Both thresholds are inclusive for ordinary treatment. Before allocation, charge one W per started 512 bytes of full additional capacity. Composite preparation uses `CompositeCapacity`, including its forced one-block grant when other preparation work selects bulk and the slot buffer is at most 512 bytes. |
| `bulk.compute-grant` | Before a value-dependent kernel or composite preparation, charge one W per started block of 256 reference updates **per phase**. Composite `CompositePrepare` blocks are pregranted in canonical order before comparisons or callbacks. Do not skip or refund unused credits. |
| `result-retention` | Before result retention, gate R after W; adds no W. |
| `projection-retention` | Before projection copy, gate P after R; adds no W. |

Existing scalar size/high-water checks, route counters and storage gates remain
distinct. The event list identifies public descriptor kinds; FSL route
counters and route positions remain owned by FSL. A shim is not an event.
Descriptor bookkeeping and physical cancellation polls have zero logical
cost.

## Span and bulk rules

A scalar span starts at the checked body root or the first checked node after
the preceding charged boundary and contains at most 64 checked expression
nodes. It stops at calls, dispatch, collection visits, reference traversals,
branch/short-circuit decisions and other charged boundaries. After a branch,
start a fresh span only on the selected path. The Location is the span-entry
node (the checked expression/body root), not the first post-order operand.
A bulk operation's enclosing scalar span remains one span: capacity and
per-phase compute grants do not split or restart it. R/P retention gates do
not split a span.

For canonical unsigned 32-bit-digit multiplication with n,m digits, let
A=n+m+1, including the spare result position. The ordinary compute envelope
is A initialization updates + n·m cross-product updates + A finish/normalize
updates. For borrowed inputs, additional canonical capacity is 4A bytes for
the zero-initialized result buffer. Capacity is granted before allocation and
initialization. In bulk, initialization costs ceil(A/256) W, the contiguous
row-major cross-product stream costs ceil(n·m/256) W (blocks may cross row
boundaries), and finish costs ceil(A/256) W. The phases have zero-based block
ordinals. The enclosing span costs one W.

For 13×16, A=30, the envelope is 30+208+30=268 updates and capacity is 120
bytes. Bulk is selected by the update threshold. Its suffix is Span,
Capacity0, Init0, Cross0, Finish0: five W. Four grants deny Finish0 with no
value; five admit exact completion. For 1,000×1,000, A=2,001, the envelope is
1,004,002 updates and capacity is 8,004 bytes: 1 span + 16 capacity + 8 init
+ 3,907 cross + 8 finish = 3,940 W. At W=3,939, Finish7 is denied at the
multiply Location with consumed 3,939, next charge 1 and no value. For
12×16, the envelope is 250 updates and 116 bytes, so it is ordinary and costs
only its enclosing span (one W). For 20×20 the total is six W: Span,
Capacity0, Init0, Cross0 (256), Cross1 (144), Finish0.

### Integer power

This is the normative integer-power schedule, ratified in STD-794 (FSpec PR
#1126).
It uses only the existing `evaluation.span`,
`bulk.capacity-grant`, `bulk.compute-grant` and `result-retention` event kinds.
The span grant covers routine and non-bulk kernel work; those paths add no
separate W debit.

For integer base `base` and exponent `exponent`, let `x = |base|` and
`e = |exponent|`. `power_product_bits(x, e)` is the exact bit length of `x^e`,
computed without constructing that power. It returns 1 for `e=0`; for `e>0`,
it returns one bit for `x=0` and `x=1`, matching the canonical integer bit
length of zero. For `x=2^q`, it returns checked `q*e+1`.
Otherwise set `q=floor(log2(x))` and normalize `m=x/2^q` into `[1,2)`. At
precision `P=64`, initialize `L=floor(m*2^P)` and `U=ceil(m*2^P)`, then
maintain outward-rounded integer bounds `L <= m^e*2^P <= U` by exponentiation
by squaring; every fixed-point multiplication rounds the lower product down
and the upper product up. If `L` and `U` have the same bit length `h`, return
checked `q*e+h-P`; otherwise double P and refine the bounds. Because
non-power-of-two `x` cannot yield a power-of-two `x^e`, this refinement
resolves to one bit length. Precision or arithmetic overflow, or
an exponent whose magnitude is wider than u64, returns `SizeOverflow` before
work or allocation.

The initial S grant is the existing `evaluation.span` at the integer-power
body root. It sets `integer_bits` to `power_product_bits(x,e)` and
`value_occurrences` to 2, with W=0. This grant precedes any work grant or
allocation, so an oversized result is denied before either. A result-domain
membership check applies only when the caller supplies a bounded integer
domain and the computed value must be checked against it. That optional check
runs after the value exists and before retention; it raises S to three value
occurrences. With no bounded result domain, this third occurrence grant is
omitted.

For a nontrivial exponent, compute `limbs(k) = max(1, ceil(k*b/32))`. Start
with `k=1`; visit the exponent bits below its top bit from high to low. For
each bit, first square using operands of `limbs(k) × limbs(k)` and set `k=2k`;
if that bit is set, multiply by the base using the current `limbs(k) ×
limbs(1)` and set `k=k+1`. For a multiplication with n and m limbs, `A=n+m+1`, `X=n*m`, and
additional capacity `C=4A+T` bytes, where `T=0` when `min(n,m)<64`, otherwise
`T=4*(8*max(n,m)+512)` bytes of Karatsuba scratch.

The total reference updates are the sum of `2A+X` across steps; total
additional capacity is the sum of C. The operation is ordinary only when
updates are at most 256 and capacity is at most 512 bytes. Otherwise select
bulk from the start. Before allocation or kernel execution, grant the full W
schedule in square-and-multiply step order. For each multiplication step, its
`MultiplyCapacity` phase is exactly one `bulk.capacity-grant`, costing
`ceil(C/512)` W; count this capacity grant once. Then `bulk.compute-grant`s pay
`MultiplyInitialization` `ceil(A/256)` W, `MultiplyCrossProduct`
`ceil(X/256)` W, and `MultiplyFinish` `ceil(A/256)` W, in that order. Each
phase has zero-based block ordinals; blocks do not refund unused credits. The
operation's total W is the sum of these per-step capacity and compute phases;
do not separately charge `ceil(sum(C)/512)`. The kernel then runs
left-to-right square-and-multiply, with cancellation polls at entry and
between at most 256 bounded primitives. A cancellation keeps all grants
already paid and adds no synthetic debit.
After a value exists, an optional bound check raises `value_occurrences` to 3.
Final result retention requests R=1 and W=0.

`value-accounting-stop-vectors.json` includes normative worked cases for
ordinary/bulk boundaries, result-size denial before work/allocation, large
power totals, size overflow and cancellation ordering. They are ratified with
this schedule in STD-794.

### Composite preparation (provisional)

This schedule records the composite construction and comparison envelope in
IR-1719 FND-024, based on filament-exact PR #243. It is explicitly provisional
pending STD-794 review in this FSpec PR. It remains under the sole
`filament.value.accounting/v2` identity and uses only the existing
`evaluation.collection-visit`, `bulk.capacity-grant` and
`bulk.compute-grant` event kinds; the phase names below do not add event kinds,
selectors, or a successor format.

| Item | Provisional rule |
| --- | --- |
| Constructor slot capacity | For record shape with `n` fields and input with `m` fields, canonical slot-buffer bytes are `B=32*n+64` (two 16-byte-per-field arrays plus a 64-byte header). If `B>512`, pregrant `ceil(B/512)` `CompositeCapacity` W blocks before allocation. If constructor census or comparison work selects bulk while `B<=512`, force exactly one `CompositeCapacity` block before the corresponding preparation grants. |
| Constructor census | Let `C=n+m`. Apply the `value_occurrences` size gate for the combined census before inspection. If `C>256`, pregrant `ceil(C/256)` ordered `CompositePrepare` W blocks in constructor input order. Charge one `evaluation.collection-visit` before consuming each constructor input slot. |
| Identity comparisons | Let `S` be the sum of `comparison_work_bound` over shape-member identities and `T` the sum over input-member identities. The checked comparison envelope is `U=3*m*S + (3*n + max(m-1,0))*T`. If `U>256`, pregrant `ceil(U/256)` ordered `CompositePrepare` W blocks before identity/text-byte comparisons or callbacks. `CompositeCapacity` precedes these preparation grants. |
| Nested `ValueType` comparisons | First size-gate the combined `value_occurrences` and `unit_edges` census; if its size-derived count exceeds 256, pregrant its ordered `ceil(census/256)` `CompositePrepare` blocks. Then size-gate scalar bit bounds, charge one `evaluation.collection-visit` per nested `ValueType` node before inspecting it, and pregrant the identity-comparison `U` blocks before identity/text-byte comparisons. |
| Map task stack | The task workspace is 32 bytes per task; `task_count=2*stored_occurrences` for maps and 1 otherwise. Apply the same 512-canonical-byte `CompositeCapacity` blocks before allocating the task stack. |

When both constructor census and identity comparison envelopes exceed 256,
pregrant `CompositeCapacity` first, then
`indicator(C>256)*ceil(C/256)` `CompositePrepare` blocks, then
`indicator(U>256)*ceil(U/256)` `CompositePrepare` blocks, before the work each
envelope covers. Composite and nested collection visits remain ordered before
inspection; their existing event kind is not replaced by a bulk phase.

## Value-dependent envelopes and bounded polling

Charge the complete size-derived reference envelope before entering a
value-dependent loop. Rational GCD uses bounded unsigned binary long division
in the reference Euclidean algorithm. For maximum canonical operand bit
length b (minimum 1), the conservative envelope is 64·(b+1)^3 bit-update
slots including normalization; bulk W is ceil(envelope/256), independent of
quotient values or actual iteration count. The canonical workspace recipe
must be published and proved by Exact. Until that workspace bound and a
bounded realization are published, the rational-GCD capability refuses at
preflight.

Text normalization uses 32·(B+M+1)^2 reference slots, where B is the UTF-8
input-byte bound, D is the selected Unicode table version's maximum full
recursive decomposition output and decomposition-node visits per scalar
(including algorithmic Hangul), and M=B·D. The envelope covers decode,
decomposition, stable canonical-order insertion and composition, with bounded
table lookups and reference buffers for at most M scalars plus encoded output.
The Text owner publishes the semantic Unicode version, tables and D. Until
those and a bounded realization/capacity proof are published, this Text
normalization capability refuses at preflight. Physical polling occurs at
entry and between at most 256 bounded physical primitives; physical poll size
never changes logical block boundaries.

## Atomic grant, stop record and cancellation

At each kernel event, Exact checks the complete S/W/R/P delta using
non-wrapping arithmetic against the paid snapshot, then atomically commits all
increments and advances the paid event prefix, or commits none. A denial
leaves prior spend intact and publishes no partial value. Simultaneous Exact
size checks use `ScalarLimits` field order, choosing the lowest failing index before
updating any counter. Capacity/count overflow in checked size construction is
a typed rank-3 size denial, not physical allocation failure.

Pending-continuation memory is separately bounded by NFR-130: 32 bytes per
admitted live occurrence plus 256 bytes per live frame, with 128 frame bytes
reserved for fixed-size continuation metadata and handles. Each interpreted
task and registered host body proves its worst-case saved footprint,
including out-of-line backing, before plan selection or body-factory
invocation. Variable payloads use their existing occurrence, paid-span or
bulk-capacity grant. This bound adds no debit or public byte-limit stop.

V2 W is a cumulative count of committed v2 W grants in the shared account
session. Its global ordinal counts committed grants across meters/scopes
sharing W from zero and never resets at nested meter or route boundaries. A
descriptor also carries a zero-based per-kind ordinal. Bulk descriptors carry
their phase and zero-based phase ordinal; each bulk grant is one event, not a
combined multi-phase record.

The public v2 stop record has a closed JSON shape:

| Field | Encoding |
| --- | --- |
| `accounting_identity` | Exactly `filament.value.accounting/v2`. |
| `cause` | One of `limit-denied`, `cancelled`, `injected-denial`, or `live-occurrence-limit`; it selects the arm below. |
| `event` | Closed descriptor object with exactly `kind`, `ordinal`, `kind_ordinal`, optional bulk `phase` and `phase_ordinal`, and exactly one of `location` or `route_position`. |
| `counter` | Counter kind for a budget/live-occurrence denial; absent for cancellation/injected denial. |
| `configured_bound` | Canonical unsigned 64-bit decimal string for budget/live-occurrence denial; absent for cancellation/injected denial. |
| `setting` | Dotted setting name for budget/live-occurrence denial; absent for cancellation/injected denial. |
| `consumed` | Canonical unsigned 64-bit decimal string in the denied counter's account. |
| `next_charge` | Canonical unsigned 64-bit decimal string for an actual budget/live-occurrence denial; absent for cancellation/injected denial. |
| `attempted` | Canonical unsigned 64-bit decimal string for the post-denial count when defined; absent for cancellation/injected denial. |
| `limit` | On cancellation only, canonical unsigned 64-bit decimal string equal to `consumed`; absent from every other arm. |
| `paid_snapshot` | Complete consumed v2 account vector with the eleven `ScalarLimits` counter keys, each a canonical unsigned 64-bit decimal string; these are consumed values, not configured caps. It excludes FSL route-owned counter ledgers. Absent on physical allocation/backend error; the account remains readable. |

The descriptor object's `kind` is from the closed table above (or
`live-occurrence`); `ordinal` is the next/denied global W grant, `kind_ordinal`
is the per-kind ordinal. Bulk `phase` is one of `capacity`, `init`, `cross`,
`finish`, `gcd`, `text`, `CompositeCapacity` or `CompositePrepare`, and
`phase_ordinal` is zero-based in that phase.
Location's internal encoding and route-position vocabulary/encoding remain
with FSL. JSON decimal fields are canonical unsigned 64-bit decimal strings;
omitted optional fields are absent, not null.

For caller cancellation after grant k, publish cause `cancelled`, the fixed
descriptor for pending event k+1 and paid snapshot through k, never event k.
Set `limit` to `consumed`; omit `counter`, `configured_bound`, `setting`,
`next_charge` and `attempted`. Fix the
descriptor at grant k, including a statically known continuation when the
next action depends on k. After the final grant use the return/settlement
boundary. Cancellation has no next charge and is not a synthetic debit.

Qualification-only injected denial targets `kind`, global `ordinal`,
optional `phase`/`phase_ordinal`, and checked Location or route position. It
occurs at rank 2, emits the targeted v2 event descriptor and paid snapshot,
with cause `injected-denial` and no `counter`, `configured_bound`, `limit`,
`setting`, `next_charge` or `attempted`; it commits no grant. The seam cannot
target backend instructions, allocation addresses or completion order.

The v2 live-occurrence stop uses cause `live-occurrence-limit` after the call
W grant and before frame push. For E2, cap 2 reports
`counter=live_occurrences`, configured bound 2, consumed 2, next charge 2,
attempted 4 and the checked call Location, while preserving the paid call W.
This binding cap is not an added kernel counter.

## Stop precedence, latch and physical failure

First locate the earliest canonical checkpoint that can settle the route; a
later gate cannot overtake an earlier event. At one checkpoint apply these
ranks in order:

1. Observed caller cancellation (Requested or Deadline), fixed pending slot
   and paid snapshot.
2. Qualification-injected denial at its target; never a production event.
3. Request, input, semantic and size admission at each owning gate, in that
   stage's validation order. Simultaneous Exact size checks use `ScalarLimits`
   field order. A declared storage budget ranks later than individual
   size checks. Capacity/count arithmetic overflow is a typed size denial.
4. Named FSL route gates/local caps in published route order: candidate
   before cumulative W; unique transition before novel state; samples before
   draws; regenerative draws before cycle steps; FR-801 invocation, policy,
   comparison, admission, goal, objective. At otherwise unordered same-rank
   gates use ascending UTF-8 setting name. A stage gate cannot overtake a
   distinct earlier event. Route-counter overflow is this rank's denial.
5. Logical W grant denial. At a single multi-counter trial, do not pay a
   local trial if cumulative W denies; earlier separate grants stay paid.
   Same-checkpoint sizing precedes W. W overflow denies without wrap.
6. Logical R then P retention denial in W→R→P order; no partial multi-counter
   commit.
7. Canonical retained-byte/named storage denial before publication, including
   `analysis.retained_bytes`, zone bytes and checker working/storage bytes;
   then scoped spill resident ceiling after its specified spill attempt. Use
   ascending UTF-8 setting name for otherwise unordered storage ties. A prior
   count stays paid, but a count/reservation alone does not publish a record.
8. Post-grant live-frame occurrence cap before pushing a frame; call W stays
   paid. E2 cap 2 has consumed 2, next 2, attempted 4.
9. CallFailure reported by the evaluated event, with its owning typed mapping.
   In search FR-120 maps a CallFailure at expansion to
   `runtime_invariant/established-invariant-broken`; FR-101 publishes Stopped
   with prior counts/frontier. This includes allocator failure returned as
   CallFailure.
10. Physical failure outside the call return path at the required position,
    including device/process loss (EB-4 Fault) or typed spill I/O refusal. If
    both a complete authenticated CallFailure and independent external failure
    exist at the same unresolved position, use CallFailure; if loss prevents
    authentication, only outside-call failure is eligible. Timing, poll gap,
    allocation and queue pressure are not logical debits.

At unresolved same-rank ties use the earlier owning check in the checked
event recipe, then stable setting/cause identifier in ascending UTF-8 order.
A fully latched terminal failure or already authenticated publication
precedes later observation. Private slot failure waits for its cursor slot.
Cancellation wins over unresolved same-checkpoint failure; a failure latched
first remains latched. Existing route settlement, such as an already-held
FR-126 safety refutation, applies after identifying the stop.

Allocation/backend failure is physical and outside logical identity. Return
today's typed failure unchanged, with no snapshot added to the error and no
partial value. The paid snapshot remains readable from the account/session.
Do not invent a stop record or roll back earlier grants. Location encoding,
route vocabulary/position encoding and bounded physical-allocation error
representation remain with their owning boundaries. This is the sole live
accounting schedule; the former per-operation charge schedule has no reader or
fallback.

## Remaining owning-boundary open points

These details remain owned by their named boundaries and are not inferred by
this definition:

| Owner | Open point |
| --- | --- |
| FSL route owner | Route-counter vocabulary, caps, aggregation/lifetime, route-position vocabulary and each route's exact event placement/order. FSL commits its route increment only after the associated W grant. |
| Exact | A proved canonical rational-GCD workspace recipe and bounded implementation for the published `64·(b+1)^3` reference envelope. The GCD capability refuses preflight until this is published. |
| Text owner | The semantic Unicode version/tables, full recursive-decomposition maximum `D`, and bounded normalization workspace/capacity proof. Text normalization refuses preflight until these are published. |
| FR-140 through FR-144 capability qualification | Exact decimal/rational, text, quantity/unit, recursive-value and collection capabilities inherit the Exact or Text preflight gate whenever their selected operation reaches rational GCD or text normalization. A qualified neighboring operation does not qualify the blocked helper; until the owning bound and bounded realization above exist, the affected capability refuses at preflight, before plan selection or execution. |
| Runtime/storage owners | Named storage scopes, reservation/spill rules and their exact check sites, plus the existing typed bounded physical-allocation/backend failure representation. Physical failures keep their current type and carry no added snapshot. |
| Location and provider owners | Internal `Location` encoding and FSL route-position encoding. The public stop descriptor field names and arm membership are fixed above; these owning boundaries supply their locus values. |

## Acceptance vectors

`value-accounting-stop-vectors.json` is the independent, hand-derived
oracle. It specifies event order, full expected paid prefix, denial or
cancellation descriptor, effective limits and snapshot; expected results are
not generated from an implementation.
