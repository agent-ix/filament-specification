---
id: ADR-005
title: "Lower checked proof obligations once for Kani, Verus and Lean"
type: ADR
status: proposed
relationships:
  - target: ix://agent-ix/filament-specification/FR-838
    type: realizes_requirement
  - target: ix://agent-ix/filament-specification/FR-840
    type: realizes_requirement
  - target: ix://agent-ix/filament-specification/FR-841
    type: realizes_requirement
  - target: ix://agent-ix/filament-specification/FR-196
    type: depends_on
  - target: ix://agent-ix/filament-contract-ir/FR-036
    type: depends_on
  - target: ix://agent-ix/filament-contract-codegen/FR-003
    type: depends_on
---
# ADR-005: Lower checked proof obligations once for Kani, Verus and Lean

## Status

Proposed. The decision covers generation, verification and confirmation of checked obligations.

## Context

Contract IR and Codegen both described harness generation. A caller could obtain a result for a generated oracle without checking the selected Rust function. Independent domain derivation also lets the proof and the replay disagree about the same input.

## Decision

FSL owns the checked subject, its meaning and settlement. Contract IR exposes typed evidence and shared containment. Codegen alone emits the executable Kani and Verus artifacts. FSL exports the Lean model target from the same proof program. Driver coordinates execution and returns observations. [FR-840](../functional/ir-proof/FR-840-lower-checked-proof-programs.md) defines the shared program and [FR-841](../functional/ir-proof/FR-841-confirm-proof-evidence.md) defines acceptance of evidence.

### 1. What is being proved

Take the checked occurrence, its full admitted environment and the requested extent as inputs. Construct one ordered proof program. A Rust claim quantifies over **all concrete inputs in the binding relation**, even when several have the same image. A model claim quantifies over the checked model. No implication from one to the other is built into a renderer. Only the correspondence rule in §7 can transfer a guarantee. No implementation results are claimed here.

Source key for citations throughout, all paths relative to the indicated origin/main tree. S = filament-specification 1f7bcbd8, I = filament-contract-ir 94719a796, C = filament-contract-codegen 5d33b893, F = filament-spec-language f7dc709109, X = filament-exact 26277ba, D = filament-driver d9b58868. Catalog = filament-verification-contracts 29389d63, contracts/checked-operation-catalog-v1.json, pinned by I Cargo.toml and read by I crates/filament-contract-model/src/checked_package/v2/operation_catalog.rs. V2 below abbreviates that I source directory. S requirements use their unique FR numbers. Read S spec/functional/ir-proof FR-838 (meaning and limits), FR-839 (product), FR-485 (occurrences), FR-196/350 (code), FR-353 (relation), FR-488 (transfer) together. FR-838 wins for meaning.

**Decision procedure.** FSL admits the request, solves capability and occurrence identity before specializing a term. Preserve an explicit provider or return its precise disposition. In automatic selection choose checked Lean export/import for a model theorem, Kani for finite executable coverage including trace search, Verus for universal Rust obligations, loops without finite completeness bounds, unbounded structures and arithmetic for which the matching Kani row lacks evidence or exceeds measured limits. For fractions, floats, wide division and mathematical integers check actual law and domain containment before selecting. If both code proofs qualify, prefer exhaustive Kani for finite jobs within its measured envelope, Verus otherwise. An unmeasured finite encoding can run under containment. Keep rejected candidates and reasons. Compare providers through distinct request indices selecting one backend each. Within an item all checks share one budget. No relabeling of a failed attempt, solver substitution on timeout, or theorem about a different domain. An explicitly restricted search gets its own stated scope. A successful search inside a universal request cannot discharge it.

FR-838's K/V/L are methods for the corresponding subjects. A model-only theorem cannot inspect executable Rust. A bounded execution cannot quantify over arbitrary histories. An inductive state predicate alone cannot decide which scheduler runs forever. These impossibilities and the substitutions **of method only for equal claims** apply across the matrix. Apply the same selection and evidence rules at negotiation, export, import and final settlement. Keep bounded-only registrations legal. Preserve the FR-485 distinction between an authored invariant item with two member kinds, a generated operation-contract with no requirement_items row, and the model item on the same node.

### 2. Owners, data flow and replacement boundaries

Keep dependency arrows acyclic. C crates/core/Cargo.toml already depends on F. Put the pure shared representation and lowering in a leaf **F fsl-proof-ir** depending only on I model, X, canonical and the catalog. C core re-exports those exact types and owns physical Rust planning and qualification. This moves the proposed Shape definition below both consumers so F export needs no C dependency. F package-read supplies a sealed projection through the leaf's typed input records. A projection carries checked borrows and validated indexes, never a second graph. Semantic callbacks needing F eval are supplied by F above the leaf. No runtime plugins can introduce new meanings.

```rust
// Structural sketches throughout omit imports, generated field lists and diagnostic plumbing.
enum Extent { Finite { lo: Integer, hi: Integer }, Mathematical }
enum Shape {
    Bool, Scalar(ScalarLaw), Tag(DeclId), Product(Box<[Field]>),
    Sum(Box<[Arm]>), Seq { elem: Id, size: Size, order: Order },
    Map { key: Id, val: Id, size: Size }, Ref(PopId),
    Population { object: Id, cap: Size, key: PopId },
}
enum Order { Sequence, Set, Bag, OrderedSet }
enum Presence { Required, Optional, Nullable, OptionalNullable }
struct Site { occurrence: Occ, phase: Phase, lane: u32, path: PathId,
              shape: Id, representation: ReprId, domain: DomainId }
enum Phase { Entry, Current, Result }
enum Invocation<'a> { InputsOnly, Call(&'a UserSourceSnapshot, Resolved<'a>) }
struct PreparedMember<'a> { job: ProofJob<'a>, invocation: Invocation<'a>,
    reads: Box<[Site]>, program: ProgramId, effects: EffectSet }
enum Encoding<'a> { Exact, Qualified(&'a AgreementRow) }
enum Eval<T> { Val(T, Observations), Undefined(SiteId, Cause),
    Refused(SiteId, Cause), Incomplete(SiteId, Cause), Stop(StopRecord) }
trait Emit {
    type Out;
    fn emit(&mut self, checked: &Program, plan: &Material) -> Result<Self::Out, Diagnostic>;
}
```

* F fsl-package-read/src/proof.rs owns ProofJob<'a> borrowing private Selected {package closure, original requirement or generated origin, claim, obligation, occurrence, target, required members, links, settings}. Target projects Value, Definedness, Post, Frame, Invariant and **all** remaining §6 kinds from the checked subject. A generated initial row has ordinal 0, step i has i+1. No synthetic requirement, detached public constructor or new job ID. Resolve aliases to declarations but retain paths, import instance, source maps, argument positions including names, checked leaves and modes. Reject a link swapped between packages before code generation. I V2/typed_terms.rs:42–108, 735–869, 2386 onward and C core/src/core/ir/original_encoding.rs define the retained material. Extend I projections where identity is currently text-only.
* F fsl-proof-ir/src/{shape,visit,law,term,rule,product}.rs interns Shape nodes by resolved declaration plus instantiation, retains positional constraints separately, builds a typed block graph with parameters and single assignments. Program includes shapes, sites, expression blocks, premises, cover points, invocation slots, effect comparisons, goals, evidence dependencies and bounds. Instruction set = Const, Read, Construct, Select, Apply(LawId), Branch, Switch, Iterate, Call, Observe, Require, Cover, Assert, Return. Regions carry ordered child blocks, binder slots and exit status. Type-check join arities, dominance, effect ordering, phase availability, completeness of alternatives and size arithmetic before sealing. Product is a loop region of this program.
* One exhaustive ValueType → Shape match, one Shape → ordered enter/field/arm/element/key/exit walk, one CheckedTerm match, one closed catalog Law match, one RuleKind match, one instruction match per syntax emitter. Derive closed Law names from the pinned published catalog at Rust build time, require bijection with the semantic table in §5. A new type mapping to existing shapes needs one projection arm. A new primitive requires a walk case and compiler-enforced semantic coverage. No wildcard, string fallback or family recognizer. Walk events drive validate/draw, build, view, encode/decode, and comparison/key operations. Emitters print typed operations and proof obligations, never inspect source types to derive domains. Diagnostics carry original and innermost loci.
* C crates/rule-function/src/{lib,prepare,relation}.rs retains resolve, resolve_in_crate and preservation, C user-source owns immutable inputs. C core/src/core/{layout,agreement}.rs selects representations from §3 and §10. Move neutral C kani-gen/src/kani/generate/checked_rule.rs logic to prepare. Replace that directory's record.rs, enum_scalar.rs, float_scalar.rs, scalar.rs and scalar/, collection.rs and collection/, graph.rs, clause/{value,union,division}.rs, lower/{bounded_kani_profile,finite_reference_graphs}.rs, shadow.rs and shadow/, render/{shadow,collection_operation}.rs and render/collection_operation/ with the shared walk and instruction printer. Retain clause/link, invariant, preservation, constrained and frame source joins only as checked inputs. Retire proof_table and agreement duplicates in favor of the row registry. Move corpus and shadow mutation oracles to tests. Replace C verus-gen/src/lower.rs Rule/Projection and lib.rs one-field dispatcher, narrow target.rs splice and family refusals. F fsl-export/src/lower.rs Kind and kind_of cease to select Lean semantics, lower/lean.rs prints the shared graph. Preserve unrelated TLA behavior.
* D src/{drive,provider,registry,execute,handoff,outcome,limits}.rs coordinates §9. Remove scalar substitution in drive/generate_callback.rs and standalone terminal/replay decisions in frame_replay.rs. C routed, kani-run, verus-run, function-runner and replay retain adapters, version checks, bounded parsers and execution helpers. F fsl-replay-base/src/proof_result.rs:148 and F replay own the extended basis and single result reader. I crates/process-runner/src/{proof,memory,launch,scope_gate,managed}.rs owns containment. Retire work counters and charges throughout these proof paths. Keep size, storage, output, search, solver, deadline and cancellation limits.

### 3. Value algebra and physical realization

Each row specifies the K draw and decode, the V ghost view and the L model type. Generate the inverse Rust construction from the same field list and binding (§4). V requires valid inputs and proves view validity at exits. L quantifies over values satisfying the same predicate, using a subtype or an explicit hypothesis. Structural predicates are definitions expanded by induction, never unproved axioms. K takes independent fixed-width words in site order, guards **input membership only**, and uses checked operations on active slots. A finite interval uses an unsigned offset with ceil(log2(cardinality)) bits, singleton constant, reject spare offsets, wide intervals use little-endian limbs. Counts and offsets are computed in mathematical integers before conversion to target widths. Spare bits and inactive slots have a unique zero encoding, never interpreted as active data. Record every choice including identities, alias pattern and nondeterministic outcomes.

|S|FSL and representation law including validity|Kani finite material|Verus view and proof|Lean data and proof|
|---|---|---|---|---|
|01|Boolean, true or false|bool|bool, split|Bool, cases|
|02|Int inclusive lo..hi|offset, widened signed operations|int, range inequalities|Int with interval proof|
|03|Integer, no intrinsic fence|full bound Rust range or stated finite exponent/limb bound|int, signed limb fold and sign normalization induction|Int, integer induction|
|04|Rational reduced n/d, d positive, gcd=1, zero 0/1, both ranges|pair with gcd check or rank of complete canonical pairs|two int fields, divisibility and cross products|Q of Int and positive Nat, reduced predicate|
|05|Decimal coefficient, scale in declared range, mode and recorded loss, compare value by scaling|two bounded words or limbs|int × nat, powers-of-ten lemma|Int × Nat with Q projection|
|06|Float32 and Float64 including every signed zero, infinity and NaN bit|u32/u64 bits and from_bits for real ABI|word and decoded class, bit lemmas|width-indexed bits, inductive class, rounding theorem|
|07|Quantity exact magnitude with unit, CarriedQuantity preserves carrier identity and value, BoundedQuantity adds inclusive limits|child draw and fixed unit or checked unit tag|carrier view and dimension vector, conversion lemma|carrier × unit witness with exact Q scale|
|08|Text bounded scalar sequence with input and retained profile, String unbounded raw scalars|len + u32 scalars excluding surrogate range and >10ffff, encode UTF-8|Seq<int> with scalar, normalization and length invariants|List Nat, scalar and profile proofs|
|09|Bytes native octets|len and [u8;N]|Seq<u8>, prefix induction|List UInt8, list induction|
|10|JsonObject any JCS value, including top-level primitives|tagged arena with child ranges, budgets below|recursive view with node-count measure|inductive J with well-formedness recursion|
|11|Uuid 128-bit identity and any declared variant/version constraints|16 octets in canonical order|Seq<u8> length 16, mask|pair of bounded Nat words|
|12|Timestamp signed POSIX epoch nanoseconds, checked precision|i128, widened differences|int signed range|Int and tick scale|
|13|ClockReference universe and canonical place/v2 identity, including slot path and epoch binding|rank of declared place tuple or full bounded tuple|structural tuple and injectivity proof|product of identity components|
|14|Enum declared member, ordered only by declared rank when ordered|in-range ordinal and explicit Rust match|datatype and rank inverse|inductive constructors, rank by cases|
|15|Option None or Some(child)|tag and guarded payload|Option view, split|Option, cases|
|16|Record declaration, concrete descendant, ordered named fields|product, presence tags|struct with projection lemmas|structure and field extensionality|
|17|Tuple declared positions|product in position order|tuple and projections|product and cases|
|18|Union exactly one active arm and its payload, including payload-bearing variants|tag and guarded product|datatype with arm invariants|inductive sum, cases|
|19|Sequence occurrences in order|len and active prefix|Seq<T>, index extensionality|List T, length induction|
|20|Set unique by member law, canonical visit order|strictly key-sorted active prefix|finite Set plus canonical enumeration proof|sorted distinct list, membership extensionality|
|21|Bag multiplicity, canonical visit order|nondecreasing keys with repeats|finite counts and enumeration lemma|sorted list of key and positive Nat count|
|22|OrderedSet unique in first-occurrence order|prefix with pairwise distinct check|Seq plus uniqueness invariant|distinct list preserving order|
|23|Map unique FR-144 keys and typed values|len and entries, retain physical order|finite Map with key-view proof|canonical list of pairs with unique keys|
|24|Reference logical universe, concrete type and object key|identity table index with target ancestry|typed key and relation lemma|key structure, lookup theorem|
|25|Population bound to original PopulationId, live identities and typed objects|live mask, keys, objects and relationship ends|finite key map and live domain|finite keyed records and edge lists|
|26|Arbitrary nesting of S01–25 including recursion|bounded arena and stack|inductive view, decreases by size|mutual inductives, structural induction|

X src/value.rs:619 has 23 ValueType arms. Composite(NodeKey) resolves to S16–18, Collection to S19–22. Population(Option<u64>) alone lacks its element type. Join the declaration from F. X Value::Union and Composite distinguish active payloads. UnavailableSequenceOccurrence is an observation sentinel. Preserve its index and surface Incomplete only on an actual demanding read. A presence code represents Present only, Present/Absent, Present/Null or all three according to Presence. Some(None), null, missing, dead object and absent clock remain distinct. A typed Reference may be absent from a snapshot. Require liveness only on a resolving read there. Upcasts retain the dynamic key. Do not identify recycled slots across deletion and creation.

**Canonical laws.** Distinguish observation equality (including width, payload, loss and written scale where observable), expression equality, key identity and traversal order. Use X src/collection.rs:35–61,311–327,493 onward and S FR-144 canonical key comparison for set/bag formation, map keys and replay. Constructor duplicates collapse for set kinds per formation law, supplied duplicate members or map keys fail admission. Bag equality compares counts, set equality compares inclusion both ways, map equality compares domains and associated values, ordered collections compare by position. Do not substitute Rust Eq, hash order or IEEE numeric equality for key equality. If a Rust container exposes order, include all legal layouts unless equivalence is proved. For JSON use X src/json_object.rs and funded/number.rs admission, lossless tree of null, Boolean, JCS number, scalar string, array and unique-key object. Check number encode/parse round trip, finite JCS spelling including zero, key order by UTF-16 and exact escaping. Retain canonical UTF-8 for transport and key order. Byte comparison needs a JCS injectivity row. Normalize Text with the pinned profile and tables (X src/native_text/normalize.rs), retain raw input, enforce input bytes, scalar and normalized limits independently. Raw String has no such normalization.

