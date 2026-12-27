---
id: FR-838
title: "Define proof meaning and routes for every value shape and rule kind"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-196
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-350
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-353
    type: references
  - target: ix://agent-ix/filament-specification/FR-354
    type: references
  - target: ix://agent-ix/filament-specification/FR-485
    type: references
  - target: ix://agent-ix/filament-specification/FR-488
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-252
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
---

# FR-838: Define proof meaning and routes for every value shape and rule kind

## Description

The proof system SHALL assign the same compositional meaning to each checked
value shape and rule kind in the matrix below. A matrix cell is the composition
of its row's value interpretation and its column's rule interpretation, followed
by every route named in that cell. The matrix is exhaustive: a nested value
uses the recursively composed shape, and no shape or rule kind creates a
separate encoding, job, provider route, result vocabulary, or replay path.

The code generator SHALL derive the code-bound interpretation from the checked
package's original typed position and its shared Shape/Encoding contract
(IR-1665 and IR-1767). It SHALL preserve member identity, positional domains, intermediate
and result ranges, representation, refusal semantics, production definition,
emitted template, proof dependencies, and controls. A binding to a Rust
function alone does not establish correspondence or a proof. FR-196 governs
finite Kani code checks, FR-350 governs Verus code obligations, FR-353 governs
the abstraction relation, and FR-488 governs temporal guarantee transfer.

## Behavior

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

Every cell below explicitly selects routes and result limits for the intersection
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

### One lowering design for all routes

