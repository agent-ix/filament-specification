---
id: FR-331
title: "Backend provider request and result envelope"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/TC-431
    type: verifies
  - target: ix://agent-ix/filament-specification/TC-372
    type: verifies
  - target: ix://agent-ix/filament-specification/interface_013
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-195
    type: references
  - target: ix://agent-ix/filament-specification/FR-191
    type: references
  - target: ix://agent-ix/filament-specification/FR-739
    type: references
  - target: ix://agent-ix/filament-contract-ir/FR-029
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-specification/FR-193
    type: references
  - target: ix://agent-ix/filament-specification/FR-306
    type: references
  - target: ix://agent-ix/filament-specification/FR-201
    type: references
  - target: ix://agent-ix/filament-specification/FR-305
    type: references
  - target: ix://agent-ix/filament-specification/FR-368
    type: references
  - target: ix://agent-ix/filament-specification/FR-425
    type: references
  - target: ix://agent-ix/filament-specification/FR-439
    type: references
  - target: ix://agent-ix/filament-specification/FR-391
    type: references
  - target: ix://agent-ix/filament-specification/FR-392
    type: references
  - target: ix://agent-ix/filament-specification/FR-399
    type: references
  - target: ix://agent-ix/filament-specification/FR-461
    type: references
  - target: ix://agent-ix/filament-specification/FR-409
    type: references
  - target: ix://agent-ix/filament-specification/FR-410
    type: references
  - target: ix://agent-ix/filament-specification/FR-412
    type: references
  - target: ix://agent-ix/filament-specification/FR-413
    type: references
  - target: ix://agent-ix/filament-specification/FR-418
    type: references
  - target: ix://agent-ix/filament-specification/FR-419
    type: references
  - target: ix://agent-ix/filament-specification/FR-382
    type: references
  - target: ix://agent-ix/filament-specification/FR-462
    type: references
  - target: ix://agent-ix/filament-specification/FR-483
    type: references
  - target: ix://agent-ix/filament-specification/FR-833
    type: references
  - target: ix://agent-ix/filament-specification/FR-197
    type: references
  - target: ix://agent-ix/filament-specification/FR-485
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-196
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-204
    type: references
  - target: ix://agent-ix/filament-specification/FR-272
    type: references
  - target: ix://agent-ix/filament-specification/FR-390
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-338
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-314
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-149
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-163
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-120
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-280
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-185
    type: references
  - target: ix://agent-ix/filament-specification/FR-300
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-179
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-169
    type: references
  - target: ix://agent-ix/filament-specification/FR-412
    type: references
  - target: ix://agent-ix/filament-specification/FR-418
    type: references
---

# FR-331: Backend provider request and result envelope

## Description

When a contract package is submitted to a backend provider, the producer SHALL use the immutable BackendProviderEnvelope contract below rather than an untyped map, display string or implementation-local structure.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| contract_version | String | 1..1 |  |
| capability_vocabulary | ProtocolClaimKind | 1..1 |  |
| manifest | JsonObject | 1..* |  |
| request | JsonObject | 1..1 |  |
| temporal | JsonObject | 1..1 |  |
| candidates | JsonObject | 1..1 |  |
| dispositions | JsonObject | 1..* |  |
| artifacts | JsonObject | 0..* |  |
| results | JsonObject | 0..* |  |
| counterexamples | JsonObject | 0..* |  |
| accounting | JsonObject | 0..* |  |

## Field sources

Type and Multiplicity above were derived from the retained text below. Where that text does not state a value, or states a form the table cannot hold, the row is listed here.

| Field | Derivation note |
|---|---|
| contract_version | exactly `filament.backend-provider/v1` |
| manifest | array of backend descriptors, minItems 1; `proposals/backend-provider-v1/schema.json` `Manifest` |
| request | JSON object; `proposals/backend-provider-v1/schema.json` `Request` |
| temporal | JSON object; `proposals/backend-provider-v1/schema.json` `Temporal` |
| candidates | JSON object tagged `set` or `unknown-backend`; `proposals/backend-provider-v1/schema.json` `Candidates` |
| dispositions | array of objects, minItems 1; `proposals/backend-provider-v1/schema.json` `OutcomeStage.dispositions` |
| artifacts | array of objects; `proposals/backend-provider-v1/schema.json` `OutcomeStage.artifacts` |
| results | array of objects; `proposals/backend-provider-v1/schema.json` `OutcomeStage.results` |
| counterexamples | array of objects; `proposals/backend-provider-v1/schema.json` `OutcomeStage.counterexamples` |
| accounting | array of objects; `proposals/backend-provider-v1/schema.json` `OutcomeStage.accounting` |


- `contract_version` — exactly `filament.backend-provider/v1`.
- `capability_vocabulary` — exactly `filament.capability-kind/v1`; it selects the FR-290 vocabulary for every kind in `manifest`, `request` and `results`.
- `manifest` — one backend descriptor per registered backend in the registry snapshot: backend identity, advertised (FR-290 kind, mode) pairs, domains, options, bounds, where the backend declares one its obligation-form set (FR-349), the state-space reductions it applies, a subset of `symmetry`, `partial-order` and `constraint` (FR-382), the state-graph claim forms it decides (`state_graph_forms`, below), and, for `probabilistic-satisfaction`, its advertised evidence kinds (FR-290). A backend that advertises `temporal-satisfaction` also carries its `fairness_kinds` ([FR-368](../../functional/temporal/FR-368-negotiate-temporal-model-check-items.md)). A backend that advertises `temporal-satisfaction` may also carry `state_graph_forms`, a nonempty, duplicate-free subset of `possible`, `always-possible` and `unique-path` (FR-390). Its absence means it decides no state-graph claim form. A descriptor that does not advertise `temporal-satisfaction` carries no `state_graph_forms`. A backend that advertises `temporal-satisfaction` may also carry `memory_models`, the memory models it decides for items over a subject with a weak `parallel`, a nonempty set drawn from `sc`, `tso` and `ra` by the names of the `memory` clause ([FR-439](../../functional/memory/FR-439-bound-replay-and-report-weak-memory-runs.md) routes by it). A descriptor with no `memory_models` advertises `sc` only, so, of the items over a subject with a weak `parallel`, it receives only those resolved to `sc`; a descriptor that does not advertise `temporal-satisfaction` carries none. A backend that advertises `temporal-satisfaction` may also carry `dynamics`, the dynamics it decides, a nonempty set drawn from `discrete` and `hybrid`; a descriptor with no `dynamics` decides `discrete` only, a descriptor whose `dynamics` holds `hybrid` carries both hybrid solver budgets in `bounds`, and negotiation routes by it ([FR-193](../../functional/analysis/FR-193-analyze-continuous-hybrid-models.md) "Routing a hybrid item"). Every descriptor carries `tool` ("Backend tool" below). Backend identities are unique.
- `request` — in the frame form sent to a process provider, the checked package as `package` ("Package bytes" below); in the in-process form ("In-process providers" below), the checked package as a typed value and no `package`; in both forms, the provider deadline `deadline_ms` and the requested items: each item's claim, its proof bounds (the substituted `ProofBound`s of its `extent`, and a temporal item's `subject.proof_bounds`), its `options`, its `requirements` (the hybrid-dynamics requirement of a hybrid item, FR-193 "Routing a hybrid item") and its own limits (`temporal.limits`, `probabilistic.limits`, `hybrid.limits`); there is no request-level `domains` or `limits` member. For each item, its one required FR-290 kind, its extent and #222 extent classification (`bounded` or `unbounded`), the backend the caller names when it names one, its `candidates`, and for a model-check item its `reductions` selection (FR-382); for a `probabilistic-satisfaction` item, its evidence kind (`statistical` or `exact`) and, for `statistical`, its method (`okamoto`, `sprt`, `clopper-pearson` or `regenerative` with `min_cycles`), seed, `max_witnesses`, `workers` (default 1), for a timed subject its grid exponent `q` and `max_sample_steps` (default `2^24`), and `StatisticalLimits{max_samples, max_draws, max_cycle_steps}` ([FR-408](../../functional/analysis/FR-408-settle-probabilistic-claims-statistically.md)), or, for `exact`, `ExactProbLimits` ([FR-411](../../functional/analysis/FR-411-settle-probabilistic-claims-exactly.md)). Every limit has the published default that [FR-461](../../functional/foundation/FR-461-name-the-limit-value-and-setting.md) gives it, and `max_sample_steps` defaults to `2^24`.

An eligible linked-Kani bound-code invariant item may also carry the optional
`state_constraint` selector described below and in FR-196. It is provider
input only on the linked in-process route; a process-provider frame carrying
it is refused by the reader.
- `temporal` (per `temporal-satisfaction` request item over a model subject) — the item's `subject` (initial-state references, universes, proof bounds, and for an item over a protocol subject its `protocol` binding `{protocol, over, roles, capacities}`, FR-520, [FR-425](../../functional/protocol/FR-425-define-protocol-subjects-and-state-keys.md)), `item_kind` (`formula`, `deadlock-freedom`, `time-lock-freedom`, `race-freedom` or `refinement`), on a `refinement` item its `abstract_subject` (`identity`, `initial_states`), resolved `fairness` set, `max_depth` for a bounded search and `limits`, as [FR-368](../../functional/temporal/FR-368-negotiate-temporal-model-check-items.md) states. `limits` also holds `max_clocks` for a timed model ([FR-415](../../functional/temporal/FR-415-declare-clocks-and-timed-models.md)), with the setting name `model_check.max_clocks`; a state with more live clocks than `max_clocks` records `incomplete` with `limit-reached` whose `limit` is `max_clocks`. For a task-automaton item, `limits` also holds `max_check_work`, the work limit of the FR-418 task-product certificate checker, with the setting name `zone_check.max_check_work` (FR-461); a checker that exhausts it records `incomplete` with `limit-reached` whose `limit` is `max_check_work`. For a state-graph, hyper or step-relation item, `limits` also holds `max_walk_steps` (the step count of one witness-sampling walk; [FR-392](../../functional/analysis/FR-392-sample-possible-witnesses.md)), `max_witness_set` and `max_relation_tuples` ([FR-399](../../functional/analysis/FR-399-settle-hyperproperty-results.md)), with the setting names `model_check.max_walk_steps`, `model_check.max_witness_set` and `model_check.max_relation_tuples` that [FR-461](../../functional/foundation/FR-461-name-the-limit-value-and-setting.md) gives them; the routed provider publishes each default, which applies when the request sets none. `temporal` also holds the sampling settings `witness_samples` and `seed`, which are method parameters with provider-published defaults.
- On a `global-conformance` item that performs an FR-126 exact state-key
  search over its protocol, `temporal` carries the subject's initial-state
  references, universes and proof bounds plus `subject.protocol`, an empty
  `fairness` set, `item_kind` (`formula` for behaviour conformance or
  `deadlock-freedom` for the derived check) and optional `limits`.
  The provider request carries the resolved `ProtocolSelection` even when
  neither search option is present. Only when a global-conformance caller
  leaves instance selection implicit does the provider binding use an
  absent or null `over` to select all instances. An explicit FR-520 protocol
  selection requires an `over` reference to one object under FR-425. The
  writer preserves that reference and the supplied `roles` and `capacities`.
  The reader checks the binding against the selected declaration and
  the dispatched search.
- Otherwise a `global-conformance` item omits `temporal` or carries only
  `temporal.limits` with one or more FR-059 compensation limits. Its six possible members
  are `max_compensation_definitions`, `max_compensation_registrations`,
  `max_compensation_order_nodes`, `max_compensation_order_edges`,
  `max_compensation_attempts` and `max_compensation_identity_bytes`, each
  a `PositiveCount` with scope, default and setting defined by FR-059.

An item MAY carry `fingerprint: {bits, seed}` and/or
`spill_memory_ceiling_bytes` only when it requests an FR-126 exact state-key
search. The eligible items are a `temporal-satisfaction` item routed to
that search, an `operation-contract` item whose claim is an `invariant`
state-model claim routed to EN-1, or a `global-conformance` item running the protocol search
above. A recording assessment or compensation-only request admits neither
option, even if it names a protocol. The reader SHALL refuse either option
before dispatch when the resolved item runs no such search.

`fingerprint.bits` is exactly 64 or 128. `fingerprint.seed`
is the caller-supplied, uniformly sampled 32-byte key encoded as 64 lowercase
hexadecimal characters. The two fingerprint fields are one object and are
absent together to select exact keys. Both options are part of request
identity. `spill_memory_ceiling_bytes` is a positive byte count and is part of
request identity. The provider SHALL honor a supplied ceiling for the
frontier and seen set, or refuse the item before dispatch; it SHALL NOT drop
the option when routing to a provider that cannot honor it. A caller MAY use
the spill ceiling with exact or fingerprint search. Neither option is valid
on ordinary `operation-contract` checks handled by the contract checker.

When a positive ceiling is reached and the run cannot continue after spilling,
the item settles `incomplete` with `limit-reached{limit, value, setting}`:
`limit` `spill_memory_bytes`, `value` the selected ceiling in bytes, and
`setting` `model_check.spill_memory_ceiling_bytes`. A malformed or zero ceiling
is refused before search as an invalid request. A spill-store I/O failure
settles `failed` with `spill-storage-failed{store, operation, category,
segment?}`. `store` is `frontier` or `seen-set`; `operation` is `create`,
`read`, `write`, `flush`, `verify`, `close` or `remove`; `category` is
`permission-denied`, `no-space`, `invalid-data` or `other`. `segment`, when
present, is the zero-based segment number as a canonical unsigned 64-bit
decimal string. The cause carries neither a path nor platform-specific error
text. For all three eligible item kinds, the reader SHALL match the result
and accounting to the originating request by item index, kind and selected
route. Both spill causes require a supplied ceiling, and a ceiling stop's
value must equal it. The fingerprint collision cause requires the requested
fingerprint and matching accounting. The reader refuses all three causes
on a recording, compensation-only or other non-search result, even when
the result kind alone admits their shape. The result and accounting record remain
the one terminal record for that item.
- `candidates` (per request item) — exactly one of: the set of candidate backend identities that the `filament-spec-language` registry computes under FR-290's candidate-set rule, ordered bytewise by identity; or the unknown-backend mark carrying the unregistered backend identity that the request named.
- `dispositions` — supported, requires-bound, unsupported or invalid-request per item.
- `artifacts` — immutable generated bytes with kind, identity and source map.
- `results` — proved, refuted, computed, tested, measured, inconclusive, unsupported, declined, incomplete or failed per item. `measured` is recorded only for a completed statistical run and carries the [FR-409](../protocol/FR-409-measured-decision.md) decision and the [FR-410](FR-410-statistical-verdict.md) `StatisticalVerdict`, with no truth and no settlement basis; it is never `proved`. An `exact-value` proof may write its [FR-412](FR-412-probability-certificate.md) certificate when `options.exact_probability_evidence` selects a profile. Independent checking is selected only by `options.exact_probability_check`, consumes the supplied `probabilistic.certificate`, and records its receipt separately from output writing. An accepted check makes a `proved` result `certified`; a computed refutation may carry its accepted receipt without certification. Omitting checking leaves a proof `uncertified` whether or not a certificate is written. A mathematical `value-bounds` interval may omit output documents whenever document writing is not selected, whether or not checking is selected. When written, a complete interval carries a correctly paired lower/upper FR-412 certificate pair and a partial lower interval carries only its lower certificate; an accepted selected interval check can certify a partial lower proved result without output documents; a complete certified interval requires its emitted lower/upper pair until request-side pair checking is specified. `zone-certified` carries an [FR-418](FR-418-zone-certificate.md) certificate, `closed-form{analysis}` carries its recomputed evidence ([FR-419](../../functional/analysis/FR-419-analyze-task-set-schedulability.md)), and each settles only after its certificate or evidence is checked; or `bounded-solver{method, horizon, jumps, exhaustive}` or `inductive-solver{method}` ([FR-193](../../functional/analysis/FR-193-analyze-continuous-hybrid-models.md)), a solver's own result with neither, which its entry labels `uncertified` and whose record is `certified` only once the reader accepts its [FR-652](../../functional/analysis/FR-652-check-hybrid-enclosure-and-witness-certificates.md) certificate ("Certification" below). A linked Verus proof carries the `verus` basis from "Wire spellings of result causes and proof bases". Every `proved` result also carries exactly one `certification`, which says who stands behind the proof ("Certification" below). `unsupported` is recorded for a supported, routed item whose tool probe finds the tool missing, finds a version rejected by "Backend tool", errors or exceeds its probe limit, naming the capability kind and the backend; and, separately, for a supported item whose Kani run ends `Unavailable` (the solver or backend is absent after negotiation), naming the capability kind, the backend and the absent solver or backend identity. `declined` is recorded for a supported item whose Kani run ends `Refused`, `InvalidInput` or `IncompleteInput`, and names the typed refusal cause (FSL ADR-013 O-16 refusal category, QC-9); it keeps the item's `supported` disposition and is the item's one terminal accounting record, the same as a tool-absence `unsupported` result. A Kani proof run whose obligation has zero SUCCESS checks retains an `Inconclusive` Kani outcome and records `inconclusive` with a typed vacuity cause, never `proved`; this adds no result value (FSL ADR-013 FND-005, O-16 proof column). An item routed to a process provider over a checked package that `package` refuses to emit settles `unsupported` with a diagnostic ("In-process providers"). A hybrid item whose provider's method does not decide a construct of the model is recorded `unsupported` with the diagnostic `unsupported_construct`/`expression-form`, whose `detail.locus` is that construct's `Locus`, as [FR-193](../../functional/analysis/FR-193-analyze-continuous-hybrid-models.md) "Solver result on the wire" states; it carries no `cause`.
- For an exact probabilistic request, `probabilistic.certificate` is an optional supplied input consumed only by an explicitly selected `options.exact_probability_check`. The output `certificate` is present only when `options.exact_probability_evidence` selects writing. `certificate_check` is present only when checking was selected and carries the supplied identity, checker profile, and either `accepted` or the typed rejection; it is separate from the emitted certificate. The evidence and check selectors may select different profiles. An accepted check records `certified` only on a `proved` result; a computed `refuted` result may retain its accepted receipt without certification. Writing without checking records an uncertified proof.
- `measured` sampled witnesses record each step's `draws` in the consumption order of the sampler definition's "Choices within a step" (over a timed subject every racing identity's delay draw, the losers included, each with its choice index), its `rewards`, and, when the basis has a `grid`, the run's `end` (FR-410 "Sampled witness"); a reader replays from those records and re-derives each draw at its recorded choice index from the recorded seed, trace index, step and `q` (FR-410; the sampler definition `proposals/filament-v1/definitions/simulation-sampler.md` and FR-420), never running the sampler and never trusting a recorded value.
- `counterexamples` — canonical assignments/traces and the protocol-analysis bodies defined under "Protocol-analysis counterexample body" (an `operation-contract` refutation carries a `contract-counterexample`, FR-485) plus originating run identity. A hybrid refutation carries an FR-193 `HybridCounterexample` (`type` `hybrid-counterexample`, `kind` `formula` or an `undefined-evaluation` envelope whose `where` carries exactly `position`, `time` and `locus`, and its `HybridTrace`, every exact number in the `Rational` object form), recorded only once exact replay reproduces it (FR-193 "Trace replay"); a hybrid solver's inconclusive trace is not a counterexample but the `trace` member of the item's `solver-inconclusive` cause (FR-193 "Hybrid trace"). A temporal refutation over a model subject or a supplied trace is an [FR-364](../../functional/temporal/FR-364-replay-temporal-counterexamples.md) `TemporalCounterexample`; a timed trace's steps carry their `delay` and a time-lock counterexample carries `kind` `time-lock` and the member `final_delay`, the exact rational delay that reaches the time-locked state (FR-181, [FR-417](../../functional/temporal/FR-417-settle-time-lock-freedom.md)); a probabilistic refutation carries an [FR-413](FR-413-probabilistic-counterexample.md) `ProbabilisticCounterexample`. Each entry names exactly one of: the transcript's `artifacts` entry, whose assignments are its decode and are never separately stored, or the canonical assignments of a counterexample with no transcript; never both (FSL ADR-013 O-25, QC-6).
- `accounting` — exactly one terminal record for every requested item. A temporal item's terminal record carries its [FR-363](../../functional/temporal/FR-363-settle-every-behaviour-temporal-verdicts.md) proof basis and depth or cause, and any [FR-369](../../functional/temporal/FR-369-name-excluding-strong-fairness.md) `fairness.strong-would-exclude` warnings. The result entry of a temporal item decided on a liveness product over a timed subject also carries [FR-416](../../functional/temporal/FR-416-evaluate-timed-temporal-claims.md)'s `non_zeno` member (`not-required`, `assumed`, `checked` or `refuted`), present exactly on the results that requirement names. The terminal record of a state-graph, hyper or step-relation item also states its settlement method ([FR-391](../../functional/analysis/FR-391-settle-state-graph-claims.md), [FR-399](../../functional/analysis/FR-399-settle-hyperproperty-results.md)), its search horizon, and the seed and limits the run used. A fingerprint search carries accounting `{bits, seed, key_inputs}`; a spill-backed search echoes its selected `spill_memory_ceiling_bytes`.

### Certification

Every `proved` result entry carries the member `certification` with exactly
one of three values. A reader tells from it alone whether the proof was
checked, unchecked or taken on trust:

| `certification` | Meaning | Proofs that carry it |
| --- | --- | --- |
| `certified` | The qualified core produced or checked the proof: a core checker accepted its certificate, or the core's own prove path produced it | an accepted certificate or recomputed evidence (`exhaustive` with its closure or component certificate, with or without a state constraint that reached no boundary state ([FR-385](../../functional/analysis/FR-385-report-reduced-verdicts.md)), `reduced` with copy-swap as its only reduction and its product-closure certificate ([FR-403](../../functional/analysis/FR-403-reduce-hyperproperty-state-spaces.md)), `bounded-complete` or `inductive` whose SMT certificate the core verified ([FR-354](../../functional/ir-proof/FR-354-record-proof-trust-basis.md)), `exact-value` with its explicitly selected and accepted FR-412 certificate, `value-bounds` whose valid typed emitted certificate data was admitted or whose selected interval check was accepted, `zone-certified`, `closed-form`, `witnessed`); a `bounded-solver` or `inductive-solver` proof whose FR-652 certificate the reader accepted ([FR-652](../../functional/analysis/FR-652-check-hybrid-enclosure-and-witness-certificates.md)) |
| `uncertified` | A first-party engine or solver outside the core proved it, and no core checker re-checked it | `exact-value` without explicitly selected and accepted FR-412 evidence; `reduced` with a `symmetry` or `partial-order` reduction, and `exhaustive` under a state constraint when the run produced no closure or component certificate ([FR-385](../../functional/analysis/FR-385-report-reduced-verdicts.md)); `bounded-solver` and `inductive-solver` ([FR-193](../../functional/analysis/FR-193-analyze-continuous-hybrid-models.md)) that carries no FR-652 certificate; an SMT proof whose certificate is absent or cannot be verified (FR-354); any proof whose method has no core certificate checker |
| `trusted` | A third-party plugin proved it, and the core runs no check of it | every plugin `proved` result that carries no certificate a core checker accepted ([FR-305](../../functional/tooling/FR-305-load-explicit-rust-plugins.md)) |

Each value settles `proved` unless the request requires certified proofs
(below), and `certification` belongs to `proved` alone.

A Kani proof with basis `bounded-proof` or a Verus proof with basis
`verus` carries `uncertified` unless an independent checker verifies that
proof (FR-354). Neither current route supplies an independent check.

A request MAY require certified proofs (FSL FR-1052). Under that
requirement a proof whose `certification` would be `uncertified` or
`trusted` SHALL settle `inconclusive` with cause
`proof-not-certified{basis, certification}`: `basis` the proof's basis
object and `certification` the value it would have carried. The record
carries no top-level `certification` member. On the current Kani and Verus
routes the retained `bounded-proof` or `verus` basis requires
`uncertified` inside the cause. A retained Verus basis belongs to a
`verus` `operation-contract` entry. Its reader SHALL check the original
linked registration as it would for a top-level Verus basis.

A planner result (FR-492) writes the cause without `basis`, since a
planner result has no proof basis object. The `basis` member is optional
in that variant and required everywhere else. Result and planner cause
records tag the cause kind with `type`. Analyze and run item records tag
it with `kind`. The core writes this cause on the item it
settles; a provider's entry that carries it is refused `invalid_result` /
`unknown-cause` at `/cause/type`. The requirement changes no `certified`
proof and no other result.
A `proved` result of the SMT backend whose Z3 cross-check ran (FR-349) also
carries `cross_check: {tool, verdict}` beside `certification`: `tool` the
cross-check tool's name and `verdict` the result its run alone settles for
the same query, `proved`, `refuted` or `inconclusive`. A `verdict` other than
`proved` records a disagreement over a proof the core certified, which
FR-349 keeps `proved`, `certified`; the cross-check never changes
`certification` (FR-354). No other result carries `cross_check`. The reader
SHALL refuse before consumption a `cross_check` on any result other than
`proved`; on a `proved` result whose `basis` is not `bounded-complete` or
`inductive`, the SMT backend's proof bases, or whose `certification` is
`trusted`; and a `verdict` other than `proved` on a proof that is not
`certified`, since FR-349 settles that disagreement `inconclusive`. A
disagreement that FR-349 settles `inconclusive` is the cause
`cross-check-disagreement{tool, primary, cross_check}`, `primary` the
primary solver's result and `cross_check` the cross-check's, both result
values. A cross-check that is unconfigured or fails admission at its probe
gives FR-349's `cross-check-absent{tool}` warning. Loss of the executable
after both probes passed is an inconclusive cross-check under FR-349.
A certificate a core checker rejects settles the item `inconclusive` with
cause `certificate-rejected{rule, at}`: `rule` the check rule that failed and
`at` where it failed. This holds for the hybrid certificate checker
([FR-652](../../functional/analysis/FR-652-check-hybrid-enclosure-and-witness-certificates.md),
checked by FSL FR-751) as for every other: a hybrid solver's proof that
carries no certificate stays `proved`, `uncertified` or a plugin's
`trusted`; one whose certificate the reader rejects settles `inconclusive`,
because the solver's own certificate does not support its claim. A hybrid
check that its work limit stops (FR-652 rule `work-limit`) has judged
nothing and settles `incomplete` with the `limit-reached` cause of the work
limit. The provider's entry is unchanged by either; the reader writes the
settlement on its record. A rejected `validated-witness` leaves its trace's
item as FR-193 settles it without the witness. The hybrid `rule` is
FR-652's "Rule names" spelling and `at` the RFC 6901 pointer into the
certificate, rooted at `/certificate` on the analyze path and on a replay
request alike. A result cause carries a proof certificate's rule only (the
"Hybrid certificate pointer" row below): `work-limit` settles `incomplete`,
and a `validated-witness` rule is recorded on the certificate record, never
as a result cause. The hybrid certificate's wire form is `HybridCertificate`:
its `flowpipe` and `validated-witness` steps are `HybridCertificateStep`
objects, and a `flowpipe` jump step also carries `from`, a
`HybridJumpSource` `{dwell, transition}` of two `Count` values naming the
dwell the jump leaves and the position of the transition it takes
(FR-652 "Certificate forms"); the schema checks its shape, and the reader
checks that it names an earlier dwell and a transition of that dwell's
mode.