**Recursion and coverage.** Intern declarations before descending. Find strongly connected components of by-value edges. Reference edges terminate at keys. Solve minimum inhabitants by least fixed point (empty sequence if min=0, sum takes a feasible arm, product requires all fields, unique cardinalities require enough keys). A required cycle with no base gives an empty domain and an unsatisfied cover. Use iterative stacks for package depth and codec traversal. For K require finite upper bounds on every expansive cycle, text/bytes, population, map, sequence, numeric magnitude and choice stream. Derive consequences from declared domains and ABI first, otherwise request path-specific depth or total nodes and missing fanouts. At depth zero allow only constructors with no remaining recursive children. Compute checked maximum storage by summing product children, allocating tagged arm storage, multiplying by maximum counts, and decrementing depth across recursive edges. For a node cap use preorder contiguous nodes, subtree end offsets, parent-before-child, exact child arity, no sharing or cycles by value, root consumes the entire live prefix. Allocate against the tighter **proved** upper bound. Validate bounds independently of the property. No truncation after a call. Input depth is not an intermediate depth bound. For V/L arbitrary finite values use well-founded size of the remaining tree, and finite visited-key sets for cyclic graphs. Recursive functions need a strictly decreasing tuple or total finite unwind with checked exhaustion. Infinite quantification is logical, never a hidden enumeration.

**Codec laws.** For every admitted value v prove decode(encode(v)) observationally equals v, and for every valid draw d prove encode(decode(d)) equals canonical(d). Prove build/view relatedness, completeness of concrete preimages, key reflection and result admission independently. Enumerate both directions on small domains including malformed tags, first invalid lengths, recursion boundaries and descendant keys. Share one indexed draw manifest, even for native replay. A projection may elide a site only with an inhabitant and a proof over *all* completions of equal control, value, definedness, stops and effects. A hidden zero divisor and an empty fiber are mandatory controls.

### 4. One binding to the production crate

1. F reads the authored abstraction once (S FR-353, FR-450, FR-307). Extend its checked rows with constructor, accessor, conversion law, result variants, effect inventory, concrete generic instantiation and executor identity where necessary. There is no side file with competing meanings. Only authorized identity mappings are implicit. For example cents c denotes c/100 with integral inverse and range check, a text field names normalization and encoding, a collection names order/duplicates, a quantity names unit and carrier. Refuse an ambiguous or missing view at the exact imported declaration, parameter, member and phase. Missing element → invalid_model_binding/unpreserved-model-meaning or missing_declaration with owning model as appropriate, reachable from the public route.
2. D resolves the request-relative Cargo.toml, one library, target, lock and features. Capture the complete module and dependency closure, generated files, expansion inputs, compiler/tool versions, target pointer width, cfg, overflow/panic policy and source maps by content before preparing. Confine build scripts, proc macros and tools, no ambient reads/network, pin tool binaries and copied inputs. Resolve using compiler item identity, trait selection and normalized substitutions in that snapshot. Record module, imports/re-exports, method receiver, trait impl, lifetimes, type/const arguments, ABI, ordered named arguments, return/error and mutability. No matching by last name, guessed overload or live reread. Require a finite instantiation list or a genuine V generic proof for all type parameters under verified trait laws. Verify cfg, derives and macro expansion equivalence at resolved executable-body level including dependencies. A changed body changes the evidence key. Reject divergent proof cfg, unverifiable expansion and replacement implementation before running.
3. Construct legal owned backing storage. &T, &mut T and Box<T> view T. Enumerate admitted shared alias partitions, enforce exclusive borrows and lifetime constraints, snapshot by value before mutation, project borrowed returns before owners drop. Rc, Arc and raw pointer views lack FR-353 binding. Use declared constructors and getters for private fields or an authorized in-module child adapter compiled into the snapshot with identical production definitions. No privacy bypass through layout casts. Prove constructor totality on the domain and coverage of hidden states, or draw hidden fields through that adapter and check representation. Include auxiliary caches in coverage. Code that branches on an omitted cache requires an equivalence proof. Stable keys come from declared fields.
4. K links a generated harness to that crate. V injects requires/ensures into the resolved declaration and invariants into the resolved loop, retains executable tokens and checks erasure against the selected body and transitive callees. Verify reached dependencies or import exact already proved contracts. Never use an external_body of the function as proof. Hints identify original loop/call spans, add only proved lemmas, invariants, triggers and decreasing measures. Reject assume, admit, substituted signatures, extra requires or weakened ensures. Check initialization, preservation, exit, overflow, indexing, unwind and termination, including early returns and breaks.
5. Snapshot Entry once per call. Observe Current at each selected read and Result on return. Assert result and mutated representation for every Ok, Err, None, Some and unit outcome before any goal. Map declared errors to their checked branches. An unmapped outcome cannot disappear behind an assumption. Panic/abort, UB, divergence and no-output are distinct. A reproducible panic violates an explicit totality/safety goal. Otherwise record the failed safety obligation and inconclusive rule outcome. Never manufacture a post-state for an abort. Preserve required success covers independently.
6. Include reachable globals, heap identities, I/O, clocks, randomness, synchronization and destructor effects in the relation. Use actual production interfaces with explicit input event streams, logged writes and independently reset environments. Quantify schedules and nondeterministic results, prove the environment abstraction covers them. For async pin the real returned task, drive poll with the declared waker, record wake order, Pending, Ready and cancellation/drop. Require a complete poll/schedule bound for finite completion, or prove a verified state-machine refinement plus progress. Bound exhaustion leaves completion inconclusive. Without controllable effects or faithful executor binding report the missing binding or backend meaning, retaining model proof only. Never silently serialize concurrency. See X4 and X5 in §10.
7. For contract replacement, derive the exact ordered proof_for_contract census from checked call sites. Verify the callee body once at identical or wider domain, representation, dependencies, frame, outcomes and termination. Prove caller implies requires. Havoc only allowed output/write locations with independent choices constrained by proved guarantees, preserve everything else including aliases. Require totality so the surrogate cannot eliminate transitions. Reject cycles in reuse, duplicate, missing, extra or reordered receipts, stale body or incompatible versions. Inline otherwise, using decreasing recursion for a recursive SCC. A spurious abstract failure needs concrete replay.

```rust
// Generated beside the original Wallet impl. Both tools resolve Wallet::debit.
fn observe(w: &Wallet) -> (u32, u8) { (w.cents(), w.audit()) }
#[kani::proof]
#[kani::unwind(6)]
fn check_debit() {
    let c: u32 = kani::any();
    let a: u32 = kani::any();
    let log: u8 = kani::any();
    kani::assume(c <= 1000 && a <= 1000);
    let mut w = Wallet::new(c, log);
    assert_eq!(observe(&w), (c, log));
    kani::cover!(a <= c);
    let out = w.debit(a);
    assert_eq!(w.audit(), log);
    match out {
        Ok(()) => assert!(a <= c && w.cents() == c - a),
        Err(Short) => assert!(a > c && observe(&w) == (c, log)),
    }
}
```

### 5. Checked language and operator compiler

#### 5.1 Input grammar, evaluation and faults

I V2/vocabulary.rs:326–340,419–488 and typed_terms.rs:2285–2321,2386 onward are the wire boundary. The 17 CheckedTerm constructors lower as follows. These rules apply to K block statements, V guarded spec expressions plus executable obligations and L total functions returning an explicit outcome respectively.

* Literal builds a checked constant. LiteralKind Boolean, Integer, Rational, Quantity (Rational magnitude with unit), Decimal, Float32Bits, Float64Bits, Text, String, Bytes, JsonObject, Uuid, Timestamp, Enum, None, Reference use §3 without host parsing shortcuts. Reference reads a lexical slot or checked declaration. DependencyReference selects the exact package instance and node. Binding allocates a fresh slot, evaluates its value only at the enclosing operator's demand, then restores the environment. Aggregate preserves ordered children, profile and roles, including lazy formula and binder bodies.
* Application dispatches on the admitted operation record in §5.3. Frame compiles the effect mask. AbstractionRelation compiles §4. ModelCorrespondence pairs typed literal and member positions, proving domain and observation preservation. StepRead reads Message, Delivery or Effect from its target execution. StepIdentityType distinguishes Message, Delivery and EffectOccurrence. Keep opaque identity and delivery (message,index) structural components. Equality is same kind and key. No integer substitution across runs.
* ImplementationGuarantee, ComponentComposition and Refinement expand into the premise graph in §§6–7. ExtensionForm resolves the exact admitted definition/profile to an already checked clause expansion and verifies the expansion receipt. A genuinely unknown extension has no backend meaning. NominalBody and OperationAnchorBody populate declarations, clauses, links and ABI metadata, never free variables.

ApplicationOperator is Call, Unary, Binary, Conditional, Let, Quantify, Collection, Query, Convert, Pre, Present, Value, Deref, Reaches, Temporal, ProtocolControl, StateTransition, Claim, StateClause, Case, TemporalFormula, TemporalFairness, Slots, PlaceRef. CheckedOperationMember selects Field, Position, Element, RelationshipEnd, Operation, History, TypeArgument, ProfileOperator, StateClause, TemporalInterval, Fairness or StepIdentityComponent. Preserve imported_operation, read form, laws, source ordinal, profile, exact large position, target and population.

**Default for every row.** Evaluate strict operands once left to right, propagate the first non-value with its inner site, then perform the specified operation and target membership/observation check. Use checked execution points for source ordering where the wire groups binders. Skip unselected children entirely. A reached semantic Undefined violates a definedness or validity requirement. Refused is the owner's distinct semantic outcome, including inexact or out-of-domain causes. Compare it as such in agreement and apply the checked claim's original observer for violations. Incomplete and physical Stop cannot establish truth or a counterexample. Malformed typed data fails admission. Never use SMT total division, arbitrary defaults, unchecked casts or an assume to discard a reached failure. K emits match/return and named checks, V emits tagged spec functions with guards and proves no forbidden exits, L matches the same constructors and states success or the specified observation. No common subexpression crosses a binder, branch, effect, state change or diagnostic site without an equivalence proof.

#### 5.2 Recipes for the catalog

Row numbers below are inclusive and index §5.3. A recipe is parameterized by the exact signature there. Apply the following three translations to **each** listed identity. The arithmetic kernels operate over signed integers and bit vectors, lists, finite tables, tags and guarded loops. K calls X or a qualified specialization, V proves an executable refinement of these definitions with the indicated lemmas, L emits those definitions inside the generated obligation module. No renderer independently chooses laws.

**B 1–6.** not flips truth. and skips right on false, or on true, implies on false (true result). eq and ne test equality or its complement. K if blocks, V guarded if with the right definedness under the guard, L Bool match. For all following eq/ne use §3 expression equality and complement, lt/le/gt/ge test comparison with zero in the indicated direction.

**Z 7–19.** negate changes sign, add/sub/mul compute mathematical sum, difference, product. div/rem share a pair x=q*y+r with nonzero y. Truncating rounds toward zero, Floor toward minus infinity, Euclidean requires 0≤r<abs(y). mod always uses Euclidean remainder. Zero divisor gives DivisionByZero. Compute in sufficient width even for MIN/−1 and check only the selected result and mandated intermediate domains. K widen from interval extrema including all four products, use limb arithmetic if needed. V use int and prove quotient uniqueness from remainder constraints. L define quotient from sign and Nat division of magnitudes, adjust the pair per law. X src/native_integer.rs:695–726.

**Q 20–30.** Promote an admitted integer to denominator one for division. For a/b,c/d compute (ad±bc)/bd, ac/bd, ad/bc or −a/b, reject c=0 on division, normalize signs, divide by gcd then check membership. Compare ad with bc. K bounded multiply and Euclidean gcd with checked strict remainder decrease, V cancellation and positive-denominator lemmas, L Nat.gcd and cross multiplication. Domain rejection is RationalOutOfDomain.

**D 31–41.** Interpret coefficient c at scale s as c/10^s. Negate without binary conversion. Align add/sub to common scale, multiply coefficients and add scales, divide as Q with zero check. Compare aligned integers. Apply X DecimalType::place at the declared target (X src/decimal.rs), retaining written scales and loss. At placement scale t divide abs(n)*10^t by d. For nonzero remainder Exact refuses InexactDecimal, TowardZero leaves quotient, TowardPositive increments for positive, TowardNegative for negative, NearestEven increments above half or on odd tie, NearestAway on or above half. Restore sign, enforce target and DecimalOutOfDomain. K checked powers and widened pair, V quotient/remainder inequalities and scale induction, L Q operations and Nat recursion, loss retains the canonical exact rational, rounded coefficient, scale and mode (X src/decimal.rs:426–435).

**U 42–56.** Same type for addition, subtraction and comparisons. Negate magnitude. Multiply/divide magnitudes and compose unit exponents by addition/subtraction, pow raises magnitude and multiplies exponents by the checked integer (reciprocal for negative, zero negative power undefined). scale and scale_div use exact numeric factors, preserving unit. convert follows the checked same-dimension unit transformation with its exact factor, offset if declared, carrier placement, rounding and loss. Never infer conversion from dimensions alone. Enforce declared carrier and magnitude after each required placement. K resolve static unit paths once and evaluate Q/D/Z or checked IEEE carrier, V prove conversion commuting with the carrier view and induct on exponent magnitude, L dimension-vector computation and exact scale lemmas. Use F fsl-eval/src/value/expression/evaluate.rs quantity operations as reference.

**F 57–77.** Both widths use X src/ieee.rs:156–182,805–811,850–864,1321 onward. Decode sign/exponent/fraction with hidden bit except subnormal, classify zero/infinite/signaling or quiet NaN. negate toggles sign per owner bit law. For arithmetic propagate leftmost NaN quieted, invalid on signaling. Handle invalid infinity cancellation, zero times infinity, 0/0, infinity/infinity, negative nonzero sqrt and invalid fused combinations by the pinned operation's special-case table. Finite add/sub align signed significands, mul forms full product, div keeps quotient and sticky remainder, sqrt uses integer square root with remainder after even exponent adjustment, fma adds the exact product before **one** rounding. Choose guard, round, sticky and sign, apply selected rounding, handle carry, subnormal, overflow and signed cancellation, preserve invalid, divide-by-zero, overflow, underflow and inexact flags. numeric_equal treats NaNs as unequal and zeros equal. bit_identical compares all bits. total_order compares unsigned sign-adjusted keys with ≤ (complement negative, flip positive sign bit). to_float32 rounds, to_float64 widens with explicit NaN payload mapping, to_rational rejects nonfinite as IeeeNotFinite and records negative-zero loss, from_exact rounds the exact fraction. K fixed words and X native_float.rs with certified intermediate widths. V bit-vector class splits and integer rounding lemmas, verified soft arithmetic or separately justified guarded native bridge. L inductive decoded values and Nat shifts/division/square-root by decreasing interval. An unconstrained native callback, omitted flags or deterministic choice among multiple Rust NaNs cannot prove the full law.

**T 78–98.** Profile-normalized scalar lexicographic order/equality and retained scalar size for Text. String equality uses raw scalar sequence. For each of the twelve conversions use F fsl-eval/src/value/expression/evaluate/text_conversion.rs:26–96,262–412,475–502. Read retained Text or raw String after source admission. Natural is 0 or nonzero ASCII digit followed by digits. Integer permits leading minus except negative zero. Decimal adds a dot with nonempty fractional digits when present. Rational accepts that decimal or integer slash positive natural. Quantity accepts rational and an optional single space plus exact declared unit name. Float accepts inf, -inf, nan or decimal including negative zero with optional lowercase e and signed canonical integer exponent. No plus, trim or locale inference. MalformedNumber is undefined. Accumulate exact digits, classify extreme exponents before allocating powers, place target with Z/Q/D/U/F and retain loss. K bounded scalar scanner with pinned normalization tables, V loop invariant for consumed prefix, coefficient and normalization, L list recursion with the identical transition table and fold proof.

