---
id: FR-390
title: "Analyze state-graph claims over a model subject"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-181
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-specification/FR-043
    type: references
  - target: ix://agent-ix/filament-specification/FR-391
    type: references
  - target: ix://agent-ix/filament-specification/FR-393
    type: references
  - target: ix://agent-ix/filament-specification/FR-361
    type: references
  - target: ix://agent-ix/filament-specification/FR-366
    type: references
  - target: ix://agent-ix/filament-specification/FR-394
    type: references
  - target: ix://agent-ix/filament-specification/FR-396
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-126
    type: references
---

# FR-390: Analyze state-graph claims over a model subject

## Description

When a `possible`, `always possible` or `unique path` clause is checked over
a model subject, the analyzer SHALL evaluate it over the subject's state
graph by the rules below.

## Inputs

The checked clause, its form, its predicates, its `over` binding, and the
model subject: initial states, universes and proof bounds.

## Outputs

One result per claim, combined from its instances, each settled by
[FR-391](FR-391-settle-state-graph-claims.md), with its evidence
([FR-393](../../objects/interfaces/FR-393-state-graph-evidence.md)).

## The state-graph claim family

The three clauses of the shared grammar's `state-graph-clause` production are
**state-graph claims**, a claim family of their own beside temporal claims.

| Form | Source | Holds when |
| --- | --- | --- |
| `possible` | `possible N using v [over (x: T)] { P }` | from every initial state of the subject some finite path reaches a node where `P` holds (CTL `EF P` at every initial state) |
| `always possible` | `always possible N using v [over (x: T)] [from (Q)] { P }` | from every reachable node where `Q` holds some finite path reaches a node where `P` holds; without `from`, `Q` is `true` (CTL `AG (Q implies EF P)`) |
| `unique path` | `unique path N using v [over (x: T)] from (X) to (Y);` | every reachable node where `X` holds has exactly one path to `Y` |

A state-graph claim has no temporal profile, no clock, no activation and no
fairness set. Its `over` parameter binds one object of a population of the
subject's model, and the clause has one instance per distinct admitted key (FR-361) in the
universe of any population overlapping the parameter's type; a clause with no `over` parameter has one instance. Where the bound
object does not exist at a node, its predicates read the bound object as a
temporal atom over a model subject reads an absent `over` object.

## Instances and the item's result

A state-graph claim, over all of its instances, is one requested item with one
terminal record. A clause with no instance is still that one item, which
FR-391 settles. FR-391 settles each instance on its own evidence, and the
analyzer SHALL combine the instances into the item's one record, taking them in
the instance order of FR-361:

- When any instance is `refuted`, the item is `refuted` with the first refuted
  instance's record and counterexample, an earlier instance that is not
  `proved` notwithstanding. An instance is `refuted` only when replay (FR-394)
  confirms its refutation. A refutation whose replay disagrees leaves its
  instance `inconclusive` with `replay-parity` and never replaces or hides a
  confirmed refutation of another instance, so the item is `replay-parity`
  only when no instance's refutation is confirmed.
- Otherwise, when any instance is not `proved`, the item's record is that of
  the first instance that is not `proved`.
- Otherwise the item is `proved`. It stands only when every certificate an
  instance carries was checked. Its certification, and the one instance whose
  proof basis with its payload, FR-243 basis, certificate and settlement
  method it takes, are chosen as FR-396 "Certification and basis of a proved
  item" states. For a single-existential item (FR-396 HP-5) its `evidence` is
  the FR-393 `ItemEvidence` array, one `witness` arm per instance in instance
  order; any other witnessed `proved` item (such as `possible` over several instances) carries its single `witness` value as FR-391 states, that of the one instance whose basis it takes. Each instance's own
  record and evidence keep that instance's certification and basis.

