# Filament V1 atomic capability inventory

This is the master list of capabilities that Filament V1 specifies. The
older 51-row matrix in `proposals/filament-v1/capabilities.md` is a historical
crosswalk; it does not remove or combine a row from this inventory.

## Inventory contract

Each row is atomic: it names one independently observable semantic, product,
analysis, integration or integrity obligation.

`Required` is product scope. `Integrity` is required behavior that rejects an
unsound claim, authority violation, unbounded request or prohibited side effect
with a typed, located outcome.

## 1. Source, package and identity

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-SRC-001 | Use native Filament as the sole editable formal-clause language. | Required | V1-001 |
| V1-SRC-002 | Select an exact language edition independently of profiles and wire formats. | Required | V1-001, V1-051 |
| V1-SRC-003 | Select an exact, ordered profile bundle. | Required | V1-001, V1-051 |
| V1-SRC-004 | Link state, temporal, protocol and analysis declarations into one package. | Required | V1-001, V1-040 |
| V1-SRC-005 | Preserve exact source bytes. | Required | V1-002 |
| V1-SRC-007 | Preserve lexical spans through parsing, linking, lowering and results. | Required | V1-002, V1-005 |
| V1-SRC-008 | Import one exact domain package by identity; the package's `model_root` node records its identity. | Required | V1-002, V1-003 |
| V1-SRC-009 | Bind qualified source names to typed domain declarations without inventing identities. | Required | V1-002, V1-003 |
| V1-SRC-010 | Keep semantic, source, artifact, run and evidence identities distinct. | Required | V1-002, V1-041 |
| V1-SRC-013 | Discover edition, profile, declaration-family and consumer features exactly. | Required | V1-051 |
| V1-SRC-014 | Extend a typed declaration or semantic family through an explicit extension boundary. | Required | V1-051 |
| V1-SRC-015 | Reject unknown syntax, profiles and feature spellings with a located typed cause. | Integrity | V1-005, V1-051 |
| V1-SRC-016 | Define an extension definition's grammar schema and typed-node schema, and refuse a missing member, a keyword or node-kind collision and a dependency cycle. | Integrity | V1-051 |

## 2. Type and model system

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-TYPE-001 | Resolve one declared type universe, from spec artifacts and native value types, across all semantic families. | Required | V1-003 |
| V1-TYPE-002 | Represent total Boolean values without truthiness coercion. | Required | V1-004 |
| V1-TYPE-003 | Represent inclusive finite signed-64 integer domains. | Required | V1-010 |
| V1-TYPE-004 | Represent exact normalized rational domains. | Required | V1-010; reserved `Rational` |
| V1-TYPE-005 | Represent bounded decimal syntax through exact, non-floating semantics. | Required | reserved `Decimal`; scope census |
| V1-TYPE-006 | Represent text values and their exact comparison domain. | Required | V1-014 |
| V1-TYPE-007 | Represent enumerations with declaration-qualified member identity. | Required | V1-014 |
| V1-TYPE-008 | Represent quantities with explicit dimensions and units. | Required | V1-004, V1-014; prose census |
| V1-TYPE-009 | Convert compatible units exactly and reject dimension or precision loss. | Required | prose census |
| V1-TYPE-010 | Represent independently authored presence, absence and explicit null. | Required | V1-013 |
| V1-TYPE-011 | Represent lower and upper multiplicity independently of presence. | Required | V1-013 |
| V1-TYPE-012 | Represent typed fixed records and tuple values. | Required | V1-014; reserved `tuple`, `Tuple` |
| V1-TYPE-013 | Compare records structurally under an explicit type-owned equality rule. | Required | V1-018 |
| V1-TYPE-014 | Represent finite ordered duplicate-preserving sequences. | Required | V1-015 |
| V1-TYPE-015 | Represent finite mathematical sets without sequence emulation. | Required | V1-016; reserved `set`, `Set` |
| V1-TYPE-016 | Represent finite bags with explicit multiplicity semantics. | Required | V1-016; reserved `bag`, `Bag` |
| V1-TYPE-017 | Represent finite ordered sets with distinct order and uniqueness semantics. | Required | V1-016; reserved `OrderedSet` |
| V1-TYPE-018 | Convert collection kinds only through explicit loss-checked operations. | Required | V1-016 |
| V1-TYPE-019 | Represent typed acyclic value containment. | Required | V1-014 |
| V1-TYPE-020 | Represent recursive value containment with finite runtime bounds. | Required | V1-016; prose census |
| V1-TYPE-021 | Represent finite object populations independently of value containment. | Required | V1-017 |
| V1-TYPE-022 | Represent explicit typed object references and identity equality. | Required | V1-017 |
| V1-TYPE-023 | Resolve object lookup only through an explicit closed typed environment. | Required | V1-018; reserved `allInstances` |
| V1-TYPE-024 | Traverse typed relationships and compute exact bounded reachability. | Required | V1-017 |
| V1-TYPE-025 | Preserve original and effective declaration identity through specialization. | Required | V1-019; prose census |
| V1-TYPE-026 | Type-check inheritance and conformance. | Required | V1-019 |
| V1-TYPE-027 | Type-check subsetting and redefinition without provenance loss. | Required | V1-019 |
| V1-TYPE-028 | Resolve dynamic dispatch against an explicit closed method set. | Required | V1-019 |
| V1-TYPE-029 | Consume parts, ports, interfaces, connections and allocations as typed model references. | Required | V1-019; prose census |
| V1-TYPE-030 | Reject implicit numeric, collection, record and reference casts. | Integrity | V1-012, V1-016, V1-018; reserved `cast` |
| V1-TYPE-031 | Represent mathematical unbounded integers while requiring finite domains only from bounded consumers. | Required | V1-011 |
| V1-TYPE-032 | Represent closed sum types through declared union members with typed payload arity and member-qualified equality. | Required | prose census; reserved `union` |
| V1-TYPE-033 | Admit union member payload recursion exactly when it escapes, on the same named-edge basis as record and tuple fields. | Required | prose census |
| V1-TYPE-034 | Check a `case` expression's arm set for duplicate, unknown, mis-arity and missing members against its scrutinee's declared union before evaluation. | Required | prose census |

## 3. Expressions, queries and contracts

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-EXPR-001 | Bind immutable local values with lexical scope. | Required | V1-004 |
| V1-EXPR-002 | Declare and call acyclic named typed predicates. | Required | V1-007 |
| V1-EXPR-003 | Declare and call total pure typed functions. | Required | V1-008; reserved `helper` |
| V1-EXPR-004 | Admit recursive pure functions only with checked termination and resource bounds. | Required | V1-008; reserved `rec` |
| V1-EXPR-005 | Evaluate checked integer addition, subtraction, multiplication and negation. | Required | V1-010 |
| V1-EXPR-006 | Evaluate integer division and remainder with exact zero and overflow outcomes. | Required | V1-012 |
| V1-EXPR-007 | Evaluate normalized rational arithmetic and division. | Required | V1-010 |
| V1-EXPR-008 | Evaluate finite-width floating values under an explicit IEEE profile. | Required | V1-012; prose census |
| V1-EXPR-009 | Preserve NaN, infinity, signed zero and rounding-mode semantics where the float profile admits them. | Required | V1-012 |
| V1-EXPR-010 | Evaluate collection size, membership and count. | Required | V1-015; scope census |
| V1-EXPR-011 | Evaluate bounded universal and existential quantification. | Required | V1-015 |
| V1-EXPR-012 | Filter a collection while preserving its kind and order contract. | Required | V1-015; scope census |
| V1-EXPR-013 | Map or collect collection elements with typed output bounds. | Required | V1-015; reserved `collect` |
| V1-EXPR-014 | Flatten nested collections with explicit kind, multiplicity and bound semantics. | Required | V1-016; reserved `flatten` |
| V1-EXPR-015 | Fold bounded collections with exact empty identities and checked intermediates. | Required | V1-015; scope census |
| V1-EXPR-016 | Compare scalar, enum, reference, record and collection values only under declared equality rules. | Required | V1-018 |
| V1-EXPR-017 | Navigate properties and relationships without ambient identity lookup. | Required | V1-017, V1-018 |
| V1-EXPR-018 | Evaluate invariants against one exact state anchor. | Required | V1-009 |
| V1-EXPR-019 | Evaluate operation preconditions against exact current and pre-state anchors. | Required | V1-009 |
| V1-EXPR-020 | Evaluate operation postconditions against exact pre/post anchors and result. | Required | V1-009 |
| V1-EXPR-021 | Evaluate immutable captures and aliases without anchor drift. | Required | V1-009 |
| V1-EXPR-022 | Enforce operation frames, created identities and deleted identities. | Required | V1-009 |
| V1-EXPR-023 | Report parse, type, admission, lowering, execution and observation failures as distinct stages. | Required | V1-005 |
| V1-EXPR-024 | Reject reflection, ambient extension lookup and unreviewed user callbacks. | Integrity | V1-008 |
| V1-EXPR-025 | Reject mutation and I/O during declarative clause evaluation. | Integrity | V1-008, V1-039 |
| V1-EXPR-026 | Report resource exhaustion and undefined arithmetic without Boolean approximation. | Integrity | V1-005, V1-010 |
| V1-EXPR-027 | Evaluate unbounded universal and existential quantification. | Required | V1-015 |
| V1-EXPR-028 | Admit inductive verification obligations over unbounded and recursive domains. | Required | V1-038 |
| V1-EXPR-029 | Admit compositional verification obligations over independently verified interface-connected components. | Required | V1-037 |

## 4. Temporal, clocks and observation

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-TEMP-001 | Evaluate bounded `eventually`. | Required | V1-020 |
| V1-TEMP-002 | Evaluate bounded `always`. | Required | V1-020 |
| V1-TEMP-003 | Evaluate bounded `until`. | Required | V1-020 |
| V1-TEMP-004 | Evaluate bounded `release`. | Required | V1-020 |
| V1-TEMP-005 | Evaluate bounded historically, once, since and triggered operators, with strong previous as the derived form `once[1,1]` and positions before the origin read by FR-092. | Required | V1-021 |
| V1-TEMP-006 | Bind an explicit past-history origin and cutoff. | Required | V1-021, V1-025 |
| V1-TEMP-007 | Evaluate over event-position clocks. | Required | V1-022 |
| V1-TEMP-008 | Evaluate over fixed-period sampled clocks with epoch, period and unit. | Required | V1-022 |
| V1-TEMP-009 | Evaluate exact timestamped finite-window deadlines. | Required | V1-023 |
| V1-TEMP-010 | Capture trigger values at one immutable activation instant. | Required | V1-023 |
| V1-TEMP-011 | Advance timeout progress during event silence from authoritative clock progress. | Required | V1-023 |
| V1-TEMP-012 | Distinguish closed execution, valid open prefix and incomplete input. | Required | V1-024 |
| V1-TEMP-013 | Report activation independently from verdict and settlement. | Required | V1-024, V1-041 |
| V1-TEMP-014 | Apply an explicit late-data cutoff, distinct from the history cutoff, under an allowed-lateness or fixed-instant rule (FR-094), and retain supersession lineage. | Required | V1-025 |
| V1-TEMP-015 | Bind an authoritative completeness claim to its exact population and window. | Required | V1-025, V1-050 |
| V1-TEMP-016 | Represent bounded clock uncertainty intervals: counter-tick covers, a bounded cover on point timestamps and per-observation interval stamps (FR-160). | Required | V1-026 |
| V1-TEMP-017 | Repair out-of-order observations through explicit revisioned replay. | Required | V1-026 |
| V1-TEMP-018 | Evaluate partial proposition valuations without coercing missing values to false. | Required | V1-026 |
| V1-TEMP-019 | Lower native temporal syntax through a versioned TL correspondence. | Required | V1-028 |
| V1-TEMP-020 | Evaluate temporal atoms through native typed predicate semantics. | Required | V1-028 |
| V1-TEMP-021 | Refuse an infinite-trace or unbounded-liveness proof claim from finite evidence. | Integrity | V1-027 |
| V1-TEMP-022 | Refuse clock-unit, boundary and false-extension correspondence mismatches. | Integrity | V1-022, V1-028 |
| V1-TEMP-023 | Author and soundly analyze unbounded temporal properties under an explicit infinite-trace semantic profile. | Required | V1-027; prose census |
| V1-TEMP-024 | Admit the unbounded (no interval bound) temporal operator grammar edition only under the selected infinite-trace profile. | Required | V1-027; prose census |
| V1-TEMP-025 | Map infinite-trace proved/refuted/inconclusive/unsupported/failed results onto the existing execution, truth and settlement-basis vocabulary. | Required | V1-027; prose census |
| V1-TEMP-026 | Settle an infinite-trace claim with no registered liveness backend as unsupported with a warning naming the missing capability. | Integrity | V1-027; prose census |