**E 99–124.** UUID, timestamp, bytes, JSON, enum, step identity, structural, reference and clock equality follow §3. Enum order by declared ordinal. bytes.length counts octets, concat copies left then right with checked length. reference.upcast checks ancestry and preserves key. clock_reference.ref constructs the canonical declared place including identity terms with no clock read. K guarded field comparisons, bounded nested scans and copy loops, V extensionality over keys, active fields and prefixes, L structural recursion and membership/count lemmas. Distinguish key comparison from expression comparison at every depth.

**C 125–139.** numeric.convert preserves mathematical value exactly, convert_rounding allows the specified decimal scale reduction, narrow and rational.narrow test target membership with original failure. record.project reads the named field at the selected phase and presence, step_identity.project selects message/index, tuple.project the checked position. collection.index is zero-based on Sequence/OrderedSet, unavailable position propagates its indexed cause, out-of-range is undefined. Set/Bag fail static eligibility despite the broad catalog group (S FR-144). option.present tests the tag, option.value requires Some, option.slots enumerates the finite checked place slots including absent ones only in the quantifier domain. state.pre evaluates its whole child under Entry. control.if evaluates condition then one arm. case evaluates union once then only the matching binder body. let evaluates initializer once outside the new slot, then body with shadowing. K pattern match and checked indexing, V discriminator implications and old-state projections, L dependent cases and explicit Entry environment. No entry read is reconstructed from an exit value.

**I 140–167.** Constructors sequence/set/bag/ordered_set evaluate supplied elements in order then form per §3 and enforce cardinality. Visit active occurrences once in semantic order. map (collect) constructs same kind from results, filter retains originals on true. drop_first (dropFirst) drops index zero if present. remove_one (removeOne) drops the first equal occurrence if present. Both leave empty unchanged. flat_map (flatMap) is exactly map then flatten, including intermediate formation and failure. flatten traverses outer then inner, forms outer kind and rejects unordered inner for ordered outer. Capacity upper bound is the checked product. fold evaluates source and identity before steps, empty returns identity. reduce seeds from first and starts at second, empty gives EmptyReduction. Require checked associative and commutative admission for unordered folds/reductions. count checks only final number of true occurrences. only requires exactly one after filtering **before** its body. seq binds low through high inclusive, empty if reversed. All seven sums seed with first term, check every prefix under its declared law and rounding, empty requires admitted typed zero or SumOutOfDomain. size counts occurrences, contains stops at first equal (bag scans distinct members). forall exits on first false, exists on first true, empty true/false respectively. convert reforms target kind checking size and recording order, uniqueness and multiplicity loss. K indexed bounded loops plus per-iteration status, V prefix-result and first-failure invariants with decreasing remaining length, L structural recursion over canonical occurrences with prefix induction. See S FR-145 and F fsl-eval/src/value/collections.rs:415–535,560–653.

**G 168–175,197.** deref resolves exact snapshot/key. navigate follows checked relationship role and multiplicity in reference-key order. reaches follows relationship ends, reaches_field follows declared single, optional or sequence edges. Breadth-first in discovery order, start discovered but no zero-length success. Check snapshot and dangling target and test equality before suppressing repeat expansion (S FR-043). lookup tests the named population for the conforming reference, returning Some/None for Empty or the reference on hit and AbsentKey undefined/refused as selected on miss (F evaluate.rs:6580–6622). all_instances forms live conformance set. history reads the mapped history slot. dispatch_call resolves dynamic declaration then invokes the checked operation with ordered arguments. function.call enters checked function environment with call-site premises and recursion measure. K bounded FIFO and live/seen masks, inline or §4 proved summary. V visited/frontier invariant, decreases unexpanded identities and remaining edges, callee contract. L finite-key list traversal and path-length induction or recursive functions with decreasing measure. Search cap exhaustion is a stop.

**P 176–196,198.** temporal.clause binds profile, subject, captures, scope and formula. holds evaluates its predicate at the selected point, aggregate uses §7 windows, true/false are constants, not/and/or/implies apply the profile truth algebra retaining unresolved obligations. eventually, always, once, historically, until, release, since, triggered and fair have §7 equations. protocol.control executes checked role control, state.transition forms the checked successor relation, claim.clause selects its original obligation, state.clause binds the aggregate, object and Boolean body as Invariant, Constraint, Precondition or Postcondition. These wrappers bind ordered sites without eager evaluation of guarded subtrees. K bounded product, V only the corresponding inductive step or local clause, L step predicates and quantified behaviours (§§6–8).

#### 5.3 Exact signature index

Each identity includes the filament.op. prefix. The final column selects the preceding K/V/L recipe. Operand groups expand as Cartesian products filtered by the constraints shown and checked declaration eligibility. Star means variadic tail. operand:0 retains the operand type, kind:0 retains collection kind, inner:0 selects payload, member uses checked member, return:0 the declared return, absence the lookup mode and arm_body the checked case join. Law, mode, member and constraint fields are mandatory when printed. No invented overloads.

* any_value = boolean, integer, rational, decimal, float32, float64, text, string, uuid, timestamp, clock_reference, bytes, json_object, enum, ordered_enum, quantity, option, record, tuple, union, sequence, set, bag, ordered_set, reference, step_identity
* any_term = boolean, integer, rational, decimal, float32, float64, text, string, uuid, timestamp, clock_reference, bytes, json_object, enum, ordered_enum, quantity, option, record, tuple, union, sequence, set, bag, ordered_set, reference, step_identity, function, population, aggregate, binder, clause, temporal
* exact_numeric = integer, rational, decimal
* rational_promotable = integer, rational
* ieee_float = float32, float64
* collection_kind = sequence, set, bag, ordered_set
* structural_kind = option, record, tuple, union, sequence, set, bag, ordered_set
* enum_kind = enum, ordered_enum
* field_owner = record, object
* place_owner = reference

|#|Identity|Class|Operands → result|Laws, mode, member and conditions|Recipe|
|---|---|---|---|---|---|
|1|filament.op.boolean.not|unary|boolean → boolean|strict type|B|
|2|filament.op.boolean.and|binary|boolean, boolean → boolean|strict type|B|
|3|filament.op.boolean.or|binary|boolean, boolean → boolean|strict type|B|
|4|filament.op.boolean.implies|binary|boolean, boolean → boolean|strict type|B|
|5|filament.op.boolean.eq|binary|boolean, boolean → boolean|strict type|B|
|6|filament.op.boolean.ne|binary|boolean, boolean → boolean|strict type|B|
|7|filament.op.integer.negate|unary|integer → integer|strict type|Z|
|8|filament.op.integer.add|binary|integer, integer → integer|strict type|Z|
|9|filament.op.integer.sub|binary|integer, integer → integer|strict type|Z|
|10|filament.op.integer.mul|binary|integer, integer → integer|strict type|Z|
|11|filament.op.integer.div|binary|integer, integer → integer|integer_division|Z|
|12|filament.op.integer.rem|binary|integer, integer → integer|integer_division|Z|
|13|filament.op.integer.mod|binary|integer, integer → integer|strict type|Z|
|14|filament.op.integer.eq|binary|integer, integer → boolean|strict type|Z|
|15|filament.op.integer.ne|binary|integer, integer → boolean|strict type|Z|
|16|filament.op.integer.lt|binary|integer, integer → boolean|strict type|Z|
|17|filament.op.integer.le|binary|integer, integer → boolean|strict type|Z|
|18|filament.op.integer.gt|binary|integer, integer → boolean|strict type|Z|
|19|filament.op.integer.ge|binary|integer, integer → boolean|strict type|Z|
|20|filament.op.rational.negate|unary|rational → rational|strict type|Q|
|21|filament.op.rational.add|binary|rational, rational → rational|strict type|Q|
|22|filament.op.rational.sub|binary|rational, rational → rational|strict type|Q|
|23|filament.op.rational.mul|binary|rational, rational → rational|strict type|Q|
|24|filament.op.rational.div|binary|rational_promotable, rational_promotable → rational|promotes_exact(0,1)|Q|
|25|filament.op.rational.eq|binary|rational, rational → boolean|strict type|Q|
|26|filament.op.rational.ne|binary|rational, rational → boolean|strict type|Q|
|27|filament.op.rational.lt|binary|rational, rational → boolean|strict type|Q|
|28|filament.op.rational.le|binary|rational, rational → boolean|strict type|Q|
|29|filament.op.rational.gt|binary|rational, rational → boolean|strict type|Q|
|30|filament.op.rational.ge|binary|rational, rational → boolean|strict type|Q|
|31|filament.op.decimal.negate|unary|decimal → decimal|strict type|D|
|32|filament.op.decimal.add|binary|decimal, decimal → decimal|rounding|D|
|33|filament.op.decimal.sub|binary|decimal, decimal → decimal|rounding|D|
|34|filament.op.decimal.mul|binary|decimal, decimal → decimal|rounding|D|
|35|filament.op.decimal.div|binary|decimal, decimal → decimal|rounding|D|
|36|filament.op.decimal.eq|binary|decimal, decimal → boolean|strict type|D|
|37|filament.op.decimal.ne|binary|decimal, decimal → boolean|strict type|D|
|38|filament.op.decimal.lt|binary|decimal, decimal → boolean|strict type|D|
|39|filament.op.decimal.le|binary|decimal, decimal → boolean|strict type|D|
|40|filament.op.decimal.gt|binary|decimal, decimal → boolean|strict type|D|
|41|filament.op.decimal.ge|binary|decimal, decimal → boolean|strict type|D|
|42|filament.op.quantity.add|binary|quantity, quantity → operand:0|same_type(0,1)|U|
|43|filament.op.quantity.sub|binary|quantity, quantity → operand:0|same_type(0,1)|U|
|44|filament.op.quantity.negate|unary|quantity → operand:0|strict type|U|
|45|filament.op.quantity.mul|binary|quantity, quantity → quantity|strict type|U|
|46|filament.op.quantity.div|binary|quantity, quantity → quantity|strict type|U|
|47|filament.op.quantity.pow|binary|quantity, integer → quantity|strict type|U|
|48|filament.op.quantity.scale|binary|quantity, exact_numeric → operand:0|strict type|U|
|49|filament.op.quantity.scale_div|binary|quantity, exact_numeric → operand:0|strict type|U|
|50|filament.op.quantity.eq|binary|quantity, quantity → boolean|same_type(0,1)|U|
|51|filament.op.quantity.ne|binary|quantity, quantity → boolean|same_type(0,1)|U|
|52|filament.op.quantity.lt|binary|quantity, quantity → boolean|same_type(0,1)|U|
|53|filament.op.quantity.le|binary|quantity, quantity → boolean|same_type(0,1)|U|
|54|filament.op.quantity.gt|binary|quantity, quantity → boolean|same_type(0,1)|U|
|55|filament.op.quantity.ge|binary|quantity, quantity → boolean|same_type(0,1)|U|
|56|filament.op.quantity.convert|convert|quantity → member|rounding, type_argument, member_family(quantity), same_dimension(0)|U|
|57|filament.op.ieee.float32.add|binary|float32, float32 → float32|ieee_profile, rounding|F|
|58|filament.op.ieee.float32.sub|binary|float32, float32 → float32|ieee_profile, rounding|F|
|59|filament.op.ieee.float32.mul|binary|float32, float32 → float32|ieee_profile, rounding|F|
|60|filament.op.ieee.float32.div|binary|float32, float32 → float32|ieee_profile, rounding|F|
|61|filament.op.ieee.float32.sqrt|call|float32 → float32|ieee_profile, rounding|F|
|62|filament.op.ieee.float32.fma|call|float32, float32, float32 → float32|ieee_profile, rounding|F|
|63|filament.op.ieee.float32.negate|unary|float32 → operand:0|ieee_profile|F|
|64|filament.op.ieee.float64.add|binary|float64, float64 → float64|ieee_profile, rounding|F|
|65|filament.op.ieee.float64.sub|binary|float64, float64 → float64|ieee_profile, rounding|F|
|66|filament.op.ieee.float64.mul|binary|float64, float64 → float64|ieee_profile, rounding|F|
|67|filament.op.ieee.float64.div|binary|float64, float64 → float64|ieee_profile, rounding|F|
|68|filament.op.ieee.float64.sqrt|call|float64 → float64|ieee_profile, rounding|F|
|69|filament.op.ieee.float64.fma|call|float64, float64, float64 → float64|ieee_profile, rounding|F|
|70|filament.op.ieee.float64.negate|unary|float64 → operand:0|ieee_profile|F|
|71|filament.op.ieee.numeric_equal|call|ieee_float, ieee_float → boolean|ieee_profile, same_family(0,1)|F|
|72|filament.op.ieee.total_order|call|ieee_float, ieee_float → boolean|ieee_profile, same_family(0,1)|F|
|73|filament.op.ieee.bit_identical|call|ieee_float, ieee_float → boolean|ieee_profile, same_family(0,1)|F|
|74|filament.op.ieee.to_float32|convert|float64 → member|ieee_profile, rounding, type_argument, member_family(float32)|F|
|75|filament.op.ieee.to_float64|convert|float32 → member|ieee_profile, type_argument, member_family(float64)|F|
|76|filament.op.ieee.to_rational|convert|ieee_float → member|ieee_profile, type_argument, member_family(rational)|F|
|77|filament.op.ieee.from_exact|convert|exact_numeric → member|ieee_profile, rounding, type_argument, member_family(ieee_float)|F|
|78|filament.op.text.eq|binary|text, text → boolean|text_profile, text_profile|T|
|79|filament.op.text.ne|binary|text, text → boolean|text_profile, text_profile|T|
|80|filament.op.text.lt|binary|text, text → boolean|text_profile, text_profile|T|
|81|filament.op.text.le|binary|text, text → boolean|text_profile, text_profile|T|
|82|filament.op.text.gt|binary|text, text → boolean|text_profile, text_profile|T|
|83|filament.op.text.ge|binary|text, text → boolean|text_profile, text_profile|T|
|84|filament.op.text.size|call|text → integer|text_profile, text_profile|T|
|85|filament.op.text.to_integer|convert|text → member|text_profile, type_argument, member_family(integer)|T|
|86|filament.op.text.to_decimal|convert|text → member|text_profile, rounding, type_argument, member_family(decimal)|T|
|87|filament.op.text.to_rational|convert|text → member|text_profile, type_argument, member_family(rational)|T|
|88|filament.op.text.to_float32|convert|text → member|text_profile, ieee_profile, rounding, type_argument, member_family(float32)|T|
|89|filament.op.text.to_float64|convert|text → member|text_profile, ieee_profile, rounding, type_argument, member_family(float64)|T|
|90|filament.op.text.to_quantity|convert|text → member|text_profile, rounding, type_argument, member_family(quantity)|T|
|91|filament.op.string.eq|binary|string, string → boolean|strict type|T|
|92|filament.op.string.ne|binary|string, string → boolean|strict type|T|
|93|filament.op.string.to_integer|convert|string → member|type_argument, member_family(integer)|T|
|94|filament.op.string.to_decimal|convert|string → member|rounding, type_argument, member_family(decimal)|T|
|95|filament.op.string.to_rational|convert|string → member|type_argument, member_family(rational)|T|
|96|filament.op.string.to_float32|convert|string → member|ieee_profile, rounding, type_argument, member_family(float32)|T|
|97|filament.op.string.to_float64|convert|string → member|ieee_profile, rounding, type_argument, member_family(float64)|T|
|98|filament.op.string.to_quantity|convert|string → member|rounding, type_argument, member_family(quantity)|T|
|99|filament.op.uuid.eq|binary|uuid, uuid → boolean|strict type|E|
|100|filament.op.uuid.ne|binary|uuid, uuid → boolean|strict type|E|
|101|filament.op.timestamp.eq|binary|timestamp, timestamp → boolean|strict type|E|
|102|filament.op.timestamp.ne|binary|timestamp, timestamp → boolean|strict type|E|
|103|filament.op.bytes.eq|binary|bytes, bytes → boolean|strict type|E|
|104|filament.op.bytes.ne|binary|bytes, bytes → boolean|strict type|E|
|105|filament.op.bytes.length|unary|bytes → integer|strict type|E|
|106|filament.op.bytes.concat|binary|bytes, bytes → bytes|strict type|E|
|107|filament.op.json_object.eq|binary|json_object, json_object → boolean|strict type|E|
|108|filament.op.json_object.ne|binary|json_object, json_object → boolean|strict type|E|
|109|filament.op.enum.eq|binary|enum_kind, enum_kind → boolean|same_type(0,1)|E|
|110|filament.op.enum.ne|binary|enum_kind, enum_kind → boolean|same_type(0,1)|E|
|111|filament.op.step_identity.eq|binary|step_identity, step_identity → boolean|same_type(0,1)|E|
|112|filament.op.step_identity.ne|binary|step_identity, step_identity → boolean|same_type(0,1)|E|
|113|filament.op.enum.lt|binary|ordered_enum, ordered_enum → boolean|same_type(0,1)|E|
|114|filament.op.enum.le|binary|ordered_enum, ordered_enum → boolean|same_type(0,1)|E|
|115|filament.op.enum.gt|binary|ordered_enum, ordered_enum → boolean|same_type(0,1)|E|
|116|filament.op.enum.ge|binary|ordered_enum, ordered_enum → boolean|same_type(0,1)|E|
|117|filament.op.structural.eq|binary|structural_kind, structural_kind → boolean|same_type(0,1), "operand:0"|E|
|118|filament.op.structural.ne|binary|structural_kind, structural_kind → boolean|same_type(0,1), "operand:0"|E|
|119|filament.op.reference.eq|binary|reference, reference → boolean|conforming_reference(0,1)|E|
|120|filament.op.reference.ne|binary|reference, reference → boolean|conforming_reference(0,1)|E|
|121|filament.op.reference.upcast|convert|reference → member|type_argument, member_family(reference)|E|
|122|filament.op.clock_reference.ref|place_ref|place_owner, any_value* → clock_reference|place_identity_terms(0), place_has_id()|E|
|123|filament.op.clock_reference.eq|binary|clock_reference, clock_reference → boolean|strict type|E|
|124|filament.op.clock_reference.ne|binary|clock_reference, clock_reference → boolean|strict type|E|
|125|filament.op.numeric.convert|convert|exact_numeric → member|type_argument, member_family(exact_numeric), exact_conversion(0)|C|
|126|filament.op.numeric.convert_rounding|convert|exact_numeric → member|rounding, type_argument, member_family(decimal), scale_reduction(0)|C|
|127|filament.op.numeric.narrow|convert|exact_numeric → member|type_argument, member_family(exact_numeric), range_narrowing(0)|C|
|128|filament.op.rational.narrow|convert|rational → member|type_argument, member_family(rational), rational_narrowing(0)|C|
|129|filament.op.record.project|query|field_owner → member|field, member_of(0)|C|
|130|filament.op.step_identity.project|query|step_identity → member|step_identity_component|C|
|131|filament.op.tuple.project|query|tuple → member|position, member_of(0)|C|
|132|filament.op.collection.index|query|collection_kind, integer → member|element, member_of(0)|C|
|133|filament.op.option.present|present|option → boolean|strict type|C|
|134|filament.op.option.slots|slots|place_owner, any_value* → set|place_slot_terms(0), quantifier_domain_only()|C|
|135|filament.op.option.value|value|option → inner:0|strict type|C|
|136|filament.op.state.pre|pre|any_value → operand:0|strict type|C|
|137|filament.op.control.if|conditional|boolean, any_value, any_value → operand:1|same_family(1,2)|C|
|138|filament.op.control.case|case|union, binder* → arm_body|union_arms(0)|C|
|139|filament.op.control.let|let|binder, any_value → operand:1|strict type|C|
|140|filament.op.collection.sequence|collection|any_value* → sequence|uniform_rest()|I|
|141|filament.op.collection.set|collection|any_value* → set|uniform_rest(), "result_inner"|I|
|142|filament.op.collection.bag|collection|any_value* → bag|uniform_rest(), "result_inner"|I|
|143|filament.op.collection.ordered_set|collection|any_value* → ordered_set|uniform_rest(), "result_inner"|I|
|144|filament.op.collection.map|collection|collection_kind, binder → kind:0|"result_inner"|I|
|145|filament.op.collection.filter|collection|collection_kind, binder → operand:0|bound_family(1,boolean)|I|
|146|filament.op.collection.sequence.drop_first|collection|sequence → kind:0|strict type|I|
|147|filament.op.collection.ordered_set.drop_first|collection|ordered_set → kind:0|strict type|I|
|148|filament.op.collection.remove_one|collection|collection_kind, any_value → kind:0|inner_type(0,1), "inner:0"|I|
|149|filament.op.collection.flat_map|collection|collection_kind, binder → kind:0|bound_family(1,collection_kind), "result_inner"|I|
|150|filament.op.collection.flatten|collection|collection_kind → kind:0|"result_inner"|I|
|151|filament.op.collection.fold|collection|collection_kind, binder, any_value → member|type_argument, bound_is_member(1)|I|
|152|filament.op.collection.reduce|collection|collection_kind, binder → member|type_argument, bound_is_member(1)|I|
|153|filament.op.collection.count|collection|collection_kind, binder → member|type_argument, member_family(integer), bound_family(1,boolean)|I|
|154|filament.op.collection.only|collection|collection_kind, binder → member|type_argument, bound_is_member(1)|I|
|155|filament.op.collection.seq|collection|integer, integer, binder → sequence|type_argument, bound_is_member(2)|I|
|156|filament.op.collection.sum.integer|collection|collection_kind, binder → member|type_argument, member_family(integer), bound_family(1,integer)|I|
|157|filament.op.collection.sum.rational|collection|collection_kind, binder → member|type_argument, member_family(rational), bound_family(1,rational)|I|
|158|filament.op.collection.sum.decimal|collection|collection_kind, binder → member|rounding, type_argument, member_family(decimal), bound_family(1,decimal)|I|
|159|filament.op.collection.sum.float32|collection|collection_kind, binder → member|ieee_profile, rounding, type_argument, member_family(float32), bound_family(1,float32)|I|
|160|filament.op.collection.sum.float64|collection|collection_kind, binder → member|ieee_profile, rounding, type_argument, member_family(float64), bound_family(1,float64)|I|
|161|filament.op.collection.sum.quantity|collection|collection_kind, binder → member|rounding, type_argument, member_family(quantity), bound_is_member(1)|I|
|162|filament.op.collection.sum.carried_quantity|collection|collection_kind, binder → member|rounding, type_argument, member_family(quantity), carried_member(), bound_is_member(1)|I|
|163|filament.op.collection.size|collection|collection_kind → member|type_argument, member_family(integer)|I|
|164|filament.op.collection.contains|collection|collection_kind, any_value → boolean|inner_type(0,1), "inner:0"|I|
|165|filament.op.collection.forall|quantify|collection_kind, binder → boolean|bound_family(1,boolean)|I|
|166|filament.op.collection.exists|quantify|collection_kind, binder → boolean|bound_family(1,boolean)|I|
|167|filament.op.collection.convert|convert|collection_kind → member|type_argument, member_family(collection_kind), "result_inner"|I|
|168|filament.op.model.deref|deref|reference → inner:0|strict type|G|
|169|filament.op.model.navigate|query|reference → member|relationship_end|G|
|170|filament.op.model.reaches|reaches|reference, reference → boolean|relationship_end|G|
|171|filament.op.model.lookup|query|population, reference → absence|absence, type_argument|G|
|172|filament.op.model.all_instances|query|population → set|type_argument|G|
|173|filament.op.refinement.history|query|reference → member|history|G|
|174|filament.op.model.dispatch_call|call|reference, any_term* → member|operation|G|
|175|filament.op.function.call|call|function, any_term* → return:0|strict type|G|
|176|filament.op.temporal.clause|temporal|reference, text, aggregate, aggregate, aggregate, temporal → clause|temporal_profile|P|
|177|filament.op.temporal.holds|temporal_formula|boolean → temporal|strict type|P|
|178|filament.op.temporal.aggregate|temporal_formula|aggregate → temporal|strict type|P|
|179|filament.op.temporal.true|temporal_formula|() → temporal|strict type|P|
|180|filament.op.temporal.false|temporal_formula|() → temporal|strict type|P|
|181|filament.op.temporal.not|temporal_formula|temporal → temporal|strict type|P|
|182|filament.op.temporal.and|temporal_formula|temporal, temporal → temporal|strict type|P|
|183|filament.op.temporal.or|temporal_formula|temporal, temporal → temporal|strict type|P|
|184|filament.op.temporal.implies|temporal_formula|temporal, temporal → temporal|strict type|P|
|185|filament.op.temporal.eventually|temporal_formula|temporal → temporal|temporal_interval|P|
|186|filament.op.temporal.always|temporal_formula|temporal → temporal|temporal_interval|P|
|187|filament.op.temporal.once|temporal_formula|temporal → temporal|temporal_interval|P|
|188|filament.op.temporal.historically|temporal_formula|temporal → temporal|temporal_interval|P|
|189|filament.op.temporal.until|temporal_formula|temporal, temporal → temporal|temporal_interval|P|
|190|filament.op.temporal.release|temporal_formula|temporal, temporal → temporal|temporal_interval|P|
|191|filament.op.temporal.since|temporal_formula|temporal, temporal → temporal|temporal_interval|P|
|192|filament.op.temporal.triggered|temporal_formula|temporal, temporal → temporal|temporal_interval|P|
|193|filament.op.temporal.fair|temporal_fairness|() → temporal|fairness|P|
|194|filament.op.protocol.control|protocol_control|any_term* → clause|protocol_profile, profile_operator|P|
|195|filament.op.state.transition|state_transition|any_term* → clause|protocol_profile, profile_operator|P|
|196|filament.op.claim.clause|claim|any_term* → clause|temporal_profile, profile_operator|P|
|197|filament.op.model.reaches_field|reaches|reference, reference → boolean|field, reference_edge(0,1)|G|
|198|filament.op.state.clause|state_clause|aggregate, object, boolean → clause|state_clause|P|