The item's label, cause, basis, certificate and evidence are those of the
instance whose record it reports. When that record is not `proved` and the
clause has an `over` parameter, the item's result entry SHALL also carry
`instance`, the FR-393 `Instance` of that binding (FR-331), whether or not it
carries evidence, so the refuting or first non-`proved` binding is never lost.
An item with no instance carries none.

## The state graph

- **Nodes and edges.** The state graph has a node for each state reachable
  from an initial state of the subject, and an edge `s -t-> s'` for each
  [FR-181](../runtime/FR-181-simulate-finite-executions.md) successor of `s`,
  with transition identity `t` and post-state `s'`. An edge is the triple
  (source, transition identity, post-state). The graph has no stutter step: a
  terminal state is a node with no outgoing edge.
- **Reachability.** A node is reachable when a path of edges leads to it from
  an initial state. Universes and proof bounds define the subject and so the
  graph, and a verdict holds for exactly its subject. A state constraint and
  the run limits decide which nodes an exploration expands; they never decide
  which nodes are reachable.
- **State predicates.** `P`, `Q`, `X` and `Y` are Boolean clauses under the
  unit's value profile, as an invariant body is. A predicate is evaluated at a
  node over that node's state alone, with the `over` parameter bound, so its
  truth at a node does not depend on the edge that reached it.

## Commit of an explored prefix

