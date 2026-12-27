---
id: TC-271
title: "Capability kinds, advertised modes and candidate-set negotiation"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-290
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-272
    type: verifies
---

# TC-271: Capability kinds, advertised modes and candidate-set negotiation

## Description

Admit every FR-290 capability kind, refuse every other label, assign each
claim form its kind, and settle requested items from their FR-331 candidate
sets and extents through `negotiate_*`, including tool absence after routing.

## Test Procedure

Hold the twelve FR-290 labels as a test constant. Build registries from fixture
backend descriptors, each with a unique identity, advertising a set of
(kind, mode) pairs. Build
FR-331 envelopes with `capability_vocabulary` `filament.capability-kind/v1` whose
request items carry one required kind, an extent with its #222 classification,
an optional named backend and the registry-computed `candidates`. Execute each
vector through the real local Rust boundary; compare the typed disposition,
FR-331 result, accounting record and catalog code/cause with the criterion.
Repeat every registry vector with the descriptors registered in reversed order.

## Vectors

| Vector | Mutation | Expected disposition |
| --- | --- | --- |
| CK-01 | Request each of the twelve FR-290 labels | Each admits as exactly that member |
| CK-02 | Request no kind, `null`, `""`, `Global-Conformance`, `value validity`, each of `FamilyCheck`, `StateOperation`, `FiniteReplay`, `TemporalProjection`, and a label outside the table | `invalid_capability` with `absent-kind` for the first two and `unknown-kind` for the rest, each retaining the received bytes and the item's request index; no label is mapped to a member |
| CK-03 | Set the FR-331 `capability_vocabulary` to `filament.capability-kind/v2`, to `filament.foreign-kind/v1`, and remove it | `invalid_capability`/`unknown-vocabulary` for the whole envelope; no kind in it is read |
| CK-04 | Register a descriptor advertising the mode `finite`; another advertising the kind `smt-proof`; another with no kind | Each registration refuses as `invalid_capability` with `unknown-mode`, `unknown-kind` and `absent-kind` respectively, each retaining the refused backend identity; other registrations stand. TC-282 covers a repeated identity |
| CK-05 | Derive the required kind of each row of the FR-290 claim-form table other than the two scalar-operation rows, which CK-09 covers: a function-application clause, a clause with a nested `case` expression and function application, an operation precondition, postcondition and invariant, a frame obligation, a contract refinement gate, a finite replay, a finite-trace and an infinite-trace temporal requirement, a protocol refinement, and a claim of each of `global-conformance`, `monitorability`, `local-projection`, `realizability` and `composition` | `value-validity` (twice, one kind each), `operation-contract` (five times), `finite-replay`, `temporal-satisfaction` (twice), `refinement`, then each of the five protocol members |
| CK-06 | Check a non-exhaustive `case` over a union | Refuses as `undefined_expression`/`unproved-exhaustiveness` during admission; no candidate set is computed and no backend is requested |
| CK-07 | Check an exhaustive `case` over a union, and an operation bound by an FR-353 abstraction relation | The exhaustiveness obligation and the abstraction relation request no kind and no backend; the operation's clauses request `operation-contract` only |
| CK-08 | Request a `value-validity` item and a `global-conformance` item together; settle the first `unsupported` and the second `supported`; then attach the complete-global-conformance premise set to a `local-projection` claim as its success evidence | Each item keeps its own disposition and outcome with no promotion or premise transfer; the `local-projection` claim refuses the transferred premise set |
| CK-09 | Derive the claims of `function f using V (x: Int[0, 9]): Integer pure { x + 1 }` and of `function g using V (x: Int[0, 9]): Int[0, 10] pure { convert<Int[0, 10]>(x + 1) }`, whose `convert` is a range narrowing, and of `function h using V (x: Int[0, 9]): Integer pure { (x + 1) * (x + 1) }` | `f` has exactly one claim, `value-validity`, at its `+` occurrence, with result bound `Integer`, the application's own result type; `g` has exactly one claim, `value-validity`, at its `+` occurrence, with result bound `Int[0, 10]`, the narrowing's target range, and the range narrowing has no claim; `h` has exactly three claims, all `value-validity`: two at the two `+` occurrences and one at the `*` occurrence, each with result bound `Integer`, so a per-node count of two fails; all three functions are admitted under FR-146 whatever the claims settle |
| NG-01 | Request `temporal-satisfaction` from a registry with no registrant advertising it | `unsupported` with a warning naming `temporal-satisfaction`; `unsupported_projection`/`unsupported-requested-capability`; no artifact |
| NG-02 | Registrant A advertises (`value-validity`, `bounded`) and B advertises (`value-validity`, `unbounded`); the request names none | `invalid-request` naming both candidates in candidate order, as `invalid_capability`/`ambiguous-backend`, under both registration orders |
| NG-03 | The same registry; the request names one of the two | Candidates hold exactly that backend; its negotiation arm settles the item |
| NG-04 | The request names an unregistered backend; separately, a registered backend with no negotiation arm | `invalid-request` as `invalid_capability`/`unknown-backend`, naming it |
| NG-05 | Unbounded extent with an `integer` and a `collection` domain, so a finite bound is available; the one candidate advertises (`value-validity`, `bounded`) only, with `domains` [`collection`, `integer`] | Every boundable kind is advertised, so the domain-kind check passes; `requires-bound`; no artifact (FR-290-AC-6, FR-290-AC-13) |
| NG-06 | Unbounded extent with an `integer` and a `quantity` domain, so no finite bound is available; the one candidate advertises (`value-validity`, `bounded`) only, with `domains` [`integer`] | Every boundable kind is advertised and `quantity` is not compared, so the domain-kind check passes; `unsupported` warned, `unsupported_projection`/`unbounded-extent` naming the kind, candidate and advertised modes; never `unsupported-requested-capability` (FR-290-AC-6, FR-290-AC-13) |
| NG-07 | Unbounded extent; the one candidate advertises (`value-validity`, `unbounded`) | The candidate's negotiation arm settles the item; never `requires-bound` |
| NG-08 | Remove `candidates` from one FR-331 request item | The request refuses before consumption |
| NG-09 | Two requests identical except for one item's `candidates` | Different request identities; candidates serialize ordered by identity under both registration orders |
| NG-10 | Bounded extent; the one candidate advertises (`value-validity`, `bounded`) | The candidate's negotiation arm settles the item |
| NG-11 | Bounded extent; the one candidate advertises (`value-validity`, `unbounded`) only | The candidate's negotiation arm settles the item |
| NG-12 | The request names a registered backend that does not advertise the item's kind, while another registrant does | Candidates are empty; `unsupported` with a warning naming the kind and the named backend; the other registrant is not run |
| NG-13 | Add to `candidates` a backend absent from the manifest; separately, one that does not advertise the kind; separately, a second backend beside the named one | `invalid-request` as `invalid_capability`/`inconsistent-candidates`, naming each offending candidate |
| NG-14 | Remove the extent classification from one request item | That item settles `invalid-request` as `invalid_capability`/`absent-extent`; the other items settle independently |
| NG-15 | The one candidate's negotiation arm does not discharge the item's obligation form | `unsupported` warned, `unsupported_projection`/`unsupported-requested-capability` naming the obligation form; no artifact |
| NG-16 | Bounded extent whose `bounds` hold kinds `integer` and `collection`; the one candidate advertises (`value-validity`, `bounded`) with `domains` [`integer`] | `unsupported` warned, `unsupported_projection`/`unsupported-requested-capability` naming `collection` and the candidate; the mode table is not reached; no artifact (FR-290-AC-13) |
| NG-17 | NG-16 with `domains` [`collection`, `integer`]; separately, a bounded extent with empty `bounds` and `domains` [`recursive`] | Both pass the domain-kind check and the candidate's negotiation arm settles each item (FR-290-AC-13) |
| NG-18 | Unbounded extent with a `population` domain and a finite bound available; the one candidate advertises (`value-validity`, `bounded`) only, with `domains` [`integer`]; separately, the same extent with a `quantity` domain added, so no finite bound is available | Both settle `unsupported` warned, `unsupported-requested-capability` naming `population`, neither `requires-bound` nor `unbounded-extent` (FR-290-AC-13) |
| NG-19 | NG-18 with the candidate also advertising (`value-validity`, `unbounded`) | The domain kinds are not compared; the advertised-mode table settles the item through the candidate's arm (FR-290-AC-13) |
| NG-20 | Register a descriptor advertising a `bounded` mode with no `domains`; others advertising a `bounded` mode with `domains` [], [`quantity`], [`size`], [`integer`, `integer`]; others advertising only `unbounded` modes with `domains` [], [`quantity`], [`size`], [`integer`, `integer`]; and one advertising only `unbounded` modes with no `domains` | Every registration but the last refuses as `invalid_capability`/`invalid-domains`, keyed by backend identity; the unbounded-only registration with no `domains` is admitted and is a candidate for its kind; other registrations stand (FR-290-AC-13) |
| NG-21 | A request of two items on one operation-precondition claim (a `state`/`state_clause` node, family `state-model`): item 0 `operation-contract`, item 1 `finite-replay`. One registrant advertises each kind in both modes. Repeat item 1 with a bounded extent, with no extent classification, with `candidates` naming the `finite-replay` registrant, and with an inconsistent `candidates` | Item 1 settles `invalid-request` as `invalid_capability`/`inapplicable-kind` with `detail` `{request_index: "1", capability: "finite-replay", family: "state-model"}` in every repetition, never `absent-extent` or a candidate-table cause. Its disposition is its terminal record (`settled_by` `disposition`), with no result entry, artifact or counterexample. Item 1 stays at request index 1 and the request identity is unchanged. No negotiation arm runs item 1. Item 0 settles through its candidate's arm at request index 0. The declaration's clause is checked as it would be without item 1 (FR-290-AC-17, FR-272-AC-27) |
| NG-22 | NG-21's item 1 with kind `FiniteReplay`, and separately with no kind | `invalid_capability`/`unknown-kind` and `absent-kind` respectively, never `inapplicable-kind` (FR-290-AC-17) |
| NG-23 | For every claim-form row of FR-290 whose family is not "none", build its request item with that row's kind, and check the family read from the item: `value`: a Boolean clause (`expression`, role `claim`), a `case` clause, and each scalar operation application of CK-09's `h` (an `expression` occurrence in a `function` body). `state-model`: an operation precondition, postcondition and invariant (`state`/`state_clause`), and a frame obligation (`state`/`operation_anchor`). `temporal-trace`: a finite-trace and an infinite-trace temporal requirement, a temporal claim over a timed subject and a hybrid-model claim (`temporal`/`temporal_clause`); a `possible`, an `always possible` and a `unique path` claim (`claim`/`state_graph`); a `hyper` clause (`claim`/`hyperproperty`); the derived `time-lock-freedom` item; the derived `deadlock-freedom` item over a model subject and over a protocol subject; and the derived `race-freedom` item over a protocol subject. The protocol-subject derived items are anchored on a `protocol`/`protocol_clause` node. `relation-claim`: one `relation` clause with an implementation binding (`claim`/`step_relation`), whose model claim is requested as `temporal-satisfaction` and whose code claim as `operation-contract`; a whole model refinement (`item_kind` `refinement`); each per-step and initial-state obligation of that refinement and a relation-family refinement gate (`relation`/`refinement`, role `generated`). `protocol`: a finite replay against protocol semantics, a protocol refinement, an `assume-guarantee` `composition` item on a `correspondence`/`component_composition` node (requested as `composition`; with no registered composition provider it settles `unsupported`, `unsupported-requested-capability`, FR-348-AC-4, never `inapplicable-kind`; the same declaration through the FR-492 library route carries no FR-331 item) and a claim of each other protocol member. `probabilistic`: a probabilistic claim of each FR-407 form (`claim`/`probabilistic_claim`). `real-time`: a `schedulable` and a `response` claim (`claim`/`schedulability`). | No item settles `inapplicable-kind`. Each item's family is the label it is listed under. The derived items over a protocol subject read `temporal-trace` from their `item_kind`, not `protocol` from their anchor. Both claims of the one `relation` clause apply, so one declaration holds two kinds (FR-290-AC-17, FR-290-AC-18) |
| NG-24 | Two `inapplicable-kind` refusals of `finite-replay` at one request index, one with `family` `state-model` and one with `family` `value` | The two causes compare unequal (FR-272-AC-2, FR-272-AC-27) |
| NG-25 | On an operation-precondition claim (`state-model`), request a `probabilistic-satisfaction` item with no evidence kind; separately with evidence kind `approximate`; separately a `statistical` item naming the sequential method for a mean of a fraction | Each item settles `inapplicable-kind` naming `probabilistic-satisfaction` and `state-model`, never `absent-evidence-kind`, `unknown-evidence-kind` or `not-statistical`, and no sample is drawn (FR-290-AC-17) |
| NG-26 | An `operation-contract` item whose `claim` names a `claim`/`verification_claim` node; separately, a `value-validity` item whose `claim` names an `expression` node with occurrence role `expression` outside any function body; separately, an item whose `claim` names a node absent from the package | Each settles `invalid-request` as `invalid_capability`/`inapplicable-kind` with `detail` `{request_index, capability}` and no `family` member; no negotiation arm runs it (FR-290-AC-17) |
| NG-27 | At a host that admits an external `value-validity` provider solely for unbounded operands (FSL FR-968), register an external provider whose manifest advertises (`value-validity`, `bounded`) only; separately, register the same manifest in the general registry | The host refuses the first `invalid_capability`/`value-validity-not-unbounded` with its backend identity and modes `["bounded"]`, and it does not register; the general registry admits the second, as NG-02 does (FR-272-AC-32) |
| NG-28 | Explicitly select `kani` for a Verus-only universal operation contract. Also omit the backend on eligible finite and inductive controls | The item is refused before dispatch as `unsupported` with `unsupported_projection`/`unsupported-requested-capability`, carrying `backend: kani` and `required_backend: verus`; zero dispatches for the refusal. The controls dispatch once each to Kani and Verus respectively (FR-272-AC-9, FR-833-AC-25) |
| TA-01 | Registry of two registrants of `value-validity`; name one, settle the item `supported` and route it; remove its tool from `PATH` | FR-331 result `unsupported` naming the kind and backend; `unsupported_projection`/`tool-unavailable`; disposition stays `supported`; one terminal accounting record; artifacts emitted before the probe are retained with no verdict; the other registrant never runs |
| TA-03 | TA-01 with the probe erroring, and separately exceeding its limit | As TA-01 |
| TA-04 | The routed backend advertises both modes for the kind; remove its tool | As TA-01; no run under the other mode |
| TA-06 | TA-01's routed item passes the probe; remove the tool before the run completes | FR-331 result `failed` with `unsupported_projection`/`tool-unavailable` naming the kind and backend; disposition stays `supported`; one terminal accounting record; no other candidate or mode runs |
| TA-07 | Withdrawn: it tested the recorded-version comparison of FR-331-AC-38, which is withdrawn. | Withdrawn | FR-331-AC-38 |

## Expected Results

Every positive result matches FR-290 and FR-331. Each refused label, mode,
inapplicable kind, vocabulary, registration or backend returns its exact `invalid_capability`
cause and is never mapped to an FR-290 member. Every item has exactly one
disposition and one terminal accounting record. Registration order never
changes a candidate set, a disposition or request bytes. No `unsupported`,
`requires-bound` or `invalid-request` disposition emits an artifact. Tool
absence is never a hold, a refusal of the language form, a fallback to another
candidate or a downgrade to another mode.
