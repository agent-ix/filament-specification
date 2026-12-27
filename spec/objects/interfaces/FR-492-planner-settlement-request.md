---
id: FR-492
title: "Planner settlement request, premise results and planner result"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-488
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-489
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-490
    type: references
  - target: ix://agent-ix/filament-specification/FR-491
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-354
    type: references
  - target: ix://agent-ix/filament-specification/FR-360
    type: references
  - target: ix://agent-ix/filament-specification/FR-243
    type: references
  - target: ix://agent-ix/filament-specification/FR-201
    type: references
  - target: ix://agent-ix/filament-specification/FR-272
    type: references
---

# FR-492: Planner settlement request, premise results and planner result

## Description

When the verification planner settles a planner-local implementation-guarantee
item (FR-488, FR-490) or assume-guarantee composition item (FR-489, FR-491),
it SHALL read one `filament.planner-settlement/v1` request that carries every
premise slot the item's declaration derives and the complete premise result
behind each filled slot, SHALL refuse a malformed, forged or mismatched
request before settlement, and SHALL write one planner result whose cause is
drawn from FR-331's closed inconclusive causes.

## Inputs

- The checked package that carries the declaration.
- The admitted packages of that checked package's dependency closure
  ([FR-322](FR-322-checked-package-artifact.md) `dependency_selections`),
  against whose graphs the node ids of a composition's component slots
  resolve (FR-322 "Scope").
- A `filament.planner-settlement/v1` request (below).

## Outputs

A planner result (below), or an `invalid_runtime_input` refusal naming the
first defect's member by its RFC 6901 pointer.

## Behavior

### Request

```json
{
  "format": "filament.planner-settlement/v1",
  "package": "<checked package identity>",
  "item": {"role": "guarantee", "node": "<NodeId>"},
  "slots": [ {"role": "model-claim", "identity": {}, "result": {}} ],
  "guarantees": [ {} ],
  "discharges": [ {"slot": 3, "guarantee": 0} ],
  "documents": [ {"reference": "<snapshot or universe reference>", "digest": "sha256:<64 hex>"} ],
  "limits": {"max_steps": 100000}
}
```

- `package` — the identity of the checked package that carries the
  declaration; `item` — `role` `guarantee` (an FR-490 node) or
  `composition` (an FR-491 node with rule `assume-guarantee`), and the
  declaration node's id. A third role, `transfer`, carries an FR-380
  transfer item; FR-820 states its item members, slots, admission,
  settlement and record, which replace this requirement's for that role.
- `slots` — exactly the declaration's derived premise slots, in derived
  order (FR-490 "Derived items", FR-491 "Derived item and slots"). Each is
  `{role, identity, result?, record?}`: `role` the slot's closed role;
  `identity` the slot key the declaration derives (the node ids of a
  composition's `component-guarantee` slot key resolve against the graph of
  that slot's component package, as FR-322 "Scope" states for an FR-331
  `premises` key); `result` a
  premise result, present exactly on a filled item-backed slot; `record` an
  environment record, present exactly on a filled `environment` slot. A slot
  the declaration derives with no item (an operation with no `progress`
  member, a required scheduling premise no `environment` member lists)
  carries neither, and is **unfilled**.
- A **slot key** is, for a slot backed by a request item, that derived
  item's FR-331 request identity without its limits and wall-clock members:
  its FR-201 obligation identity together with its subject, claim node,
  FR-290 kind, `item_kind`, fairness set, `stutter_closure`,
  `correspondence`, `premises` and extent classification; and, for a
  `component-guarantee` slot only, two dedicated key members:
  `component_package`, the original checked component package identity, and
  `assumptions`, the strictly
  ascending array of the `slots` indices of the peer `component-guarantee`
  slots the declaration derives for that guarantee ([FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md)
  "Assumption binding"). The guarantee's own item carries no assumptions, so
  they are carried by the key and nowhere else on this route. For an
  `assume-guarantee` item whose dependency graph has a cycle and whose body and
  lock bind `filament.composition.guarantee-powerset/v1`, this array may omit
  only source-derived peers not yet proved: it contains the exact peer indices
  already proved outside the current SCC, plus exactly the current-SCC peer
  indices proved before this local round. The local round's `assumptions`
  record contains only the latter set; predecessor SCC and proved acyclic peer
  indices stay in the provider key. An ordinary component
  guarantee item and every acyclic component guarantee retain the full
  source-derived key. The subset remains part of the request identity. It is
  wider than
  the FR-201 obligation identity on purpose: two derived items that share an
  anchor node (the four `operation-contract` roles of one guarantee) or that
  differ only in fairness or `stutter_closure` have different slot keys. For
  any other slot it is its role and the members that produced it.
- A **premise result** is `{request, result, assumptions_used?}`: `request`
  the complete FR-331 request item the result answers, with the request's
  `dependencies`, and `result` the complete FR-331 result entry, with its
  `counterexamples` entry when it is `refuted`. `assumptions_used`, on a
  `component-guarantee` slot's result only, is the strictly ascending array of
  the `slots` indices of the peer guarantees the result was made under; absent
  means the empty set, which is the set of every item run with no assumption
  mechanism. A `proved` premise result fills its slot by weakening when
  `assumptions_used` is a subset of the slot key's `assumptions`
  ([FR-176](../../functional/protocol/FR-176-compose-assume-guarantee-contracts.md)
  "Filling a slot by weakening"). The planner reads both with FR-331's strict
  readers and reads the premise's subject, claim, fairness, `stutter_closure`,
  kind, extent, value, basis and certification from them, never from a
  summary or a reference; a result that only names another result is not a
  premise result. A premise result read from a request carries the
  certification FR-331 gives its entry, except that a `certified` entry is
  read as `uncertified`: the planner checks no certificate, so it never
  accepts `certified` on the request's word. A plugin's entry is `trusted`
  (FR-331-AC-23). A planner that runs in the same process as the producing
  core may pass the core's own records with their certification instead of
  bytes; such a record never comes from a request.
