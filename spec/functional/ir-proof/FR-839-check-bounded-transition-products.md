---
id: FR-839
title: "Check every bounded multi-step rule through one transition product"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-838
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-196
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-350
    type: references
  - target: ix://agent-ix/filament-specification/FR-197
    type: references
  - target: ix://agent-ix/filament-specification/FR-252
    type: references
  - target: ix://agent-ix/filament-specification/FR-362
    type: references
  - target: ix://agent-ix/filament-specification/FR-363
    type: references
  - target: ix://agent-ix/filament-specification/FR-367
    type: references
  - target: ix://agent-ix/filament-specification/FR-377
    type: references
  - target: ix://agent-ix/filament-specification/FR-397
    type: references
  - target: ix://agent-ix/filament-specification/FR-485
    type: references
---

# FR-839: Check every bounded multi-step rule through one transition product

## Description

The proof planner SHALL lower every bounded multi-step code claim through one
transition product over the already prepared members, shared Shape values, a
monitor state, and the operation bindings named by the checked claim. The proof
planner SHALL NOT add shape encoding, prepared-member derivation, per-family
harness, rule-specific provider route, replay path, or result type. Shape meaning is
FR-838's meaning; the product consumes the same prepared members and exact
production/representation agreement used by the value and operation-contract
routes.

One product transition SHALL symbolically choose an operation from the product's
already bound operation set and apply that operation's prepared contracts and
transition to the product state. When a product contains multiple execution lanes,
the proof planner SHALL choose and execute each lane's operation independently
without shared state; the symbolic choices do not merge lanes or replace the
per-execution
invariant, precondition, frame, or result premises. The caller supplies one
finite positive `k` bound for the product run. The harness checks at most `k`
product transitions and does not infer a larger bound from a type, operation,
or backend limit. A missing required user bound uses FR-290's typed
`requires-bound` disposition; it is not silently capped or synthesized.

**Settlement boundary.** An exact one-transition-per-execution
`operation-contract` obligation retains the FR-196/FR-485 settlement defined
by FR-838-AC-11, including Kani `Proved` after exhaustive checking of its
finite product. This includes a finite two-call step-relation item. When the
same obligation is represented inside the product at `k = 1`, it retains the
same obligation identity, Kani scope, evidence, replay, and settlement as the
`operation-contract` route; the product wrapper SHALL NOT change the result.
Kani's `Falsified`/`BoundReached`-only rule below applies to Layer-E claims
that need more than one transition per execution (`k > 1`) or a temporal,
fairness, state-graph, or timing monitor, and that ask whether a violation
occurs within the requested bound. Such claims are not finite one-step
operation-contract proofs.

For a Layer-E multi-step or monitor Kani item, a replayed violating trace
settles `Falsified`. Absence of a violation through the requested `k`, including
a monitor or loop obligation that remains open at the bound, settles
`BoundReached`. These items SHALL never settle `Proved`, even when all checked
values and steps are finite. The one-transition operation-contract exception
above follows FR-838-AC-11. `BoundReached` is not a proof of an unbounded claim
or of the absence of a longer trace. A counterexample trace SHALL replay against
the retained source snapshot by the existing FR-197 replay route; replay
failure is inconclusive and cannot remain `Falsified`.

Verus remains responsible for universal code obligations that require
induction, loop invariants, unbounded structure, or arithmetic beyond Kani's
proof. Verus proves only when every obligation discharges and a violation is
`Refuted` only with replayed evidence under the existing contract. Lean checks
exported model theorems through the existing checked import; Lean results are
about the model, never the Rust implementation. The bounded product does not
replace or duplicate either route. Every proof invocation retains the shared
300-second and 16,000,000,000-byte limit, including children and descendants.

## Behavior

### Product state and monitor source

The one product state contains the current concrete/code-bound state for each
execution lane, the exact shared Shape values of those states and arguments,
the selected operation identity and result for each transition, the existing
abstraction/refinement view where the claim requires it, and the monitor state
for its checked rule. A product transition uses the production operation once
per lane and advances the monitor from the observed operation, arguments,
result, post-state, and clock/event observations. It does not predict an
operation result or invoke a second oracle copy.

For temporal products, the layer-5 `TemporalTrace` evaluator remains the
semantic authority and `fsl-eval::automaton` remains the monitor source. The
monitor advances through the four existing TP profiles: TP-1 event-position,
TP-2 fixed-sample, TP-3 timestamped-event, and TP-4 infinite-trace. Profile
semantics, interval endpoints, timestamp/clock interpretation, and terminal
behavior are inherited from FR-250 through FR-258 and FR-363/FR-367. `tl-mltl`
is not the normative monitor source. Monitor agreement is checked against
`TemporalTrace` through the existing FR-252 timing obligations; it does not add
a second temporal evaluator.

Weak and strong fairness use the existing finite lasso representation and
FR-362 `whole`/`each` fairness meaning. The monitor closes a lasso only when the
loop edge and fairness observations are present in the bounded trace. A
non-fair finite prefix is not promoted to a fair infinite behaviour. If the
bound does not close a decisive fair lasso, Kani reports `BoundReached`.