#### 5.4 Other enum surfaces and the join to native meaning

Use a generated crosswalk test keyed by package, occurrence, law, operand positions, execution points and result. F package-write emits the correspondence to checked evaluator sites. F package-read rechecks it, including synthesized nodes and every intermediate. I V2/operations.rs:4356–4454 groups several constraints without enforcing them in that match. Require positive typed witnesses for **all** catalog constraints (§5.3), including homogeneous rest, conformance, aliases, narrowing, leaf sources, arm cover and place identity, from I plus F checking. Never treat an unchecked constraint as satisfied. For catalog-only operations add native conformance calls into X or F before enabling settlement (quantity.convert, ieee.to_float32, ieee.to_float64, ieee.from_exact, reference.upcast, rational.narrow), expand flat_map by I, and route formula/wrapper nodes to P. Comparison is at the same original occurrence even when the evaluator uses multiple nodes.

The checked ExpressionForm names Conversion, PreRead, PresenceRead, ValueRead and Reachability select the corresponding C, I, T, F, U or G recipe by admitted operation. ClockPredicate evaluates its checked clock operand and exact comparison in the selected state using P and Z or Q. EqualityOperator selects Equal or NotEqual.

Here is the exhaustive secondary dispatch. Letters refer to the three-tool definitions in §5.2. For structural constructors K uses the ordered layout builder, V the checked datatype constructor and invariant lemma, L the corresponding constructor and validity proof. For reads K uses the indexed context, V a proven projection, L the environment parameter. No extra operator family is implied by these names.

|Source spelling or checked NodeKind (filament-eval crates/filament-checked/src/node.rs:345–800)|Instruction and specialization|
|---|---|
|Literal, Boolean, Integer, Float32, Float64, Rational, DecimalValue, Quantity, String, Absent, Null, ReferenceLiteral|Const §3. A resolving reference literal checks population membership or AbsentKey.|
|Name, Local, SelfRef, Result, Indexed, StepLabel, Stutter|Read lexical, receiver, result or lane binding. Step label tests selected transition, stutter tests declared unchanged projection.|
|Let, If, Case, Connective, And, Or, Implies, Not|C/B, retain Authored versus Synthesized provenance. Only authored decisions create source coverage.|
|Binary, Arithmetic, Add, Subtract, Multiply, Negate, Divide, IntegerDivision, IntegerDiv, IntegerRem, IntegerMod, Div, Rem, Mod, Coerce|Z or selected Q/D/F/U. Divide on integers produces Q, Coerce enforces Int or IntegerOutOfDomain, retain DivisionOutOfDomain and ModuloOutOfDomain.|
|RationalNegate, Decimal, DecimalNegate, ConvertDecimal, Round|Q/D and target placement.|
|Ieee, IeeeSquareRoot, IeeeFloat32Fma, IeeeFloat64Fma, IeeeNumericEquality, IeeeTotalOrder, IeeeBitIdentical, IeeeToRational, SquareRoot, FusedMultiplyAdd, NumericEqual, TotalOrder, BitIdentical, ConvertWidth, ToExact, FromExact|F including IeeeNotExact and IeeeRationalOutOfDomain.|
|QuantityScale, QuantityScaleDiv, QuantityNegate, QuantityPower, Scale, ScaleDiv, Power|U. Respect narrower evaluator factors Integer/Rational, prove exact Decimal→Q bridge for a catalog Decimal factor. Reject illegal affine products.|
|Order, Equality, Equal, NotEqual, Less, LessOrEqual, Greater, GreaterOrEqual|B/Z/Q/D/U/F/T/E by exact law. OrderedKind Integers, Rationals, Decimals, Float, Enums, Texts, Quantities. Retain synthesized float predicate tree. Preserve witnessed out-of-range integer comparison only at its checked objective site (F evaluate.rs:3975–4000,5196 onward).|
|Field, TupleProject, Index, Attribute, Present, Value, OptionSome, Deref|C/G. Require present field and live snapshot when dereferencing. NoneValue for absent unwrap. Index also accepts Map and key, NoElement on missing key or invalid position.|
|Ref, PlaceReference, PlacePresence, SlotPresence|E/C. Resolve receiver then slot terms. Read recorded field/case bit or all/any of slot bits, missing context is evidence failure.|
|Tuple, Record, UnionValue, Collection, Map|Construct in position, declaration, active argument, source or entry order respectively. Map evaluates key before value and rejects duplicate keys. CardinalityOutOfBound remains located.|
|Convert, ConvertCollection, ConvertScalar, ConvertText|I, checked equality operand conversion C/E, or T to selected target.|
|Query, Map, Filter, Forall, Exists, Count, Sum, Only, Select, Flatten, Fold, Accumulate, Size, Contains, DropFirst, RemoveOne, Seq|I by checked visit and accumulator. Size also counts clock collection or map entries, Contains on map probes keys. Select follows its checked binder expansion.|
|BytesLength, BytesConcat|E.|
|Call, ImportedCall, Dispatch, Pre, Navigate, Reaches, ReachesEnd, Lookup, AllInstances, Population, PopulationObjects, NamedPopulation, History|G/C. Read named population through parent without evaluating a fictitious operand. Dispatch receiver then arguments then guard (PreconditionFalse), body. Keep incomplete closure, navigation, foreign reference and unresolved history failures.|
|ProtocolReference, StepRead, StepIdentityProject|P/C. Resolve protocol subject, return option of step identity only at matching position, project delivery. No protocol observation means unavailable meaning.|
|Constant, Holds, AggregateAtom, Operator, Steps, Timed, AtMost, AtLeast|P, select formula and interval or bound comparison. Input, ActivationParameter, RecordBinder, Capture, Trigger, RetryParameter, RecoveryParameter allocate scoped immutable bindings on entry.|

F fsl-forms/src/syntax.rs:456,685,3106,3959,4069,4144 gives source names. Clock is a place declaration, Dimension, DimensionEquivalence, Unit and CompoundUnit describe U, Alias resolves before construction. ValueForm Literal, EnumValue, CollectionValue, MapValue, RecordValue, TupleValue, UnionValue, OptionValue, Parameter use the corresponding constructor or read. model_population is the checked population join. No Map family exists in catalog v1. Publish the checked Map, map indexing, size and key-membership signatures, constructor and read identities in the owner catalog and I before consuming them as applications. Do not disguise them as collection.map. Map equality and update in frame/view code are §3 relations. Byte observation index/slice uses checked octet range [lo,hi), outside means NoElement, with no new source syntax.

