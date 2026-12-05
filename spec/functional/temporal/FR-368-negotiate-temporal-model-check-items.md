---
id: FR-368
title: "Request and negotiate temporal items over a model subject"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-290
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-331
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-415
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-161
    type: references
  - target: ix://agent-ix/filament-specification/FR-361
    type: references
  - target: ix://agent-ix/filament-specification/FR-362
    type: references
  - target: ix://agent-ix/filament-specification/FR-363
    type: references
  - target: ix://agent-ix/filament-specification/FR-366
    type: references
  - target: ix://agent-ix/filament-specification/FR-429
    type: references
  - target: ix://agent-ix/filament-specification/FR-438
    type: references
  - target: ix://agent-ix/filament-specification/FR-425
    type: references
  - target: ix://agent-ix/filament-specification/FR-417
    type: references
  - target: ix://agent-ix/filament-specification/FR-171
    type: references
  - target: ix://agent-ix/filament-specification/FR-466
    type: references
---

# FR-368: Request and negotiate temporal items over a model subject

## Description

When a request carries a `temporal-satisfaction` item, the producer SHALL
carry the item's subject, fairness set and item kind in the
[FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md) request
and its identity, and `negotiate_*` SHALL route the item only to a candidate
that decides the item's mode and every fairness kind in its fairness set.

## Inputs

A request item of kind `temporal-satisfaction`; the registry snapshot's
candidates and their manifests ([FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md)).

## Outputs

The item's FR-331 request members and identity, and one FR-331 disposition
and terminal record per item.

## Behavior

### Request members

A `temporal-satisfaction` item over a model subject carries, in the FR-331
request:

- `subject` — `initial_states`, the ordered list of the subject's initial-state
  snapshots as byte-provision references `{authority, identity}`, retaining both
  original labels; `universes`, the universe of each
  population the subject reads; and `proof_bounds`, any substituted proof
  bounds ([FR-361](FR-361-read-model-behaviours-as-temporal-traces.md));
- `item_kind` — one of `formula`, `deadlock-freedom`, `time-lock-freedom`,
  `race-freedom`, `loop-invariant`, `loop-termination` and `refinement`
  ("Item kinds" below); no other spelling is a kind, and one refuses before
  consumption;
- `abstract_subject` — present exactly on a `refinement` item: `identity`, the
  identity of the abstract subject's package (a package of the request's
  `dependencies`), and `initial_states`, the ordered list of the abstract
  subject's initial-state snapshots as byte-provision references, spelled as
  `subject.initial_states` is ([FR-377](../analysis/FR-377-decide-model-refinement.md)
  "Inputs"). A reference under another authority names another document even
  when its identity text is equal; it cannot reuse the first document's bytes
  or result. It may also carry `protocol`, the existing FR-520 protocol
  selection `{protocol, over, roles, capacities}`, when the declaration's
  abstract subject is a protocol. Its universes are fixed by FR-377 and it
  has no proof bounds. The abstract package identity and protocol clause must
  equal the declaration's selected abstract owner and clause. Its `over`
  instance and capacities are admitted against that owner's actual model and
  documents, and its role selections must equal the declaration's static
  bindings. Unknown or unsupported overrides are refused rather than ignored.
  Both source and admitted-package requests retain this selection through
  the request echo, canonical identity, execution and replay. An absent
  `protocol` preserves model-to-model refinement; it cannot replace a
  required protocol binding with an unbound model item;
