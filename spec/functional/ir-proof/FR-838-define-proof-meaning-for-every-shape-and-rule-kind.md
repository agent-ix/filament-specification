---
id: FR-838
title: "Define proof meaning and routes for every value shape and rule kind"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-840
    type: references
  - target: ix://agent-ix/filament-specification/FR-841
    type: references
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-196
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-350
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-353
    type: references
  - target: ix://agent-ix/filament-specification/FR-375
    type: references
  - target: ix://agent-ix/filament-specification/FR-468
    type: references
  - target: ix://agent-ix/filament-specification/FR-354
    type: references
  - target: ix://agent-ix/filament-specification/FR-485
    type: references
  - target: ix://agent-ix/filament-specification/FR-488
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-252
    type: references
  - target: ix://agent-ix/filament-specification/FR-170
    type: references
  - target: ix://agent-ix/filament-specification/FR-174
    type: references
  - target: ix://agent-ix/filament-specification/FR-831
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
---

# FR-838: Define proof meaning and routes for every value shape and rule kind

## Description

The proof system SHALL assign the same compositional meaning to each checked
value shape and rule kind in the matrix below. A matrix cell composes its row's
value interpretation and its column's rule interpretation. The named routes
are methods for the applicable subject and extent. FR-290 selects at most one
backend per original item; comparisons between methods use distinct request
items. The matrix is exhaustive: a nested value
uses the recursively composed shape, and no shape or rule kind creates a
separate encoding, job, provider route, result vocabulary, or replay path.

The code generator SHALL derive the code-bound interpretation from the checked
package's original typed position through FR-840's shared proof program and
the shape and encoding rules of ADR-005. It SHALL preserve member identity, positional domains, intermediate
and result ranges, representation, refusal semantics, production definition,
emitted template, proof dependencies, and controls. A binding to a Rust
function alone does not establish correspondence or a proof. FR-196 governs
finite Kani code checks, FR-350 governs Verus code obligations, FR-353 governs
the abstraction relation, and FR-488 governs temporal guarantee transfer.

The producer SHALL use [FR-840](FR-840-lower-checked-proof-programs.md) for all matrix entries and [FR-841](FR-841-confirm-proof-evidence.md) to confirm evidence. The three methods in a cell have distinct subjects. Inputs-only checks establish only the selected expression property. A code claim requires verification of the resolved executable body and all owed calls. An independent model transition is necessary for a model frame theorem. A contract that assumes its own frame supplies no such theorem.

## Behavior

### Lowering authority

[ADR-005](../../decisions/ADR-005-kani-generation-ownership.md) §§2–10 supplies the single lowering design for this matrix. Its 198 catalog identities include the complete applicable signature set. String uses a sequence of raw Unicode scalars. Each tool SHALL join exact identity, ordered operand and result shapes, checked law, intermediate bounds and profile before emission. Reject a swapped argument, stale dependency, changed representation, missing branch or wrong body even when names agree. Qualification requires matching controls and separate cost evidence. No new operation inherits a sibling’s receipt.

Preserve declaration order, active-arm validity, collection uniqueness, identity and explicit user bounds through common preparation and native replay. All members share one deadline and memory scope including descendants and teardown. Keep one terminal result per original item. A missing implementation cannot be classified as a semantic refusal. The table names proof meanings. Apply ADR-005 §8.3 exclusions before selecting a concrete route, including measured misses, missing library receipts and universal claims beyond a finite harness.

### Shape meanings