### Rule meanings in the product

| Rule kind | Product obligation |
|---|---|
| Value | Compare the observed typed value at each selected state/step to the prepared FSL value meaning; do not treat Boolean truth as value agreement. |
| Definedness | Check each evaluated product expression and transition premise for definedness in evaluation order; a skipped branch remains unevaluated. |
| Precondition | At each actually selected operation, use its effective precondition as a premise; the standalone bound operation-contract precondition item remains FR-485's definedness goal. |
| Postcondition | Check the authored postcondition on each actual outcome from the pre-state premises, result, and exit state. |
| Frame | Check each actual step against the operation's prepared frame, including create/delete and relation effects, under the same observed transition. |
| Invariant initial | Check the initial-state obligation separately from transition preservation; a product prefix does not establish it by implication. |
| Invariant preserved | At every product transition, check the invariant after every actual operation outcome from a premise-satisfying pre-state; include every operation in scope. |
| State constraint | Apply only the explicitly selected, checked state constraint at its admitted position and obligation; never silently restrict another product lane or initial obligation. |
| Function/contract | Use a called function's proved contract only after checking its caller-side precondition and preserving its result/post/frame guarantees; otherwise use its body under the shared exact semantics. |
| Temporal | Advance the TP-1..4 monitor on each observed transition and settle only finite violations or `BoundReached`, never a Kani proof of trace completeness. |
| Fairness | Check the lasso's weak/strong fairness condition at the declared `whole`/`each` granularity; Kani can refute a finite violating lasso, but cannot prove unbounded fairness. |
| State graph | Interpret possible, always-possible, and unique-path claims over the bounded product. A bounded path witnessing `possible` or one instance of `always-possible`, or a single path relevant to `unique-path`, is retained as replayed candidate evidence but does not settle the claim; the product returns `BoundReached` with that witness. A trap refuting the required reachability, a path pair refuting `unique-path`, or an undefined claim evaluation is `Falsified` with replayed evidence. Absence of a witness or refuting evidence by `k` is `BoundReached`, never proof of unreachability or uniqueness beyond `k`. |
| Two-run | Keep two independent execution lanes and independently choose/run the bound operation in each lane from that lane's invariant-satisfying state and effective precondition; check the relation over both actual results/post-states. Unsatisfiable premises are vacuous/inconclusive. One transition per lane with the existing FR-485 operation-contract identity retains FR-838-AC-11's finite exhaustive result; a deeper product is `Falsified`/`BoundReached` only. |
| Step relation | Keep every bound execution independent, run each selected operation once, and check FR-397/FR-485's relation body over the resulting tuple; counterexamples carry per-execution states, arguments, results, and post-states, with no reachability prefix unless separately required by the model claim. A one-transition-per-execution operation-contract item retains FR-838-AC-11's result; a deeper product is `Falsified`/`BoundReached` only. |
| Timing | Advance the monitor with the existing FR-252 `MonitorAgreement{plan,events}`, `TickArithmetic{plan,width_bits,buffers,rate}`, or `TimestampContract{contract}` identity and FR-255 interval binding; KG-1..KG-3 are bounded agreement/arithmetic/contract obligations, not physical latency or WCET proof. |
| Protocol | Check each selected bound role operation against the protocol role transition, its effective precondition, result, and frame; a model-only protocol theorem does not prove the implementation role. An exact one-transition operation-contract item retains FR-838-AC-11's result; a multi-step product is `Falsified`/`BoundReached` only. |
| Refinement | Check each bounded concrete transition against the checked refinement row and abstract transition/stutter, including the initial mapping when in scope; universal model/code simulation remains a Verus obligation when needed, and one finite Kani trace never proves refinement. An exact one-transition operation-contract item retains FR-838-AC-11's result; a multi-step product is `Falsified`/`BoundReached` only. |

### Total shape-by-rule coverage

Each cell is the intersection of its shape row and rule column. `P/K*` selects
one exact prepared product and its Kani settlement branch. If the obligation is
an exact one-transition-per-execution `operation-contract` with no temporal
monitor, `K*` is FR-196/FR-485's existing one-step route and retains
FR-838-AC-11's finite exhaustive result, including `Proved`; otherwise, when
the claim requires more than one transition per execution or a
temporal/fairness/state-graph/timing monitor, `K*` is Layer E's bounded route
with caller-supplied `k`, settling only replayed `Falsified` or `BoundReached`,
never `Proved`. The product consumes that exact FR-838 Shape and its prepared
member. The same one-step obligation identity, scope, evidence, replay, and
settlement apply whether it reaches the operation-contract route directly or
through the `k = 1` product representation; the wrapper cannot change its
result.
The matrix does not assert that Verus and Lean are applicable to every cell.
An exact one-transition-per-execution operation-contract claim, including a
two-call relation, retains its existing FR-196/FR-485 Kani route and
FR-838-AC-11 settlement (`Proved` only after exhaustive finite checking), even
when represented with `k = 1`; its identity and result do not change in the
product. Verus is applicable only to universal code obligations within its
meaning, and Lean only to an exported model theorem through checked import.
Temporal/fairness/state-graph Verus results are limited to separately expressible
safety or induction premises, never monitor acceptance or fairness itself. A
backend without a meaning uses only the existing typed refusal or an explicitly
recorded limitation; Layer E adds no fallback route.