`rule` is a closed value: the name of the check rule, lower-case words
joined by `-`, so FSL FR-338's `CertificateRule::QueryMismatch` is written
`query-mismatch`. `at` is the locus the checker names, in its one wire form
below. The owning requirement states what each locus means and which rule
each failure takes; this requirement owns the spelling. Each rule is
admitted only at the loci listed with it, and the schema checks the rule,
the locus form and their pairing, so a reader SHALL refuse an unknown rule,
an unknown locus form and a rule at a locus not listed with it before
consumption.

Before consuming a rejection, the reader SHALL bind `request_index` to
the originating request and its admitted checked claim in the request's
package, subject and obligation context. It SHALL resolve the applicable
checker from that claim's classified form and the requested evidence and
method: FSL FR-314 for an SMT certificate; FR-338/339 for EN-1 temporal
closure/components; FR-163 for a hyper product closure; FR-169 for a
state-graph certificate; FR-149 for a refinement simulation certificate;
FR-412 for exact probabilistic evidence; FR-418 for a zone
certificate; and FR-652 for a hybrid certificate. A capability kind or backend label alone does not identify
that checker. The reader SHALL refuse before consumption when the request
binding or checker context is absent, conflicting or ambiguous, or when
the rule and locus are not applicable to the resolved checker and claim
form. This is a reader obligation beyond the global schema union. A
rejection does not carry a successful proof's `basis`, and the reader
SHALL NOT invent one to select a checker.

| Locus | `at` | Meaning owned by | Rules |
| --- | --- | --- | --- |
| Query part | `"unrolling"`, `"base"` or `"step"`; for a refinement certificate's step row `r`, `"step/<r>"`, `r` the zero-based row as a `U64String`, so `"step/3"` is the fourth row and `"step"` alone is an `Inductive` proof's step query | FSL FR-338's `Query { part }`, FSL FR-314; for the step row, `step/<r>` is the spelling FSL FR-338 specifies and FR-468's per-step refinement certificate supplies the row | `query-mismatch`, `shape-mismatch`, `malformed`, `not-refutation` |
| Proof step | `{part, index}`: `part` a query part spelling, `step/<r>` included, and `index` the `U64String` of FSL FR-314's command number, the command's position from 0 in the proof's flattened text order whatever its `:id` | FSL FR-314's `ProofStep { part, index }` | `proof-step-invalid`, `not-refutation` |
| Product state | `{model_state, automaton_state}`: the model state's key and the bytes of the automaton state's canonical key | FSL FR-338's `ProductState`, FSL FR-339 | `initial-missing`, `successor-missing`, `bad-state`, `not-partition`, `backward-edge`, `witness-fails`, `shape-mismatch` |
| Hyper product state | `{states, automaton_state, witness_set}`: each component's `StateKey` in variable order; the automaton key's bytes, absent for an HP-1 member; for HP-3, the witness set's pairs `{states, automaton_state}` in their sorted order | FSL FR-163's `HyperProductState` | `initial-missing`, `successor-missing`, `not-partition`, `backward-edge`, `witness-fails`, `malformed`, `undefined-member`, `violating-member` |
| State | `{key}`, the model state's key: the unpadded base64url spelling of the state's canonical `StateKey` octets (FR-181); under `malformed` the locus is that of a state-graph closure entry whose `key` need not be a valid state key, since FR-169 rejects such an entry at that entry | FSL FR-169's `ModelState`; FR-418 (the initial discrete state). FR-412's complete probabilistic product key is a separate identity, not this model key. | `initial-missing`, `successor-missing`, `bad-state`, `predicate-undefined`, `rank-missing`, `rank-broken`, `order-broken`, `count-broken`, `malformed` (any entry key; every other rule, a valid state key only) |
| State-graph entry | `{entry}`, the `U64String` closure index that names no closure state | FSL FR-169's `Entry { index }` | `malformed` |
| Probabilistic product state | `{product_key}`, the unpadded base64url spelling of the complete canonical FSL FR-196 product-key octets defined below | FR-411, FR-412 | `inequality-fails`, `rank-missing`, `rank-broken`, `threshold-missed` |
| Hyper transition tuple | `{transitions}`: the ordered, nonempty tuple of labelled edges `{pre_state, transition, post_state, result}` defined below | FSL FR-163, FR-179, FR-120 | `undefined-member`, `violating-member` |
| Simulation step | `{position, edge, verdict}`, every member present: `position` a `U64String`; `edge` a `U64String` for `post-differs` and `step-fails` and `null` for `initial-mismatch`, `successors-differ`, `bad-state` and `malformed`; `verdict` the step verdict below for `step-fails` and `null` for every other rule | FSL FR-149's `SimulationStep` | `initial-mismatch`, `successors-differ`, `bad-state`, `malformed`, `post-differs`, `step-fails` |
| Zone node | `{node}`, its position in the certificate's `nodes` | FR-418; FSL FR-245 for `initial-mismatch` | `successor-missing`, `bad-state`, `witness-fails`, `initial-mismatch`, `unreached-node` (FR-418, a task-product node outside the recomputed reachable closure) |
| Zone edge | `{edge}`, its position in the certificate's `edges` | FR-418; FSL FR-245 for `post-differs` | `backward-edge`, `post-differs`, `extra-edge` (FR-418, a task-product edge the recomputation does not produce) |
| Zone edge step | `{edge, verdict}`, both present: `edge` as in a zone edge and `verdict` the step verdict below | FSL FR-245 | `step-fails` |
| Zone component | `{component}`, its component index | FR-418 | `witness-fails` |
| Certificate member | `{member}`, the name of a member of the FR-412 or FR-418 certificate, including FR-725's conditional timed family. Its closed set is `identity`, `node_id`, `model`, `ordinal`, `objective`, `kind`, `values`, `ranking`, `policy`, `components`, `scale`, `bounds`, `nodes`, `edges`, `reasons`, `divergence`, `non_zeno`, `initials`, `admitted`, `refinement`, `refinement_node`, `concrete_package`, `abstract_package`, `positions`, `taken`, `locked`, `start`, `nested`, `task_product`, `abstract_states`, `candidate_blocks`, `automaton`, `bias`, `bound`, `choice`, `clock`, `concrete`, `conditional`, `constraint`, `denominator`, `ef_nodes`, `form`, `gain`, `history`, `horizon`, `lower`, `mode`, `node`, `numerator`, `part`, `post`, `rank`, `reset`, `set`, `state`, `state_graph`, `strict`, `target`, `transition`, `transitions`, `type`, `upper`, `value`, `zero_weight`, `profile`, `optimization`, `fairness`, `predicate_states`, `timed`, `route`, `unit`, `semantics`, `reading`, `projection`, `realization`, `scope`, `anchor`, `anchors` and `zone`: exactly the distinct property names, at any depth, of those certificates and the certificate-owned definitions they reference (`CertificateIdentity`, `DbmBound`, `ComponentReason`, `RefinementPart`, `ProbabilityProductKey`, `LegacyProbabilityCertificate`, `DelayLongRunCertificate`, `DelayLongRunObjective`, `DelayLongRunRealization`, `DelayLongRunAnchor`, `DelayLongRunValueRow`, `DelayLongRunPolicyRow`, `DelayLongRunAction`, `DelayLongRunPostState` and `DelayLongRunRawKey`). The count is derived from that set. FR-412 specifies `conditional`, `mode`, `denominator`, `numerator`, `post` and `reset` in its conditional-certificate forms; FR-725 specifies the new timed objective and realization members; FR-418-AC-17 specifies `state_graph` with `form` and `ef_nodes`. Shared value types (`StateKey`, `TransitionIdentity`, `Rational`, `NodeId` and `Count`) are named by their type and contribute no member names. `task_product` names the fixed-work task-product evidence object; its closed schema validates its internal members. `refinement` names the refinement part, `refinement_node` its node id, and `node` the index member of an `edges` entry; `part` and `horizon` name the optional convex guard part and horizon fragment of that edge. The locus names one member and carries no path; its member order has no meaning. FSL FR-163 also owns `components` for an absent hyper component structure | FR-412, FR-725, FR-418 (including FR-418-AC-17), FSL FR-163 | `malformed`; `non-zeno-mismatch` at `non_zeno` only (FR-418) |
| Hybrid certificate pointer | a string, the RFC 6901 pointer into the certificate, rooted at `/certificate` | FSL FR-751; FR-652 "Rule names" | `box-shape`, `a`, `b`, `c`, `d`, `initial`, `picard`, `successor`, `jump`, `coverage`, `claim` |

For FR-725's `region-corner-envelope/v1`, the certificate-owned definitions
additionally include `ProbabilityConditional`, `RegionCornerCertificate`,
`RegionCornerObjective`, `RegionCornerRealization`, `RegionCornerPolicyRow`,
`RegionCornerAction`, `RegionCornerPostState`, `RegionCornerRawKey`,
`RegionCornerControl`, `RegionCornerGiven` and `RegionCornerDue`.
`ProbabilityFairnessRecord` and the existing Schedule, structural NodeKey,
Identifier, clock-place and action identity values are shared value types;
their internal properties contribute no member names. In particular,
`fairness_kind`, `granularity`, `declaration` and `name` are not newly owned
certificate members merely because General reuses probability fairness.
The General owned definitions use only already-enumerated property names;
the certificate-owned member delta is empty. Qualification SHALL compute
the complete property closure with these owners and compare it to the
unchanged member enum. This preserves the shared-value exclusion of
`ix://agent-ix/filament-contract-ir/FR-070` without requiring a new enum
spelling or dependency revision.