| Shape | Exact value meaning used by every rule column |
|---|---|
| Boolean | The two Boolean values, with Rust `bool` representation and ordinary logical operations. |
| Bounded integer | Mathematical integer values in the declared inclusive lower and upper bounds; a Rust representation must encode every admitted value exactly. |
| Unbounded integer | Mathematical integers without a finite model bound. A fixed-width Rust binding covers only its representable range, which SHALL be reported as that range and SHALL NOT be described as an unbounded code proof. |
| Rational | An exact rational number, with normalized numerator/denominator value semantics; division is defined only for nonzero denominator. |
| Decimal | An exact decimal coefficient and scale with the declared rounding and overflow rules; a binary floating approximation is not an exact decimal representation. |
| Float | The selected IEEE floating-point format, including signed zero, infinities, NaNs, and the selected NaN equality rule; it is not mathematical real arithmetic. |
| Quantity | A numeric value paired with its declared dimension/unit; comparisons and arithmetic require the exact declared compatible units and conversion rule. |
| Text | The declared sequence of Unicode scalar values and the selected equality/order semantics; normalization is applied only when explicitly declared. |
| Bytes | An exact finite sequence of octets. Byte equality, indexing, length, and slicing use octet positions; bytes are not implicitly decoded as text or JSON. |
| JSON | A recursively tagged JSON value (null, Boolean, number, string, array, or object) with the declared canonical object-key and number semantics; byte serialization is a separate observation. |
| UUID | The 128-bit UUID value and its declared version/variant constraints; textual spelling is only a representation. |
| Timestamp | An instant in the declared time scale and precision, represented by exact ticks/nanoseconds and an explicit overflow policy. |
| Clock reference | An identity-bearing reference to the declared clock and epoch; it is not a numeric timestamp or an implicit wall clock read. |
| Enum | The declared set of named tags and payloads, if any; source tag identity is authoritative, not a Rust discriminant unless representation correspondence is proved. |
| Option | A tagged absent/present value; a present payload has the recursively declared shape. |
| Record | A named product of declared fields, preserving field identity, presence, and each field's shape. |
| Tuple | An ordered product whose position identifies each member and whose members retain their declared shapes. |
| Union | A tagged sum of declared alternatives; exactly the active tag and that alternative's recursively shaped payload are observed. |
| Sequence | An ordered finite sequence; length and every position are observable. |
| Set | An unordered finite collection of distinct values with extensional membership/equality semantics. |
| Bag | An unordered finite multiset whose multiplicity for each value is observable. |
| Ordered set | A finite sequence-like collection with distinct elements; membership, uniqueness, and declared iteration order are observable. |
| Map | A finite key-to-value relation with declared key equality, uniqueness, and value shape; iteration order is absent unless explicitly specified. |
| Reference | A logical reference identity resolved through the checked relation; pointer addresses are not logical identity. |
| Population | A typed population with stable member identity, declared capacity or bound, and explicit live-slot membership; a count alone does not define its members. |
| Arbitrary nesting | Recursive composition of the preceding meanings, preserving every tag, member position, identity, bound, and child rule semantics at each depth. |

### Rule meanings