I crates/filament-contract-model/src/expression.rs:215,987–1029,1148 describes the retired V1 surface. For inventory only, BooleanLiteral, IntegerLiteral, RationalLiteral, TextLiteral, EnumLiteral, OptionNone, OptionSome, RecordLiteral, CollectionLiteral are constants/constructors. ValueReference, LocalReference, FieldAccess, IsPresent, Unwrap, Length, Index are reads/C/I. Call, Numeric, NumericNegate, Compare, BooleanNot, Boolean, Quantifier correspond to G, Z/Q, Z/Q, B/Z/Q/T/E, B, B, I. Remainder and Modulo use Z, LessEqual and GreaterEqual are inclusive. ShortCircuitAnd, ShortCircuitOr, Implication use B, TotalAnd and TotalOr force both operands in order unless the first fails. ForAll and Exists traverse Elements or zero-based Indices. No V1 bridge or Saturate policy. Production accepts checked V2 only.

### 6. Rule compilation and invocation census

Define A = declared pre-state and representation, parameter domains, all applicable invariants in order. B = A then effective preconditions. Insert state constraints only at authorized selector sites. Before filtering on each premise prove it evaluates successfully on the preceding prefix, and check feasibility of the combined premises separately (§9). T(p) means a defined true clause. D(p) means a value including false. For an unbound model operation let M be the original relation including frame and post. Each row below defines the harness body following §3 draw/view, §4 binding and these guards. In V prove the corresponding implication under a verified executable contract and its complete representation obligations. In L quantify the model variables explicitly. K and V **call or verify the actual body** wherever Call appears, once per named execution per transition. InputsOnly earns only expression/model evidence. L never calls Rust. Even a code provider checking an input-only subgoal cannot report it as a proof of a function.

|R and rule|Kani premises, action and goal|Verus goal or induction|Lean theorem over model|
|---|---|---|---|
|01 Value|InputsOnly FR-484 assert T(p). For implementation agreement Call and compare actual typed observation with evaluator, including false.|ensures view(result)=eval or prove T separately|∀ valid inputs, T or equality to named model observation|
|02 Definedness|InputsOnly assert D at every demanded site. Call when result/effect reads are selected.|guarded safety lemmas and body safety for bound reads|∀ premises, ∃ value, eval succeeds|
|03 Precondition|A, InputsOnly, assert D(pre), separate application cover B|prove defined under A before using truth in requires|∀ A, D(pre)|
|04 Postcondition|B, Call, assert T(post) for every outcome independently of frame. Unbound clause checks D under B and frame.|ensures T on old, final, args and result, split error arms|∀ B and frame-related typed post/result, D(post) for clause, prove T separately for model behaviours|
|05 Frame|B, Call, assert location delta contained in frame|prove pointwise equality off write set and live-set delta|∀ transitions of independently specified model, frame holds|
|06 Invariant initial|InputsOnly all declared initial states, T(inv). Bound initializer Call when proving code initialization.|constructor establishes representation and invariant|∀ s, Init s → T(inv s)|
|07 Invariant preserved|B including inv, Call each operation and outcome, assert T(inv′). Contract variant ranges over M.|each method preserves inv under B, induct over steps|∀ op and M-step under B, T(inv′)|
|08 State constraint|InputsOnly selected state, Call for actual transition, T at exactly selected point|site lemma or method ensures|∀ selected positions, T(constraint)|
|09 Function/contract|B, Call actual definition, assert result, safety, post, frame and views|requires/ensures, loop and recursive termination proof|model function total and satisfies contract by induction|
|10 Temporal|Call product transitions, decisive monitored violation only|separate payload-equality preservation lemma|∀ admitted behaviours satisfying premises, trace formula|
|11 Fairness|Call product with enabled/taken lasso|no fairness proof, separate scheduler safety only if independently selected|weak/strong formula over infinite behaviours or fair restriction|
|12 State graph|Call successors, replay closed trap, undefined or distinguishing pair|separate local no-dead-end obligation|reachable graph and path propositions in §7|
|13 Two-run|B independently twice, Call twice, T(relation)|two verified calls on disjoint stores and relational lemma|two bound model executions, T(relation) under their quantifiers|
|14 Step relation|B independently for every lane, Call each, T(body) on tuple|product of verified transitions, arbitrary lanes fixed by claim|checked hyperproperty over model runs with original prefix|
|15 Timing|Call named monitor, arithmetic implementation or timestamp function, compare §7|prove arithmetic and step agreement by induction|clock-indexed model agreement, range and interval theorem|
|16 Protocol|B and role guard, Call, assert allowed transition, result, frame|role-state preservation and transition lemma per method|role projection and trace conformance|
|17 Refinement|Call code initializer and each concrete step with mapped observations, assert simulation or allowed stutter|initial and commuting-step lemmas, induction and rank|initial and step simulation of declared models, progress when required|

FR-485 gives no unbound frame check against a contract which already assumes the frame. Return no-contract-level-reading for that request. R05 L needs an independent model transition. For R07 never assume implementation post/frame to filter a bad actual outcome. Keep invariant initialization and all preservation members under one item. R13–14 use the full Cartesian product, no reachability filter or shared static storage. Empty premise in any required member is inconclusive. A model hyperproperty with existential lanes needs witnesses or a strategy respecting prefix dependencies. An arbitrary second call cannot implement existential choice. K finite enumerate existential completions within each preceding assignment with completeness checks, V prove a witness function under that prefix, L use dependent quantifiers. Keep FR-397 code items universal over named executions.

**Frame algorithm.** Expand CheckedFrameModification Field and Relationship plus creates, deletes and deletes_scoped against Entry and qualified owner identity. Resolve receiver, parameter key, foreign field, role and population before mutation. Compute differences over the union of old/new live keys, field presence, values and incident relationship tuples. Require every added key permitted and fresh, every removed key permitted and every required deletion gone. Compare every surviving non-authorized location by §3 including nested values, unchanged foreign instances and both ends. Validate new object shapes and referential integrity. Frame is about final abstract locations unless the checked claim also observes write events. In that case include intermediate writes, even if restored.

**Replacement and current CLI finding.** D fsl-cli/src/cli/commands.rs:1354–1435 uses providers, D src/registry.rs:439–488 registers a bounded integer generation manifest and model engines, F fsl-command/src/command/prove.rs:122 onward enters analyze. The built-in prove path cannot currently report any of C's no-call generators as a proof about user Rust. It has no such linked code check. An external provider is separate. Generate only publishes artifacts. Replace the following current C kani-gen/src/kani/generate paths as a unit.

|Old evidence|Replacement|
|---|---|
|precondition cover only, collection pre|R03 plus feasibility, no implementation credit|
|standalone invariant, value clause|R06 and R01 InputsOnly with explicit subject|
|direct collection quantifier, graph reachability|I/G under R01/02, require a bound Call for code agreement|
|scalar add/sub/mul/neg/div/rem/mod/implies oracle, enum/float compare, shadow two-leaf/composite, literal DFS corpus|qualification tests only, remove public verdict, real R01/09 needs Call|
|unit, result, state and collection post|R04 on all actual effects and results including unit|
|single-field state frame, preservation, constrained sequence|R05 whole location set, R07 complete operation census, R10 product|

**Runtime slots.** ProofJob carries type witnesses only. PreparedMember borrows PreparedContext with the existing packed observation/layout and phase/lane handles. The layout owner exposes checked iterators, lookup, slot-presence and identity projection without exporting private indices. Bind symbolic positions bijectively to those handles for each observation, and replay through that same projection. No second slot inventory. Equality, transport and upcast use identity independent of liveness.


### 7. Transition product, time and correspondence

Use one Product { lanes, initial, choices, captures, monitor, closure, goals, k }. Each lane holds concrete state, image, history, environment, event cursor and operation set. Start from every authorized initial state or arbitrary B state for one-step contracts. Draw length and eligible selections through caller-supplied positive k for FR-839, checking every prefix including the initial point. At each step draw each lane's operation, receiver, arguments, schedule and outcome choices independently. Evaluate guards before invocation. Reject an ineligible choice only after checking its demanded guards. Check terminal status over **all** alternatives. Preserve a prefix violation before pruning a nonextendible suffix. Snapshot, execute once per lane, view and validate effects, update histories, clocks and monitor from the observed tuple, then check ordered goals. No second predicted call. Store complete transitions including edge IDs, versioned monitor state and closure evidence. A wrapper at k=1 around an exact operation-contract retains its identity and result. A monitor or deeper search remains bounded even on finite types.

**Monitor.** F fsl-eval/src/automaton/mod.rs exports the property automata. Bind its atoms, guard order, polarity, counter transitions, activation state, pending windows, capture vector, past memory, Büchi sets and terminal transitions to typed blocks. Generate transition tables and checked atom programs from that source. Compare every step and closing verdict, including unresolved and fault positions, with layer-5 TemporalTrace, the independent authority. tl-mltl is cross-evaluation only. F eval owns product successors and fairness, F analyze explores, F replay validates. Admit every applicable activation and overlapping window. Capture immutable values on the original trigger. Reset only as its profile prescribes. Formulae are pointwise on positions. Keep false, pending, indeterminate, undefined and unavailable distinct.

* In FR-839 profile numbering, TP-1 event-position uses integer offsets. TP-2 fixed-sample checks origin and period and uses sample index. On a genuinely closed false-extension trace atoms outside the trace are false, constants unchanged, then evaluate compound logic. An open prefix is never forced closed by k.
* TP-3 timestamped-event compares exact ordered distances, including ties in admitted order and checked open/closed endpoints. No padded events. For horizon H (max nested sum of forward upper endpoints), require authority completeness and watermark through activation+H+margin, margin zero for exact time or twice uncertainty for a counter cover. Preserve decisive early results permitted by the profile. For unresolved closure retain pending. See S FR-091/092.
* TP-4 infinite-trace uses infinite positions, closed measured offsets, lower-bounded or unbounded operators and the profile's pre-origin atom rule. For position profiles let J be eligible offsets d. eventually = some p(i+d), always = all, until = some q(i+d) with p at every offset from lower endpoint through d exclusive, release = dual of until with both arguments negated. once, historically, since and triggered replace +d by −d in those four equations. For timestamped finite windows use eligible admitted instants only. Empty existential false, universal true. For S FR-416 model-time use exact accumulated delays or tick count × period, chronological prefix **from i** to witness exclusive for until even when lower endpoint is positive. Check time divergence when required. S FR-367 distinguishes unbounded past, lower-bounded past and false extension.
* AggregateAtom evaluates the filter then demanded projection in selected window order. Count selected positions, Sum exact values, Min/Max extremum, Fraction true/selected, Quantile nearest rank at checked level over ordered values. Visit oldest first and stop on the first demanded undefined observation. Below min_count return InsufficientData before comparison. Only Count and Sum admit min_count zero and yield zero on empty input. Use the one-based rank ceil(q × count) for 0 < q < 1. Apply Less, LessEqual, Equal, GreaterEqual, Greater threshold exactly. Carry exact numerator/denominator and any missing-observation witness. Compare against F fsl-eval/src/temporal/window.rs.

**Lassos and fairness.** Pick a loop start j<length. Require actual closing edge, equality of all continuation-relevant state (including environment and monitor, or a proved time-shift quotient), a repeatable schedule, and accepting sets on the loop of the negated property. A solver choice of repeated observations is insufficient. For each FR-362 transition identity enabled means effective precondition and existence of a frame/post successor, taken means matching actual edge. whole unions receivers and argument vectors, each splits every such identity. Terminal and closure stutter take none. Weak requires some taken or some disabled on loop, strong some taken or none enabled. For a fairness **premise**, discard nonfair loops only after validating observations. For a fairness **goal**, a closed violating loop refutes. A prefix cannot. L proves eventual-continuous enabled implies infinitely often taken or infinitely often enabled implies infinitely often taken respectively. A V scheduler lemma only addresses its named local property.

**SG-1..3.** Keep the directed multigraph with distinct edge identities, complete initial census, reachable vertices, discovered successors and open frontier. A bounded proof of closure enumerates all admissible outgoing combinations for each asserted closed vertex or supplies a checked exhaustive successor certificate. No sampled missing edge is negative evidence. S FR-390/391 define E(P) by reverse closure of P including length zero. Possible requires every initial vertex in E(P), AlwaysPossible every reachable Q vertex there. UniquePath counts distinct first-hit paths from each reachable X to Y. Make Y absorbing for counting, seed it at one, sum outgoing counts capped at two to least fixed point, retaining two predecessor chains. A reachable productive cycle yields two paths. A closed target-free trap from a required vertex, a distinguishing pair or undefined evaluation is decisive with replay. A positive witness, single path or unclosed frontier earns only BoundReached on K. Check deadlock-freedom as its own derived item, no fairness pruning for graph predicates. L uses inductive Reach and finite edge lists with endpoint and first-hit proof. V can prove local enabled-successor existence only. Replay a trap with its complete closure, including concrete state representations if abstraction is noninjective.

**Timing.** F spec/functional/FR-252-hand-timing-obligations-to-code-generation.md:35–90, S FR-252/255. KG-1 MonitorAgreement{plan,events} quantifies every observation sequence through events (setting default 8, distinct from product k), executes the production monitor and compares each prefix to TemporalTrace. KG-2 TickArithmetic{plan,width_bits,buffers,rate} checks overflow, wrap differences against exact elapsed ticks under declared max gap, and each plan buffer capacity under the admitted rate, including simultaneous endpoints and burst allowance. KG-3 TimestampContract{contract} proves the actual clause relating at least two named integer timestamp parameters of that contract. Resolve clock, epoch, interval, rate and observation IDs from the plan/contract. A fixed finite agreement theorem has only that extent. Searching for violations with a timing monitor is FR-839 bounded-only. KG-4 is a boundary, no fourth variant. elapsed_wall_time and wcet need measurement, no inference from proofs. Schedulability stays with F's schedulability engine and measured premises, synthesis supplies a candidate whose correctness must be independently checked.

**Protocol and refinement.** Compile the checked role projection as a transition table keyed by role, state, incoming action, correlation key and guard. Check queue heads, matching message and delivery IDs, payload type, retry/recovery branch, allowed next control, sent/consumed messages, returned token, effects and unrelated-key frame. Quantify every permitted interleaving and observable outcome. Use F fsl-engine-protocol projection, realization and finite replay for model obligations. Refinement compiles the authored population, object and relationship maps, assumptions, ensure clauses, history initialization/update and concrete→abstract step rows. Check mapped initial state, defined receiver/args, existence of an allowed abstract successor with related outputs or authorized stutter and frame. For finite existential matching K must exhaust abstract choices before failing, V supplies a witness, L proves existence. Hidden/history/any rows require the full paired transition system with sets of possible abstract states and synchronized history, never FR-485's per-step simulation. Model per-step queries read no Rust. Distinguish a failed simulation item from the composed refinement verdict. Use a decreasing rank for invisible transitions and discharge progress and fairness separately for liveness.

**Transfer.** Feed F fsl-replay-planner/src/planner/settle.rs exact FR-488 slot receipts for model theorem, initialization, transition simulation, frame, environment discharge, absence of infinite silent divergence, progress and scheduler/fairness correspondence where owed. Reject cross-subject receipts and cycles. ComponentComposition resolves every rely against matching guarantees, liveness dependencies and supplies using F's native composition rule, never assumes a circular guarantee. Missing proof or failed premise prevents transfer. A finite counterexample to one premise does not refute the composed implementation guarantee. Keep every assumption visible.

### 8. Proof templates and complete route matrix

These are generated code sketches with typed domain helpers from §§3–7. They specify proof shapes, not claims of successful compilation. Only Rust implements the system. Verus annotations and Lean text are emitted artifacts. K counters in these examples are semantic indices. Retain all implicit tool checks. Cover and unwind syntax must pass X1.

#### 8.1 Finite, exact, unbounded and structural calculations