This section is the canonical pre-code lowering design for IR-1770 and the
cross-layer A–I architecture. It does not create another architecture note.
The matrix above remains the rule meaning and tool-route authority. The
operation vocabulary is exactly `OperationIdentity` in
`proposals/checked-package-v2/schema.json` (lines 4515–4702); operation
typing, law, mode, member, ordered operand, constraint and result semantics
are the normative operation-catalog section of [FR-322, “Operation families,
groups and constraints”](../../objects/interfaces/FR-322-checked-package-artifact.md#operation-families-groups-and-constraints)
(source lines 5010–5459) and the linked catalog contract. Identity presence
in the schema does not assert that a backend
renderer is already designed or implemented. No renderer may invent an
identity or derive an alternate domain.

There is one recursive Shape, typed RuleKind, checked operation occurrence,
prepared member set, ProofJob, producer identity, execution/replay/settlement
route and terminal result vocabulary. Kani and Verus render the same prepared
meaning; their syntax and proof method differ. Lean exports and checks a model
theorem over that same Shape and RuleKind, and never proves a Rust-code claim.
Adding a Shape, rule or catalog identity adds an arm to existing exhaustive
matches; an unhandled addition fails compilation or the catalog-coverage
check. A family renderer may emit syntax only; it cannot define a second
encoding, domain, request, subject lookup, proof route or result.

#### Catalog operation dispatch by Shape

#### Symbolic input and validity recipe by Shape

Generation means construct exactly one value of the checked Shape, then keep
the declaration's validity constraints separate from the claim's assumptions.
Kani uses the actual Rust representation and may constrain only the admitted
domain; Verus uses its checked mathematical/representation view; Lean exports
the model value. Where an unbounded Kani domain needs a finite bound, the
caller supplies it and the report states it. A representation restriction is
an assumption only when its correspondence is proved and attached.

| Shape | Symbolic value recipe | Validity and bounds recipe |
|---|---|---|
| Boolean | Choose either Boolean value. | Both values are valid; no additional bound. |
| Bounded integer | Choose a mathematical integer in declared inclusive `[lo, hi]`; Kani uses a Rust representation capable of the whole range. | Assert representation correspondence and `lo <= x <= hi`; reject a narrowing representation. |
| Unbounded integer | Model generator is mathematical integer. For bound Rust function, Kani chooses each value in the derived concrete representation range; Verus proves the mathematical obligation plus representation bridge; Lean keeps mathematical domain. | No Kani user bound for the fixed-width Rust-binding case. Report the exact representable range. A model-only finite search requires an explicit bound and is Bounded. |
| Rational | Choose normalized `(numerator, denominator)` with positive nonzero denominator. | Use checked Rational numerator/denominator bounds when declared; only for a genuinely unbounded Rational model may the caller supply numerator/denominator bounds for finite Kani. Enforce `gcd(abs(numerator), denominator)=1` and denominator nonzero; Verus/Lean retain mathematical integers and the nonzero denominator condition. |
| Decimal | Choose exact coefficient and declared scale representation. | Enforce scale, rounding mode and overflow rules from selected type/profile; any coefficient range must come from declaration or caller bound. |
| Float | Choose the exact width bit pattern, not a real number. | Preserve signed zero, infinities and NaN payload/equality rules from selected IEEE profile; no finite-value assumption unless declared. |
| Quantity | Choose amount and fixed declared dimension/unit identity. | Verify unit/dimension compatibility and conversion rules; amount uses its recursively declared numeric Shape. |
| Text | Choose Unicode scalar sequence. | Enforce selected normalization/profile and declared scalar/byte length range; an unbounded length requires caller bound for finite Kani. |
| Bytes | Choose octet sequence. | Every element is 0..255; enforce declared length/capacity, or require caller bound for finite Kani. |
| JSON | Choose recursively tagged null/bool/number/string/array/object value. | Enforce canonical key and number rules; finite Kani generator needs explicit depth, collection and size bounds. Those are caller bounds, not guessed defaults. |
| UUID | Choose 128-bit value. | Enforce version/variant restrictions only when declared. |
| Timestamp | Choose exact tick value. | Enforce declared time scale, precision and overflow policy; range is declaration-derived or caller-bounded. |
| Clock reference | Choose identity from the checked clock-place domain. | Require owner/epoch membership from FR-829 bindings; never synthesize a wall-clock read. |
| Enum | Choose one declared tag and recursively generate that tag's payload. | Tag set and payload shape must match the checked declaration; orderedness is explicit. |
| Option | Choose absent or present; generate payload only for present. | Preserve tag; no payload is read on absent branch. |
| Record | Generate every checked field by stable field identity and declared field Shape. | Enforce field presence and nested validity separately; retain field order/identity from package. |
| Tuple | Generate each member by declared position and Shape. | Position is identity; no map/name reorder. |
| Union | Choose one declared tag then generate only its payload. | Enforce tag/payload arity; inactive payloads are not evaluated. |
| Sequence | Choose length and ordered elements recursively. | Require declared capacity or caller-provided finite Kani bound; valid lengths are within it. |
| Set | Choose bounded distinct elements recursively. | Enforce uniqueness and set extensional semantics; capacity is declared or caller-bound. |
| Bag | Choose bounded values and multiplicities recursively. | Preserve each multiplicity; total size is declared or caller-bound. |
| Ordered set | Choose ordered elements recursively. | Enforce uniqueness and declared order; length is declared or caller-bound. |
| Map | Choose unique keys and associated values recursively. | Enforce declared key equality/uniqueness and capacity; do not assume iteration order. |
| Reference | Choose logical identity from the checked relation domain. | Require membership and target-shape correspondence; pointer addresses are not generated as identities. |
| Population | Choose stable member identities and live-slot bitmap. | Capacity and member shape come from checked population; count alone is insufficient. Finite Kani requires declared/caller capacity. |
| Arbitrary nesting | Recursively apply the child recipe at every depth. | Enforce every child validity rule and tag/position at every level; Kani requires finite depth/capacity where the type is unbounded. |

Concrete Kani generator APIs and Verus/Lean backend data constructors for
Rational, Decimal, Text, JSON, Map and unbounded recursive collections are
**not designed** by these recipes; the rows define the input domain and
validity checks, not an invented Rust or Lean representation. Their catalog
operations remain in the operation status table below, with affected backend
cells marked explicitly.

For each row, the listed identities are those whose operand or result may
touch that Shape. Common `control.if`, `control.case` and `control.let` retain
the catalogued result and arm types and apply to any admitted branch Shape.
Collection operations apply only where their catalog operand family and
constraints admit the specific collection kind and element Shape. Model,
function, temporal, state, protocol and refinement operations apply only at
their catalogued positions. An identity not listed for a row is not silently
lowered for it: exact catalog typing either admits it through that row's
operand/result families or refuses it as ill-typed. `structural.eq/ne` apply
only to catalogued `structural_kind`; projection/member operations preserve
field identity and tuple index.

| Shape | Catalog operation identities / dispatch |
|---|---|
| Boolean | Boolean family identities listed below; shared `control.if/case/let`; catalogued Boolean result positions. |
| Bounded integer | Integer family and numeric conversion identities listed below; shared controls. Declared inclusive range is preserved. |
| Unbounded integer | Same integer and conversion identities. For a fixed-width Rust binding Kani covers the derived representable range and Verus carries the mathematical integer code route. No Rust-binding refusal applies to this case. |
| Rational | All `rational.negate/add/sub/mul/div/eq/ne/lt/le/gt/ge/narrow`; exact numeric conversions; division's nonzero denominator definedness. |
| Decimal | All `decimal.negate/add/sub/mul/div/eq/ne/lt/le/gt/ge`; numeric conversions, including rounding only with its catalogued mode; retain coefficient, scale, rounding and overflow. |
| Float | Width-specific `ieee.float32.*` and `ieee.float64.*` arithmetic, `sqrt`, `fma`, and `negate`; `ieee.numeric_equal/total_order/bit_identical/to_float32/to_float64/to_rational/from_exact`. No ordinary float `eq/ne/lt` family is inferred; NaN, signed zero and selected profile remain exact. |
| Quantity | `quantity.add/sub/negate/mul/div/pow/scale/scale_div/eq/ne/lt/le/gt/ge/convert`, with dimension, unit, scale and result-type constraints. |
| Text | `text.eq/ne/lt/le/gt/ge/size` and `text.to_integer/to_decimal/to_rational/to_float32/to_float64/to_quantity`; selected text profile, normalization, bounds and conversion law remain explicit. |
| String | There is no separate `String` in IR-1767's 26 Shapes. All eight `string.*` identities exist in the checked-package schema, but their mapping to `Text` or another Shape is **not designed**. Never merge `string` and `text` by name or representation. |
| Bytes | `bytes.eq/ne/length/concat`; octet sequence semantics only. |
| JSON | `json_object.eq/ne`; recursive tagged value semantics. A JSON operation absent from the catalog has no lowering. |
| UUID | `uuid.eq/ne`; no ordering or arithmetic. |
| Timestamp | `timestamp.eq/ne`; additional timestamp arithmetic is **not designed** unless and until catalogued. |
| Clock reference | `clock_reference.ref/eq/ne`; clock-place read via the catalogued place operations and FR-829 owner/member rules. A clock identity is not a numeric timestamp. |
| Enum | `enum.eq/ne/lt/le/gt/ge` subject to declared orderedness; exhaustive `control.case` over named tags and payload positions. |
| Option | `option.present/slots/value`; `structural.eq/ne` when the recursive type is admitted; `control.case` preserves absent/present tags. |
| Record | `record.project`; `model.deref` only as the checked owner of a model-object field projection; `structural.eq/ne` when catalogued and admitted. Projection uses field identity and presence. |
| Tuple | `tuple.project`, `collection.index` when its operand is a sequence, and `structural.eq/ne`; preserve exact tuple position. |
| Union | `control.case`, `structural.eq/ne`; inspect exactly the active alternative and its payload. |
| Sequence | `collection.sequence`, `map`, `filter`, `sequence.drop_first`, `flat_map`, `flatten`, `fold`, `reduce`, `count`, `only`, `seq`, typed `sum.*`, `size`, `contains`, `forall`, `exists`, `convert`, `index`; each still requires its catalogued collection-kind and element constraints. |
| Set | `collection.set`, `map`, `filter`, `remove_one`, `flat_map`, `flatten`, `fold`, `reduce`, `count`, `only`, typed `sum.*`, `size`, `contains`, `forall`, `exists`, `convert`; membership is extensional and distinct. |
| Bag | `collection.bag`, `map`, `filter`, `remove_one`, `flat_map`, `flatten`, `fold`, `reduce`, `count`, `only`, typed `sum.*`, `size`, `contains`, `forall`, `exists`, `convert`; multiplicity is preserved. |
| Ordered set | `collection.ordered_set`, `map`, `ordered_set.drop_first`, `filter`, `remove_one`, `flat_map`, `flatten`, `fold`, `reduce`, `count`, `only`, typed `sum.*`, `size`, `contains`, `forall`, `exists`, `convert`; order and uniqueness are both preserved. |
| Map | No catalog entry is treated as a Map value constructor. `collection.map` is map/collect over Sequence, Set, Bag or OrderedSet. Map Shape lookup/iteration/operator lowering is **not designed** here. |
| Reference | `reference.eq/ne/upcast`, `model.deref/navigate/reaches/reaches_field`, subject to exact member and relation constraints; no pointer-address semantics. |
| Population | `model.all_instances/lookup/navigate/reaches/reaches_field/dispatch_call`; collection quantifiers only at catalogued population positions; `function.call` for an exact resolved function reference. |
| Arbitrary nesting | Recursively dispatch the child Shape at every operand/result position through these same rows and catalog entries; preserve tags, positions, bounds, presence and identity. A composite operator must satisfy the catalog's recursive type constraints. |

For exact identity spelling, each suffix below is concatenated literally to
its row's fully qualified `filament.op.<family>` prefix. This is exact finite
enumeration, not a glob: the closed checked-package schema has no additional
identity in these families. The dispatch rows above refer to these exact
identities and the catalog's operand/result constraints, not to family-name
wildcards.

| Family | Exact `OperationIdentity` values |
|---|---|
| Boolean (6 IDs) | `filament.op.boolean.not`, `.and`, `.or`, `.implies`, `.eq`, `.ne` |
| Integer (13 IDs) | `filament.op.integer.negate`, `.add`, `.sub`, `.mul`, `.div`, `.rem`, `.mod`, `.eq`, `.ne`, `.lt`, `.le`, `.gt`, `.ge` |
| Rational (12 IDs) | `filament.op.rational.negate`, `.add`, `.sub`, `.mul`, `.div`, `.eq`, `.ne`, `.lt`, `.le`, `.gt`, `.ge`, `.narrow` |
| Decimal (11 IDs) | `filament.op.decimal.negate`, `.add`, `.sub`, `.mul`, `.div`, `.eq`, `.ne`, `.lt`, `.le`, `.gt`, `.ge` |
| Quantity (15 IDs) | `filament.op.quantity.add`, `.sub`, `.negate`, `.mul`, `.div`, `.pow`, `.scale`, `.scale_div`, `.eq`, `.ne`, `.lt`, `.le`, `.gt`, `.ge`, `.convert` |
| IEEE (21 IDs) | `filament.op.ieee.float32.add`, `.sub`, `.mul`, `.div`, `.sqrt`, `.fma`, `.negate`; `filament.op.ieee.float64.add`, `.sub`, `.mul`, `.div`, `.sqrt`, `.fma`, `.negate`; `filament.op.ieee.numeric_equal`, `.total_order`, `.bit_identical`, `.to_float32`, `.to_float64`, `.to_rational`, `.from_exact` |
| Text (13 IDs) | `filament.op.text.eq`, `.ne`, `.lt`, `.le`, `.gt`, `.ge`, `.size`, `.to_integer`, `.to_decimal`, `.to_rational`, `.to_float32`, `.to_float64`, `.to_quantity` |
| String (8 IDs) | `filament.op.string.eq`, `.ne`, `.to_integer`, `.to_decimal`, `.to_rational`, `.to_float32`, `.to_float64`, `.to_quantity` |
| UUID (2) and timestamp (2) | `filament.op.uuid.eq`, `.ne`; `filament.op.timestamp.eq`, `.ne` |
| Bytes (4) and JSON (2) | `filament.op.bytes.eq`, `.ne`, `.length`, `.concat`; `filament.op.json_object.eq`, `.ne` |
| Enum (6) and structural (2) | `filament.op.enum.eq`, `.ne`, `.lt`, `.le`, `.gt`, `.ge`; `filament.op.structural.eq`, `.ne` |
| Reference (3) and clock (3) | `filament.op.reference.eq`, `.ne`, `.upcast`; `filament.op.clock_reference.ref`, `.eq`, `.ne` |
| Numeric conversion (3) and projection (record 1, tuple 1, collection index 1) | `filament.op.numeric.convert`, `.convert_rounding`, `.narrow`; `filament.op.record.project`, `filament.op.tuple.project`, `filament.op.collection.index` |
| Option (3) and state pre (1) | `filament.op.option.present`, `.slots`, `.value`; `filament.op.state.pre` |
| Controls (3) | `filament.op.control.if`, `.case`, `.let` |
| Collections (29 IDs; `.index` is listed in the projection row) | `filament.op.collection.sequence`, `.set`, `.bag`, `.ordered_set`, `.map`, `.filter`, `.sequence.drop_first`, `.ordered_set.drop_first`, `.remove_one`, `.flat_map`, `.flatten`, `.fold`, `.reduce`, `.count`, `.only`, `.seq`, `.sum.integer`, `.sum.rational`, `.sum.decimal`, `.sum.float32`, `.sum.float64`, `.sum.quantity`, `.sum.carried_quantity`, `.size`, `.contains`, `.forall`, `.exists`, `.convert` |
| Model (7) and function (1) | `filament.op.model.deref`, `.navigate`, `.reaches`, `.reaches_field`, `.lookup`, `.all_instances`, `.dispatch_call`; `filament.op.function.call` |
| Refinement (1) | `filament.op.refinement.history` |
| Temporal (18 IDs) | `filament.op.temporal.clause`, `.holds`, `.aggregate`, `.true`, `.false`, `.not`, `.and`, `.or`, `.implies`, `.eventually`, `.always`, `.once`, `.historically`, `.until`, `.release`, `.since`, `.triggered`, `.fair` |
| Protocol (1), state (2 beyond `state.pre`), claim (1) | `filament.op.protocol.control`, `filament.op.state.transition`, `filament.op.state.clause`, `filament.op.claim.clause` |

In the family table, a dotted suffix is completed only by its immediately
named `filament.op.<family>` prefix in this exact-identity table. Cross-cutting
control and clause identities are not extra per-Shape operators. Every schema
identity is represented once above; applicability is still decided by FR-322's
catalogued operand/result families and constraints. `filament.op.collection.map`
is the catalogued map/collect operation over an admitted Sequence, Set, Bag or
OrderedSet source; its result's element Shape is the checked binder/body type.
It is not the constructor for the separate `Map` Shape. Map Shape lookup and
iteration remain **not designed** in this layer.

#### Exact operation identity × applicable Shape × backend status

Every exact identity in the preceding closed list occurs in one row below.
The schema currently contains 195 identities; the family counts in the
preceding list sum to 195.
For each ID, the operand order, rest position, result type, law, mode, member
and constraints are the FR-322 catalog row for that identity; do not infer a
signature from its spelling. Shape-family names below mean FR-322's admitted
family group at each operand/result position. Template status is design status,
not implementation/qualification status. `specified` means the shared term
template is defined; a rule's K/V/L route and result still come from the
26×17 table. `not designed` is a specific gap, not a refusal.

| Exact operation IDs (all exact suffixes are in the preceding table) | Admitted Shape families and result selection | Common harness template | Kani | Verus | Lean |
|---|---|---|---|---|---|
| All six `filament.op.boolean.*` IDs | Boolean operand/result family per catalog | Ordered scalar term, then RuleKind goal | Specified | Specified | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| 10 integer IDs except `div/rem/mod` | Integer positions; integer or Boolean result per exact catalog row | Checked integer expression with representation and intermediate-range checks | Specified; fixed Rust binding's representable range | Specified; mathematical obligation with Rust representation bridge | FR-838 export proposition and existing checked-import design; Layer I implements exhaustive coverage |
| `filament.op.integer.div`, `.rem`, `.mod` (3 IDs) | Integer operand positions and integer result, with law selector as cataloged | Law-specific division/remainder/modulo with definedness and range obligations; [FR-147](../expressions/FR-147-evaluate-integer-division-domains.md) defines selected laws and zero/domain checks | **Not designed: integer.div/rem/mod lowering** | **Not designed: integer.div/rem/mod lowering** | FR-838 export proposition and existing checked-import design; Layer I implements exhaustive coverage |
| All 12 `filament.op.rational.*` IDs | Integer/rational positions; rational or Boolean result per catalog | Exact rational term, denominator definedness, narrowing | Rational concrete encoding **not designed** | Rational concrete encoding **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| All 11 `filament.op.decimal.*` IDs | Decimal positions; decimal or Boolean result per catalog | Coefficient/scale term with declared rounding and overflow | Decimal concrete encoding **not designed** | Decimal concrete encoding **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| All 15 `filament.op.quantity.*` IDs | Quantity plus catalogued exact numeric positions; unit-compatible result | Dimension/unit checked term with exact scale | Quantity Rust encoding **not designed** | Quantity representation bridge **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| Both width-specific IEEE groups and all shared `filament.op.ieee.*` IDs | IEEE32/IEEE64 positions; exact catalog conversion/result family | Bit-accurate IEEE term; distinct numeric-equal/total-order/bit-identical operations | Width-specific emitter **not designed** | Width-specific representation proof **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| All 13 `filament.op.text.*` IDs | Text positions; text/Boolean/numeric/quantity result per catalog | Unicode-profile-aware compare, size or conversion | Unicode/UTF-8 representation template **not designed** | Unicode representation bridge **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| All eight `filament.op.string.*` IDs | **No applicable Shape**: FR-322 family `string` is distinct from `text`; IR-1767 has no String Shape | None until Shape mapping is designed | **Not designed: every string ID × Shape** | **Not designed: every string ID × Shape** | **Not designed: every string ID × Shape** |
| Four `filament.op.bytes.*` IDs | Bytes operands; Bytes/Boolean/length result per catalog | Octet sequence term | Bytes Rust encoding **not designed** | Bytes representation bridge **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| Both `filament.op.json_object.*` IDs | JSON operands; Boolean result | Recursive tagged JSON compare | Recursive JSON template **not designed** | Recursive JSON template **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| UUID and timestamp equality IDs | UUID or timestamp operands; Boolean result | Exact value equality | Concrete Rust correspondence **not designed** | Concrete representation correspondence **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| All six `filament.op.enum.*` IDs | Enum/ordered-enum operands; enum/Boolean result per catalog | Tag/payload operation; ordering only if declared | Tag/discriminant proof template **not designed** | Tag/payload representation template **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| Both `filament.op.structural.*` IDs | Same admitted structural Shape on both operands; Boolean result | Recursive equality preserving tag, position and presence | Recursive equality template **not designed** | Recursive equality template **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| Reference and clock-reference IDs | Reference/clock-place operands, type argument and result exactly per catalog | Logical identity/upcast/place resolution; no address comparison | Concrete identity/layout adapter **not designed** | Concrete identity/layout adapter **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| `filament.op.numeric.convert`, `.convert_rounding`, `.narrow` IDs | Exact catalog source/target family and type argument; declared result family | Checked conversion/narrowing with result-range obligation | Conversion-specific dependency/template **not designed** | Conversion-specific representation proof **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| Record, tuple projection and `collection.index` IDs | Record field, tuple index or sequence index; selected field/element result | Identity-preserving projection | Rust field/index binding **not designed** | Field/index representation proof **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| All `filament.op.option.*` IDs | Option or catalogued clock-place operands; Boolean/count/payload result | Tagged presence/slot/value projection | Rust Option layout proof **not designed** | Option representation proof **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| All three `filament.op.control.*` IDs | Catalogued Boolean condition, scrutinee, arm/binder and result Shapes | Ordered tree, short circuit, lexical shadowing and exhaustive case | Specified | Specified | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| 28 `filament.op.collection.*` IDs except `.index` | Exact catalog collection kind, binder and result family; `map` only Sequence/Set/Bag/OrderedSet source | One bounded collection term over common Shape; preserve order/multiplicity | Full per-operator emitter **not designed** | Full per-operator encoding/induction **not designed** | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| Seven `filament.op.model.*` IDs | Population/reference/function/model-object positions per exact catalog row; reachability operands are relation/member identities | InputsOnly uses model query evaluator; graph/reachability meaning is in [FR-010](../foundation/FR-010-evaluate-exact-reachability.md) and [FR-043](../foundation/FR-043-evaluate-finite-graph-relations.md); Invoke code requires operation-specific traversal/binding | Code-bound model operation templates **not designed**, including `.reaches` and `.reaches_field` traversal | Code-bound model operation templates **not designed**, including `.reaches` and `.reaches_field` traversal | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| `filament.op.function.call` (1 ID) | Exact function reference, ordered arguments and catalogued result type | `InputsOnly` evaluates the checked model function body without Rust; `Invoke` calls the exact resolved Rust callee and uses a checked contract only after its premise is proved ([FR-196](FR-196-generate-kani-contracts.md), [FR-350](FR-350-emit-verus-contracts.md)) | `InputsOnly` checked-model-body lowering **not designed**; `Invoke` direct-call template specified under exact C binding | `InputsOnly` checked-model-body lowering **not designed**; `Invoke` direct-call/body-or-verified-contract template specified under exact C binding | FR-838 model export plus existing checked-import design; Layer I owns exhaustive implementation |
| State, claim, temporal IDs | Catalogued state/clause/temporal positions | Rule-specific state term or one IR-1771 transition product | Ordinary one-step route by matrix; multi-step/monitor `Falsified`/`BoundReached` only | Safety/invariant only for temporal/fairness/state graph | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |
| Protocol and refinement IDs | Catalogued role/member/history families | Prepared role transition or abstract/concrete relation | Finite operation contract; deeper product bounded-only | Protocol role route specified; universal refinement as routed | FR-838 export plus existing checked-import design; Layer I owns exhaustive implementation |

This table makes concrete operator gaps visible. In particular, Map Shape
lookup/iteration is not a catalogued operation mapping; `string.*` cannot be
assigned to Text; and the backend encodings named **not designed** above are
still required work for any FR-838 route that selects them. No blanket
backend refusal follows from these statuses.

Catalog operations not forming ordinary value terms are also covered: `state.pre`,
`state.transition`, `state.clause`, `claim.clause`, `temporal.clause/holds/
aggregate/true/false/not/and/or/implies/eventually/always/once/historically/
until/release/since/triggered/fair`, `protocol.control`, `refinement.history`,
and `function.call`. They lower only in the rule/member positions their
catalog entries permit. Existence of these operation identities does not
define their code or model proof templates. In particular, Map Shape
lookup/iteration, nonlisted timestamp arithmetic and `string.*` Shape
mapping are **not designed**. Specific operation/Shape/backend gaps are
listed below, not hidden behind a blanket status. A gap cannot be implemented
as a family-specific route or silently treated as an allowed refusal.

**Accepted-ruling reconciliation.** The existing FR-838 26×17 route matrix
stands. Its unbounded-integer row, temporal/fairness/state-graph limits,
Protocol Verus route and result vocabulary are already stated in the tables
above and below; this paragraph records the accepted 2026-12-27 ruling and
does not add another route. `no Rust binding` applies only when no binding
exists. The
inherited KG-1..KG-4 sentence below is corrected to KG-1..KG-3, matching
FR-839 AC-9. Temporal/fairness/state-graph remain Kani `Falsified`/
`BoundReached` only, Verus remains safety/invariant-only there, and Protocol
has the Verus role-operation route. The terminal names remain FR-838's
`Proved`, `Refuted`, `Inconclusive`, `Bounded`, and `BoundReached`; the
Layer-E product's `Falsified` is its replayed violation evidence, not a new
settlement authority or result route.

#### Shared preparation and backend harnesses

The shared prepared-member sum has two forms. `InputsOnly` names an exact
checked occurrence, typed values, ordered arguments and the model evaluator;
it is used for model/value/definedness and precondition-definedness questions
that do not invoke Rust. It does not require a Rust function or abstraction
relation. `Invoke` additionally binds the exact resolved Rust crate, module,
function/method identity, receiver, ordered arguments, return type,
field/read/write set, immutable source snapshot, and an abstraction relation
where the code/model claim requires one. It carries each position's domain,
intermediate/result range, representation, production definition, refusal
semantics, emitted-template identity, proof dependencies and controls. A
missing binding is a refusal only for `Invoke`, and only if it is actually
absent. Resolve all required members once, freeze that inventory and use it
for `fsl generate`, `fsl prove`, execution and replay. No second source/package
selector or live recapture is allowed. Lean's model-only route is independent
of both Rust subject forms.

Kani `InputsOnly` harnesses generate inputs and assert the model/value rule
without a Rust call or abstraction relation. Kani `Invoke` harnesses create
symbolic values in the exact Rust representation,
constrain them only by declared finite domains and proved representation
facts, preserve the shared ordered operation tree and call the selected
function exactly once for implementation outcomes. Assertions separately
check expression definedness, value agreement, precondition, result,
postcondition, frame and invariant claims as applicable. Invocation premises
such as an effective precondition may be assumed only in the invocation
member whose own truth obligation is accounted for; they do not disappear
from the job. Short-circuit and branch control do not evaluate a skipped
branch; `let` binding scope and shadowing and `case` tag/payload order are
preserved. Required covers must be reached; empty premises, incomplete checks
or incomplete unwind are inconclusive. Every generated assertion maps to its
source occurrence and property identity. Finite bounds, collection/population
capacity, recursion and loop/unwind limits, and temporal horizon are explicit
and appear in the result. No finite bound is called an unbounded proof.

Verus `InputsOnly` checks model/value obligations without a Rust subject;
Verus `Invoke` consumes the same prepared member, domains and operation identities
as Kani and binds the exact function body.
Its requires/ensures and proof blocks state representation, definedness,
precondition, postcondition, frame, and invariant obligations without
weakening the goal. Loop invariants have initialization and preservation
proofs. A helper's body is checked unless a proved contract is used after the
caller proves its precondition. Machine integer overflow, division, and casts
follow Rust semantics. A mathematical unbounded integer claim needs a checked
abstraction relation; a fixed-width implementation claim remains bounded by
the concrete representation. Verus proves a universal code obligation only
when all its obligations discharge; an unproved goal is inconclusive unless a
candidate counterexample is replayed.

Lean exports the model proposition produced from that same Shape, typed rule,
catalog operations and occurrence. It does not receive or certify the Rust
body. Keep the existing confined checked import: exact generated proposition
and theorem identity, allowed axiom closure, no `sorry` or unsafe shortcut,
matching Lean and checker versions. Checked theorem evidence can settle a
model theorem; checked counterexample/bounded results use FR-838's model
vocabulary. A finite search does not prove an unbounded theorem. Layer I owns
all 442 Lean cells, including missing export targets and refuted/bounded
checked paths; absence of a current target is work owed, not a backend refusal.

#### Rules, transitions, replay and settlement

For each of the 26 Shapes, each RuleKind below composes with that Shape's
meaning and catalog dispatch above; each tool cell then uses the FR-838 route
matrix. The following table makes the generator/assertion behavior explicit
for every rule column and every row of the matrix:

| RuleKind | `InputsOnly` (no Rust call or abstraction relation) | `Invoke` (exact Rust binding; relation when required) |
|---|---|---|
| Value | Evaluate the exact model term on its declared inputs; assert definedness and value-validity separately. Return model result only. | Compare actual bound value/result with model evaluation on identical inputs; assert the original value rule and retain the actual observation. |
| Definedness | Assume only stated premises; assert every reached subexpression defined, preserving short circuit. | Also use exact function reads/outcomes where selected; assert code-observed expression is defined under its entry premises. Undefinedness is refutable only at reached site. |
| Precondition | Assume declared types/domains and permitted invariant premises; assert clause is defined for all admitted inputs. A defined false clause is valid. | Separately establish definedness, then use effective precondition as an invocation premise only for the dependent operation contract; never count that premise as proved by assuming it. |
| Postcondition | Check clause definedness under its model premises; no implementation result exists. | Assume valid pre-state and effective precondition after their obligations are accounted for; call exact function once; assert defined, true postcondition over actual return and post-state. |
| Frame | No Rust effect is observed; model evaluation can check frame clause definedness only. | Snapshot declared abstract locations, invoke once, assert every location outside checked write frame unchanged. |
| Invariant initial | Generate admitted initial model states; assert invariant is defined and true. | For a bound initializer, observe actual initial state and assert invariant; relation required if interpreting code state as model state. |
| Invariant preserved | Check model operation transition and all declared outcomes against invariant. | For every bound operation/outcome, assume valid entry state and effective precondition, invoke actual code, assert invariant over actual post-state. Account for all operation members. |
| State constraint | Assert at selected model state/transition locus; add as premise only for the explicitly selected obligation. | Same selected locus on actual bound state/transition; do not constrain another proof member. |
| Function/contract | Evaluate checked model function/contract; assert definedness and its declared result property. | Bind exact callee/body, check precondition, execute body unless a proved contract is used after caller proves its premise; assert result, postcondition and frame. |
| Temporal | Build model trace/automaton product for selected profile; Lean checks theorem and finite model search is Bounded/Refuted as defined. | Use common monitor product over bound code transitions. Multi-step Kani returns `Falsified`/`BoundReached` only; Verus may prove separate safety/induction obligation. |
| Fairness | Check the model fairness clause/lasso using whole/each granularity; no finite clean prefix proves fairness. | Bind enabled/taken transitions and scheduler premise; Kani may replay violating lasso or return `BoundReached`; Verus fairness/liveness remains **not designed**. |
| State graph | Explore exact model initial states/transitions for possible, always-possible and unique-path separately. | Bind transition implementation and state mapping; bounded product returns only `Falsified`/`BoundReached`; Verus only separate safety/invariant. |
| Two-run | Generate independent model state/argument lanes; assert relation on model outcomes. Unsatisfiable premises are inconclusive. | Invoke each exact bound function once in isolated state lanes; assert relation over actual returns/post-states. One-transition finite exhaustive item may Prove; deeper product only `Falsified`/`BoundReached`. |
| Step relation | Evaluate model step relation over its declared tuple and selected relation semantics. | Invoke each independently bound participant once, assert relation over actual tuple. Keep code hyperproperty distinct from model/code simulation and apply Two-run result limits. |
| Timing | Evaluate named FR-252 variant with FR-255 clock/interval bindings. Logical time is not physical latency/WCET. | Observe bound clock/tick/monitor events and assert exact timing contract. KG-1..3 use common monitor agreement plus Verus arithmetic and Lean model theorem routes. |
| Protocol | Check checked model role/transition and its contract. | Bind each role to exact Rust operation, effective precondition, return and frame; assert implementation transition. Model proof is separate. |
| Refinement | Check model relation and abstract/concrete transition mapping. | Require initial abstraction and bound implementation transitions against abstract step/stutter/frame. Kani traces are bounded; universal code simulation requires Verus discharge and FR-488 premises. |

IR-1771 owns one multi-step product: prepared members/shapes, monitor state,
symbolic operation choice and explicit positive `k`. It carries TP-1..4,
weak/strong fairness lassos, possible/always-possible/unique-path, independent
two-call lanes and KG-1..3 timing. Multi-step and monitor products alone are
limited to Kani `Falsified` or `BoundReached`; one-transition finite
operation-contract items retain FR-838-AC-11's exhaustive result. Counterexample
traces preserve ordered states, operations, arguments, results, post-states,
time/event positions and property locus required to replay. A violating Kani
trace is replayed against the retained source snapshot and the original FSL
rule is reevaluated. A mismatch is inconclusive. Generation itself launches
no proof and returns no verdict.

One run owner retains source/package identity, budget, generated artifacts,
reports and replay state. It validates exact tool, target, member and property
reports before settlement. Only the existing FSL settlement authority publishes
one terminal result. Refuted code requires a named failed property and a
reproduced violation. Missing declaration/binding/user bound or missing
backend meaning may produce the specific typed refusal allowed by this
standard. Incomplete covers, vacuity, stale or malformed reports, unproved
Verus goals, non-reproducing replay and resource stops are inconclusive with
their cause. No partial result, sibling, or family renderer can override that
terminal record.

Every proof shares one monotonic 300-second deadline and 16,000,000,000-byte
ceiling across preparation, generation/build, all members, solver descendants,
counterexample search, replay, evidence checking and teardown; caller/parent
limits may lower it. Bound output, disk, steps, solver work and unwind
separately. Enforce descendant containment before launch. An over-limit run is
inconclusive with measured usage, not a semantic refusal and not permission to
weaken the claim.

#### Qualification and explicit design gaps

For every operation/Shape intersection that the catalog admits, qualification
binds the exact identity and law; positional input domains; intermediate and
result bounds; representation; refusal semantics; production definition;
emitted template; proof dependencies and versions; and healthy plus
discriminating negative controls. Controls include swapped positions, wrong
identity/law, incorrect intermediate/range, representation change, bad
branch, missing premise, wrong body, stale dependency and report mutation
where applicable. Cost measurements remain separate. A missing/stale row
disables qualification. A new catalog entry cannot inherit qualification by
name or family.

The following are explicitly **not designed** and are not silently approximated:
the full map operation/iteration lowering beyond catalogued admitted entries;
operator families absent from the current checked-operation catalog; automatic
finite bounds for unbounded collection/population domains; Kani proof of
unbounded temporal, fairness or state-graph claims; Verus proof of fairness or
unbounded temporal liveness; physical WCET from logical time; and any specific
Shape/operator/backend template not given above or in its normative catalog
definition. Where FR-838 routes a cell to a backend, a missing template is
unimplemented design work, not a backend-lacks-meaning refusal. A refusal is
allowed only for required user bound, absent Rust binding, measured limit
excess, or backend lacking the meaning with the other route covering it or the
gap recorded.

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

The layer-5 `TemporalTrace` evaluator is the semantic authority for temporal
properties. The `fsl-eval::automaton` property-automaton construction is the
monitor source; Kani checks bounded agreement against `TemporalTrace`. The
`tl-mltl` adapter is a lowering/cross-evaluation adapter and is not normative
monitor semantics. Hyperproperty model semantics, including product successors,
property automata, and fairness, belong to FSL `fsl-eval`; exploration belongs
to `fsl-analyze`; replay, settlement, and certificates belong to `fsl-replay`.
Codegen translates checked claims and does not own hyperproperty semantics.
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
FR-252/FR-255 bindings. The KG-1..KG-3 monitor agreement obligations compare emitted monitor
behavior with the `TemporalTrace` authority within that finite horizon.
Logical ticks do not prove elapsed wall-clock time, execution latency, or WCET.
Those claims require separately measured evidence and remain inconclusive as
proofs about code when the measurement is absent.

### Protocol-role and refinement examples

A code-bound protocol-role claim for a payment role SHALL identify the named
Rust `authorize` operation, the protocol transition from `pending` to
`authorized`, the entry predicate `amount > 0`, the returned authorization
token, and the frame that leaves unrelated transactions unchanged. A concrete
finite fixture with balance `0..=7` and amount `1..=3` has 24 admitted
balance/amount pairs; Kani's exhaustive result is limited to those 24 pairs,
and a reproduced bad token or frame change refutes the role binding. Verus can
prove the universally quantified operation contract when its range and frame
obligations discharge. A protocol model theorem is checked by Lean through the
checked import and is not evidence that the Rust operation implements the role.

A code-bound refinement claim for a bounded queue SHALL identify the concrete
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

These are concrete bounded examples, not measurements of an implementation.
The current specification evidence contains no named bound Rust `authorize`,
`enqueue`, or `dequeue` source snapshot and no captured Kani/Verus run for these
fixtures. Therefore the measured-example decision is not yet evidenced.
**FR-838-AC-9 is unmet and planned for layers D/E.** The measured run records
are later acceptance evidence tracked by IR-1774 and do not gate layer B. Each
record must name the source snapshot and bound functions, exact value encodings
and admitted input/transition counts, tool and version, result and replay
outcome, elapsed seconds, and peak bytes. Until the records are produced on a
proof-capable host, the examples decide the required meaning and scope but make
no empirical performance or implementation-correctness claim.

## Acceptance Criteria

| ID | Criteria | Verification |
|---|---|---|
| FR-838-AC-1 | The shape table contains all 26 named shapes and the rule table contains all 17 rule kinds, with separate bounded/unbounded integer, invariant initial/preserved, two-run/step relation, and protocol/refinement entries. | Inspection |
| FR-838-AC-2 | The route matrix has exactly 26 shape rows and 17 rule columns, and every cell selects a route and inherits explicit meaning from its row and column without a blank, wildcard, or “design first” cell. | Analysis |
| FR-838-AC-3 | Every matrix route states the code/model boundary and result limit: finite Kani coverage is not unbounded proof, Kani temporal/fairness/state-graph claims including TP-1..4 and SG-1..3 are bounded-refutation-only, Verus results require every obligation discharged, and Lean checks only checked-import model theorems. | Inspection |
| FR-838-AC-4 | A fixed-width Rust integer binding to an unbounded mathematical integer reports and proves only its representable range; no finite range is reported as an unbounded code proof. | Analysis |
| FR-838-AC-5 | Initial invariant checks remain distinct from preservation; preservation covers every operation and outcome; state constraints are premises only for an explicitly admitted selected obligation; call replacement requires a proved contract and caller proof of its precondition. | Inspection |
| FR-838-AC-6 | Bytes retain octet semantics and JSON retains recursive tagged JSON semantics; neither is silently converted to the other. | Inspection |
| FR-838-AC-7 | The monitor source is `fsl-eval::automaton`, temporal semantic authority is `TemporalTrace`, and `tl-mltl` is not named as normative monitor semantics; hyperproperty model ownership is assigned to FSL as stated. | Inspection |
| FR-838-AC-8 | Timing uses `TimingObligation`, FR-252 clock binding and FR-255 interval semantics; logical time is not claimed to prove physical elapsed time or WCET without measured evidence. | Inspection |
| FR-838-AC-9 | Both the protocol-role and refinement fixtures have source-bound measured run records naming bound functions, source snapshot, exact encodings, admitted input/transition counts, tool/version, result/replay outcome, elapsed seconds, and peak bytes. Status: unmet (planned for layers D/E); these are later acceptance records tracked by IR-1774, not a blocker for layer B. | Inspection |
| FR-838-AC-10 | The 300-second and 16,000,000,000-byte proof-wide ceilings include descendants; typed refusal is limited to the four named conditions and receives no proof credit. | Inspection |
| FR-838-AC-11 | A finite two-run or step-relation code item may settle Kani `Proved` only after exhaustive checking of the full finite product; it settles `Refuted` only with replay, and vacuous or incomplete checking is inconclusive. The result is distinct from model/code refinement simulation and from temporal/fairness/state-graph `BoundReached`. | Inspection |

## Dependencies

- **Upstream**: [FR-196](./FR-196-generate-kani-contracts.md) finite Kani code claims; [FR-350](./FR-350-emit-verus-contracts.md) Verus code obligations; [FR-353](./FR-353-declare-abstraction-relation.md) code/model relation; [FR-488](./FR-488-attach-a-temporal-guarantee-to-implementation-rust.md) temporal transfer premises.
- **Related**: IR-1665 / IR-1767 shared Shape and Encoding meaning; FR-252 clock binding; FR-290 capability negotiation; FR-331 evidence settlement.