- An **environment record** is `{name, supplier, supplies}`, spelled as the
  declaration's environment entry (FR-490 "Checked-package node"). It is an
  assumption: it carries no certification and is never `trusted`.
- `guarantees` (composition only) — the pool of supplied component guarantee
  results, each a premise result; `discharges` (composition only, optional)
  — explicit pairs `{slot, guarantee}` naming a slot index and a
  `guarantees` index claimed to discharge it, or `{slot, environment}`
  naming a slot index and an `environment` slot index whose record is
  offered as its only discharger (a premise supplied only as an
  assumption). Under `assume-guarantee`, a `{slot, guarantee}` entry for a
  `rely` or `liveness-dependency` slot names a pool entry whose complete
  premise result equals the result of the peer's own `component-guarantee`
  slot; a pool entry that is not that slot's result does not discharge it.
- `documents` (composition only) — one `{reference, digest}` per initial-state
  snapshot and universe document that any `component-guarantee` premise
  request names, ascending by the canonical RFC 8785 bytes of `reference`, with no duplicate:
  `reference` the document reference as the requests spell it and `digest` its
  content digest (FR-176 "Shared subject"). The planner compares subjects by
  these digests. On a context-bound settlement the planner computes each digest
  from the operation's retained document bytes, and a supplied `digest` that
  differs is a defect.
- `limits` — `max_steps`, the planner's settlement steps (one per slot read, per
  pool entry compared, per fixed-point result checked, and per SCC group or
  local round record admitted). It names the FR-461 setting
  `planner.max_steps` and uses the planner's published default of 100000
  unless the caller supplies a fallback bound or the request sets a bound.
  The planner accounts for these steps independently of provider work.
  Each component result retains the applicable limits of its exact FR-331
  request item; FR-331's item-specific limits and their FR-461 settings remain
  authoritative for provider work. FR-492 does not introduce a generic
  provider `work` or request-level budget member.

These two wire formats have no published JSON schema; this requirement's
prose is their authority.

The request identity covers every member, so a changed relation revision
(package identity), implementation source, premise result or environment
record is a different request, and a planner result is reused only for an
equal request (FR-488-AC-12).

### Context-bound composition

The root declaration retains FR-491's domain-free unbounded rule extent,
without an independent proof-bound substitution. Each component retains its
own complete request extent; neither the planner work budget nor the root's
empty domain list removes a component domain or permits finite-prefix evidence
for an unbounded premise.

When settlement is requested for a composition of an admitted native analyze
operation, the planner SHALL bind each component slot to that operation's
original effective component request. The checked declaration owns the
component package, clause occurrence, role and authorized peer assumptions.
The effective request owns its complete temporal subject, initial snapshots,
universes, proof bounds and settings. A result supplied for another component
or clause cannot replace that request, even when its local name is equal.

The two component-only metadata members, `component_package` and
`assumptions`, are members of the slot identity. They are not members of the
closed FR-331 `temporal.subject` or of the component's own premise request.
The planner SHALL compute the premise result's comparison key using the
declaration's exact component metadata and the full supplied request, and
compare it with the retained bound slot key. It SHALL retain that bound
declaration through admission and discharge; settlement cannot rederive an
empty-context declaration in its place.

The original operation's effective certification policy applies to settlement:
an explicit override wins, otherwise the checked assurance-profile selection
sets the policy. An absent override does not permit uncertified proof when
the profile requires certification. All bounded binding, admission and
settlement work uses the operation's original cumulative native accounting
owner, preserving spent usage and unpaid or poisoned state. The independent
planner work budget keeps its existing explicit-request/fallback precedence
and the same value is used for admission and settlement.

The source-only planner entry retains its source-derived context. It cannot
authorize an arbitrary finite invocation. A route lacking the selected
operation's original package, document or accounting authority SHALL refuse
contextual settlement rather than construct replacement authority.

The operation retains the actual bytes of its document provision. Persisted
native results are content-bound by their native result reader: changing a
snapshot's bytes under the same label changes canonical meaning and refuses
an older result. A separately authored uncertified FR-492 premise pair names
its exact request references and settings, but carries no historical document
bytes or retained-operation receipt. It establishes no historical byte
provenance beyond equality with the current operation's admitted references.

### Admission

The planner SHALL refuse the request `invalid_runtime_input` with the FR-272
cause given, at the first defect in this order:

1. Not JSON, or not an object: `malformed-json`; a missing, unknown or
   duplicate member: `missing-member`, `unknown-member`, `duplicate-member`;
   a member of the wrong JSON kind, including a slot list, slot, result or
   pool carried as a Boolean success flag: `wrong-value-kind`.
2. `package` not the checked package's identity, `item.node` not a
   declaration node of `item.role`'s form, or a composition `item` whose
   rule is not `assume-guarantee`: `invalid-value` at the member.
3. `slots` not exactly the derived slots (count, order, `role` and
   `identity`): `invalid-value` at the first differing slot. A forged or
   reordered slot is this defect.
4. A filled item-backed slot with no `result`, an `environment` slot whose
   declaration member is listed but which has no `record`, or an unfilled
   slot carrying either: `invalid-value` at the slot (a premise identity
   that names no settled result, FR-488-AC-7, FR-488-AC-9).