## 5. Protocol and choreography

[Concrete conformance inputs](protocol-runtime-conformance-inputs.md#protocol-pairs)
bind the remaining protocol pairs to complete constructions and independent observations.

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-PROT-001 | Declare finite participant roles. | Required | V1-029 |
| V1-PROT-002 | Identify runtime role instances independently of role definitions. | Required | V1-029 |
| V1-PROT-003 | Bind roles to model components and endpoints explicitly. | Required | V1-029 |
| V1-PROT-004 | Declare typed messages and payloads. | Required | V1-030 |
| V1-PROT-005 | Declare channels independently of participants. | Required | V1-030 |
| V1-PROT-006 | Distinguish send, receipt, message, delivery and attempt identities. | Required | V1-030 |
| V1-PROT-007 | Bind business correlation and related workflow identities explicitly, with each `related by` annotation a premise of its event step and of observed-event binding (FR-051). | Required | V1-030, V1-049 |
| V1-PROT-008 | Compose authored finite sequence. | Required | V1-031 |
| V1-PROT-009 | Compose owned labeled choice. | Required | V1-031 |
| V1-PROT-010 | Compose parallel branches and explicit join. | Required | V1-031 |
| V1-PROT-011 | Compose bounded iteration. | Required | V1-031 |
| V1-PROT-012 | Spawn roles dynamically under explicit finite population and lifetime bounds. | Required | V1-038 |
| V1-PROT-013 | Model queues with explicit finite or symbolic resource bounds. | Required | V1-038 |
| V1-PROT-014 | Model loop invariants and termination/resource obligations beyond literal bounded repeat, discharged over the explored protocol subject as proved, refuted or inconclusive (FR-171). | Required | V1-038 |
| V1-PROT-015 | Preserve authored causal edges independently of timestamp order. | Required | V1-032 |
| V1-PROT-016 | Enforce choice visibility for each deciding and affected role; a decision reads the protocol input only through a capture, and a direct read refuses at the read (FR-053). | Required | V1-032 |
| V1-PROT-017 | Declare delivery cardinality, ordering and duplication premises. | Required | V1-032 |
| V1-PROT-018 | Attach per-instance state guards and temporal obligations. | Required | V1-033 |
| V1-PROT-019 | Attach immutable captures and inclusive timeout branches. | Required | V1-033 |
| V1-PROT-020 | Register compensation only after its matching successful effect. | Required | V1-034 |
| V1-PROT-021 | Distinguish effect, action, attempt, retry, commit and recovery identities. | Required | V1-034 |
| V1-PROT-022 | Enforce commit and recovery relationships. | Required | V1-034 |
| V1-PROT-023 | Distinguish failed, timed-out, retried, untriggered and partially recovered outcomes. | Required | V1-035 |
| V1-PROT-024 | Detect duplicate business effects independently of duplicate delivery. | Required | V1-035 |
| V1-PROT-025 | Replay a supplied finite trace reproducibly. | Required | V1-036, V1-047 |
| V1-PROT-026 | Assess global conformance to a selected protocol. | Required | V1-036 |
| V1-PROT-027 | Project a global protocol to sound local role obligations. | Required | V1-037 |
| V1-PROT-028 | Analyze protocol realizability with explicit premises and counterexamples. | Required | V1-037 |
| V1-PROT-029 | Analyze assume-guarantee composition. | Required | V1-037 |
| V1-PROT-030 | Check implementation refinement against a selected protocol. | Required | V1-037 |
| V1-PROT-031 | Observe or recommend workflow actions without executing external business side effects; model runs apply steps only to held model state and return recommendations (FR-182). | Integrity | V1-039 |

## 6. Runtime, analysis and workflows

[Runtime conformance inputs](protocol-runtime-conformance-inputs.md#runtime-pairs)
bind V1-RUN-001 through V1-RUN-020 to their consumer inputs and expected observations.

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-RUN-001 | Execute admitted state clauses in the native reference runtime. | Required | V1-047 |
| V1-RUN-002 | Execute admitted temporal obligations in replay mode. | Required | V1-047 |
| V1-RUN-003 | Execute admitted protocol obligations in replay mode. | Required | V1-047 |
| V1-RUN-004 | Incrementally monitor temporal and protocol obligations. | Required | V1-047 |
| V1-RUN-005 | Retain independent execution, truth, activation and settlement dimensions. | Required | V1-041 |
| V1-RUN-006 | Retain independent participation, assumptions, completeness and provenance dimensions. | Required | V1-041 |
| V1-RUN-007 | Assess finite declared snapshots and event-time populations. | Required | V1-050 |
| V1-RUN-008 | Evaluate aggregates over reservation, refund and related workflow populations. | Required | V1-049, V1-050 |
| V1-RUN-009 | Relate order, shipment, payment-attempt and refund workflow instances. | Required | V1-049 |
| V1-RUN-010 | Run the state workflow reference example end to end. | Required | V1-042 |
| V1-RUN-011 | Run the timed-refund reference example end to end. | Required | V1-042 |
| V1-RUN-012 | Run branching compensated choreography with fan-out and join end to end. | Required | V1-042 |
| V1-RUN-013 | Simulate finite nondeterministic model behaviors without external side effects. | Required | prose census |
| V1-RUN-014 | Generate model-based test traces and shrink reproducible counterexamples. | Required | prose census |
| V1-RUN-015 | Analyze relational properties across two or more executions. | Required | V1-045 |
| V1-RUN-016 | Analyze hyperproperties over explicit finite trace sets. | Required | V1-045 |
| V1-RUN-017 | Author a verification-plan DSL that selects methods, bounds and evidence obligations without duplicating clauses. | Required | V1-045 |
| V1-RUN-018 | Analyze continuous and hybrid dynamics under an explicit numeric/time model. | Required | prose census |
| V1-RUN-019 | Perform bounded synthesis while distinguishing candidates from proof. | Required | prose census |
| V1-RUN-020 | Drive an external workflow through typed decisions while keeping effects in an authorized adapter. | Required | prose census; V1-039 boundary |
| V1-RUN-021 | Plan and optimize operation sequences over a state model within policy, returning a replayed plan with an optimality, feasibility or infeasibility certificate. | Required | prose census; landing planning cards |

## 7. IR, proof backends and output mappings

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-BACK-001 | Request backend capabilities independently for each clause or claim. | Required | V1-006 |
| V1-BACK-002 | Preserve supported sibling results when another requested capability refuses or exhausts. | Required | V1-006 |
| V1-BACK-003 | Lower typed clauses to versioned IR without creating a second authored language. | Required | V1-006, V1-040 |
| V1-BACK-004 | Execute Boolean, integer, rational, collection, graph, temporal and protocol IR with typed non-Boolean outcomes. | Required | V1-006 |
| V1-BACK-005 | Generate bounded Kani contracts and harnesses from model domains. | Required | V1-006, V1-048 |
| V1-BACK-006 | Replay every backend counterexample through the native runtime with the same verdict. | Required | V1-006, V1-047 |
| V1-BACK-007 | Emit OCL 2.4 with source-bound preserved, conditional, unrepresented and refused accounting. | Required | V1-043 |
| V1-BACK-008 | Emit SysML 2.0 and KerML 1.0 with source-bound loss accounting. | Required | V1-043 |
| V1-BACK-009 | Emit FRETish 3.1 with source-bound loss accounting. | Required | V1-043 |
| V1-BACK-010 | Produce deterministic immutable output packages. | Required | V1-043, V1-046 |
| V1-BACK-011 | Account for every source obligation in every requested output mapping. | Required | V1-043 |
| V1-BACK-012 | Keep external source-language imports out of the native authority chain. | Integrity | V1-044 |
| V1-BACK-013 | Keep Java, Node and Electron runtimes out of production and qualification semantics. | Integrity | V1-044 |
| V1-BACK-014 | Refuse a backend request it cannot implement exactly; never approximate. | Integrity | V1-005, V1-006 |
| V1-BACK-015 | Mint native-run-result/2 as a new closed wire carrying the separating-witness record, selected explicitly and never inferred from /1 content. | Required | V1-006, V1-047 |
| V1-BACK-016 | Refuse silent substitution between native-run-result/1 and /2; a consumer requiring the witness record regenerates against /2. | Integrity | V1-006, V1-047 |
| V1-BACK-017 | Check that a decomposed requirement's admitted result entails its parent's admitted result through a registered implication backend; absent that backend, the claim settles `unsupported` with a warning naming the required capability. | Required | V1-037; prose census |
| V1-BACK-018 | Catalog exact lowering targets and the FR-290 capabilities each backend advertises for registration and negotiation. | Required | V1-006 |
| V1-BACK-019 | Register an SMT backend (cvc5, with Z3 as an independent cross-check) advertising unbounded quantification, induction, composition and mathematical-integer capabilities. | Required | V1-006; prose census |
| V1-BACK-020 | Emit Verus `requires`/`ensures` and loop invariants from FSL state contracts onto named implementation Rust functions. | Required | V1-006; prose census |
| V1-BACK-021 | Declare a model-to-implementation abstraction relation from model objects, populations and operation frames to implementation state. | Required | V1-006; prose census |
| V1-BACK-022 | Refuse emission onto implementation code that references a model element with no bound abstraction relation, naming the element. | Integrity | V1-BACK-021; prose census |
| V1-BACK-023 | Record a proved settlement's certification: `certified` when the core's Alethe checker verifies the cvc5 certificate for the core's own query, `uncertified` when the certificate is absent or unverifiable. | Required | V1-BACK-019; prose census |
| V1-BACK-024 | Return the same verdict from the SMT encoding and the native runtime on a shared differential corpus. | Required | V1-BACK-019; prose census |
| V1-BACK-025 | Emit TLA+ 2 and Lean 4 with per-obligation fidelity accounting. | Required | prose census; landing TLA+/Lean copy |

### Vector recipe contract

The recipes below select concrete positive and refusal cases from the owning
requirements. A recipe is a specification input to corpus authoring; it does
not certify a compiler run. Preserve the exact source or document mutation,
consumer, outcome and owning acceptance criterion when creating a vector.

Section 7 contains 25 capabilities, including BACK-025. Section 8 contains
seven EVID and eleven TOOL capabilities. The existing grounded pairs are
BACK-025 and TOOL-002/004; TOOL-010 has its analysis positive and a recorded
refusal gap. BACK-005's former pair was a route snapshot of the unrouted
`prove` refusal and is now a recorded gap. The remaining set is 24 BACK plus
15 EVID/TOOL pairs: **39 pairs**, with TOOL-010's refusal also open.
The section-8 remainder is seven EVID plus eight TOOL pairs.

An operation-level refusal before input decoding is a route snapshot. It
cannot establish the row's semantic positive or refusal behavior. A recipe
marked **SPEC DECISION** identifies an absent normative rule. A missing
execution adapter or unverified flip dependency is an implementation evidence
gap, kept separate from a missing rule. An absent implementation key is not
supplied by guessing an audit-register row.

The former BACK-005 pair was a tool/`prove` route snapshot and is removed. A
later request uses `operation-contract` for the state-invariant clause under
[FR-833](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#conformance-vector-applicability).
BACK-025 remains a language/`export` pair. Their corpus inputs and outcomes
remain owned by their existing vectors.


The [driver dispatch snapshot](https://github.com/agent-ix/filament-driver/blob/01ad64bd8972b5e855663e0ba4e6fced8d85ecf7/fsl-cli/src/cli.rs#L2489-L2529)
routes `analyze`, `monitor`, `replay` and `inspect`. It still sends `prove`
and `generate` to the
[pre-read refusal](https://github.com/agent-ix/filament-driver/blob/01ad64bd8972b5e855663e0ba4e6fced8d85ecf7/fsl-cli/src/cli.rs#L2667-L2685):
`unsupported_operation` / `operation-not-routed`, exit 21. QSL-4095 owns the
`prove` route flip, and QSL-4100 the `generate` flip; both verbs are now routed on
driver main. This snapshot does not establish any backend's settlement.

### Backend vector recipes

The provider seeds below name exact cases in the published
[check-arm vectors](../proposals/backend-check-arm-v1/vectors.json) or
[provider vectors](../proposals/backend-provider-v1/vectors.json).
A provider document is not a `native-prove/1` request. Preserve its package,
registry, subject, domain and checked claim when adapting it; caller-supplied
`request_index`, `extent` and `candidates` are forbidden by [FR-833-AC-5](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria).

These recipes define normative observations at their named boundaries.
No current execution is claimed: the former route snapshots were removed. Verified
implementation ownership and completed source slices are listed below; tracker
status alone is never a staged runtime refusal. QSL-4095 removes only the
`prove` route refusal. Missing selected runs/adapters remain execution work.

V1-BACK-005 has no recipe here. It is a recorded gap in the
[corpus README](../proposals/conformance-corpus-v1/README.md) (STD-706): its
routed forms are `generate` with target `proof-harness` (FR-834-AC-19/20) or a
`prove` `operation-contract` invariant request (FR-833), and no AC fixes an
observable positive or refusal value for a corpus source.

#### V1-BACK-001 — independent capability selection

**Owner:** [FR-290-AC-2](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-4](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-7](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria) and [FR-833-AC-7](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria).
**Positive:** use check-arm case `VV-01`: `x + 1 > x` over `Int[0,255]`,
claim `vv.clause`, kind `value-validity`, and its supplied bounded registry.
Expect `supported` / `proved`. **Refusal:** replace only the selected backend
with a registered backend advertising `operation-contract` alone. Expect
`unsupported_projection` / `unsupported-requested-capability`, no provider
work, and the checked claim locus; routed prove exits 21. An unknown backend
instead gives `invalid_capability` / `unknown-backend`, exit 20
([FR-833-AC-6](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria)). **Execution:** provider-negotiation recipe; a prove vector
still needs the actual native source and subject binding for `VV-01`.

#### V1-BACK-002 — independent sibling settlement

**Owner:** [FR-833-AC-9](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria), [FR-833-AC-12](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria), [FR-833-AC-18](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria) and [FR-331-AC-1](../spec/objects/interfaces/FR-331-backend-provider-envelope.md#acceptance-criteria).
**Positive:** run `VV-01` alone, then as the first of two ordered items with
an otherwise identical sibling naming backend `absent`. The supported
terminal remains byte-equal to its standalone terminal. **Refusal:** the
second item gives `invalid_capability` / `unknown-backend`, one terminal
accounting record per item in request order, aggregate exit 20. For an
exhaustion variant, stop only the second item at its actual charged limit;
its terminal is `incomplete`, aggregate exit 22, and the first terminal is
unchanged. **Execution:** negotiation/prove; the exhaustion variant requires
an independently enumerated charge fixture. A generic pre-read refusal
cannot demonstrate sibling preservation.

#### V1-BACK-003 — versioned IR lowering

**Owner:** [FR-195-AC-1](../spec/functional/ir-proof/FR-195-lower-complete-contract-ir.md#acceptance-criteria) through [FR-195-AC-6](../spec/functional/ir-proof/FR-195-lower-complete-contract-ir.md#acceptance-criteria) and [FR-322-AC-10](../spec/objects/interfaces/FR-322-checked-package-artifact.md#acceptance-criteria);
[TC-217](../spec/test-cases/TC-217-complete-contract-ir-lowering.md) supplies the mutation procedure.
**Complete input:** read `positive-all-families.json` through I04 with its
nominal evidence. Use `CompleteLoweringProfileV2` with reference
`{authority: "filament", identity: "complete-v1"}`,
`required_source_selections: []`, `supported_tags: CheckedNodeTag::ALL`,
`require_bounds: false`, `work_limit: u64::MAX`; request every admitted
`node_id` in the fixture, sorted by stable NodeId. These are the existing
[selection profile fields](https://github.com/agent-ix/filament-contract-ir/blob/30d96b9c6cac6e1d9053dba665a40b3d92c53da5/tests/conformance_fspec/selection_vectors.rs#L57-L93).
**Positive:** each selected node is `lowered`; node IDs/types/schema/source
maps and reachable dependencies are preserved, with no cycle or array-index
reference. **Refusal:** reorder one application node's dependencies out of
ascending node-ID order; the I04 reader refuses `invalid_semantic_graph`
before lowering/target emission. This is the concrete reader/lowerer pair,
not an invented unsupported node. IR-172/173 are Done; no future whole-row
lowering flip is inferred.

#### V1-BACK-004 — typed IR execution outcomes

**Owner:** [FR-195-AC-1](../spec/functional/ir-proof/FR-195-lower-complete-contract-ir.md#acceptance-criteria), [FR-306-AC-1](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria), [FR-306-AC-4](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria) and [FR-306-AC-5](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria);
[TC-226](../spec/test-cases/TC-226-aot-jit-native-and-cache-parity.md) owns backend parity.
**Complete scalar input:** compile exact `native.native`, select `zero`,
no arguments and empty object environment; under default fitting limits the
interpreter and selected linked engine return integer 0 with equal complete
outcomes. For a concrete typed non-Boolean stop use state-result case Z,
whose complete input and `incomplete/work_units/0` observation are below.
Protocol execution uses the complete protocol construction below. These are
separate family cases, not execution inferred from an all-node package.
**Refusal:** select `--engine nonexistent`; reject unknown argument, exit 20.
Selecting a named but unlinked `aot`/`jit` rejects unsupported before stages,
exit 21, without fallback. Compare typed library outcomes at that boundary;
no universal CLI refusal spelling is necessary. IR-94/95 are Done; extra
family coverage and selected-build execution remain corpus work.

#### V1-BACK-006 — native counterexample replay

**Owner:** [FR-197-AC-3](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria), [FR-197-AC-7](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria), [FR-197-AC-13](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria) and [FR-833-AC-11](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria).
**Complete input construction:** use [backend Witness construction](#backend-witness-construction):
actual generated frame harness, installed Kani retained playback, full Twin
model/source/domain, invocation, selected frame occurrence and exact proving/
replay settings. **Positive:** Witness `ReproducedWithEvaluatedWitness`,
category Violation, field-write on `account.audit`. **Adverse:** the specified
allowed-frame companion deliberately supplies its documented adverse playback;
expect Witness Inconclusive, disagreement Violation versus Success, no found
change. Input replay remains `reproduced-without-witness` and is not substituted.
Provider `kani-outcome-refuted-transcript` is only a wire shape: its decoded
literal COUNTEREXAMPLE and proof stub are not admitted replay input.
IR-92 owns replay breadth/materializing the retained backend receipt; no
constructor execution or captured receipt is claimed here. QSL-4095 owns
only CLI routing, not this public replay boundary.

#### V1-BACK-007 — OCL output accounting

**Owner:** [FR-122-AC-1](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria), [FR-122-AC-3](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria), [FR-122-AC-4](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria) and [FR-122-AC-5](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria);
[OCL admitted fragment](../proposals/filament-v1/output-mappings/ocl-2.4.md#admitted-fragment).
**Concrete mapper input:** reuse BACK-025-positive's complete native source
and `plan-counter.semantic-ir.json` domain, select only `Low` (`self.value >= 0`).
Select `filament.output.ocl24/v1`; explicitly correspond the domain Counter
type to OCL `Counter` and its Integer `value` field to OCL `value`, receiver
`self`, same inclusive native integer domain and checked intermediates.
**Positive:** OCL `context Counter inv Low: self.value >= 0`, preserved with
the original Low source obligation and generated region. **Adverse:** replace only Low's body with
`rational(1,2) = rational(1,2)` using the grammar's exact rational literal.
It remains a checked Boolean invariant; the profile marks denominator-2
rationals unrepresented, with no generated region and source-bound cause.
Do not create an ill-typed Integer/Rational mixed comparison.
Assert the typed FR-298 disposition/no-region at the mapper, not an invented
CLI refusal. IR-99 Backlog owns OCL breadth; IR-91 owns common packaging.
No measured current mapper refusal is inferred from those statuses.

#### V1-BACK-008 — SysML/KerML output accounting

**Owner:** [FR-123-AC-1](../spec/functional/output-mapping/FR-123-generate-bounded-sysml-kerml-output.md#acceptance-criteria) through [FR-123-AC-5](../spec/functional/output-mapping/FR-123-generate-bounded-sysml-kerml-output.md#acceptance-criteria);
[SysML/KerML admitted fragment](../proposals/filament-v1/output-mappings/sysml-2.0-kerml-1.0.md#admitted-fragment).
**Concrete mapper input:** same complete Counter source/domain and `Low`
selection as BACK-007; select `filament.output.sysml2-kerml1/v1` with Counter,
Integer and attribute `value` correspondences, no unit conversion, native
Low identity retained in the manifest. **Positive:** the generated requirement
definition carries the `self.value >= 0` require constraint and original
obligation identity. **Adverse:** append and select only
`post Step using m on Counter::Counter::inc { self.value = pre(self.value) + 1 }`
under the complete source's existing header/domain selection. This explicit
pre/post-anchored operation clause is outside the profile; report
`unrepresented` and no replacement model/output region. Assert that typed
mapping result; no CLI wrapper is required. IR-98 Backlog owns mapper breadth,
IR-91 the common output obligations; no current refusal is fabricated.

#### V1-BACK-009 — FRETish output accounting

**Owner:** [FR-124-AC-1](../spec/functional/output-mapping/FR-124-generate-bounded-fretish-output.md#acceptance-criteria) through [FR-124-AC-5](../spec/functional/output-mapping/FR-124-generate-bounded-fretish-output.md#acceptance-criteria);
[FRETish admitted fragment](../proposals/filament-v1/output-mappings/fretish-3.1.md#admitted-fragment).
**Concrete semantic input:** one fixed-sample Boolean response signal `ok`,
component `Controller`, clock/sample period 1 ms, trigger sample 0,
complete samples 0/1/2, native eventual interval `[0,2]`, exact catalog binding
`ok` to `Controller.ok`, no capture or unit conversion. Select the profile's
Classic within-2 mapping. **Positive:** conditional within-2 sentence with
all clock/period/trigger/completeness premises retained in its FR-298 record.
**Adverse:** change only the interval to `[1,2]`; permitted disposition set
is exactly `{unrepresented, refused}`, with no substitute sentence. The
set is the profile's oracle; choosing one member as universal behavior
would invent policy. A corpus adapter may assert that allowed set directly.
IR-97 Backlog owns FRETish breadth; no observed staged refusal is asserted.

#### V1-BACK-010 — immutable deterministic packages

**Owner:** [FR-125-AC-1](../spec/functional/output-mapping/FR-125-produce-deterministic-output-packages.md#acceptance-criteria) through [FR-125-AC-5](../spec/functional/output-mapping/FR-125-produce-deterministic-output-packages.md#acceptance-criteria), [FR-299](../spec/objects/output-mapping/FR-299-generated-output-package.md);
[TC-154](../spec/test-cases/TC-154-refuse-output-mapping-mismatch-and-exhaustion.md) and [TC-155](../spec/test-cases/TC-155-separate-structural-observation-from-preservation.md).
**Complete input:** use the existing corpus vector
`V1-BACK-025-positive`'s exact three input files and
`expected.value.export` object, including package/profile/generator, records,
target text and generated regions. No existing vector bytes change.
**Positive:** reassemble twice with identical semantic input and different
ambient time/path/locale; package identity, target text and record bytes
remain equal. **Refusal:** on a copy set the first record's first generated
region end to `target_text`'s UTF-8 byte length plus 1. Assembly refuses the
out-of-range region and returns no partial package. Separately changing one
semantic target byte cannot preserve package equality. These are direct
FR-299 assembly/equality assertions, requiring no new CLI diagnostic.
IR-91 Backlog is verified breadth ownership, not an observed missing result.

#### V1-BACK-011 — complete obligation accounting

**Owner:** [FR-121-AC-1](../spec/functional/output-mapping/FR-121-account-for-every-output-obligation.md#acceptance-criteria) through [FR-121-AC-5](../spec/functional/output-mapping/FR-121-account-for-every-output-obligation.md#acceptance-criteria).
**Complete input:** use that same BACK-025-positive export's selected
obligation list `[Low]` and complete typed output/record set. Its sole record
has `disposition: preserved`, no conditions/causes, exact Low identity and
its two generated regions. **Positive:** exactly one ordered accounting
record for Low, with no unrequested obligation. **Refusal:** replace only
`records` by `[]` while retaining the Low request; refuse assembly with no
partial package, never infer preservation. The existing typed assembler
failure is the oracle; no universal CLI code is needed. IR-91 Backlog owns
the common output breadth.

#### V1-BACK-012 — external text cannot gain native authority

**Owner:** [FR-122-AC-5](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria), [FR-124-AC-5](../spec/functional/output-mapping/FR-124-generate-bounded-fretish-output.md#acceptance-criteria) and
[the native authority boundary](../spec/assurance/AD-003-native-filament-language-charter.md#system-boundary).
**Complete audit input:** BACK-025-positive's native source/domain and
resulting derived output, then the same authority graph with its generated
text proposed as the native authority node. **Positive:** only native source
owns the claim; a target parser's structural observation cannot promote it
to native semantic authority. **Adverse:** the proposed generated-authority
edge violates FR-122-AC-5/FR-124-AC-5 and is rejected by the authority-chain
inspection. This is an integrity/audit verdict; it creates no generic
external-import API or `.native` syntax. IR-91 Backlog owns breadth; no
program-level refusal or future language-rule decision is required.

#### V1-BACK-013 — production and qualification runtime containment

**Owner:** [NFR-061](../spec/non-functional/NFR-061-contain-output-mapping-dependencies.md) and the observation audit [TC-147](../spec/test-cases/TC-147-audit-observation-executable-boundary.md).
**Complete audit input:** the output package from BACK-010, its production
and qualification dependency manifests, and optional observer adapter list.
**Positive:** remove the optional observer and regenerate from the unchanged
native source/profile/generator; pure Rust package bytes remain identical,
with no mandatory Java/Node/Electron semantics. **Adverse:** add a mandatory
Java/Node/Electron runtime to that manifest's owned semantic path; NFR-061
containment inspection fails. Observer failure refuses only observation,
leaving package bytes unchanged. This row's normative owner is NFR-061,
not an absent program-level FR/AC; audit verdicts require no invented CLI
code/locus. IR-91 Backlog owns common breadth.

#### V1-BACK-014 — exact unsupported capability refusal

**Owner:** [FR-290-AC-4](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-6](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-7](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria) and [FR-833-AC-7](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria).
**Positive:** use the exact supported `VV-01` item/registry.
**Refusal:** retain the item and replace the selected descriptor's advertised
pair with `operation-contract` alone. Return `unsupported_projection` /
`unsupported-requested-capability`, no artifact or provider work, preserving
requested kind/backend and original claim locus; routed prove exits 21.
An unbounded request against a bounded descriptor has its separate
`requires-bound`/`unbounded-extent` rules; do not substitute this cause.
**Execution:** provider negotiation; QSL-4095 flips the prove route only.

#### V1-BACK-015 — explicit closed result wire

**Owner:** [FR-352-AC-1](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-2](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-6](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-7](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria).
**Complete input construction:** use [state-result construction](#state-result-construction)
case D, including the source, domain, snapshot, request and complete writer
output. Unlike FR-352-AC-23's locus alone, this supplies the entire envelope.
**Positive:** the writer emits `native-run-result/2`,
`basis: decisive-counterexample`, false completed Boolean outcome and the
exact quantifier/deciding element/index/path assigned below. The strict
reader admits the complete record. **Refusal:** change only `format` to
`native-run-result/1`; the direct reader returns `UnsupportedFormat` before
shape consumption ([FR-352-AC-2](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria)). No CLI wrapper is required. QSL-45's producer
and strict-reader work is Done; the chosen vector still needs qualification.

#### V1-BACK-016 — no wire substitution

**Owner:** [FR-352-AC-2](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-014](../spec/functional/foundation/FR-014-read-exact-wire.md).
**Positive:** read the complete case D envelope from
[state-result construction](#state-result-construction); retain the decisive
record unchanged. **Refusal:** change only its identifier to
`native-run-result/1`, independently remove the identifier, and feed each to
the same strict reader. Refuse `unsupported-version` before consumption;
the existing library represents the changed identifier as `UnsupportedFormat`.
A witness consumer regenerates against `/2`, never inferring it from payload.
QSL-45 is Done; no future semantic flip follows from a missing corpus adapter.

#### V1-BACK-017 — decomposition implication

**SPEC DECISION:** the inventory's generic parent/child admitted-result
implication has no owning decomposition declaration, executable subject/query
encoding or declaration-to-FR-290-kind rule. [FR-833](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md)'s applicability table
explicitly adds no generic implication kind. [FR-485-AC-1](../spec/functional/ir-proof/FR-485-check-operation-contract-items.md#acceptance-criteria)'s implication form
belongs to a refinement simulation and does not assign other declarations a
kind. First define that owner and mapping, then its concrete positive and
refusal cases. The inventory's absent-backend `unsupported` warning cannot
name an invented capability. VER-2 is its verified Backlog implementation owner, but its historical
FR-177 reference now names protocol refinement and supplies no generic
decomposition rule. No exact owning FR/AC or executable input is established.

#### V1-BACK-018 — registration catalog

**Owner:** [FR-290-AC-7](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-10](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-13](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria) and [FR-331-AC-22](../spec/objects/interfaces/FR-331-backend-provider-envelope.md#acceptance-criteria).
**Complete positive:** provider vector `kani-hello` is an exact registration
manifest: Kani 0.56.0, bounded operation-contract/value-validity,
collection/integer/population domains and explicit bounds. Register that
manifest at the registry seam. **Refusal:** change only `domains` to `[]`;
return `invalid_capability` / `invalid-domains`, keyed by backend, admitting
no descriptor. This row tests catalog registration/negotiation; it does not
require inventing a selectable prove claim or an extra catalog wire.
QSL-46 registry work is Done; selected-vector execution remains unclaimed.

#### V1-BACK-019 — SMT registration and forms

**Owner:** [FR-349-AC-1](../spec/functional/ir-proof/FR-349-register-smt-backend.md#acceptance-criteria) through [FR-349-AC-8](../spec/functional/ir-proof/FR-349-register-smt-backend.md#acceptance-criteria); [TC-266](../spec/test-cases/TC-266-smt-backend-registration.md) cases `SMT-03/04`.
**Complete checked input:** compile the following complete source under its
selected value profile, no external models/libraries, then select function
`Increasing` as value-validity over its exact mathematical-Integer domain:

```filament
language "ix:native" edition "1-draft";
profile v = "filament.value.complete/v1";
function Increasing using v(x: Integer): Boolean pure { x + 1 > x }
```

Register the cvc5 SMT descriptor advertising unbounded value-validity and
mathematical-integer form, with Z3 unavailable and fitting limits. Its exact
semantic validity query is `(declare-const x Int)` and assertion
`(not (> (+ x 1) x))`; `check-sat` is unsat because mathematical-integer
successor is strictly greater, without machine overflow. The typed checked
function supplies the claim occurrence and parameter NodeId; the backend
rebuilds the query from that input rather than trusting caller query text. **Positive:**
`proved`, retaining the warning naming the absent independent Z3 cross-check
(TC-266 `SMT-03`); certification depends on actual certificate checking,
not the solver verdict. **Refusal:** request induction from a descriptor
advertising only quantification (`SMT-04`); `unsupported_projection` /
`unsupported-requested-capability`, warning naming induction, no artifact.
IR-34 Backlog owns backend breadth; existing solver paths/QSL-3908 are Done.
Neither status supplies a measured current row refusal.

#### V1-BACK-020 — Verus emission with explicit bindings

**Owner:** [FR-350-AC-1](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria), [FR-350-AC-2](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria), [FR-350-AC-5](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria),
[FR-350-AC-6](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria) and [FR-353-AC-3](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria); [TC-267](../spec/test-cases/TC-267-verus-contract-emission.md) `VER-01`.
**Complete positive input:** the full ConfigVersion domain/source, relation,
Rust `store::Version::attempt_update` target, selected VersionAdvances item
and Verus options in [abstraction construction](#abstraction-and-implementation-construction).
Expect emission only onto that named function, with ensures exactly the
conditional increment/unchanged post under versionNumber→number; no
precondition/loop invariant was selected. The false-returning unchanged
implementation satisfies that contract. Record actual Verus version/options.
**Refusal:** remove only its operation binding; the selected item refuses
`missing_declaration` / `missing-name` naming the operation and owner before
generation. Keep an independently bound bump item to observe its unchanged
export result. TC-267 `VER-01` is a separate absent-Verus-verification case:
retain an already SMT-proved settlement/certification and warn, never erase
that proof. IR-32 Backlog owns Verus breadth; binding/export itself has
completed QSL-36/512/513/514 implementations.

#### V1-BACK-021 — abstraction declaration checking

**Owner:** [FR-450-AC-1](../spec/functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md#acceptance-criteria), [FR-450-AC-5](../spec/functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md#acceptance-criteria), [FR-450-AC-7](../spec/functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md#acceptance-criteria) and [FR-353-AC-1](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria);
[TC-410](../spec/test-cases/TC-410-abstraction-declaration-syntax.md) `AD-01` is the exact source example.
**Complete positive input:** the exact SHOP domain source and
`unit(binding)`/`checked_graph` construction at the end of
[abstraction construction](#abstraction-and-implementation-construction),
including its selected domain/header and object binding
`type M::Order to "store::Order" { id to "id"; };`.
Expect one object binding keyed by that Order declaration, Rust type
`store::Order` and field map id→id. **Refusal:** change only its Rust type
path to `9lives`; `invalid_model_binding` / `malformed-declaration` names
that malformed segment and exact span, with no checked relation.
TC-410 `AD-01` is related three-binding coverage, not a complete domain input.
This pair exercises source compile/check; no proof kind is requested.
QSL-36/512/513/514 are Done; no future binding flip is inferred.

#### V1-BACK-022 — refuse an unbound referenced model element

**Owner:** [FR-353-AC-2](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria) and [FR-353-AC-3](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria); [TC-268](../spec/test-cases/TC-268-abstraction-relation-binding.md) `AB-01`.
**Complete positive input:** abstraction construction's full ConfigVersion
package and both exact item selectors, bump's value-validity occurrence and
ParentOrder's claim occurrence, with object and population bindings present.
Expect one successful bound export per selected item. **Refusal:** use the
object-only relation from the complete `a_source_relation_is_emitted_and_unbound_items_name_the_population`
constructor; submit those same two items. Bump remains bound with its one
object binding; ParentOrder returns `ExportRefusal::Unbound`, catalog
`missing_declaration` / `missing-name`, naming the exact population key and
owning package. The subset declaration itself checks; the referring item
fails before generation, with no approximation. This instantiates TC-268
`AB-01` at the actual export seam, independently of any future Verus engine.
QSL-36/512/513/514 are Done; selected corpus execution remains unclaimed.

#### V1-BACK-023 — core-checked certification

**Owner:** [FR-354-AC-1](../spec/functional/ir-proof/FR-354-record-proof-trust-basis.md#acceptance-criteria) through [FR-354-AC-6](../spec/functional/ir-proof/FR-354-record-proof-trust-basis.md#acceptance-criteria); [TC-269](../spec/test-cases/TC-269-proof-trust-basis.md) `TB-01/02/03`.
**Complete input construction:** use
[the exact refinement certificate construction](#refinement-certificate-construction).
It supplies the complete checked request and concrete Alethe query/proof
builders, rather than assuming TB-01 contains proof bytes.
**Positive:** `World::new(&cas_refines_counter())`, its request and
`certificate(request, 7)` check `Verified`; a proof from that check is
`certified`. **Adverse:** the specified `commitA` stutter mutation and forged
extraction proof fail `ProofStepInvalid` at `ProofStep {part: step_part(commit),
index: 1}`; settlement is `Inconclusive(CertificateRejected {rule, at})`,
never proved. A missing certificate is `uncertified`, not that rejection.
Core checking is delivered in QSL-662/QSL-1231; a historical Carcara ticket
is not a blanket future flip. No run of this selected construction is claimed.

#### V1-BACK-024 — independent SMT/native parity

**Owner:** [FR-355-AC-1](../spec/functional/ir-proof/FR-355-check-smt-runtime-differential-parity.md#acceptance-criteria) through [FR-355-AC-6](../spec/functional/ir-proof/FR-355-check-smt-runtime-differential-parity.md#acceptance-criteria); [TC-270](../spec/test-cases/TC-270-smt-runtime-differential-parity.md).
**Complete comparator input:** select exact check-arm `VV-01` model and
identity: x in 0..255, goal `x + 1 > x`; supply SMT verdict `proved` and native
verdict `holds` for each of those 256 integers. The independent arithmetic
oracle is integer successor monotonicity within that fitting range.
**Positive:** all member verdicts agree. **Adverse:** replace only the recorded
SMT verdict with `refuted`; comparator reports parity failure naming that
member and both original verdicts, rewriting neither. If declaring this
corpus covers only that advertised form, removing its only member refuses
coverage naming the missing form under FR-355-AC-6. A complete multi-form
backend needs one member per additional advertised form; this one case
cannot establish its broader coverage. Typed comparator assertions need no
new CLI/report wire. IR-33 Backlog is the verified differential-corpus owner.

## 8. Evidence, qualification, tooling and ecosystem

| ID | Atomic capability | Class | Origin |
| --- | --- | --- | --- |
| V1-EVID-001 | Bind requirements, assumptions and verification links to exact semantic subjects. | Required | V1-041, V1-048; prose census |
| V1-EVID-003 | Publish conformance vectors for every admitted semantic feature and integrity refusal. | Required | V1-048 |
| V1-EVID-004 | Qualify language conformance independently from monitor correctness and system qualification. | Required | V1-048 |
| V1-EVID-006 | Preserve typed counterexamples as replayable evidence. | Required | V1-047, V1-048 |
| V1-EVID-007 | Retain the separating-witness record's exact deciding element, index, value path and trace position for every decisive settlement. | Required | V1-047, V1-048 |
| V1-EVID-008 | Retain one family-neutral separating witness or counterexample shape across collection, temporal and protocol settlement. | Required | V1-047, V1-048 |
| V1-EVID-009 | Leave an exhausted, cancelled or unsupported result witness-free rather than substituting a partial or synthesized witness. | Integrity | V1-047, V1-048 |
| V1-TOOL-001 | Expose parse, check, lower, execute, replay, monitor and inspect through stable Rust APIs. | Required | code-surface census |
| V1-TOOL-002 | Expose the same lifecycle through a stable CLI. | Required | code-surface census |
| V1-TOOL-003 | Preserve a lossless concrete syntax tree for editors and source transformations. | Required | prose census |
| V1-TOOL-004 | Provide formatter, language-server and editor diagnostics over the lossless source model. | Required | prose census |
| V1-TOOL-005 | Provide model metadata, semantic views and deterministic rendering APIs. | Required | prose census |
| V1-TOOL-006 | Load Rust plugins only through explicit capability and purity contracts. | Required | prose census |
| V1-TOOL-007 | Support ahead-of-time and JIT execution without changing language meaning or qualification identity. | Required | prose census |
| V1-TOOL-008 | Package reusable domain libraries selectable by edition and profile. | Required | prose census |
| V1-TOOL-010 | Expose code-analysis and source-generation consumers without granting them semantic authority. | Required | code-surface census |
| V1-TOOL-011 | Confirm a superseding specification edition admits every result its prior edition admitted. | Required | V1-037; prose census |
| V1-TOOL-012 | Preserve every parent profile's refusal as its child profile's refusal under profile layering. | Required | V1-037; prose census |

### Evidence and tooling vector recipes

The remaining set is exactly EVID-001/003/004/006/007/008/009 and
TOOL-001/003/005/006/007/008/011/012. Preserve TOOL-004's existing corpus
pair and TOOL-002's and TOOL-010's analysis positives. The unrouted
`prove`/`generate` refusal snapshots are replaced (STD-706, STD-707); see the
corpus README.

As in section 7, these recipes do not claim new compiler executions.
VER-4 is verified ownership for EVID-001/003/004/006, and IR-92 for replay
breadth. OBS-6 primarily owns EVID-002/005 and is not a direct EVID-001 flip.
EVID-007/008/009 have completed source-backed implementations; a missing
selected corpus run or adapter is not a staged semantic refusal.

#### V1-EVID-001 — typed evidence attachment

**Owner:** [FR-310-AC-1](../spec/functional/ecosystem/FR-310-link-semantic-subjects-to-evidence.md#acceptance-criteria), [FR-310-AC-2](../spec/functional/ecosystem/FR-310-link-semantic-subjects-to-evidence.md#acceptance-criteria) and [FR-310-AC-3](../spec/functional/ecosystem/FR-310-link-semantic-subjects-to-evidence.md#acceptance-criteria).
**Positive:** keep claim, semantic subject, assumption, method/provider, run,
independent evidence and attributed decision as distinct typed identities.
A discharge path starts at the claim, reaches independent evidence and ends
at the decision, retaining scope and provenance. **Refusal:** replace only
the attachment's subject identity with its run identity; refuse cross-kind
substitution. A cycle without independent evidence remains unresolved.
**DECIDED (STD-778):** FR-310 now defines the `evidence-attachment/1` document
(typed identities, closed relations with an endpoint-kind table, scope and
provenance) and its result, and refuses cross-kind attachment with
`invalid_evidence_attachment` / `kind-mismatch` (FR-310-AC-4 to AC-6).
Fixtures `evid-001-*` are hand-derived from that wire and held, with no vector, until a consumer
(QSL-4237) confirms them. Execution remains unverified.

#### V1-EVID-003 — complete independently authored vectors

**Owner:** [FR-311-AC-1](../spec/functional/ecosystem/FR-311-qualify-complete-v1-corpus.md#acceptance-criteria), [FR-336-AC-1](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria), [FR-336-AC-2](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria) and [FR-336-AC-4](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria).
**Complete positive structural input:** existing `complete-v1.json` fixture,
validated against the published corpus schema. Its structure is admitted;
its inventory coverage remains partial, not falsely 100 percent.
**Refusal:** in a copy remove `class` from vector index 0; schema validation
rejects vector index 0 for its missing required class member. At the
qualification boundary remove a required positive vector while retaining
its primary row/scope: qualification retains a missing-vector gap.
FR-311/336 already define both observations; assembling the full independent
inventory corpus is evidence work, not a new schema-failure policy. VER-4
Backlog owns independent intake/ledger breadth; QSL-603 qualification runner
is Done, QSL-2049 CI coverage is separate.

#### V1-EVID-004 — independent qualification scopes

**Owner:** [FR-311-AC-2](../spec/functional/ecosystem/FR-311-qualify-complete-v1-corpus.md#acceptance-criteria), [FR-336-AC-3](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria) and [NFR-075](../spec/non-functional/NFR-075-require-complete-qualification-coverage.md).
**Concrete scope input:** select `V1-SRC-001-positive` and `V1-SRC-001-refusal` from the existing complete-v1
corpus, preserving their exact source/expected observations, and a separately
named monitor scope with one required `unexecuted` vector. Supply results
`passed` for both selected language vectors and `unexecuted` for that monitor
vector to the scope/report comparison boundary. **Positive:** the selected
language qualification slice is complete while monitor is incomplete;
neither discharges the other or system qualification. **Adverse:** change
the required language positive result to `unsupported`; its selected scope
now retains that gap and cannot be complete. The report comparison consumes
those typed statuses; it does not invent source execution or schema bytes.
VER-4 Backlog owns the independent ledger; existing scoped runner work is
Done under QSL-603. No missing universal CLI failure document blocks this pair.

#### V1-EVID-006 — replayable counterexample lineage

**Owner:** [FR-312-AC-1](../spec/functional/ecosystem/FR-312-preserve-counterexample-lineage.md#acceptance-criteria) through [FR-312-AC-3](../spec/functional/ecosystem/FR-312-preserve-counterexample-lineage.md#acceptance-criteria), [FR-197-AC-7](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria),
[FR-197-AC-13](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria), [FR-197-AC-20](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria) and [FR-336-AC-7](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria).
**Positive:** preserve original, minimized and replayed revisions, keeping
the proved package, exact byte-provision identity keys, valid parameter-node
assignments, domain and independently expected verdict. Agreeing Input
replay yields `reproduced-without-witness`; agreeing admitted backend
Witness replay yields `reproduced-with-evaluated-witness`.
[replay-request.json](../proposals/conformance-corpus-v1/fixtures/replay-request.json)
is a closed-shape example, explicitly not an executable proof/lineage fixture.
**Refusal:** remove one required parameter assignment; refuse before
execution under FR-197-AC-20. A minimization changing domain validity or the
scoped failure fails lineage preservation, never silently changing the claim.
**DECIDED (STD-778):** FR-312 now defines the `counterexample-lineage/1`
document (ordered revisions with parent, transformation, assignments,
`domain_valid`, scoped `failure` and `redacted` fields) and its result
(FR-312-AC-4 to AC-6). Fixtures `evid-006-*` are hand-derived
from that wire and held, with no vector, for the consumer tracked by QSL-4237.
VER-4 and IR-92 are verified Backlog owners for ledger/lineage and replay breadth. Runtime replay support alone
does not establish this evidence boundary; no lineage run is verified.

#### V1-EVID-007 — exact decisive witness components

**Owner:** [FR-351-AC-1](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-5](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-7](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria),
[FR-351-AC-8](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-352-AC-14](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-15](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria).
**Complete positive input:** use the exact
[protocol reader construction](#protocol-reader-construction), including
`realizability-refuted.expected` and its context. The admitted record's
`deciding_element` is the JCS NodeId of `Flow/finish/Done`, trace position
`"2"`, root exactly the supplied `assessed_root`, empty steps, and no
quantifier/index. For a collection producer use state-result case D:
its deciding integer is 600, index 1, and its quantifier/path are retained.
**Refusal:** set only protocol `witness.trace_position` to `"02"`; the strict
reader refuses naming `trace_position`. Removing request
`assessed_root.observation` instead gives `invalid_runtime_input` /
`missing-member` naming observation ([FR-351-AC-8](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria)).
QSL-45/519/1897/2428 are completed implementation history, not future flips.
QSL-4097 is a clause-result qualification-adapter dependency, not an absent
witness engine. The recipes do not claim a new qualification run.

#### V1-EVID-008 — family-neutral witness shape

**Owner:** [FR-351-AC-2](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-5](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-8](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria),
[FR-352-AC-7](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-14](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-15](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria); [TC-254](../spec/test-cases/TC-254-separating-witness-record.md).
**Complete positive inputs:** use state-result case D and the exact
protocol reader construction; both share FR-351's typed witness components
while retaining family-assigned presence/absence. For the temporal family,
use the complete constructor selected by
[`a_temporal_violation_carries_its_decisive_information`](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/fsl-replay/src/spine/clause/tests/temporal.rs#L4766),
including `report(finite(Unit::Decisive, "Decisive", &[1,1,0]))` and its
request/trace helpers. Expect violation at position 2, element 0, index 1,
observation counter-2 and built path Index(1). The typed item retains its
`decisive` information, while the closed written native-run-result/2 has no
top-level witness/decisive; its temporal counterexample stays in
`disposition.temporal` (FR-352-AC-10).
**Refusal:** add `index: 0` to the complete protocol record; the strict reader
refuses naming `index` (FR-352-AC-15). This exact family-assignment assertion
needs no new envelope/CLI policy. QSL-45/519/1897/1632 are Done; cross-family
qualification and the QSL-4097 clause adapter remain separate execution work.

#### V1-EVID-009 — witness-free incomplete outcomes

**Owner:** [FR-351-AC-3](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-4](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-5](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria),
[FR-352-AC-3](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-6](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-7](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-30](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria).
**Complete positive input:** state-result construction case Z supplies the
full source/domain/snapshot request with `work_units` 0 and complete output.
Expect `basis: unavailable`, no `witness`, and incomplete outcome
`{"kind":"incomplete","limit":"work_units","value":"0","setting":"accounting.work_units"}`.
**Refusal:** add case D's complete witness to case Z's envelope; the strict
reader refuses basis/witness disagreement. Independently remove `value`
from the incomplete outcome; refuse naming `value`. This is a direct reader
pair, with no invented CLI wrapper. Cancellation and unsupported results are
additional [FR-351-AC-3](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria)/4 witness-free cases, not inferred from this zero-work
input. QSL-45/519/3543 are Done; QSL-4097 is the current clause qualification
adapter dependency, not a semantic flip.

#### V1-TOOL-001 — typed Rust lifecycle

**Owner:** [FR-300-AC-1](../spec/functional/tooling/FR-300-expose-rust-lifecycle-api.md#acceptance-criteria) through [FR-300-AC-5](../spec/functional/tooling/FR-300-expose-rust-lifecycle-api.md#acceptance-criteria); [TC-220](../spec/test-cases/TC-220-rust-lifecycle-api-contract.md).
**Complete positive inputs:** exact `native.native` for parse/check/package
and `zero` execution with no arguments/objects; state-result case D for a
fully supplied clause request; process-plugin construction for the complete
analyze source/model/subject/item request. Each typed predecessor is passed
only to its owning lifecycle operation, with its constructor's limits and
Cancel. Expect source/definition/capability identity preserved and matching
library/CLI JSON for the same admitted request (FR-300-AC-1/3).
**Refusal:** cancel the case-D check/run at the first charge; check/execute
returns `cancelled` / `requested`, no partial artifact; analyze/prove open
items instead become incomplete. A wrong predecessor artifact is a
compile-fail type assertion (FR-300-AC-2), not an invented runtime diagnostic.
These API observations need no universal wrapper. The prove-route snapshot
is not evidence of Rust API unavailability; QSL-4095 remains routing only.

#### V1-TOOL-003 — lossless CST and recovery

**Owner:** [FR-302-AC-1](../spec/functional/tooling/FR-302-preserve-lossless-cst.md#acceptance-criteria) through [FR-302-AC-3](../spec/functional/tooling/FR-302-preserve-lossless-cst.md#acceptance-criteria); [TC-222](../spec/test-cases/TC-222-lossless-cst-round-trip.md).
**Complete positive input:** prefix exact `native.native` bytes with
`// retained comment` and one newline. Parse and serialize unrecovered CST;
expect byte-identical source including trivia. **Adverse:** remove only the
final closing brace; retain original bytes, expose explicit recovery/proposed
edits and located spans, emit no checked package. FR-302-AC-2 already assigns
that outcome. It is an adverse/recovery vector, not a demand for an extra
fatal refusal or a new policy. Formatter refusal remains an independent
existing pair; no CST qualification run is claimed.

#### V1-TOOL-005 — semantic views and deterministic rendering

**Owner:** [FR-304-AC-1](../spec/functional/tooling/FR-304-query-and-render-model-views.md#acceptance-criteria) through [FR-304-AC-3](../spec/functional/tooling/FR-304-query-and-render-model-views.md#acceptance-criteria); [TC-224](../spec/test-cases/TC-224-model-query-and-rendering-determinism.md).
**Positive:** from `native.native`'s checked package select function `zero`
with an explicit identity root, traversal/filter/projection/bound and
versioned renderer profile. Repeated rendering has byte-equal output,
source-region and loss records. **Adverse:** select an absent subject, or
exhaust the explicit bound; refuse unknown/unsupported selection, or report
incomplete with omitted frontier, never partial equivalence.
**DECIDED (STD-778):** FR-304 now defines the `view-request/1` document: a view
kind of FR-298 (`package`, `node`, `outcome`, `counterexample`, `trace`,
`state-graph`), a subject, a finite `bound` and a renderer form (`json`,
`text`, `dot`) under the view's own profile (FR-304-AC-4 to AC-6). Renderer
identities are FR-298's forms; no other renderer is defined. The result
`view-result/1` carries `complete`, `rendered`, `regions` and the omitted
frontier. Existing routed handoff inspection is not
general semantic-view support; `fsl render` and `fsl query` are `unknown verb`
(exit 20) on driver 5472f909, so no semantic-view execution is verified and no
vector is authored (QSL-4237).

#### V1-TOOL-006 — explicit plugin contract

**Owner:** [FR-305-AC-1](../spec/functional/tooling/FR-305-load-explicit-rust-plugins.md#acceptance-criteria) through [FR-305-AC-4](../spec/functional/tooling/FR-305-load-explicit-rust-plugins.md#acceptance-criteria), [FR-331-AC-22](../spec/objects/interfaces/FR-331-backend-provider-envelope.md#acceptance-criteria),
[FR-462-AC-2](../spec/functional/tooling/FR-462-speak-the-plugin-wire.md#acceptance-criteria) and [FR-462-AC-10](../spec/functional/tooling/FR-462-speak-the-plugin-wire.md#acceptance-criteria).
**Complete positive input:** use
[process-plugin construction](#process-plugin-construction), the third-party
process-provider protocol seam with backend `fsl.test-process-provider`,
`Even` item, exact provider configuration, manifest and outcome construction.
It is distinct from first-party Kani. Expect `proved` / `trusted`, the backend
listed beside the native engines, one transmitted item at request index 0,
and the independent `Bounded` sibling unchanged from its native result.
**Refusal:** on that process boundary set frame-length bound 1048576 and
supply a declared frame length 1048577. Affected items settle `failed` with
`{"type":"tool-failure","defect":"frame-length","limit":1048576,"value":1048577}`;
independent routes remain unaffected and no verdict is synthesized.
No shared-library ABI or sandbox is implied. No run or new plugin flip is claimed.

#### V1-TOOL-007 — equivalent interpreter/AOT/JIT

**Owner:** [FR-306-AC-1](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria), [FR-306-AC-4](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria) and [FR-306-AC-5](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria); [TC-226](../spec/test-cases/TC-226-aot-jit-native-and-cache-parity.md).
**Complete positive input:** exact `native.native`, entry `zero`, no
arguments or objects, same accounting/preparation limits and Cancel on each
linked interpreter/AOT/JIT path. Expect integer 0 and equal complete outcomes
including identity/location/accounting; no backend identity leaks into the
semantic outcome. **Refusal:** select `--engine bogus`: unknown argument,
exit 20; select an unlinked named aot/jit backend: unsupported before stages,
exit 21, never fallback. Assert these typed library/category outcomes directly;
no new diagnostic wrapper or corpus selector format is needed. Whether the
selected build links all three engines is execution evidence, not a rule gap.

#### V1-TOOL-008 — identity-selected reusable libraries

**Owner:** [FR-307-AC-4](../spec/functional/tooling/FR-307-package-reusable-semantic-libraries.md#acceptance-criteria), [FR-307-AC-6](../spec/functional/tooling/FR-307-package-reusable-semantic-libraries.md#acceptance-criteria) and [FR-307-AC-7](../spec/functional/tooling/FR-307-package-reusable-semantic-libraries.md#acceptance-criteria);
[TC-227](../spec/test-cases/TC-227-reusable-semantic-library-resolution.md) `L01/L09`.
**Complete positive inputs:** use all three exact source files in
[library source construction](#library-source-construction), supplied identities
L/Z and main. Expect L's exact exported callee, sorted lock `[L,Z]`,
`checkValue(0)` true and `checkValue(5)` false. **Refusal:** remove supplied L
only; `missing_import` / `missing-selection` at main's `"L"` identity token.
Inserting `version "1.0.0"` instead gives `invalid_syntax` / `unexpected-token`
at `version`. These are FR-307-AC-6/TC-227 `L01/L06/L09` identity-selection
rules; no new policy or version/digest selector is added. Compute source spans
from those complete bytes. Selected compile/link execution remains unclaimed.

#### V1-TOOL-011 — admission across source revisions

**Owner:** [FR-452-AC-1](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria), [FR-452-AC-3](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria), [FR-452-AC-4](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria),
[FR-452-AC-5](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria) and [FR-452-AC-7](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria).
**Complete source construction:** at the typed gate boundary supply both
source provisions with exact [FR-202](../spec/objects/foundation/FR-202-authored-source-document.md)
`document_identity` string `example/compat`, original UTF-8 bytes below,
no segment map and no extracted body. Identity is exchange metadata, not an
invented source-header declaration. Both source bodies are:

```filament
language "ix:native" edition "1-draft";
profile v = "filament.value.complete/v1";
function test using v(x: Integer): Boolean pure { x >= 0 }
```

Select function `test`, integer argument 0, empty object environment, same
model/library inputs (empty), fitting limits. Prior and superseding are
explicitly designated by the caller; labels are ignored. **Positive:** both
admit/evaluate true, `holds`, exit 0. **Adverse:** replace only superseding
`>=` with `>`; regression names this case, violation exit 10; argument 1
still holds. Changing supplied document identity is a separate tool failure,
exit 30, no cases run. Unsupported/incomplete superseding outcomes stay
unresolved, exit21/22. These are typed gate inputs/outcomes, not a new JSON
case wire or FR-290 claim; fixture serialization/adapter work is separate.

#### V1-TOOL-012 — parent-profile refusal preservation

**Owner:** [FR-453-AC-1](../spec/functional/tooling/FR-453-preserve-parent-profile-refusals-under-layering.md#acceptance-criteria) through [FR-453-AC-8](../spec/functional/tooling/FR-453-preserve-parent-profile-refusals-under-layering.md#acceptance-criteria).
**Complete source construction:** both sides have this exact unit, differing
only in the selected profile identity string:

```filament
language "ix:native" edition "1-draft";
profile v = "filament.model.complete/v1";
function zero using v(): Integer pure { 0 }
```

The child replaces that identity with `filament.temporal.complete/v1` (E6).
Select that exact edge, same supplied definition closure, empty domains and
libraries, fitting compile limits. Both admit, so the comparison is
`not applicable` under FR-453's ordered rules, not a fabricated refusal.
For a positive refusal-preservation case replace the source body on both
sides with `function zero using v(): Integer pure { absentName }`;
`missing_declaration` / `missing-name` on both yields `holds`, retaining both
codes (FR-453-AC-2). **Adverse:** change any additional byte outside the
profile identity between paired sources, e.g. child function name zero→one;
the gate returns tool failure exit30 naming that case before comparison.
The separate distinguishing-unit constructor adds `time M dense unit ms;`
to a model-selecting unit: parent prohibition is declaration-form, child
admission is allowed, not typed-refusal weakening. The gate already defines
all six edges and witness rules; no new corpus wire/CLI policy is needed.

### Complete input constructions

The constructions below select complete existing inputs or complete API
builders at immutable source revisions. A constructor includes its named
helper definitions and their checked-in data, not just an assertion copied
from its test. Expected observations come from the cited FSpec criteria;
source constructors supply concrete inputs without certifying a test run.

#### State-result construction

Use FSL revision `136803f67ce49e9afa81f955543723df0d2db0dd`,
[clause witness input constructors](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/fsl-replay/src/spine/clause/tests/witness.rs#L39-L480).
The exact source is `witness_unit_text()`; domain is
`config_version_domain_document()` from the enclosing
[clause module](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/fsl-replay/src/spine/clause/tests.rs#L1526).
Those constructors include the language/profile/model header and package
input, not an AD-01 fragment. Select `AllBelow` at current snapshot `High`,
self `mid`. High has root version 0, mid version 600 parent root, leaf
version 700 parent mid. Its assessed observation and object identities are
those `Snapshot::High.document()` and `selection()` construct.

- **D:** `run("AllBelow", Snapshot::High, "mid")`, then
  `write_clause_run_result(&report)`. The clause quantifies
  `ints(sequence[0, self.versionNumber, self.versionNumber])` with `n < 500`.
  Therefore false is decided at element 600, index 1; a built-collection
  value path identifies that construction, no trace position is assigned,
  and basis is `decisive-counterexample`. The complete writer output includes
  format, disposition, usage, basis, witness, package and selected-claim data.
- **C:** `run("AllBelow", Snapshot::Low, "child")`, then the same writer;
  `[0,1,1]` has no refuting element, so true is `closed-scope`, no witness.
- **Z:** `run_clause(clause_request("AllBelow", Snapshot::High, "mid", 0))`,
  then the same writer. This supplies all request members, the exact source,
  admitted domain, snapshot bytes and default preparation limits; the final
  argument is the accounting work ceiling. Expect incomplete/work_units/0,
  basis unavailable and no witness, as FR-352-AC-30 requires.

The [existing complete construction](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/fsl-replay/src/spine/clause/tests/witness.rs#L820-L875)
shows the producer/reader boundary. For stored-member path evidence use
`witness_member::run_current("MemberAll", &[0,600,700])` with its
[complete domain/source/snapshot constructor](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/fsl-replay/src/spine/clause/tests/witness_member.rs):
expect deciding integer 600, index 1, object `mid`, the single member step
`history`, and the original quantifier occurrence. Do not interchange its
stored-collection path with D's built-collection path.

#### Protocol reader construction

Select exactly `.realizability[] | select(.id == "realizability-refuted")`
from [protocol vectors](../proposals/protocol-analysis/vectors.json).
For direct reader tests, JCS-encode its entire `expected` object, not only
`witness`. This is the complete `native-run-result/2` protocol-analysis
envelope. Its basis is decisive-counterexample, and its witness has deciding
node `Flow/finish/Done`, trace position `"2"`, no quantifier/index, and
`value_path.root` exactly equal to the case's `assessed_root` with empty steps.
The reader admits it. The `"02"` trace-position and added `index: 0`
mutations each refuse naming that member under FR-352-AC-15.

For the producer input, use that same case's complete `protocol_source`,
prefixed with the exact bytes of `context/prelude.native`; use the top-level
`context.model`, `context.initial_snapshot`, `context.package_namespace`
`pkg`, `context.protocol_subject` (including roles, universes, bounds and
max_candidates), and the case's exact `assessed_root`. The paths in `context`
are repository-relative; all three files are checked in under
[protocol context](../proposals/protocol-analysis/context/prelude.native).
This provides the complete producer context separately from the direct-reader
input; no universal new witness envelope is introduced.

#### Backend Witness construction

Use codegen revision `7f24256e503a9627843271a4f4bc325fecc7bda1`, exact
[`tc_035_real_kani_frame_counterexample_replays_through_qsl`](https://github.com/agent-ix/filament-contract-codegen/blob/7f24256e503a9627843271a4f4bc325fecc7bda1/tests/it/kani_obligations_state_frame.rs#L6944-L6997)
and its complete `Twin`/model/subject constructors. This is a reproducible
backend-origin input construction; the backend run has not been performed
in this documentation change.

1. `Twin::new()` supplies the full `test/bank` domain, native source,
   identities and operation/frame context from
   [native_twin.rs](https://github.com/agent-ix/filament-contract-codegen/blob/7f24256e503a9627843271a4f4bc325fecc7bda1/tests/state_frame_support/native_twin.rs),
   [model.rs](https://github.com/agent-ix/filament-contract-codegen/blob/7f24256e503a9627843271a4f4bc325fecc7bda1/tests/state_frame_support/model.rs)
   and [subject.rs](https://github.com/agent-ix/filament-contract-codegen/blob/7f24256e503a9627843271a4f4bc325fecc7bda1/tests/state_frame_support/subject.rs).
2. Call `generated_from_twin_with_ceilings(&twin, "BalanceNeverDrops",
   &STATE_FIELDS, "crate::subject::deposit_touching_audit", SMALL_FRAME_CEILINGS)`.
   The ceiling is 4 GiB memory and 120 seconds. Use its exact generated harness
   and checked `StateFrameIdentity`, not a handmade `#[kani::proof]` stub.
3. `falsified(prove(&forbidden.frame), <the exact audit-frame message>)`
   obtains installed Kani's actual retained playback. `prove_evidence` retains
   the result, full implementation/generated Rust and Cargo manifest under
   its per-test evidence directory. The construction produces the transcript;
   the placeholder provider bytes are never used.
4. Decode `(balance,audit)` with `playback_state`, execute
   `subject::deposit_touching_audit` natively, and form
   `twin.invocation("account", (balance,audit), (account.balance,account.audit))`.
   This supplies the exact matching pre/post snapshot and invocation documents.
5. Form `Run {harness: forbidden.frame.identity, playback: counterexample,
   decode_limits: native_twin::frame_decode_limits()}`; decode limits are
   1048576 bytes and 1024 values. Invoke
   `twin.frame_replay(&invocation, "account", "audit", &run).replay()`.
   FrameReplay binds the actual call-site/package/occurrence/domain and
   decoded prestate, renders its Witness and admits it with `Witness::parse`.

Expect Witness arm, `ReproducedWithEvaluatedWitness`, category `Violation`,
`FrameChange::FieldWrite` on object `account`, field `audit`.
The independent oracle is the implementation's audit-field write outside its
permitted frame. This is frame evidence, not a fabricated scalar FR-351 witness.
The exact run lock is `native_twin::run()`: original source identity
`agent-ix` / `test:state-frame-twin`, no dependencies, scalar accounting
`limits(1_000_000)`, one explicit `s1.input_bytes` set to
`DEFAULT_REPLAY_INPUT_BYTES`, no supplied ceilings/domain overrides and
`ReplayLimits::default()`. Package emission uses `StageLimits::default()`.
No independently recorded explicit S2–S4 table is claimed; the constructors'
exact defaults are part of this input.

For the adverse pair use the complete companion
`tc_025_real_kani_the_allowed_frame_effect_replays_as_a_respected_frame` in
that same module. Its allowed implementation proves and has no backend
counterexample; the fixture deliberately constructs playback at `(5,0)`.
Expect Witness `Inconclusive` and verdict disagreement
`proved: Violation, replayed: Success`, no found frame change. This is an
explicit adverse replay check, never claimed as backend-found falsification.
The separate `tc_035_a_playback_that_does_not_decode_is_refused_before_the_call_site`
constructor covers malformed harness/count/width with its typed decode refusal.

IR-92 owns materializing the backend receipt/replay vector for the corpus;
if immutable retained bytes or an expanded stage-limit table are required,
that existing owning-lane execution must capture them. The constructor is
fully specified here; it does not assert that such artifacts were generated
or checked during this PR. Input-only replay remains independent evidence.

#### Refinement certificate construction

At the same immutable FSL revision select
[`r43_a_stutter_refutation_written_for_a_false_refinement_is_rejected_at_its_extraction`](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/fsl-replay/tests/it/refinement_smt/false_claim.rs).
Use its complete `World::new(&cas_refines_counter())` input and
`with_request`/`certificate(request, 7)` builders, including the imported
`refinement_fixture` and `refinement_proofs` modules. The source contains
all seven step queries plus the initial query and the Alethe proof
construction; it is not a placeholder certificate or a query taken on trust.
The true mapping sends `commitA` to abstract `inc`; check is `Verified`.

For the adverse input perform the exact source replacement
`step Impl::Counter::commitA -> Spec::Counter::inc(self);` to
`step Impl::Counter::commitA -> stutter;`. Use the function's full `forged`
certificate construction: it assumes the actual encoded final assertion,
extracts an equality at the wrong conjunct using `and`, then resolves it.
The checked query identity still matches; reject the inference at index 1
of the `commitA` row, `ProofStepInvalid`. Its `certify_step_records` and
`settle_step_records` calls produce
`Inconclusive(CertificateRejected {rule, at})`. The independent semantic
oracle is that `commitA` changes value 0 to 1 while stutter requires unchanged
value; a refutation using unchanged-value equality has no valid extraction.
This exercises rule rejection, not TB-03's distinct query-mismatch variant.

#### Process-plugin construction

Use driver revision `01ad64bd8972b5e855663e0ba4e6fced8d85ecf7`,
[`analyze_provider_config_settles_an_item_on_the_process_provider`](https://github.com/agent-ix/filament-driver/blob/01ad64bd8972b5e855663e0ba4e6fced8d85ecf7/fsl-cli/tests/frontend_cli.rs#L1420-L1515),
including `AnalyzeRequest`, `ANALYZE_REQUEST`, `even_program`, `provider_config`
and their checked-in analyze-counter fixture. Exact items are
`{"claim":"Even","kind":"value-validity","backend":"fsl.test-process-provider"}`
and sibling `{"claim":"Bounded"}`. `Even(n: Integer)` is
`n * 2 - n = n`. Provider configuration is the explicit
`filament.provider-config/v1` entry for the test-provider executable with
arguments `fsl.test-process-provider`, `unbounded`, `proved`, and request-log
path. Source/document paths and model/subject inputs are supplied by that
complete request builder; no ambient plugin lookup is used.

The [process implementation](https://github.com/agent-ix/filament-driver/blob/01ad64bd8972b5e855663e0ba4e6fced8d85ecf7/fsl-test-provider/src/main.rs)
constructs the exact hello descriptor and result: backend
`fsl.test-process-provider`, advertised `(value-validity, unbounded)`, domain
`integer`, tool `fsl-test-provider` version `0.1.0`. Its framed
result maps the received item to `proved`; the driver admits it with
plugin certification `trusted`; no Kani manifest or
backend certificate is substituted. For the adverse transport construction
replace the incoming frame's eight-byte big-endian length with 1048577 under
bound 1048576; the reader rejects that length before allocating/consuming the
payload. The driver fixture intentionally exercises the third-party process
plugin boundary; its test executable's repository ownership does not make it
a first-party Kani provider.

#### Abstraction and implementation construction

Use the complete FSL
[ConfigVersion source/domain construction](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/examples/config-version/spine_unit.rs):
`DOMAIN_PACKAGE` is its checked-in `model.semantic-ir.json`, identity
`example/config-version`, versionNumber `Int[0,1000]`, optional parent,
population `config_history`, parameterless Boolean operation `attemptUpdate`
with frame modifying versionNumber. `unit_text()` supplies exact header,
profile `filament.model.complete/v1`, model selection, invariants
`ParentOrder`/`NoCycle` and postcondition `VersionAdvances`.
Append `function bump using v(c: Config::ConfigVersion): Integer pure {
deref(c).versionNumber + 1 }` as the independent value-validity item,
then this complete relation (one final newline):

```filament
abstraction A using v {
  type Config::ConfigVersion to "store::Version" { versionNumber to "number"; };
  population Config::config_history to "store::history";
  operation Config::ConfigVersion::attemptUpdate to "store::Version::attempt_update" receiver "self" ();
}
```

The named Rust implementation target is exactly:

```rust
pub mod store {
    pub struct Version { pub number: i64 }
    pub static history: [Version; 0] = [];
    impl Version {
        pub fn attempt_update(&mut self) -> bool { false }
    }
}
```

Select the checked `VersionAdvances` postcondition as the implementation
operation-contract item; its complete post is `(result implies
convert<Integer>(self.versionNumber) = pre(self.versionNumber) + 1) and
(not result implies self.versionNumber = pre(self.versionNumber))`.
Map versionNumber to number and the receiver to self; select Verus options
`[]`, record the actual selected Verus version. FR-350 requires an ensures
clause semantically equal to that post under those bindings; this request
contains no precondition or loop-invariant clause to invent. The target's
false result and unchanged field satisfy the post for every admitted input.
Removing only the operation binding refuses this selected emission item
before generation under FR-353-AC-3.

For item-local export use the complete existing
[`a_source_relation_is_emitted_and_unbound_items_name_the_population`](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/tests/it/abstraction_relation_inert.rs#L201-L293)
construction instead: its full `spine::unit_text()` plus
`function bump using v(c: Config::ConfigVersion): Integer pure { deref(c).versionNumber + 1 }`
and its object-only relation form the checked package. Its exact two item
selectors are the value-validity occurrence for `bump` and the
`OccurrenceKey` of state clause `ParentOrder`. `export_bindings` returns the
bump object's one binding and an `ExportRefusal::Unbound` for the
population-referencing ParentOrder item, naming the exact model package and
population key. Submit those two selectors together to observe independent
results. Adding the population relation from the full relation above makes
both references bound. The declaration's subset remains valid in the
adverse input; the referring item is what refuses.

For the malformed Rust spelling pair use the exact `SHOP` domain source,
`unit(binding)` source header, `declarations` and `checked_graph` constructors
in [abstraction_rust_syntax.rs](https://github.com/agent-ix/filament-spec-language/blob/136803f67ce49e9afa81f955543723df0d2db0dd/fsl-semantics/tests/it/abstraction_rust_syntax.rs#L19-L168).
Select binding `type M::Order to "store::Order" { id to "id"; };` in its
`filament.model.complete/v1` source. The admitted relation has exactly that
object key, Rust type and field map. Change only type path `store::Order`
to `9lives`: `invalid_model_binding` / `malformed-declaration`, exact quoted
segment span, no checked relation. This complete Order-domain construction
replaces the incomplete ConfigVersion prerequisite previously inferred from
TC-410 `AD-01`; that case's selector is retained as related binding coverage,
not claimed to contain its missing domain/header.

#### Library source construction

These are complete source bytes, each with one final newline. Supply only
`L` and `Z` under those exact identities, through FR-307's supplied-library
input (no version or digest). This instantiates TC-227 `L01/L06` with builtin
signature types and FR-307-AC-6's missing-selection mutation.

```filament
language "ix:native" edition "1-draft";
profile v = "filament.value.complete/v1";
function f using v(x: Int[0, 9]): Boolean pure { x < 5 }
```

The preceding bytes are library L. Library Z is:

```filament
language "ix:native" edition "1-draft";
profile v = "filament.value.complete/v1";
function z using v(): Integer pure { 0 }
```

The importing main source is:

```filament
language "ix:native" edition "1-draft";
profile v = "filament.value.complete/v1";
import "Z" as z;
import "L" as l;
function checkValue using v(x: Int[0, 9]): Boolean pure { l::f(x) }
```

Expect main lock identities `L`, `Z` in ascending order, `l::f` resolved to
L's exact exported function node, and `checkValue(0)` true / `checkValue(5)` false.
Remove supplied L only: refuse `missing_import` / `missing-selection` at
main's `"L"` token. Independently insert `version "1.0.0"` after that token:
refuse `invalid_syntax` / `unexpected-token` at `version`, before evaluation.
Compute source regions from these exact bytes.

### Verified implementation ownership

Structured tracker reads on 2026-12-03 returned the following ownership and
status. A Backlog owner is a breadth dependency, not proof a selected request
currently refuses. Done is implementation history, not a run of these new
recipes. Only the pre-read prove snapshot has a measured staged outcome here.

| Capability slice | Verified owner/status | Meaning for these recipes |
| --- | --- | --- |
| BACK-003 | IR-172/173 Done | Existing lowering/reader slices. |
| BACK-004/014 | IR-94/95 Done | Existing exact execution-oracle slices. |
| BACK-006, EVID-006 | IR-92 Backlog | Complete counterexample replay/minimization breadth. |
| BACK-007 | IR-99 Backlog | OCL mapper breadth. |
| BACK-008 | IR-98 Backlog | SysML/KerML mapper breadth. |
| BACK-009 | IR-97 Backlog | FRETish mapper breadth. |
| BACK-007–013 | IR-91 Backlog | Common output/accounting/containment breadth. |
| BACK-015/016 | QSL-45/3630/3666 Done | Existing result producer/reader slices. |
| BACK-017 | VER-2 Backlog | Owner exists; generic kind rule still missing. |
| BACK-018 | QSL-46 Done | Existing registry surface. |
| BACK-019 | IR-34 Backlog; QSL-3908 Done | Backend breadth; existing solver settlement. |
| BACK-020 | IR-32 Backlog | Verus emission breadth. |
| BACK-021/022 | QSL-36/512/513/514 Done | Existing binding/export seam. |
| BACK-023 | QSL-662/1231 Done | Existing core certificate checker. |
| BACK-024 | IR-33 Backlog | Differential corpus breadth. |
| EVID-001/003/004/006 | VER-4 Backlog | Evidence attachment/independent ledger breadth. |
| EVID-003/004 | QSL-603 Done | Existing scoped qualification runner. |
| EVID-007/008/009 | QSL-45/519/1897 Done | Existing state/protocol witness slices. |
| EVID-007 comparisons | QSL-2428 Done | Existing comparison witness extension. |
| EVID-008 temporal | QSL-1632 Done | Resolved temporal witness placement. |
| EVID-009 limit payload | QSL-3543 Done | Existing bound/setting payload. |
| Clause corpus execution | QSL-4097 In Progress | Adapter retains item/witness/provenance. |
| Prove CLI routing | QSL-4095 In Progress | Flip for pre-read route refusal only. |

### Remaining decisions and input dependencies

**SPEC DECISION:** BACK-017 still lacks its generic decomposition declaration,
subject/query and declaration-to-kind rule. Each row identifies that precise
boundary. EVID-001, EVID-006 and TOOL-005 were decided by STD-778 (FR-310-AC-4
to AC-6, FR-312-AC-4 to AC-6, FR-304-AC-4 to AC-6); their consumers are
tracked by QSL-4237. Existing semantic rules are not
reopened merely because a fixture, CLI wrapper or qualification adapter is absent.

**DECIDED (STD-779, STD-780):** the verdict wires of V1-PROT-017, 019, 020, 021
and 022 are fixed in FR-059 "Recording obligation entries on the wire"
(FR-059-AC-8 to AC-14, FR-056-AC-6, FR-057-AC-9, FR-058-AC-11 and AC-12).
017 is the `channel-premise` entry (`pending`, `satisfied`, or `violated` with
`duplicated`, `misordered`, `unexpected`, `missing` or `wrongly-correlated`); 019 is the `window` entry (`satisfied`; `violated` with
`unexpected`); 020 is one `compensation` entry per registration key with no
`created` flag; 021 adds the `retry-bound-exceeded` violation (cause
`unexpected`) and the `limit-reached` refusal over `temporal.limits.max_compensation_*`;
022 adds the three ordering violations and, in an open recording, `pending`
with `awaiting` for a missing input. They extend the
FR-990 `obligations` entry of the `filament-outcome/1` result; no FR-271 code
is added. The consumer work, including the FSL FR-990, FR-895 and FR-636
amendment, is QSL-4281 (compensation entries) and QSL-4282
(corpus subject and vectors). No vector exists for any of the five rows.

BACK-006 now has a complete reproducible backend-origin constructor. IR-92
owns materializing its real backend receipt and any expanded limit table
required by the vector lane; no newly generated receipt or execution is claimed.
No placeholder or Input-only replay is promoted to backend Witness evidence.
Missing runs and corpus adapters are execution work under these recipes, not
specification decisions or evidence of semantic unavailability.

## Source census

The inventory was formed from three independent source classes. A source being
listed here means it has been accounted for, not that its prior scope decision
remains authoritative.

| Source class | Enumerated input | Atomic accounting |
| --- | --- | --- |
| Historical capability groups | Every `V1-001` through `V1-051` row in `proposals/filament-v1/capabilities.md` | Every group identifier appears in one or more `Origin` cells above; compound groups were split. |
| Current compiler refusals | `helper`, `rec`, `set`, `bag`, `Set`, `Bag`, `OrderedSet`, `collect`, `flatten`, `cast`, `tuple`, `Tuple`, `Decimal`, `Rational`, `allInstances` in the FSL tokenizer | Each spelling maps to V1-EXPR-003/004/013/014, V1-TYPE-004/005/012/015/016/017/023/030. Case variants share semantics but remain enumerated here. |
| Prose-only exclusions | richer numerics and units; recursive values; inherited/redefined models; uncertainty/repair; projection/realizability/refinement; dynamic protocols; relational and hyperproperty analysis; simulation, synthesis and workflow driving; editor/CST/tool APIs; plugins/JIT/libraries | Each named item has a Required row above and therefore cannot disappear behind prose. |

## Table invariants

1. every inventory row begins with one unique `V1-` ID;
2. every row has class `Required` or `Integrity`;
3. all 51 historical group IDs and all 15 compiler refusal spellings occur in
   the source census or an `Origin` cell.