| Rule kind | Meaning applied to the row's exact shape |
|---|---|
| Value | For a bound implementation value-agreement obligation, the observed typed value agrees with the FSL evaluator's value for the same admitted inputs; this comparison does not assert that a Boolean clause is true. Separately, an FR-484 `value-validity` claim's goal is its Boolean clause, which must be defined and true. Neither obligation substitutes for the other. |
| Definedness | Every evaluated subexpression is defined under the explicit premises; undefinedness is a counterexample, not an arbitrary value. |
| Precondition | In an FR-485 `precondition` operation-contract item, the goal is that the authored clause is defined at every state and argument satisfying the declared-type, parameter-domain, and invariant premises. A defined false clause is not a violation of that definedness item. When an invocation is actually checked, the operation's effective precondition must be true as an invocation premise; value agreement for evaluating it is separate. |
| Postcondition | In an FR-485 bound `postcondition` operation-contract item, the goal is that the authored postcondition is defined and true for every actual outcome of the one real invocation from states and arguments satisfying the pre-state premises, including the effective precondition. Without an implementation binding, the operation-contract clause item checks definedness under its premises. Value agreement for evaluating the clause is separate. |
| Frame | Every abstract location outside the declared write frame is unchanged across the actual transition. |
| Invariant initial | The invariant's Boolean clause is valid (true and defined) for every admitted initial state, independently of preservation; evaluating the clause to a Boolean value is a separate value-agreement obligation. |
| Invariant preserved | Every admitted operation, including each declared outcome, preserves the invariant's Boolean validity from a pre-state satisfying the applicable premises. Preservation is quantified over every operation in scope. |
| State constraint | The declared Boolean clause is valid at exactly the selected state or transition position. For code preservation it is an explicit premise only where FR-196 admits the checked selector; it never silently restricts initialization or another obligation. |
| Function/contract | A function's declared precondition, result, postcondition, frame, and representation obligations hold for the named implementation. A call may be replaced by a proved contract only when the caller proves its precondition and uses the contract's result/post/frame guarantees; otherwise the body must be checked. |
| Temporal | The property has its FR-250..FR-258 trace semantics over the selected model behaviours. An implementation guarantee additionally requires FR-488's proved model claim, initialization, transition simulation, frame, and when applicable progress and fairness correspondence premises. |
| Fairness | The declared weak/strong fairness constraint and `whole`/`each` granularity apply to model behaviours as FR-362 defines. Code correspondence must establish the actual scheduler premise; finite absence of a violation is not a fairness proof. |
| State graph | Reachability, deadlock, and graph predicates are evaluated over the exact transition graph and selected bounds. A finite graph result says nothing about omitted/unbounded states. |
| Two-run | The relation clause is Boolean-valid over independently bound execution variables. For the code claim, each named implementation runs once from its own pre-state satisfying its own model invariants and effective precondition; calls share no state, all nondeterministic outcomes are included, and a counterexample carries each execution's pre-state, arguments, result, and post-state. An unsatisfiable premise is vacuity and settles inconclusive, never proved. |
| Step relation | The FR-397/FR-485 code relation is a finite multi-execution operation-contract hyperproperty, not model/code simulation: each named bound implementation runs once from its own invariant-satisfying pre-state and effective precondition, with calls sharing no state; the relation clause must be Boolean-valid on their results and post-states. An unsatisfiable premise settles inconclusive with the vacuity cause, and a counterexample carries every execution's pre-state, arguments, result, and post-state. Model/code transition simulation belongs to Refinement. |
| Timing | Logical-time meaning comes from FR-252/FR-255 and the selected clock binding. A code timing obligation is one of FR-252's `MonitorAgreement{plan,events}`, `TickArithmetic{plan,width_bits,buffers,rate}`, or `TimestampContract{contract}` variants; clock, interval, and observation identities are resolved from the referenced plan or contract and its FR-252/FR-255 bindings, not invented as extra variant fields. Physical elapsed time or WCET requires measured evidence and is not inferred from a logical-time proof. |
| Protocol | Model protocol claims use the protocol transition semantics. A code-bound role claim means each named Rust role operation implements the corresponding protocol role transition under its checked precondition, result, and frame; a binding alone is insufficient. |
| Refinement | Model refinement uses the declared mapping and step relation. A code-bound refinement claim means every named implementation transition maps through the checked abstraction/refinement relation to an allowed abstract transition or stutter, including initial states and frames; one sample trace is not universal refinement. |

### Total shape-by-rule route matrix

Every cell below specifies applicable methods and result limits for the intersection
of its shape row and rule column. `K/V/L` means (K) Kani finite code claim,
`Proved` only for exhaustive coverage of the declared finite domain, `Refuted`
only for a reproduced counterexample, otherwise `Inconclusive`; (V) Verus
universal code obligation where induction, unbounded structure, loop invariants,
or stronger arithmetic is needed, `Proved` only when every obligation discharges,
`Refuted` only with a reproduced violation, otherwise `Inconclusive`; and (L)
Lean checked-import model theorem, `Proved` for a checked theorem, `Refuted` for
a checked counterexample, `Bounded` for an incomplete finite search, otherwise
`Inconclusive`. `KB/V*/L` means Kani is bounded-refutation-only and may return
only a reproduced finite `Falsified` result or `BoundReached`; Verus may prove
only a separately discharged safety/invariant obligation, never fairness or an
unbounded temporal result; Lean uses the checked-import model-theorem results
above. `KT/V/L` means Kani checks the finite exact timing contract and monitor
agreement, Verus discharges universal arithmetic/inductive code obligations,
and Lean checks model timing theorems, with the respective result rules above.
Thus each cell composes its row/column meaning with these explicit routes and
outcomes. Lean proves only the imported model theorem, never a claim about Rust
code. A missing binding, required user bound, measured resource excess, or
backend without the relevant meaning produces the named typed refusal or
inconclusive disposition, not proof credit.

| Shape | Value | Definedness | Precondition | Postcondition | Frame | Inv. initial | Inv. preserved | State constraint | Function/contract | Temporal | Fairness | State graph | Two-run | Step relation | Timing | Protocol | Refinement |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Boolean | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Bounded integer | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Unbounded integer | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Rational | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Decimal | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Float | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Quantity | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Text | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Bytes | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| JSON | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| UUID | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Timestamp | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Clock reference | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Enum | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Option | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Record | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Tuple | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Union | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Sequence | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Set | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Bag | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Ordered set | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Map | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Reference | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Population | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |
| Arbitrary nesting | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | K/V/L | KB/V*/L | KB/V*/L | KB/V*/L | K/V/L | K/V/L | KT/V/L | K/V/L | K/V/L |