5. A `result` that FR-331's request or result reader refuses: that refusal,
   at the slot. A `result` whose request item's slot key, computed with the
   declaration-derived `assumptions` of that slot, is not the slot's
   `identity`: `invalid-value` at `/slots/<i>/result`. The key binds the
   subject's package and so the relation revision, the fairness set,
   `stutter_closure` and the `correspondence` role, so a premise over
   another subject or relation revision, a model claim checked without its
   stutter closure or under another fairness set, and a frame result in a
   transition-simulation slot are each this defect. An `assumptions_used`
   that is not strictly ascending, that names an index that is not a peer
   `component-guarantee` slot of the slot key's `assumptions`, or that is
   carried on a slot other than a `component-guarantee` slot: `invalid-value`
   at `/slots/<i>/result/assumptions_used`, so a result made under a set
   that is not a subset of the key's `assumptions` never fills the slot.
6. A `record` that differs from its declaration member: `invalid-value` at
   the record.
7. A `discharges` entry whose slot is not a `rely` or
   `liveness-dependency` slot, whose `guarantee` names no pool entry or a
   pool entry whose complete FR-331 request does not meet FR-489's discharge
   rule for that premise, under `assume-guarantee` a pool entry whose
   complete premise result is not the result of the peer's own
   `component-guarantee` slot, or whose `environment` names no filled
   `environment` slot:
   `invalid-value` at the entry (FR-489-AC-10).
8. A composition `documents` entry whose `digest` is not `sha256:` followed by
   64 lowercase hexadecimal digits, entries out of order or duplicated, a
   snapshot or universe reference a `component-guarantee` premise request
   names with no entry, or, on a context-bound settlement, a `digest` that
   differs from the digest of the operation's retained bytes:
   `invalid-value` at the first such entry, or at `/documents` for a missing
   entry.

A refusal settles no slot and writes no planner result.

### Slot outcome

Before any slot, a guarantee item whose clause `P` lies outside FR-380's
stuttering-invariant fragment (an interval operator nested under an
unbounded one, a previous or strong previous operator) settles
`inconclusive`, cause `transfer-not-preserving{reason: fragment,
operator}`, naming the first such operator in clause order: an allowed
stutter changes its truth. A composition item whose declaration holds a
dependency cycle but lacks a matching held profile, or uses a rule other than
`assume-guarantee`, settles `unsupported` before any slot is read, with
FR-489 "Cycles"'s diagnostic. An `assume-guarantee` composition item outside
rule AG-1's scope settles `unsupported` next, before any slot is read, with
the diagnostic of FR-176 "Scope". A matching fixed-point cycle is settled by
its ordered iteration record below. Otherwise each slot settles one outcome,
in slot order:

| Slot | Outcome |
| --- | --- |
| filled item-backed slot | its premise result's FR-331 value, certification and extent. For a composition `component-guarantee` slot, the outcome is `proved` exactly when the result is `proved` and its `assumptions_used` is a subset of the key's `assumptions` (admission refuses any other used set), and the outcome then records that used set; any other valid result keeps its own FR-331 value (`refuted`, `inconclusive`, `tested`, `unsupported`, `incomplete` and the rest) as the slot outcome and never counts as `proved` |
| `model-claim`, when its result entry names an assumption it was proved under that no filled `environment` record supplies | `inconclusive`, so the item settles `premise-unproved` naming the model-claim slot (FR-488 "Environment premises") |
| `fairness-correspondence` (FR-488) | settled by the planner: `proved`, `decisive-witness`, certification `certified`, when FR-488 "Fairness correspondence" holds; otherwise `inconclusive`, cause `transfer-not-preserving{reason: fairness, constraint}`, naming the constraint no supplied scheduling premise implies |
| `environment`, filled | `supplied`, listed in the result as an assumption |
| unfilled | `absent` |
| composition `rely` or `liveness-dependency` whose only discharger is a `{slot, environment}` entry | `assumption`: not discharged (FR-489-AC-11) |
| composition `rely`, `liveness-dependency` and `fairness` otherwise | settled by FR-489 "Discharge" and "Cycles" from the pool and `discharges` |

For a cyclic `assume-guarantee` composition under the selected fixed-point
profile, the planner evaluates the recorded round results before applying the
stable-set outcome. A valid `proved` guarantee joins only the next round. A
valid `refuted` result under the exact preceding-round assumptions whose
counterexample is a real counterexample (FR-176 "Failed component check")
settles the composition `refuted`/`decisive-counterexample`, carrying that
result's checked counterexample as the decisive component failure; a valid
`refuted` result whose counterexample is not real adds no guarantee. An `incomplete` result
settles `incomplete` with its original typed limit or cancellation cause. An
`unsupported` result settles `unsupported` with its original provider cause.
Malformed or mismatched provider requests/results are refused
`invalid_runtime_input` at the offending iteration entry; they never become a
stable partial set. `inconclusive`, `tested`, `measured`, `declined` and
`absent` results add no guarantee; the synchronous iteration continues while
the derived set grows, and a stable proper subset then settles `unsupported`
with the unproved guarantees. These precedence rules apply before the stable
proper-subset rule, so that rule cannot erase a definitive refutation,
malformed input or provider refusal.

#### SCC-ordered component evaluation

For an `assume-guarantee` composition whose dependency graph contains a cycle
and whose body and lock bind
`filament.composition.guarantee-powerset/v1`, the planner condenses the full
component-guarantee dependency graph into strongly connected components
(SCCs), including acyclic singleton SCCs. It processes every SCC
dependency-first in topological order. When multiple unprocessed SCCs are
ready, their order is the ascending lexicographic order of their vectors of
`component-guarantee` slot indices (each vector itself is in derived slot
order). This makes the order independent of provider-result pool order and
stable for the same declaration. The zero-based `scc` marker on each entry in
`discharge.iterations` is its position in this complete order; every
component-guarantee slot occurs in exactly one entry.

