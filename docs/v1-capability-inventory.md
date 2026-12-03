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
seven EVID and eleven TOOL capabilities. The five existing grounded pairs are
BACK-005, BACK-025 and TOOL-002/004/010. The remaining set is 23 BACK plus
15 EVID/TOOL pairs: **38 pairs**, rather than the earlier reported 37.
The section-8 remainder is seven EVID plus eight TOOL pairs.

An operation-level refusal before input decoding is a route snapshot. It
cannot establish the row's semantic positive or refusal behavior. A recipe
marked **SPEC DECISION** identifies an absent normative rule. A missing
execution adapter or unverified flip dependency is an implementation evidence
gap, kept separate from a missing rule. An absent implementation key is not
supplied by guessing an audit-register row.

The existing BACK-005 pair remains a tool/`prove` route snapshot. Its later
request uses `operation-contract` for the state-invariant clause under
[FR-833](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#conformance-vector-applicability).
BACK-025 remains a language/`export` pair. Their corpus inputs and outcomes
remain owned by their existing vectors.


The [driver dispatch snapshot](https://github.com/agent-ix/filament-driver/blob/01ad64bd8972b5e855663e0ba4e6fced8d85ecf7/fsl-cli/src/cli.rs#L2489-L2529)
routes `analyze`, `monitor`, `replay` and `inspect`. It still sends `prove`
and `generate` to the
[pre-read refusal](https://github.com/agent-ix/filament-driver/blob/01ad64bd8972b5e855663e0ba4e6fced8d85ecf7/fsl-cli/src/cli.rs#L2667-L2685):
`unsupported_operation` / `operation-not-routed`, exit 21. QSL-4095 owns the
`prove` route flip. This snapshot does not establish any backend's settlement.

### Backend vector recipes

The provider seeds below name exact cases in the published
[check-arm vectors](../proposals/backend-check-arm-v1/vectors.json) or
[provider vectors](../proposals/backend-provider-v1/vectors.json).
A provider document is not a `native-prove/1` request. Preserve its package,
registry, subject, domain and checked claim when adapting it; caller-supplied
`request_index`, `extent` and `candidates` are forbidden by [FR-833-AC-5](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria).

These recipes define normative observations at their named boundaries.
Except for the explicitly retained route snapshot, no current execution or
row-specific implementation flip key has been verified. Missing adapters,
source bindings and engine availability remain execution evidence gaps;
QSL-4095 removes only the `prove` route refusal.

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
**Positive:** read [positive-all-families.json](../proposals/checked-package-v2/fixtures/positive-all-families.json)
with its declared dependencies and nominal evidence, then lower its supported
nodes. Retain schema version, type, stable identity, locus and every
reachable dependency in cycle-free IR. **Refusal:** reorder one application's
dependencies out of ascending node-ID order; package admission refuses
`invalid_semantic_graph` before lowering or target emission.
**Execution:** checked-package reader/lowerer, not prove. This adverse case
checks IR admission. A lowerer-specific unsupported-node case additionally
needs an explicitly declared supported subset and a node outside that subset;
the inventory does not select a missing representation or assign a CLI exit.

#### V1-BACK-004 — typed IR execution outcomes

**Owner:** [FR-195-AC-1](../spec/functional/ir-proof/FR-195-lower-complete-contract-ir.md#acceptance-criteria), [FR-306-AC-1](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria), [FR-306-AC-4](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria) and [FR-306-AC-5](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria);
[TC-226](../spec/test-cases/TC-226-aot-jit-native-and-cache-parity.md) owns backend parity.
**Positive:** execute each independently authored family fixture through the
IR interpreter and the selected linked backend; compare the complete value,
refusal, undefined or incomplete outcome, including location and accounting.
The all-families package above is an admission seed, not an execution entry
with supplied arguments. **Refusal:** `--engine nonexistent` is unknown
argument, exit 20; a named but unlinked `aot` or `jit` backend is unsupported
before stages, exit 21, with no fallback. **SPEC DECISION:** the owning
contracts do not supply one concrete seven-family execution fixture with a
complete non-Boolean oracle, nor exact engine-selection refusal
code/cause/locus. Do not turn a node census into execution evidence.

#### V1-BACK-006 — native counterexample replay

**Owner:** [FR-197-AC-3](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria), [FR-197-AC-7](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria), [FR-197-AC-13](../spec/functional/ir-proof/FR-197-replay-backend-counterexamples.md#acceptance-criteria) and [FR-833-AC-11](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria).
**Positive:** provider vector `kani-outcome-refuted-transcript` with its
associated request/package supplies a Witness transcript. Replay under the
same package, domain and recorded stage limits; agreement yields
`reproduced-with-evaluated-witness` and a `refuted` terminal with the original
failing occurrence locus; routed prove exits 10. **Adverse:** change only the
expected verdict so replay disagrees. Settle `inconclusive` with replay
parity, never the backend's unconfirmed verdict; prove exits 22. The separate
`plugin-outcome-refuted-assignments` seed is Input replay: agreement yields
`reproduced-without-witness`, never evaluated-witness evidence.
**Execution:** runtime replay plus provider guard; prove alone does not
establish replay. Actual transcript availability and replay execution remain
unverified.

#### V1-BACK-007 — OCL output accounting

**Owner:** [FR-122-AC-1](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria), [FR-122-AC-3](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria), [FR-122-AC-4](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria) and [FR-122-AC-5](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria);
[OCL admitted fragment](../proposals/filament-v1/output-mappings/ocl-2.4.md#admitted-fragment).
**Positive:** select a scalar bound or invariant of `ConfigVersion` with an
explicit receiver/field/model correspondence. A bounded integer comparison
with proved intermediate bounds maps to a preserved OCL invariant under the
selected exact mapping. **Adverse:** replace its integer literal with exact
rational `1/2`; record `unrepresented`, no output region, and the source-bound
cause in its FR-298 record. **SPEC DECISION:** the profile does not provide a
complete executable mapping request/correspondence fixture or the concrete
cause vocabulary and CLI result needed for a fixed refusal vector. The
normative `unrepresented` classification is not an invented CLI refusal.
The operation is export/mapping, not prove; no live exporter flip is verified.

#### V1-BACK-008 — SysML/KerML output accounting

**Owner:** [FR-123-AC-1](../spec/functional/output-mapping/FR-123-generate-bounded-sysml-kerml-output.md#acceptance-criteria) through [FR-123-AC-5](../spec/functional/output-mapping/FR-123-generate-bounded-sysml-kerml-output.md#acceptance-criteria);
[SysML/KerML admitted fragment](../proposals/filament-v1/output-mappings/sysml-2.0-kerml-1.0.md#admitted-fragment).
**Positive:** map a total Boolean/scalar requirement with explicit native
identity, type, unit, attribute and library correspondence to a requirement
definition and `require constraint`; retain native identity in its manifest.
**Adverse:** replace only the scalar attribute expression with an operation's
pre/post-anchored expression. Record `unrepresented` and emit no substitute
model or output region. **SPEC DECISION:** complete source/correspondence
request bytes and exact non-preservation cause/CLI result are not assigned.
Export/mapping owns this pair; no current exporter outcome or flip is verified.

#### V1-BACK-009 — FRETish output accounting

**Owner:** [FR-124-AC-1](../spec/functional/output-mapping/FR-124-generate-bounded-fretish-output.md#acceptance-criteria) through [FR-124-AC-5](../spec/functional/output-mapping/FR-124-generate-bounded-fretish-output.md#acceptance-criteria);
[FRETish admitted fragment](../proposals/filament-v1/output-mappings/fretish-3.1.md#admitted-fragment).
**Positive:** use fixed-sample eventual interval `[0,2]` with a total mapped
Boolean response, explicit component/signal catalog, exact sampling period,
unit, trigger/capture rule and complete window. Emit the within-2 FRETish
sentence with a `conditional` FR-298 record retaining every condition.
**Adverse:** change only the lower endpoint to 1, producing `[1,2]`; emit no
substitute sentence. **SPEC DECISION:** the profile permits `unrepresented`
or `refused` here and does not select one concrete refusal cause/CLI exit or
complete mapping request. A vector must not arbitrarily choose between those
allowed classifications. No exporter implementation flip is verified.

#### V1-BACK-010 — immutable deterministic packages

**Owner:** [FR-125-AC-1](../spec/functional/output-mapping/FR-125-produce-deterministic-output-packages.md#acceptance-criteria) through [FR-125-AC-5](../spec/functional/output-mapping/FR-125-produce-deterministic-output-packages.md#acceptance-criteria), [FR-299](../spec/objects/output-mapping/FR-299-generated-output-package.md);
[TC-154](../spec/test-cases/TC-154-refuse-output-mapping-mismatch-and-exhaustion.md) and [TC-155](../spec/test-cases/TC-155-separate-structural-observation-from-preservation.md).
**Positive:** assemble the same admitted mapping request, exact profile and
generator, complete FR-298 record set and target bytes twice, changing only
ambient path, time or locale. Target bytes, records and componentwise package
identity remain equal. **Adverse:** change one semantic target byte; equality
must fail or the package must refuse. An out-of-range generated region
refuses assembly with no partial package. **SPEC DECISION:** the contracts
provide no complete executable package request/bytes or fixed assembly
refusal code/cause/CLI exit for these alternatives. This is a package-assembly
case, not a prove claim; no live flip is verified.

#### V1-BACK-011 — complete obligation accounting

**Owner:** [FR-121-AC-1](../spec/functional/output-mapping/FR-121-account-for-every-output-obligation.md#acceptance-criteria) through [FR-121-AC-5](../spec/functional/output-mapping/FR-121-account-for-every-output-obligation.md#acceptance-criteria).
**Positive:** request the BACK-007 integer and rational obligations together.
Supply exactly one ordered source-bound FR-298 record per requested
obligation, including the rational's non-preservation record, and no
unrequested record. **Refusal:** delete only that rational record; assembly
refuses and returns no partial package, never defaulting to preservation.
**SPEC DECISION:** exact assembly cause/code/CLI exit and a complete concrete
package fixture are absent. The rejection rule itself is defined.
The boundary is output-package assembly; no current execution/flip is verified.

#### V1-BACK-012 — external text cannot gain native authority

**Owner:** [FR-122-AC-5](../spec/functional/output-mapping/FR-122-generate-bounded-ocl-2-4-output.md#acceptance-criteria), [FR-124-AC-5](../spec/functional/output-mapping/FR-124-generate-bounded-fretish-output.md#acceptance-criteria) and
[the native authority boundary](../spec/assurance/AD-003-native-filament-language-charter.md#system-boundary).
**Positive:** emit OCL from a native source while retaining that native source
as authority; accepting the text in an external observer does not certify
native preservation. **Adverse:** offer the generated OCL as authoritative
native source or checked input; it cannot become a second authored formal
language. **SPEC DECISION:** no generic external-language import request,
independently owning FR/AC or uniform refusal code/cause/locus/exit is defined
for that attempt. Do not invent an import syntax or assign it a prove refusal.

#### V1-BACK-013 — production and qualification runtime containment

**Owner:** [NFR-061](../spec/non-functional/NFR-061-contain-output-mapping-dependencies.md) and the observation audit [TC-147](../spec/test-cases/TC-147-audit-observation-executable-boundary.md).
**Positive:** remove an optional observer and reproduce the identical pure
Rust output package; inspect manifests and execution boundaries for absence
of mandatory Java, Node or Electron semantics. **Adverse:** introduce a
mandatory foreign runtime into the owned production/qualification path;
containment inspection fails. Observer unavailability refuses only the
observation and leaves the output package unchanged. **SPEC DECISION:** this
is a build/containment audit with no program-level owning FR/AC or native
source refusal code/locus/exit. A `.native` prove refusal cannot stand in for
that audit. No staged program outcome or flip key is defined here.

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

**Owner:** [FR-352-AC-1](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-2](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-6](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria),
[FR-352-AC-21](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-23](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria).
**Positive:** use the complete `native-run-result/2` missing-parent refusal
example in FR-352-AC-23; retain `invalid_runtime_input` / `missing-member`,
every assigned locus member and `basis: unavailable`; the strict reader
admits it. For decisive generation, use [FR-351-AC-9](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria)'s comparison of versions
600 and 0 and retain its exact operands/path through FR-352-AC-21.
**Refusal:** change only `format` to `native-run-result/1`; refuse
`unsupported-version` before consumption regardless of payload.
**Execution:** run producer and strict reader. A reader-only example does not
establish witness generation. The direct-reader rule assigns no CLI exit;
its diagnostic wrapper/adapter and current producer outcome remain unverified.

#### V1-BACK-016 — no wire substitution

**Owner:** [FR-352-AC-2](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-014](../spec/functional/foundation/FR-014-read-exact-wire.md).
**Positive:** read FR-352-AC-21's `/2` comparison document with its witness
intact. **Refusal:** independently change its identifier to
`native-run-result/1` or remove it; refuse `unsupported-version` before
consumption. A consumer requiring the witness regenerates against `/2` and
never infers `/2` from payload. **Execution:** exact-version strict reader,
not prove. **SPEC DECISION:** a fixed corpus refusal additionally needs the
reader's concrete diagnostic wrapper, locus and operation/CLI mapping;
`unsupported-version` is not automatically a catalog diagnostic code.

#### V1-BACK-017 — decomposition implication

**SPEC DECISION:** the inventory's generic parent/child admitted-result
implication has no owning decomposition declaration, executable subject/query
encoding or declaration-to-FR-290-kind rule. [FR-833](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md)'s applicability table
explicitly adds no generic implication kind. [FR-485-AC-1](../spec/functional/ir-proof/FR-485-check-operation-contract-items.md#acceptance-criteria)'s implication form
belongs to a refinement simulation and does not assign other declarations a
kind. First define that owner and mapping, then its concrete positive and
refusal cases. The inventory's absent-backend `unsupported` warning cannot
name an invented capability. No exact owning FR/AC, executable input,
code/locus/exit or implementation flip is established for this generic pair.

#### V1-BACK-018 — registration catalog

**Owner:** [FR-290-AC-7](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-10](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria), [FR-290-AC-13](../spec/objects/protocol/FR-290-protocol-claim-kind.md#acceptance-criteria) and [FR-331-AC-22](../spec/objects/interfaces/FR-331-backend-provider-envelope.md#acceptance-criteria).
**Positive:** register provider vector `kani-hello`: Kani 0.56.0, bounded
`operation-contract`/`value-validity`, collection/integer/population domains.
**Refusal:** replace only its `domains` with `[]`; refuse
`invalid_capability` / `invalid-domains` keyed by backend identity, admitting
no descriptor. Duplicate backend identity is a different mutation and cause.
**Execution:** descriptor registration, not a selectable prove claim.
**SPEC DECISION:** any additional mapping from a catalog's lowering targets
to compiler output operations needs its owning contract; architecture alone
does not supply that catalog wire. No live registration flip is verified.

#### V1-BACK-019 — SMT registration and forms

**Owner:** [FR-349-AC-1](../spec/functional/ir-proof/FR-349-register-smt-backend.md#acceptance-criteria) through [FR-349-AC-8](../spec/functional/ir-proof/FR-349-register-smt-backend.md#acceptance-criteria); [TC-266](../spec/test-cases/TC-266-smt-backend-registration.md) cases `SMT03/04`.
**Positive:** `SMT03` selects a `value-validity` claim inside cvc5's advertised
mode/form subset with Z3 absent. Retain cvc5's settlement and warn about the
missing independent cross-check, rather than declaring it unsupported.
**Refusal:** `SMT04` selects induction while the descriptor advertises only
quantification; return `unsupported_projection` /
`unsupported-requested-capability`, warn naming induction, emit no artifact;
routed prove exits 21. These techniques are forms, not new capability kinds.
**Execution:** registration/negotiation plus the SMT engine. The positive
still requires concrete checked source/query bytes and an independently
expected cvc5 verdict. No SMT implementation flip has been verified;
QSL-4095 provides routing only.

#### V1-BACK-020 — Verus emission with explicit bindings

**Owner:** [FR-350-AC-1](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria), [FR-350-AC-2](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria), [FR-350-AC-5](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria),
[FR-350-AC-6](../spec/functional/ir-proof/FR-350-emit-verus-contracts.md#acceptance-criteria) and [FR-353-AC-3](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria); [TC-267](../spec/test-cases/TC-267-verus-contract-emission.md) `VER01`.
**Positive:** use [TC-410](../spec/test-cases/TC-410-abstraction-declaration-syntax.md) `AD01`'s exact abstraction bindings and a bound
`ConfigVersion.attemptUpdate` contract targeting
`store::Config::attempt_update`; generated `requires`, `ensures` and
invariants correspond to the bound clauses and record Verus version/options.
**Refusal:** remove only a referenced operation binding;
`missing_declaration` / `missing-name` names the unbound element and owner
before generation, while an independently bound sibling continues.
**Execution:** generation/verification, possibly a bound `operation-contract`
prove stage. The full contract, Rust function and expected emitted bytes
still need an executable fixture. Missing Verus registration does not undo
an SMT proof; `VER01` retains that proof/certification with a warning.

#### V1-BACK-021 — abstraction declaration checking

**Owner:** [FR-450-AC-1](../spec/functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md#acceptance-criteria), [FR-450-AC-5](../spec/functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md#acceptance-criteria), [FR-450-AC-7](../spec/functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md#acceptance-criteria) and [FR-353-AC-1](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria);
[TC-410](../spec/test-cases/TC-410-abstraction-declaration-syntax.md) `AD01` is the exact source example.
**Positive:** reuse `AD01` and its declared `ConfigVersion` model: three
bindings, fields `parent` to `0` and `version` to `ver`, population to
`configs`, operation to its named function, receiver `self`, parameter
`next` to `next_version`. Preserve its exact keys. **Refusal:** change only
Rust type path `store::Config` to `9lives`; return
`invalid_model_binding` / `malformed-declaration` naming the malformed
segment and source span. **Execution:** source compile/check, not a separate
proof kind. CLI input refusal exits 20; calculate spans from authored bytes.
Current compiler execution and a row-specific flip remain unverified.

#### V1-BACK-022 — refuse an unbound referenced model element

**Owner:** [FR-353-AC-2](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria) and [FR-353-AC-3](../spec/functional/ir-proof/FR-353-declare-abstraction-relation.md#acceptance-criteria); [TC-268](../spec/test-cases/TC-268-abstraction-relation-binding.md) `AB01`.
**Positive:** use `AD01` with every element referenced by the implementation
item bound; generation proceeds with the full relation. **Refusal:** remove
only the `Configs` population binding while retaining an item referencing
`Configs` and an independent bound item. Return `missing_declaration` /
`missing-name`, naming `Configs` and its owning model, before generation;
the bound sibling continues. The subset declaration itself still checks
under [FR-450](../spec/functional/ir-proof/FR-450-spell-abstraction-relation-declaration.md); the referring item fails. **Execution:** code-generation
stage, possibly under `operation-contract`; it needs the complete generated
item fixture and verified adapter/result mapping. No engine flip is verified.

#### V1-BACK-023 — core-checked certification

**Owner:** [FR-354-AC-1](../spec/functional/ir-proof/FR-354-record-proof-trust-basis.md#acceptance-criteria) through [FR-354-AC-6](../spec/functional/ir-proof/FR-354-record-proof-trust-basis.md#acceptance-criteria); [TC-269](../spec/test-cases/TC-269-proof-trust-basis.md) `TB01/02/03`.
**Positive:** `TB01` supplies a certificate whose queries equal the core's
query and whose checked proofs refute it; settle `proved` / `certified`,
prove exit 0. **Adverse:** `TB03` changes the encoded query to another depth
while keeping an internally valid proof; settle
`inconclusive` / `certificate-rejected{rule,at}`, naming query mismatch,
prove exit 22. Absent certificates or unrecognized unchecked rules instead
give `proved` / `uncertified` (`TB02`); [FR-833-AC-13](../spec/functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md#acceptance-criteria)'s certification guard
is a separate case. **Execution:** core certificate checker; a prove request
alone supplies no certificate. Concrete query/proof bytes and a current
checker run are still required; no certificate-engine flip is verified.

#### V1-BACK-024 — independent SMT/native parity

**Owner:** [FR-355-AC-1](../spec/functional/ir-proof/FR-355-check-smt-runtime-differential-parity.md#acceptance-criteria) through [FR-355-AC-6](../spec/functional/ir-proof/FR-355-check-smt-runtime-differential-parity.md#acceptance-criteria); [TC-270](../spec/test-cases/TC-270-smt-runtime-differential-parity.md).
**Positive:** take `VV-01`'s `x + 1 > x` over `Int[0,255]`, holding identical
package/domain/claim identity on both engines; SMT `proved` and native
holding at every domain member agree. **Adverse:** mutate only the recorded
SMT verdict to `refuted` while native holds; report explicit parity failure
naming the corpus member and both unchanged verdicts. Dropping the last
member of an advertised obligation form refuses the corpus naming that
form ([FR-355-AC-6](../spec/functional/ir-proof/FR-355-check-smt-runtime-differential-parity.md#acceptance-criteria)). **SPEC DECISION:** no differential report wire,
refusal code/cause or CLI exit is assigned here. `VV-01` is a candidate seed,
not evidence of all-form coverage or an executed SMT query. This is a
qualification comparator, not a single prove result; no parity flip is verified.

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
TOOL-001/003/005/006/007/008/011/012. Preserve TOOL-002/004/010's existing
corpus pairs, including their historical route snapshots.

As in section 7, these are normative recipes, not observed compiler results.
No additional row-specific staged outcome or flip key is verified. In
particular, no verified key is available for EVID-003/004/007/008/009.
The corpus documentation retains `VER-4`/`OBS-6` for EVID-001 and
`IR-92`/`VER-4` for EVID-006; the underlying register is unavailable, so these
references do not establish an executable current outcome or a verified new
flip. QSL-4095 owns only the already identified prove-route change.

#### V1-EVID-001 — typed evidence attachment

**Owner:** [FR-310-AC-1](../spec/functional/ecosystem/FR-310-link-semantic-subjects-to-evidence.md#acceptance-criteria), [FR-310-AC-2](../spec/functional/ecosystem/FR-310-link-semantic-subjects-to-evidence.md#acceptance-criteria) and [FR-310-AC-3](../spec/functional/ecosystem/FR-310-link-semantic-subjects-to-evidence.md#acceptance-criteria).
**Positive:** keep claim, semantic subject, assumption, method/provider, run,
independent evidence and attributed decision as distinct typed identities.
A discharge path starts at the claim, reaches independent evidence and ends
at the decision, retaining scope and provenance. **Refusal:** replace only
the attachment's subject identity with its run identity; refuse cross-kind
substitution. A cycle without independent evidence remains unresolved.
**SPEC DECISION:** FR-310 and [TC-230](../spec/test-cases/TC-230-semantic-assurance-traceability.md) supply neither concrete graph
constructors/input wire nor a complete example or closed refusal
code/cause/locus/exit. This is an evidence-attachment consumer, not a compile
request; do not invent JSON for the illustrative graph. Execution and its
attachment adapter remain unverified.

#### V1-EVID-003 — complete independently authored vectors

**Owner:** [FR-311-AC-1](../spec/functional/ecosystem/FR-311-qualify-complete-v1-corpus.md#acceptance-criteria), [FR-336-AC-1](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria), [FR-336-AC-2](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria) and [FR-336-AC-4](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria).
**Positive:** begin with [the corpus fixture](../proposals/conformance-corpus-v1/fixtures/complete-v1.json)
for its exact schema shape. A full-inventory positive additionally requires
one primary row per actual inventory ID with independently authored positive
and adverse vectors; the current partial fixture is not that positive.
**Refusal:** remove `class` from one existing vector in a copy; structural
validation rejects that required member. Removing a required vector while
retaining its selected scope instead makes qualification incomplete.
**SPEC DECISION:** the schema/FR does not assign a stable schema-refusal
code/cause/exit/locus document. A complete independent full-inventory corpus
is required source material, not an invented success oracle. The consumers
are corpus validation and the selected qualification runner; no complete
scope run or implementation flip is verified.

#### V1-EVID-004 — independent qualification scopes

**Owner:** [FR-311-AC-2](../spec/functional/ecosystem/FR-311-qualify-complete-v1-corpus.md#acceptance-criteria), [FR-336-AC-3](../spec/objects/interfaces/FR-336-conformance-corpus.md#acceptance-criteria) and [NFR-075](../spec/non-functional/NFR-075-require-complete-qualification-coverage.md).
**Positive:** run all required language vectors successfully in language
scope while retaining a separate monitor vector as `unexecuted`. Language
scope may succeed; it cannot qualify monitor scope. **Adverse:** select that
monitor scope, or change a required language result to `unsupported`;
retain the corresponding gap and refuse to claim that scope complete.
**SPEC DECISION:** [TC-231](../spec/test-cases/TC-231-complete-v1-qualification-coverage.md) provides no complete two-scope corpus/report
fixture or closed scope-failure code/cause/locus/exit representation.
This is a qualification-report assertion, not a source syntax refusal or an
analyze claim. No complete scoped execution or flip key is verified.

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
**SPEC DECISION:** FR-312 defines no concrete lineage wire, complete fixture
or fixed lineage failure code/cause/locus/exit. Runtime replay support alone
does not establish this evidence boundary; no lineage run is verified.

#### V1-EVID-007 — exact decisive witness components

**Owner:** [FR-351-AC-1](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-5](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-7](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria),
[FR-351-AC-8](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-352-AC-14](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-15](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria).
**Positive:** FR-351-AC-7's `forall` refuted at its third element retains
the quantifier occurrence, exact element, index 2 and stored-collection path.
The protocol variant uses FR-352-AC-14's decisive `realizability` record:
request `assessed_root` supplies the observation/object root, `steps` is
empty, deciding-element text is the deciding node's JCS NodeId, and trace
position is zero-based canonical decimal. **Refusal:** remove only
`assessed_root.observation`; FR-351-AC-8 requires
`invalid_runtime_input` / `missing-member` naming it. Independently change
the protocol record's `trace_position` to `"02"`; FR-352-AC-15 requires a
located wire refusal naming that member. **Execution:** protocol analysis
and strict reader, not a new generic proof kind. The collection still needs
its complete source/observation input. A direct reader has no universal CLI
exit; no row execution or flip key is verified.

#### V1-EVID-008 — family-neutral witness shape

**Owner:** [FR-351-AC-2](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-5](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-8](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria),
[FR-352-AC-7](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-14](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-15](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria); [TC-254](../spec/test-cases/TC-254-separating-witness-record.md).
**Positive:** compare TC-254's decisive collection, temporal and protocol
records, preserving each family's assigned members and absence. Collection
assigns quantifier/index; the protocol record of FR-352-AC-14 has neither,
an object root, empty steps and trace position. **Refusal:** add `index: 0`
to that protocol record; FR-352-AC-15 refuses a located wire diagnostic naming
`index`. **SPEC DECISION:** complete three-family inputs and their containing
adapter envelopes are not supplied by TC-254. FR-352-AC-10 gives temporal
clause runs no top-level witness and puts temporal counterexamples inside
`disposition.temporal`; do not invent universal top-level placement. General
reader code/cause/CLI mapping is also unspecified. No cross-family execution
or flip is verified.

#### V1-EVID-009 — witness-free incomplete outcomes

**Owner:** [FR-351-AC-3](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-4](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria), [FR-351-AC-5](../spec/objects/protocol/FR-351-separating-witness-record.md#acceptance-criteria),
[FR-352-AC-3](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-6](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria), [FR-352-AC-7](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria) and [FR-352-AC-30](../spec/functional/foundation/FR-352-mint-native-run-result-witness-wire.md#acceptance-criteria).
**Positive:** use FR-352-AC-30's state/temporal clause run with accounting
`work_units` 0. Its outcome is
`{"kind":"incomplete","limit":"work_units","value":"0","setting":"accounting.work_units"}`,
with `basis: unavailable` and no witness. Exhaustion, cancellation and an
unsupported backend retain their real disposition/checked subject without
substitute witnesses. **Refusal:** add a witness to the unavailable record;
the strict reader refuses basis/witness disagreement. Removing `value` from
that incomplete outcome separately refuses naming `value`.
**Execution:** runtime result producer and strict reader; CLI incomplete
exits 22, while direct-reader failure has its own unassigned wrapper.
The complete runtime source/request and current run remain unverified;
no implementation flip key has been recovered.

#### V1-TOOL-001 — typed Rust lifecycle

**Owner:** [FR-300-AC-1](../spec/functional/tooling/FR-300-expose-rust-lifecycle-api.md#acceptance-criteria) through [FR-300-AC-5](../spec/functional/tooling/FR-300-expose-rust-lifecycle-api.md#acceptance-criteria); [TC-220](../spec/test-cases/TC-220-rust-lifecycle-api-contract.md).
**Positive:** [native.native](../proposals/conformance-corpus-v1/fixtures/inputs/native.native)
is the exact minimal source for parse/select/check/package. Supply each later
operation's typed predecessor/request, limits and `Cancel`; compare its
library and CLI JSON byte-for-byte. **Refusal:** cancel `check` or `execute`
after its first charge: `cancelled` / `requested`, no partial artifact;
open analyze/prove items instead become incomplete. Passing a wrong-stage
artifact is a compile-fail check, not a runtime vector.
**SPEC DECISION:** TC-220 does not provide complete request inputs for every
stage or one universal unknown-capability/format diagnostic/locus. A single
source cannot substitute for those requests. The boundary is the Rust API;
the prove CLI snapshot does not demonstrate API unavailability. No complete
lifecycle qualification run or additional flip key is verified.

#### V1-TOOL-003 — lossless CST and recovery

**Owner:** [FR-302-AC-1](../spec/functional/tooling/FR-302-preserve-lossless-cst.md#acceptance-criteria) through [FR-302-AC-3](../spec/functional/tooling/FR-302-preserve-lossless-cst.md#acceptance-criteria); [TC-222](../spec/test-cases/TC-222-lossless-cst-round-trip.md).
**Positive:** prefix the exact `native.native` bytes with
`// retained comment` and one newline. Parse and serialize the unrecovered
CST byte-for-byte, retaining whitespace and comments. **Adverse:** remove
only its final closing brace. Expose recovery/proposed edits and source spans,
keep the original bytes unchanged and emit no checked package.
**SPEC DECISION:** recovery is not necessarily fatal CST refusal. FR-302
assigns no concrete fatal encoding/resource mutation, stable fatal
code/cause/exit or closed recovery schema for the demanded refusal vector.
The independent formatter refusal does not fill that gap. No CST adapter
execution or flip key is verified.

#### V1-TOOL-005 — semantic views and deterministic rendering

**Owner:** [FR-304-AC-1](../spec/functional/tooling/FR-304-query-and-render-model-views.md#acceptance-criteria) through [FR-304-AC-3](../spec/functional/tooling/FR-304-query-and-render-model-views.md#acceptance-criteria); [TC-224](../spec/test-cases/TC-224-model-query-and-rendering-determinism.md).
**Positive:** from `native.native`'s checked package select function `zero`
with an explicit identity root, traversal/filter/projection/bound and
versioned renderer profile. Repeated rendering has byte-equal output,
source-region and loss records. **Adverse:** select an absent subject, or
exhaust the explicit bound; refuse unknown/unsupported selection, or report
incomplete with omitted frontier, never partial equivalence.
**SPEC DECISION:** FR-304 defines no concrete query constructors, renderer
identities, request/wire or exact refusal code/cause/locus/exit. Do not invent
JSON for those missing contracts. Existing routed handoff inspection is not
general semantic-view support; `render` is unrouted in the dispatch snapshot.
No semantic-view execution or row-specific flip is verified.

#### V1-TOOL-006 — explicit plugin contract

**Owner:** [FR-305-AC-1](../spec/functional/tooling/FR-305-load-explicit-rust-plugins.md#acceptance-criteria) through [FR-305-AC-4](../spec/functional/tooling/FR-305-load-explicit-rust-plugins.md#acceptance-criteria), [FR-331-AC-22](../spec/objects/interfaces/FR-331-backend-provider-envelope.md#acceptance-criteria),
[FR-462-AC-2](../spec/functional/tooling/FR-462-speak-the-plugin-wire.md#acceptance-criteria) and [FR-462-AC-10](../spec/functional/tooling/FR-462-speak-the-plugin-wire.md#acceptance-criteria).
**Positive:** explicitly register provider vector `kani-hello`'s descriptor,
negotiate its advertised item and read the exact associated provider outcome.
Retain backend/certification provenance; registration changes no checked
package bytes. **Refusal:** set the frame-length bound to 1048576 and supply
a frame declared one byte over it. Affected items settle `failed` with
`{"type":"tool-failure","defect":"frame-length","limit":1048576,"value":1048577}`;
independent routes remain unaffected and no verdict is synthesized.
**Execution:** registry, plugin wire and strict result reader. This is an
explicit linked/process-provider boundary, not a promised shared-library ABI
or sandbox. The executable plugin/transcript adapter and current run remain
unverified; no row-specific flip key is established.

#### V1-TOOL-007 — equivalent interpreter/AOT/JIT

**Owner:** [FR-306-AC-1](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria), [FR-306-AC-4](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria) and [FR-306-AC-5](../spec/functional/tooling/FR-306-execute-through-equivalent-backends.md#acceptance-criteria); [TC-226](../spec/test-cases/TC-226-aot-jit-native-and-cache-parity.md).
**Positive:** compile `native.native`, call `zero` with no arguments and
identical objects/accounting/preparation limits on interpreter, AOT and JIT.
Compare complete outcomes, including typed causes, locations and charge
points; the outcome names no backend. **Refusal:** `--engine bogus` is unknown
argument, exit 20; selecting an unlinked `aot` or `jit` is unsupported before
stages, exit 21, never fallback. **SPEC DECISION:** exact diagnostic
code/cause/locus and corpus engine-selector encoding are not assigned by
FR-306. A build must establish which backends are linked. No three-engine
execution or implementation flip is verified.

#### V1-TOOL-008 — identity-selected reusable libraries

**Owner:** [FR-307-AC-4](../spec/functional/tooling/FR-307-package-reusable-semantic-libraries.md#acceptance-criteria), [FR-307-AC-6](../spec/functional/tooling/FR-307-package-reusable-semantic-libraries.md#acceptance-criteria) and [FR-307-AC-7](../spec/functional/tooling/FR-307-package-reusable-semantic-libraries.md#acceptance-criteria);
[TC-227](../spec/test-cases/TC-227-reusable-semantic-library-resolution.md) `L01/L09`.
**Positive:** use `L01`'s library supplied as `L`, exporting
`function f using v(x: Int[0, 9]): Boolean pure { x < 5 }`;
import `"L" as l` and call `l::f(x)`. The admitted callee is (`L`, `f`'s node)
and the lock selection is `{identity: L}`. `L09` supplies the exact
`test/geometry` identity cases. **Refusal:** omit `test/geometry` while
retaining its `import "test/geometry" as g;` declaration: `missing_import` /
`missing-selection` at the import identity string. Adding `version "1.0.0"`
after that identity instead gives `invalid_syntax` / `unexpected-token` at
`version`. **Execution:** compile/link with explicitly supplied libraries;
CLI typed input refusal exits 20. Derive spans from final source bytes.
No invented version/digest selector or new policy is needed; the complete
library/main files and qualification adapter must still be instantiated and
run. No row-specific implementation flip is verified.

#### V1-TOOL-011 — admission across source revisions

**Owner:** [FR-452-AC-1](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria), [FR-452-AC-3](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria), [FR-452-AC-4](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria),
[FR-452-AC-5](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria) and [FR-452-AC-7](../spec/functional/tooling/FR-452-preserve-admission-across-specification-revisions.md#acceptance-criteria).
**Positive:** compare prior/superseding sources with equal FR-202 document
identity, selecting Boolean function `test(x)` whose body is `x >= 0` on both
sides, input 0: `holds`. **Adverse:** change only the superseding comparison
to `x > 0`; input 0 is a regression, violation exit 10, naming the case;
input 1 still holds. A mismatched document identity is tool failure exit 30,
with no case run; unsupported/incomplete superseding results remain unresolved,
exit 21/22. **SPEC DECISION:** the gate's concrete corpus case/input wire and
full two-source FR-202 header fixture are not supplied here. This compares
designated source revisions, ignoring revision labels; the inventory's
"edition" wording does not create an FR-290 proof kind. No revision-gate
adapter execution or flip key is verified.

#### V1-TOOL-012 — parent-profile refusal preservation

**Owner:** [FR-453-AC-1](../spec/functional/tooling/FR-453-preserve-parent-profile-refusals-under-layering.md#acceptance-criteria) through [FR-453-AC-8](../spec/functional/tooling/FR-453-preserve-parent-profile-refusals-under-layering.md#acceptance-criteria).
**Positive:** compare a byte-identical unit except profile identity under an
actual E1–E6 parent/child edge; typed refusals on both sides give `holds`
reporting both codes. For E6's distinguishing unit use
`time M dense unit ms;` under `filament.model.complete/v1` then
`filament.temporal.complete/v1`. Parent prohibition is
`unsupported_construct` / `declaration-form`; child admits. That prohibition
is not a typed refusal to preserve, so its case is `not applicable`.
**Adverse:** change any additional byte outside the selected profile identity;
this is tool failure exit 30 naming the case. A child admitting an actual
parent typed refusal is regression exit 10; it is a gate fault case, not
permission to weaken the child. **SPEC DECISION:** full source/model/case wire
and a stable gate-refusal diagnostic document remain unspecified. Preserve
FR-453's six exact edges and independent per-layer witness requests;
no new proof kind follows. No layering-gate execution or flip key is verified.

### Open specification decisions

Every **SPEC DECISION** above remains outside executable grounding until its
named missing rule is supplied. In section 7 these are BACK-004/007/008/009/
010/011/012/013/016/017/018/024; in section 8 they are EVID-001/003/004/006/
008 and TOOL-001/003/005/007/011/012. Some have defined semantic outcomes but
lack a concrete request or refusal representation. BACK-017 additionally
lacks its owning declaration-to-kind contract. Missing execution evidence
for the other recipes is not a new language rule and does not establish a
staged refusal. Corpus authors must not replace either kind of gap with the
generic pre-read prove snapshot.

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