```rust
#[kani::proof]
#[kani::unwind(5)]
fn vector_law() {
    let n: usize = kani::any();
    let xs: [u8; 4] = kani::any();
    kani::assume(n <= 4);
    kani::cover!(n == 4);
    let got = user::sum(&xs[..n]);
    let mut exact = 0u16;
    for i in 0..n { exact += xs[i] as u16; }
    assert_eq!(got, exact);
}
#[kani::proof]
fn exact_cases() {
    let (a,b,c,d): (i16,u8,i16,u8) = kani::any();
    kani::assume(b > 0 && d > 0 && reduced(a,b) && reduced(c,d));
    let x = user::less(a,b,c,d);
    assert_eq!(x, (a as i64)*(d as i64) < (c as i64)*(b as i64));
    let bits: u32 = kani::any();
    assert_eq!(user::flip(f32::from_bits(bits)).to_bits(), bits ^ (1 << 31));
}
```

```rust
verus! {
spec fn total(s: Seq<u8>) -> int decreases s.len() {
    if s.len() == 0 { 0 } else { total(s.drop_last()) + s.last() as int }
}
fn sum(xs: &[u8]) -> (r: u16)
    requires xs.len() <= 4,
    ensures r as int == total(xs@),
{
    let mut r: u16 = 0;
    let mut i: usize = 0;
    while i < xs.len()
        invariant i <= xs.len(), xs.len() <= 4,
                  r as int == total(xs@.take(i as int)), r <= 255 * i,
        decreases xs.len() - i,
    {
        proof { lemma_take_step(xs@, i as int); }
        r = r + xs[i] as u16;
        i += 1;
    }
    r
}
spec fn limbs(s: Seq<u32>) -> int decreases s.len() {
    if s.len() == 0 { 0 } else { s[0] as int + 4294967296 * limbs(s.drop_first()) }
}
proof fn scale_order(a: int, b: int, c: int, d: int, k: int)
    requires b > 0, d > 0, k > 0,
    ensures (a*d < c*b) == ((k*a)*d < (k*c)*b),
{ assert((a*d < c*b) == ((k*a)*d < (k*c)*b)) by(nonlinear_arith); }
proof fn flip_twice(x: u32)
    ensures ((x ^ 0x80000000u32) ^ 0x80000000u32) == x,
{ assert(((x ^ 0x80000000u32) ^ 0x80000000u32) == x) by(bit_vector); }
}
```

The generated lemma_take_step unfolds total at prefix i+1, proves drop_last and last by index extensionality and supplies the step equation. For unbounded signed addition relate carry + limb prefix to the mathematical partial sum modulo base^i, propagate carry from widened addition, normalize trailing zero limbs and sign, induct on remaining limbs. For decimal placement instantiate scale_order with 10^s and prove rounding by remainder cases. The flip lemma alone proves no implementation fact. Attach the bit law as ensures on the actual function and prove bit transport. For set/map loops use domain of processed prefix, pairwise key distinction and equality of lookups there. For bags track counts. For BFS maintain queue = discovered minus expanded, every discovered node has a path and all outgoing edges of expanded nodes have been checked. Lexicographic measure is unexpanded population and edges left on current node.

```lean
structure Q where
  n : Int
  d : Nat
  pos : 0 < d
def qlt (x y : Q) : Prop := x.n * (y.d : Int) < y.n * (x.d : Int)
def decEq (a b : Int) (s t : Nat) : Prop := a * 10^t = b * 10^s
def flip (x : UInt32) := x ^^^ 0x80000000
example : flip 0 = 0x80000000 := by decide
def limbs : List Nat → Nat
  | [] => 0
  | x :: xs => x + 4294967296 * limbs xs
theorem limb_step (x : Nat) (xs : List Nat) :
    limbs (x :: xs) = x + 4294967296 * limbs xs := rfl
def total : List Nat → Nat
  | [] => 0
  | x :: xs => x + total xs
theorem append_total (xs ys : List Nat) :
    total (xs ++ ys) = total xs + total ys := by
  induction xs with
  | nil => simp [total]
  | cons x xs ih => simp [total, ih, Nat.add_assoc]
```

For recursive sums generate a discriminator theorem per constructor and a child induction hypothesis for every recursive field. Text parser correctness uses the prefix lemma with scanner state and rejected suffix, JSON uses induction on node count with key-sorted object extensionality. Float arithmetic lemmas split classes before the finite significand proof, then compare rounded significand and exception bits with X. No appeal to real-number equality.

For a mathematical Integer backed by an unbounded limb vector, K can only check a named finite subdomain. This example checks two 32-bit limbs. An upper bound on input limbs does not restrict the output. The corresponding V carry step and L decomposition use a positive base and no length ceiling.

```rust
#[kani::proof]
fn carry() {
    let lo: u32 = kani::any();
    let hi: u32 = kani::any();
    let x = (hi as u128) << 32 | lo as u128;
    let r = user::increment_big(&[lo, hi]);
    assert!(r.len() <= 3 && canonical_limbs(&r));
    assert_eq!(decode_u128(&r), x + 1);
}
verus! {
proof fn carry_step(lo: int, hi: int, base: int)
    requires base > 0, lo == base - 1,
    ensures lo + base * hi + 1 == base * (hi + 1),
{ assert(lo + base * hi + 1 == base * (hi + 1)) by(nonlinear_arith); }
}
```

```lean
theorem carry_step (b h : Nat) :
    b + b * h = b * (h + 1) := by
  rw [Nat.mul_add, Nat.mul_one, Nat.add_comm]
theorem reflexive_decimal (a : Int) (s : Nat) : decEq a a s s := rfl
```

For FMA compute the signed exact sum of the product and addend at the smaller exponent before calling round. The following fragments show the finite branch for aligned integer significands. The class dispatcher in §5.2 supplies signed zero and exceptional results.

```rust
#[kani::proof]
fn fused() {
    let (x,y,z): (u32,u32,u32) = kani::any();
    let want = exact_fma32(x,y,z,NEAREST_EVEN);
    let got = user::fma_with_flags(x,y,z);
    assert_eq!(got.bits, want.bits);
    assert_eq!(got.flags, want.flags);
}
verus! {
spec fn fused_mantissa(x: int, y: int, z: int, p: int, q: int) -> int {
    x * y * p + z * q
}
proof fn align(x: int, y: int, z: int, p: int, q: int, k: int)
    ensures fused_mantissa(x,y,z,p*k,q*k) == fused_mantissa(x,y,z,p,q)*k,
{ assert(x*y*(p*k)+z*(q*k) == (x*y*p+z*q)*k) by(nonlinear_arith); }
}
```

```lean
def aligned (x y z : Int) (p q : Nat) : Int :=
  x * y * 2^p + z * 2^q
def fused (round : Int → Int → Nat) (x y z e : Int) (p q : Nat) :=
  round (aligned x y z p q) e
example (round : Int → Int → Nat) : fused round 3 4 (-11) 0 0 0 = round 1 0 := rfl
```

Here p and q in V are the powers of two themselves. Specialize the L parameter to the generated rounding definition, never an arbitrary interpretation in an imported theorem.

#### 8.2 Transition, graph, two-run, timing, role and simulation templates

```rust
#[kani::proof]
#[kani::unwind(9)]
fn product() {
    let mut p = draw_initial();
    kani::assume(p.admitted());
    let n: usize = kani::any();
    kani::assume(n <= 8);
    for i in 0..n {
        let op = draw_op(i);
        let g = guard(&p, &op);
        assert!(g.defined());
        kani::assume(g.value());
        let edge = invoke_and_observe(&mut p, op);
        assert!(edge.valid());
        p.monitor.advance(&edge);
        assert!(!p.monitor.decisive_bad());
    }
    if let Some(j) = draw_loop(n) {
        assert!(!p.closed_fair_accepting_negation(j));
    }
}
fn graph_check(g: &Graph, v: usize) {
    assert!(!(g.required(v) && g.closed_trap(v)));
    assert!(!(g.source_x(v) && g.first_hit_count_capped(v) == 2));
}
fn relation(mut x: State, mut y: State, a: u8, b: u8) {
    let rx = x.apply(a);
    let ry = y.apply(b);
    assert!(related(&x,rx,&y,ry));
}
fn tick(a: u8, dt: u8) {
    let b = a.wrapping_add(dt);
    assert_eq!(user::elapsed(a,b),dt);
}
fn role(s: &mut ItemState, a: u8) {
    let old = view(s);
    let token = user::authorize(s,a);
    assert!(allowed(old,a,token,view(s)) && old.audit == s.audit);
}
fn simulate(q: &mut Ring, x: Item) {
    let old = fifo(q);
    let r = q.enqueue(x);
    assert!(valid(q) && fifo_step(old,x,r,fifo(q)));
}
```

Each helper above other than product is a generated region under a proof entry with valid draws, B and covers as appropriate. Emit only the selected graph predicate, including an explicit undefined check. Bind the loop test to the actual fairness goal or property polarity. For KG-1 compare every observed output against the authority. For KG-2 tick input assumes gap below one modulus and matching width, otherwise the method needs more epoch information.

```rust
verus! {
fn two(x: &mut State, y: &mut State, a: u8, b: u8)
    requires ok(*old(x),a), ok(*old(y),b), coupled(*old(x),*old(y),a,b),
    ensures paired(*x,*y),
{
    let rx = x.apply(a);
    let ry = y.apply(b);
    proof { step_pair_lemma(*old(x),*old(y),*x,*y,a,b,rx,ry); }
}
proof fn prefix(t: Seq<S>, i: nat)
    requires i < t.len(), inv(t[0]),
        forall|j:int| 0 <= j < i ==> step(t[j],t[j+1]),
    ensures inv(t[i as int]),
    decreases i,
{
    if i > 0 { prefix(t,(i-1) as nat); preserve(t[i as int - 1],t[i as int]); }
}
proof fn local_graph(s: S)
    requires inv(s),
    ensures exists|e: Edge| enabled(s,e),
{ let e = choose_enabled(s); assert(enabled(s,e)); }
proof fn tick8(a: u8, d: u8)
    ensures a.wrapping_add(d).wrapping_sub(a) == d,
{ assert(a.wrapping_add(d).wrapping_sub(a) == d) by(bit_vector); }
// These wrappers rely on verified production method bodies in the same closure.
fn pay(s: &mut ItemState, a: u8) -> (r: Option<Token>)
    requires pending(*old(s)), a > 0,
    ensures allowed(*old(s),a,r,*s), s.audit == old(s).audit,
{ s.authorize(a) }
fn push(q: &mut Ring, x: Item) -> (r: Reply)
    requires valid(*old(q)),
    ensures valid(*q), fifo_step(fifo(*old(q)),x,r,fifo(*q)),
{ q.enqueue(x) }
}
```

Emit coupled only if authored. Otherwise use the original implication inside the goal. Instantiate prefix with the independently proved payload or monitor invariant, never the temporal acceptance predicate. Prove choose_enabled by explicit legal operation and post witness. For the queue, split full from nonfull, prove modular index distinctness for the unchanged prefix, append at tail or prove stutter, and handle dequeue by the suffix lemma.

```lean
variable {S A R : Type}
inductive Reach (step : S → S → Prop) (s : S) : S → Prop where
  | base : Reach step s s
  | next {x y} : Reach step s x → step x y → Reach step s y
def alwaysP (p : S → Prop) (t : Nat → S) := ∀ i, p (t i)
def often (p : Nat → Prop) := ∀ i, ∃ j, i ≤ j ∧ p j
def strong (en tk : Nat → Prop) := often en → often tk
def weak (en tk : Nat → Prop) := (∃ i, ∀ j, i ≤ j → en j) → often tk
theorem safety (p : S → Prop) (t : Nat → S) (h : p (t 0))
    (step : ∀ i, p (t i) → p (t (i+1))) : alwaysP p t := by
  intro i
  induction i with
  | zero => exact h
  | succ i ih => exact step i ih
def two (run : S → A → R → S → Prop) (rel : R → S → R → S → Prop) :=
  ∀ x a r u y b q v, run x a r u → run y b q v → rel r u q v
def tickLaw (elapsed : Nat → Nat → Nat) :=
  ∀ a d : Nat, a < 256 → d < 256 → elapsed a ((a+d)%256) = d
def role (run allowed : S → A → R → S → Prop) :=
  ∀ s a r u, run s a r u → allowed s a r u
def sim (m : S → A) (con : S → S → Prop) (abs : A → A → Prop) :=
  ∀ s u, con s u → abs (m s) (m u) ∨ m s = m u
theorem possible_now (e : S → S → Prop) (s : S) (p : S → Prop) (h : p s) :
    ∃ u, Reach e s u ∧ p u := ⟨s, .base, h⟩
```

Use sim's second disjunct only on authorized rows. For liveness prove the progress rank decreases until a goal or an enabled fair action, derive eventual occurrence by contradiction with weak/strong, then induct over obligations. For graph uniqueness prove existence by Reach induction and uniqueness by equality of first edges followed by path induction. Time-indexed monitor agreement uses list induction with buffer-content equality at each prefix. For protocol and two-run proofs introduce each execution, split transition constructors, substitute result and frame equations and apply the checked relational lemma.

#### 8.3 Matrix

Every entry is an executable recipe index. Take the S row from §3 including its child recursion, apply the R column of §6 to the §5 program and instantiate §8.1–2 under §4. Finish with §9. K/V/L means finite exhaustive code or input check, universal code or input obligation, checked model theorem respectively. KB/V*/L means bounded-refutation product, independent safety premise only, checked model theorem. V* cannot prove fairness, temporal acceptance or global graph claims by local induction. KT/V/L selects §7 timing with FR-839 cap on monitored search. For **any** column a deeper bounded search uses KB. No tool can turn InputsOnly into a code claim. Each cell includes the row's explicit generators, validity and lemma, the column's invocation, assumptions and goals, and the route's result ceiling. Thus S23×R05×V compares the post map domain and every value outside the allowed key set after the real method, by finite-map extensionality. A missing physical key law goes to the binding diagnostic, never a smaller key set.

|Shape|R01|R02|R03|R04|R05|R06|R07|R08|R09|R10|R11|R12|R13|R14|R15|R16|R17|
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
|S01 Boolean|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S02 Bounded integer|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S03 Unbounded integer|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S04 Rational|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S05 Decimal|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S06 Float|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S07 Quantity|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S08 Text|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S09 Bytes|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S10 JSON|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S11 UUID|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S12 Timestamp|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S13 Clock reference|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S14 Enum|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S15 Option|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S16 Record|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S17 Tuple|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S18 Union|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S19 Sequence|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S20 Set|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S21 Bag|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S22 Ordered set|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S23 Map|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S24 Reference|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S25 Population|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|
|S26 Arbitrary nesting|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|K/V/L|KB/V*/L|KB/V*/L|KB/V*/L|K/V/L|K/V/L|KT/V/L|K/V/L|K/V/L|

### 9. Run, confirm and settle exactly once

**Identity and lifecycle.** F carries the producer ObligationIdentity (NodeKey, ModelIdentity, ordinal) intact, plus kind, request_index, scope and ordered bindings with parameter IDs and domains. Preserve canonical ascending binding order where specified and an explicit bijection to source/ABI positions. Source span is diagnostic. Distinguish two kinds on the same clause. No digest replaces producer identity. Separately seal canonical package plus dependency closure and sidecars, checked law/profile and occurrence, manifests, shape and program, abstraction, source snapshot and body, target, compiler/cfg, template, artifact, tool binaries/options, limits, contracts, qualification receipts, expected covers/checks and replay schema. Include protocol correlation, temporal bindings, histories, path conditions, effects and type invariants. Authenticate artifact bytes against this material at every handoff. No edited context or certificate can discharge another claim. A Verus code member travels only as a linked operation-contract under FR-331 AC-91–94. Retain its named function, parent clause identity and exact scope. Input-only lemmas can support that member but cannot earn a code basis on their own.

D owns a private move-only state machine Requested → Admitted → Selected → Prepared → Emitted → Running → Classified → Confirming → Settled. Any active state can enter Stopping, then Settled. Each event borrows the sealed preceding receipt, exact member ordinal and unique run scope. Generate exits at Emitted with Generated after independent validation and publication, no verification credit. Prove uses the identical prepared program. F registry admits provider descriptors and selects original items. D starts tools and carries typed reports, never converts exit status into proof. F consumes the ordered required member inventory once. Reject unexpected, duplicate, missing, cross-item, reordered and late events. Publish result atomically after teardown. A batch may share immutable material but cannot loan one item's budget to another.