An implementation MAY prepare or inspect successors in batches, but the
explored graph and every partial result SHALL have the same meaning as
committing the canonical order defined by FR-181 one successor at a time.
Initial roots retain FR-181's canonical root order. Within each breadth-first
level, parents retain FIFO discovery order, and each parent's successors
retain FR-181's canonical edge order.
Before admitting any candidate edge from a parent, the analyzer SHALL finish
enumerating and keying that parent's candidate successors into FR-181 order.
The native candidate position identifies one logical relation evaluation;
the canonical edge position identifies a distinct edge after ordering and
coalescing. The analyzer SHALL preserve both identities and SHALL NOT use
candidate enumeration order as a substitute for the other edge-order keys.
The total edge order is FIFO parent ordinal, unsigned-lexicographic
transition-identity bytes, post-state key bytes, then source-candidate
occurrence in `CandidatePosV1` order. The occurrence is the final tie-break
only after parent, transition, and post-key comparison. For equal transition
identity/post-key pairs, coalescing retains the earliest candidate occurrence
as origin provenance.
This is a full-parent preparation barrier even when the implementation uses
bounded candidate tiles: a tile boundary is not a parent boundary and admits
no edge. Candidate-tile storage, staged output, merge workspace, and outstanding
parent or task descriptors SHALL each have an independent finite resident
bound. No bound may grow with one parent's fanout or with the number of
parents in the breadth-first level, and the analyzer SHALL NOT require all
successors of a parent or level to be resident at once. Empty parents SHALL
not consume one retained descriptor each. A bounded implementation may
suspend producers while the consumer frees bounded output space and may
regenerate a tile from the same immutable packed parent, provided it still
establishes the complete ordered parent run before admission.
The byte bounds include pinned immutable parent bytes, variable keys,
diagnostics, staged outputs, and continuation ownership in their respective
candidate-tile, staged-output, and merge-workspace owners. A pinned parent
remains charged while its continuation is suspended between tiles and is
released only when the parent closes or its staged expansion is discarded.
After empty-parent and horizon checks, the scheduler SHALL reserve every
resource required by the earliest unfinished canonical parent's next tile,
merge, output, or descriptor before later parents consume remaining capacity.
Later completed parents SHALL NOT fill those reserved resources or prevent its
progress. A zero bound causes no stop when empty/horizon checks show that no
resource is needed; the first actual use that cannot fit causes the typed
capacity stop before retention.
Successor preparation and ordered edge admission SHALL NOT require spill files
to obey their candidate-tile, staged-output, merge-workspace, or parent/task
descriptor bounds or to preserve their canonical prefix. This does not replace
[FSL FR-126-AC-34](https://github.com/agent-ix/filament-spec-language/blob/main/spec/functional/FR-126-check-a-temporal-clause-over-every-behaviour-of-a-model.md)'s caller-selected spill route for frontier and seen-set storage.
The analyzer SHALL make progress with bounded resident tiles and backpressure
while those resources are available; if the next required minimum resource
cannot fit, it uses the existing typed stop and preserves the preparation or
admission prefix rules below.
Temporary backpressure while bounded space is occupied is not a preparation
stop. A capacity stop applies only when the minimum tile, staged output slot,
merge step, or parent/task descriptor cannot fit within its own bound.

Regeneration is physical work only: the logical candidate charge, event,
finding, and discovery for a candidate occurrence SHALL be published at most once.
Repeated evaluation or keying SHALL NOT repeat a logical charge or publish a
duplicate result. Qualification evidence SHALL distinguish physical tile
evaluation, state-key encoding, and merge work from the logical candidate
charges and shall include the tile, output, merge, and descriptor high-water
marks.

For a native EN-1 run, the event sink receives only candidate outcomes. A
caller stop before a candidate or during edge admission travels through the
typed coordinator-stop path with its canonical boundary and unchanged FSL FR-286
`StopRecord`, including null members. Publishing that authoritative stop
enters quiescing: no new candidate evaluation may begin, and in-flight work
publishes no later event, charge, finding, edge, or discovery.

If a limit, preparation error, or cancellation stops any tile before the
parent's complete ordered run is validated, the analyzer SHALL discard all
staged edges and parent-local findings from that parent, retain any state
finding already settled at the parent's state position, leave the parent
open, and publish no candidate edge or finding from a later parent. This is a
preparation stop, not a committed edge prefix. Once preparation is complete,
edge admission SHALL follow the ordered candidates. If a limit or cancellation
stops admission, the analyzer SHALL keep the already committed canonical
edges, reject the first uncommitted edge and every later edge from that
parent, leave the parent open, and publish no later parent's edges. Evidence
paths and the first refuting node continue to use the same breadth-first
discovery order, regardless of how successors were prepared or merged
internally. These rules constrain observable behavior and resource bounds;
they do not require a particular worker count or scheduling strategy.

## Truth

- **`E(P)`.** `E(P)` is the set of nodes from which some path of zero or more
  edges reaches a node where `P` holds: the least fixpoint of
  `Z = P ∪ pre(Z)`, where `pre(Z)` is the set of nodes with an edge into `Z`.
  A node where `P` holds is in `E(P)` by the empty path.
- **`possible`** holds when every initial state is in `E(P)`.
- **`always possible`** holds when every reachable node where `Q` holds is in
  `E(P)`. A terminal node therefore satisfies it exactly when `P` or `not Q`
  holds there.
- **Paths to `Y`.** A path from node `x` to `Y` is a finite edge sequence
  from `x` whose last node satisfies `Y` and no earlier node does. When `x`
  satisfies `Y`, the empty path is its only path. Two paths are distinct when
  their edge sequences differ. A cycle on a path from `x` to `Y` gives `x`
  unboundedly many paths.
- **`unique path`** holds when every reachable node where `X` holds has
  exactly one path to `Y`.

## Fairness, terminal states and deadlocks

- Fairness plays no part in a state-graph claim. Weak and strong fairness of
  operations are machine-closed: every finite path from an initial state
  extends to a fair behaviour, so every reachable node lies on a fair
  behaviour and fairness changes no state-graph verdict.
- A terminal state, intended or not, is a node with no outgoing edge and reads
  by the rules above like any other node. A model's `terminal` member changes
  no state-graph verdict.
- A request that holds a state-graph item over a model subject also holds that
  subject's one derived deadlock-freedom item, as a request with a temporal
  item over that subject does. A subject that both kinds of item name has one
  deadlock-freedom item.

## Admission

- When a predicate of a state-graph claim reads an operation anchor or a
  pre-state, the checker SHALL refuse it as
  `unsupported_construct`/`expression-form`, located at the read.
- When a state-graph claim contains a temporal operator, at any operand
  position of its body, `from` or `to` predicate and with or without an
  interval, the checker SHALL refuse it as
  `unsupported_construct`/`expression-form`, located at the operator; where a predicate contains several temporal operators,
  the refusal is located at the first one in source order.
- When a state-graph claim carries a fairness constraint, the checker SHALL
  refuse it as `unsupported_construct`/`expression-form`, located at the
  constraint.

The shared grammar's `graph-predicate` and `graph-body` productions recognize
a temporal operator at any operand position of a body, `from` or `to`
predicate, and a fairness constraint at the start of a body. Exactly those
cases reach this admission step as parsed source and are refused here. A
fairness constraint elsewhere (after the predicate, in a `from` or `to`
operand, or on `unique path`, which has no body), and a temporal operator in
an `if` condition, a `let` binding or a primary's operand, and a chain of
binary temporal operators without parentheses (`c.a until c.b until c.c`; the
parenthesised `(c.a until c.b) until c.c` parses and is refused), are syntax
errors and never reach admission. The fairness refusal therefore applies to
`possible` and `always possible` only. An interval, including `[a,*]`, does not
change which refusal applies: the operator is refused as written, and no
temporal profile is consulted.

## Routing

Each claim, over all of its instances, is one requested item. It requires the FR-290 kind
`temporal-satisfaction` with an unbounded extent naming the claim, and its
form (`possible`, `always possible` or `unique path`) is recorded beside the
item as an obligation form. A candidate's negotiation arm settles the item
`supported` only when it discharges that form, and settles it `unsupported`,
warned, `unsupported_projection`/`unsupported-requested-capability` otherwise.
A trace monitor evaluates no state-graph claim.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-390-AC-1 | Each of the three state-graph clauses parses to its form, with its predicates (each a `graph-predicate`), its optional `over` parameter and, for `always possible`, its optional `from` predicate; an `always possible` clause without `from` reads `Q` as `true`. | Test (TC-330) |
| FR-390-AC-2 | A state-graph predicate that reads an operation anchor or a pre-state, a temporal operator in a state-graph claim (unary or binary, with or without an interval, in a body, `from` or `to` operand, including `c.n = 1 and eventually c.n = 2`), and a fairness constraint at the start of a claim body each parse and then refuse as `unsupported_construct`/`expression-form` located at the offending construct. | Test (TC-330) |
| FR-390-AC-3 | `possible` holds exactly when every initial state is in `E(P)`, and `always possible` exactly when every reachable node where `Q` holds is in `E(P)`, on the ConfigVersion and game vectors. | Test (TC-331, TC-332) |
| FR-390-AC-4 | `unique path` counts paths per reachable node where `X` holds: two interleavings of independent steps give one such node two paths, a sequenced model gives one, and a cycle on a path to `Y` gives more than one. | Test (TC-333) |
| FR-390-AC-5 | A reachable terminal node where `Q` holds and `P` does not refutes `always possible`; declaring a `terminal when` predicate that holds there changes no state-graph verdict and settles the subject's deadlock-freedom item `proved`. | Test (TC-332) |
| FR-390-AC-6 | A request whose only items over a subject are state-graph items holds that subject's one deadlock-freedom item. | Test (TC-330) |
| FR-390-AC-7 | Each claim, over all of its instances, is one requested item that requires `temporal-satisfaction` with its form recorded as an obligation form; a single candidate whose arm does not discharge the form settles it `unsupported` with `unsupported_projection`/`unsupported-requested-capability`; an `over` clause with two admitted keys (FR-361) yields one item and one record, and a clause with no admitted key yields one item, settled `no-instance` or `no-initial-state` by FR-391. | Test (TC-330) |
| FR-390-AC-8 | The item's one record is the first confirmed refuted instance's in instance order, even after an earlier instance that is not `proved`; otherwise the first instance's that is not `proved`; otherwise a `proved` record with the certification FR-396 states and the basis, certificate, settlement method and evidence of the instance its steps choose. A refutation whose replay disagrees leaves its instance `replay-parity` and hides no confirmed refutation. | Test (TC-334) |
| FR-390-AC-9 | An `over` item whose record is not `proved` carries `instance` naming the refuting or first non-`proved` binding, also when it carries no evidence, and that binding's label, cause, basis and any evidence are the record's, so nothing stated for that key is dropped. A `proved` item, an item with no instance and a clause with no `over` parameter carry no `instance`. | Test (TC-334) |
| FR-390-AC-10 | For the same state-graph request, sequential and batched explorations agree at each existing output boundary: compare exploration-state frontier and node open/closed status separately; compare canonical result-document bytes without treating frontier as result content; compare GraphEvidence bytes at encoding, replay-result bytes at replay output, and certificate bytes at certificate encoding. Cases include permuted and duplicate roots, a reverse diamond, duplicate transition/post-state pairs, equal keys, a zero budget, a stop during candidate enumeration or keying, a cutoff before each ordered edge admission, and cancellation at each committed prefix. A preparation stop retains none of that parent's candidate edges or local findings, except a state finding already settled at its canonical node position; an admission stop retains its committed canonical prefix and rejects the first uncommitted edge and all later edges from that parent. No edge after the first uncommitted edge or from a later parent affects the committed graph or evidence. | Test |
| FR-390-AC-11 | Vary one parent's fanout and the number of empty parents independently, including a single heavy parent, a reversed diamond, and cancellation at matched canonical checkpoints within every candidate tile during both preparation and admission. Force later parents to physically complete first while their output slots are full; the earliest unfinished canonical parent's next tile/merge/output/descriptor makes progress within reserved capacity. Candidate tiles, staged output, merge workspace, and outstanding parent/task descriptors remain within independent bounds, including pinned parents held between tiles, variable keys, diagnostics, and continuation ownership. With candidate spill unavailable and each resource's minimum tile/page/merge/descriptor capacity available, complete a fixture whose fanout exceeds both one tile and the total staged-output capacity without exceeding any resident candidate/output/merge/descriptor bound. In separate subminimum-capacity controls, return the existing typed capacity stop at first actual demand and preserve the same prefix. Record physical execution work, including any extra work required to produce or process bounded ordered runs; bound-driven work must not repeat logical charges or publish duplicate events, findings, or discoveries. A zero bound with no demand after empty/horizon checks produces no stop. Separate same-budget parity runs from subminimum-capacity cases. Across parity runs, logical charges and published events/findings/discoveries occur once; stop records, complete-parent barrier, exact first parents, frontier, open/closed status, result and evidence bytes, replay result, and certificate bytes agree. A preparation stop discards staged edges and parent-local findings but keeps an already settled state finding; an admission stop keeps exactly its canonical admitted prefix. | Test (FSL TC-1169) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns
  the `state-graph-clause` production.
- [FR-181](../runtime/FR-181-simulate-finite-executions.md) owns the successor
  relation, canonical exploration order and state keys the state graph uses.
- [FR-043](../foundation/FR-043-evaluate-finite-graph-relations.md) owns
  `reaches`, which reads one state's object graph and is distinct from the
  state graph read here.
- [FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) assigns the
  capability kind.
- [FR-391](FR-391-settle-state-graph-claims.md) settles each instance.
- FR-396 owns the certification and basis choice of a `proved` item.
- [FR-361](../temporal/FR-361-read-model-behaviours-as-temporal-traces.md) and [FR-366](../temporal/FR-366-check-deadlock-freedom.md)
  own the model subject, the `over` binding over a model population, the derived deadlock-freedom item and the `terminal` member.

## References

- STD-135 (this requirement); QSL-369 and its ADR-022 (design).