Each entry is `{scc, kind, component_guarantees, rounds}`. `kind` is `cyclic`
for an SCC with multiple members or a self-edge, and `acyclic` otherwise.
`component_guarantees` is the strictly ascending vector of exactly that SCC's
slot indices. A cyclic SCC uses the selected powerset profile and its own
local synchronous fixed-point sequence. An acyclic singleton is a singleton
group with exactly one round numbered 0, empty local `assumptions`, and one
result for its member; that member's exact FR-331 request key still contains
the complete source-derived peer set, including already proved predecessors.
The acyclic group is a schedule marker, not a fixed-point iteration.

Each cyclic entry has its own `rounds` array with local zero-based round
numbers starting at 0. A round's `assumptions` is the strictly ascending
vector of that SCC's component-guarantee slot indices proved before this
round; it is empty in round 0. Its `results` contains exactly one complete
result record `{scc, slot, request, result}` for each index in
`component_guarantees`, in that vector's order. Each record repeats the group's
`scc` marker and names its exact slot; `request` and `result` are the complete
FR-331 premise result. Thus every slot result is explicitly bound to one SCC
group, including the singleton acyclic case. The group lattice contains only
the current SCC's guarantees. Each round is complete: even its terminal round
carries one result per SCC member in that order. The planner validates
the whole result list before it applies the existing refusal and settlement
precedence. For each result request, its exact FR-331 key retains the declared
peer-slot indices already proved outside the current SCC, including completed
predecessor SCCs and proved acyclic peers, as well as the current SCC's
authorized peers proved before this local round. The group's `assumptions`
therefore records only its local lattice element; it never removes external
proved-peer indices from an exact component request key.

A profiled composition records one entry for every SCC, including acyclic
singleton SCCs, in dependency order. Entries and their local rounds are
contiguous. A malformed or mismatched result is refused and writes no planner
result. For a cyclic round, the planner validates every member result before
settlement: any valid `refuted` result whose counterexample is real (FR-176
"Failed component check") wins over other outcomes, and the lowest slot index
among those refutations supplies the counterexample; a `refuted` result whose
counterexample is not real adds no guarantee. If there is no real refutation, the first `unsupported` or `incomplete` result by slot index
supplies its typed outcome and cause, including an `incomplete` result with a
cancellation cause; planner cancellation while evaluating the group preserves
its typed incomplete outcome and cancellation cause. Each of these terminal
outcomes stops the sequence before later groups. Otherwise, only
`proved` results add guarantees. A successful cyclic SCC ends with its stable
equality round; a stable proper subset ends with the equality round that
establishes it. An acyclic singleton ends after its sole round: `proved`
proceeds to the next group; `unsupported`, `incomplete` or cancellation
preserves its typed outcome and cause; a `refuted` result whose counterexample
is real settles `refuted` with it; any other non-proved result, including a
`refuted` result whose counterexample is not real, `tested`, `inconclusive` or
`absent`, settles `inconclusive`/`premise-unproved` naming that slot; each
stops later groups.

### Planner result

```json
{
  "format": "filament.planner-result/v1",
  "item": {"role": "guarantee", "node": "<NodeId>"},
  "value": "inconclusive",
  "basis": "unsettled",
  "cause": {"type": "premise-unproved", "premise": 3, "result": "absent"},
  "slots": [ {"slot": 0, "value": "proved", "certification": "certified", "extent": "unbounded"} ]
}
```

The illustrative planner-result object omits `request` for brevity. Every
`filament.planner-result/v1` object SHALL carry the complete
`filament.planner-settlement/v1` request that produced it, including all
premise pairs, pool entries, discharge selections and effective limits. The
request object is retained as structured data; no hash, digest or checksum is
used as its identity. The result identity is the pair of that exact request
and the complete planner result, compared by JSON value: object member order
is immaterial and array order is significant. Consumers SHALL compare a
result's `request` with the current request and SHALL validate the result's
discharge record against that retained request before reuse. This comparison
does not repeat provider checks or settle the item again.

These identity and reuse rules govern the inner
`filament.planner-result/v1` object. They do not define or replace the outer
FSL `quire.planner-result/v1` request/result envelope, which has its own
request/result pairing. Matching the outer envelope does not waive the inner
FR-492 request and discharge checks.

For each `rely` or `liveness-dependency` slot discharged by a guarantee, the
planner result's discharge record SHALL name the exact `guarantees` pool index
selected by the corresponding request `discharges` entry. A consumer SHALL
check that the result's slot and guarantee indices equal that request entry,
and that the selected pool entry's complete request satisfies FR-489's
discharge rule for the premise. An in-range index alone is not a match. A result
whose discharge record substitutes another pool index, even one that is
in-range and names a valid result for the same subject, is rejected as
an invalid result at the differing `by.guarantee` member; it
does not settle or discharge that premise.

When a result's retained request differs from the current request, the result
is stale and SHALL be discarded with an `invalidated` disposition whose
reason is `request-changed`. This disposition carries no FR-360 `value` or
`basis` and writes no planner result. A stale result SHALL NOT be interpreted as `refuted`,
`unsupported`, `incomplete`, `inconclusive` or as unavailable input. The
consumer may settle the current request only through a separate settlement
invocation. This stale-result disposition is distinct from a valid
`refuted` result, which answers the same exact request with a checked
counterexample, and from `unsupported`, which answers it with a typed missing
capability.