**One ceiling.** At proof intake create I ProofBudget (crates/process-runner/src/proof.rs:17–76). Effective deadline is the minimum of enclosing, requested and start+300 s. Effective memory is min(enclosing, requested, 16,000,000,000 bytes), including host and all simultaneous descendants, never 16 GiB. Preserve any stricter provider limit. Share original Cancel and first StopRecord. Run proof-specific host work inside an independently supervised memory scope from before snapshot acquisition. Reserve external retained inputs, output and supervisor storage against the same budget with StorageLease. Debit each physical allocation once. Gate process start until the remaining hard cap is confirmed at page floor, swap disabled, descendants inherit non-escapable containment. For nested scopes reserve their combined shares before launch. Verify scope readback and peak, baseline and memory.events. Without enforceable containment run no proof. Poll before growth, traversal, wait and publication. Bound logs, file counts, disk, stack, parser depth, witness bytes and search separately. Include solver, compiler, checker, version probes, replay and cleanup. Start teardown with remaining slack. On cancel, timeout, memory event or containment loss latch stop, prevent new work, kill entire scope, drain bounded output and reap descendants. Unconfirmed cleanup keeps reservations, late success loses. Record actual elapsed including overrun, effective and requested caps, aggregate peak and reason. No operation charge log, periodic work allowance or reset between phases.

**Non-vacuity.** Before expensive checking, solve the exact ordered prefix and full premise with the same finite constraints or a qualified solver translation. Check satisfiable assignments natively against F, including relation and aliasability. For universal domains a verified constructive inhabitant suffices. UNSAT with validated evidence gives CoverUnsatisfied/kani_vacuous_proof, unknown needs a separately validated witness or stays inconclusive. Do not skip prefix definedness obligations because a suffix is false. Record the actual selected entry, required success and reachable assertion covers in the final tool run. A zero-check, unreachable mandatory goal, failed unwinding assertion or absent required cover cannot prove. Separate an unsatisfiable invocation from a correctly defined false precondition item.

**Adapters.**

* K uses C kani-gen/src/kani/abi.rs:240–270, kani-run/src/kani/run/execute.rs:1–18, classify.rs and output/{report,playback}.rs. Probe installed Kani, CBMC and solver. Select exact qualified harness name, versioned flags, solver and explicit unwind (1..1024 if supplied) or recorded tool default. Check the worst reachable iteration including exit tests for **each** generated, library and user loop and recursive call. Keep unwinding, bounds, overflow and safety assertions enabled. Proof phase without playback reads the bounded exported report, matches every property and cover by harness and ID, refuses ambiguous/truncated results. On non-unwind failure run the sealed witness vector with playback under remaining limits. Require matching failed property set and source identity or WitnessDisagreed. Parse the complete retained transcript once with byte and value limits, select exactly one failed assertion playback for the requested harness, never a cover test. Decode typed values as data, never execute printed text. Reject trailing, missing or ambiguous blocks and incorrect lengths, signedness, byte order, padding, tags, draw counts or different property. Preserve the proof report and nested witness receipt.
* V uses C verus-run/src/lib.rs:102–138. Verify the exact emitted crate in confinement with pinned Verus, matching Rust, vstd and solver, fixed product.verus.solver_rlimit and no unwind option. Audit proof-dependency closure, body selection, absence of ignored failures and unapproved trust. Require all expected VCs including execution safety and termination and nonzero verified targets. An ObligationFailed has no concrete input. Search under the remaining original budget using K on the **same** program with explicit finite witness bounds, or enumerate native candidates in size then canonical order within configured search bound. Test actual premises and goal. Record search provider separately. Reuse the native observation from a validated native search hit as the single confirmation, never invoke again for display. A failed lemma, failed search or spurious model stays verus-obligation-unproved. Search success can only refute. A failure to prove is never itself a witness.
* L preserves F fsl-export/src/evidence/{settle.rs:443 onward,lean.rs:22–152}. Generate ASCII deterministic names by FR-814, rederive the identical module in confinement. Extend target kind to Positive (Ob_m), Negative (Bad_m w for a concrete admitted witness plus proof it entails ¬Ob_m), and Segment (Covers_m b, exact predicate over the explicitly enumerated finite subdomain, with membership and enumeration completeness). Embed witness or bounds as closed constants in the **generated** target before checking. For infinite counterexamples use certified repeatable lassos or justified finite traps. A missing theorem or arbitrary negation without replay data is inconclusive. For a finite search use a Rust-produced exhaustive enumeration and generate Pf_m by case splits and kernel reduction of the closed checks, using balanced conjunction trees and proved range partitions. For inductive cases emit structural base/step proof applications, congruence, rewriting and declared lemmas as in §8, or accept a supplied Pf_m for the identical statement. No unproved lemma becomes an axiom. Check copied olean as data, require exactly Init and the obligation module imports, FslArtifact.Pf_m a universe-free theorem of the exact target, safe declarations, no extra axioms beyond propext, Classical.choice and Quot.sound. No sorry, native_decide or untrusted initializer. Run existing lean4checker replay and transitive axiom inspection inside the same scope. Missing checker, forged dependencies, changed module, added axiom, different theorem, stale bounds and resource stops earn no proof. Report mapper fidelity, assumptions and tool versions. Only the model receives credit.

```lean
-- Tiny closed-instance examples of the three theorem shapes, in separate artifacts.
def Ob_m : Prop := ∀ x : Bool, (!(!x)) = x
theorem Pf_m : Ob_m := by intro x; cases x <;> rfl
def Bad_n : Prop := (false : Bool) ≠ true
theorem Pf_n : Bad_n := by decide
def Covers_p : Prop := [0,1,2].all (fun n : Nat => n < 3) = true
theorem Pf_p : Covers_p := by decide
```

For Bad_n the target module fixes the broken Boolean assertion at false. For Covers_p it fixes precisely the displayed prefix. Production targets also include the membership, implication and enumeration obligations above.

**Confirmation.** A ReplayNeed is Inputs(original named values) or Invoke(member, ordered execution records). Invoke carries draw, pre-image, arguments, choices, writes, result/error, post-image, monitor, timestamps, edges and loop/closure data as applicable. C converts via §3 once, verifies against the original domain and seal, then runs the real production snapshot natively exactly once for each owed observation in fresh isolated lanes, preserving state within a lane. The proof execution and witness extraction are distinct from native confirmation. Reconstruct nondeterministic inputs, never inject a predicted output. Compare actual view and complete effects with the candidate. F re-evaluates the *original* occurrence including definedness, premise order and failing site, checking native trace, trap closure or all relation components. Inputs and Lean use F model execution only. Report FSL names and images with a private sealed physical replay attachment. Malformed input, wrong source/context, domain mismatch, changed verdict, holding replay, unlike failure site, incomplete observations or failed execution give evidence failure/inconclusive replay-parity. Preserve both observations. No retry to fish for a different outcome.

**Final vocabulary.** K Proved = exhaustive declared finite scope with complete covers, named ranges and unwind evidence. V Proved = all universal obligations over actual binding discharged. Both are uncertified with explicit basis. Include the FR-331 Verus function path and tool name/version/options and K check counts and domain evidence. L Proved = checked model theorem, trusted mapper, conditional assumptions displayed. A checked finite segment without full coverage is Bounded, never promoted. A reproduced ordinary violation is Refuted. For KB only, decisive replay is Falsified and clean completed search through k including pending monitor is BoundReached. An unwind failure, missed coverage, partial Cartesian product, timeout, missing verdict or solver limit is Inconclusive with typed cause (retain wire incomplete/limit-reached). No valid run where a bound is necessary, binding absent, measured limit exceeded or backend meaning unavailable receives a located refusal, never proof credit. Invalid request, malformed evidence and tool faults retain their own diagnostics. Require-certified cannot upgrade uncertified/trusted evidence. Aggregate all mandatory members, preserve every cause and failed member, never publish success until complete. First stop wins, otherwise validated decisive violation wins over an unrelated open member where the rule admits it. A conflicting proof and confirmed violation of the same claim is an evidence discrepancy requiring quarantine.

### 10. Qualification, scale and experiments

One private AgreementRow binds operation/version, selected law, ordered types and domains, intermediate and result sets, representation, stop/undefined semantics and observational equivalence, X production definition, emitted template, dependency closure, solver/machine versions and controls. Construct Qualified only after mechanical containment and a checked equivalence proof or exhaustive exact finite comparison over that complete domain. Prove result, flags, errors, rejection, prefix evaluation and storage behavior wherever observable. Negative controls must fail. If any premise changes or is absent use Exact or the equivalent qualified route. Compare independently against F at the conformance boundary, including FR-014-AC-6 TC-187 quantity vectors, without importing eval into C. A proof of one machine fragment licenses no other fragment. Seal table and template digests and invalidate dependents transitively.

**SMT qualification.** Keep FR-837 qualification separate from K/V/L proof credit. Consume the same sites and laws. Translate bounded Q to canonical reduced pair candidates, D to exact coefficient/scale candidates with a retained representation index even for equal values. Sort pairs numerically then by representation, bound the whole request by smt_encoding.max_candidates, reject excess before emitting any pair or partial script. Encode finite relations by table of exact outcomes, Boolean success/definedness tags and constrained result selection, linear scale factors by integer equations, no floating approximation or unconstrained division. Closed tuple parity uses argument-only reader even with unread state fields. Compare positive and complementary probes and original native causes separately. Support production scalar, model, temporal, base and induction step with the same qualified fragment, preserving original paths and repeated Rational range endpoints. Record each supported logic, certificate coverage by FR-314 and any uncertified result. No certificate substitution. For records use product fields, collections bounded arrays with prefix guards, text equality normalized scalar vectors, each independently qualified under FR-837. Missing result, contradictory solver answers, decode or parity mismatch block that row.

**Cost model, not measurements.** Generate specialized straight-line code for selected fields, no package parsing or hashing inside symbolic execution. Share immutable subterms within a dominance region. K finite layout uses W active and padding bits, linear scans O(n) comparisons, pairwise uniqueness O(n²), keyed canonical compare O(n) after verified formation, BFS O(V+E) visits plus lookup costs, product O(k × lanes × step size) unrolled copies before solver branching. Cross-products, nonlinear multiplication, symbolic indexing and nested scans can dominate. V exposes one prefix lemma per iteration shape, triggers on actual indexed reads and isolates nonlinear or bit-vector obligations. L uses structural recursion and factored lemmas to avoid reducing a whole search in the kernel. These are construction costs and proposed mitigations. No runtime guarantee follows. Predict 4–10 GB compile for prepared subject and up to 14 GB whole 1001-case run as hypotheses only. Measure the composite equality circuit separately, including canonical identity and live pair storage. Revalidate old C kani-gen/src/kani/tractability.rs rows at the new cap and cohort.

**All tool feasibility and performance assumptions are unverified on the release pins.** The following is the complete experiment register. Every trial is a separate proof under §9 including compilation and replay, ≤300 s and ≤16,000,000,000 aggregate bytes. Record input and source digests, cold and warm results, diagnostics, versions, effective unwind, checks, per-stage times, total and peak. A passing capability needs every stated healthy result and rejection or replay of every adverse control within both caps. A measured miss records the exact tuple and cause, disqualifies that encoding at that tuple and requires the indicated replacement and rerun. Never interpolate a refusal to another domain.

|ID|Pinned experiment and required observation|If it fails|
|---|---|---|
|X1|Kani/CBMC exact harness, report, covers, stubs, recursion, unwinding and playback. Exercise loop 0,1,4 at exact and one-short unwind, false guard, panic, wrong stub, duplicated/truncated transcript and two failing harnesses. Require no false proof and exact draw order.|Inline, split independent harness reports under one budget, preserve all checks.|
|X2|K scalar and composite crossover. Sweep width 8,16,32,64,128 and counts 0,1,2,4,8,16 with depth 1,2,4. Include 1001-value clause and 999 mutant, mixed frames, signed Q, Decimal products, set uniqueness, map key collisions, nested JSON and equality. Locate first failing size and test neighbors.|Use proved narrower intermediates, canonical order or V for identical claim.|
|X3|X and K IEEE all eight operation groups for both widths, five exceptional classes, signed zeros, ties, subnormals, NaN payloads, flags, FMA double-round control and known wrong f32 division. Compare host where deterministic. V f64 add/mul finite non-NaN-result bridge, 1 and 2 wrong operand controls, inspect all four assumed rules and test outside guard.|Use proved bit kernel. No full native row from a guarded proof. Record neither tool if actual native semantics cannot establish it.|
|X4|Production source closure with imports, derive, macro, private constructor, trait generics, aliasing, Ok/Err, mutable global, panic, cfg replacement, polling and cancellation. Compare K, erased V and native body identity and call/effect logs.|Use checked in-module adapter, explicit executor or validated synchronous refinement. Exclude only genuinely unsupported semantics.|
|X5|V pin checks int/Seq/Map, mutually recursive views, carry arithmetic, gcd, scale, Unicode/JCS, quantified frame, loop termination and verified callee reuse on actual code. Mutate bound, decreases, hidden field and post. Include solver-limit and undischarged counterexample search.|Generate explicit induction/trigger lemmas, use K for equivalent finite claim.|
|X6|Lean pin, Init only. Build every constructor, nested recursion, exact shifts, positive, concrete negative, segment and lasso, user theorem and generated proof. Tamper target, extra import, axiom and witness. Require structural rejection and checker success only for genuine artifacts.|Use explicit recursors and kernel proof terms, split proof into lemmas in the same module.|
|X7|TP-1..4 and dense time, k=1,2,4,8, interval boundaries, closure, all lasso fairness modes, SG trap/pair/open, tick wrap, role and queue. Compare automaton with TemporalTrace on all small words and model checker on complete graphs. Mutate clock, closure and progress.|Repair transition table or use checked equivalent product, never weaken horizon.|
|X8|Scope test forked workers, retained host allocation, checker inspection, output flood, timeout during witness and kill race. Demand page-floor readback, bounded aggregate peak, no survivors or late success. Inject refused reservation and allocation failure.|Require functioning supervised scope before enabling execution.|
|X9|Catalog and solver join. Mutate every constraint and law, compare same-domain native and solver probes, exact cap and cap−1, repeated endpoints, forged certificate and wrong package. Require complete independent parity and exact failure class.|Keep direct owner evaluation, quarantine failing translation.|
|X10|Installed CLI cohort runs the entire §8 matrix and operation signatures from source and package. Verify version drift, old shadow controls, clean-machine docs and outcome identity.|Repair publication, binding or adapter and repeat affected qualification.|


### 11. Release controls and five complete walks

These are acceptance specifications for the released CLI under this decision. No run is represented as having occurred. In each command the native-prove/1 request selects the indicated source or strict V2 package, claim and kind, and options.crate = ./Cargo.toml for the user's single library with options.toolchain naming the installed matching entry. Repeat from both input forms, compare member identity, text, JSON, exit code, actual options, certification and replay count. Each uses §9 from intake to teardown, with explicit covers and an independently changed Rust body for the negative control.