### Result limits and code/model boundary

Kani's `Proved` means exhaustive checking only over the exact declared finite
domain and selected unwind/loop bounds. For TP-1 through TP-4, fairness, and
SG-1 through SG-3, a Kani run may settle `BoundReached` or a replayed
`Falsified`; it SHALL never settle `Proved`. Verus may prove universal code
obligations only when all generated representation, arithmetic, precondition,
postcondition, frame, and induction obligations are discharged. An undischarged
Verus obligation without a replayed violation is `inconclusive`. Lean checks an
exported model theorem through the existing checked import and cannot establish
a Rust-code fact. A finite model search with no counterexample is `bounded`, not
`proved`; a checked counterexample is `refuted`; undecided, incomplete, or
resource-limited work is `inconclusive`.

The bounded-refutation-only rule above applies to code-bound temporal,
fairness, and state-graph claims. A finite two-run or step-relation
`operation-contract` code item has a different sound result: Kani may settle
`Proved` only when it exhaustively checks the full explicitly finite Cartesian
product of invariant-satisfying pre-states, arguments, and implementation
outcomes for every execution in the relation; it may settle `Refuted` only
with a replayed per-execution counterexample. An incomplete product search,
unsatisfiable premises, or an exceeded bound is `Inconclusive`, never `Proved`.
This result proves only that bounded code obligation. A Verus proof may establish
the universal obligation over all invariant-satisfying pre-states and arguments
when it discharges every obligation; neither result discharges the separate
model claim. A two-run code claim does not inherit the temporal, fairness, or
state-graph `BoundReached` rule merely because its relation names multiple
executions.

The proof-wide resource ceiling is 300 seconds and 16,000,000,000 bytes,
including descendants and child processes. Exceeding a measured ceiling is an
inconclusive/resource-limit result with measured usage. A typed named refusal is
allowed only when the claim needs a user-supplied bound, has no Rust binding,
exceeds that measured ceiling, or a backend lacks the required meaning. The
refusal identifies the exact obligation and reason; it earns no proof credit.
When a backend lacks a meaning, another assigned backend SHALL cover it or the
limitation SHALL be recorded explicitly. Missing semantics are never wildcard
arms or implicit approximations.

### Temporal monitors, hyperproperties, and timing

For ordinary discrete temporal properties, the TL libraries own the ordinary
evaluator, including a normal FSL check that did not request a TL artifact.
TL's standalone consumer remains buildable without Filament packages, types,
tools, or license obligations. FSL retains the
checked clause and occurrence, the typed observations and their bindings, the
model transition system, and authority to validate and certify a result.
FSL's `TemporalTrace` is the independent reference reading used for proof
comparison and qualification; it is not the ordinary production evaluator.
Qualification and every independent comparison SHALL use the selected profile
and exact source/observation identities. The reference checker SHALL rebuild
its formula and atom mapping from the authenticated FSL checked occurrence and
observation bindings; it SHALL NOT consume the producer's atom map or monitor
state as its oracle. A result produced by TL alone is not an FSL-certified
result.

The placement of property-monitor construction remains open: property
automata may live in the independent TL libraries or in a separate AGPL FSL
integration layer. This placement decision SHALL preserve TL's independence
and the FSL reference-reading path. It SHALL NOT restore a second ordinary
production evaluator or make the reference path consume producer state. Until
the placement is decided and its public boundary is specified, neither
`fsl-eval::automaton` nor a TL automaton API is designated as the sole
normative monitor source. The typed profile, formula, activation, capture,
closure, fairness, pending-window, and resource meanings remain the existing
FR-090..FR-258 contracts.

Hyperproperty model semantics, including product successors and fairness,
remain in FSL; exploration belongs to `fsl-analyze`; replay, settlement, and
certificates belong to `fsl-replay`. The selected property-monitor boundary
must supply the discrete property behavior to the FSL model × property
product. Codegen translates checked
claims and does not own hyperproperty semantics. Timestamped uncertain-window
and rational dense-time profiles remain FSL-owned specialist semantics; this
decision does not map them to discrete TL profiles.
Code-bound temporal-trace, fairness, and state-graph checks have Kani bounded
refutation only, never Kani `Proved`. The separate finite two-run and
step-relation operation-contract route has the bounded exhaustive settlement
defined below.