- `value` and `basis` — the FR-360 label and FR-243 basis of the item:
  `proved`/`decisive-witness`, `inconclusive`/`unsettled`,
  `unsupported`/`unavailable` or `incomplete`/`unavailable`; `refuted`/
  `decisive-counterexample` is allowed for "Interface mismatch" and for an
  `assume-guarantee` composition whose `component-guarantee` slot, acyclic or
  in a fixed-point round, holds a valid `refuted` result whose counterexample
  is a real counterexample of the composed claim (FR-176 "Failed component
  check"). In the latter case the planner carries the checked component
  counterexample into the composition result. It never derives `refuted` from
  an inconclusive, absent, malformed or merely unsupported component result,
  nor from a component counterexample that is not real.
- `cause` — on `inconclusive`, `premise-unproved{premise, result}`, where
  `premise` is the slot index and `result` its outcome (an FR-331 result
  value, `absent` for an unfilled slot, or `assumption` for a premise
  supplied only as an assumption), or the fragment cause above; on
  `unsupported`, the deciding slot's unsupported cause; on `incomplete`, the
  deciding slot's incomplete cause, or `limit-reached` with `limit`
  `max_steps`, its `value` and `setting` `planner.max_steps` when the
  planner's own budget stops it.
- `mismatch` — on `refuted` only for "Interface mismatch", and then exactly:
  `{component, interface, premise, reason}`; a fixed-point component
  or acyclic component refutation has no `mismatch` member and carries no
  `cause`.
- `certification` — on `proved` only: `trusted` when any deciding premise
  is `trusted`, else `uncertified` when any is, else `certified` (FR-354).
  For a composition item it is never `certified` unless an independent
  checker has re-derived the discharge record (FR-489 "Certification of the
  composition"); the planner is producer code, so its own fold of a
  composition is at most `uncertified`, or `trusted` when a deciding premise
  is `trusted`. An environment record neither raises nor lowers it.
- Under a certified-proof requirement (FSL FR-1052), a guarantee or
  composition item that would be `proved` with `certification` `uncertified`
  or `trusted` settles `inconclusive`, cause
  `proof-not-certified{certification}`, with no `certification` and no
  `conclusion`. A planner result has no proof `basis` object, so the cause
  carries none.
- `conditional_on` (a composition item) — present exactly when the item's
  `discharge` lists at least one environment record, whatever its `value`:
  the same `{name, digest}` entries, in the same order. It states beside the
  verdict that the verdict holds only under those environment records
  (FR-489 "Certification of the composition").
- `slots` — every slot's outcome, with its certification and extent.
- `conclusion` (a proved guarantee item) — FR-488's conclusion record: the
  relation (`package`, `relation` node id) and the implementation sources it
  binds (every `RustPath` of the relation and the declaration), `clause`
  and `F_P`, every slot's outcome, the environment records used as
  assumptions, the extent (`unbounded`, or each bounded premise's bound) and
  each premise's certification.
- `discharge` (a composition item) — FR-489's premise discharge record,
  `{rule, run, order, fairness, environment, discharges}`, and for a
  profiled cycle also `composition_profile` and `iterations` (below):
  - `rule` — `assume-guarantee`;
  - `run` — `{digest}`, the content digest of the canonical RFC 8785 bytes
    of this settlement request, or on a native analyze route of the analyze
    request; it binds the premises to one run and does not replace request
    equality as the result's identity;
  - `order` — the `component-guarantee` slot indices in the topological
    order rule AG-1 discharged them in;
  - `fairness` — the conclusion fairness (FR-176): every `supplies`
    constraint and every environment scheduling constraint, each in FR-490's
    scheduling shape `{kind, granularity, context, operation}`, in the
    declaration's canonical order;
  - `environment` — one `{name, digest}` per environment record used as an
    assumption: its name and the content digest of the canonical RFC 8785
    bytes of the record;
  - `discharges` — one entry per slot in slot order with `slot`, `role`,
    `by`, `subject`, `relation`, `certification`, `extent` and `bounds`;
    on a `component-guarantee` entry also `assumptions` (the slot key's
    `assumptions`), `assumptions_used` (the used set, FR-176 "Filling a slot
    by weakening"), `premise` `{request_index, key}` (the premise result's
    FR-331 `request_index` and the slot key), `documents` (the
    `{reference, digest}` entries of the premise subject's snapshots and
    universes) and `certificate` (the content digest of the premise
    certificate's bytes, or `null` when it carries none); on a `rely` or
    `liveness-dependency` entry discharged by a peer, `by` names the peer's
    own `component-guarantee` slot as `slot` and, on this request's route,
    also the selected pool index as `guarantee`; a native analyze route has
    no pool and writes `slot` only.

  The FR-331 result entry has no member that carries this record, and none
  is added: an FR-331 `composition` result entry carries the value, cause,
  certification and counterexample only. The discharge record travels as
  this planner result's `discharge` member, and on an analyze route beside
  the composition item's FR-331 terminal record in the outcome document.
  For a cyclic `assume-guarantee` item under the powerset profile it also
  carries `composition_profile`, the exact selected `DefinitionRef`, and
  `iterations`, an array of SCC groups `{scc, kind, component_guarantees,
  rounds}` as defined in "SCC-ordered component evaluation". `scc` is the
  zero-based group marker in deterministic dependency-first order, including
  acyclic singleton groups. `kind` identifies a cyclic group versus an acyclic
  singleton. `component_guarantees`
  identifies the SCC by its exact, strictly ascending component-guarantee
  slot indices. Each `rounds` entry is `{round, assumptions, results}`;
  `round` is local to the SCC group, beginning at 0. `assumptions` is the
  strictly ascending vector of only this SCC's component-guarantee slots
  proved before that round, and is empty in round 0. `results` has exactly one
  entry per slot in `component_guarantees` order; each entry is
  `{scc, slot, request, result}`, repeating the group marker and identifying
  that slot explicitly. `request` and `result` are the exact FR-492 premise
  result. The result request's key
  retains the exact source-derived peer indices already proved outside the
  current SCC (including predecessor SCCs) and the authorized current-SCC
  peer subset from this round. The checker
  derives each next set from the checked results; no supplied set or summary
  is authoritative. An iteration group or round that omits, duplicates,
  reorders or changes a member is refused `invalid_runtime_input`/
  `invalid-value` at the first differing entry. Acyclic singleton groups have
  exactly one round and retain their complete source-derived keys. A successful
  result has one group per SCC, ending each cyclic group at equality; a
  terminal result stops the group sequence at that SCC as specified above.
  If a fixed-point round settles the composition `refuted`, the exact result
  entry is `refuted` and retains its FR-331 `counterexamples` value; this is
  the decisive counterexample evidence for the composition result. `mismatch`
  remains absent for this form of refutation. The planner does not invent a
  new result family or summarize the counterexample.

**Decision order.** For a composition item, the cycle answer ("Slot outcome")
runs first, then the scope answer of FR-176 "Scope", then "Interface
mismatch".
For a cyclic `assume-guarantee` item with the selected powerset profile, the
planner next validates and evaluates the ordered SCC record using the
precedence above. A valid refutation under its exact assumptions from the
preceding groups or round whose counterexample is real settles `refuted` with
the checked counterexample. In a cyclic round, such a refutation wins over
other valid outcomes, with the lowest such slot supplying the counterexample; without a refutation, the first
`unsupported` or `incomplete` member by slot index supplies the typed outcome
and cause. A stable full set settles `proved`; a stable proper subset settles
`unsupported`, even when its valid round results were inconclusive or absent.
Neither stable-set outcome overrides a refusal, refutation, unsupported
provider result, incomplete result or cancellation. An acyclic singleton
proceeds only when its result is `proved`; typed unsupported/incomplete or
cancellation is preserved, a real refutation settles `refuted`, and any other
non-proved result settles `inconclusive`/`premise-unproved` at that slot. Each terminal outcome stops
later SCC groups. For a non-cyclic composition, or a cycle that cannot use the
profile, a `component-guarantee` slot whose valid `refuted` result has a
real counterexample decides first, the lowest such slot supplying the
counterexample, and the item settles `refuted`/`decisive-counterexample`.
Otherwise the item's outcome is decided by the first slot, in slot order,
whose outcome is not `proved` or `supplied`: `unsupported` preserves its
cause; `incomplete` preserves its cause; any other outcome (`refuted` with a
counterexample that is not real,
`inconclusive`, `tested`, `measured`, `declined`, `failed`, `absent` or
`assumption`) settles `inconclusive`, `premise-unproved` naming that slot.
Only when every needed slot is `proved` or `supplied` is the ordinary item
`proved`. A `tested` premise, a finite trace, is never `proved` (FR-488-AC-11).

### Interface mismatch

FR-348-AC-2 stands for a composition item: a **declared** interface that is
weaker than or absent from what a premise needs refutes the composition,
naming the component and the interface. This is one way a planner result is
`refuted`. It is decided from the declaration alone, never from a result
the request supplies, in **one order**, reason-major: first every `absent`
mismatch, over the item's `rely` and `liveness-dependency` slots in ascending
slot order; and only when there is none, every `weaker` mismatch over the same
slots in ascending slot order. The first mismatch found in that order settles
the item, so an `absent` slot is reported even when a lower-numbered slot is
`weaker`:

1. **Absent.** The slot names a peer `D::H` (FR-491 `rely` or `depends`), and no
   `component-guarantee` slot of the item is over `D`'s subject at `H`'s clause:
   `D` declares no guarantee `H`.
2. **Weaker.** A `component-guarantee` slot is over `D`'s subject at `H`'s
   clause, but the peer's declared guarantee is conditional on a fairness
   constraint (a `fairness` slot FR-491 derives from that guarantee's
   resolved fairness set) that no constraint of the conclusion fairness (a
   `supplies` constraint or an environment scheduling constraint) implies
   under FR-380 "Fairness implication" with the restriction of FR-176
   "Fairness": FR-489's "Implication" cannot hold for it, whatever result is
   supplied.

The refutation names the peer component `D` and the interface, `H`'s clause
node, and carries them, the slot index and `reason` `absent` or `weaker` as its
`mismatch` member in the planner result, and as the FR-331 `interface-mismatch`
counterexample when the item is answered on the wire. It has no certification and no
conclusion record; its `slots` member is the complete slot outcome list of "Slot outcome", in slot order, which the mismatch does not shorten or reorder.

It is **not** a premise whose proof did not settle. A premise whose declared
interface exists and is not weaker, but whose own result is absent, `tested`,
`inconclusive`, `unsupported`, `incomplete`, or of a supplied guarantee that is
over another subject, of another kind, of another clause or not `proved`
(FR-489 "Discharge"), is not an interface mismatch: it keeps its slot outcome
and the item settles by "Decision order" `premise-unproved` or the slot's own
`unsupported`/`incomplete`. A provider's `proved` answer the request's own
settlements do not confirm is neither: it is FR-331's
`provider-answer-unconfirmed`. No other relation, such as one clause being
stronger than another, is decided here, and this section relaxes none of
admission, replay, certification, trust, extent or limits.

`premise-unproved` and `transfer-not-preserving` here are the FR-331
closed causes, written only by the planner: a provider's result entry never
carries them (FR-331 "Result entries").

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-492-AC-1 | A request whose slots equal the derived slots and each filled with a matching proved premise result settles the item `proved`, `decisive-witness`, with every slot outcome, and for a guarantee item the conclusion record. | Test (TC-986) |
| FR-492-AC-2 | A request with a slot removed, reordered or relabelled, and one whose `package` differs from the checked package, each refuse `invalid_runtime_input`/`invalid-value` at the member. | Test (TC-986) |
| FR-492-AC-3 | A slot list or slot result carried as a Boolean success flag refuses `invalid_runtime_input`/`wrong-value-kind` at the member. | Test (TC-986) |
| FR-492-AC-4 | A filled item-backed slot with no result, and a listed environment slot with no record, refuse `invalid_runtime_input`/`invalid-value` at the slot; an unfilled slot settles `absent` and the item `inconclusive`, `premise-unproved` naming it with `result` `absent`. | Test (TC-986) |
| FR-492-AC-5 | A premise result whose request item's slot key differs from the slot's (one over another relation revision, a model claim without `stutter_closure` or under another fairness set, and a frame result in a transition-simulation slot) refuses `invalid_runtime_input`/`invalid-value` at `/slots/<i>/result`; a result entry FR-331's reader refuses keeps that refusal at the slot. | Test (TC-986) |
| FR-492-AC-6 | With slot results `unsupported`, `incomplete` and `inconclusive` seeded one per run, the item settles `unsupported`, `incomplete` and `inconclusive`/`premise-unproved` respectively, each naming its slot; with two non-proved slots the earlier slot decides. | Test (TC-986) |
| FR-492-AC-7 | A slot result `tested` settles the item `inconclusive`, `premise-unproved` naming the slot; no planner result is `refuted` for it. | Test (TC-986) |
| FR-492-AC-8 | A proved item whose premises include one `trusted` plugin result is `proved` with certification `trusted`; with only `certified` entries read from the request it is `uncertified`, never `certified`. | Test (TC-986) |
| FR-492-AC-11 | A guarantee item whose clause nests an interval operator under an unbounded one, and one whose clause uses previous, each settle `inconclusive`, `transfer-not-preserving{reason: fragment}` naming the operator, with every slot proved. | Test (TC-986) |
| FR-492-AC-12 | A model-claim result naming an assumption no environment record supplies settles the item `inconclusive`, `premise-unproved` naming the model-claim slot; a `rely` slot whose only discharger is an environment record settles `premise-unproved` with `result` `assumption`. | Test (TC-986) |
| FR-492-AC-9 | A `max_steps` budget smaller than the slot count settles the item `incomplete` with `limit-reached` naming `max_steps`, the configured value and `planner.max_steps`. | Test (TC-986) |
| FR-492-AC-10 | A provider result entry carrying `premise-unproved`, `transfer-not-preserving` or `provider-answer-unconfirmed` is refused by FR-331's reader (`unknown-cause`), so no premise result carries a planner-only or core-guard cause from a provider. | Test (TC-986) |
| FR-492-AC-13 | A composition with an `absent` mismatch at slot 4 and a `weaker` mismatch at slot 3 settles `refuted`, `decisive-counterexample`, `mismatch` naming the slot 4 peer component, its clause node, the slot and `reason` `absent`; with only the `weaker` slot it names that slot with `reason` `weaker`; with two `absent` slots, the lower slot. The `slots` member lists every slot outcome in slot order. | Test (TC-986) |
| FR-492-AC-14 | A composition whose peer interface is declared and not weaker, with the peer guarantee's result absent, `tested`, `inconclusive` or over another subject, or supplied by a stronger but different clause, settles `inconclusive`, `premise-unproved` and never `refuted`; no other planner item kind is ever `refuted`. | Test (TC-986) |
| FR-492-AC-15 | A selected-profile composition with two cyclic SCCs, the second depending on the first, and one downstream acyclic guarantee writes one group per SCC in dependency-first order; the acyclic guarantee is a singleton group. Each group marker, kind, slot vector and local round sequence is exact. A cyclic round records only its SCC-local prior proved set, while every component request key retains the exact already-proved predecessor-SCC peer indices; the acyclic singleton uses its complete source-derived key in its sole round. For independent SCCs, the lexicographic slot-vector tie-break gives deterministic group markers and order regardless of guarantee-pool order. | Test (TC-986) |
| FR-492-AC-16 | In a profiled composition, all member evidence in a cyclic round is validated before settlement; any valid refutation whose counterexample is real wins over other valid outcomes and the lowest such slot supplies the counterexample, while a refutation whose counterexample is not real adds no guarantee. Without a refutation, the first `unsupported` or `incomplete` member by slot index supplies its typed outcome and cause, including a cancellation cause; planner cancellation preserves its typed incomplete outcome and cause. A non-proved acyclic singleton preserves `unsupported`, `incomplete` or planner cancellation, settles `refuted` for a real refutation, and otherwise settles `inconclusive`/`premise-unproved` at its slot; each terminal outcome stops later SCC groups. | Test (TC-986) |
| FR-492-AC-17 | Over a selected `SysAGRely` invocation with nonempty initial-state and universe references, the component slots retain their original package, clause occurrence, complete subjects and source-authorized assumptions `[[],[0]]`; matching complete premise pairs settle three proved slots and discharge rely slot 2 from guarantee pool 0 using the retained bound declaration. Removing slot 1's assumption refuses `invalid_runtime_input`/`invalid-value` at `/slots/1`; changing only its embedded pair's subject refuses at `/slots/1/result`. | Test |
| FR-492-AC-18 | Component slot identities carry `component_package` and `assumptions` separately from the closed FR-331 temporal subject. Foreign component packages, same-named foreign clause occurrences and unauthorized peer sets refuse before settlement; source and admitted-package routes preserve the same original identities and discharge links. | Test |
| FR-492-AC-19 | Contextual settlement inherits the original operation's effective profile/override certification policy and shares its already-spent native accounting owner through binding, admission and settlement. An exhausted or unpaid original owner is not replenished; missing authority refuses. Independent planner limits keep their explicit-request precedence, and admission and settlement use one planner budget. | Test |
| FR-492-AC-20 | Every inner `filament.planner-result/v1` retains the complete `filament.planner-settlement/v1` request that produced it. A consumer reuses it only when that request equals the current request and the result's discharge record matches the retained request; a changed request marks the answer invalidated without assigning an FR-360 outcome. | Test |
| FR-492-AC-21 | With the original request unchanged, replacing a result discharge's `by.guarantee` index with another in-range pool index, including a valid result for the same subject, is rejected at that result member without re-settling; the original discharge is accepted. | Test |
| FR-492-AC-22 | A changed premise pair, pool entry, discharge selection or effective limit makes the prior result stale and invalidated, never `refuted` or `unsupported`; a same-request checked counterexample remains `refuted`, and a same-request missing capability remains `unsupported`. | Test |
| FR-492-AC-23 | A composition request whose `component-guarantee` slot key has `assumptions` `[0]` and whose `proved` premise result carries no `assumptions_used` settles that slot `proved` with used set `[]` in its outcome and discharge entry; the same result carrying `assumptions_used` `[0]` fills it with used set `[0]`; `assumptions_used` `[2]` naming a slot outside the key, `[0, 0]` and `[1, 0]` each refuse `invalid_runtime_input`/`invalid-value` at `/slots/<i>/result/assumptions_used`; a `refuted` or `inconclusive` premise result with no `assumptions_used` never makes the slot `proved`. | Test (TC-2125) |
| FR-492-AC-24 | A composition request with no `documents` member refuses `invalid_runtime_input`/`missing-member`; a `documents` entry with an uppercase or 63-digit `digest`, entries out of order, and a snapshot reference no entry lists each refuse `invalid-value` at the entry or at `/documents`; on a context-bound settlement, a `digest` that differs from the retained bytes' digest refuses at that entry. | Test (TC-2125) |
| FR-492-AC-25 | An acyclic composition whose slot-0 safety guarantee result is `refuted` with a counterexample that replays on the shared subject, and whose slot-1 result is `inconclusive`, settles `refuted`, `decisive-counterexample`, carrying slot 0's counterexample, no `mismatch` and no `cause`; with slot 0 instead a liveness guarantee `eventually holds(c.value = 3)` under no fairness, whose item selects `stutter_closure` (FR-364), refuted by a lasso whose loop is the one-step closure stutter, it settles `inconclusive`, `premise-unproved` naming slot 0 with `result` `refuted`. In a profiled cyclic round whose slot-0 `refuted` lasso does not satisfy a supplied fairness constraint and whose other members are `proved`, the round adds no guarantee and the iteration continues. | Test (TC-2125) |
| FR-492-AC-26 | A `proved` composition planner result carries `discharge` with `rule`, `run.digest` equal to the content digest of the request's canonical RFC 8785 bytes, `order`, `fairness` listing each `supplies` and environment scheduling constraint, `environment`, and per `component-guarantee` entry `assumptions`, `assumptions_used`, `premise`, `documents` and `certificate`; each `rely` entry's `by` names the peer's own slot and the pool index; a pool entry whose premise result differs from the peer slot's result is refused `invalid-value` at the `discharges` entry. Its certification is `uncertified` when every premise is `certified`, and no FR-331 result entry member carries the record. | Test (TC-2125) |
| FR-492-AC-27 | A composition item that has both a cycle and an interface mismatch settles the cycle answer; one outside rule AG-1's scope with an interface mismatch settles the scope answer `unsupported`; one with only an interface mismatch settles `refuted` with the `mismatch`; a peer guarantee conditional on (`weak`, `Op`, `whole`) with only (`weak`, `Op`, `each`) supplied is a `weaker` mismatch, and with an environment scheduling constraint (`weak`, `Op`, `whole`) it is none. | Test (TC-2125) |
| FR-492-AC-28 | A composition request with a filled `environment` slot whose record discharges a fairness premise settles with `discharge.environment` holding that record's name and the content digest of its canonical RFC 8785 bytes, and with a top-level `conditional_on` holding the same entry; the same request with that fairness premise discharged by an equal `supplies` constraint instead, and no environment member, writes no `conditional_on` and has the same `certification`. | Test (TC-2125) |

## Dependencies

- [FR-488](../../functional/ir-proof/FR-488-attach-a-temporal-guarantee-to-implementation-rust.md),
  [FR-489](../../functional/analysis/FR-489-carry-liveness-and-fairness-premises-through-composition.md),
  [FR-490](../../functional/ir-proof/FR-490-spell-and-check-an-implementation-guarantee-declaration.md)
  and [FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md):
  the items, slots and their settlement.
- [FR-331](FR-331-backend-provider-envelope.md): the request item, the
  result entry, their readers and the closed causes.
- [FR-354](../../functional/ir-proof/FR-354-record-proof-trust-basis.md),
  [FR-360](../temporal/FR-360-infinite-trace-result-disposition.md),
  [FR-243](../protocol/FR-243-settlement-basis.md),
  [FR-201](../foundation/FR-201-canonical-identity-domain.md) and
  [FR-272](../foundation/FR-272-typed-diagnostic-cause.md).

## References

- Tickets: Linear QSL-1541, QSL-1542, QSL-2739.