1. `fsl prove deposit.json` — S02 R04 K. Select Wallet::deposit(amount) with balance fixed at 0, amount 0..1000, result u16. Resolve the original module and cents view, draw the complete interval and assert resulting cents = entry + amount and matching return. Check the pipeline-compiled function, including the authored FSL function node in crate::subject when it supplies the expected side. K healthy needs all 1001 values symbolically covered. Mutate only amount 999 to deposit 998. Require failed property and same witness, decode amount=999, native one-call observation 998, F compares 998 to 999 and reports Refuted. Retain exhaustive test evidence until symbolic controls pass.
2. `fsl prove withdrawal.json` — S16 R05 V. Select the real Wallet::debit over 0..1000 cents and amounts, both audit values, allowing cents alone. Prove error/success split, untouched audit, and representation on each exit. Healthy yields uncertified Proved with range. Mutant resets audit on insufficient funds. Search the same bounded program after failed ensures, replay balance 0, amount 1, audit 1 once, observe Err and audit 0. F reports the unauthorized location and Refuted. No hit means Inconclusive. Repeat same function under K with identical scope.
3. `fsl prove relation.json` — S14 R14 K. Bind two independent copies of a method quoting an ordered Low/High enum. Assert equal tier and equal amount imply equal result, with separate valid cache bits and legal inputs on each side. Draw both full products including unequal inputs. Cover the antecedent. Correct body ignores cache and proves. Mutant adds one for High when cached. Reproduce High/High at amount 1 with opposite cache bits and outputs 1 and 2 by one native call per lane. F confirms relation failure on the two images. No previous-state reachability assumption.
4. `fsl prove brake.json` — S19 R10 KB. Select production decoder and controller transition, k=3 and event-position monitor. Exercise decoded speeds 17,18,19, validity true/false and fresh/stale ticks. Fixture requires brake on a fresh valid speed ≥18 and the declared fail-safe on stale or invalid input. Bind the fixture's actual decoder and stale threshold in the request. Check each prefix and closing flag. Healthy gives BoundReached. Change ≥ to >. Replay the event at 18 and retained prefix through each owed call, compare observed brake=false to TemporalTrace, report Falsified at that tick. Also mutate decoder, stale check and validity branch independently.
5. `fsl prove queue.json` — S15 R17 K. Map Ring head 0 or 1 and size 0..2 to active slots (head+i)%2 with Some(A/B), inactive None. Both heads × seven sequences = 14 concrete states. Check initial mapping, enqueue A/B and dequeue, 42 cases (12 successes and 16 full for enqueue, 12 successes and two empty for dequeue). Full/empty stutter. Clear removed slot. Require all rows for Proved. Mutate omitted head wrap at head 1. Replay a length-two state [A,B] there and dequeue once. The observed head still points to a cleared slot. Confirm invalid representation and mapping failure at that row, Refuted. Export the independent model simulation via §9 L and test positive, counterexample and bounded targets without credit to Rust.

Also measure R16 authorize(&mut ItemState, amount: u8) → Option<Token> on Pending, balance 0..7, amount 1..3 and audit 0..1. Enumerate lexicographically, 24 pairs and **48 invocations**. If amount≤balance require debit, Authorized and Some(Token{amount}), otherwise None and unchanged. Preserve audit. Mutate token by one and separately write audit. Require replay. For both this and the ring attach FR-838-AC-9 records with exact snapshots, encoding, counts, bound functions, tool/version, result, replay, elapsed and peak. Provide clean installation guide and real quoin_measurement::verify::verify example exercising bounded strings and collections, ConfigVersion, deposit and withdrawal on both tools.

**Additional acceptance obligations.**

* Retain original typed StageLimits and dependency packages at F admission. Authenticate before operand projection. Use public F typed access, no C reconstruction. Borrow F's packed observation interface (fsl-eval/src/simulation/model/packed.rs:17–46 describes scalar packing and canonical fallback). Make key-based access work through either underlying storage. Resolve local protocol target before imports. Check missing local despite matching dependency, wrong tag, unequal type, changed target/package and exact original locus. User hints are checked ghost annotations attached to the resolved Rust loop or function in the captured crate. Reject proof-only body switches.
* S FR-196:87–156 permits state_constraint only for linked bounded K invariant preservation. Bind checked node and claim occurrence in that context without execution point. Include both in scope, source map and replay. After B evaluate for **every** context object or root. False excludes, undefined anywhere refutes definedness via InputsOnly with receiver, population, concrete args, null result/post and exact inner cause before invocation. All defined but no admitted pair is vacuous. Never restrict initialization. Require input type invariants and assert every output type invariant including mutated arguments. Apply pre-run feasibility to nonvacuity, warn only for result-independent tautologies. No generic rejection of true formulae.
* Keep F ADR-018's TP-1 reachable invariant, TP-2 bounded MLTL, TP-3 LTL safety and TP-4 liveness classification independent of FR-839's four observation profiles. Record both fields. Test permitted combinations and reject invalid pairings. C FR-019 cites F ADR-018/019/022 (bounded amendments F #6890) and ADR-026. Include XC-2..5 and genuine producer integration. Distinguish code step, model temporal and correspondence.
* Run FR-331-AC-91..94 and FR-833-AC-23..25 positive/refusal vectors, bound-only registration, BACK-022 missing member, BACK-006 supplied fsl replay without a solver launch, PROOF-04 wrong context/certificate, all six historic clause-kind mappings, nested imported contexts, and a source four-clause case with impossible invocation and independent post/frame/invariant mutants. Preserve exact precondition definedness. Author requirement and test tags for every new signature and rule before implementation. A stale measured row is ignored. Exercise allowed row, measured full-width Decimal multiply rejection if reproduced, pure relational and multi-operation rows. Report operation, width, row and version for every measured refusal.
* Preserve C FR-015-AC-95..102,105..111,132,151 controls including graph and collection final retirement, actual dependency and profile mutations. Delete generate_bounded_kani_corpus_case. Run the integration exemplar and installed mutant corpus. Include Boolean OrderedSet length 2 distinct vs repeated and uniqueness mutant. Test all 12 FR-035 caller Text cases at published bounds through X admission with direct and generated agreement, covers, mutations and live size/stop observations. Separate X carrier proof and independent host differential from C consumer evidence. Retain the wrong f32 division as a quarantine control.
* For wide integer arithmetic use X checked native intervals and reserved limbs instead of charging arbitrary integers (4 GB planning target). Composite equality uses admitted identity outside the circuit and bounded pair state for real comparison (12 GB). The deposit fixture uses lossless offset and proved summaries (14 GB). The bound function uses prepared projection before compile (4–10 GB). These are X2 predictions, require current proof-wide measurements before adoption. Measure callee reuse on and off. Count comparison pairs only as an observed semantic traversal test, never a budget.
* Preserve composite FR-025-AC-9, FR-029-AC-17,20..27 and FR-033-AC-2..6,8,10,19. Bind every leaf and run/domain/content identity. Check exact, tightened, omitted, unbounded, unknown/duplicate keys, enum variants and whole domains on the installed route. Execute actual emitted code with native pair observations, changed bytes/context/limits and body-only mutant. Distinguish malformed out-of-range playback from well-formed inputs that reach native refusal, including RefusedInput. For TC-057 capture a genuine completed allocating result and its first real QSV membership StorageRequest at the shipped signature. Deny it separately as AllocationDenied and CapacityExceeded through the public reservation boundary. Preserve BodyFailure::QsvEnvironment and CallFailure::Body, payload, site and prior events. Verify healthy, wrong value, Undefined, Refused and Incomplete. No invented request or production hook. Allocation-free cases have inspection credit only. Attach review and native integration evidence.
* Generate the full acceptance manifest before coding from the sealed shape/rule/tool enums. Compare keys with the H manifest, verify S26 with multiple recursive combinations. For each concrete catalog signature test positive and discriminating negative including short-circuit skips, reached faults and invalid laws. For every matrix cell test healthy and broken outcomes through installed tools or the exact impossibility plus covering route. Require independent review, versioned reproducible commands and real measurements. No generated-only success, measured miss disguised as support, or refusal for a representable case.

### 12. Traceability appendix

Line numbers below refer to the 972-line legacy acceptance inventory dated 2026-12-27. Each number denotes one complete quoted criterion, including all its subclauses. Each group inherits §11 release controls and §9 disposition tests in addition to the specific sections shown. Scope changes inside mixed quotations are itemized below. A mapping assigns a requirement, never execution credit.

|Legacy key|Quoted lines|Destination or reason|
|---|---|---|
|IR-1657|No quoted AC|§2 retire reference renderer, §10 preserve differential tests.|
|IR-1485|34|DROPPED — Retired test-tag set.|
|IR-1490|41|DROPPED — Process inspections cannot earn Kani proof tags.|
|IR-1486|48|DROPPED — Standalone historical tagging retired. Preserve FR-025 behavior in §11.|
|IR-1488|56|DROPPED — SMT certificate tests belong to §10, no Kani credit.|
|IR-828|No quoted AC|§10 TC-187 stays in integration.|
|IR-15|72, 76, 81, 85, 89|§2, 3, 6, 9|
|IR-598|97|§2, 5, 10, 11|
|IR-1526|105, 109, 113, 117, 121|§10, 11|
|IR-1436|129, 134|§10, 11|
|IR-1671|144, 146, 148|§4, 6, 8, 11|
|IR-1672|155, 157|§4, 6, 8, 11|
|IR-1668|164, 166, 168|§4, 9, 11|
|IR-1665|174, 176, 178|§2, 3, 6, 9|
|IR-1701|187, 189, 191, 193|§2, 3, 6, 9|
|IR-1693|200, 202, 204|§2, 3, 6, 9|
|IR-948|210|§4, 6, 8, 11|
|IR-32|219|§4, 6, 8, 11|
|QSL-4334|227, 229, 231|§4, 9, 11|
|QSL-1881|240, 242|§4, 6, 8, 11|
|QSL-1881|244|DROPPED — The historical blocker tracked sequencing and imposed no behavioral condition.|
|IR-1673|255, 257, 259|§4, 6, 8, 11|
|IR-266|266|§4, 6, 8, 11|
|IR-260|274, 276, 278, 280, 282|§1, 3, 5, 8, 10|
|IR-1676|289, 291|§4, 6, 8, 11|
|IR-1677|297, 299|§4, 6, 8, 11|
|IR-1710|306, 310|§2, 4, 9, 11|
|IR-1710|308|DROPPED — Generic tautology refusal conflicts with valid value theorems.|
|IR-1694|320, 322, 324|§4, 6, 8, 11|
|IR-1447|331, 333, 335|§2, 5, 10, 11|
|IR-263|345, 347, 349, 351, 353|§1, 3, 5, 8, 10|
|IR-261|361, 363, 365, 367, 369|§1, 3, 5, 8, 10|
|IR-259|377, 379, 381, 383, 385|§1, 3, 5, 8, 10|
|IR-258|392, 394, 396, 398, 400|§1, 3, 5, 8, 10|
|IR-1678|408, 410, 412|§1, 3, 5, 8, 10|
|IR-1679|420, 422, 424|§4, 9, 11|
|IR-1680|432, 434|§1, 3, 5, 8, 10|
|IR-1681|443|§1, 3, 5, 8, 10|
|IR-1697|450|§10, 11|
|IR-1695|459, 461, 463|§4, 6, 8, 11|
|IR-1698|470|§1, 3, 5, 8, 10|
|IR-1452|478, 480, 482|§2, 5, 10, 11|
|IR-1451|490, 492, 494|§2, 5, 10, 11|
|IR-1446|502, 504, 506, 508, 510|§10, 11|
|IR-1453|521, 523, 525|§2, 5, 10, 11|
|IR-1455|533|§2, 5, 10, 11|
|IR-837|542, 544|§10, 11|
|IR-93|553|§2, 3, 6, 9|
|IR-264|563, 565, 567, 569, 571|§1, 3, 5, 8, 10|
|IR-1684|579, 581|§4, 5 G, 6, 11|
|IR-1235|588, 590, 592, 594, 596|§10, 11|
|IR-1683|604|§1, 3, 5, 8, 10|
|IR-1567|613, 615, 617, 619, 621|§4, 9, 11|
|IR-1457|629, 631, 633|§4, 5 G, 6, 11|
|IR-1460|640|§2, 5, 10, 11|
|IR-1449|648, 650, 652|§1, 3, 5, 8, 10|
|IR-1450|659, 661, 663|§1, 3, 5, 8, 10|
|IR-1458|670, 672, 674|§4, 6, 8, 11|
|IR-1127|681, 683, 685|§10, 11|
|IR-806|694, 696|§4, 9, 11|
|IR-1686|707, 709, 711|§2, 4, 9, 11|
|IR-1687|720, 722|§2, 4, 9, 11|
|IR-1685|729, 731|§2, 4, 9, 11|
|IR-695|739, 741|§2, 4, 9, 11|
|IR-1699|749, 751|§2, 4, 9, 11|
|IR-1548|758|§2, 4, 9, 11|
|IR-1509|765|§2, 4, 9, 11|
|IR-1106|773|§4, 9, 11|
|IR-269|781, 783, 787|§2, 4, 9, 11|
|IR-269|785|DROPPED — Named Make targets retired. Installed corpus and mutation controls remain in §11.|
|IR-269|789|DROPPED — Aggregate CI gate superseded by targeted checks and release evidence.|
|IR-92|797|§4, 9, 11|
|IR-1690|809, 811|§6, 7, 8, 11|
|IR-1688|818|§4, 9, 11|
|IR-1689|825, 827, 829|§6, 7, 8, 11|
|IR-765|836|§6, 7, 8, 11|
|IR-517|843|§6, 7, 8, 11|
|IR-518|No quoted AC|§7 KG-1..3.|
|IR-1691|857|§6, 7, 8, 11|
|IR-1496|867, 869|§6, 7, 8, 11|
|IR-1466|879, 881, 883|§6, 7, 8, 11|
|IR-1468|891|§6, 7, 8, 11|
|IR-1465|899, 901, 903|§6, 7, 8, 11|
|IR-1461|910, 912|§6, 7, 8, 11|
|IR-1462|923, 925, 927|§6, 7, 8, 11|
|IR-1467|934, 936, 938|§6, 7, 8, 11|
|IR-1463|945, 947, 949|§6, 7, 8, 11|
|IR-1464|956, 958, 960|§6, 7, 8, 11|

**Mixed clauses and precedence.** Keep the substantive tests in every mapped quote. DROPPED within them are V1-specific entry points, old dependency sequencing, twice-run or aggregate gates, PR counts and “all project tickets Done” (97,157,210,219,266,274–400,533,563,640,685,696,773,781,836,843,891). The shared program, targeted tests and V2 release manifest replace those process conditions. Keep named architecture decisions and their approval as specification work. Retire work/Meter comparisons at 542,592,758 and preserve observable size and storage stops. Replace 30 minutes, 600 seconds and 16 GiB wherever inherited with §9. At 266 and 306 keep nonvacuity, replace cover-only precondition semantics by R03 and drop mandatory anti-tautology. At 881,891,936 preserve bounded verdicts only for actual searches. Exact one-step products and timing theorems follow §§6–7. No narrower historical unsupported list overrides a representable route. The monitor question is settled by FR-838. Witness minimization is outside the requested replay contract.

Audit totals are 126 historical entries, 42 Done outside the audit, 77 Duplicate and 7 Canceled. All 84 headings accounted for, three with no quoted criterion. **205 quotes = 197 mapped + 8 wholly dropped.** Partial replacements are identified above and counted once as mapped.

## Consequences

Every provider must preserve the same original obligation, argument domains and evidence dependencies. A change to an operation law invalidates dependent material on all three routes. The finite layout costs space even for unused alternatives. The cost buys deterministic playback and a checkable completeness condition. The shared representation introduces a dependency on the checked language below export and generation, so its API must remain independent of any tool.

## Alternatives Considered

* Separate family generators make local optimizations easy but allow replay and proof to disagree on domains.
* Encoding every input as a serialized package copies the reader and normalization machinery into the symbolic circuit and obscures source positions.
* Using a model theorem as evidence for Rust skips exactly the representation, effects and progress obligations needed for transfer.
* A single bounded checker cannot discharge induction over an unbounded domain. A deductive verifier alone cannot turn a failed proof into a reproducible input.

## Coverage and remaining uncertainty

The checked source inventory contains 23 ValueType variants, 22 Value variants, 17 CheckedTerm constructors, 15 CheckedLiteralValue variants, 16 LiteralKind entries, 24 ApplicationOperator classes and 198 unique catalog identities with 22 constraint kinds. The evaluator adds 76 production NodeKind forms. The route matrix has 26 × 17 = 442 intersections, each naming three methods, or 1,326 tool cells. There are 338 K/V/L, 78 KB/V*/L and 26 KT/V/L intersections. No blank cells.

These are design counts. Tool behavior, cost estimates, the compiler equivalence check for expanded Rust, native float bridges, scheduler completeness, witness reconstruction and kernel resource use remain unverified on the selected releases. Section 10 gives the deciding experiments. Neither a code sketch nor a fixture count establishes implementation coverage. In particular, the measured role and ring records remain outstanding.