Timing obligations SHALL use FR-252's clock binding and FR-255's interval
semantics. A code-bound timing claim SHALL identify its exact FR-252
`TimingObligation` variant and source identity. `MonitorAgreement{plan,events}`
resolves the finite monitor horizon and event observations from its plan;
`TickArithmetic{plan,width_bits,buffers,rate}` resolves tick and buffer rules
from its plan; and `TimestampContract{contract}` resolves timestamp semantics
from its contract. Clock and interval identities come from the selected
FR-252/FR-255 bindings. KG-1 compares the emitted monitor with TemporalTrace through the stated horizon. KG-2 concerns arithmetic and buffer capacity. KG-3 concerns the named timestamp parameters. KG-4 excludes physical timing. An exhaustive finite agreement theorem and a bounded search for a violating trace have different goals. The latter follows [FR-839](FR-839-check-bounded-transition-products.md) even at one step.
Logical ticks do not prove elapsed wall-clock time, execution latency, or WCET.
Those claims require separately measured evidence and remain inconclusive as
proofs about code when the measurement is absent.

### Code-bound protocol roles

Use the checked [FR-174](../protocol/FR-174-project-global-protocols.md)
projection for the selected role, profile, channel and visibility premises,
and bounds. Derive the role's transition choices from its checked control
state, incoming action, correlation key and guard. Preserve the projection's
allowed interleavings and outcomes under these premises. The projection owns
the role model. The executable check is an FR-290 `operation-contract` item
at the original bound operation-contract occurrence. It SHALL use the checked
role projection as a premise and bind its allowed transitions to the named
Rust operations and the checked FR-353 input, state, result and frame views.

Before invocation, check that the demanded guards and correlation predicates
are defined and apply the effective preconditions. For a queue action, use
[FR-170](../protocol/FR-170-evaluate-channel-queue-semantics.md) to determine
the eligible occurrence and outcome within the selected key. Check payload
type and value, correlation key, and the matching message, delivery and effect
identities. A matching payload from another key or occurrence does not match
the role transition. When a control requires authored correlation order, use
the admitted [FR-831](../../objects/interfaces/FR-831-carry-the-authored-correlation-clauses-of-protocol-controls.md)
rows for the original control occurrence. Interpret each clause by its checked
canonical record and evaluate it in authored order, retaining duplicates and
diagnostic aliases. For a nonempty `related` list whose order is needed, apply
FR-831's `unavailable_correlation_provenance` refusal when the rows are
unavailable. Canonical order and an empty premise do not substitute.

For each admitted role transition, require one actual invocation of the bound
operation or a proof of that operation. Compare the observed return or token,
next control, retry or recovery branch, sent and consumed occurrences, and
effects with the allowed transition. Check the declared frame, including
unchanged observations on unrelated keys. Check all outcomes and interleavings
permitted by the selected scope. The operation's declared postcondition cannot
discard a forbidden observed result. Use FR-841 to confirm a counterexample on
its original inputs, control and observation. Kani may prove only an
exhaustive finite operation obligation, and Verus may prove the universal
bound operation when its obligations discharge. FSL's model projection,
realizability and trace checks retain their own results. A Lean model theorem
does not discharge the executable role obligation.

### Code refinement and correspondence

A code refinement SHALL use the checked FR-353 implementation binding and
the authored FR-375 refinement. Apply the authored population, object and
relationship maps to the checked images of the concrete states. Use the
row's assumptions, `ensure` clauses, argument mapping and history rules at
their specified positions. The binding alone supplies no simulation result.

The initialization obligation SHALL check every admitted concrete initial
state. If it binds an initializer, check that initializer's actual results
and frame from all its admitted inputs. Its image SHALL satisfy the abstract
initial-state rule, the relation and any specified history initialization.
The step obligation SHALL check defined receiver and argument mappings under
the concrete pre-state premises before invocation. Execute the exact bound
step once for each admitted input and outcome, or verify that same executable
step and its outcomes symbolically. Observe its actual result and post-state,
including an error or unsuccessful return. The checked images SHALL satisfy
the relation. Check the whole authorized frame against the actual transition
and its abstract images, preserving every off-frame observation under the
FR-353 view. An undefined mapping on an admitted transition is a violation. The
implementation's expected postcondition and frame cannot filter out an
observed bad transition.