A model or protocol state's key is `{"key": <StateKey>}` in a State locus, as a product
state's `model_state` and as an undefined evaluation's `state_key`, where
`<StateKey>` is the unpadded base64url spelling of the state's canonical
state-key octets. Only a State locus under rule `malformed` may carry a `key`
that is not a valid state key; the reader SHALL refuse such a `key` under any
other rule before consumption. For a protocol subject, the canonical octets
are the full [FR-425](../../functional/protocol/FR-425-define-protocol-subjects-and-state-keys.md#state-and-key)
protocol-state key, including its protocol components, not the underlying
model state alone. This same spelling applies to the initial and post-state
loci of [FR-433](../../functional/protocol/FR-433-replay-protocol-counterexamples.md)
counterexamples. A query part that names a step
row is the text `step/`, then the row's `U64String`; `step/02`, `step/` and a
row after `unrolling` or `base` are not query parts.

A simulation step's `verdict`, and a zone edge step's, is the `check_step` verdict that judges the
relation, an object tagged by `kind` with `U64String` integers:

| `kind` | Members |
| --- | --- |
| `InitialNotAbstract` | `initial`, the concrete initial state's index |
| `StutterChanged` | `position` |
| `NoAbstractMatch` | `position`; `transition`, the concrete transition left without an abstract match |
| `AbstractStepRejected` | `position`; `transition`, the transition identity; `cause`, `{kind: "Precondition", clause}`, `{kind: "Frame", code}` or `{kind: "Postcondition"}` |
| `AbstractClockGuard` | `position`; `operation`, the nonempty mapped abstract operation whose clock guard has no satisfying valuation |
| `AbstractTimeInvariant` | `position`; `model`, the nonempty mapped abstract timed model whose invariant the concrete delay crosses |
| `Undefined` | `position`, the undefined step's post-state position. This step-verdict form is distinct from FR-379's counterexample `{position, row}`. |
| `UndefinedContract` | `position`, the state whose contract conjunction is undefined, or the step's post-state when an abstract guard is undefined |
| `UndefinedEvaluation` | `where`, `{position, state_key, locus}` with `locus` one of `atom`, `activation`, `capture`, `contract`, `terminal`, `constraint`, `invariant`, `protocol`, `mapping` and `claim-predicate`; `cause`, `kernel`, `family` or `insufficient-data` |
| `Undetermined` | `cause`, `MappingUndetermined`, `UndecidedSuccessor` or `ProtocolAssumptionNotEstablished`; `evaluation`, `{outcome: "refused"}` or `{outcome: "incomplete", limit}`, `limit` `evaluation-meter` or the evaluation counter's snake-case name |

A verdict kind outside this table, including the liveness kinds and protocol
terminal kinds that cannot arise from a step check, a `type`-tagged cause, an
unknown member or a JSON-number integer is not a step verdict. `NoAbstractMatch`
always carries the concrete transition; the reader refuses the position-only
form. The timed kinds apply only to timed abstract subjects (FR-740).

For HP-3, the hyper locus's `states` is the universal tuple and may be
`[]` when the admitted claim has no universal variable (ADR-023 HC-2).
The required tuple's absence is invalid; an empty tuple is a present
value. Its `witness_set` is required and retains every actual existential
tuple/automaton-key pair, including the empty set. HP-1 state-member
failures have no automaton key. An HP-1 failure on a labelled transition
tuple SHALL preserve FSL FR-163's complete `HyperTransitionTuple`, not
project it onto `states`. FR-412 state failures SHALL preserve the complete
probabilistic product key in every keyed certificate member and rejection.
For a zero-universal HP-3 claim, every supplied witness tuple has at least
two existential state keys (`n = 0`, `n + m >= 2`, ADR-023 HC-2). When the universal and existential tuple arities, variable bindings or
HP-3 witness set differ from those of the originating checked claim, the
reader SHALL refuse the rejection before consumption; matching this global
shape does not authorize another form.

An HP-1 `HyperTransitionTuple` SHALL carry exactly `transitions`, with one
edge for each execution-variable binding in binding order. Each edge
SHALL carry exactly `pre_state` and `post_state` as the actual model
`StateKey`s, `transition` as the existing ordinary `TransitionIdentity`
(`type: "transition"`, operation, receiver and typed arguments), and
`result` as the actual result in the existing typed canonical value form,
or JSON `null` when the operation has no result. A typed result whose
value is null is not the absent-result marker. FR-120 owns the result or
none, FR-179 owns its retained labelled edges, and FR-163 owns this
rejection identity. The tuple SHALL NOT be sorted independently of the
variable bindings or reduced to the pre-state tuple; missing edge
members, protocol transitions and extra members SHALL be refused. No
automaton key is attached to this HP-1 tuple.

`AutomatonStateKey` SHALL travel as unpadded base64url of exactly FSL
FR-338 / ADR-018 PC-3's RFC 8785 UTF-8 octets of
`["filament.automaton-state-key/v1", context, state]`. When the key's canonical sets, occurrence
paths, past memory, windows or acceptance obligations differ from those the
checked property derives, the reader SHALL refuse the rejection before
consumption. Neither a materialization index nor an opaque residual body is a
substitute.

`ProbabilityProductKey` SHALL travel as unpadded base64url of exactly FSL
FR-196 / ADR-028 PR-4's RFC 8785 UTF-8 octets of
`["filament.probability-product-key/v1", binding, instance, activation, model, monitor, accumulator, pending]`,
with `root` appended as a ninth member exactly when the checked product is a
reset process over multiple canonical initial roots. `root` is the
zero-based index in FR-101 canonical initial-root order. It is omitted for
single-root and no-reset products, whose original eight-member bytes remain
unchanged. The eight base members are required: `binding` is the `over` binding, `instance`
the `on each` object, and `activation` its `"waiting"` or `"active"` phase,
each null where the claim has none. `model` retains the full typed canonical
simulation state (including digital clock, deadline and tail control when
applicable). The remaining members retain their actual
FR-196 closed forms, including activation, the accumulator,
actual units, and the complete scheduled identity and declaration-ordered
drawn vector. Actual None is JSON null in that canonical body, not an
omitted member or an invented empty/default component. A formula monitor
embeds the parsed complete FR-338 array, not its base64url spelling.

The certificate's existing row member name `state` in `values`, `ranking`,
`policy` and each component's `bias` SHALL carry this same
`ProbabilityProductKey`; a rejection uses `{product_key}` to remain
disjoint from the model-only `{key}` State locus. Inside an FR-412 `conditional`
certificate the locus also carries `part`, one of `numerator`,
`denominator`, `post` and `reset`, naming the part whose check failed; a
terminal copy in the reset process keeps its first activating state's key,
so `part` is what tells the two apart. When a decoded
key differs from the canonical re-encoding of the key that the checked claim
and model derive under FSL FR-196 PR-4, or has an absent, extra or
inadmissible component, the reader SHALL refuse the certificate or rejection
before consumption. Equality and sorting use complete decoded unsigned octets,
never the base64url text's order, or a local index.

Base64url only transports these owner-defined bytes and does not create an
identity. Padded/aliased transport, non-JCS bodies, unknown tags,
missing/extra members and contextually invalid components SHALL refuse
before consumption.

A `U64String` is the canonical decimal string of an unsigned 64-bit
integer, `0` to `18446744073709551615`, so RFC 8785 keeps every value
exact.

### Supplied finite population proof

Direct first-party native quantifier evaluation over an admitted supplied
finite trace population
([FR-191](../../functional/analysis/FR-191-analyze-relational-hyperproperties.md),
[FR-739](../../functional/analysis/FR-739-supply-and-read-a-declared-finite-trace-population.md))
SHALL report a closed, completely
decided true prefix with basis `{"type":"exhaustive"}` and certification
`uncertified`. This uses the existing basis and certification values: the
method decides the supplied finite domain, preserving the quantifier prefix
and its valid short-circuit decisions, and has no positive core certificate
checker. The population, evaluated tuples and trace positions SHALL NOT be
reported as Kani SUCCESS checks or as an accepted positive certificate.

This mapping does not apply to explored model graphs or waive their
certificate-check requirement below. Conversely, supplied-population closure
is not explored-graph closure and does not by itself require that graph
certificate. Open populations and needed incomplete evaluations retain their
finite result rules. The certified-proof gate in "Certification" still
converts an otherwise uncertified proof to `proof-not-certified`; it never
upgrades this method to `certified` or `trusted`.

### Wire spellings of result causes and proof bases

Every proof basis and cause below is a closed wire value, spelled exactly as
written: lower-case words joined by `-`. (AD-016's Kani cause
`kani_vacuous_proof` is outside this table and keeps its AD-016 spelling; it
is the one closed cause not spelled with `-`.) Its payload members, in braces, are
named members of the result entry's `basis` or `cause` object ("Result
entries" below). A producer SHALL emit no other spelling,
and a reader SHALL refuse any other spelling of a result cause or proof basis
for these items with `invalid_result`/`unknown-cause`.

| FR-331 result | Closed values |
| --- | --- |
| `proved` (proof basis) | `exact-value{value, reductions}`, `value-bounds{lower, upper, method, reductions}`, with `exploration: "partial"` and an `upper` of `"infinity"` for a `lower` proof on a partial product, and with `method` `backward-induction{precision_bits}` or `interval-iteration{precision_bits, sweeps}`, `zone-certified`, `exhaustive`, `closed-form{analysis}` with `analysis` `fixed-priority`, `edf` or `amc-rtb`, `bounded-solver{method, horizon, jumps, exhaustive}` and `inductive-solver{method}`, each `method` from FR-193's closed method table ("Solver methods") |
| `proved` (Verus proof basis) | `verus{function, tool}` |
| `refuted` (cause) | `undefined-evaluation{where, cause}` |
| `inconclusive` (Verus cause) | `verus-obligation-unproved` |
| `measured` (FR-409 cause) | `undefined-evaluation{where, cause}` for `rejected`; `indifference-region` and `undecided-successor` for `undecided` (the latter also where a sampled exponential delay's interval holds no multiple of the delay grid, FR-420) |
| `inconclusive` (cause) | `certificate-rejected{rule, at}`, `cross-check-disagreement{tool, primary, cross_check}` (FR-349), `replay-parity`, `undecided-successor`, `no-initial-state`, `no-instance`, `sufficient-test-failed`, `solver-inconclusive{trace}`, whose `trace` is the optional FR-193 `HybridTrace`, `insufficient-horizon{horizon, jumps, exhaustive}` (FR-193 "Proof coverage"), `lasso-not-concretized` (a symbolic counterexample with no concrete form: an accepting cycle that does not concretize, FR-416, or a finite `trap` stem that cannot show its final delay, FR-712), `no-admitted-behaviour`, `well-definedness-unchecked`, `fingerprint-collision-bound{bits, seed, key_inputs}` for a completed FR-126 state-key search with no counterexample in fingerprint mode; it carries no proof basis, certification or certificate and never means `proved`; `no-evaluated-case` (FR-190): a completed model-based test run whose every generated case was discarded, so the suite evaluated no case; it carries no basis and no counterexample, the FR-190 record's `cases` gives the discard reasons, and it is not `kani_vacuous_proof`, which says no assignment of the declared types satisfies the premises, a fact about the model rather than about the suite. It is written only in an FR-190 record (and so in a plan step's disposition), and no provider entry carries it; `refuted-ignoring-constraints` (FSL FR-127): a liveness lasso found only after the request explicitly omitted memory fairness constraints; it carries no proof basis and is not a `refuted` result or a standard counterexample; `open-history` (FR-059), a `global-conformance` result over an open or incomplete history; `incomplete-closure-scope` (FR-059), a `global-conformance` result over a recording whose protocol has a fan-out node and whose activated replicated-role population the request does not state; `provider-answer-unconfirmed{premise}`, a `composition` result a provider answered `proved` that the request's own `component-guarantee` settlements do not confirm; written only by the producer's proof guard ("Result entries"), never by a provider; `proof-not-certified{basis, certification}` ("Certification"), written only by the core under a certified-proof requirement, never by a provider |
| `incomplete` (cause) | `limit-reached{limit, value, setting}` for a reached limit, naming the limit, its configured value and the setting that governs it; the spill ceiling uses `limit: spill_memory_bytes`, the configured positive ceiling as `value`, and `setting: model_check.spill_memory_ceiling_bytes`; it additionally carries `required`, a positive exact decimal integer string, only for a fixed-N statistical preflight stop (FR-408), and otherwise omits `required`; `required` has no upper bound and matches `[1-9][0-9]*` (no sign or leading zero), so its exact count is not rounded or saturated. A linked Verus solver-resource stop uses `limit: solver_rlimit`, the fixed configured value as an exact decimal string, and `setting: product.verus.solver_rlimit`; this `product.*` setting is fixed by the product and cannot be raised by a request. Verus memory exhaustion is governed by `verus.memory_bytes`; its own wall-clock stop is governed by `verus.wall_clock_ms` and emits bare `timed-out` with no setting member. A caller deadline is distinct and emits `cancelled{source: deadline}`; `timed-out` also represents a hybrid solver's `max_solver_time` or a provider's own overrun of `deadline_ms` ("Hybrid solver budgets" below); `precision-budget{lower, upper}`; `no-estimate{reason}`, `reason` `no-counted-sample` or `no-positive-weight-cycle`, a statistical run that produced no estimate (FR-410), which names no limit because nothing was exhausted; `cancelled{source}` for a cancelled run, `source` the cancellation cause, `requested` when the caller cancels and `deadline` when the caller's deadline ends the run; `idle-tail-undecided{state, reason}`, a statistical sample on a dense idle tail whose reading the provider cannot yet decide over every completion (FR-420 "Undecided completions"), `reason` `timed-formula` or `clock-predicate`; `route-unavailable{reason}` for a required exact route the producer cannot build, with the closed reason `region-mdp`; the cause names the missing route and is not a digital value or `unsupported` |
| `unsupported` (cause) | `missing-confidence`, `every-scheduler`, `exact-only-form`, `confidence-beyond-precision`, `not-markov{state, transition, post_state_count, post_states}`, `not-stochastic{state, identity}` or `not-stochastic{state, idle_tail}`, `total-above-draw-range{total}`, `zero-weight-component{component}`, `delay-distribution{operation}`, `strict-clock-constraint{locus}`, `zero-delay-cycle{states}`, `timed-form-shape{locus}`, `punctual-interval{locus}`, `stopwatch-required` |

For a completed deductive verification of a named Rust function under
[FR-350](../../functional/ir-proof/FR-350-emit-verus-contracts.md), the
closed Verus proof basis is
`{"type":"verus","function":["store","Version","attempt_update"],"tool":{"name":"verus","version":"<actual version>","options":[]}}`.
Its required `function` is the authored, resolved FR-451 `RustPath`; the
example names `store::Version::attempt_update`. Its required `tool` is
the closed object with `name` exactly `verus`, `version` the exact
nonempty UTF-8 version observed for the verifier used, and `options` the
ordered array of effective verifier option argument strings actually used.
Keep option argument boundaries and repetition. The executable and
positional inputs are outside this array. The empty array denotes a run
with no such option arguments. The basis appears only on a linked
`verus` result for an `operation-contract` item or in the core guard's
retained `proof-not-certified` cause for that result.

When the linked `verus` backend finishes an `operation-contract` item
with an undischarged obligation and no replayed counterexample, it SHALL
settle `inconclusive` with the closed cause object
`{"type":"verus-obligation-unproved"}`. The record contains no
counterexample, basis, certification or certificate. The result reader
SHALL require both the `verus` backend identity and its linked origin
from the admitted registration. It SHALL refuse either Verus spelling
from another backend or a process provider using the same backend label
with `invalid_result`/`unknown-cause` at its type member, in the applicable
reading order under "Result entries". When reading either type member for
this linked origin, the reader SHALL refuse an entry whose item kind is
other than `operation-contract` with `invalid_result`/`invalid-value` at
`/basis/type` or `/cause/type` respectively.

The `not-markov` cause SHALL carry exactly `type: "not-markov"` and the four
payload members `state`, `transition`, `post_state_count` and `post_states`.
The existing `State` member `state` and `TransitionIdentity` member
`transition` retain their meanings and wire shapes. The required
`post_state_count` SHALL be the actual number of distinct post-states for
the scheduled identity and drawn vector, represented as `Count` (an integer
from 0 through 9007199254740991), and SHALL be 0 or at least 2, never 1.
The `post_states` array SHALL contain the first distinct real post-states in
the owning model's deterministic order, exactly `min(post_state_count, 2)`
states: empty if and only if the count is 0, otherwise exactly two states.
The reader SHALL refuse a missing count, a count of 1, a count outside
`Count`, a repeated post-state or an array length inconsistent with the count.
This bounded diagnostic retains the actual count even when more than two
post-states exist. It covers both the zero-post-state and several-post-state
cases required by [FSL FR-187](ix://agent-ix/filament-spec-language/FR-187)
(Description, PM-3; AC-3), consistently with
[FR-406](../../functional/analysis/FR-406-interpret-probabilistic-models.md).

The `not-stochastic` cause SHALL carry `type: "not-stochastic"`, `state` and
exactly one of two members. Where an identity's race is undefined or its delay
free,
that member is `identity`, the `TransitionIdentity`. Where a
statistical sample's reading depends on the stutter stamps of an idle tail
([FR-420](../../functional/analysis/FR-420-sample-stochastic-timed-models.md)
"Windows on an idle tail"), no identity races: the member is `idle_tail`, JSON
`true`, in place of `identity`, and `state` is the timed state at the idle
tail's first position. A reader SHALL refuse a `not-stochastic` cause with both
members, with neither, or with `idle_tail` other than `true`.

The `idle-tail-undecided` cause is `incomplete` and SHALL carry exactly
`type: "idle-tail-undecided"`, `state`, the timed state at the idle tail's first
position, and `reason`, `timed-formula` or `clock-predicate`
([FR-420](../../functional/analysis/FR-420-sample-stochastic-timed-models.md)
"Undecided completions").

A disposition `invalid-request` with `invalid_capability`/`not-statistical`
is a negotiation outcome ([FR-408](../../functional/analysis/FR-408-settle-probabilistic-claims-statistically.md))
and carries no result.

## In-process providers

An in-process provider is one whose engine runs in the producer's own
process over the producer's checked package, such as a FSL `analyze` engine
that `prove` routes to (FSL FR-280). The producer SHALL hand an in-process
provider the request's `manifest`, `deadline_ms` and items as typed values,
together with its checked package and the subject binding (FSL FR-120) that
`prove` and `analyze` take, as typed values with no `package`,
`dependencies` or `provision` member: the checked package and its resolved
dependencies are already in that process. The provider trait (FSL ADR-029
PV-3) also gives such a provider `emitted: Option<&EmittedPackage>`, which the
producer passes as `None` when `package` refuses to emit and as `Some`
otherwise, and an in-process provider ignores it (FSL FR-280). Such a request is never written as
a request frame, so the "Package bytes" rules do not apply to it, and a
request frame that lacks `package` still refuses before
consumption (FR-331-AC-18).

The in-process form exists because some checked packages have no v2 bytes:
the `package` operation refuses a package that declares a random parameter,
a workload, a reward or a probabilistic claim (FSL FR-185) while its checked
package remains, and a statistical engine decides the probabilistic claim
over that checked package. An in-process provider's results, dispositions,
counterexamples and accounting are the members this envelope defines for any
provider.

An in-process request carries no `package` member, so it has no request
identity: the producer SHALL NOT reuse the result of one in-process request
for another, and SHALL run the engine once for each in-process request. This
does not remove an eligible Kani item's selected `state_constraint` from that
item's FR-196 obligation identity; an item identity is not an in-process
request cache identity.

An item routed to a process provider over a checked package that `package`
refuses to emit has no package bytes to send. The producer SHALL settle it
`unsupported` with the diagnostic `unsupported_projection`/`unsupported-requested-capability`,
whose `detail` names the item's capability kind, the backend and that the
package is not emitted, and SHALL write no request frame for it.

## Backend tool

Every backend descriptor SHALL carry `tool`, the closed object
`{name, version}` that names the code associated with the backend's
results under the rules below. Its `name` and `version` are nonempty exact UTF-8 strings. No content
hash of the build inputs is carried; name and version identify the code.

- A backend **fronts an external tool** when any result it gives depends on
  an executable that is not part of the producer's build: a tool binary the
  backend runs, such as an SMT solver binary, or a process provider's own
  executable. Outside the linked Kani, SMT and Verus routes below, its `name`
  is the executable the backend invokes and its `version` the version
  that executable reports. A process provider whose
  engine is its own code and that runs no other executable names its own
  executable and its version.
- A backend is a **pure in-process engine** when every result it gives is
  computed by code linked into the producer's build, in the producer's
  process, and it runs no executable; the FSL engines `fsl-model-check` and
  `fsl-prob` are such engines. Its `name` is the crate that implements the
  engine and its `version` that crate's package version in the producer's
  build.
- The linked `kani` backend's descriptor SHALL name
  `filament-contract-codegen` and its package version in the producer's
  build. It SHALL advertise `value-validity` and `operation-contract`, each
  in `bounded` mode, using the descriptor's existing FR-290 `domains` set.
  The `operation-contract` advertisement selects only the bounded Kani arm;
  FR-196 and the selected Kani profile still determine whether a particular
  operation claim has exact supported semantics. Registry construction SHALL
  publish that descriptor with these capability advertisements even when
  `cargo kani` is absent. Registry construction does not probe that
  executable. The selected executable version belongs to the run evidence.
- The linked `verus` backend selects its executable per item under
  [FR-833](../../functional/tooling/FR-833-carry-prove-requests-and-results-as-documents.md).
  Its descriptor SHALL name `filament-contract-codegen` and its package
  version in the producer's build, the same descriptor identity rule as
  linked Kani. Building the descriptor does not probe the selected Verus
  executable; its actual version remains run evidence.
- The linked `smt` backend selects cvc5 and its optional Z3 cross-check from
  the caller-named FR-561 provider-configuration document. Its descriptor
  SHALL name `filament-contract-codegen` and its package version in the
  producer's build, using the same linked-adapter identity rule as Kani and
  Verus. The descriptor carries its declared `obligation_forms` and exact
  FR-290 capability and mode pairs even when a configured solver is absent.
  Registration does not probe either executable. After a checked item is
  negotiated to the linked SMT backend, the adapter probes the selected cvc5
  path under the bounded probe policy below. The same probe policy governs
  a configured Z3 cross-check. Z3 is part of the one SMT descriptor and has
  no candidate backend of its own.

Neither linked Kani nor linked Verus reuses a result from another request.
Each admissible supported run that reaches execution obtains a fresh tool
invocation under its selected options and toolchain; a stop before execution
has no execution result. No result cache key or digest is defined for these
routes.

For linked Kani and Verus, Driver owns every tool-result replay: model
counterexamples use the FSL replay facade, and bound user-code counterexamples
use Driver's user-code replay route. Driver hands FSL the complete settled
entry. FSL evaluates the bound rule over the images returned by that route and
does not replay the implementation a second time. For external plugin and
FSL-internal SMT routes, FSL FR-968's replay rule remains in force.

The product SHALL maintain the finite list of exact versions it has tested
for Kani, Verus and the linked SMT executables. After routing and any
generation, each adapter SHALL probe the selected executable at its admitted
entry point in a bounded
selection probe and query the same entry point independently in a bounded
final pre-run probe. Both observations SHALL agree exactly with each other
and with a version in that tool's tested list before the adapter runs it.
For Verus the selection establishes the matching Rust toolchain and the
final probe confirms the selection and its availability. Execution uses the
admitted executable and, for Verus, the matching Rust toolchain.

For linked Kani, Verus and primary cvc5, either probe returning absence,
an unusable executable or matching Rust toolchain, a probe error, an unlisted
version or exhaustion of its own probe limit settles the FR-290 result
`unsupported` with `unsupported_projection`/`tool-unavailable` and leaves
the disposition `supported`.
If the two observed versions differ, the adapter SHALL settle that same
result and include `expected_version` from the selection probe and
`observed_version` from the final probe in the diagnostic's detail,
alongside the kind and backend. A version outside the product's tested
list is reported as `observed_version` when the adapter stops on that
observation. Loss of a primary tool after both probes pass settles `failed`
with the same code and cause. For optional Z3, probe absence, failure, probe
limit exhaustion, or an unlisted or changing version gives the FR-349
absent-cross-check warning and permits cvc5 settlement. If Z3 is lost after
both probes pass, classify the attempted cross-check as `inconclusive` and
apply the FR-349 table to any settled cvc5 result.

For Kani and Verus, caller cancellation and exhaustion of the caller's
original deadline retain their FR-331 cancellation causes at either probe
or during verification. For linked SMT, a shared stop takes precedence at
either probe and during execution, including while checking Z3. A tripped
caller cancellation handle, including the caller's frontend deadline, gives
`incomplete` with `cancelled{source}`. Otherwise a backend wall-clock expiry
or an overrun of the request's `deadline_ms` gives `incomplete` with
`timed-out`. A tool's own probe limit exhaustion follows the per-tool rules
above.

Every result from an executed Kani, Verus or primary cvc5 run records the
actual primary tool version in its accounting `tool.version`. For linked SMT,
`cross_check_tool` records the alternate execution as specified under
"Artifacts, counterexamples and accounting". The Verus proof
basis also records that version and the effective proof options. The linked
descriptors keep their build versions. Before execution starts, accounting
omits the execution version.

The schema refuses a descriptor without `tool` at every stage, and a
registry snapshot carries each descriptor exactly as its provider gave it,
so its `tool` is the provider's.

When a descriptor names an external executable, its provider SHALL obtain
`tool.version` by querying that executable each time it builds the
descriptor. A pure in-process engine takes `version` from the producer's
build. The producer builds the registry anew at each invocation. For a
descriptor naming an executable outside the linked Kani, Verus and SMT rules above,
the FR-290 tool probe after routing and before each run SHALL read that
executable's version. If it differs from
the descriptor's `tool.version`, the probe fails and the item settles
`unsupported` with `unsupported_projection`/`tool-unavailable`. Its
detail names the capability kind, the backend, the descriptor's version
and the probed version.

## Wire schema

The normative wire of this value is the closed JSON schema
[`proposals/backend-provider-v1/schema.json`](../../../proposals/backend-provider-v1/schema.json)
(`urn:filament:backend-provider:v1`), with its positive and adverse vectors in
[`vectors.json`](../../../proposals/backend-provider-v1/vectors.json). Each
schema member names its owning requirement. For a Verus basis or cause, the
result reader also checks the origin against the admitted registration.
A reader converts from this wire
into its own types (FSL ADR-013 T-7); no shared Rust crate carries these
types, and no consumer holds a copy of the schema. The schema references the
checked-package schema for `NodeId`, `Occurrence`, `Rational`
and decimal strings.

### Stages

One envelope has three stages. Each is a closed object carrying
`contract_version` and `capability_vocabulary`:

| Stage | Members | FR-462 frame |
| --- | --- | --- |
| manifest | `manifest`, with exactly one descriptor: the provider's own, carrying `tool` | `hello` body |
| request | `manifest` (the registry snapshot the candidates are checked against) and `request` | `request` body |
| outcome | `dispositions`, `artifacts`, `results`, `counterexamples`, `accounting` | `result` body |

### Package bytes

`request.package` SHALL be the RFC 8785 byte string of the
`filament.checked-package/v2` document
([FR-322](FR-322-checked-package-artifact.md)), spelled as RFC 4648 section 5
base64url with no padding and zero unused trailing bits, so that one byte
string has exactly one spelling and the frame keeps one RFC 8785 encoding.
A reader decodes
`package` and admits it with the v2 reader before any item runs. A padded or
standard-alphabet spelling, nonzero trailing bits, a length of 1 modulo 4, or
a `package` that is a JSON value rather than a string refuses before
consumption. The bytes travel as bytes, not as an embedded JSON value,
because the v2 reader admits a byte string: it checks canonical bytes and
byte limits itself, and FR-305's IR reader revalidates exactly the bytes it
was given.

`request.dependencies` carries, in the same spelling, the v2 bytes of each
package in the proved package's recursively derived dependency closure,
including transitive-only packages,
ordered ascending by the package's `name` (its identity), each identity once;
a second package under one identity is a duplicate definition and refuses `invalid_package`/`conflicting-definition`.
`request.provision` is the byte provision
FR-364 and FR-368 read: each document located by its `{authority, identity}` or
domain-package identity, ordered by that key, each key once. A document reference
is exactly `{authority, identity}`, both nonempty strings, and its provision
entry is exactly `{authority, identity, bytes}`. A domain-package entry retains
the separate `{identity, bytes}` form, its identity the package's declared
identity. Both arms carry original bytes in the existing unpadded base64url
codec; neither introduces a discriminator. Equal document identities under
different authorities are distinct keys. No authority is inferred, discarded
or concatenated into identity. A reader checks full-key uniqueness, namespace
and declared byte ownership: the schema cannot tell a document mislabeled as
a domain package from a genuine domain package by inspecting opaque bytes.
Such a mislabeled entry supplies no document authority.
`request.deadline_ms` is the provider deadline
in milliseconds (FR-462).

### Domain-free composition root

FR-491's root premise-discharge rule has exactly the extent
`{classification: "unbounded", domains: [], finite_bound_available: false}`,
without `bounds` or extra members. Only a request item whose `kind` is
`composition` may use this additive wire arm. The generic extent arm retains
its nonempty unbounded domains and remains shape-admitted for composition
items with independent domains; schema admission does not establish that such
domains belong to the declared operation. A semantic reader of an actual
FR-491 root SHALL reject borrowed or invented domains. Component requests keep
their own full nonempty domains. Missing extent retains FR-290's absent-extent
handling; absent, null and unknown kinds cannot select the new arm.

### Items

- `request_index` is the item's zero-based position. Dispositions, results,
  counterexamples, artifacts and accounting records join on it; every item
  has exactly one disposition and one accounting record. The caller's items
  come first and the derived items after them in the structural order of
  [FR-368](../../functional/temporal/FR-368-negotiate-temporal-model-check-items.md)
  "Position of derived items in the request"; no digest orders them. That order follows the caller's own order of items, so the same items in another caller order are another request, and no canonical sort key is added. A derived item carries no `max_depth` and its `limits` only for a caller's FR-461 setting of a limit that bounds an exhaustive check (`max_automaton_states`, `max_walk_steps`, `max_witness_set` and `max_relation_tuples` are unknown members of it) and `smt_encoding` only for a caller's setting (the request has no request-level `limits` member, so nothing is shared or inherited between items), as FR-368 "Negotiation of a derived or refinement item" states. A derived item over a model subject that reads several `model_root` nodes is settled by the producer `unsupported`, `unsupported_projection`/`unsupported-requested-capability`, and no request item is written for it (FR-368 "Claim and anchor").
- `claim` names the requested claim by its checked-package node and
  occurrence `{node, occurrence}`. A derived or refinement item (`item_kind`
  other than `formula`) names its anchor node and that node's occurrence by
  the rule of FR-368 "Claim and anchor of a derived or refinement item"; the
  claim is never absent. The same pair is the `locus` of every
  `where` and payload in this envelope; the package source map gives its
  regions.
- `state_constraint` is the optional `{node, occurrence}` selector of a
  checked state constraint on an `operation-contract` item whose claim is an
  FR-485 invariant form, routed to linked Kani for a bounded proof about bound
  code. It conditions only preservation, leaves the independent initial-state
  obligation unchanged and is independent of
  `check.limits` and of a model-check item's `reductions.constraint`.
  Frame and in-process readers SHALL apply FR-196's route, package,
  clause-kind, occurrence and context checks. A well-formed selector that
  fails admission SHALL refuse the item as
  `invalid_runtime_input`/`invalid-value` at
  `/request/items/<i>/state_constraint` before dispatch. It SHALL emit no
  harness. Providers SHALL preserve a supplied selection through routing
  and check-arm dispatch.
- `extent` is `{classification: "bounded", bounds}`, `bounds` the
  substituted `ProofBound`s (empty for an item whose domains are all finite),
  or `{classification: "unbounded", domains, finite_bound_available}`, each
  domain a `DomainKey` with its domain kind, as the boundedness architecture
  (filament-spec-language#222, FSL ADR-014 §4) defines them: a `DomainKey` is
  `{type: "node", node, path}` or `{type: "population", member_type,
  ordinal}` (`path` entries and `ordinal` unsigned 32-bit), and a
  `FiniteBound` is one of ADR-014's three substitution kinds:
  `cardinality{maximum}`, `integer-range{lower, upper}` or `depth{maximum}`
  with `maximum` non-zero. FSL FR-358's `variants` is a harness bound, never
  a B-4 substitution kind, so it is not an `extent` bound.
- **Model member domain keys.** A field and an operation of a selected
  domain package have no node of their own (FR-322 `model_member`), so a
  domain rooted at a field, at an operation parameter or at an operation
  result is a `{type: "node", node, path}` key whose `node` is the model
  declaration node of the type that *declares* the member: the
  `{package: <selected identity>, path: [node_tag, semantic_form, <the
  type's FCD identity>], ordinal: 0}` node whose `ModelOwner` names that
  type (FR-322). An inherited member is keyed under its declaring type,
  never under the subtype it is reached through; an operation a subtype
  redefines is declared by that subtype and keyed under it. `path` is a
  member-kind tag, then the member's position, then the child-index path
  into the member's declared type (FSL ADR-014 §4: element, field, variant
  payload; empty for the whole value):
  - a field: `[0, f, ...]`, `f` the field's ordinal among the declaring
    type's own fields in ascending field-name UTF-8 byte order;
  - an operation parameter: `[1, o, p, ...]`, `o` the operation's ordinal
    among the declaring type's own operations in ascending operation-name
    UTF-8 byte order and `p` the parameter's zero-based position among the
    operation's declared parameters in declaration order (the receiver is
    not a declared parameter and is no such root);
  - an operation result: `[2, o, ...]`, `o` as for a parameter.

  The key is a function of the package and the selected document alone, so
  every producer writes the same key and no node is added for it. It is
  unique: model declaration nodes are distinct per declaring type; the
  tag separates fields, parameters and results under one node; FR-154
  refuses a repeated member identity `<owner identity>/<member name>` and a
  repeated parameter identity, so `f`, `o` and `p` each name one member; and
  the rest of the path is a position in that member's type. A population is
  keyed by the `population` variant, never by a `node` key. Reordering
  fields or operations in the document changes no key. With the published
  `acme/orders` document, `Order`'s node is `{package: "acme/orders", path:
  ["model", "object_type", "ix://acme/orders/Order"], ordinal: 0}`; under it
  the field `total` is `[0, 17]`, the parameter `n` of `scaled` is
  `[1, 1, 0]`, `scaled`'s result is `[2, 1]` and `size`'s result is
  `[2, 2]`, while `Sub`'s redefinition of `size` has result `[2, 1]` under
  `Sub`'s node.
- Every `ProofBound`, in `extent.bounds` and in a temporal subject's
  `proof_bounds`, is `{domain, kind, bound}`: `kind` is the bounded domain's
  ADR-014 domain kind, from the same vocabulary as an unbounded extent's
  `domains[].kind` (`collection`, `population`, `integer`, `recursive`,
  `quantity`, `loop`, `infinite-trace`), written by FSL from its own
  classification. Only a boundable kind takes a bound, and the bound matches
  it: `cardinality` for `collection` and `population`, `integer-range` for
  `integer`, `depth` for `recursive`; any other pairing, a non-boundable kind
  and an absent `kind` refuse before consumption. FR-290's domain-kind check
  compares these kinds, and the boundable kinds among an unbounded extent's
  `domains[].kind`, with the single candidate's manifest `domains`, so
  negotiation never reclassifies the package; a non-boundable kind is never
  compared. A bounded extent with empty `bounds` has only finite domains, so
  it has no kinds and passes that check.
- A temporal item's `subject.proof_bounds` are the proof-bound substitutions
  for the subject's own populations and are independent of `extent`. A
  substitution for the subject may be supplied while the item's `extent`
  stays `unbounded` (an `infinite-trace` domain, for instance): the subject
  bound bounds the populations the trace is read over, and does not bound the
  extent, so it moves no entry into `extent.bounds` and changes neither the
  extent's classification nor its `finite_bound_available`. The checked
  requirement carries no proof bounds; the request's caller supplies them
  (ADR-014 B-4), and a consumer that produces the request owns the
  substitution and its kind.
- `candidates` is `{type: "set", backends}` or
  `{type: "unknown-backend", backend}`.
- `options` is a map of backend option names to string values (FR-196).
- `check` is carried only by a `value-validity` or `operation-contract` item and holds `limits.max_cases`, a `PositiveCount`, the case budget of its check arm (FR-483, FR-461); an item that carries it with another kind refuses before consumption.
- `correspondence` is carried only by an `operation-contract` item an
  implementation guarantee derives ([FR-490](../../functional/ir-proof/FR-490-spell-and-check-an-implementation-guarantee-declaration.md)
  "Derived items"): `{role, operation}`, `role` one of `initialization`,
  `transition-simulation`, `frame` and `no-divergence`, and `operation`
  `{context, operation}` present exactly when `role` is not
  `initialization`; it is part of request identity, and an item that breaks
  either rule refuses before consumption.
- `premises` is carried only by a `composition` item a composition
  declaration derives ([FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md)):
  the ordered array of its premise slots, each `{role, key}`, `role` one of
  `component-guarantee`, `rely`, `liveness-dependency`, `fairness` and
  `environment`, and `key` the slot key of [FR-492](FR-492-planner-settlement-request.md);
  the node ids of a `component-guarantee` key resolve against the graph of that
  slot's component package (FR-322 "Scope");
  it is part of request identity, and an item of another kind that carries
  it refuses before consumption.
- `assumptions` is carried by every `composition` item that carries `premises`
  and by no other item: the ordered array holding, for each
  `component-guarantee` entry of `premises` in `premises` order, one array of
  the `premises` indices of the `component-guarantee` entries it is checked
  under (FR-176's assumptions: the peer guarantees named by its `rely` and
  `depends` members), strictly ascending, empty when it assumes none. The outer
  position is the binding: entry `k` belongs to the `k`th `component-guarantee`
  entry of `premises`. The schema requires an array of arrays of `Count` and
  refuses an item that carries one of `premises` and `assumptions` without the
  other. A producer or reader holding the checked package derives the array from
  the declaration ([FR-491](../../functional/analysis/FR-491-spell-and-check-a-component-composition-declaration.md)
  "Assumption binding") and refuses the request `invalid_runtime_input`/
  `invalid-value` at `/request/items/<i>/assumptions` unless the member is
  exactly the derived array: a wrong length, an out-of-range index, an index of
  another role or of the guarantee's own entry, an entry that is not strictly
  ascending, and a well-formed array that adds, drops or moves a peer index are
  each this refusal. The member is part of request identity, so two
  `composition` items that differ only in a valid `assumptions` (a peer added to
  or dropped from one guarantee's entry, or bound to another guarantee) are
  different items on the wire.
- `assessed_root` is carried by a `local-projection`, `realizability` or
  recording-mode `global-conformance` item and by no other kind or mode.
  A global-conformance item selects recording mode with its `recording` member;
  every-behaviour global conformance does not carry `assessed_root`.
  It is the claim's assessed-subject root
  ([FR-351](../protocol/FR-351-separating-witness-record.md) "Assessed
  subject's root"): an [FR-207](../foundation/FR-207-runtime-value-path.md)
  `root` object with exactly `observation` and a `subject` whose tag is
  `object`. It is part of request identity. An item of another kind that
  carries it refuses before consumption, as does an `assessed_root` with
  another member or a `subject` with another tag. The schema requires no
  member of `assessed_root` and does not restate FR-207's `object` subject
  members. The provider checks them: it refuses an item of these kinds/mode
  whose `assessed_root`, `observation`, `subject` or FR-207 subject member
  is absent, `invalid_runtime_input`/`missing-member` naming the absent
  member, and settles that item `declined` `invalid-input`. An in-process
  request (no frame) is refused the same way. Source and admitted-package
  producers resolve the root in the actual selected graph and retain it in the
  admitted request and canonical operation identity. A workflow-instance key,
  protocol definition or recording reference never derives either component.
- `requirements` is the nonempty, repeat-free set of the item's routing requirements, from the closed vocabulary {`hybrid-dynamics`}, carried only by a `temporal-satisfaction` item and by every item that carries `hybrid` (FR-193 "Routing a hybrid item"); an item that breaks either rule refuses before consumption.
- An item with an absent `kind`, a `kind` outside the vocabulary, an absent
  `extent`, or an absent or unknown probabilistic evidence kind is admitted on
  the wire, because FR-290 settles each such item `invalid-request` on its
  own (`absent-kind`, `unknown-kind`, `absent-extent`,
  `absent-evidence-kind`, `unknown-evidence-kind`). A present `extent` is
  closed: an unknown classification, bound kind or domain kind, a
  `ProofBound` without `kind`, or an unbounded extent
  without `finite_bound_available`, refuses before consumption, as does an
  item without `candidates` (FR-331-AC-4).

A manifest descriptor's `domains` lists the domain kinds (`collection`,
`population`, `integer`, `recursive`) for which the backend accepts a finite
bound. FR-290 owns which descriptors carry it and how a missing or malformed
`domains` is refused; the manifest schema enforces that rule. A descriptor's `options` are its published option defaults; its `bounds` are the
published default of each limit it applies, keyed by limit name, which an
item's absent limit takes (FR-461).

### Hybrid solver budgets

A hybrid item (FR-193) carries its budgets in `hybrid.limits`: `max_solver_steps`,
a whole positive count of solver steps as the provider counts them, and
`max_solver_time`, whole seconds of wall-clock time, each a `PositiveCount`; `hybrid` and its `limits` are never empty. Their
setting names are `hybrid.max_solver_steps` and `hybrid.max_solver_time`, and
their defaults are the descriptor's `bounds` keyed by limit name (FR-461). A
solver that exhausts the step budget records `incomplete` with
`limit-reached{limit, value, setting}` whose `limit` is `max_solver_steps`
and whose `setting` is `hybrid.max_solver_steps`. A solver that exhausts
`max_solver_time`, and a provider that overruns `deadline_ms` (FR-462),
record `incomplete` with `timed-out`, never `limit-reached`; a run the
caller's frontend ends at its own deadline records `cancelled{source:
deadline}`. The request writer rounds a fractional time budget up to the next
whole second before writing it; a fractional value on the wire is refused
before consumption. `max_solver_steps` is part of request identity;
`max_solver_time` is a wall-clock setting and is outside it. A
descriptor whose `dynamics` holds `hybrid` carries both limits in its
`bounds`; one that lacks either refuses before consumption.

### Result entries

A result entry carries `request_index`, `backend` (the identity its manifest
names, FR-462), `kind` and `result`, and:

- `certification` — on `proved` only, `certified`, `uncertified` or
  `trusted` ("Certification" above);
- `scope` — the effective entry ranges and authored preconditions of a
  Kani or Verus proof and the selected state constraint of a Kani proof
  about bound code, including when the certified-proof guard withholds the proof
  ("Proof scope" below);
- `cross_check` — on an SMT `proved` only, when its cross-check ran,
  `{tool, verdict}` ("Certification" above);
- `basis` — on `proved` only, the proof basis as an object whose `type` is
  the spelling and whose other members are its payload, for example
  `{"type": "value-bounds", "lower": …, "upper": …, "method": …, "reductions": []}`,
  with `"exploration": "partial"` for a `lower` proof found on a partial
  product (FR-411), whose `upper` is then the objective's least upper bound:
  1 for a probability or a mean of a fraction, `1 − q` for a quantile's
  shifted reward, and the string `"infinity"`, FR-418's spelling of an absent bound, for an expected
  reward;
- `computed` — on the native stationary-survival exact probability result only,
  an object containing exactly `value` (the exact probability as a canonical
  FR-412 `Rational`), `verdict` (the claim's native probability verdict) and
  `findings` (the ordered native findings for the item). It carries no `basis`,
  `certification`, `certificate` or counterexample. The item result is labelled
  `computed` by default. When certification is required and no selected check
  accepts supplied evidence, the result is `inconclusive` with
  `proof-not-certified`; its cause carries a `stationary-exact-value` basis
  containing the computed Rational and `uncertified` certification. This basis
  is permitted only in that cause on the native `probabilistic-satisfaction`
  item and is not a direct proof basis. An explicitly selected check that rejects
  evidence instead settles with `certificate-rejected`. An
  accepted check that the claim holds may yield `proved` with the ordinary
  checked `exact-value` basis and certificate; an accepted checked refutation
  remains `refuted` and retains the checked value in `computed`.
- `cause` — the closed cause as an object of the same form. The
  undefined-evaluation cause is FR-364's envelope
  `{"type": "undefined-evaluation", "where": …, "cause": <reason>}`; its
  payload has a member named `cause`, which is why every payload is nested in
  the `cause` object rather than spread over the entry;
- `diagnostic` — an [FR-272](../foundation/FR-272-typed-diagnostic-cause.md)
  typed cause `{code, cause, detail}`, `detail` keyed by FR-272 payload
  names. A native analysis item's document-admission locus is carried
  beside this record by
  [FR-520's native item diagnostic composition](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md#document-admission-refusal-on-a-native-item),
  not by extending this closed provider cause;
- `certificate` (FR-412 for `exact-value`, `value-bounds` and the vacuous
  conditional `exhaustive` exception below, FR-418 for
  `zone-certified`; for certified `value-bounds` the claim side's certificate),
  `counterpart` (for certified `value-bounds`, the other side's FR-412
  certificate, required except for a `lower` proof found on a partial
  product, which carries none and whose basis says `exploration: "partial"`),
  `evidence` (FR-419 for `closed-form`, the FR-393 witness
  arm for `well-definedness-unchecked`, and for a `proved` `witnessed` result
  of a single-existential `hyper` item the FR-393 `ItemEvidence` array of
  `witness` arms, one per instance, or the single FR-391 witness arm for any
  other witnessed result), `verdict` (FR-410 for `measured`) and
  `counterexample` (the position of the item's `counterexamples` entry, for
  `refuted`), and `task_search` (FR-419's replayable bounded-search frontier,
  on an incomplete task-automaton result only).

The registered native EN-5 `probabilistic-satisfaction` route SHALL keep the
same exact `exact-value` or `value-bounds` basis and scope when ordinary
execution establishes a proof. With FR-520 evidence checking unselected,
its record SHALL carry `uncertified` and omit both `certificate` and
`counterpart`. A checked proof SHALL carry `certified` only after the
independent checker accepts the required certificate and, for complete
`value-bounds`, its counterpart. Provider answers still require their
ordinary settlement validation. The FR-520 result's checking status is
written on the containing item.

#### Proof scope

A Kani `bounded-proof` or a Verus `verus` result SHALL carry `scope`, an
array of the assumptions used to discharge the item. The certified-proof
guard retains the same array beside its `proof-not-certified` cause when
it withholds such a proof. Other result entries omit this member. Use an
empty array when the proof has no assumptions of the kinds listed here.

| Entry | Members |
| --- | --- |
| Effective range | `{"kind":"effective-range","locus":…,"lower":"0","upper":"1000"}`. `locus` identifies the checked entry value to which the range applies. It is the existing `{node, occurrence}` plus optional `members`, a non-empty path of exact, case-sensitive FSL field names. A plain parameter uses its own locus without `members`. A receiver field uses the declaring object's occurrence and `members` containing that field name; an inherited field names its declaring supertype and a redefined field names the type that redefines it. For a type declared by a domain document (a `ModelOwner` node), use its sole `generated` occurrence at ordinal 0, as FR-322 "Model declaration occurrences" specifies; for a type declared in source, use its `declaration` occurrence at ordinal 0. A field nested in a record-valued parameter uses the parameter's locus and `members` from the outer field inward. The inclusive bounds are exact canonical integer strings in the value's checked type. |
| Authored precondition | `{"kind":"authored-precondition","locus":…}`. `locus` identifies the exact checked occurrence of the authored entry predicate, resolved in the proved item's package and binding. |
| State constraint | `{"kind":"state-constraint","locus":…}`. `locus` is the exact checked `{node, occurrence}` admitted from the originating linked Kani bound-code item's `state_constraint` selector. It identifies the pre-state condition FR-196 defines for the invariant preservation obligation; it does not condition the independent initial-state obligation. |

Report each effective entry range, including one entailed by the Rust
representation, and each authored entry predicate actually assumed. Keep
ranges separate from authored predicates even if their conditions overlap.
An exit range proved by the verifier is an obligation and contributes no
scope entry. Only an `effective-range` locus may carry `members`; it is the
ordered path from the locus root to the ranged field. The checked reader
verifies every member against its admitted type and requires the final member
to have a bounded integer type. A field path with an unknown member, a
non-integer or unbounded integer member, or a node other than the declaring
type is refused as `invalid_result`/`invalid-value` at that entry's
`/locus`. Order range entries by canonical bytes of their complete loci,
including `members`,
followed by authored preconditions in the same order and then the state
constraint entry. At most one entry of each kind belongs to a given locus.
A linked Kani bound-code invariant proof SHALL carry exactly one state
constraint entry when the item's selector was present. With an absent selector
or any other route the scope SHALL omit that entry. The result reader SHALL
compare the entry with the admitted selector for the result's
`request_index`. The result reader SHALL refuse an
inverted range, a repeated locus within one kind or a scope that does not
match its admitted proof inputs as `invalid_result`/`invalid-value` at the
first differing entry's pointer, including the expected array index when
the entry is missing. A selected Kani state constraint limits only the
invariant preservation obligation, as FR-196 states. It does not limit the
independent initial-state obligation. Other proof-scope entries apply to the
obligations their owning requirements assign.

JSON outcomes SHALL include the complete array in the item's result record.
Text output SHALL display each range with its subject and both inclusive
bounds, and each authored precondition with its source identity or checked
occurrence, labelled as an authored premise. Text SHALL identify the selected
checked constraint occurrence and display the invariant preservation proof as
conditional on that pre-state condition; it SHALL identify the independent
initial-state obligation as unconditional. Both views retain the same scope
when certification is required and the proof is withheld.

A `proved` result with basis `exhaustive` SHALL remain value-free. When full
exploration establishes that no activating state is reachable for any
instance of a conditional claim, a `probabilistic-satisfaction` result MAY carry its
[FR-412](FR-412-probability-certificate.md) certificate with `kind` `conditional`,
`conditional` exactly `{"mode": "vacuous"}` and empty `values` on that
`exhaustive` result. That certificate SHALL omit `ranking`, `policy` and
`components`, including empty arrays; only the obligation identity,
objective, `kind`, empty `values` and vacuous `conditional` are carried.
The checker SHALL independently establish vacuity by
FR-412's graph search before the proof is certified. The producer SHALL NOT
encode vacuity as `exact-value`, a scalar zero or a zero-denominator rational;
`exact-value` continues to require its `Rational` value. Every other
`exhaustive` result SHALL omit `certificate`. Every `exhaustive` result SHALL
omit `evidence`, including a result carrying the vacuous conditional
certificate. The exception does not permit a certificate on `bounded-complete`,
`inductive`, `reduced`, `witnessed` or `bounded-proof`, or evidence on
`bounded-complete`, `inductive`, `reduced` or `bounded-proof`; a `witnessed`
result may carry the FR-393 `ItemEvidence` array for a single-existential
`hyper` item, or, for any other witnessed item such as a `possible` claim over
several instances, a single `witness`-arm `GraphEvidence` value (FR-391); never
both forms on one result.

`task_search` is `{type: "task-search-frontier", identity, nodes, edges,
frontier, limit?}`. It binds to the item's FR-201 certificate identity. Each
node carries the complete product state key, its search depth, a canonical
DBM zone and whether it was expanded; each edge names the source node,
transition identity and target node. Node keys are unique; every depth-zero
node is an initial node; every other node is reachable from at least one
initial node by listed edges; every listed edge is a legal exact product
successor and every successful successor below the stopping bound is listed
exactly once (after canonical state merging). Each frontier row names an
unexpanded reachable node, its stop reason (`state-limit`, `transition-limit`,
`clock-limit`, `depth-limit`, `work-limit` or `unresolved-choice`) and the open successor dimensions
(`successors`, `delay`, `demand`, `budget-change` or `queue`). `limit` equals the
result's `limit-reached{limit, value, setting}` cause when present. A task search
stopped before a configured limit because the next behavior has unresolved
continuous dynamics carries no `limit`; its result cause is
`bounded-search-incomplete{reason: "unresolved-dynamics"}`. Its frontier names
each exact unresolved node with reason `unresolved-choice`; each such row's
`open` set contains at least one of `demand`, `budget-change` or `queue`, and
may also name `successors` or `delay`. `budget-change` names a node at which a bound
mode-switch operation (FR-419) is enabled over a dense delay window that the
search did not enumerate at every instant. The task-search checker
re-admits the package and product, replays every listed edge, verifies initial
node reachability, the zones and the recorded open frontier, and verifies that
the named effective limit stopped expansion at the recorded first
over-limit transition or reachable node. For a `work-limit`, the producer
charges one unit immediately before each task-product node expansion,
including enumeration of its source and task successors, and stops before
expanding a node beyond the configured budget. The checker verifies that frontier and edge inventories are complete
for every expansion below the bound; rejects a missing or extra edge, a
reachable unexpanded node that was below the bound, an inconsistent stop
reason, changed effective limits or accounting values, and any task/job
identity, demand, deadline, declared-priority or slot-generation mismatch. A
task-transition identity carries `priority` exactly when its checked task
declaration has one; the reader refuses an omitted declared value or an extra
value for a task without one. The reader derives scheduling policy from the
bound checked claim and recomputes successor order under that policy: EDF uses
absolute deadline and the FR-419 canonical-task-name/source-activation/occurrence
tie rule, independent of source declaration order and declared priority; fixed
priority uses the checked declared value. The limit's `value` equals the exact
count at which expansion stopped and `setting` names the effective configured
setting (including the provider default when the request omitted it). This
record audits why the run is incomplete. It is not a closure certificate and
never proves that the unsearched product has no deadline miss. It is present on
every incomplete task-automaton search stopped by a search limit or unresolved
continuous dynamics; other incomplete results carry no `task_search`.

When an exhaustive result's explored graph is closed, with no node left open,
and its certificate is absent or no core certificate check has been performed,
the producer SHALL settle the item `incomplete` with cause
`{"type": "bounded-search-incomplete", "reason": "certificate-unchecked"}`.
The search left nothing open, so the cause carries no `task_search` evidence
and no frontier; but a closed search is not a proof until a checker accepts
its certificate, so no `proved` verdict may be given. A release-backed
schedulability run on the task-product subject before the FR-418
task-product certificate is checked settles with this cause (FR-419), as
does an exhaustive HP-1 step-relation result closed without an accepted
core product-closure certificate because the certificate is absent or its
check has not been performed. A core check that rejected the certificate
retains `inconclusive` with `certificate-rejected{rule, at}`; a check stopped
by a limit retains its `incomplete` limit cause, rather than
`certificate-unchecked`. The
rule that `bounded-search-incomplete` carries `task_search` evidence and a
non-empty `unresolved-choice` frontier applies to reason
`unresolved-dynamics` only.

| Result | Carries |
| --- | --- |
| `proved` | `basis` and `certification`, `scope` on Kani and Verus proofs, and `cross_check` when FR-349's cross-check ran; no `cause` or `diagnostic` |
| `refuted` | ordinarily `counterexample`; `cause` only for `undefined-evaluation`. The checked native stationary-survival result instead carries `computed` with verdict `refuted` and no counterexample. These arms are mutually exclusive. |
| `tested` | nothing further |
| `measured` | `verdict`; no `basis`, `cause` or `diagnostic` (FR-409) |
| `inconclusive` | `cause`; also `scope` if the certified-proof guard withheld a Kani or Verus proof |
| `unsupported` | exactly one of `cause` and `diagnostic` |
| `declined` | `cause` (`refused`, `invalid-input` or `incomplete-input`) and `diagnostic` |
| `incomplete` | `cause` (`limit-reached`, `bounded-search-incomplete{reason: unresolved-dynamics}`, `bounded-search-incomplete{reason: certificate-unchecked}`, `no-estimate{reason}` (FR-410), `precision-budget`, `cancelled{source}`, `idle-tail-undecided{state, reason}`, `route-unavailable{reason: region-mdp}` (FSL FR-204), or `timed-out`); a bounded task-automaton search additionally carries `task_search` |
| `failed` | exactly one of `cause` (`tool-failure{defect}`, with `limit` and `value` for `frame-length`, `total-bytes` and `observed-memory-limit`, FR-462; `spill-storage-failed{store, operation, category, segment?}` for a frontier or seen-set I/O failure under a supplied spill ceiling, with no path or platform error text; the defect is one of FR-462's wire or observed-memory-limit defects, or `oracle-disagreement` or `invalid-shrink` for a model-based test run whose refusal case native admission accepted or whose shrink step left the domain or changed the failing clause, FR-190, which only an FR-190 record carries) and `diagnostic` |

The closed proof bases are those of FR-363 (`exhaustive`,
`bounded-complete{depth}`, `inductive{depth}`; `depth` is a `Count`, and for a `value-validity` or `operation-contract` item it is the number of transition steps the SMT query encodes, 0 for a value-validity item, which has no transition, and 1 for an operation-contract item, FR-483), FR-385
(`reduced{reductions}`, each reduction `{reduction, parameters, row}`), the
table above, FR-391 (`witnessed{sources}`, the FR-393
witness source of each initial state) and the Kani basis
`bounded-proof{checks}`. The closed inconclusive causes are those of the
table above and of FR-363 (`bound-reached{depth}`,
`induction-not-closed{depth}`), FR-385, FR-399 (`match-undetermined`,
`vacuous-match`, `replay-refused`), FR-379
(`mapping-undetermined{row, state_key, prefix}`), FR-468
(`hypotheses-not-established{hypothesis, result}`, `hypothesis` the invariant
clause's node and `result` the result of its unproved item), FR-380
(`transfer-not-preserving{reason}` with `reason` `fragment` and its
`operator`, `fairness` and its `constraint`, or `stutter-closure`;
`premise-unproved{premise, result}`, `premise` the premise item's
`request_index`), `provider-answer-unconfirmed{premise}` (below),
`proof-not-certified{basis, certification}` ("Certification"), FR-439 (`memory-bound-reached{limit, value, states}`, `limit` the request
member that raises the budget, `max_store_buffer` or `max_messages`), FR-428
(`instance-bound-reached{limit, value, states}`, `limit` always
`max_live_instances`, the member that raises it), FR-174 and FR-175
(`premise-not-stated`, `replay-disagreed`, `unforced-refutation`,
`strategy-replay-failed`, `cut-count` and `undecided-evaluation`, defined
below), FR-059 (`open-history` and `incomplete-closure-scope`, defined below)
and AD-016's
`kani_vacuous_proof`.

A `local-projection` or `realizability` item (FR-174, FR-175) that completes
its method and settles FR-360 `inconclusive` carries one of these closed
inconclusive causes, and no other:

- `bound-reached{depth}` (FR-363), on either kind, when the search reached a
  horizon with no counterexample: `max_depth`, a realizability key's
  `max_history`, or a method bound of the protocol evaluator. `depth` is
  always the key's `max_depth`, whichever horizon was reached.
- `replay-disagreed`, on either kind.
- `premise-not-stated`, `unforced-refutation`, `strategy-replay-failed`,
  `cut-count` and `undecided-evaluation`, on a `realizability` item only.

Each of the six causes below is a bare `type` with no payload member:

| Cause | Meaning |
| --- | --- |
| `premise-not-stated` | The realizability claim does not state its role-knowledge premise or its environment premise, so the game has no admitted observations or no admitted environment moves to quantify over (FR-175 "Strategy game"); or a channel's symbolic capacity has no entry in the subject's capacity binding, so its queue has no capacity to step ([FR-785](../../functional/protocol/FR-785-bind-symbolic-channel-capacities.md)). A premise declared empty is stated and is not this cause. |
| `replay-disagreed` | The analysis found a counterexample, and the counterexample did not replay against the checked protocol graph and the premises: a step is not an admitted successor, or the walk does not end in the stated divergence or violation. The result is never `refuted`, and the counterexample is not carried. |
| `unforced-refutation` | The game is lost or a role has an observation class with no common winning action, yet no refutation is forced. Either no forced environment play reaches the defeat, or no two forced indistinguishable histories need incompatible actions (FR-175 "Strategy game"). |
| `strategy-replay-failed` | The analysis built a strategy table, and the table failed its replay walk (FR-175-AC-1). The walk runs every admitted environment play and selects each role's action by its recomputed observation class. Some play did not satisfy the global obligations, or the walk did not close within the bounds. The result is never `proved`. |
| `cut-count` | The strategy table passed its replay walk, but some channel's delivery policy admits an open count range (`at-least-once`, `unknown`), so its delivery counts were cut at the channel's capacity (its literal, or its symbolic capacity's bound value, FR-785) and the `max_depth` horizon. A result that would otherwise be `proved` settles this cause instead. It does not test whether the result depended on the cut. A refutation under an open range still settles `refuted`. |
| `undecided-evaluation` | The result depended on an evaluation the protocol evaluator left undecided. That is an undetermined clause or protocol expression, or a terminal predicate that is undefined or refused at a terminal state. It is not the `refuted` cause `undefined-evaluation{where, cause}`. |

A `global-conformance` item ([FR-059](../../functional/protocol/FR-059-assess-finite-global-conformance.md))
that violates no obligation and that no run limit stopped settles FR-360
`inconclusive` with the cause `open-history` when some obligation is still
pending or its complete-global-conformance closure record
([FR-247](../protocol/FR-247-complete-global-conformance-closure-state.md)) is
not `closed`, except in the `incomplete-closure-scope` case below. `open-history` is a bare `type` with no payload member and
belongs to a `global-conformance` entry only: the closure state it reports is
carried by the closure record, not by the cause.

A `global-conformance` item over a recording whose protocol has a fan-out
node and whose activated replicated-role population the request does not
state, that violates no obligation and that no run limit stopped, settles
FR-360 `inconclusive` with the cause `incomplete-closure-scope`, whatever its
closure state. `incomplete-closure-scope` is a bare `type` with no payload
member and belongs to a `global-conformance` entry only.

The schema binds these causes to the item kind the result entry names: a
realizability-only cause, `open-history` or `incomplete-closure-scope` on
another kind's entry, and any
other inconclusive cause on a protocol-analysis entry, are refused before
consumption. That
`depth` equals the key's `max_depth` is a reader obligation, because the
entry does not carry the key.

A reader SHALL refuse a result entry, or the `counterexamples` entry a
`refuted` result names, before consumption with the FR-272 `invalid_result`
cause that names its first defect in the reading order below, retaining the
result item index and the offending member's RFC 6901 pointer relative to
that entry (the empty pointer names the whole entry).

A plugin's entry (a backend loaded as a plugin, FR-305) carries a subset of
the closed values. FR-305 gives a plugin's `proved` result no in-core
certificate checker and makes its counterexample canonical assignments, so:

- A **core-only basis** is a proof basis reserved for a registered first-party
  route: `bounded-proof` (the Kani check count, AD-016),
  `closed-form` (evidence the core recomputes, FR-419), `witnessed` (a witness
  the core replayed, FR-391), `exact-value` and `value-bounds` (native EN-5
  results or proofs whose certificates a core checker accepted, FR-412),
  and `zone-certified` (a certificate a core checker accepted, FR-418). A
  plugin's entry carries none.
- A **core-only cause** is an inconclusive cause that only the core's own
  replay or Kani run settles: `replay-parity` (AD-016 arrow 7), `replay-refused`
  (FR-399, and a bound `contract-counterexample` a reader cannot re-execute, FR-485) and `kani_vacuous_proof` (AD-016; a plugin's entry for a `value-validity` or `operation-contract` item may carry `kani_vacuous_proof`, FR-483). A plugin's
  entry carries none.
- A **planner-only cause** is an inconclusive cause that only the
  verification planner settles, for a planner-local item that never reaches a
  provider: `transfer-not-preserving` and `premise-unproved` (FR-380, and
  FR-488 and FR-489 through [FR-492](FR-492-planner-settlement-request.md)'s
  planner result, where `premise` is the premise slot index and `result` is
  the slot's result value, `absent` for an unfilled slot, or `assumption`
  for a premise supplied only as an assumption). No provider's
  entry, plugin or in-process, carries one.
- A **core-guard cause** is an inconclusive cause that only the producing
  core's own proof guard writes, over a provider's answer it will not accept
  on the provider's word: `provider-answer-unconfirmed{premise}`. The producer
  SHALL apply the guard to every `proved` answer of a `composition` item that
  carries `premises`, whether or not the request holds that item's component
  items. Before it reports the answer it reads, in the same request, the
  settlement of the request item that matches each `component-guarantee` entry.
  The `k`th such entry's `key` is a slot key
  ([FR-492](FR-492-planner-settlement-request.md) "Request"): item members plus
  `assumptions`. A held item matches the entry only when its own request
  identity members equal the key's item members and the key's `assumptions`
  equal the `k`th array of the composition item's declaration-derived
  `assumptions` (the same computation as FR-492 admission step 5, over the
  array the reader has already required to be the derived one). The assumption
  context is never taken from the held item, which carries none, and a held item
  is never matched by its clause node alone: an item over the same clause node
  with other identity members, or an entry whose `assumptions` differ from the
  derived `k`th array, does not match, so one proven context is never relabelled
  as another. When every entry has a matching held item settled
  `proved`, the answer stands. Otherwise the guard replaces it with
  `inconclusive`, cause `provider-answer-unconfirmed`, `premise` the `premises`
  index of the first `component-guarantee` entry, in `premises` order, whose
  matching item the request does not hold or does not settle `proved`; so a `proved`
  composition answer with a component item missing from the request is never
  reported `proved`. The cause carries no member other than `premise`, belongs
  to a `composition` item's entry only and states only that the request's own
  settlements do not confirm the provider's `proved`: it is not
  `replay-refused`, which stays the core's replay or Kani meaning (FR-399,
  FR-485), and it is not `premise-unproved`, which the planner writes about a
  premise whose own settlement is not `proved`. No provider's entry, plugin or
  in-process, carries it; a reader refuses it there
  `invalid_result`/`unknown-cause`, and on the entry of an item that is not a
  `composition` item. The schema admits the spelling on a result entry, because
  the schema cannot tell the writer; the refusal is the reader's. The guard
  confirms and adds no proof: it neither certifies, checks a certificate nor
  changes an answer other than `proved`.
- A *method-record-only spelling* is a closed spelling that only the FR-190
  model-based test record carries, because that method is not negotiated and
  no provider runs it: the inconclusive cause `no-evaluated-case` and the
  `tool-failure` defects `oracle-disagreement` and `invalid-shrink`. No
  provider's entry, plugin or in-process, carries one. The stage schema
  excludes all three, so a plugin `result` frame carrying one is refused by
  the schema before the reader runs and FR-462 settles the item `failed`
  with `tool-failure` `malformed-body`; the reader's `unknown-cause` refusal
  applies to an in-process provider's entry and to an entry given to the
  reader directly.
- A plugin's `counterexamples` entry carries a `counterexample` whose `type`
  is `assignments`, `contract-counterexample` on the entry of an
  `operation-contract` item, or `hybrid-counterexample` on the entry of a hybrid
  item (FR-193 "Solver result on the wire"), and no `transcript`. A
  `hybrid-counterexample` settles the item only after the reader's exact
  replay (FR-193 "Trace replay"); on the entry of an item that is not a
  hybrid claim it is refused `invalid-value` at `/counterexample/type`.
- An `insufficient-horizon` cause belongs to a hybrid item (FR-193 "Proof
  coverage"); on the entry of an item that is not a hybrid claim, from any
  provider, it is refused `invalid-value` at `/cause/type`.

This table lists the same closed causes as FR-272's `invalid_result` row:

| Cause | Defect | Pointer and payload |
| --- | --- | --- |
| `missing-member` | A member the entry's result or spelling requires is absent, such as a `proved` entry without `certification` | The first absent member in member-name order (RFC 8785) |
| `unknown-member` | A member the entry's result or spelling does not define is present, such as a `certification` on a result other than `proved` | The first such member in member-name order |
| `wrong-value-kind` | A member's JSON kind is not the kind its domain takes, such as a `certification` that is not a string, or an entry that is not an object | The member |
| `invalid-value` | A member of the right JSON kind lies outside its domain here, such as a `certification` other than `certified`, `uncertified` and `trusted`, a count outside 0 to 2^53 − 1, or a plugin's counterexample `type` other than `assignments` and, on a hybrid item, `hybrid-counterexample` | The member |
| `certification-mismatch` | A `proved` entry's `certification` is one of the three values but not the one the Certification table fixes for that proof | `/certification`; `expected` the fixed value, when there is one, and `actual` the received one |
| `unknown-cause` | A result cause or proof basis spelling outside the closed set ("Wire spellings of result causes and proof bases"), or outside the subset its backend and origin may send, including a core-only basis or cause in a plugin's entry, a planner-only cause, a core-guard cause or method-record-only spelling in any provider's entry, or a linked-only Verus spelling from another origin | The `type` member, or `defect` for a method-record-only defect; the received spelling |
| `measured-with-truth` | A `measured` entry carries a truth or a basis (FR-409) | The truth or `basis` member |

The reader reads an entry in this order and reports the first defect:

1. The entry is not an object: `wrong-value-kind` at `""`.
2. A result entry's `result` is absent (`missing-member`), not a string
   (`wrong-value-kind`) or not an FR-331 result (`invalid-value`).
3. A `measured` entry carries a truth or a basis: `measured-with-truth`.
4. A member the entry requires is absent: `missing-member`.
5. A member the entry does not define is present: `unknown-member`. A
   `transcript` in a plugin's `counterexamples` entry is one.
6. A `proved` entry's `certification` is not a string
   (`wrong-value-kind`), is not one of the three values (`invalid-value`),
   or is the wrong one of them (`certification-mismatch`).
7. The `basis` or `cause`, then each remaining member in member-name order,
   is read as a value.

A value is read in this order: its JSON kind (`wrong-value-kind`); for an
object with a `type` member, that member's absence (`missing-member`), kind
(`wrong-value-kind`) and spelling (`unknown-cause` for a cause or basis,
`invalid-value` otherwise); then the object's absent required members
(`missing-member`) and undefined members (`unknown-member`), each first in
member-name order; then each member's value in member-name order, by the same
rule; and for a scalar, its domain (`invalid-value`). So a `refuted` entry
carrying `certification` `7` is refused `unknown-member` at
`/certification`, and a plugin's `proved` entry carrying `certified` and a
core-only basis is refused `certification-mismatch`.

The Certification table fixes one value from the entry's `basis` and
`backend` for these proofs: `trusted` for a proof from a backend loaded as a
plugin (FR-305); `uncertified` for a Kani `bounded-proof`, a linked `verus`, a `bounded-solver` or `inductive-solver` proof and a `reduced`
proof with a `symmetry` or `partial-order` reduction; and `certified` for a
proof with basis `zone-certified`,
`closed-form`, `witnessed` or copy-swap-only `reduced` proof. That value is
`expected`. For `exact-value` and `value-bounds`, the unselected checking
policy on an admitted ordinary native EN-5 result gives `uncertified` and
forbids `certificate` and `counterpart`. A checked settled proof requires
`certified` and the requisite FR-412 certificate members. The reader SHALL
check the admitted route and policy, refuse an unchecked entry that claims
certification or carries either certificate member, and refuse a claimed
certification without the required members and checker acceptance. An
entry's backend label alone supplies no native authority. An `exhaustive`,
`bounded-complete` or `inductive` proof from a
first-party backend is `certified` or `uncertified` according to a
certificate check that the entry does not show, so the
reader admits either; it carries `trusted` only as a `certification-mismatch`
with no `expected`.

A value inside the subset its backend may send that a reader's own types
cannot hold is not an invalid result. The reader refuses it before consumption with
`unknown_required_feature`/`unsupported-feature`, the feature being the
received spelling and the scope the reader, at the point in the reading order
where it reads that value.

### Kani results

For [FR-839](../../functional/ir-proof/FR-839-check-bounded-transition-products.md) monitored or multi-step searches, the reader SHALL retain the product disposition and scope in evidence. A replayed `Falsified` maps to `refuted` with the checked trace. A completed `BoundReached` maps to `inconclusive` with `bound-reached{depth}` at the requested depth and no proof basis. A resource stop or failed unwind cannot produce `BoundReached`. The one-step operation-contract exception uses the ordinary rows below.

A Kani item settles exactly one result: from its AD-016 `KaniOutcomeKind`,
or from a failure around the run:

| Kind | Result | Cause or basis |
| --- | --- | --- |
| `Proved`, with valid reports, reachable required covers and positive successful goal checks on every required member | `proved` | basis `bounded-proof{checks}`, the checked sum of successful goal checks; certification `uncertified` (FR-354); proof `scope` |
| An otherwise clean report with no admissible input, an unsatisfied required admission cover or zero successful goal checks | `inconclusive` | cause `kani_vacuous_proof` |
| `Counterexample` confirmed by FR-485 on a linked operation-contract item | `refuted` | one canonical `contract-counterexample` entry |
| `Counterexample` reproduced on a transcript-backed route | `refuted` | the transcript position |
| A linked Kani unwinding assertion fails | `inconclusive` | bare `unwind`; the effective bound or toolchain default remains in execution evidence |
| An evaluation reaches a stop in a linked operation-contract premise, selected constraint or goal | `inconclusive` | `evaluation-stopped{where, stop}`, with the original typed stop and its evaluation locus |
| `Refused`, `InvalidInput`, `IncompleteInput` | `declined` | cause `refused`, `invalid-input` or `incomplete-input`, with the run's typed `diagnostic` |
| `Unavailable` | `unsupported` | diagnostic `unsupported_projection`/`tool-unavailable`, `detail` naming `kind`, `backend` and the `absent` solver or backend |
| `TimedOut` | `incomplete` | cause `timed-out`, the backend's own time limit; a caller's deadline is `cancelled{source}` with `source` `deadline` |
| `ResourceExhausted` | `incomplete` | cause `limit-reached{limit, value, setting}`, the setting `kani.<limit>` |
| `Cancelled` | `incomplete` | cause `cancelled{source}` |
| Replay does not reproduce the candidate violation | `inconclusive` | `replay-parity` |
| Replay refuses or the native call does not return an observation | `inconclusive` | `replay-refused` |
| a backend success that is not proof (AD-016: `tested` keeps its value) | `tested` | none; never proof evidence |
| A required check or cover summary is missing, a failed property has no attributable playback, or a plugin-wire failure occurs (FR-462) | `failed` | `tool-failure{defect}`, with the original linked failure in accounting or with `limit` and `value` for `frame-length`, `total-bytes` and `observed-memory-limit` |
| the tool becomes unavailable after a passing probe (FR-290) | `failed` | diagnostic `unsupported_projection`/`tool-unavailable` naming `kind` and `backend` |
| an IR invariant breaks while mapping (AD-016) | `failed` | diagnostic `runtime_invariant`/`established-invariant-broken` |

The producer SHALL settle reached evaluation stops and failed goals by their
applicable rules before considering vacuity. A failed goal with attributable
playback proceeds to replay even when the report has zero successful goal
checks. An otherwise clean report has no failed goal, reached evaluation
stop, unwind failure, process stop, or report defect.

For a linked item with multiple required members, the producer SHALL
consider the initial-state member first where applicable, then operation
members in declaration order. The first vacuous member remains provisional.
Continue until a reproduced violation or a decisive stop such as an
evaluation stop, unwind failure, process stop or tool failure settles the
item. If no member settles it that way, the first vacuous member settles the
item `inconclusive/kani_vacuous_proof`. Proof requires qualifying results
from every required member.

### Verus results

A linked Verus item settles exactly one result from its run or a stop around
that run:

| Verus outcome | Result | Cause or basis |
| --- | --- | --- |
| Completed and every generated obligation is discharged | `proved` | basis `verus{function, tool}`, with the actual tool version and effective ordered options; certification `uncertified` |
| Completed with an undischarged obligation and no replayed counterexample | `inconclusive` | cause `verus-obligation-unproved` |
| A counterexample is replayed by the Driver through the owner route and reproduces | `refuted` | the item's typed counterexample and replay target |
| A valid form is outside the linked Verus arm's supported scope | `unsupported` | diagnostic `unsupported_projection`/`unsupported-requested-capability`, naming the kind, form and Verus backend |
| The product's fixed solver resource limit is reached | `incomplete` | `limit-reached{limit: solver_rlimit, value: <fixed decimal string>, setting: product.verus.solver_rlimit}` |
| The configured Verus memory ceiling is reached | `incomplete` | `limit-reached{limit: memory_bytes, value, setting: verus.memory_bytes}` |
| The Verus wall-clock limit governed by `verus.wall_clock_ms` is reached | `incomplete` | bare `timed-out`, with no setting member |
| The caller cancels or its deadline expires | `incomplete` | `cancelled{source: requested}` or `cancelled{source: deadline}` |
| Verus is unavailable at the required probe | `unsupported` | diagnostic `unsupported_projection`/`tool-unavailable` |
| Verus becomes unavailable after both probes pass | `failed` | diagnostic `unsupported_projection`/`tool-unavailable` |
| The tool fails after a passing probe, or a provider invariant breaks | `failed` | the existing typed `tool-failure` or `runtime_invariant` cause |

The solver-limit value is fixed by the product and cannot be changed by a
request. A stop preserves already generated artifacts without a verdict and
does not replace another item's result.

The cause `kani_vacuous_proof` is the one vacuity cause for every provider.
An item of kind `value-validity` or `operation-contract` whose premises no
assignment satisfies settles `inconclusive` with it
([FR-483](../../functional/ir-proof/FR-483-settle-backend-items-at-the-check-arm.md)),
and a plugin's entry for such an item may carry it. The Kani report rule
above also uses it for an otherwise clean report with an unreachable required
admission cover or zero successful goal checks. A missing summary remains a
report defect.

The Kani engine name in FR-461 setting names is `kani`; the exact
probabilistic engine's is `exact_prob`.

### Linked proof preparation, stops and replay

A linked Kani `requires-bound` disposition MAY carry `bound_site`
`{type_node, domain?}`. It SHALL carry the node when the generator knows
the checked unbounded type. `domain` is the admitted `DomainKey` from the
item's unbounded domains and appears only when the selected slot identifies
one such domain uniquely. Where several match and none is selected, keep
only the type node. The reader resolves both against the same admitted item,
rejecting an unrelated node or domain at its member. Other dispositions and
process providers omit `bound_site`. A requires-bound disposition has no
`diagnostic`. An unavailable exact representation for an already bounded
domain is an unsupported disposition.

For linked operation contracts, a reached evaluation stop is a completed
observation of the evaluator stopping without a Boolean or undefined
value. The producer SHALL preserve the innermost checked `where.locus`
and the original closed `stop` arm. Use the existing diagnostic accounting
and storage payloads for denied charges, including effective setting,
configured limit and attempted charge when present. Capacity has the form
`{type: capacity, owner, required, available}`, where owner is the checked
evaluation site owning the capacity and counts are canonical u64 strings.
Refusal and fault use `{type: refused|fault, diagnostic}` with the original
FR-272 cause. A generated property that reports this stop SHALL retain
the same complete payload as native evaluation. A backend unable to retain
the payload refuses preparation. An incomplete or unattributable stop
report is a tool defect.

The first decisive event controls. An applicable cancellation, caller
deadline or enforced execution resource ceiling can stop an item even
during a probe. It follows the governing `incomplete` cause. A probe's own
availability check exhausting its separate allowance still follows
"Backend tool". During proof or replay, process timeout and resource
exhaustion retain their actual governing limit or setting. No reached evaluation
stop is translated to a process limit, false premise, undefined evaluation
or witness. The reader permits `unwind` only on host-admitted linked Kani
and `evaluation-stopped` only on the owning linked operation-contract
route. A process provider using the same backend label receives
`invalid_result`/`unknown-cause` at `/cause/type`.

For linked Kani operation-contract replay, retain any transcript as a
separate artifact for the item and member. The public `counterexamples`
entry carries solely the canonical FR-485 body with its originating
index and backend. FR-485 confirmation selects the violated clause and,
for undefinedness, separately preserves the innermost evaluation locus.
If confirmation fails or replay cannot report the observation, omit the
counterexample entry and its index. Only the host-admitted linked origin
can establish a native user-code observation.

Linked proof scope uses the actual per-member restrictions validated by
FR-196. The producer coalesces identical entries by kind and complete
locus, rejecting conflicting bounds. It orders effective ranges by the
RFC 8785 bytes of the entire locus, including any `members`, then authored
preconditions in the same order, then the selected constraint if present.
Rule premises remain attached to their generated member, outside scope.
The reader SHALL independently derive expected scope from the admitted
checked inputs and compare exact entries, bounds, loci and order. Preserve
the same scope on proof withheld for certification. No other result
carries scope.

Linked accounting carries `tool` exactly when the selected proof executable
was launched, including executed stops. A probe observation is only a
diagnostic. Before launch, omit execution version even when both probes
passed. Preserve already generated artifacts on a result-settled stop.
A settling disposition has no result, executable accounting or artifacts.

On linked operation-contract result accounting, use
`trust_assumption: "user_code_runs_as_written"` exactly when the native
runner attempted the user call, including a returned observation that
fails parity or an attempted call that does not return. Obtain it from
the runner outcome. Proof, no-call definedness, build-only failure and
pre-call rejection have no replay trust field. The reader checks the
host-admitted route and attempted-call provenance and preserves the
field when replacing a replay candidate with an inconclusive outcome.
This assumption confers no certification.

When a terminal cause omits the original detail, linked result accounting
SHALL carry a `failure_detail` with its phase and original classified
variant. The schema's closed arms define the permitted payloads. The
required details include the operation anchor for vacuity (the claim node
for a rule-only member), the
probe stage for a probe stop, the replay-runner variant and available
exit code or signal for a no-return path, and the classified defect and
member for a missing report, missing cover summary or unavailable
playback. The reader verifies the variant against the selected route,
settlement and member. Raw output and candidate observations are excluded.

An unavailable or substituted source capture that prevents the native call
settles `inconclusive/replay-refused` with
`failure_detail: {type: source_capture_refused, phase: replay_prepare}`.
This pre-call refusal carries no evaluation location, witness or replay
trust. An `exited_without_record` run retains its available `exit_code`.
The status alone establishes no observation. The reader checks these
accounting fields against admitted origin before acting on a candidate
witness.

### Proof trust report

For every settled `prove` item the host SHALL validate the terminal
`accounting[i]` as `ProofAccountingRecord` in the backend-provider schema,
including `settled_by: "disposition"` and stops before launch. The host adds
`trust_report` on settlement, independently of provider output. It is policy
metadata and requires neither a result entry nor a tool launch. Other operations
retain the ordinary `AccountingRecord` contract. A provider cannot select
the policy or establish trust by supplying its own report.

The closed `TrustReport` has six required members. `policy` is `V1`,
`version` is the ADR-005 §4 pin `0.2026.11.02.8bf68ee`, and `vstd_digest`
is the lowercase hexadecimal SHA-256 of the pinned vstd.vir bytes from the
host's sealed release manifest, available even without a local executable.
`allowed` lists all six specification names in schema order. `used`
is their duplicate-free subsequence in that order. `receipts` lists the
distinct lowercase hexadecimal SHA-256 identities of the external library
receipts consumed, sorted lexicographically. Use empty arrays for both
on non-Verus items, dispositions and stopped items. Preserve the full policy.

On admission and readback compare the report with the sealed policy and
item evidence. Reject missing, extra, reordered or mismatched data as
`invalid_result` / `invalid-value` at the offending member under
`/accounting/<i>/trust_report`. Never infer certification from this report.

### Artifacts, counterexamples and accounting

- An artifact is `{request_index, kind, identity, bytes, source_map}`:
  `kind` names what it is, such as `kani-harness` or `kani-transcript`;
  `identity` is the producer's name for it, derived from the claim identity
  (FR-196) and unique per item and kind; `bytes` uses the package spelling;
  each `source_map` entry maps the byte range `[start, end)` to a node
  occurrence. Artifacts and counterexamples are named by their zero-based
  position.
- A `counterexamples` entry is `{request_index, backend}` with exactly one of
  `transcript`, the position of the transcript artifact, and
  `counterexample`, the canonical counterexample: FR-197 canonical
  assignments `{type: "assignments", values}`, one FR-181 typed value per
  parameter node; an FR-364 `TemporalCounterexample`, whose timed steps carry
  `delay` and which carries `final_delay` for kind `time-lock` (FR-417) and
  `refinement_failure` for a refinement item (FR-379: the seven model kinds, and on a protocol abstract subject also `RefusalNotPermitted{position, label}` and `TerminalSuccessMismatch{position, direction}`, with `label` an `ObservationLabel`; none of these is a step verdict); a task-automaton deadline-miss witness is this same model-arm `TemporalCounterexample`: its `prefix` and time-divergent `loop` use source `TransitionIdentity` steps and/or typed `TaskTransitionIdentity` steps, with each task step's exact delay, and FR-364 replays the concrete miss and checked continuation before the result can be `refuted`; an FR-413
  `ProbabilisticCounterexample`; an FR-393 `GraphEvidence`; an FR-400
  `HyperCounterexample`; an FR-419 `schedulability-miss` for a refuted `schedulability` item (FR-419 "Miss counterexample"); or, on a `composition` item, an `interface-mismatch`
  ([FR-492](FR-492-planner-settlement-request.md) "Interface mismatch"):
  `{type, component, interface, premise, reason}`, `component` the peer
  component's name, `interface` the node of the peer guarantee's temporal clause, a node id resolved against the graph of that peer component's package (FR-322 "Scope"),
  `premise` the `premises` index of the `rely` or `liveness-dependency` entry
  that needs it and `reason` `absent` or `weaker`; or, on an `operation-contract` item, a
  `contract-counterexample` ([FR-485](../../functional/ir-proof/FR-485-check-operation-contract-items.md)
  "Counterexample"): `{type, obligation, violated, bound, executions}`. `backend` and `request_index` are the originating
  run identity.
- For an [FR-347](../../functional/analysis/FR-347-admit-inductive-verification.md)
  induction of property `P` with base `B`, step `S` and rank `O`, the item
  SHALL retain the claim locus of `P`. The counterexample SHALL retain its
  selected `backend` and original `request_index` and use FR-197
  `assignments`. The reader SHALL resolve the parameter nodes from the
  selected checked induction's declaration references. Exactly the sole
  parameter node of `B` identifies a base failure. Exactly the two parameter
  nodes of `S` identify a step failure. The reader SHALL bind each value by
  node identity, regardless of assignment order. Any other node set is
  invalid, including the parameter of `P`. The reader SHALL reject it
  without repairing or rebinding the assignments. No further field
  identifies the part.
  Before settling `refuted`, native replay SHALL validate the typed values
  in their declared domains and establish `B(x) ∧ ¬P(x)` for the base, or
  `S(x,y) ∧ P(x) ∧ ¬P(y)` with `O(x) < O(y)` for the step, where `x` is
  the smaller argument and `y` the next. A false property at `y` alone
  cannot establish a step failure.
- A state-graph item has one result entry over all of its claim's instances
  (FR-390). When that entry is not `proved` and is the record of an instance of
  a clause with an `over` parameter, it carries `instance`, the FR-393
  `Instance` of that binding.
- An accounting record is the item's terminal record:
  `{request_index, settled_by}`, `settled_by` `disposition` when its
  disposition settles it and no result entry exists, or `result` when its one
  result entry does. The proof basis, depth and cause FR-363 and FR-391 put in
  the terminal record are the ones in that result entry; the accounting
  record adds the run's `method` (`exploration`, `reduced-exploration` or
  `induction`), `max_depth`, `seed`, `witness_samples`, and, in fingerprint
  mode, `fingerprint` `{bits, seed, key_inputs}` where `key_inputs` counts
  every initial-state and successor-candidate state-key input occurrence,
  repeats included; the effective
  item-owned `limits` it ran under and the in-scope limits it `reached`
  ("Accounting limit scope" below), its state `constraint`,
  `warnings` (FR-369 `fairness.strong-would-exclude`,
  `memory.load-buffering-shape{load, store}` under FR-439 (each member a
  transition identity), and `cross-check-absent{tool}` for FR-349's absent cross-check) and the FR-196
  `tool` record (name, version, target, solver, bounds, options).
- For a linked SMT result, accounting SHALL carry `cross_check_tool` with
  the checked executable identity in the existing closed `ToolRecord`
  shape with `name` equal to `z3` when an authenticated alternate query for
  that item actually started after version validation. This includes
  disagreement or a stop after the alternate query started, including the
  shared caller interruption under "Backend tool". Omit it when Z3 is unconfigured,
  its probe is refused, or its query never starts. The primary cvc5 identity
  uses `tool` when its own execution starts. The tools have independent
  launch conditions. `cross_check_tool` identifies execution and carries
  no verdict. FR-349's result `cross_check` retains its existing shape and
  applicability.
- On live admission, a supplied `cross_check_tool` SHALL match the admitted
  first-party linked SMT origin and the host's authenticated evidence for
  this item's query, including its actual start after version validation
  and the checked identity. When reading a saved FSL FR-621 outcome, the
  reader SHALL check the closed `ToolRecord` shape and the first-party
  linked SMT route freshly readmitted and selected for that item. The
  saved identity is an observation only. It establishes neither launch
  authority nor any proof or verdict. The saved reader requires neither
  a separate execution receipt nor a fresh solver query and SHALL admit
  existing records that omit the member. For either reader, refuse the
  member as `invalid_result` / `invalid-value` at
  `/accounting/<i>/cross_check_tool` on a contextual mismatch. A process
  provider with the same backend label cannot supply the member.
- An `unsupported` or `invalid-request` disposition carries its FR-272
  `diagnostic`; the warning an unsupported disposition shows is that
  diagnostic.
- Where FR-410, FR-412 and FR-418 state a member's content without a
  spelling, the schema's spelling is normative: a statistical verdict's
  per-test provenance carries `first_trace_index` and `last_trace_index`, its
  `estimate` is `{value, quantile}` with `quantile` only for a quantile
  claim, and a sampled-witness step carries `scheduled`, `random` and `delay`;
  a probability certificate keys `values`, `ranking`, `policy` and each
  component's `bias` by product state key; a zone certificate's DBM entry is
  `{bound, strict}` or `"infinity"`, and its Büchi extension is `components`
  (a component index per node), `reasons` (per component) and `divergence`
  (per node, the time-divergent target node).

### Accounting limit scope

For a result-settled item, `accounting.limits` SHALL report the effective
limits assigned by the owning contract to the item's selected
producing-backend configuration and actually consumed by its verdict run,
including published defaults and checker budgets explicitly assigned to that
item kind. In particular, a task-automaton item's `temporal.limits.max_check_work`
belongs in this map, including its default, under FR-418 and FR-461.

The map SHALL NOT merge independently configured auxiliary limits or their
defaults, host compilation or provision budgets, or computed working ceilings.
Derived ceilings retain their existing attribution to the governing public
setting and value under their owning contract. `reached` SHALL name only
limits in this accounting scope. An auxiliary stop SHALL NOT overwrite a
same-named item-owned limit or mark that limit reached merely because its
counter spelling matches. Auxiliary work retains its existing counter,
configured value, setting ownership and outcome routing; this scope rule
introduces no new stop or fallback. FR-461's entry-point admission rule still
applies: registration of a setting alone does not expose its override through
the outer item's API.

For example, consider an EN-5 exact probabilistic item that uses
`exact_prob.max_automaton_states` 17 and invokes an EN-6 time-lock-freedom
auxiliary pass whose independently defaulted `zone_check.max_automaton_states`
is 1048576. The following is the `limits` fragment for that counter, with
other item-owned limits omitted from the illustration:

```json
{"max_automaton_states":17}
```

Both bounds are JSON-number `Count`s, but only 17 belongs to this map. The
auxiliary default does not replace it or independently require disclosure on
successful completion. In this route, auxiliary symbolic-state and
symbolic-transition limit stops are promoted to the existing exact product
stops; other auxiliary limit stops retain the route's reachable-or-unknown
time-lock fact. They do not all become a native limit-reached result. This
example adds no field, qualified counter name, or all-stage disclosure
contract; broader disclosure requires a separately versioned specification.

## Independently bounded load-buffering diagnostics

`request.diagnostics.load_buffering`, when present, is the caller's explicit
grant for the `memory.load-buffering-shape` producer. It contains exactly
`retained_bytes`, `scalar_limits` and `expansion_limits`. `scalar_limits`
contains exactly the eight value limits: `integer_bits`, `decimal_digits`,
`scale_expansion`, `text_input_bytes`, `text_scalars`, `normalized_scalars`,
`unit_edges` and `value_occurrences`.
`expansion_limits` contains exactly `max_candidates`. Every grant member is
a canonical unsigned 64-bit decimal string (`U64String`); zero is a valid
allowance. There is no omitted-member default or private diagnostic grant.
The same typed grant is supplied to an in-process provider.

One independent diagnostic owner holds the request-wide byte reservation,
shared by all its diagnostic items, invocations and contexts. It is never
recreated per item or context. Storage is reserved before growth and released
when data is dropped; retained logical size includes spilled keys. The eight
value limits bound semantic values and do not accumulate work. `max_candidates`
bounds candidates generated by one expansion and resets for each expansion.
Retention uses `analysis.retained_bytes`
and value limits use their named settings under this diagnostic owner,
separate from every verdict owner (FR-461).

When this grant is supplied, each supported protocol item on which the
load-buffering pre-check applies and whose result settles SHALL carry
`accounting[i].load_buffering_diagnostics`. This is the one stream for that
item's required diagnostic frontier, with exactly `owner`, `status`,
`warnings`, `usage` and, only when incomplete, `cause`. `owner` is exactly
`memory.load-buffering-shape`. `warnings` is an array, possibly empty, of
the existing closed `memory.load-buffering-shape{load, store}` Warning
entries; both endpoint transition identities are preserved. `usage` holds
`retained_bytes` as `U64String`: the actual retained reservation of the
request's diagnostic owner at this stream's settlement. Snapshots follow
settlement order and are not summed. This value does not exceed its matching
grant.

`status: complete` means the item's entire required load-buffering frontier
was exhausted; it carries no cause. Complete with an empty array establishes
no shape in that completed scope. `status: incomplete` means that frontier
was not exhausted and requires its actual structured cause, even when the
warning array is empty. Already validated pairs survive an incomplete stop.
A zero grant completes only when no charge against it is owed; it does not
authorize skipping required work. An unavailable initial, historical or
continuation context is incomplete, never an empty complete result, Boolean
answer, unsupported verdict or internal fault.

The diagnostic cause is exactly one of:

- `limit-reached{limit, value, setting, attempted}` for a candidate or
  retained-byte denial: the exact native limit and existing dotted setting,
  configured cap `value` as `U64String`, and denied attempted total as
  canonical nonnegative `Decimal` (which may exceed u64).
- `limit-stop{cause, setting, bound, needed, unit, where, call_stack[, position]}` for a semantic
  value, search, live-frame or input limit. For an operation-origin stop,
  `where` SHALL carry the operation's source `locus`; a position-only context
  is not a source location. `needed` is the closed tagged
  exact/lower-bound/unrepresentable form with its numeric size when known.
- `physical-stop{physical: {class, setting, bound, requested, unit}, where, call_stack[, position]}`
  for workspace/storage admission denials. This projects a nested
  `PhysicalStop` under the top-level `Physical` stop; `class` is `workspace` or
  `storage`, and physical stops do not carry a semantic `cause` or `needed`.
  Deadline and cancellation are represented by the `cancelled` case, never
  disguised as a shortage of work.
- `cancelled{source[, where, call_stack, position]}` with `source` exactly
  `requested` or `deadline`, preserving stop context when observed inside a
  nested operation as well as the cancellation source under diagnostic
  ownership, whether local or forwarded from the request.
- `refused{diagnostic}` containing the actual catalogued FR-272
  `DiagnosticCause`; this leaf does not itself express warning completion. The
  `invalid_model_transition` family preserves FR-272's original closed native
  variant and typed constructor site/index, or the genuine absence of a site
  for `noncanonical-identity`. It is a refusal, never a `native-stopped` fault.
  The schema SHALL enforce that family's closed causes and payloads, including
  when it is nested in diagnostic warning completion. This adds no verdict
  cause, changes no verdict or warning identity, and does not relabel existing
  input-byte or allocation causes.
- `native-stopped{outcome, diagnostic[, where]}` for a native admission
  incomplete/fault or a catalog-only evaluation/expansion stop not represented
  by the precise arms above. `outcome` is exactly `incomplete` for native
  admission incompleteness, `fault` for an actual native fault, or `stopped`
  for a native catalog-only stop. The existing `DiagnosticCause` preserves
  the original code, cause and structured detail without changing its
  class: for example `incomplete_population`/`incomplete-scope` or
  `missing-required-artifact` with population and path, or
  `runtime_invariant`/`established-invariant-broken` with any native data.
  Where known, `where` retains the existing evaluation-point envelope.
  This is diagnostic stop ownership only: neither native fault nor admission
  incompleteness settles or changes the semantic verdict. It is not a
  fallback that relabels a refusal, precise budget/cancellation/undefined
  cause or unavailable producer context.
  An admission-incomplete record retains its original named fields in
  `diagnostic.detail` and its ordered native path as `diagnostic.detail.path`,
  present even when empty. Each path step uses the FR-207 tagged subset:
  exactly `{tag: field, name: <exact string>}`, `{tag: option_value}` or
  `{tag: index, index: <U64String>}`. The provider's exact-u64 spelling for
  the index preserves every native index under JSON canonicalization.
  Field `"0"`, index zero and an option-value traversal remain distinct;
  a pointer/display string is not this path. Native fault data retains its
  stage, invariant and any named or kernel payload under the catalog-owned
  diagnostic detail. Consumers reuse one declared typed conversion for
  these native records; they do not reconstruct the data from display text.
- `semantic-incomplete{code, cause, fields, location, value_path}` for a
  source semantic-incomplete result admitted under another requirement, when
  the diagnostic evaluator encounters that result while visiting its frontier.
  This is distinct from `native-stopped`: it preserves the original semantic
  result, not the diagnostic evaluator's stop. The payload is exactly
  FR-323-AC-52's closed `semantic_incomplete` record: `code`, `cause`, `fields`,
  `location` and the complete FR-207 `value_path`, retaining their original
  typed values. `location` is FR-323's `ExpressionLocation` (`declaration` plus
  ordered child-index `path`), not FR-331's source-map `Locus`; optional `where`
  remains the independent diagnostic-evaluation point. The value path includes the selected observation identity, typed root
  subject, and ordered typed steps; it is not reduced to the native admission
  path subset or a rendered pointer. The diagnostic stream remains
  `incomplete`; the enclosing verdict and its accounting remain unchanged.
  The strict wire reader checks the FR-207 shape and the FR-145 identity
  (`unavailable_observation` / `missing-required-valuation`), including that
  the path is rooted at `q` and ends in the index of the unavailable occurrence;
  it does not reinterpret the value as a native admission stop.
  Because these provider frames are RFC 8785 canonical JSON, every source
  `usize` in the path or expression location is written as a JSON integer
  through `9007199254740991`, and as a canonical `U64String` above that bound
  through u64::MAX. The strict reader rejects an unsafe JSON number and a
  decimal string for a value in the safe-integer range, then reconstructs the
  original source integer exactly.
- `non-boolean{where?}` for the distinct, payload-free native `NotBoolean`
  outcome when a diagnostic clause produces a value that is not Boolean.
  The optional existing evaluation-point envelope retains a known locus.
  It is never Boolean false, a fabricated catalog refusal or an internal
  fault, and does not change the verdict.
- `undefined-evaluation{where, cause[, detail]}`, reusing the existing
  evaluation locus and undefined reason. A payload-free native reason omits
  `detail`; a native catalog `UndefinedRecord` with fields preserves every
  field in `detail`, a nonempty object of the exact catalog-owned string
  payloads. The diagnostic producer must retain that record before a Boolean
  adapter can discard it. Readers validate payload names against the catalog.
  Ordinary verdict `UndefinedEvaluation` remains unchanged.
- `context-unavailable{reason[, where]}` with `reason` exactly
  `dependency-unvisited` or `required-producer-context-unavailable`:
  the required dependency has not been visited, or its required producer
  frame is unavailable. Where the native locus is known, `where` is the
  existing evaluation-point envelope. These availability cases do not
  exclude any admitted source/package construct; native false after
  exhaustive evaluation completes empty. A native budget, cancellation,
  refusal or undefined stop keeps its own cause above instead.

All objects are closed. `limit-reached` here is a diagnostic-owned shape;
the existing verdict `LimitReached{limit, value, setting[, required]}` is
unchanged. The schema fixes structure and owned spellings; readers also
check catalog membership, applicability, grant/usage and native cause parity.

The caller SHALL supply the explicit shared grant before dispatch for a
route requiring this diagnostic pre-check, including eligible RA protocol
items. A missing grant on such a route is an invalid request, never permission
to disable required warning work or mint a private default. Legacy requests
without required diagnostic work remain structurally admitted without a
grant. Without a grant the stream is absent and establishes no completion
fact; legacy Warning entries remain admitted. With a grant, nonapplicable items
and disposition-settled items have no stream. Applicable items may not omit
it, including when no context is available. For a new stream, load-buffering
entries are retained there rather than duplicated in `accounting.warnings`.
That existing list continues to carry fairness and cross-check warnings.
Load-buffering completion certifies neither producer, and absence or
emptiness of that list is no load-buffering completion evidence.

Diagnostic work and stops SHALL change no verdict, value, label, proof
basis, counterexample, evidence, endpoint identity or verdict usage. The
native verdict, obligation and request semantic identities exclude the
diagnostic grant, cancellation, stream and usage. Genuine verdict-phase
cancellation retains its existing authority; a stop observed only during
diagnostic work cannot become a verdict stop or failure. Provider schema
qualification alone does not qualify downstream strict reading or reporting.

## Identity and validation

For framed provider requests, request identity includes the capability vocabulary, manifest, package, the request's `memory` selections ([FR-434](../../functional/memory/FR-434-select-memory-models-for-parallel.md)), each item's claim, extent with its proof bounds, options and limits (a `value-validity` or `operation-contract` item's `check.limits`, FR-483), each item's kind, extent classification, `requirements`, named backend and candidates, each `operation-contract` item's `correspondence` (FR-490), each `composition` item's `premises` and `assumptions` (FR-491), each temporal item's subject, `abstract_subject`, item kind, `stutter_closure`, fairness set, `max_depth`, `limits` and `smt_encoding` (FR-368), the `witness_samples` and `seed` of a state-graph item, each item's `fingerprint` and `spill_memory_ceiling_bytes` when present, and each item's symmetry declarations, partial-order selection and model-check `reductions.constraint`; the selected reduction is also recorded in the item's terminal record. A different temporal horizon or deterministic budget can produce a different result, so a result belongs to exactly one request identity; a wall-clock setting, a hybrid item's `hybrid.limits.max_solver_time` or a temporal item's `temporal.limits.max_solver_time` (FR-368 "SMT solver budgets"), is outside it. Result identity includes artifacts and results. The in-process form has no request identity and never reuses results, as specified above.
Unknown contract versions, missing required properties, duplicate keys,
out-of-domain values and non-canonical encodings refuse before consumption; in a result entry or a `counterexamples` entry, a missing or unknown member and a value of the wrong kind or outside its domain refuse with the `invalid_result` causes of "Result entries". A `capability_vocabulary` other than `filament.capability-kind/v1`, or none, refuses the envelope as `invalid_capability`/`unknown-vocabulary`.

A backend's manifest identity is its complete admitted descriptor, compared
componentwise: for a process provider, the descriptor at `/manifest/0` of its
`hello` body; for a linked or in-process provider, the descriptor its manifest
gives. Every member the descriptor carries, `tool` included, is part of it, and
the enclosing array, the stage, the registry snapshot and the request are not.
The backend identity, the `BackendId`, is the `backend` member alone, so a
change to any other member, `tool.version` included, makes the manifest
identity unequal and leaves the `BackendId` unchanged. No manifest hash is
computed.

## Protocol-analysis counterexample body

When a `local-projection` or `realizability` analysis returns a decisive
refutation, the producer SHALL emit the complete typed counterexample as a
`CounterexampleEntry.counterexample` of the `CanonicalCounterexample`
alternative `ProtocolAnalysisCounterexample`, and make the result entry's
`counterexample` index name that entry. The entry keeps the originating
`request_index` and `backend`. This body is separate from the
[FR-352](../../functional/foundation/FR-352-mint-native-run-result-witness-wire.md)
protocol-analysis result record: that record continues to exclude the body;
its serialized bytes are not a counterexample body.

Every body has `type: "protocol-analysis-counterexample"` and exactly one
of these closed `kind` alternatives (the common `type` and `kind` members
are omitted from the field column):

| `kind` | Fields |
| --- | --- |
| `indistinguishable-histories` | `key`, `role`, `history_a`, `history_b`, `action_a`, `action_b`, `obligation`, `separating_witness` |
| `environment-defeat` | `key`, nonempty `defeats_per_branch` (each entry exactly `{play}`), `obligation`, `separating_witness` |
| `projection` | `key`, `role`, `decision`, `separating_witness` |

`key` carries the complete structural key of FR-352 "Protocol-analysis
result" and FSL FR-572, not a digest, typed-value wrapper or reduced copy.
Its `kind` is `realizability` on the first two alternatives and `projection`
on the third. Inside this new counterexample member, every unsigned 64-bit
quantity whose domain can exceed 2^53-1 SHALL use `U64String`: a canonical
decimal string from `"0"` to `"18446744073709551615"`, with no sign and no
leading zero except `"0"` itself. This includes the key's
`bounds.max_depth`, `bounds.max_history` when present, each channel's
`delivery.lower` and `delivery.upper` when `kind` is `between`, and
`capacity.value` for `literal` or a bound `symbolic` capacity. An unbound
symbolic capacity still has `value: null`. The strict reader SHALL refuse
a JSON number in any such position, a noncanonical string or a value above
the unsigned 64-bit maximum. The same string rule covers play indices,
instance ordinals and maxima below. Existing structural keys outside this
new member retain their existing number spelling; no general numeric
policy changes. Premise order, absent versus stated-empty premises and
explicit `null` values retain the existing key contract. `role`,
`obligation` and all node members below use the existing `NodeId` object
form; its bounded ordinal keeps its existing spelling.

A play is exactly `{initial, steps}`. `initial` names the initial state in
the native system's canonical initial order. Each ordered step has exactly
`successor` and `transition`, plus `send_record` on a send step only:
`successor` names the successor in the native system's canonical successor
order before that step;
`transition` is the existing
[FR-426](../../functional/protocol/FR-426-apply-protocol-steps.md)
canonical `protocol-transition` identity, including every identity member;
and `send_record` is the separately carried canonical FR-426 send record
on a send step, including payload, outcome, displacements and interval
counts, and is absent on every other step, as FR-433 requires; `null` is
refused. The transition identity does not contain the send record. `initial` and `successor` use the existing
`U64String` canonical decimal spelling, not JSON numbers. An empty play
retains its initial state and empty `steps`.

A strategy action is exactly `{kind: "send", node}`,
`{kind: "receive", peer}` or `{kind: "end"}`. A projection's `decision`
is exactly one of:

- `{kind: "choice", choice, owner, cases, paths, actions}`, preserving
  the native two sides in order: `cases` contains two distinct case-body
  node ids; `paths` contains the two ordered port-reference arrays; and
  `actions` contains two projection actions, each nullable for branch end.
- `{kind: "acting-instance", event, owner, instances, maximum}`,
  preserving the two distinct live instance ordinals, their authored role
  maximum and the event that the environment schedules. `owner` is
  `{kind: "environment"}` here. `instances` and `maximum` use `U64String`.

An owner is `{kind: "role", role}` or `{kind: "environment"}`. A port
reference is `{node, port}` with `port` `enter` or `exit`. A projection
action is exactly `{direction, peer, message_type, at}` with `direction`
`send` or `receive` and `at` a port reference. These fields preserve the
native decision evidence; no projected graph is synthesized in its place.
`separating_witness` is the existing protocol-family FR-351/FR-352 wire
record: exactly `deciding_element`, `value_path` and `trace_position`,
without `quantifier` or `index`; the deciding element is canonical node-id
text, the value path has the request's assessed root verbatim and no steps,
and the position is `U64String`.

The strict reader SHALL refuse unknown kinds or members, duplicate members,
missing required members, `null` except in the explicit nullable positions,
noncanonical numeric spellings, malformed node ids, keys, identities, send
records or witnesses, and a result index outside `counterexamples` or an
entry associated with another requested item or backend. It SHALL verify
the key matches the requested analysis and the body's kind, the role names
a role of that analysis (and equals the projection key's selected role),
and the witness's assessed root, deciding node and indexed event agree with
the typed counterexample. Every play's initial and successor index must be
in range, its transition and send record must equal the selected native
successor, and its length must satisfy the key's horizon. Unknown,
step-inapplicable or omitted transition and send-record members are refused
by their existing canonical codecs, even where the envelope schema leaves
those existing subformats to native validation.

Before settling `refuted`, the native owner SHALL replay the complete
body and reproduce the decisive refutation under the same key and premises.
For `indistinguishable-histories`, both histories must have equal local
observations for the named role yet require disjoint actions; the two
encoded actions must be those required at the respective histories and the
named obligation must be violated. For `environment-defeat`, every owner
branch is represented exactly once in native branch order and every play
reproduces defeat of its named obligation; the nonempty array alone does
not establish completeness. For a projection choice, the two paths start
at the recorded choice and reach their recorded divergent actions or branch
ends, the owner and case nodes match that choice, and the actions do not
merge under the selected projection rules. For an acting-instance decision,
the distinct ordinals are live and below the authored maximum and the event
is the recorded ambiguous acting-instance decision. Witness positions index
the ordered event sequence specified by FSL FR-574, using the existing
native position convention (including position zero
when that convention assigns zero to an empty prefix); the reader refuses
any other position.

Schema validation checks the authored shapes, not native reachability,
observation equivalence, disjointness, branch coverage or refutation truth.
The positive protocol-analysis vectors are structural envelope fixtures;
the native owner supplies replay evidence against an actual checked protocol.
Reader and replay validation remain required for in-process results and
plugin result frames alike. Existing frame byte limits and the analysis's
configured replay/evaluation work limits apply before allocation and during
validation; exhausting them follows the existing incomplete/failure contract
and never yields a decisive refutation from unchecked evidence.

### Protocol refinement and composition slot metadata

A refinement item's `temporal.abstract_subject` may carry the existing strict
FR-520 protocol selection as `protocol`. It retains the declared abstract
owner and clause, selected instance, capacities and role bindings as
FR-368-AC-28 requires. The closed temporal subject gains no component-owner
or assumption members: FR-492 slot identities carry `component_package` and
`assumptions` separately, while complete premise request items retain their
original temporal subjects and settings unchanged.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-331-AC-1 | Negotiation completes before artifact emission. | Analysis |
| FR-331-AC-2 | An item settled `unsupported`, `requires-bound` or `invalid-request` emits no artifact; a tool-absence item keeps the artifacts it emitted before the probe, and they carry no verdict. | Analysis |
| FR-331-AC-3 | Every returned counterexample replays through the native owner with the same verdict. | Analysis |
| FR-331-AC-4 | `negotiate_*` settles each item from its `candidates` and extent classification under FR-290: unknown-backend, inconsistent candidates, an absent extent classification, and more than one candidate with no named backend settle `invalid-request`; an empty set settles `unsupported` with a warning naming the item's kind; a single candidate settles through its negotiation arm. A request item without `candidates` refuses before consumption. | Test (TC-271) |
| FR-331-AC-5 | Two requests whose items differ only in `candidates` have different request identities, and candidates serialize ordered by identity under every registration order. | Test (TC-271) |
| FR-331-AC-6 | A tool-absence `unsupported` result keeps the item's `supported` disposition, is the item's one terminal accounting record, and names the capability kind and backend. | Test (TC-271) |
| FR-331-AC-7 | An envelope whose `capability_vocabulary` is not exactly `filament.capability-kind/v1`, or is absent, refuses as `invalid_capability`/`unknown-vocabulary` with none of its kinds read. | Test (TC-271) |
| FR-331-AC-8 | A Kani run reporting success with zero SUCCESS checks retains an `Inconclusive` `KaniOutcome`. That run and a `value-validity` or `operation-contract` item whose premises no assignment satisfies (FR-483), record the item's result as `inconclusive` with the typed vacuity cause `kani_vacuous_proof`, never as `proved`, and this cause is not a new result value. | Test (TC-274) |
| FR-331-AC-9 | A `counterexamples` entry names exactly one of the transcript's `artifacts` entry or the canonical assignments of a counterexample with no transcript, never both; a transcript-backed entry's assignments are its decode of that entry and are not separately stored. | Test (TC-275) |
| FR-331-AC-10 | A supported item whose Kani run ends `Refused`, `InvalidInput` or `IncompleteInput` records exactly one terminal result `declined` with a typed refusal cause; a supported item whose Kani run ends `Unavailable` records exactly one terminal result `unsupported` with a typed unavailability cause naming the capability kind, the backend and the absent solver or backend identity. | Test (TC-276) |
| FR-331-AC-11 | A temporal item over a model subject carries `subject`, `item_kind`, `fairness`, `max_depth` for a bounded search and `limits`, and its terminal record carries its proof basis or cause; two requests differing only in `subject`, `item_kind`, `fairness`, `max_depth` or one `limits` member have different request identities, and a result recorded for one is not reused for the other. | Test (TC-302) |
| FR-331-AC-13 | A completed statistical item records `measured` with its decision and `StatisticalVerdict` and no truth or basis; no `measured` result is counted as `proved`. | Test (TC-358) |
| FR-331-AC-14 | A `probabilistic-satisfaction` request item carries exactly one evidence kind with the settings and limits of that kind, and each limit it omits takes its published default. | Test (TC-353) |
| FR-331-AC-15 | The schema admits a `proved` `exact-value` result with `uncertified` certification and no certificate or `certificate_check` when both selectors are omitted. Evidence writing alone emits the selected certificate; checking alone consumes `request.items[].probabilistic.certificate`, emits no `certificate`, and records `certificate_check` with the supplied identity, selected checker and accepted or typed rejection result. When both are selected, the emitted certificate and supplied check input are independent, and each uses its selected profile; a receipt joins to the supplied input and never asserts that a separately emitted document was checked. An accepted receipt certifies a proved result only; a computed refutation may retain an accepted receipt without certification. A partial lower value-bounds interval may omit output documents when writing is not selected and may become certified from an accepted selected check without emitted documents; a complete certified interval requires its emitted lower/upper pair until request-side pair checking is specified. If documents are written, a complete interval emits a correctly paired lower/upper certificate, and a partial interval emits only a lower certificate. A `zone-certified` result carries its required certificate; `closed-form` carries its evidence. | Test (TC-363, TC-371, TC-372, TC-431) |
| FR-331-AC-16 | Each proof basis and cause of a probabilistic, timed or real-time result is emitted with exactly its spelling in the wire-spelling table, and a result carrying another spelling is refused `invalid_result`/`unknown-cause`. | Test (TC-358) |
| FR-331-AC-17 | A state-graph item's `temporal` member carries `witness_samples` and `seed` and its `limits` carry `max_walk_steps`, each taking the provider's published default when the request sets none; two requests differing only in `seed`, `witness_samples` or `max_walk_steps` have different request identities; a hyper item's `limits` carry `max_witness_set` and `max_relation_tuples`. | Test (TC-336, TC-339) |
| FR-331-AC-18 | A request's `package` is the unpadded base64url spelling of the RFC 8785 bytes of its checked package and decodes to exactly those bytes; a padded or standard-alphabet spelling, nonzero trailing bits, a length of 1 modulo 4, an absent `package`, and a `package` that is a JSON value each refuse before consumption. | Test (TC-431) |
| FR-331-AC-19 | Every positive vector of `proposals/backend-provider-v1/vectors.json` is admitted by its schema, each owned member it lists exists, and every adverse vector, a single-member change of a positive one, is refused: an unknown contract version or vocabulary, an extra or missing member, an out-of-vocabulary value, a cause or basis outside its result's closed set, and a counterexample entry naming both or neither arm. A `not-markov` cause admits count 0 with an empty post-state array and a count of at least 2 with exactly two distinct post-states; it refuses count 1 and a count/array length mismatch. | Test (TC-431) |
| FR-331-AC-20 | The Kani vectors carry an admitted result entry for each of the Kani results table's seventeen rows, with separate entries for each of the three `declined` causes. The exact census contains nineteen result, cause and witness combinations across the eight results a Kani item can settle. Changing a row's cause or diagnostic to one outside its result's closed set is refused. | Test |
| FR-331-AC-21 | Every `ProofBound` carries the `kind` of the domain it bounds, from the ADR-014 domain-kind vocabulary shared with an unbounded extent's `domains`, and a bound matching that kind; a `ProofBound` without `kind`, with a kind outside the vocabulary, with a non-boundable kind or with a bound of another kind refuses before consumption: of the seven kinds and three bound types, exactly the pairs `collection` and `population` with `cardinality`, `integer` with `integer-range` and `recursive` with `depth` are admitted. | Test (TC-431) |
| FR-331-AC-22 | The manifest schema applies FR-290's `domains` registration rule to every descriptor: one whose `domains` is present and empty, holds a non-boundable or unknown kind or repeats a kind is refused whatever modes it advertises, one that advertises a `bounded` mode without `domains` is refused, and one that advertises only `unbounded` modes is admitted without `domains`. | Test (TC-431) |
| FR-331-AC-23 | Every `proved` result entry carries exactly one `certification`, `certified`, `uncertified` or `trusted`: an `exact-value` whose independent check was explicitly selected and accepted, a checked `value-bounds` and a checked `witnessed` proof, and an SMT `bounded-complete` proof whose certificate the core verified, carry `certified`; an `exact-value` without an accepted selected check, a Kani `bounded-proof`, a linked `verus` proof, a symmetry-`reduced` proof (copy-swap with symmetry), a partial-order-`reduced` proof and an SMT `inductive` proof with no verified certificate carry `uncertified`; a plugin proof carries `trusted`. A `proved` entry without `certification`, a Kani `bounded-proof`, linked `verus`, `reduced` proof with a `symmetry` or `partial-order` reduction or `bounded-solver` proof carrying `certified`, one with another value, and a `certification` on any other result are refused. | Test (TC-431) |
| FR-331-AC-24 | A `certificate-rejected` cause is admitted with each locus form of the Certification table: each query part, `unrolling`, `base`, `step` and `step/<r>` with `r` `"2"`, `"6"` or `"18446744073709551615"`; a proof step `{part, index}` with index `"0"`, `"41"` or `"18446744073709551615"`, and one whose part is `step/4`; a product state; a hyper product state with and without its automaton key and with a witness set; a state, and under `malformed` a state record in another FR-201 domain such as `package-fingerprint`; a state-graph entry; each simulation-step form, with `null` `edge` and `verdict`, with an `edge` and `null` `verdict`, and `step-fails` carrying every listed step-verdict kind; a zone node, edge and component; and a certificate member. Every `StepVerdict` arm has a positive case, including `NoAbstractMatch` with its required transition, both timed kinds, the `Undefined` and `UndefinedContract` step forms, all listed undefined loci and causes, and all three `Undetermined` causes. A position-only `NoAbstractMatch`, a timed kind without its required nonempty name, an unlisted liveness or protocol-terminal kind, an unknown member, an undefined evaluation without `state_key`, a cause outside its closed set, or a JSON-number position is refused. An `at` that is an unknown part, an empty string or an empty object; a query part `step/`, `step/02`, `step/18446744073709551616`, `unrolling/2` or `base/0`; a proof step with an unknown part, a part `step/-1`, without `part` or `index`, with another member, or whose `index` is a JSON number, `"-1"`, `"18446744073709551616"` or `"041"`; a product state whose automaton key is padded or whose model state is a bare `state` member; a hyper product state with no states; a state whose `key` is not a `StateKey` under any rule but `malformed`, or that is a bare `state` member; an entry whose index is a JSON number; a simulation step without its `null` `edge` or `verdict`, a `post-differs` with a `null` `edge` and a `step-fails` with a `null` `verdict`; and a negative zone node are each refused. Across every digit position of `18446744073709551615`, and lengths up to 21 digits, an `index` is admitted exactly when it is the canonical decimal spelling of an unsigned 64-bit integer. | Test (TC-431) |
| FR-331-AC-25 | A `certificate-rejected` cause is admitted with each rule at a locus listed with it, `not-refutation` and `malformed` at a query part included. An independent finite inventory enumerates all 38 owned rule spellings and equals both the schema's rule set and the positive-vector rule set; removing a rule from both fails that comparison. A rule outside the closed set, such as `state-missing`; a rule written as its variant name, `QueryMismatch`; and a rule at a locus not listed with it are each refused: `query-mismatch` at a proof step, `proof-step-invalid` at a query part, `bad-state` at a hyper product state, `witness-fails` at a state, `rank-broken` at a zone node, `bad-state` at a zone component, `rank-missing` at a certificate member, `bad-state` at a state-graph entry, `initial-mismatch` with an `edge`, `post-differs` without an `edge`, and `step-fails` without a `verdict`. | Test (TC-431) |
| FR-331-AC-26 | A reader consuming a `certificate-rejected` cause binds it to the request's admitted checked claim and the checker that claim's classified form resolves, and refuses before consumption a rejection whose rule and locus do not belong to that checker, such as an `inequality-fails` cause on an EN-1 temporal claim or a model-only `successor-missing` for the FR-338 product-state checker, and one whose request, claim or checker context is absent, conflicting or ambiguous. A rejection whose rule and locus belong to the resolved checker is consumed as that certificate rejection and keeps its rule and locus. The global schema admits each such pair on its shape alone, so the schema run does not discharge this criterion. | Inspection (TC-431) |
| FR-331-AC-27 | The schema keeps the identities the checkers name distinct: an HP-3 key for zero universal variables carries a present empty `states` tuple with both empty and nonempty witness sets, and absent `states` or an absent HP-3 `witness_set` is refused; an HP-1 failing transition tuple carries every edge's pre-state, transition identity, post-state and result in binding order, and a missing edge member, a protocol transition and a state-only projection are refused; an FR-412 rejection and each keyed certificate member carry the complete probabilistic product key, so two product states with equal model states and different monitor, accumulator or pending components stay distinct. | Test (TC-431, TC-363) |
| FR-331-AC-28 | A model-subject item with no initial state, and one with zero instances, each record `inconclusive` with the cause `no-initial-state` and `no-instance` respectively, spelled exactly so; the temporal-outcome vector carries a result entry of each, and a `no-instances` spelling is refused. | Test (TC-431) |
| FR-331-AC-29 | A hybrid item's solver that exhausts `hybrid.limits.max_solver_steps` records `incomplete` with `limit-reached` whose `limit` is `max_solver_steps` and whose `setting` is `hybrid.max_solver_steps`; one that exhausts `max_solver_time` records `incomplete` with `timed-out`; a `limit-reached{limit: max_solver_time}` or a `time-limit` cause on a hybrid item is refused `invalid_result`/`unknown-cause`; a fractional `max_solver_time`, a zero budget, an unknown `hybrid.limits` member and an empty `hybrid` or `limits` are refused before consumption; two requests differing only in `max_solver_time` have equal request identity. | Test (TC-373) |
| FR-331-AC-30 | The descriptor schema admits `memory_models` as a nonempty duplicate-free subset of `sc`, `tso` and `ra` on a descriptor that advertises `temporal-satisfaction`, and refuses an empty `memory_models`, a repeated or unknown model, and `memory_models` on a descriptor that does not advertise `temporal-satisfaction`. | Test (TC-431) |
| FR-331-AC-31 | An accounting record whose `warnings` hold `{code: memory.load-buffering-shape, load, store}` with `load` and `store` transition identities is admitted; one missing `store`, one with an extra member and one with a `load` that is not a transition identity are refused. | Test (TC-431) |
| FR-331-AC-32 | A temporal request item whose `extent` is `unbounded` with an `infinite-trace` domain, `finite_bound_available` false and no `bounds`, and whose `subject.proof_bounds` holds a `population` `cardinality` bound, is admitted by the request schema; the same item with `subject.proof_bounds` empty is also admitted. That the bound moves nothing into `extent.bounds` and changes neither the classification nor `finite_bound_available` is an obligation of the request's producer, which this wire criterion does not check. | Test (TC-431) |
| FR-331-AC-33 | An in-process request holds the manifest, `deadline_ms`, items, checked package and subject binding as typed values; its results carry the members a process provider's do; two in-process requests of the same items run the engine twice and the second result comes from the second run; an item of a process provider over a checked package that `package` refuses to emit settles `unsupported` with `unsupported_projection`/`unsupported-requested-capability` naming the kind, the backend and that the package is not emitted, with no frame written; and a request frame of the same items without `package` refuses before consumption. | Test (TC-220) |
| FR-331-AC-34 | A reader refuses each of these before consumption with the `invalid_result` cause given, naming the pointer given: `certification-missing`, `missing-member` at `/certification`; `certification-on-refuted`, `unknown-member` at `/certification`; `certification-other-value`, `invalid-value` at `/certification`; a `proved` entry whose `certification` is `7`, `wrong-value-kind` at `/certification`; `certification-reduced-certified`, `certification-bounded-solver-certified` and `certification-symmetry-certified`, `certification-mismatch` at `/certification` with `expected` `uncertified` and `actual` `certified`; a plugin's `proved` entry carrying `certified`, `certification-mismatch` with `expected` `trusted`, also when its basis is core-only; a `refuted` entry carrying `certification` `7`, `unknown-member` at `/certification`; a plugin's `proved` entry carrying `trusted` and a `closed-form` basis, `unknown-cause` at `/basis/type`; a plugin's `inconclusive` entry with cause `replay-parity`, `unknown-cause` at `/cause/type`; a plugin's `counterexamples` entry whose `counterexample` is a `TemporalCounterexample`, `invalid-value` at `/counterexample/type`; a plugin's `hybrid-counterexample` on a hybrid item admitted and passed to FR-193 exact replay, and the same on an FR-468 refinement item, `invalid-value` at `/counterexample/type`; and a plugin's `counterexamples` entry carrying canonical assignments and a `transcript`, `unknown-member` at `/transcript`. A first-party `exhaustive` proof carrying `uncertified` is admitted. A plugin's proof basis or inconclusive cause that a plugin may send but that is outside the reader's types is refused `unknown_required_feature`/`unsupported-feature`, not `invalid_result`. The schema refuses each vector on its shape alone, so the schema run does not discharge the cause. | Inspection (TC-431) |
| FR-331-AC-35 | Withdrawn: the `stale-dependency` cause is removed; replay recompiles the supplied inputs and compares nothing against a supplied package. | Withdrawn |
| FR-331-AC-36 | Withdrawn: the content-hash identity (package id, node key, digest or stale comparison) this criterion tested is removed. | Withdrawn |
| FR-331-AC-37 | The schema refuses a descriptor without `tool` at the manifest and request stages, including linked Kani and Verus snapshot descriptors and a pure engine's snapshot descriptor; refuses a `tool` without `name` or `version`, with an empty `name` or `version`, with another member (including a `build`), or that is a string or `null`; and admits a pure in-process engine's descriptor whose `tool` names its implementing crate and version. Both linked Kani and Verus request-stage snapshot descriptors carry `filament-contract-codegen` at its package version from the producer's build; `verus-linked-request` is admitted and `snapshot-verus-without-tool` is refused. A process snapshot retains its provider's `tool` from `hello`. Two admitted descriptors that differ only in `tool.version` have unequal manifest identities and the same `BackendId`. | Test (TC-431 BP-89) |
| FR-331-AC-38 | Withdrawn: it compared the version the executable reports with the descriptor's recorded version, a recorded-version check, and EB-08 of TC-226 (the result cache it served) is withdrawn. | Withdrawn |
| FR-331-AC-39 | A `proved` result with `cross_check` `{"tool": "z3", "verdict": "proved"}` and one with `{"tool": "z3", "verdict": "refuted"}`, each `certified`, are admitted; `cross_check` on a `refuted`, `inconclusive` or `failed` result, a `cross_check` missing `tool` or `verdict`, with a `verdict` outside `proved`, `refuted` and `inconclusive`, or with another member, is refused before consumption. `cross_check` on a plugin's `trusted` `bounded-complete` proof (`cross-check-on-trusted`, refused by the `trusted` rule alone), on a certified `reduced` proof (`cross-check-on-non-smt-basis`), and verdict `refuted` on an `uncertified` `inductive` proof (`cross-check-disagreement-on-uncertified`) are each refused at `/results/<i>/cross_check`. An `inconclusive` result with cause `{"type": "cross-check-disagreement", "tool": "z3", "primary": "proved", "cross_check": "refuted"}` is admitted, so is one with `primary` `inconclusive`, and the cause missing `primary` is refused. | Test (TC-431) |
| FR-331-AC-40 | A `failed` result with cause `{"type": "tool-failure", "defect": "frame-length", "limit": 1048576, "value": 1048577}` and one with `defect` `total-bytes`, `limit` 4194304 and `value` 4194305 are admitted; either defect without `limit` or `value` is refused, and `limit` or `value` on any other defect except `observed-memory-limit` (AC-68), such as `crash`, is refused before consumption. | Test (TC-431) |
| FR-331-AC-41 | The schema admits a hybrid request item carrying `"requirements": ["hybrid-dynamics"]` and `hybrid`, a temporal descriptor with `dynamics` `["discrete", "hybrid"]` and `bounds` holding `max_solver_steps` and `max_solver_time`, a `proved` entry with `inductive-solver{method: inductive-enclosure}` labelled `uncertified`, and an `inconclusive` entry with `insufficient-horizon{horizon: {numerator: "1", denominator: "1"}, jumps: 1, exhaustive: ["time"]}`; it refuses before consumption `requirements` `[]` or holding another label, `requirements` on an item of another kind, `hybrid` without `requirements`, a `dynamics` that is empty, repeats a label, holds another label or sits on a descriptor advertising no `temporal-satisfaction`, a hybrid descriptor whose `bounds` lack either limit, a `bounded-solver` `method` outside `delta-complete`, `flowpipe-outward-rounded`, `flowpipe-unrounded` and `unclassified`, an `inductive-solver` `method` other than `inductive-enclosure`, an `inductive-solver` proof carrying `certified`, an `insufficient-horizon` without `jumps`, a `bounded-solver` without `exhaustive`, and an `exhaustive` that repeats a dimension or holds a label other than `time` and `jumps`; and it refuses `requirements` `[]` and `["stochastic-dynamics"]` on an item that carries no `hybrid`. A reader refuses an `insufficient-horizon` cause on an item whose claim is not a hybrid claim `invalid_result`/`invalid-value` at `/cause/type`. | Test (TC-431) |
| FR-331-AC-42 | The manifest schema admits `state_graph_forms` as a nonempty, duplicate-free array of `possible`, `always-possible` and `unique-path` on a descriptor advertising `temporal-satisfaction`, and admits it absent as no state-graph forms; it refuses an empty, duplicate or unknown form list and refuses `state_graph_forms` on a descriptor that does not advertise `temporal-satisfaction`, with registration cause `invalid_capability`/`invalid-state-graph-forms` keyed by backend identity. | Test (TC-968) |
| FR-331-AC-43 | An `inconclusive` temporal result carrying only cause `refuted-ignoring-constraints` is admitted with no proof basis, certification or counterexample; the same cause on a `refuted` or `proved` result is refused before consumption, so the diagnostic is never readable as a standard refutation or proof. | Test (TC-431) |
| FR-331-AC-44 | A temporal request item whose `item_kind` is each of `deadlock-freedom`, `time-lock-freedom`, `race-freedom`, `loop-invariant`, `loop-termination` and `refinement` is admitted by the request schema, with an empty `fairness` for the five derived kinds, an `unbounded` extent with an `infinite-trace` domain and the claim of FR-368-AC-14; an unknown spelling, a derived item with a non-empty `fairness`, a `bounded` extent, or an `unbounded` extent with no `infinite-trace` domain is refused before consumption. That the domain's node is the claim's node, the anchor and occurrence rule, and the item order are obligations of the request's producer that a reader checks against the package, which the schema run does not discharge. | Test (TC-431) |
| FR-331-AC-45 | `initial-mismatch` is admitted at a zone node `{node}`, `post-differs` at a zone edge `{edge}` and `step-fails` at a zone edge step `{edge, verdict}`; `initial-mismatch` at `{edge}`, `post-differs` at `{edge, verdict}`, `step-fails` at `{edge}` alone, with a `null` verdict or with a verdict of another kind than a step verdict, and `backward-edge` at `{edge, verdict}` are refused. A reader still binds each rule and locus to the resolved checker (FR-331-AC-26), so a zone locus on an FR-149 claim is refused. | Test (TC-431) |
| FR-331-AC-46 | `malformed` is admitted at each of the names in the "Certificate member" row. The `member` enum's set equals that row and the set of property names of the two certificates and their certificate-owned definitions computed from the schema; adding or removing a name on any side fails the equality. The count is derived from that reconciled set, and the order of names in any set is not normative. A name outside the set, such as `initial` (which FR-418 does not carry), `initials[0]`, `position`, `refinement_name` or `refinement.node`, is refused. | Test (TC-431) |
| FR-331-AC-47 | A `refinement` item is admitted with `abstract_subject` `{identity, initial_states}` and refused without it; a `formula` or derived item carrying `abstract_subject`, an `abstract_subject` with a `universes` member, one without `initial_states` and one whose `identity` is not a string are each refused. That `identity` names a package of `request.dependencies` is a reader obligation the schema cannot state. The vector's consistency with it is checked (TC-431): the composed positive request carries the abstract package, the real fixture `positive-dependency-library.json` with its own v2 bytes, as its one dependency, and an `identity` no dependency carries is schema-admitted, so it is the reader that refuses it. | Test (TC-431) |
| FR-331-AC-48 | The request identity includes the request's `memory` selections: two requests that differ only in one `memory` entry's model have different request identities, as FR-434-AC-1 requires of obligation identities. | Test (TC-431) |
| FR-331-AC-49 | Withdrawn: the `stale-dependency` cause is removed; replay recompiles the supplied inputs and compares nothing against a supplied package. | Withdrawn |
| FR-331-AC-50 | A domain rooted at a field, an operation parameter or an operation result of a selected domain package is a `node` key under the model declaration node of the member's declaring type, with path `[0, f, ...]`, `[1, o, p, ...]` or `[2, o, ...]` as "Model member domain keys" defines; over the published `acme/orders` document, `Order.total` is `[0, 17]`, `Order.scaled`'s parameter `n` is `[1, 1, 0]`, its result is `[2, 1]`, `Order.size`'s result is `[2, 2]` and `Sub.size`'s result is `[2, 1]` under `Sub`'s node, and no two roots of the document share a key. | Analysis |
| FR-331-AC-51 | An `inconclusive` result entry of a `realizability` item carrying each of `premise-not-stated`, `replay-disagreed`, `unforced-refutation`, `strategy-replay-failed`, `cut-count` and `undecided-evaluation` as a bare `type`, and `bound-reached{depth}`, is admitted, as is an entry of a `local-projection` item carrying `replay-disagreed` or `bound-reached{depth}`. Independently, refused before consumption: `cut-count` on a `local-projection` entry; `premise-not-stated` on a `temporal-satisfaction` entry; `no-instance` on a `realizability` entry; `replay-disagreed` with a payload member; and the spelling `replay-disagreement`. | Test (TC-220) |
| FR-331-AC-52 | A `local-projection`, `realizability` and recording-mode `global-conformance` request item carrying `assessed_root` `{observation, subject}` with an `object` subject are admitted; `assessed_root` on a `temporal-satisfaction` or every-behaviour `global-conformance` item, an `assessed_root` with an extra member, and one whose `subject` tag is `population` are each refused before consumption. Source and admitted-package recording requests retain the actual graph-resolved root in request/canonical operation identity and copy it exactly into the separating witness; workflow, definition and recording identities cannot replace it. | Test (TC-220) |
| FR-331-AC-53 | A `local-projection`, `realizability` or recording-mode `global-conformance` item without `assessed_root`, and one whose `assessed_root` lacks `observation`, lacks `subject` or has an `object` subject that lacks an FR-207 member, each settle `declined` `invalid-input` with `invalid_runtime_input`/`missing-member` naming the absent member, in a request frame and in an in-process request. | Test (TC-220) |
| FR-331-AC-54 | A hybrid item's `unsupported` entry carrying the diagnostic `unsupported_construct`/`expression-form` with its `detail` (`form`, `declaration`, `mode`, `variable` for a flow, `backend`, and `locus`, the construct's FR-331 `Locus`) and no `cause` is admitted and recorded `unsupported` with that diagnostic; the same entry carrying a `cause` `{"type": "expression-form"}` is refused `invalid_result`/`unknown-cause` at `/cause/type`; a hybrid `counterexamples` entry whose `undefined-evaluation` `where` lacks `time`, or carries `state_key`, fails the schema. | Test (TC-2049) |
| FR-331-AC-55 | The cause `no-evaluated-case` and the `tool-failure` defects `oracle-disagreement` and `invalid-shrink` are closed spellings of the FR-190 model-based test record only: a provider result entry carrying any of them, as a temporal `inconclusive` cause or a Kani `failed` defect, is refused by the schema before consumption; an in-process provider's entry, and any entry given to the reader directly, is refused by the reader `invalid_result`/`unknown-cause` at `/cause/type` for `no-evaluated-case` and at `/cause/defect` for either defect; a plugin `result` frame carrying any of them fails its FR-331 stage schema before the reader runs, so FR-462 settles each affected item `failed` with `{"type": "tool-failure", "defect": "malformed-body"}`; an FR-190 record whose every generated case was discarded settles `inconclusive` with the bare `{"type": "no-evaluated-case"}` and no basis or counterexample, and one whose refusal case native admission accepted settles `failed` with `{"type": "tool-failure", "defect": "oracle-disagreement"}`. | Test (TC-431, TC-1600) |
| FR-331-AC-56 | The positive vectors `global-conformance-open-history-outcome` and `global-conformance-incomplete-closure-scope-outcome`, each a `global-conformance` entry settled `inconclusive` with that bare cause, are admitted; the adverse vectors `open-history-on-realizability` and `incomplete-closure-scope-on-local-projection` (the cause on another kind's entry) and `open-history-with-payload` (a payload member on the bare cause) are each refused by the schema. | Test (TC-431) |
| FR-331-AC-57 | The schema admits a `bounded-solver` entry's `flowpipe` certificate whose second step is a jump step carrying `from` `{"dwell": 0, "transition": 0}` (vector `hybrid-certificate-outcome`), and refuses that `from` with an added member `mode` (`hybrid-certificate-jump-source-unknown-member`) and with `dwell` written `"0"` (`hybrid-certificate-jump-source-string-dwell`), each at or above the patched member. | Test (TC-431) |
| FR-331-AC-58 | The schema admits an `incomplete` result entry whose `cause` is `{"type": "bounded-search-incomplete", "reason": "certificate-unchecked"}` with no `task_search` member, and refuses the same entry with `task_search` added; an entry whose `cause` is `{"type": "bounded-search-incomplete", "reason": "unresolved-dynamics"}` with no `task_search` is still refused, and one whose reason is `closed` is refused. | Test (TC-431) |
| FR-331-AC-59 | When documents are written for a `value-bounds` result, a complete exploration requires a lower certificate and upper `counterpart`, or an upper certificate and lower `counterpart`; a partial exploration requires only a lower certificate and refuses a `counterpart`. An upper bound of `"infinity"` is admitted only on a partial exploration. An uncertified complete or partial interval may omit both documents when writing is not selected. A partial lower interval may be certified by either its valid emitted lower certificate or an accepted selected interval receipt, with or without output documents. A complete certified interval requires its typed emitted lower/upper pair; request-side pair checking is not specified. Wrong-kind or wrong-type documents, an incomplete pair, and a counterpart on a partial interval are refused. | Test (TC-431) |
| FR-331-AC-60 | The schema admits `exhaustive-vacuous-conditional-outcome`, a value-free `proved` `exhaustive` probabilistic-satisfaction result carrying an FR-412 certificate with `kind` `conditional`, `conditional` exactly `{"mode": "vacuous"}` and empty `values`; it also admits that result without `certificate`. Adding `ranking`, `policy` or `components`, even an empty array, or changing the result kind to `refinement` with that certificate is refused; the refinement result without a certificate is admitted. The adverse vector `exhaustive-with-nonvacuous-certificate`, whose replacement is an otherwise well-shaped `exact` certificate, is refused. A certificate with `ratio` or `optimum` mode, missing `conditional`, missing `mode`, an unknown mode or another conditional member is refused on `exhaustive`, as is `evidence` with or without the permitted certificate. The same certificate remains forbidden on `bounded-complete`, `inductive`, `reduced`, `witnessed` and `bounded-proof`. An `exact-value` basis without its `Rational` value, with a scalar zero or with a zero denominator is refused; an ordinary exact certificate with a valid `Rational` value is admitted. | Test (TC-431) |
| FR-331-AC-74 | An `incomplete` outcome entry admits cause `{"type": "route-unavailable", "reason": "region-mdp"}`; the same cause with a missing or unknown `reason`, or an extra member, is refused by the schema. | Test |
| FR-331-AC-75 | A temporal-satisfaction state search, an EN-1-routed operation-contract state-model invariant and a global-conformance search over its resolved protocol each admit either or both of `fingerprint` exactly `{bits: 64 or 128, seed: 64 lowercase hex}` and a positive `spill_memory_ceiling_bytes`. Those fields affect request identity. The global search admits both all-instance and explicitly bound selections. A missing protocol binding on that search, an unknown kind, a malformed or partial fingerprint, a zero ceiling or either option on a value-validity, ordinary operation-contract, recording, compensation-only or other non-search item is refused before dispatch. | Test (TC-431) |
| FR-331-AC-76 | A completed fingerprint search under FR-331-AC-75 without a counterexample admits `inconclusive` cause `fingerprint-collision-bound{bits, seed, key_inputs}` and matching accounting echo, with no basis, certification or certificate. Malformed or missing cause fields, a mismatched request and use on a non-search result including recording and compensation-only assessment are refused. A replayed counterexample remains ordinary `refuted`. | Test (TC-431) |
| FR-331-AC-77 | A spill-ceiling stop admits `incomplete` cause `limit-reached{limit: spill_memory_bytes, value, setting: model_check.spill_memory_ceiling_bytes}` with the requested ceiling. A frontier or seen-set I/O failure admits `failed` cause `spill-storage-failed{store, operation, category, segment?}` with the closed enums and no platform path/message. Both require a matching spill request under FR-331-AC-75. Missing or extra fields, unknown enum values, malformed segment and use on a non-search result including recording and compensation-only assessment are refused. | Test (TC-431) |
| FR-331-AC-80 | Diagnostic candidate and retention denials preserve the actual limit, configured cap, setting and attempted total; value/search/live-frame/input stops use `limit-stop` with `cause`, `bound`, tagged semantic `needed`, `unit`, source `where` carrying a `locus` for operation-origin stops, `call_stack` and applicable `position`; workspace/storage denials use `physical-stop` with nested `PhysicalStop` fields `class`, `setting`, `bound`, `requested` and byte `unit`, plus outer `where`, `call_stack` and applicable `position`, without a nested location, top-level cause or semantic needed size; cancellation preserves requested/deadline and optional stop context; refusals, undefined evaluations and unavailable contexts preserve their structured native causes. Native admission incomplete/fault and catalog-only stops preserve their actual outcome class and original diagnostic code, cause and structured data in native-stopped; a native NotBoolean remains distinct as non-boolean. The schema admits these owned forms and refuses malformed, missing and extra members, unknown native outcome classes, mismatched limit/setting pairs and use of a bare DiagnosticCause as completion. Ordinary verdict LimitReached remains unchanged, including exact_prob.max_product_working_bytes admission. | Test (TC-431) |
| FR-331-AC-81 | The request schema admits an explicit load-buffering diagnostic grant with all eight semantic value limits, `retained_bytes` and per-expansion `max_candidates` as canonical u64 strings, including zero and u64::MAX; missing, extra, numeric, negative, leading-zero and overflowing members refuse. A missing grant or a nonapplicable/disposition-settled item has no completion stream and establishes no no-warning fact. With a grant, every applicable result-settled item carries its stream, including an unavailable-context incomplete stream. Complete means the required frontier is exhausted. When work is owed but zero candidate or retained-byte allowance prevents it, validated pairs are retained and the stream reports incomplete; zero allowance completes only when no bound is owed. Retained-byte snapshots stay within their grants and are not summed as per-item deltas. | Test (TC-431) |
| FR-331-AC-82 | Load-buffering stream entries retain the existing load/store transition identities and closed-member refusal; legacy Warning entries remain admitted and fairness/cross-check warnings may accompany a stream in the ordinary warning list. Load-buffering completion certifies no other warning producer. Diagnostic stops leave verdict, value, label, basis, counterexample, evidence, semantic identities and verdict usage unchanged, while genuine verdict-phase cancellation remains authoritative. | Test (TC-431) |
| FR-331-AC-83 | Existing published-file accessors expose the exact authored provider schema/vector bytes with the new grant, usage and completion definitions. TC-431 qualifies schema admission/refusal only; downstream strict-reader/report and native producer checks remain separate obligations. | Test (TC-431) |
| FR-331-AC-84 | An incomplete load-buffering diagnostic stream carrying a refused `invalid_model_transition` diagnostic admits all three FR-272 variants with their exact typed payloads, including every constructor-site arm and the full native u64 argument index. It refuses malformed, missing, extra or cross-code variant/site/index fields and refuses these semantic refusals disguised as native-stopped. Other catalogued refusals, input-byte and allocation causes remain admitted, and enclosing completion, warning identities and verdict members are unchanged. | Test |
| FR-331-AC-61 | A refuted local-projection or realizability result carries the complete `ProtocolAnalysisCounterexample` in its indexed canonical entry, with both realizability kinds and both projection decisions preserved, and never the FR-352 result record in place of the body. Writing and strict reading preserve every typed member including ordered plays, send records, actions, premises and separating witness. | Test |
| FR-331-AC-62 | The schema admits the protocol-analysis positive vectors and refuses their structural adverse vectors: unknown body, action or decision kinds; unknown, missing or wrongly null members; malformed node ids and index spellings; numeric key bounds or channel quantities, leading-zero decimal strings or values above u64; wrong key kind; empty branch defeats; and malformed projection pair lengths or duplicate case/instance identifiers. | Test |
| FR-331-AC-63 | In-process and frame readers refuse a body whose requested item, backend, key, selected role, witness root, deciding node or event position disagrees; out-of-range play indices; altered transition or send-record data; indistinguishable histories with unequal observations or actions that are not disjoint and required; omitted, duplicate or misordered defeated branches; nondivergent projection actions; and acting instances outside the live authored bound. Native replay reproduces each admitted refutation under its original analysis key and work limits; structural schema admission alone never settles refuted. | Test |
| FR-331-AC-64 | A `composition` item whose `assumptions` is exactly the array the declaration derives is admitted; two items equal except that one guarantee is checked under one more peer, or under another peer, have different request identities. A well-formed `assumptions` that adds, drops or moves a peer index, and one with the wrong length, an out-of-range, wrong-role or self index, or an entry not strictly ascending, each refuse `invalid_runtime_input`/`invalid-value` at `/request/items/<i>/assumptions`. | Test (TC-986) |
| FR-331-AC-65 | A provider's `composition` result entry carrying `provider-answer-unconfirmed`, plugin or in-process, is refused `invalid_result`/`unknown-cause` at `/cause/type`; the producer's guard settles a provider's `proved` `composition` answer `inconclusive`, `provider-answer-unconfirmed` naming the first `component-guarantee` premise the same request does not hold or does not settle `proved` (including a request that holds none of them, and one whose held item over the same clause node has other identity members or an entry whose `assumptions` differ from the derived array), and leaves it `proved` when every one is held and `proved`. | Test (TC-986) |
| FR-331-AC-66 | The schema admits a `composition` request item carrying `premises` and `assumptions`, a `refuted` `composition` result entry with an `interface-mismatch` counterexample, and an `inconclusive` entry with cause `provider-answer-unconfirmed{premise}`; it refuses `premises` without `assumptions`, `assumptions` without `premises`, `premises` or `assumptions` on another kind (by the existing `premises` rule alone), a non-integer inner index, an `interface-mismatch` missing a member, with another `reason` or with an extra member, and the cause without `premise` or with an extra member. The schema decides neither cross-item facts (derivation, ordering, which writer) nor provider-origin refusal; AC-64 and AC-65 own those. | Test (TC-431) |
| FR-331-AC-67 | The result schema admits a fixed-N `limit-reached` with `required: "921034100000000000000000000000000000000"` exactly, and admits ordinary reached-limit causes with no `required`; it refuses a numeric `required`, zero, a signed string or a string with a leading zero. No conforming writer caps or rounds the exact positive required count. | Test (TC-431) |
| FR-331-AC-68 | The result schema admits a `failed` result whose cause is exactly `{"type":"tool-failure","defect":"observed-memory-limit","limit":1048576,"value":1048577}`; it refuses this cause with `limit` absent, `value` absent, an extra member, a string `limit` or a string `value`. It refuses `limit` or `value` on `crash`. | Test (TC-431) |
| FR-331-AC-69 | The result schema admits a non-`proved` state-graph result entry carrying `instance`, the FR-393 `Instance` with a typed `key`, and refuses `instance` with a null or absent `key`, with an absent `parameter`, with an extra member, and on a `proved` entry; the `GraphEvidence` schema admits an arm whose `instance` is a two-entry list of `{parameter, key}` and refuses a one-entry list, an entry with a null `key` and an entry with an extra member. | Test (TC-431) |
| FR-331-AC-70 | A `measured` result's sampled witness carries each step's recorded draws; a reader that re-derives each from the recorded seed, trace index, step, choice index and `q` accepts it, and a witness with one recorded draw changed settles `inconclusive`, `replay-parity`. | Test (TC-431) |
| FR-331-AC-71 | The result schema admits a `proved` `witnessed` `temporal-satisfaction` entry whose `evidence` is a non-empty array of `witness`-arm `GraphEvidence` values, and the same entry with `evidence` one `witness`-arm value; it refuses that `evidence` as an empty array, as a single `trap` arm, holding a `trap` arm, holding an element with an extra member, and `evidence` on a `proved` `inductive` entry. | Test (TC-431) |
| FR-331-AC-72 | The schema admits an `inconclusive` entry whose cause is `certificate-rejected` with each of the eleven hybrid proof-certificate rules at a pointer rooted at `/certificate`, and refuses a pointer outside `/certificate`, `work-limit` and `witness-start` as its rule. | Test (TC-431) |
| FR-331-AC-73 | The schema admits `proof-not-certified` carrying a proof basis and `certification` `uncertified` or `trusted`, and refuses it without `basis`, with `certification` `certified` and with another member. | Test (TC-431) |
| FR-331-AC-85 | For an EN-5 item using `exact_prob.max_automaton_states` 17 and invoking an independently defaulted EN-6 auxiliary pass with `zone_check.max_automaton_states` 1048576, `accounting.limits.max_automaton_states` is the JSON number 17; auxiliary completion or an auxiliary stop does not replace it with 1048576 or alone add `max_automaton_states` to `reached`. The map retains other consumed item-owned limits and their defaults, including a task-automaton item's explicitly assigned `max_check_work`, but excludes independent auxiliary limits, host compilation/provision budgets and computed ceilings. Existing governing-setting attribution and stage-specific stop routing remain unchanged. | Analysis |
| FR-331-AC-86 | FR-739's worked direct finite-population proof uses the existing `exhaustive` basis with `uncertified`, never `bounded-proof{checks}` or `certified` without a positive core check. Requiring certification gives `inconclusive` with `proof-not-certified{basis, certification}` and no certification member on the record. This supplied-data mapping does not admit an unchecked closed explored-model-graph proof or replace its `certificate-unchecked` settlement. | Test |
| FR-331-AC-87 | When a load-buffering diagnostic frontier encounters FR-145-AC-15's semantic-incomplete source result, its incomplete stream carries a distinct `semantic-incomplete` cause containing exactly FR-323-AC-52's `code`, `cause`, `fields`, `location` and full FR-207 `value_path`; the path preserves the selected observation, root subject and every typed step, and ends in the index of the unavailable occurrence. It is never represented as `native-stopped` or as an admission-path subset. Missing/extra members, an empty path, a path without its FR-207 root or index, and another code/cause pair are refused; the strict reader verifies that the root/path identify `q` and `u` as FR-145-AC-15 requires. Source `usize` indices and ordinals round-trip through a JSON integer at or below `9007199254740991` and a canonical `U64String` above it; unsafe numbers and safe-range string aliases refuse. The verdict and verdict accounting are unchanged. | Test (TC-431) |
| FR-331-AC-88 | The Temporal schema admits optional `abstract_subject.protocol` with the existing closed protocol/over/roles/capacities selection and existing role provenance members, rejects unknown nested members and malformed instance or capacity fields, and preserves model-only requests without protocol. Schema admission does not establish declaration ownership or binding equality; the reader checks them under FR-368-AC-28. | Test |
| FR-331-AC-89 | The request-item schema admits exactly the domain-free composition-root extent in its additive composition-only arm, preserves the existing domainful composition shape, and rejects the same empty-domain extent for every other kind and absent/null/unknown kinds. In the new arm it rejects a true or missing finite-bound flag, missing domains, bounds and extra members; the generic unbounded extent still requires at least one domain. Shape admission does not authorize borrowed domains on a declared FR-491 root. | Test |
| FR-331-AC-90 | The schema admits closed document references only with nonempty `authority` and `identity`, and closed document entries with those fields plus canonical base64url `bytes`. Either missing/empty/wrong-kind label or an extra member is refused in the document arm. Equal identities with distinct authorities remain distinct references. The separate closed domain-package `{identity, bytes}` arm remains admitted with its existing package identity/byte codec; malformed bytes and extra members refuse. Full-key duplicate, declared-byte ownership and document/domain-package namespace checks belong to the strict reader, not shape admission. | Test |
| FR-331-AC-91 | A linked Verus `operation-contract` proof admits exactly the `verus` basis with function, actual Verus tool name, version and ordered options, and certification `uncertified`. A wrong certification refuses `certification-mismatch`. Omitting a required basis member or adding a member refuses before consumption. The same basis in a plugin's `trusted` entry refuses `unknown-cause` at `/basis/type`. The certified-proof guard retains the complete basis and `uncertified` inside `proof-not-certified`. Its retained Verus basis requires backend `verus` and kind `operation-contract` in the schema and the linked registration in the reader. | Test |
| FR-331-AC-92 | A linked Verus `operation-contract` result admits the closed `verus-obligation-unproved` cause only on `inconclusive`, with no counterexample, proof basis or certification. An added cause member, that spelling on a `proved` or `refuted` result, or the same cause sent by another backend refuses before consumption. | Test |
| FR-331-AC-93 | For both Kani and Verus, equal exact observations from independent selection and final probes admit execution only for a version in the product's tested list. The executed item's accounting records that actual executable version, and a Verus proof basis records it as well. Equal unlisted observations and unequal observations settle the supported item `unsupported` with `tool-unavailable`. The former names the unlisted version and the latter both observed versions. Absence, error or the probe's own limit before passing settles `unsupported` with the same code and cause. Loss after both probes pass settles `failed`. These stopped items retain already generated artifacts without a verdict and preserve independent sibling results. Without the selected executable, the registry still advertises either linked capability with `tool: {name: filament-contract-codegen, version: <producer build version>}`; the selected executable's actual version is run evidence, not the descriptor identity. The supported item can reach its probe and settle `unsupported`/`tool-unavailable` without execution evidence. | Test |
| FR-331-AC-94 | The result reader rejects either Verus spelling on another item kind as `invalid_result`/`invalid-value` at `/basis/type` or `/cause/type`, and rejects that spelling from process origin even with the `verus` backend label as `invalid_result`/`unknown-cause` at the same pointer. A successful basis preserves the order, argument boundaries and repetitions observed in the actual verifier invocation. | Test |
| FR-331-AC-95 | A Verus result under an effective inclusive range of `0..1000` and an explicitly selected `self.versionNumber < 1000` precondition retains a distinct scope entry for each in JSON and displays both in text. Receiver-field ranges name the declaring object's type and occurrence: a domain-declared `ModelOwner` type uses its sole `generated` occurrence at ordinal 0, while a source-declared type uses its `declaration` occurrence at ordinal 0; each carries `members` with the field name. An inherited field names its declaring supertype and a redefined field names the type that redefines it. A range for a field nested in a record-valued parameter names the parameter locus and carries the outer-to-inner field path in `members`; a plain parameter range has no `members`. Omitting the precondition selection removes its entry alone. The certified-proof guard preserves the complete scope for both tools. The schema refuses an empty or malformed `members` path and `members` on another scope kind. The reader refuses a missing scope, an inverted interval, an unknown or unbounded member, a wrong declaring node, or a scope naming an occurrence other than the admitted premise. | Test |
| FR-331-AC-96 | The linked `kani` descriptor advertises `value-validity`/`bounded` and `operation-contract`/`bounded`, with its existing FR-290 `domains` set; it retains those advertisements when `cargo kani` is absent. The `operation-contract` pair does not advertise unbounded claims; FR-196 and the selected Kani profile determine which bounded forms generate an exact harness, and unsupported constructs generate no harness. | Test |
| FR-331-AC-97 | A Verus `incomplete` `operation-contract` result stopped by the product's `solver_rlimit` is accepted only when the host-owned linked-Verus route is the admitted origin; the reader rejects a same-label process-provider result as `invalid_result`/`unknown-cause` at `/cause/type`, and rejects a numeric value, another setting, another backend or another kind for that stop, and a string `value` for any other `limit-reached` cause. This solver stop cannot carry `required` (reserved for fixed-N statistical preflight); the schema and reader reject that extra member. | Test (TC-431 BP-88, BP-90) |
| FR-331-AC-98 | A linked Kani bound-code invariant request admits an optional exact checked state-constraint occurrence for preservation only; its initial-state obligation remains unconditional. Its proved and certification-withheld forms preserve that occurrence as one distinct state-constraint scope entry in JSON and display it as a pre-state condition for preservation in text. With no selection the scope omits the entry. The schema refuses malformed selector and entry shapes, duplicate constraint entries and constraint scope on entries outside Kani `operation-contract`; the reader also refuses a claim form other than invariant. The reader refuses a missing, extra or wrong occurrence in scope and a selector whose route, claim form, clause kind, execution point or checked binding fails admission. | Test (TC-431 BP-91, BP-92; TC-218) |
| FR-331-AC-99 | Admitting the same evaluation-stop, unwind, bound-site or replay record under its linked origin succeeds, while placing it on an inapplicable item or a same-label process origin refuses at the offending cause or member. With zero successful goal checks, an attributable failed goal proceeds to replay, a reached evaluation stop keeps its exact typed payload and checked location, and an otherwise clean cover-only report settles vacuity. In a two-operation fold a later reproduced violation or decisive stop settles the item despite earlier vacuity. The evaluation stop remains distinct from process exhaustion and undefinedness. | Test |
| FR-331-AC-100 | Linked operation replay uses a canonical body with a separate transcript artifact. Attempted native calls retain replay trust on refutation, parity and non-return. A same-label process origin refuses the trust member on identical result bytes. Proof, no-call replay and pre-call refusal omit trust. A source capture refusal preserves its pre-call phase and variant with no witness, and an exited-without-record variant retains its available exit code. Tool accounting appears only after proof launch. Settling dispositions carry neither generated artifacts nor result-only accounting. | Test |
| FR-331-AC-101 | When caller configuration selects linked SMT, its single descriptor has backend ID `smt` and descriptor `tool.name` `filament-contract-codegen` with the producer's package version in `tool.version`. It retains the exact FR-290 capability and mode pairs and declared `obligation_forms` when the configured cvc5 path is absent. Neither executable supplies the linked descriptor's `tool.name`. Z3 is part of the linked SMT provider and has no candidate descriptor. | Test (TC-266) |
| FR-331-AC-102 | An admitted cvc5 item preserves its `supported` disposition. Absence, a failed or exhausted probe, an unlisted version or changed version observations settle `unsupported` with `tool-unavailable`. Unlisted and mismatched observations retain the applicable version details. Loss after both probes pass settles `failed` with `tool-unavailable`. Probe observations and prelaunch loss omit accounting execution version. An executed primary run records its actual version. | Test (TC-266) |
| FR-331-AC-103 | A missing, unlisted, changing or failed optional Z3 probe permits cvc5 settlement and emits the FR-349 absent-cross-check warning. Z3 loss after both probes pass is an inconclusive cross-check and follows the FR-349 table. During a probe or query of either solver, caller cancellation or a caller frontend deadline settles `incomplete` with `cancelled{source}`. A backend wall-clock expiry or enforced `deadline_ms` overrun without caller cancellation settles `incomplete` with `timed-out`. | Test (TC-266) |
| FR-331-AC-104 | A linked SMT item records cvc5 in `accounting.tool` after primary launch. Its authenticated Z3 query records `accounting.cross_check_tool` after validated launch, including disagreement or caller interruption after start. Alternate accounting is independent of primary launch. The producer omits the alternate member for absent configuration, failed probe admission or a query that never starts. The closed `ToolRecord` requires `name` `z3` and refuses malformed or extra fields, including a verdict. Live admission refuses a different item or attempt and probe-only or prelaunch evidence. A saved record retains the checked-shape identity as an observation only after fresh first-party linked SMT route admission, without a separate launch receipt. It also admits old omission. Both readers refuse a process origin even with backend label `smt`. | Test |
| FR-331-AC-105 | Validate both settlement arms as ProofAccountingRecord. Require the full policy on pre-launch dispositions without tool or result, stopped runs and non-Verus items. Reject missing reports, changed pins or digests, reordered or duplicate uses and missing receipts. Verify replay trust independently. | Test |
| FR-331-AC-106 | The native stationary-survival producer admits the fixed Even workload and origin-event-position `always[0,n]` profile independently of evidence/check selectors and admits no unsupported source by product-route fallback. Its `options.exact_probability_route` selection is native `native-analyze/1` input under FSL FR-741 and is consumed before provider request construction; neither an FR-331 provider item nor a provider manifest descriptor carries `exact_probability_route`. It settles exact value 1 for a true initial predicate and 0 for a false one at n=0, reading no action or successor; for n>0 it establishes the complete source partition, initial set, workload distributions, draw identities, normalized masses and healthy/failed successor facts before returning the recurrence value. A reachable undefined predicate retains the typed `undefined-evaluation` refutation; a negative reward retains `invalid_probabilistic_model`/`negative-reward`; route limits retain their typed stops. The native result may use `computed` with exactly canonical `value`, `verdict` and ordered `findings`, without proof basis, certification, certificate or counterexample. A process-provider result with `computed`, and a native result using another kind/profile with `computed`, are refused by the native-origin guard. When certification is required and checking omitted, the item is `inconclusive` with `proof-not-certified`/`stationary-exact-value` and `uncertified`. A selected rejected check uses `certificate-rejected`; accepted check and evidence writing independently determine `certificate_check` and emitted `certificate`. An accepted check receipt on a computed refutation records that the supplied certificate was accepted; it does not change the computed `refuted` verdict into a proof. Ordinary non-computed refuted results retain the counterexample requirement. | Test |

## Dependencies

In AC-24, a hyper product state "with no states" means the required
`states` member is absent. It does not mean HP-3's valid empty universal
tuple; AC-27 pins that distinction. The closed HP-1 transition tuple,
HP-3's present empty universal tuple with its required automaton and
witness-set members, and FR-163's `components` member ownership are bound by
the schema. The model-only State locus cannot losslessly bind FR-412's
complete product key, so the separate `ProbabilityProductStateLocus` and the
certificate row bindings above carry the FSL FR-196 forms.

- [interface_013](./interface_013-backend-provider.md) owns the operation boundary.
- FR-195 owns the behavior that produces or consumes this value.
- [FR-382](../../functional/analysis/FR-382-select-state-space-reductions.md)
  owns the `reductions` request member, its identity rule and the reduction
  advertisement.
- [FR-196](../../functional/ir-proof/FR-196-generate-kani-contracts.md)
  owns state-constraint admission and use in linked Kani bound-code proofs.
- [FR-290](../protocol/FR-290-protocol-claim-kind.md) owns the capability
  kinds, their vocabulary identity, advertised modes, candidate-set rule and
  tool-absence result.
- [FR-462](../../functional/tooling/FR-462-speak-the-plugin-wire.md) owns the
  frames that carry each stage and the `tool-failure` defects.
- [FR-322](FR-322-checked-package-artifact.md) owns the checked package that
  `package` carries.

## Status

Accepted complete-V1 boundary value contract.