- `stutter_closure` — `true`, present only on a `formula` item requested as
  the liveness premise of a transfer or implementation-guarantee item
  ([FR-380](../analysis/FR-380-transfer-claims-through-refinement.md) "Safety
  and liveness premises", FR-488): the clause is checked over the subject
  with a stutter step added at every state, belonging to no fairness
  constraint. It is part of the subject, so an item with it and one without
  it are different obligations; a provider that does not implement it
  settles the item `unsupported` naming `stutter_closure`;
- `fairness` — the resolved fairness set
  ([FR-362](FR-362-apply-fairness-constraints.md)), empty for a
  `deadlock-freedom`, `time-lock-freedom`, `race-freedom`, `loop-invariant`
  or `loop-termination` item;
- `max_depth` — the bounded-search horizon `k`, a method parameter of a
  bounded search that the result states
  ([FR-363](FR-363-settle-every-behaviour-temporal-verdicts.md)); absent for
  an exhaustive search;
- `limits` — the caller-configurable resource limits only: `max_states`,
  `max_transitions`, `max_automaton_states` and `max_clocks` (the most live
  clocks a state may hold, [FR-415](FR-415-declare-clocks-and-timed-models.md);
  setting `model_check.max_clocks`, default 1024), the SMT solver budgets
  `max_solver_steps` and `max_solver_time` ("SMT solver budgets" below),
  plus any resource budget another temporal requirement adds, each
  defaulting to the routed provider's published default when the request
  omits it. `max_depth` is never a member of `limits`;
- `smt_encoding` — the SMT proof-query encoder's size limits ("SMT encoding
  limits" below), present only when the caller sets one.

The request identity and the item's obligation identity include `subject`,
`abstract_subject`, `item_kind`, `stutter_closure` and `fairness`. Two items that differ in any of them are different
obligations, and a verdict on one never settles the other.

The request identity also includes `max_depth`, `limits`, except the
wall-clock member `max_solver_time`, and `smt_encoding`. A different
horizon or budget can produce a different result, so a result is reused only
for a request with the same request identity, and a result produced under one
`max_depth` or `limits` value is never reused for a request with another.

### Item kinds

The `item_kind` of a `temporal-satisfaction` item over a model subject is
exactly one of these seven spellings, each owned by the requirement that
defines the item:

| `item_kind` | Item | Owner | Subject | Anchor (`claim.node`) | `fairness` |
| --- | --- | --- | --- | --- | --- |
| `formula` | an authored temporal clause | [FR-370](../../objects/interfaces/FR-370-checked-package-temporal-clause-body.md) | a model or protocol subject | the clause's own claim node | the clause's resolved set |
| `deadlock-freedom` | derived | [FR-366](FR-366-check-deadlock-freedom.md) for a model subject, [FR-429](../protocol/FR-429-report-protocol-deadlocks.md) for a protocol subject | that subject | the subject's anchor | empty |
| `time-lock-freedom` | derived | [FR-417](FR-417-settle-time-lock-freedom.md) | a timed model subject | the subject's anchor | empty |
| `race-freedom` | derived | [FR-438](../memory/FR-438-report-data-races.md) | a protocol subject with a weak `parallel` | the subject's anchor | empty |
| `loop-invariant` | derived from an authored loop proof, one per `repeat` whose `proof` is not empty | [FR-171](../protocol/FR-171-evaluate-dynamic-control.md) "Control and population rules" | the explored protocol subject whose protocol holds the `repeat` | the `repeat`'s `protocol`/`control` node ([FR-466](../../objects/interfaces/FR-466-checked-package-protocol-control-bodies.md)) | empty |
| `loop-termination` | derived from an authored loop proof, one per `repeat` whose `proof` is not empty and that has no `maximum` | [FR-171](../protocol/FR-171-evaluate-dynamic-control.md) "Control and population rules" | the explored protocol subject whose protocol holds the `repeat` | the `repeat`'s `protocol`/`control` node (FR-466) | empty |
| `refinement` | requested, one per refinement declaration checked | [FR-377](../analysis/FR-377-decide-model-refinement.md) | the concrete subject | the refinement node | the concrete fairness set `F_C` (the `assume` rows, [FR-375](../analysis/FR-375-declare-model-refinement.md) "Fairness rows"); `F_A` is read from the refinement node |

Five kinds are derived. `deadlock-freedom`, `time-lock-freedom` and
`race-freedom` are derived from the subject alone. `loop-invariant` and
`loop-termination` are derived from an authored loop proof, the `invariant`
and `variant` of a `repeat`'s `proof` (FR-466): the author writes the proof,
and the request writer derives the items from it, so no author writes the
items themselves and no caller requests them. The loop proof is not a
temporal clause. None of the five derived kinds has an authored clause, so no
`fair` constraint resolves for them ([FR-362](FR-362-apply-fairness-constraints.md)
"Syntax and resolution"): their fairness set is the empty set, which admits
every behaviour. A loop obligation is stated over every decision and every
back edge of every reachable behaviour of the subject (FR-171), which is the
reading the empty set gives. A `deadlock-freedom` item over a protocol subject
and one over a model subject are the same kind; the subject tells them apart.
Each kind is part of the obligation identity (above), so the seven never
share a verdict.

A protocol subject derives, for each `repeat` of its protocol whose `proof`
is not empty, one `loop-invariant` item, and, when that `repeat` has no
`maximum`, one `loop-termination` item. A `repeat` with a `maximum`
terminates by that maximum and has no termination obligation (FR-171), and a
`repeat` with an empty `proof` derives neither item. The `loop-invariant` and
`loop-termination` items of one `repeat` share their anchor and differ only in
`item_kind`; two loop items of one kind over one subject differ in their
anchor, the node of their `repeat`.

A protocol subject is never a timed subject, so it derives a `deadlock-freedom`
item, where it has a weak `parallel` a `race-freedom` item, and the loop items
of its `repeat`s, and no `time-lock-freedom` item, even when its model selection reads a timed model
([FR-425](../protocol/FR-425-define-protocol-subjects-and-state-keys.md)
"Protocol subject", [FR-417](FR-417-settle-time-lock-freedom.md) "Protocol
subjects"). The item order of "Position of derived items in the request" is
unchanged for it.

A transfer item ([FR-380](../analysis/FR-380-transfer-claims-through-refinement.md))
has no `item_kind` and is not a request item. FR-380 classifies it as an item
of kind `temporal-satisfaction` only as the verification planner's own
classification; the planner evaluates it from its two premises, "no backend is
negotiated for it, and no exploration of the concrete subject runs", so it
never reaches a provider and no eighth spelling exists. Its two premises are
request items of kind `formula` and `refinement`. An implementation-guarantee
item ([FR-488](../ir-proof/FR-488-attach-a-temporal-guarantee-to-implementation-rust.md))
and the FR-492 settlement of an `assume-guarantee` composition
([FR-489](../analysis/FR-489-carry-liveness-and-fairness-premises-through-composition.md))
are planner-local in the same way and have no `item_kind`; their premises
that are request items are the items their declarations derive (FR-490,
FR-491), and the planner reads them through FR-492. The same `assume-guarantee`
declaration selected by name as an item of an analyze request is instead an
FR-331 `composition` request item, which has no `item_kind` and whose FR-290
family is `protocol` (FR-491 "Derived item and slots").

### Claim and anchor of a derived or refinement item

A derived item has no authored claim and no source construct that is its own,
but the request still names a claim for every item
([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)
"Items"), and so does the `refinement` item. The claim of an item whose kind is
not `formula` is `{node, occurrence}` as follows, with nothing left to the
reader's choice:

- **Anchor node.** For a `refinement` item, the refinement node (FR-375). For a
  `loop-invariant` or `loop-termination` item, the `protocol`/`control` node
  of its `repeat` ([FR-466](../../objects/interfaces/FR-466-checked-package-protocol-control-bodies.md)),
  except as stated under "Protocol subject without a clause node" below. For
  any other derived item over a protocol subject, except as stated under "Protocol
  subject without a clause node" below, the subject's checked protocol clause
  node ([FR-425](../protocol/FR-425-define-protocol-subjects-and-state-keys.md)
  "Protocol subject"). For a derived item over any other model subject, the
  package's `model_root` node for the model selection the subject reads
  ([FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)
  "Model root": one self-typed `model`/`model_root` node per selected model identity
  row). A model subject ([FR-361](FR-361-read-model-behaviours-as-temporal-traces.md)
  "Model subject") is (checked package, initial states, universes, proof
  bounds) and names no model alias, so the anchor is read from the selection
  and invents no alias. For a subject that reads several `model_root` nodes,
  the root is selected by the package identity of the `universe` node ids in
  the member records of the populations named by the subject's universes in
  its initial states, as FR-361 "Model selection of a subject" states;
  references nested in fields do not contribute. Exactly one
  selected identity makes its root the anchor, while no identity or several
  identities leave no anchor. A subject that reads none also has no anchor
  ([FR-361](FR-361-read-model-behaviours-as-temporal-traces.md) "Model
  selection of a subject"): the producer SHALL settle each derived item over
  a subject with no anchor `unsupported` with the diagnostic
  `unsupported_projection`/`unsupported-requested-capability`, whose `detail`
  names the item kind and that the subject has no unique model selection for
  its initial-state objects, and SHALL write no request item for it, as
  [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)
  "In-process providers" settles an item whose package is not emitted. Such a subject has no
  anchor. The deadlock-freedom and time-lock-freedom items of
  one model subject therefore share a claim node, and the `timed_model` root
  ([FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)
  "Timed-model nodes"), owned by that model, is not a second anchor.
- **Protocol subject without a clause node.** A unit that selects no protocol
  profile writes no node for its protocol clause, which is still checked
  ([FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)
  "Properties", the `protocol`/`protocol_clause` application node), so a protocol
  subject over it has no anchor. A control is written as a
  `protocol`/`control` node only under a selected protocol profile, as its
  clause is (FR-464 "Operator catalog", FR-466), so the `repeat`s of such a
  unit have no node either, and its loop items have no anchor.
  The subject still exists, because
  [FR-425](../protocol/FR-425-define-protocol-subjects-and-state-keys.md)
  "Protocol subject" defines it from the checked clause and not from a node,
  so it still derives the `deadlock-freedom` item
  ([FR-429](../protocol/FR-429-report-protocol-deadlocks.md)), the
  `race-freedom` item exactly where
  [FR-438](../memory/FR-438-report-data-races.md) derives it and the loop
  items of its `repeat`s, and no `time-lock-freedom` item. The producer SHALL settle each of those items
  `unsupported` with the diagnostic
  `unsupported_projection`/`unsupported-requested-capability`, whose `detail`
  names the item kind and that the unit selects no protocol profile, and SHALL
  write no request item for it, exactly as for a model subject that has no
  anchor above. It does not settle them as a deadlock, a race, a loop
  violation or a pass.
- **Occurrence.** The anchor node's occurrence of role `declaration` and
  ordinal 0 when it has one, otherwise its occurrence of role `expression` and
  ordinal 0, otherwise its occurrence of role `generated` and ordinal 0, as
  FR-322 "Occurrence roles" gives the node kind its role: a protocol clause
  node, a control node (FR-466 "Control layouts") and a refinement node carry
  a `declaration` occurrence, and the
  `model_root` node's one occurrence has role `generated`
  (FR-322-AC-132). The anchor node of every anchored kind above has one of the three, so
  the pair always names a `source_map` entry. The choice depends on the node
  alone, not on the order of the node's `occurrences` array.

A derived item has no node of its own. It is keyed by its `subject`, its
anchor node's `node_id` and its `item_kind`. Two derived items of one subject
that share an anchor differ only in `item_kind`, two loop items of one kind
over one subject differ in their anchor's `node_id`, and two items of one kind
over two subjects that share an anchor differ only in `subject`
([FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)
"Derived request items").

The pair is the `locus` of every `where` and payload that names the item
(FR-331), and the package source map gives its regions, so a derived item's
result is located at the model, protocol, `repeat` or refinement declaration
that it reports on. The claim enters the request identity with the item's other
members (FR-331 "Identity and validation").

### Extent and domains of a derived or refinement item

A `deadlock-freedom`, `time-lock-freedom` or `race-freedom` item is the
reachable-state invariant `always holds(I)` of
[FR-363](FR-363-settle-every-behaviour-temporal-verdicts.md) "Property forms",
which that table puts under `filament.temporal.infinite-trace/v1`; a
`loop-invariant` or `loop-termination` item is an invariant over the same
reachable behaviours, read at every decision and every back edge of its
`repeat` (FR-171); a
`refinement` item reads its behaviours as FR-377 "Model subjects and
behaviours" does, maximal paths with a terminal stutter step, which is the
infinite-trace reading. So each classifies `unbounded` by "Extent" above,
with no opt-out. Its `extent` is `{classification: "unbounded", domains,
finite_bound_available: false}` and nothing else:

- `domains` holds the `infinite-trace` domain `{type: "node", node: <the
  claim's node>, path: []}` with kind `infinite-trace`, the same form an
  authored item carries for its own claim node, followed by the population
  domains that the item's subject reads without a maximum, as the boundedness
  architecture lists them for an authored item over the same subject
  (filament-spec-language#222, FSL ADR-014 §4). The infinite-trace domain is
  never boundable, so `finite_bound_available` is false.
- The item has no `extent.bounds` and no result bound of its own: the
  substitutions for the subject's populations are the subject's
  `proof_bounds`, which belong to the subject and are not moved into the
  extent (FR-331 "Items"). A derived item carries the same `subject` as the
  items it is derived from, `proof_bounds` included.

### Position of derived items in the request

`request_index` is the item's zero-based position, and a result, a
disposition and a terminal record name their item by it (FR-331 "Items"), so
the position is part of the wire. The request writer SHALL order the items by
structure alone, never by a map's iteration order:

1. The items the caller requested, authored and `refinement`, first, in the
   caller's order. Adding or removing a derived item, as a `terminal any`
   declaration does, never moves one of them.
2. Then the derived items, grouped by subject in the order in which each
   subject first occurs among the subjects of the items in step 1, and,
   within one subject, in the order `deadlock-freedom`, `time-lock-freedom`,
   `race-freedom`, then the loop items. A model subject and a protocol subject
   over the same model are two subjects. The time-lock-freedom item thus
   stands beside the deadlock-freedom item of its subject ([FR-417](FR-417-settle-time-lock-freedom.md)
   "The derived item").
3. The loop items of one subject are grouped by `repeat`, the `repeat`s in
   tree order, and, within one `repeat`, the `loop-invariant` item comes
   before the `loop-termination` item. Tree order is the pre-order walk
   of the protocol's controls that visits a control before the controls its
   arguments reference, in the order of its arguments (FR-466: a `sequence`'s
   children in execution order, `choice` cases and `parallel` branches in
   label order, a `repeat`'s `body` before its `exhausted` control), the order
   in which FR-464 finds "the first such `repeat` in tree order".

Each subject has at most one item of each of `deadlock-freedom`,
`time-lock-freedom` and `race-freedom`, and at most one `loop-invariant` and
one `loop-termination` item for each of its `repeat`s, and tree order is
total over the `repeat`s, so the order is total. A subject with no item in
step 1 has no derived item.

The order depends on the caller's order of items: the same items in another
caller order are another request, with other `request_index` values and
another request identity. That is accepted and deterministic for a given
request. No canonical sort key is introduced, since the order is fixed by the
caller's own order, the kind order and the tree order above.

### Negotiation of a derived or refinement item

Each item of the seven kinds is one item of kind `temporal-satisfaction`
([FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md)). It carries
neither `hybrid` nor `requirements`, since its dynamics are `discrete`
(FR-331 `manifest`: a descriptor with no `dynamics` decides `discrete` only),
and it routes through FR-290's candidate, domain-kind and advertised-mode
tables exactly as an authored `unbounded` item does. A `time-lock-freedom`
item over a dense subject is still a `discrete` item: clocks are the model's
(FR-415), not hybrid dynamics. Its fairness check ("Fairness kinds") never
trips for an empty set. The item reads its `limits` (`max_clocks` included
for a timed subject), `max_depth` and `smt_encoding` as any temporal item
does, with no value of its own for them. FR-331 has no request-level `limits`
member, so none is shared or inherited between items. A derived item therefore
takes the routed provider's published default for `max_depth` (an exhaustive
search: the member is absent, and a derived item never carries one) and for
each limit the caller has not set; it carries a `limits` member only for a
setting the caller gave under
[FR-461](../foundation/FR-461-name-the-limit-value-and-setting.md)'s names, and
only for a limit that bounds an exhaustive check: `max_states` and
`max_transitions` (the explored graph), `max_clocks` (the live clocks of a
timed state, [FR-415](FR-415-declare-clocks-and-timed-models.md)),
`max_store_buffer` and `max_messages` (the memory-model exploration of a weak
`parallel`, [FR-439](../memory/FR-439-bound-replay-and-report-weak-memory-runs.md)),
`max_live_instances` (the instances of an `on each` subject,
[FR-428](../protocol/FR-428-check-replicated-roles-and-per-trigger-activation.md))
and the SMT budgets `max_solver_steps` and `max_solver_time` ("SMT solver
budgets"). The others are unknown members of a derived item's `limits`:
`max_automaton_states` (the formula automaton of interval operators and
previous, [FR-367](FR-367-evaluate-interval-operators-under-infinite-trace.md);
a derived item has no formula), `max_walk_steps` (witness sampling,
[FR-392](../analysis/FR-392-sample-possible-witnesses.md)), and `max_witness_set`
and `max_relation_tuples` (hyperproperties and step relations,
[FR-399](../analysis/FR-399-settle-hyperproperty-results.md)). It carries
`smt_encoding` only when the caller set one and the routed method is SMT. An authored or `refinement` item carries its
own settings as before. Two items of one request may thus carry different
`limits` and `max_depth`.

### SMT solver budgets

A temporal item settled by an SMT backend (k-induction or SMT unrolling)
carries the budgets of its solver run in `limits`, so
[FR-461](../foundation/FR-461-name-the-limit-value-and-setting.md)'s rules
for naming, raising and defaulting a limit apply to both. Each bounds every
query of the item: a base, step, unrolling or search query.

- `max_solver_steps` SHALL be a whole, positive count of solver steps as
  the solver counts its own deterministic resource steps. A report of it
  SHALL state the count as the solver counts it and SHALL NOT convert it to
  time. It is deterministic, so it is part of the request identity. Its
  setting is `smt.max_solver_steps`.
- `max_solver_time` SHALL be a wall-clock budget for each query, in whole
  seconds, independent of the backend's own wall-clock limit and of the
  provider deadline `deadline_ms`. The request writer rounds a fractional
  duration up to the next whole second, and a fractional or otherwise
  non-canonical value on the wire is refused before consumption. It is a
  wall-clock setting: the request identity excludes it, no
  member of a stored record records wall time, and a result it stops is not reused between invocations. Its setting is `smt.max_solver_time`.
- A solver stopped by either settles FR-331 result `incomplete`,
  `limit-reached{limit, value, setting}` naming that member, its value and
  its setting, in the stop order of
  [FR-363](FR-363-settle-every-behaviour-temporal-verdicts.md) "Undecided
  k-induction runs": a tripped cancellation handle and the backend's own
  wall clock or a `deadline_ms` overrun come first, and only the solver's
  own undecided answer comes after. Unlike a hybrid item's
  `hybrid.limits.max_solver_time`, whose exhaustion is `timed-out`
  ([FR-193](../analysis/FR-193-analyze-continuous-hybrid-models.md)), a
  temporal item's `max_solver_time` is a limit the request names on each
  SMT query, so its exhaustion is `limit-reached`.
- When the request omits a member, the provider SHALL apply its descriptor
  `bounds` (FR-331, FR-461). FSL's 100000000 steps and 60 seconds are the
  defaults of its own SMT settings (FSL FR-255); this requirement states no
  number. A provider that runs no solver reads neither member.
- A record that a request reuses states the limit values of the run that
  produced it. Two requests that differ only in `max_solver_time` share a
  request identity, so a completed result reused for the second states the
  first run's `max_solver_time`, never a value the second request set; a
  reader compares the stated value with its own setting only to know which
  budget bounded the producing run. A result that `max_solver_time` stopped
  is never stored, so no reused record carries that stop.

### SMT encoding limits

An SMT backend that encodes its proof queries with FSL's encoder (FSL
FR-315) bounds each query's size by the item's `smt_encoding`, a closed
object whose members are `PositiveCount`s, each a limit under
[FR-461](../foundation/FR-461-name-the-limit-value-and-setting.md):

| Member | Bounds | Setting |
| --- | --- | --- |
| `max_constants` | the `declare-const` commands of one query | `smt_encoding.max_constants` |
| `max_applications` | the applications of one step | `smt_encoding.max_applications` |
| `max_monitor_atoms` | the members of a monitor letter | `smt_encoding.max_monitor_atoms` |
| `max_monitor_states` | the monitor states a tabulation reaches | `smt_encoding.max_monitor_states` |
| `max_candidates` | the candidates of one expanded application | `smt_encoding.max_candidates` |
| `max_script_bytes` | the bytes of one printed query | `smt_encoding.max_script_bytes` |

- An absent `smt_encoding`, and an absent member, take the routed
  provider's published default (its descriptor `bounds`); FSL FR-255
  publishes FSL's. A present `smt_encoding` is never empty, and an unknown
  member, a zero and a non-integer value refuse before consumption.
- The values decide whether a query can be encoded at all, so they change
  the result (`limit-reached` against a proof) and are part of the request
  identity.
- An encoder stop at a member settles FR-331 result `incomplete`,
  `limit-reached{limit, value, setting}` naming the member, its value and
  its setting (FR-363 "Undecided k-induction runs", rule 3). A provider
  that does not use FSL's encoder reads no member.

### Extent

An item under the event-position false-extension profile classifies `bounded`.
An item under `filament.temporal.infinite-trace/v1` classifies `unbounded`, for
every subject, since its traces are infinite. FR-290's advertised-mode table
then settles it: an unbounded item on a candidate that advertises only
`bounded` for `temporal-satisfaction` settles `unsupported`,
`unsupported_projection`/`unbounded-extent`, with a warning.

### What an advertisement commits a candidate to

A candidate that advertises (`temporal-satisfaction`, `unbounded`) commits to
returning, for each item routed to it, exactly one
[FR-363](FR-363-settle-every-behaviour-temporal-verdicts.md) verdict:

- `proved` only when the formula holds on every admitted infinite behaviour of
  the subject;
- `refuted` only with an [FR-364](FR-364-replay-temporal-counterexamples.md)
  counterexample that reproduces;
- `inconclusive` with cause `bound-reached` when its analysis completed a depth
  with no counterexample, which is a valid result of such a candidate;
- deciding exactly each fairness kind it advertises.

### Fairness kinds

A manifest backend descriptor that advertises `temporal-satisfaction` carries
`fairness_kinds`, the set of fairness kinds its candidate decides, a subset of
{`weak`, `strong`}. For an item with exactly one candidate, `negotiate_*`
SHALL settle an item whose fairness set holds a kind outside the candidate's
`fairness_kinds` as `unsupported`,
`unsupported_projection`/`unsupported-requested-capability`, with a warning
naming the capability kind `temporal-satisfaction`, the mode, the missing
fairness kind and the first constraint of that kind. The check runs after
FR-290's candidate and mode tables, at the single candidate's arm.

A registration that advertises (`temporal-satisfaction`, any mode) SHALL
be refused `invalid_capability`/`invalid-fairness-kinds`, keyed by backend
identity, when its `fairness_kinds` is absent, is not a list, holds a value
that is not exactly `weak` or `strong` (a non-string included) or repeats a
label. One cause covers the four defects, as `invalid-domains` covers its own;
the refusal retains the defect (`absent`, `not-a-list`, `unknown-label` or
`duplicate-label`) and, for `not-a-list`, the member as supplied (such as
`null`), and for `unknown-label` and `duplicate-label` the offending element. When several
defects hold the registry SHALL report the first in that order, and within
`unknown-label` or `duplicate-label` the first offending element in member
order. The registry SHALL NOT read or validate the `fairness_kinds` of a
registration that advertises no `temporal-satisfaction` pair; the FR-331 wire
schema separately refuses such a member on a manifest descriptor, and its
`enum`, `uniqueItems` and `array` types refuse a defective or non-list
`fairness_kinds` of a temporal descriptor on the wire before consumption, so
the registry check serves registrations that do not arrive on the wire. The
registry judges `fairness_kinds` after every advertised pair and the
`domains` member, so a registration that also has a pair or `domains` defect
is refused with that earlier cause. The refusal removes only that
registration.

Negotiation never drops or weakens a fairness constraint to fit a candidate: it
never reads a `strong` constraint as `weak`, an `each` constraint as `whole`,
or omits a constraint.

### No candidate

An item with an empty candidate set settles `unsupported`,
`unsupported_projection`/`unsupported-requested-capability`, with a warning
naming `temporal-satisfaction` (FR-290). This is FR-161's settlement for an
infinite-trace formula that no registered candidate decides.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-368-AC-1 | A temporal item over a model subject carries `subject` (initial-state references, universes, proof bounds), `item_kind`, `fairness`, `max_depth` when it is a bounded search, and `limits`; a request whose items differ only in one universe, one initial state, the item kind or one fairness constraint has a different request identity and a different obligation identity; a request whose items differ only in `max_depth` or one `limits` member has a different request identity, and a result recorded for one is not reused for the other. | Test (TC-302) |
| FR-368-AC-2 | An infinite-trace item classifies `unbounded` and an event-position false-extension item `bounded`; an infinite-trace item whose one candidate advertises only `bounded` settles `unsupported` with `unbounded-extent`. | Test (TC-301) |
| FR-368-AC-3 | An item with a `strong` constraint whose one candidate's `fairness_kinds` is {`weak`} settles `unsupported`, `unsupported-requested-capability`, with a warning naming `temporal-satisfaction`, the mode, `strong` and the constraint; it is never settled as if its constraint were weak. | Test (TC-301) |
| FR-368-AC-4 | An item with only `weak` constraints routed to a candidate advertising {`weak`, `strong`} settles through that candidate's arm with every constraint unchanged in kind and granularity. | Test (TC-301) |
| FR-368-AC-5 | An infinite-trace item with an empty candidate set settles `unsupported` with a warning naming `temporal-satisfaction`, and never holds or blocks. | Test (TC-200, TC-301) |
| FR-368-AC-6 | A candidate advertising (`temporal-satisfaction`, `unbounded`) returns one FR-363 verdict per routed item, and a bound-reached `inconclusive` from it is an accepted result, not a provider failure. | Test (TC-301) |
| FR-368-AC-7 | A request omitting `max_automaton_states` runs under the routed provider's published default, and the terminal record of a stopped run names the limit and its effective value. | Test (TC-298, TC-302) |
| FR-368-AC-8 | A registration advertising `temporal-satisfaction` whose `fairness_kinds` is absent, is `"weak"` or `null`, holds `"fair"`, `1` or `null` as an element, or is [`weak`, `weak`] is refused `invalid_capability`/`invalid-fairness-kinds` retaining `absent`, `not-a-list` (for the non-list forms), `unknown-label` (naming the element) or `duplicate-label` (naming `weak`), keyed by backend identity; [`weak`, `strong`] and [] (a backend that decides no kind) are admitted. | Test (TC-301) |
| FR-368-AC-9 | A registration holding both an unknown label and a repeated label reports `unknown-label`, naming the first unknown element in member order; a registration advertising only `value-validity` is admitted whatever its `fairness_kinds` holds, since the registry does not read it. | Test (TC-301) |
| FR-368-AC-10 | A manifest descriptor on the wire whose temporal `fairness_kinds` is absent, not a list, holds an unknown label or repeats a label fails the FR-331 schema, and so does a `fairness_kinds` member on a descriptor advertising no `temporal-satisfaction`. | Test (TC-431) |
| FR-368-AC-11 | A temporal item whose `limits` carry `max_solver_steps` 1000 and `max_solver_time` 5 is admitted, and its solver stops settle as FR-363-AC-11 states; two requests that differ only in `max_solver_time` have equal request identity, two that differ only in `max_solver_steps` differ, and a result stopped by `max_solver_time` is reused by neither request; a `max_solver_time` of 1.5 on the wire, and either member at 0, is refused before consumption. | Test (TC-302) |
| FR-368-AC-12 | A temporal item carrying `smt_encoding` `{max_constants: 7}` is admitted, and its encoder stop settles as FR-363-AC-11 states; two requests that differ only in `smt_encoding.max_constants` (7 and 8) have different request identities; an empty `smt_encoding`, an unknown member, a `max_constants` of 0 and one of 1.5 are each refused before consumption. A completed result produced under `max_solver_time` 5 and reused for a request that sets 10 states 5. | Test (TC-302) |
| FR-368-AC-13 | The `item_kind` of a temporal item is one of `formula`, `deadlock-freedom`, `time-lock-freedom`, `race-freedom`, `loop-invariant`, `loop-termination` and `refinement`; each of the seven is admitted, and `time-lock`, `race`, `deadlock`, `refine`, `Formula`, `loop`, `loop-variant` and `loop_invariant` are each refused before consumption. | Test (TC-431) |
| FR-368-AC-14 | The claim of a `deadlock-freedom`, `time-lock-freedom` or `race-freedom` item names its subject's anchor node and that node's `declaration` occurrence at ordinal 0, else its `expression` occurrence at ordinal 0, else its `generated` occurrence at ordinal 0: the protocol clause node (`declaration`) for a protocol subject, the `model_root` node (`generated`) for any other model subject, and the refinement node for a `refinement` item, except that a protocol subject of a unit that selects no protocol profile has no anchor (FR-368-AC-24). The deadlock-freedom and time-lock-freedom items of one model subject name the same node and occurrence. | Test (TC-431) |
| FR-368-AC-15 | A `deadlock-freedom`, `time-lock-freedom`, `race-freedom`, `loop-invariant` or `loop-termination` item whose `fairness` holds a constraint is refused before consumption; a `refinement` item carries the concrete fairness set. | Test (TC-431) |
| FR-368-AC-16 | A derived or `refinement` item classifies `unbounded` with `finite_bound_available` false, an `infinite-trace` domain keyed by the claim's node with the empty path, and no `extent.bounds`; the same item with a `bounded` extent, or with no `infinite-trace` domain, is refused. | Test (TC-431) |
| FR-368-AC-17 | In a request, the caller's items come first in the caller's order and the derived items follow, grouped by subject in order of the subject's first occurrence among the caller's items and, within a subject, as `deadlock-freedom`, `time-lock-freedom`, `race-freedom`, then the loop items grouped by `repeat` in tree order with each `repeat`'s `loop-invariant` item before its `loop-termination` item; `request_index` is the position; the order depends on the caller's order of items and adds no sort key. Exchanging two derived items of one subject, or moving a derived item before a caller's item, breaks the order. | Test (TC-302, TC-431) |
| FR-368-AC-18 | A derived or `refinement` item is a `temporal-satisfaction` item with no `hybrid` and no `requirements`, routed by FR-290's tables; a request that gains a derived item changes no caller's item's `request_index`. | Test (TC-302) |
| FR-368-AC-19 | A `refinement` item carries `abstract_subject` (`identity`, `initial_states`, and optional `protocol`) beside its concrete `subject`, and an item of any other kind carrying one is refused; a refinement item without one, one whose `abstract_subject` has an extra member such as `universes` or `proof_bounds`, and one whose `identity` is not a package identity are refused, and an `identity` that no entry of `request.dependencies` carries is refused by the reader (the schema cannot relate the two members); two refinement items that differ only in `abstract_subject` have different obligation identities. | Test (TC-431) |
| FR-368-AC-20 | A derived item carries no `max_depth` (a derived item with one is refused) and takes the provider defaults for `limits` it has no caller setting for; it may carry `limits` only of `max_states`, `max_transitions`, `max_clocks`, `max_task_product_work`, `max_store_buffer`, `max_messages`, `max_live_instances`, `max_solver_steps` and `max_solver_time`, for a caller's FR-461 setting, and `max_automaton_states`, `max_walk_steps`, `max_witness_set` or `max_relation_tuples` in a derived item's `limits` is refused as an unknown member; no item inherits `limits`, `max_depth` or `smt_encoding` from another, so an authored item's `max_depth` and `limits` are absent from the request's derived items. | Test (TC-431) |
| FR-368-AC-21 | `transfer` is not one of the seven `item_kind` spellings, and a transfer item is not a request item: it is evaluated by the planner and never reaches a provider. | Test (TC-431) |
| FR-368-AC-22 | A derived item over a model subject whose package has one `model_root` is anchored at it. For a subject reading several roots, the package identity of the `universe` node ids in population member records of populations named by the subject's universes across all initial states selects the anchor: when all such records name one selected package identity, the item is anchored at that package's root; when they name no selected identity or name multiple identities, it settles `unsupported`, `unsupported_projection`/`unsupported-requested-capability`, with no request item. References nested in fields do not contribute. A subject reading no root also settles unsupported with no request item. | Test (TC-431 BP-47; TC-290 step 10) |
| FR-368-AC-23 | A protocol subject whose model selection reads a timed model gains no `time-lock-freedom` item. | Test (TC-370) |
| FR-368-AC-24 | A protocol subject over a protocol clause of a unit that selects no protocol profile (the clause is checked and has no node, FR-322) has no anchor: its `deadlock-freedom` item, and its `race-freedom` item exactly where FR-438 derives it, are each settled `unsupported`, `unsupported_projection`/`unsupported-requested-capability`, with a `detail` naming the item kind and that the unit selects no protocol profile, by the producer, which writes no request item for it. | Test (TC-431 BP-49) |
| FR-368-AC-25 | A protocol subject over a protocol clause of a unit that selects no protocol profile gains no `time-lock-freedom` item, settled or written. | Test (TC-431 BP-50) |
| FR-368-AC-26 | A protocol subject whose protocol holds `repeat A` with the proof `invariant { left >= 0 } variant { left }` and no `maximum`, `repeat B` with a proof and a `maximum` of 3, and `repeat C` with an empty `proof` derives a `loop-invariant` and a `loop-termination` item for `A`, a `loop-invariant` item only for `B` and no item for `C`, each with an empty `fairness`; each claim names its `repeat`'s `protocol`/`control` node at occurrence `declaration` 0, the two items of `A` share that claim and differ only in `item_kind`, and the `loop-invariant` items of `A` and `B` differ in their claim node. With `A` before `B` in tree order, the loop items follow the subject's `deadlock-freedom` item as `A` `loop-invariant`, `A` `loop-termination`, `B` `loop-invariant`; exchanging the two items of `A` breaks the order. | Test (TC-431) |
| FR-368-AC-27 | A protocol subject over a protocol clause of a unit that selects no protocol profile, whose protocol holds a `repeat` with a non-empty `proof`, has no anchor for the `repeat`'s loop items: each is settled `unsupported`, `unsupported_projection`/`unsupported-requested-capability`, with a `detail` naming the item kind and that the unit selects no protocol profile, by the producer, which writes no request item for it. | Test (TC-431) |
| FR-368-AC-28 | A protocol refinement's abstract selection retains the declared abstract package, protocol clause, `over` instance, roles, capacities and initial snapshots through source and admitted-package request echoes, canonical identity, checking and replay. A changed owner, clause or role binding refuses before execution; changing only an admitted abstract snapshot, instance or capacity changes request identity. Model-only requests remain admitted with no protocol member. | Test |

## Dependencies

- [FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) owns the
  capability kinds, the advertised-mode table and the candidate table this
  requirement adds the fairness-kind check to.
- [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md) owns
  the envelope that carries these members.

## References

- filament-spec-language ADR-018 §3 Placement in negotiation and QS-9; ADR-019
  SV-1, SV-5, BE-1 and QS-4; Linear STD-131 and STD-132.