For each admitted concrete step, require an allowed abstract successor from
the mapped pre-state with related results and post-state. A permitted stutter
must satisfy the checked step rule, including its output and frame conditions,
and leave the abstract state unchanged. For finite matching, Kani SHALL
exclude every legal abstract choice before treating a missing match as a
counterexample. Failure of a single chosen match or an unfinished search
supplies no refutation. Verus SHALL prove existence with a witness meeting the
same rule. Kani may prove the finite obligation only after exhaustive coverage
of the admitted domain and may refute only on a reproduced violation.

An FR-485 or FR-468 per-step model item reads no Rust implementation.
A refinement with hidden fields, history or an `any` row needs the whole
paired transition system, with sets of possible abstract states and synchronized
history, under the FR-377 rules. No isolated per-step query can replace that
check. A Lean model theorem supplies model evidence only. A failed simulation
item retains its own result, distinct from the composed model refinement
verdict and the FR-488 implementation guarantee. Local stutter permission
does not establish progress, absence of infinite silent divergence or fairness.
FR-488 owns transfer and its separate premises.

### Protocol-role and refinement examples

The planned payment-role fixture SHALL identify the named
Rust `authorize` operation, the protocol transition from `pending` to
`authorized`, the entry predicate `amount > 0`, the returned authorization
token, and the frame that leaves unrelated transactions unchanged. A concrete
finite fixture with balance `0..=7` and amount `1..=3` has 24 admitted
balance/amount pairs. With both audit bits the check covers 48 invocations,
and a reproduced bad token or frame change refutes the role binding. Verus can
prove the universally quantified operation contract when its range and frame
obligations discharge. A protocol model theorem is checked by Lean through the
checked import and is not evidence that the Rust operation implements the role.

For the planned payment controls, sufficient balance debits the selected
transaction and returns its authorization token. Insufficient balance leaves
the transaction pending and returns no token. Both outcomes preserve audit
state and unrelated transactions. Independently alter the returned token,
associate an otherwise matching message with another correlation key, and
write audit state outside the frame. Replay each failing observation on the
original operation and role binding. These controls specify required evidence.

The planned bounded ring-buffer queue fixture SHALL identify the concrete
Rust enqueue/dequeue functions, map concrete ring-buffer slots and head/tail
indices to the abstract FIFO sequence, prove initial-state mapping, and map
every operation transition (including full/empty outcomes) to the corresponding
abstract step or allowed stutter while preserving the frame. A concrete fixture
with capacity two and element domain `{A, B}` has seven abstract sequences
(empty, two singletons, and four length-two sequences); the proof report SHALL
state the exact concrete encodings and admitted transition count actually
covered for that fixture. A finite Kani counterexample may refute that finite
binding; a Verus proof can discharge universal simulation obligations. A single
observed enqueue/dequeue trace or a model-only Lean theorem is not a code
refinement proof.

For each of the seven sequences the fixture SHALL include both head positions, with inactive slots empty. The 14 encodings yield 28 enqueue and 14 dequeue cases, including 16 full and two empty outcomes. These counts describe required coverage. They supply no measurement evidence.