| Shape | Value | Definedness | Precondition | Postcondition | Frame | Invariant initial | Invariant preserved | State constraint | Function/contract | Temporal | Fairness | State graph | Two-run | Step relation | Timing | Protocol | Refinement |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Boolean | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Bounded integer | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Unbounded integer | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Rational | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Decimal | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Float | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Quantity | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Text | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Bytes | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| JSON | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| UUID | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Timestamp | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Clock reference | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Enum | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Option | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Record | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Tuple | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Union | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Sequence | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Set | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Bag | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Ordered set | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Map | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Reference | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Population | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |
| Arbitrary nesting | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* | P/K* |

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-839-AC-1 | The route matrix contains exactly 26 shape rows and 17 separate rule columns, and every intersection selects the prepared-product/Kani route; the separately stated conditions for Verus universal code obligations and Lean exported model theorems do not claim either backend applies to every cell. | Inspection |
| FR-839-AC-2 | A product run uses one prepared member set, one product state, symbolic operation choice, and one explicit positive `k` bound; no per-shape or per-rule harness, encoding, provider, replay route, or result vocabulary is introduced. | Analysis |
| FR-839-AC-3 | Every Layer-E multi-step or monitor Kani item settles only `Falsified` with a replayed violating trace or `BoundReached`; none settles `Proved`, including a finite fully checked trace. An exact one-transition-per-execution operation-contract item retains the finite exhaustive settlement of FR-838-AC-11. | Inspection |
| FR-839-AC-4 | A Kani trace counterexample replays against the retained source snapshot through FR-197; a non-reproducing trace is inconclusive and cannot remain falsified. | Inspection |
| FR-839-AC-5 | TP-1 event-position, TP-2 fixed-sample, TP-3 timestamped-event, and TP-4 infinite-trace products advance the `fsl-eval::automaton` monitor with `TemporalTrace` as semantic authority; no `tl-mltl` normative monitor route is added. | Inspection |
| FR-839-AC-6 | Weak and strong fairness use finite lasso closure and FR-362 `whole`/`each` meaning; an unclosed or non-decisive prefix settles `BoundReached`, never proof of fairness. | Analysis |
| FR-839-AC-7 | A bounded positive witness for `possible`, for an `always-possible` instance, or a single path for `unique-path` is replayed candidate evidence carried with `BoundReached` and does not settle the claim. A replayed trap, path pair refuting `unique-path`, or undefined claim evaluation may settle `Falsified`. Absence of a witness or refuting evidence by `k` settles `BoundReached`, not unreachability or universal uniqueness. | Inspection |
| FR-839-AC-8 | Two-run and step-relation lanes execute independently from their own invariant-satisfying pre-states and effective preconditions, share no mutable state, cover every required outcome, preserve vacuity, and carry per-execution counterexample state/argument/result/post-state values. Exactly one transition per execution keeps the FR-838-AC-11 finite exhaustive operation-contract result; a deeper product is Falsified/BoundReached-only. | Inspection |
| FR-839-AC-9 | KG-1..KG-3 timing obligations use their existing FR-252 plan/contract identities and FR-255 interval binding; no physical latency or WCET proof is inferred from logical ticks. | Inspection |
| FR-839-AC-10 | Protocol and refinement product steps use prepared role/transition bindings and preserve the distinction between finite Kani trace refutation, Verus universal code proof, and Lean model theorem. An exact one-transition operation-contract keeps FR-838-AC-11's result; deeper product claims are Falsified/BoundReached-only. | Inspection |
| FR-839-AC-11 | Verus results are universal only when every required obligation discharges; Lean checks only exported model theorems through checked import; neither route is copied into the Kani product. | Inspection |
| FR-839-AC-12 | The shared 300-second and 16,000,000,000-byte ceilings include children and descendants; missing required `k` uses the existing typed `requires-bound` disposition and the product does not synthesize or raise bounds. | Inspection |

## Dependencies

- **Upstream**: [FR-838](./FR-838-define-proof-meaning-for-every-shape-and-rule-kind.md) defines all shape and rule meanings; [FR-196](./FR-196-generate-kani-contracts.md) defines Kani code mapping; [FR-197](./FR-197-replay-backend-counterexamples.md) owns counterexample replay; [FR-350](./FR-350-emit-verus-contracts.md) owns Verus code obligations.
- **Related**: IR-1770 supplies Layer D prepared members and lowering; IR-1768 supplies the shared meaning; IR-1774 tracks measured protocol/refinement examples. Layer E implements the product on a code/build host; this FSpec requirement defines no source implementation or test run.