For the planned queue controls, a healthy initialization maps to the abstract
empty queue, successful operations preserve FIFO order and full or empty
failures meet their declared stutter and frame rules. Remove the head wrap in
one control and retain a stale value in a removed slot in another. Replay the
selected failing row against the same binding. A bad head or nonempty inactive
slot violates the representation and cannot be discarded by projecting only
the active elements. The planned controls require the original concrete
observation, the matching failure and its replay disposition.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-838-AC-1 | The shape table contains all 26 named shapes and the rule table contains all 17 rule kinds, with separate bounded/unbounded integer, invariant initial/preserved, two-run/step relation, and protocol/refinement entries. | Inspection |
| FR-838-AC-2 | The route matrix has exactly 26 shape rows and 17 rule columns. Every cell inherits its row and column meaning and names applicable methods without a blank, wildcard, or “design first” cell. A cell naming multiple methods does not dispatch an original item more than once. | Analysis |
| FR-838-AC-3 | Every matrix route states the code/model boundary and result limit: finite Kani coverage is not unbounded proof, Kani temporal/fairness/state-graph claims including TP-1..4 and SG-1..3 are bounded-refutation-only, Verus results require every obligation discharged, and Lean checks only checked-import model theorems. | Inspection |
| FR-838-AC-4 | A fixed-width Rust integer binding to an unbounded mathematical integer reports and proves only its representable range; no finite range is reported as an unbounded code proof. | Analysis |
| FR-838-AC-5 | Initial invariant checks remain distinct from preservation; preservation covers every operation and outcome; state constraints are premises only for an explicitly admitted selected obligation; call replacement requires a proved contract and caller proof of its precondition. | Inspection |
| FR-838-AC-6 | Bytes retain octet semantics and JSON retains recursive tagged JSON semantics; neither is silently converted to the other. | Inspection |
| FR-838-AC-7 | Ordinary discrete temporal production uses the independent TL libraries for every applicable FSL request, with or without a requested TL artifact; FSL `TemporalTrace` remains an independent reference reading used for comparison and qualification, while FSL retains checked clause/observation authority and result certification. The reference checker reconstructs its formula and atom mapping from the authenticated FSL occurrence and observations and does not accept the producer's atom map or monitor state as its oracle. Qualification shows an outside TL consumer builds independently and the checker works with producer behavior unavailable; swapped atom mapping, forged classification, wrong package instance, and a broken automaton each fail in the intended comparison. Property-monitor placement (TL library or separate AGPL FSL integration layer) is explicitly open and neither implementation is prematurely designated as the sole monitor source. The FSL model × property product, replay, and settlement owners remain stated; timestamped uncertain-window and dense-time profiles remain FSL-owned. | Test |
| FR-838-AC-8 | Timing uses `TimingObligation`, FR-252 clock binding and FR-255 interval semantics; logical time is not claimed to prove physical elapsed time or WCET without measured evidence. | Inspection |
| FR-838-AC-9 | Both the protocol-role and refinement fixtures have source-bound measured run records naming bound functions, source snapshot, exact encodings, admitted input/transition counts, tool/version, result/replay outcome, elapsed seconds, and peak bytes. | Test |
| FR-838-AC-10 | The 300-second and 16,000,000,000-byte proof-wide ceilings include descendants; typed refusal is limited to the four named conditions and receives no proof credit. | Inspection |
| FR-838-AC-11 | A finite two-run or step-relation code item may settle Kani `Proved` only after exhaustive checking of the full finite product; it settles `Refuted` only with replay, and vacuous or incomplete checking is inconclusive. The result is distinct from model/code refinement simulation and from temporal/fairness/state-graph `BoundReached`. | Inspection |
| FR-838-AC-12 | Join all 198 identities to the current checked catalog. Independently mutate a signature, law, domain, body and dependency. No stale qualification survives. Confirm String round-trip and the nine uncovered native IEEE cases in ADR-005 §8.3. | Test |
| FR-838-AC-13 | The planned ring-buffer queue fixture covers the mapped initializer, actual enqueue/dequeue outcomes and whole frame, including permitted full and empty stutter. An omitted wrap or stale inactive slot fails its original row on native replay. An incomplete search for an abstract match gives no refutation. Hidden, history and `any` cases use the whole paired system. A model-only result or local stutter gives no implementation temporal guarantee. | Test |
| FR-838-AC-14 | The planned payment-role fixture retains the selected role, control, action, correlation provenance and guard. Its bound operation covers the success and insufficient-balance branches, the required queue and observable outcome choices and the unrelated-key frame. A wrong token, an equal payload from another correlation key or an audit write reproduces a violation at the original binding. Missing required authored correlation order refuses without a guessed transition. A model-only result gives no code proof. | Test |

## Dependencies

- **Upstream**: [FR-196](./FR-196-generate-kani-contracts.md) finite Kani code claims; [FR-350](./FR-350-emit-verus-contracts.md) Verus code obligations; [FR-353](./FR-353-declare-abstraction-relation.md) code/model relation; [FR-488](./FR-488-attach-a-temporal-guarantee-to-implementation-rust.md) temporal transfer premises.
- **Related**: ADR-005 shared shape and encoding meaning; FR-252 clock binding; FR-290 capability negotiation; FR-331 evidence settlement.
