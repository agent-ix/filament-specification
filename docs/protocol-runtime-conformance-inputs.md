# Protocol and runtime conformance inputs

Protocol and runtime conformance inputs are complete constructions for the
24 protocol pairs and twenty runtime pairs selected below. Each construction
names the consumer boundary, its positive and adverse inputs, and observations
required by the owning acceptance criteria.

A construction selector names a complete existing function, including its
transitive local helpers, imported fixtures, model resolvers, source identities, snapshot writers and explicit arguments. Preserve
those inputs together. A function's assertions are evidence of the selected
input, not the authority for its expected behavior: the acceptance criteria
and the independent reasoning below supply that authority. Private machine
paths, temporary directory names and captured output are not oracle members.

## Construction sources

`FSL` means the
[filament-spec-language](https://github.com/agent-ix/filament-spec-language)
source tree. Paths beginning `it/` are relative to `fsl-analyze/tests/`.
`Protocol` means the
[filament-protocol](https://github.com/agent-ix/filament-protocol) source tree.
These are input-construction references, not dependency moves or
claims that a different compiler binary executes them.

For a Rust selector, retain the complete enclosing test module and use its
existing typed consumer call. Private helper visibility is already resolved
inside that module. No CLI serialization is required to construct a Rust-only
input. Source and package routes are separate selections when the function
exercises both. For document selectors, materialize the named files unchanged,
then apply only the stated mutation before calling the existing request reader.

Compare the exact typed observations named in each recipe. A semantic
violation, disabled step, refutation, incomplete observation or recovery outcome
keeps its own disposition. A separate diagnostic adverse input is identified
where the contract defines one. A candidate receipt cannot change these
expectations. No current implementation refusal or flip key is asserted here
without a matching capability-specific receipt; historical audit gap numbers
alone do not establish one.

## Materialized native requests

The corpus includes native `analyze` requests for PROT-002, PROT-026 and
the source selection of PROT-031. Their `runtime` rows retain the complete
`filament-outcome/1` operation result in `expected.value`. The recording
requests include the exact model, initial snapshot, recording identity and
activated population where required. Recommendation requests retain the
example's source identity, model and initial snapshot.

Recording admission refusals retain their item diagnostic, code, cause and
detail inside that result. The undeclared role identifies observation position
0; the excluded fan-out member identifies its exact role, member and node in
the diagnostic detail. These consumers supply no source-region locus for those
refusals. The source-level observe-only refusal identifies the entire attempt
declaration. The original ticket's source-locus condition remains unfulfilled
for the recording admission refusals.

The open recording has class `incomplete` and an inconclusive value. Disabled
advice has class `just-outside` and a refuted deadlock value with an empty
prefix. Both preserve their semantic outcomes independently of the diagnostic
refusal rows. The source recommendation checks advice followed by a model
attempt; the separate package selection remains a construction recipe.

The existing qualification consumer handles compile, run, replay and format.
Executing these native requests and matching their complete results does not
establish a corpus qualification pass: that consumer still needs native
`analyze` dispatch and whole-envelope comparison. The remaining constructions
below remain inputs for subsequent materialization, with their original scope
and independent expectations.

## Protocol pairs

### V1-PROT-002 — runtime role identity

Owner: FR-050-AC-1, AC-3, AC-5 and FR-059-AC-6.
Consumer: FSL recording-mode global conformance.
Use `it/recording_population.rs`:
`every_supplied_member_observed_and_premised_proves_the_recording` constructs
the complete `FANOUT` world, `recording(["x","y"],["x","y"],"closed")`
and explicit `known()` population. One static role `r` has two exact runtime
members `{authority:"test",identity:"x"}` and `y`; both retain independent
left/right control obligations. Expect all four obligations satisfied and
complete global conformance, without merging either member with `r`.

Adverse: use `defective_populations_refuse_the_item_or_the_request`'s final
`run_protocol` input: observed members `x,z`, premised `x,z`, open closure,
and the unchanged population `x,y`. Expect `invalid_runtime_input`/
`invalid-value` naming `z`, before obligation assessment. The explicitly
selected runtime universe excludes `z`; equal role spelling cannot admit it.
`on_each_population_groups_match_recorded_instances` supplies separate workflow
instances `a,b` sharing runtime member `x`; omitting group `b` refuses
`invalid_runtime_input`/`missing-member` naming `b`, never borrowing `a`'s group.

### V1-PROT-003 — model components and endpoints

Owner: FR-050-AC-2, AC-4 and FR-465-AC-1.
Consumer: FSL linked semantic assembly.
Use `fsl-semantics/tests/it/model_intake.rs`:
`a_port_role_on_a_shared_alias_is_its_own_units_packages_port`, including
`port_document`, `model_operations::assemble_units`, both units and both
model documents. The two complete packages `test/plant-a` and `test/plant-b`
each define their own `Sys`, part and `PumpOut` port. Expect `Pa::r` to bind
the port key of `test/plant-a`, and `Pb::r` that of `test/plant-b`, with each
role's `model_selection` unchanged. This follows from each unit's explicit
`model N` selection even though the alias and port spelling are equal.

Adverse: in unit `a` only, replace `role r on N::PumpOut;` with
`role r on N::MissingPort;`. Keep both complete models. Expect a located
unresolved-model-member refusal at `N::MissingPort`, no binding to package
`b`'s port and no substitution of a component or channel for the endpoint.
FR-050 assigns the refusal and locus; it does not assign a universal serialized
code to every model-intake API, so compare the typed unresolved member and
source region at this boundary.

The corpus bridge is `tool/linked-assembly`. Its one `native-compile/1`
request lists both source units and both model documents; the adapter invokes
the public compiler and model-intake admission used by callers, then compares
the ordered protocol/role-to-model-member projection. It does not derive an
assembly from display names or inspect an unlisted sibling file. The positive
and adverse requests are materialized as
`proposals/conformance-corpus-v1/fixtures/inputs/linked-compile.json` and
`linked-missing-compile.json`; the independent expected projections remain in
`drafts/protocol-residuals/expected/linked-positive.json` and
`linked-missing.json`. A source/model row permutation must retain the same
package-owned member keys.

### V1-PROT-006 — communication identities

Owner: FR-051-AC-1, AC-2, AC-5, AC-6 and AC-8.
Consumer: FSL `protocol_analysis::recording::assess_recording`.
Use `it/protocol_recording.rs` constructions
`duplicate_delivery_recording`, `delivery_protocol("at-least-once")`, and
`failed_attempt_then_successful_retry_has_one_effect_and_no_duplicate`.
The first retains one message `m-1`, two delivery keys `d-0` and `d-1` and
separate send/receive observations. The second complete input retains the
failed forward attempt and successful retry with one effect. Expect no
inferred second business effect or compensation from the failed attempt.
Delivery multiplicity never supplies effect identity.

Adverse: use `two_effect_keys_for_one_paid_occurrence_report_a_duplicate_fact`
unchanged. Two effect keys for the same occurrence and establishing attempt
produce one duplicate-business-effect fact. This is an admitted violation,
not a malformed identity. For diagnostic binding adversity, use
`an_undeclared_role_is_a_correspondence_refusal`: the unknown role is refused
at its recorded correspondence before assessment.

### V1-PROT-007 — explicit business relationships

Owner: FR-051-AC-9.
Consumer: FSL protocol successor enumeration and replay.
Use all inputs of `it/related_by.rs`:
`a_related_by_clause_enables_only_related_steps_and_refuses_an_unrelated_replay`,
including `related_document`, `related_documents`, `body`, `subject` and
its recorded transition construction. The model's exact relationship rows
select the event binder; equal scalar data alone selects nothing.
The concrete model is `test/fill`: `Owns` relates Cell `c` to Cell `d`,
and `Pick` binds `PeerAttempt.p`. Expect only peer `d` to enable `Pick`
under `related by Owns (k, r.p)` with `k` bound to `c`.

Adverse: retain that function's unrelated recorded peer `c` and exact replay
request. Expect `invalid_runtime_input`/`invalid-value` naming the event node
and failing annotation. Also select
`an_unsatisfiable_clause_leaves_no_step_in_either_order`: both explicit
annotation orders have no step. Empty enabling sets are waiting, not a
diagnostic refusal or proof of the business obligation.

### V1-PROT-008 — finite sequence

Owner: FR-052-AC-1 and AC-6.
Consumer: FSL protocol transition system.
Use `it/protocol_system.rs::a_sequence_in_a_branch_keeps_its_order` with
its complete `projected`/`Case` construction. Expect every event projection
to preserve the two events' authored sequence within that branch while
admitting the independent branch's interleavings. The oracle is the finite
set of linear extensions of the explicit edges, not an engine-selected path.

Adverse: take the complete source, recording and assessment call of
`it/protocol_recording.rs::receive_before_send_is_a_causal_order_violation`.
The return-channel edges and per-role local order form the explicit conflict.
Expect global `refuted`, trace position 0 and a `causal-order` obligation
`Violated`/`Misordered` with witness positions `[0,3]`. This input is
well-formed and must reach causal assessment.

### V1-PROT-012 — bounded dynamic roles

Owner: FR-171-AC-1, AC-3; FR-428's replicated-role lifecycle.
Consumer: FSL `ProtocolSystem<Sc>`.
Use `it/protocol_roles.rs::a_retired_role_instance_is_never_spawned_again`:
`World::new(unit(ORIGIN, role(1,"until(r.v >= 1)"), "", run),
["c","d"], [0])`, with that function's exact `inc` attempt body.
Initially either cell may spawn. After one spawns the population bound blocks
the other; after its increment retirement enables the never-spawned cell.
The retired cell remains keyed and never spawns again.

Adverse: use
`a_node_owned_by_a_role_with_no_instance_waits_with_no_role_instance` in
the same module, including its complete role universe and control. Expect
`WaitCause::NoRoleInstance`, no fabricated actor and no step by that role.
This is a lifecycle boundary, not a fatal refusal of the protocol.

### V1-PROT-013 — concrete and symbolic queues

Owner: FR-170-AC-3, AC-6 and AC-7; FR-785 capacity binding.
Consumer: FSL protocol exploration and finite replay.
Use `it/protocol_composition.rs::parallel_join_overflow_and_message_budget`
with its complete finite channel sources and request construction. Preserve
its two branches, channel capacity, overflow selection and `max_messages`.
Its capacity is 1 and both branches send to the same channel. Expect the
unbounded-analysis item `refuted` and the `max_messages:1` item `incomplete`
naming `max_messages`; rejection of the second send cannot establish success.

For symbolic admission select
`a_supplied_trace_over_a_symbolic_capacity_requires_a_bound`. It changes
`capacity 4` to `capacity symbolic(Bound)` in the complete Order world,
supplies the explicitly identified empty trace and leaves the binding absent.
Expect FR-785: the unbound capacity returns `requires-bound` naming the
capacity and each channel whose queue names it, before any expansion; a
symbolic capacity is never `unsupported` (not `unsupported_projection`/
`unbounded-extent`), and no fabricated capacity is executed. The positive construction
in `it/protocol_realizability.rs::a_symbolic_capacity_is_decided_at_its_bound_value_under_bounded`
supplies the exact binding and bounds; use its two bound values unchanged.
The oracle is occupancy at the selected bound, never a default capacity.

### V1-PROT-014 — loop proof obligations

Owner: FR-171-AC-2 and FR-730-AC-1 through AC-3.
Consumer: FSL derived loop-item analysis.
Use `it/loop_proof.rs::a_decreasing_variant_proves_both_loop_items`:
`loop_unit("got.left >= 0", "got.left", "got.left > 0", "dec")`, initial
value 2 and `DerivedLimits::default()` through `analyze_loop`.
The generated source, contracts, Fill model and binder reads are complete.
The invariant holds at 2, 1 and 0; each continuing iteration decreases the
natural variant. Expect both `loop-invariant` and `loop-termination` proved.

Adverse: the first row of
`an_unchanged_variant_and_a_false_invariant_refute_with_replayed_counterexamples`
changes only the operation to `touch`. Expect termination refuted with a
replayable unchanged-variant witness, while the invariant remains proved.
Its second row, invariant `got.left > 0` and `dec`, refutes the invariant
at 0. Neither refutation is a diagnostic refusal.

### V1-PROT-015 — causal edges independent of presentation

Owner: FR-052-AC-6 and FR-050-AC-8.
Consumer: FSL recording assessment.
Use `it/protocol_recording.rs::compensation_order_uses_local_order_when_observation_array_is_reversed`
with its complete paid world and both recordings. Reverse only the observation
array and remap its explicit order indices exactly as the constructor does.
Expect equal causal/compensation outcomes. Observation positions are references,
not causal ordering facts.

Adverse: select the complete four-observation causal-cycle recording in
`receive_before_send_is_a_causal_order_violation`. Expect the same refutation
and `[0,3]` causal witness described for PROT-008. Reversing display order or
sorting identity keys must not turn that edge conflict into success.

### V1-PROT-017 — delivery and ordering premises

Owner: FR-054-AC-1, AC-2 and AC-5; FR-170-AC-1.
Consumer: FSL recording assessment.
Use `it/protocol_recording.rs::duplicate_delivery_is_classified_against_the_channel_premise`.
Its same complete three-observation recording is assessed under every explicit
policy selected by that function. Under `at-least-once`, a second delivery
preserves one authored message and the open channel premise stays `Pending`.
Under `exactly-once-premise`, that premise is `Violated`/`Duplicated`.
Compare the channel-premise verdict; do not manufacture
an extra business effect from either outcome.

Ordering adverse: use
`fifo_channel_premise_detects_reversed_delivery_order` unchanged. Two sends
have equal FIFO key `true`, while the two receives reverse their message
order on `Order`. Expect `channel-premise` at `Order` to be
`Violated`/`Misordered`. The channel and key pair, not timestamps, supplies
the ordering oracle.

### V1-PROT-018 — per-instance activation and guards

Owner: FR-055-AC-1 through AC-4; FR-479 activation binding.
Consumer: Protocol typed activation validation.
Use `tests/tc_003_compensation.rs::tc_003_activation_is_independent_from_truth_and_absence`
with `Surface`, `binding`, its complete scope views and exact temporal result.
Select each explicit active/inactive/open case. Expect activation to follow
the trigger evidence while truth and missing observations remain separate;
absence in an open trigger scope cannot establish inactive.

Adverse: use the complete mutations in
`tc_003_activation_refuses_each_identity_substitution`, preserving its valid
base request. Each refusal's `axes()` is exactly the one changed
`IdentityAxis`: `Workflow`, `Role`, `Effect`, `Predicate`, `Capture`, `Anchor`,
`Trigger`, `ClosureScope` or `CompletenessPopulation`. The same-named trigger of another instance
cannot activate this instance's compensation. The constructors supply the
full temporal evidence, not a Boolean stand-in for its result.

### V1-PROT-019 — frozen captures and timeout branches

Owner: FR-172-AC-3 through AC-5; FR-049-AC-9 deadline assessment;
FR-426-AC-7 model await steps.
Consumer: FSL protocol exploration.
Use `it/protocol_roles.rs::protocol_captures_are_evaluated_in_source_order_when_an_instance_starts_and_frozen`.
The complete `World` has `c.v = 0`, triggers 0 through 3, captures
`lower = x < 2`, `big = not lower`, `fresh = k.v = 0`, and one subsequent
increment. Expect event `E` enabled only for triggers 2 and 3 even after
`v = 1`: `fresh` remains its activation value.

For the await input, use `it/analyze_package_protocol.rs` constructors
`await_request`, `await_controls` and the exact arguments of
`package_await_runs_the_complete_matched_receive_body`. The complete timed
request binds `line-clock`, `Handed` and interval `[0,120]`. Model exploration
has five states and five transitions under `exactly-once-premise`, including
both continuations: the match consumes the message and timeout retains it.
FR-426's model timeout is enabled whenever await waits, with no clock read;
these model paths are not evidence of an observed deadline miss.
Adverse: use `package_await_false_match_keeps_timeout_enabled` unchanged.
The false match takes no successful continuation and keeps timeout enabled;
it is not an invalid-input refusal. The separate
`package_await_ineligible_matches_refuse_in_both_routes` supplies the complete
ill-typed matched action and exact located refusal.

For an observed inclusive boundary, use
`it/protocol_replay_mode.rs::await_protocol()` and
`await_recording(["Start","W1::Seen1","End"])`, preserving the complete
package/recording admission used by `await_siblings_are_not_predecessors_of_each_other`.
Set only `observations[1].clocks` to `{"c":1}`. The `window` obligation for
`P::Main::W1` is `Satisfied`, witness `[1]`, because 1 belongs to `[0,1]`.
Changing only that reading to 2 gives `Violated`/`Unexpected`, witness `[1]`.
Compare this local window, not complete global success: the second await's
missing observation retains its independent result. This clock reading is
explicit observation input; it is not inferred from the array position or
from the clock-free model timeout.

### V1-PROT-020 — effect-triggered registration

Owner: FR-056-AC-1 through AC-3.
Consumer: Protocol compensation `Registry::observe`.
Use `tests/tc_003_compensation.rs::tc_003_registration_requires_effect_and_is_replay_idempotent`.
Its complete definition pairs `definition:one` with `effect:forward` and retry
bound 2. Observing that established effect creates exactly one registration;
replaying the same key returns it with `created = false` and keeps one entry.

Adverse: use that function's explicit send, receive, delivery and failed-attempt
facts before the effect. Each produces an empty registration set. These are
valid non-triggering facts, not diagnostic errors. The one-over definition
population variant is separately refused on `AlgebraResource::Definitions`
without adding registrations or invoking a compensation operation.

### V1-PROT-021 — action, attempt, effect and retry keys

Owner: FR-051-AC-3, AC-5, AC-8; FR-058-AC-6 through AC-8.
Consumer: Protocol compensation attempt algebra.
Use `tests/tc_003_compensation.rs::tc_003_attempts_effects_outcomes_and_retry_bound_stay_distinct`
with all its explicit typed IDs, retry bound and outcomes. Expect distinct
attempt identities to count once each, replay of one identity to count once,
and effects to remain separate objects. The initial attempt counts toward
the bound; timestamp or byte sort cannot supply `retry_of`.

Adverse: retain the same constructor's one-over retry candidate. Expect
`AttemptAdmission::RetryBoundExceeded` with bound 2 before retention,
with unchanged attempt count. Commit and recovery IDs remain different kinds;
[`tests/tc_002_identities.rs::tc_002_newtypes_are_not_interchangeable`](https://github.com/agent-ix/filament-protocol/blob/8b1dc4ef8d58f87039d41639c81654084706db20/tests/tc_002_identities.rs#L49)
constructs all sixteen types for an additional type-boundary comparison.

### V1-PROT-022 — commit and recovery

Owner: FR-057-AC-1 through AC-4 and AC-8.
Consumer: Protocol `assess_ordering` and recovery assessment.
Use `tests/tc_003_compensation.rs::tc_003_commit_violations_follow_only_authored_causal_order`
with its exact registration, compensation effect, commit and four milestones.
Its complete `AuthoredOrder` constructions explicitly supply every edge.
Select the valid forward-effect, registration, compensation-before-commit
order by using pairs `[(0,1),(1,2),(2,3)]` with its same `nodes`.
Expect no ordering violations.

Adverse: the existing `after_commit`, `early` and `late` constructions expect,
respectively, `RegistrationAfterCommit`, `CompensationBeforeForwardEffect`
and `CompensationAfterCommit`. They remain three distinct violations.
The missing-commit variant is incomplete with `MissingOrderingInput::Commit`.
For recovery operands and partial/full separation, select the complete
`tc_003_aggregate_composes_every_atomic_fact_without_inference` constructions
in the same module: achieved partial restoration is not full recovery merely
because the compensation operation succeeded.

### V1-PROT-023 — compensation outcomes

Owner: FR-058-AC-1 through AC-4, AC-10; FR-736 outcome exploration.
Consumer: FSL protocol exploration and Protocol outcome algebra.
Use `it/protocol_compensation.rs::every_compensation_outcome_is_reached`
and `pay_reaches_its_states_with_every_compensation_outcome` with their
complete Pay worlds. Preserve every listed compensation outcome and recovery
predicate. The positive observation is the exact reached outcome set, retaining
attempt failure, timeout, retry and recovery separately.

Adverse: use Protocol
`tests/tc_003_compensation.rs::tc_003_aggregate_composes_every_atomic_fact_without_inference`.
Retain its complete untriggered, pending, unrecovered and partial-recovery
inputs. Expect each atomic fact to survive aggregation; an untriggered
obligation is not demonstrated recovery and a failed attempt is not a
failed recovery relation. No diagnostic refusal replaces these semantic states.

### V1-PROT-024 — duplicate business effects

Owner: FR-051-AC-2 and AC-6; FR-058-AC-10.
Consumer: FSL recording assessment.
Use `it/protocol_recording.rs::distinct_effect_occurrences_and_repeated_effect_keys_are_not_duplicates`.
Its exact repeated key and separate occurrence inputs establish the positive
boundary: re-observing one effect key creates no duplicate, and separate
valid occurrences are not a duplicate of one singleton obligation.

Adverse: use `two_effect_keys_for_one_paid_occurrence_report_a_duplicate_fact`.
The complete paid recording has two exact effect identities for one effect
occurrence and attempt. Expect a duplicate-effect fact beside the original
attempt/recovery facts. `two_successful_attempt_effects_keep_outcomes_beside_the_duplicate_fact`
adds independent outcome retention. Neither input is refused merely for
establishing a duplicate effect.

### V1-PROT-025 — finite trace replay

Owner: FR-433-AC-1 and AC-2; FR-426 transition identity.
Consumer: FSL finite protocol replay.
Use `it/protocol_composition.rs::a_supplied_trace_replays_or_is_declined_at_its_step`.
`order_steps([Send,Receive,Finish])`, `trace_document("good", steps)` and
`prepare_replay_item` construct actual enabled typed transitions, post-state
keys, send records, complete litmus model, snapshot and request documents.
Expect the bare finite-replay claim proved and every recorded successor
reproduced. The independent oracle is the authored send-before-receive sequence
and matching post-state, not the trace producer's verdict.

Adverse: the same function supplies only the original receive step as
`trace_document("stale", steps[1..2])` against the unchanged initial world.
Expect item `declined`, cause `invalid-input` at position 0: no initial send
has enabled that receive. The trace is actual admitted trace syntax; no
wire-shape placeholder is substituted for an enabled trace.

### V1-PROT-026 — global conformance

Owner: FR-059-AC-1 through AC-4; FR-061 independent axes.
Consumer: FSL recording assessment.
Use `it/protocol_recording.rs::a_closed_recording_assesses_observed_and_unobserved_obligations`:
`protocol()`, `complete_observations()`, local order
`{"Buyer":[0],"Seller":[1,2,3]}`, closure `closed` through `recording`.
The complete selected Flow protocol, send/receive correlation, chosen `yes`
case and finish satisfy the selected execution and branch closure premises.
Expect global `proved` and every obligation satisfied.

Adverse: its second construction truncates observations to the first two,
uses `{"Buyer":[0],"Seller":[1]}` and closure `open`.
Expect global `inconclusive` with pending control and closure obligations,
never vacuous conformance. `an_undeclared_role_is_a_correspondence_refusal`
is the separate diagnostic adverse input; it refuses before assessing a
recording against the wrong role universe.

### V1-PROT-027 — local projection

Owner: FR-174-AC-1, AC-2, AC-4 and AC-5.
Consumer: FSL typed projection request.
Select the exact `projection-proved` and `projection-refuted` rows in
[protocol-analysis vectors](../proposals/protocol-analysis/vectors.json).
Use their common complete model, prelude and initial snapshot, `pkg` namespace,
row source, assessed root, selected role, profile, channel/choice premises
and bounds as described by its
[input context](../proposals/protocol-analysis/README.md#input-context).
The full `expected` documents are already independently authored oracles.
Compare them without changing node identities or witness positions.

The positive graph supplies the role's distinguishing evidence. The adverse
hidden choice requires incompatible next actions for a role with the same
local history. Expect the refuted witness's path `PickIt`, `PickedUp` and
zero-based divergent position 1. This recipe uses the typed analyzer boundary;
a missing CLI bridge changes neither the inputs nor the projection rule.

### V1-PROT-028 — realizability

Owner: FR-175-AC-1 through AC-4.
Consumer: FSL typed realizability request.
Select `realizability-proved` and `realizability-refuted` from the same
[complete vectors](../proposals/protocol-analysis/vectors.json), preserving
all common context and each row's `role_knowledge`, `environment`, assessed
root and analyzer identity/version. `null` is unstated, `[]` explicitly empty.
Compare the complete row `expected` documents unchanged.

The positive joint strategy respects every role's local history. The adverse
row supplies indistinguishable histories requiring incompatible actions, with
the violated `Done` obligation. Select `realizability-inconclusive` separately
to assert that unstated premises never become success. A semantic
unrealizability witness is not a diagnostic refusal.

### V1-PROT-029 — assume-guarantee composition

Owner: FR-176-AC-1, AC-3, AC-6 and AC-7; FR-492 exact premise requests.
Consumer: FSL native analysis composition routing and typed provider discharge.
Use `it/analyze_composition_cli.rs` complete `request_for` construction with
`system()`, `BOUNDED`, and items `[composition("SysAGRely")]`.
It writes both complete component source libraries, Counter model and initial
snapshot. The declared edge is `PB::Capped` relying on `PA::Bounded`.
Use the complete source/request construction in
`a_provider_proof_stands_when_every_component_guarantee_is_proved`, selecting
`SysAGRely` in place of `Sys` and retaining its `BOUNDED` component input.
The donor's bare fixed `ProviderVerdict::Proved` response is not the
positive discharge record below.
At the FR-492 planner boundary, construct the positive premise records for
this exact selected declaration, in dependency order. Derive all three slots
from its checked package and dependency closure: slot 0 is `PA::Bounded` in
`test/part-a`, slot 1 is `PB::Capped` in `test/part-b`, and slot 2 is the
`rely PB::Capped on PA::Bounded` obligation. The two component-guarantee
assumption sets are exactly `[[],[0]]`; there is no environment or fairness
slot, and `composition_profile` is `null` for this acyclic declaration.

First establish `PA::Bounded` under the empty sibling-assumption set. Then
establish `PB::Capped` under precisely the established slot-0 guarantee,
over the one shared Counter subject. Both clauses are
`always holds(c.value <= 3)` over their own component's selected
`test/counter` model, receiver `a`, initial value 0, complete finite universe,
`model-steps` clock and `filament.temporal.infinite-trace/v1` profile. Retain
the constructor's exact source/library/model/snapshot identities, bounds,
fairness, stutter closure and correspondence values in each complete FR-331
request/result pair. Derive its obligation and claim node from that
component's checked graph; equal local clause text never substitutes for
the component selection. In the slot keys, retain these request identity
members and add `assumptions:[]` for slot 0 and `assumptions:[0]` for slot 1
as FR-491 and FR-492 prescribe. A `proved` `Capped` result made under no
assumptions also fills the assumed slot-1 context by weakening, and its
discharge entry records the empty used set (FR-176 "Filling a slot by
weakening"). The request carries `documents` with the content digests of the
snapshot and universe bytes.

The independent component oracle is the Counter domain `0..=3`: initial 0
satisfies the bound and every admitted increment preserves it. Both exact
component premises are therefore `proved`. Supply their complete matching
request/result records in slots 0 and 1, with serialized proved entries of
certification `uncertified`; put the slot-0 record at index 0
of the guarantee pool and set `discharges:[{slot:2,guarantee:0}]`.
Use `max_steps:100000`, no environment assumptions and no certified-proof
requirement. These are complete premise records at the planner boundary,
not a plugin's bare composition claim; no certificate is asserted or checked.

Expect the selected composition `proved` with basis `decisive-witness`,
certification `uncertified`, slot outcomes `[proved,proved,proved]`, and a complete
discharge record linking slot 2 to precisely the independently established
slot-0 guarantee. The record preserves the empty context for `Bounded` and
the single `Bounded` assumption for `Capped`. A bare offered composition
`proved` discharges nothing.
This is the positive FR-176/FR-492 oracle, not a claim that the construction
source's current route already executes the assumed premise.

Adverse: use `a_cycle_settles_unsupported_under_every_rule_before_any_premise`,
selecting only `SysCycleAG` and the independent `Local` sibling. Its two
mutual `rely` edges have no selected held powerset profile. Expect composition
`unsupported`, diagnostic `unsupported_projection`/
`unsupported-requested-capability`, detail `kind: composition`,
`form: fixed-point`, and cycle `[PB::Capped,PA::Bounded]`; no premise may be
used to justify itself. `Local` keeps its independent result. This is the
FR-176-AC-3 boundary, not a missing normative rule for all cycles.

### V1-PROT-030 — implementation refinement

Owner: FR-177-AC-1, AC-2, AC-4, AC-5 and AC-8; FR-432 step mapping.
Consumer: FSL `check_refinement` and refinement settlement/replay.
Use `it/refinement_protocol.rs::a_twice_protocol_refinement_holds_uncertified`
with `cas_twice(false,false)`, its exact `World::with_internals`,
`Variant { peek:false, intended_terminal:true, ..Variant::CAS }`, abstract
protocol binding, initial documents and unlimited subject construction.
Two concrete increments correspond to the specification's two increments;
terminal success matches. Expect `TerminalValue::Proved` with
`ProofBasis::Exhaustive`, `Certification::Uncertified`, and `ClosedScope`.
Do not relabel an exhaustive uncertified proof as certified.

Adverse: use `lost_update_protocol_counterexample_replays` in the same module
with its complete world, correspondence and replay construction. Expect the
paired lost-update witness to refute refinement and reproduce under replay:
two concrete updates have no corresponding abstract two-increment state.
The independent arithmetic and correspondence, not a captured verdict,
establish the adverse oracle.

### V1-PROT-031 — model-only recommendations

Owner: FR-182 effect boundary; FR-822-AC-3 and AC-5.
Consumer: FSL native and package protocol analysis.
Use `it/package_recommendation_bridge.rs::package_recommendations_preserve_native_steps_and_replay`
with its exact `SOURCE`, `REQUEST`, `SNAPSHOT`, `MODEL`, file substitutions
and both source/package selections. The complete recommendation example
recommends an increment, then performs one model attempt, then blocks.
Expect a reproduced two-step deadlock witness: first `recommend` with
`type: protocol-recommendation`, `node: Main/Advise`, `role: Auditor`,
`arguments: []`, then `attempt`. The model field is 0 after advice and 1
after the model attempt. The recommendation applies no external effect.

Adverse: use `a_false_package_recommendation_constraint_disables_the_call`.
Only the recommendation constraint changes from `true` to `false`.
Expect an empty prefix and blocked `Main/Advise`, with unchanged model state.
The run-wide `observe-only` refusal of an `attempt` is separately defined at
its exact action by FR-822-AC-2 and AC-5; model-state simulation must not be
mistaken for authority to invoke an external adapter.
## Runtime pairs

Runtime paths are relative to the FSL source tree unless another repository is
named. Protocol paths are in filament-protocol. Observation paths are in
[`filament-observation`](https://github.com/agent-ix/filament-observation).

- **V1-RUN-001.** FR-323, FR-550; FR-180-AC-5/TC-209. Copy the four exact
  `examples/model-identity/{run.json,model.fsl,program.fsl,current.json}` files
  with their relative paths. Request selects native-model-unit/1, model
  `example/identity`, `Correspondence`, current `leaf-1` in `leaves`, handler
  `validate`; profiles and source identities are already fixed by these files.
  Expected Boolean true follows from inherited=3 and effective Leaf field=7;
  replace just current object's field integer `7` with `8`: completed Boolean
  false. For a diagnostic pair remove the required self selection. Admission must
  reject the absent receiver, with no truth. The existing complete constructor is
  `tests/it/config_version_spine.rs::clause_run_command_refuses_a_missing_self_of_an_object_receiver_at_admission`
  (admit stage, refusal cause wrong-observation, exit20; retain this
  constructor's source/snapshot selection).
  Do not report a diagnostic source byte offset on the model-identity mutation
  without the reader's actual location contract.

- **V1-RUN-002.** FR-364, FR-323; temporal replay and FR-114-AC-1/TC-144.
  Use `fsl-command/tests/it_monitor/monitor.rs::monitor_agrees_with_layer_6_replay`'s
  complete `world`, `trace`, and `replayed` constructors, specifically the
  bounded counter 0,1,2 and `REACH_TWO = eventually[0,2] holds(c.value = 2)`
  versus `REACH_ONE = eventually[0,1] holds(c.value = 2)` from
  `a_bounded_eventually_is_tested_or_violated_over_the_counter_trace`.
  All snapshots bind the same counter receiver and the selected clock/profile;
  the supplied trace is the replay subject, not a generated model execution.
  The first formula is true and the second false (first witness at position2
  is outside [0,1]); retain complete execution and distinct settlement basis.
  For diagnostic input take the exact bad-snapshot and empty-loop requests in
  `an_unadmitted_position_or_an_empty_loop_refuses_the_request`; preserve the
  diagnostic's trace position/member, not an invented temporal truth. This
  typed API recipe already supplies context absent from the old counter-monitor
  source-only crosswalk.

- **V1-RUN-003.** FR-059-AC-1, AC-2, AC-5; FR-433/FR-323; TC-059. Use
  `fsl-analyze/tests/it/protocol_recording.rs::protocol()` and
  `recording(complete_observations(), {Buyer:[0],Seller:[1,2,3]}, "closed")`,
  then `assess_recording`. Their helpers select `order_protocol(true)`, package
  `analysis-unit`, protocol Flow, Buyer/Seller instance w-1, m-1/d-1,
  explicit correlations and execution/branch closure premises. Every obligation
  is Satisfied; global label is proved. The exact adverse causal-cycle input in
  `receive_before_send_is_a_causal_order_violation` is admitted, then refuted:
  trace_position=0, causal-order=Violated, cause=Misordered, witness=[0,3].
  **It is not a diagnostic refusal.** The diagnostic partner is
  `an_undeclared_role_is_a_correspondence_refusal`: same protocol, one Placed
  send by undeclared Courier, local_order Courier:[0], open recording;
  refusal cause missing-name and position0, no global truth.

- **V1-RUN-004.** FR-114-AC-1,2,5/TC-144,1162; monitor request spelling is
  FSL FR-644, not a missing FSpec format. Use complete constructors in
  `fsl-command/tests/it_monitor/monitor_incremental.rs::feeding_one_at_a_time_equals_the_batch_over_each_prefix`:
  world(), selected Reaches/Never, MonitorTraceKind::Finite, no external
  binding, DEFAULT_RETAINED_POSITIONS; feed sample(text(level)) at
  levels=[0,1,2,1,0], finish. Reaches becomes true at the third sample; Never
  becomes false there and remains settled. `a_settled_clause_never_changes_and_each_step_names_what_changed`
  independently fixes Never's (changed,settled) sequence:
  [(1,false),(0,false),(1,true),(0,true),(0,true)]. Diagnostic partner is the
  complete timestamped stream in
  `a_regressing_stamp_is_refused_and_the_ledger_equals_the_batch_run`:
  world(), T, stamped_binding(), stamps/levels/watermarks
  [(0,0,0),(2,0,2),(5,1,5),(7,0,5),(6,0,7)], then its covered-watermark
  mutation; expect Watermark contradiction and unchanged session/checkpoint.
  Protocol-member streaming is separately constructed by
  `fsl-analyze/tests/it/recording_population.rs::an_incremental_prefix_assesses_only_the_instances_it_has_begun`.
  Do not label the temporal half alone as qualification of protocol monitoring.

- **V1-RUN-005.** FR-521-AC-1,2/TC-1081; FR-061-AC-4,6,8,10-13/TC-061.
  Use the complete true and false analyze requests of
  `fsl-analyze/tests/it/analyze_request_wire.rs::analyze_items_carry_the_mapped_axes`
  and retain `axes`: activation, execution, truth, settlement. For its proved
  and refuted terminal records the normative projections are respectively
  (active,completed,"true",closed-scope) and
  (active,completed,"false",decisive-counterexample). For an independent scope
  mutation use [`filament-protocol/tests/tc_004_closure_axes.rs::tc_004_changing_one_axis_changes_no_other`](https://github.com/agent-ix/filament-protocol/blob/8b1dc4ef8d58f87039d41639c81654084706db20/tests/tc_004_closure_axes.rs#L263):
  all_axes_admitting(),
  then open each one of Axis::ALL independently. Only the selected established
  fact becomes false; it cannot change another axis. Diagnostic partner:
  `tc_004_an_omitted_axis_refuses_and_is_never_defaulted`, specifically
  ClosureState::new(None,closed decision closure,closed surrounding progress,
  closed surrounding closure,closed global closure) returns exactly
  [AxisOmitted(DecisionScopeProgress)]. This typed locus is the axis enum,
  not an invented JSON pointer. This scope-axis API does not itself establish
  native result/2 production; the two assertions are separately observed.

- **V1-RUN-006.** FR-115-AC-1-7, FR-061-AC-3,7,15,16/TC-145,061;
  FR-285/286/295. Use complete authority constructors in
  `fsl-analyze/tests/it/monitor_authority.rs::genuine_tick_authority_retains_complete_original_values_and_same_emission`
  and `final_emission_retains_actual_read_evidence_without_fixture_reinjection`.
  These include tick_root(), row(root), progress-owner admission, emitted
  checked-package/source/claim/clock/observation selections, and native join
  budgets. Observe the preserved authority identity and exact original typed
  values/read evidence, not reinjected expected records. For a concrete
  participation case use the complete `it/recording_population.rs` constructor
  `a_member_absent_from_the_recording_is_refused_or_refuted`, specifically
  `run("population-unobserved-open", recording(["x"],["x","y"],"open"),
  Some(known()))`. This selects the same complete `FANOUT` model/protocol,
  explicit population members `x,y`, observations of only `x`, and branch
  premises for both members. Expect global `inconclusive` with cause
  `open-history`, and the `y` control obligations at both `LEFT` and `RIGHT`
  to remain `pending`. Declared `y` membership survives its absent
  observation; it is not an empty population. Diagnostic partner is the exact
  one-coordinate claim
  mutation selector
  `changing_only_the_independent_checked_claim_node_role_or_ordinal_refuses_claim`:
  claim node/role/ordinal change must refuse claim rather than mint new evidence.
  The selector fixes its typed NativeJoinLocus and original owner failure;
  do not collapse that to a generic unsupported result.

- **V1-RUN-007.** FR-112-AC-1-7/TC-142, FR-113-AC-5,6/TC-143.
  Use `filament-observation/tests/authority.rs`:
  `tc011_adjacent_windows_count_the_shared_boundary_exactly_once` and
  `tc011_closed_snapshot_uses_only_its_explicit_member_population` are complete
  constructor selectors (including all admitted authority dependencies).
  Their fixed boundary member belongs to the second half-open window only;
  an unlisted snapshot member contributes nothing. A concrete diagnostic
  recipe also available at the FSL consumer is
  `fsl-analyze/tests/it/recording_population.rs::defective_populations_refuse_the_item_or_the_request`:
  run(name,FANOUT,recording([x,y],[x,y],closed),Some([{role:r,members:[x,x,y]}])).
  Expect item invalid_runtime_input/invalid-value, no obligations; the distinct
  missing member identity shape in the same selector refuses request at
  /items/0/population/0/members/0/identity. Temporal windows and protocol
  populations are distinct witnesses; neither is a scalar collection sum.

- **V1-RUN-008.** FR-180-AC-5/TC-209; FR-049-AC-2,8.
  `fsl-command/tests/it/workflow_population_aggregates.rs::write_run(dir,true,false)`
  constructs the whole model, native UNIT, snapshot and native-run/1 request:
  order o1 reservations s1=2,s2=2; refunds r1=2,r2=2; d1,d2 both refer to r1,
  d3 to r2. o2 and its populations are also explicit and never grouped into
  o1. Call recovered(order=o1,reservations,refunds,receipts). Expected completed
  Boolean true: contribution total4, neither receipt-row6 nor amount-dedup2.
  `write_run(dir,true,true)` adds distinct r4=1/d4: completed false (total5).
  Diagnostic `write_run(dir,false,false)` keeps the amounts but marks refund
  scope incomplete: refused incomplete_population/incomplete-scope, population
  exactly `ix://test/workflow-aggregates/refunds`, source location at the
  evaluated population query, no value. Replace the old first `order` argument
  reference with this complete current FR-181 reference; all other constructor
  output remains unchanged:
  `{"type":"reference","universe":{"package":"test/workflow-aggregates","path":["model","object_type","ix://test/workflow-aggregates/Order"],"ordinal":0},"object_type":{"owner_effective_type":null,"original":{"package":"test/workflow-aggregates","node":"ix://test/workflow-aggregates/Order"}},"identity":"6f31"}`.

- **V1-RUN-009.** FR-111-AC-1,2,4-8/TC-141.
  `fsl-command/tests/it/workflow_relationship_navigation.rs::workflow_model`,
  `workflow_snapshot(relationship_set())`, `run_selected` are complete model,
  snapshots, source UNIT and call constructors. Evaluate shipments(o1)={s1,s2},
  shipments(o2)={s3}, paymentAttempts(o1)=p1, paymentAttempts(o2)=p2,
  refunds(o1)=Some(r1), refunds(o2)=Some(r2); shared provider0 has orders{o1,o2}.
  Select complete-empty REFUNDS extent: refunds(o1)=None; partial or absent
  extent refuses incomplete_population/incomplete-scope with relationship
  REFUNDS and no value, as
  `source_relationship_members_distinguish_empty_and_incomplete_extents` fixes.
  Wrong-order/ambiguity input constructors and exact typed refusal cases are
  `filament-observation/tests/admission.rs::tc005_relationship_correlation_has_exact_outcomes`
  and `tc005_relationship_construction_refuses_unknown_reversed_and_foreign_inputs`. Missing is incomplete; conflicting and
  ambiguous refuse. Do not mislabel complete-empty optional navigation as
  missing required correlation. In `canonical_argument_reference(type_identity,key)`
  retain the constructor's `universe` and hex-encoded `identity`, replacing
  only `object_type` with
  `{"owner_effective_type":null,"original":{"package":"test/workflow-relationships","node":type_identity}}`,
  where `type_identity` is the constructor's actual string argument, unchanged.
  This is a complete deterministic replacement rule for every selected call;
  it preserves its exact `Order`, `Shipment`, `PaymentAttempt`, `Refund` or
  `Provider` declaration and never substitutes the old NodeId for that type.

- **V1-RUN-010.** FR-180-AC-1,4,5/TC-209. The executable constructor is
  `examples/config-version/spine.rs::write(dir,case)` with the Case catalog in
  `examples/config-version/cases.rs`; use Healthy, Violating, BoundaryZero,
  BoundaryMax, BelowRange, AboveRange. `examples/config_version_fixtures.rs`
  invokes write for every case. `examples/config-version/requests.sh <case-dir>
  ParentOrder` fixes full current-edition run and compile requests, current
  child, config_history, handler validate. Zero case root0/child1 and maximum
  root999/child1000 are true; violating root3/child2 is false; -1 and1001
  refuse range admission. Independent table and exact refusal source locus:
  `tests/it/config_version_spine.rs::{expected,assert_expected,
  tc_469_step_1_every_case_matches_the_independent_expected_table,
  tc_469_boundary_locus_survives_result_two_round_trip}`. Keep generated unit,
  model, snapshots and package bytes together. Construction and materialization
  are needed; no new ConfigVersion semantics are needed.

- **V1-RUN-011 — timed refund with declared object relationships.**
  FR-180-AC-2,5/TC-209, FR-111-AC-1,2,4-8/TC-141, FR-113/TC-143.
  Construct one full snapshot-trace world as follows; scalar equality does
  not establish any order/payment/refund link.

  Start from `fsl-command/tests/it/workflow_relationship_navigation.rs::workflow_model()`
  and its full `workflow_snapshot(relationship_set())` (the complete ten-object
  world, selected model test/workflow-relationships, population records,
  orders o1/o2, payments p1/p2, refunds r1/r2, shared provider0). Keep the
  declared Order-hasPaymentAttempt-PaymentAttempt and Order-hasRefund-Refund
  relationships and their exact ordered endpoint rows. Set Order's refunds
  target multiplicity from [0,1] to [1,1] for this fixture; both orders have
  their declared refund reference, so no optional-reference coercion occurs.

  Add declared Refund-compensates-PaymentAttempt by copying that same
  constructor's `relationship(PAYMENTS,"compensates",PAYMENT_ATTEMPT,"refund",1,1,"source-to-target")`,
  then set its identity to
  `ix://test/workflow-relationships/relationship/Refund-compensates-PaymentAttempt`
  and sourceEnd.type to the existing REFUND constant; install it in the
  Refund type's relationships array. Add its complete snapshot row using
  `relationship_row(<that exact identity>,true,[instance("r1","p1"),instance("r2","p2")])`.
  This is an explicit typed domain declaration and concrete relationship
  extent, not a link reconstructed from key strings.

  Add required integer fields amount to PaymentAttempt and Refund, and done
  to Refund. The field constructor is the original ConfigVersion
  versionNumber field in examples/config-version/model.semantic-ir.json:
  clone it, set name to amount/done, identity and origin.generated
  generatorIdentity/inputIdentities to `<owner type identity>/<field name>`,
  and typeRef to the existing renamed
  `ix://test/workflow-relationships/VersionNumber` (the inclusive0..1000
  domain). Set p1.amount=10, p2.amount=20, r1.amount=10, r2.amount=20,
  r1.done=0,r2.done=0 in snapshot0; each field is {integer:"<decimal>"}.
  Existing object fields remain exactly as workflow_snapshot emits them.
  Snapshot120 differs only by r1.done=1 and its document identity; use
  identities authority agent-ix, identity timed-refund:s0/timed-refund:s120.
  Keep observation=current, handler anchor settle, complete records
  population, complete relationship extents and exact model identity.

  Complete native source (the compiler admits the same model document above):

  ```fsl
  language "ix:native" edition "1-draft";
  profile v = "filament.model.complete/v1";
  profile t = "filament.temporal.complete/v1";
  profile w = "filament.temporal.timed/v1";
  model Workflow = "test/workflow-relationships";
  dimension Time;
  unit ms : Time = rational(1,1);
  time Workflow::Order dense unit ms;
  temporal RefundDue using w over (o: Workflow::Order)
    clock "model-time" on origin {
      capture paid: Reference<Workflow::PaymentAttempt> = o.paymentAttempts;
      capture amount0: Int[0,1000] = deref(paid).amount;
      eventually[0 ms,120 ms] holds(deref(o.refunds).done = 1 and
        deref(o.refunds).amount = amount0 and
        o.refunds.compensates = paid)
    }
  ```

  Build checked source using the complete parse/select/check construction in
  `fsl-command/tests/it_monitor/monitor_incremental.rs::world_source`, with source
  bytes above and package_input([the model's exact serialized bytes]) in place
  of that helper's empty model input; retain identity agent-ix/monitor-incremental,
  path monitor-incremental.native, package fixture, default SpineLimits,
  no dependencies and no external clock selection. RefundDue uses the dense
  model time declared on Workflow::Order. This is a parameterized constructor
  recipe, not an added implementation API.

  Open the existing MonitorSession::open API as in
  `snapshots_fed_one_at_a_time_equal_the_batch_with_settled_clauses_frozen`:
  clause RefundDue, over Some(OverObject{population:
  "ix://test/workflow-relationships/records",key:"o1"}), kind Timed,
  lower_boundary AuthoritativeOrigin, binding None,
  cover=None, ledger=None, packages the model PackageInput, sources the
  exact source, empty temporal_selections, limits
  limits(DEFAULT_RETAINED_POSITIONS), fresh Cancel. Feed snapshot0 at 0 ms
  and snapshot120 at 120 ms with no order key or missing items. Advance
  through 120 ms and finish. The corresponding batch request
  is the same constructor's PackageTemporalRequest with these two exact
  documents and Timed trace, same receiver and progress; it must agree.
  The `native-monitor/1` request uses the following records in order.

  ```jsonl
  {"observation":"s0","stamp":"0"}
  {"observation":"s120","stamp":"120"}
  {"through":"120"}
  ```

  Independent expected observations: payment captured at origin is p1, amount10;
  o1's refund is explicitly r1 and r1 explicitly compensates p1; at120 r1.done1
  and amount10 satisfy inclusive deadline. No provider or textual key match
  contributes correlation. With identical complete relation graph, changing
  only r2.done to1 while r1.done stays0 cannot satisfy o1: r2 belongs to o2.
  Change r1.amount to9: amount violation. Keep all values but move r1.done1
  snapshot to 121 ms: inclusive120 deadline misses. Omit response and omit
  authoritative progress: pending; progress through120 with complete window
  and no matching refund establishes missed deadline. Mark the required
  Refund-compensates extent incomplete: incomplete input, never success.
  Duplicate its runtime relationship identity with a different target or
  reverse its ordered endpoints: typed relationship admission refusal at the
  supplied relationship, before RefundDue executes. The exact native
  relationship-admission reader owns the code/cause and locus; do not label
  an ordinary amount/deadline violation a diagnostic refusal.

- **V1-RUN-012.** FR-180-AC-3,5/TC-209; FR-058/061.
  Use one complete world from
  `fsl-analyze/tests/it/protocol_compensation.rs::timed_branching()` through
  `Case::new(&body,[0])`, `case.subject("Pay")` and `sc_system` as
  `a_branching_compensated_choreography_runs_end_to_end` constructs it.
  This fixes the complete Fill model, cell `c` at `v=0,w=0`, complete
  universes, selected profiles, source identity, clock selections, role `w`,
  expansion limits and SC memory. There are no external adapters or ambient
  observations. Its two branches are `pay` and `shipment`, joined `all`;
  the refund template, charge/effect/failure controls, await interval
  `[0,120]`, both continuation bodies and required `Due` clause are all
  in that same source.

  The concrete positive path starts with `fork(Both)`, `attempt(C)` in
  `pay::Main` (cell value becomes 1), `effect(Paid)` (one registration),
  `event(Fail)` with Boolean record `true` (one activation), `cattempt`
  of `Pay::Refund` with its sole `M::Attempt` record (cell returns to 0),
  `cend` (that registration becomes `recovered`), `timeout(Wait)`,
  `event(Shipped)` with Boolean record `true`, `join(Both)`, then `finish`
  with Boolean record `true`. Select by `StepKind`, node, branch thread
  and the stated record; the existing `fail` helper selects the exact
  failure record. FR-426 structural rest-point moves add no steps.
  Expect exactly one forward effect, one compensation registration, one
  compensation attempt, recovered state before finish and no live protocol
  instance after finish. Deadlock-freedom over the whole original world is
  proved, including the independent non-activating failure-record alternative.

  Adverse: replace only the template returned by
  `refund("Both::pay::Main::Paid","dec",1,"false","never","true")`
  with its `recover="false"` version, applying the existing window
  substitution `[0,10]` to `[0,120]` to both template strings. Follow the
  same path: the compensation attempt still returns the cell to 0, but
  `cend` is `unrecovered`. This independently separates successful
  compensation from the selected recovery relation. Retry boundary: in
  that same source select `attempts=2,retry="true",recover="true"` and
  take `cfail`, then `cattempt`, then `cend`; count is 2, one registration,
  one established refund effect, recovered. A third attempt has no step.
  The template's finite record and the source's exact predecessor retry
  relation determine identity and eligibility; no receipt is an effect.

- **V1-RUN-013.** FR-181-AC-1-7,13,16-18,30,32/TC-210.
  `fsl-analyze/tests/it/package_simulation.rs::simulation_package_preserves_whole_source_result_and_exit`
  fixes complete counter model, initial state, `bounded()` source,
  `counter_request_with`/`request_members` constructors. Its enumerate row
  uses {kind:simulation,simulation:{mode:enumerate}} and empty overriding
  limits: expected success, exactly4 states/3 edges/one trace. States2 or
  max_steps2 rows are incomplete, never proof or success; seed5/samples3
  gives reproducible sample. Diagnostic mutation of this request max_steps=0
  follows FR-181-AC-32: invalid_runtime_input/invalid-value naming max_steps
  before exploration; path belongs to the simulation member, not source.
  No semantic flip is required to author these constructors.

- **V1-RUN-014.** FR-190-AC-1-9 and generation/shrinking contract/TC-1600;
  FR-192/824. Use
  `fsl-eval/tests/it/model_simulation/model_based_run.rs::counter_run_world("Low","self.value <= 3")`,
  start("s0",[Obj("c1",0,0,None)]), system(world,[initial],["c1"],UNLIMITED),
  run_model_based_state_invariant(system,"Low",sampler(),7,100,8,10000,
  Limits::default().with_max_states(100).with_max_transitions(1000)).
  Complete model operations inc,reset,jam are built by the constructor, bound5.
  Independent oracle: first failure has exactly4 inc steps to4, evidence
  Refuted, failing1, same failing Low clause after shrink; jam unreachable.
  Safe/self.value<=5 variant yields Tested, passing100/failing0/discarded0.
  Diagnostic same Low call with max_cases0 or max_trace_length0 is typed
  InvalidLimit with member max_cases/max_trace_length, before sampling.
  `failing_run_retains_replayable_counterexample_without_losing_coverage` and
  `zero_model_based_limits_are_rejected_before_sampling` fix these recipes.

- **V1-RUN-015.** FR-191-AC-1,4,6/TC-213,338,339,346; FR-395.
  Copy complete `tests/corpus/refinement/hyper-universal-equal.native` and
  `.analyze.json`, preserving relative counter-step-package.json and
  counter-step-v0.json fixtures. This is over model behaviours, with explicit
  initial/universe test:v0, claim Equal, temporal-satisfaction/formula.
  Universal equal is proved; universal-false is refuted. Use the complete
  respective analyze input, not the abbreviated .verdict output as oracle.
  Relational lockstep is an identity-sensitive two-execution comparison,
  not a finite supplied trace population. Diagnostic counterpart is complete
  `hyper-unknown-trace.native` with its `.request.json` (source binding
  missing trace name); preserve the existing expected code/cause/source span,
  not an invented analysis warning. This compile binding refusal does not
  qualify analysis-runtime denial; for a runtime diagnostic mutate the
  declared model receiver selection in the complete analyze request to a
  missing object under complete universe, and use the existing typed subject
  admission refusal. The analysis method and profiles stay fixed.

- **V1-RUN-016.** FR-191-AC-2-5/TC-213; typed finite API in
  `fsl-eval/src/hyper/finite.rs` and complete construction in
  `fsl-replay/tests/it/hyper_finite_replay{,/false_claim}.rs`.
  FiniteTracePopulation::new("population-3","example/Obs",Closed,
  [a:[(0,0),(1,1)],b:[(0,0),(1,1)],c:[(2,0),(1,1)]]), bound3,
  [(Forall,"a"),(Forall,"b")], lockstep determinism input-equal=>output-equal.
  evaluate_finite_hyper gives Proved. Change only c's last output to2:
  Refuted with first false tuple [a,c] at1; replays_finite_refutation accepts
  exactly that tuple/position, rejects [a,b] or position0. Open closure gives
  Inconclusive; bound2 gives RequiresBound{bound:2,found:3}. A shorter aligned
  trace yields tuple Incomplete, not comparison with an unrelated position.
  Diagnostic constructor: append another identity a with records[(0,9)];
  new refuses ConflictingTraceIdentity{identity:"a"}. Same a/same records
  folds idempotently. This is an exact typed consumer recipe; it requires no
  invented population JSON. Add mixed prefix Forall(a),Exists(b) with
  equality at every position: true (choose b=a); reverse to Exists(b),Forall(a)
  over two unequal one-position traces: false, preserving prefix order.

- **V1-RUN-017.** FR-192, FR-824-AC-1, AC-3, AC-6, AC-7/TC-2046.
  `tests/it/request_surface_s1_16.rs::the_verification_plan_member_selects_one_plan_or_refuses`
  fixes MODEL_HEADER+RELEASE_PLAN, bump_directory(unit,["c1"],true), narrowed
  ConfigVersion model, initial s.json, verification_plan initial=s.json,
  max_trace_length8. For the dedicated plan-dispatch packet, explicitly set
  ConfigVersion.operations to [] (`/types/1/operations` in this model), retaining
  every field, population, source claim and dependency. The original constructor
  includes attemptUpdate; it is not an empty-operation model. The dedicated
  input isolates plan settlement with zero-step native cases; RUN014 separately
  retains model-operation traces and coverage. Expected filament.verification-plan-outcome/v1,
  plan Release, safe.status refuted, inputs.max_trace_length="8". This is a
  real plan execution, not just a parser result. Diagnostic selector
  `the_verification_plan_reader_refuses_a_malformed_member_at_its_pointer`:
  seed string "7" gives wrong-value-kind at
  /request/verification_plan/seed; unknown engine gives unknown-member at its
  pointer. Missing max_trace_length for the state model-based step follows
  FR-824's missing-member rule at that member; there is no need to declare
  an unassigned request shape. SOURCE_WITH_PLAN in
  tests/it/package_facade/it/verification_plan.rs supplies exact claim/dependency
  graph and artifact-only emission as a separate assertion.

- **V1-RUN-018.** FR-193-AC-7, AC-23; FR-652/TC-373,1605.
  Complete source+requests `examples/hybrid-braking/{braking.native,
  slow-enough.analyze.json,too-slow.analyze.json}` select exact rational
  dynamics v'=-a,a'=0, Moving0<=v<=20/1<=a<=2, stop at v0,
  model-time/infinite-trace, [0,10]. SlowEnough(v<30) is true; TooSlow(v>5)
  is false. Independent point counterexample: v0=20,a=2,time0 to time8,v4,
  no jump: 20-2*8=4, so it refutes TooSlow; endpoint v5 instead fails replay.
  FR-193-AC-23 fixes this independently of a provider. Only a covering checked
  FR-652 certificate can promote true to certified proof. Diagnostic hybrid
  request construction must use the actual rate-one model admission selector,
  not rename an unsupported backend: all-rate-one hybrid refuses
  invalid_timed_model/rate-one-hybrid at the declaration's source locus.
  Exact refusal constructor is
  `fsl-semantics-check/src/check/hybrid/tests.rs::each_mutation_of_braking_refuses_at_its_span_with_its_cause`,
  using sole_refusal on `hybrid Timer using p { mode A invariant { true }
  flow { t' = 1; } mode B invariant { true } flow { t' = 1; } }\n`.
  assemble() prefixes exact HEADER, source authority a/identity u, path unit.native,
  package fixture, no model or dependencies; expected InvalidTimedModel,
  rate-one-hybrid, source region exactly `Timer`. No inferred byte offset is needed.

- **V1-RUN-019.** FR-194-AC-1-10/TC-1602, FR-823.
  `tests/it/synthesis_request.rs::pick(block,objective)` plus
  run(unit,{declaration:"Pick"}) constructs the complete Digit0..9 request.
  Block Pick*Pick=49, no objective: candidate7, visited8, initially unchecked
  then validated by independently identified value checker. =50: no-candidate,
  visited10, null candidate, not a diagnostic. minimize Pick / Pick>=3:
  optimal validated3, visited4. max_candidates3 on =50 is incomplete with
  synthesis.max_candidates, not no-candidate. Diagnostic set selected
  declaration="Nope" (exact selection cases in
  the_synthesis_member_selects_one_declaration_or_refuses): missing_declaration/
  missing-name at /request/synthesis/declaration. The request and outcome
  documents are already FR-823's; missing authored corpus bytes is not a rule
  gap. A malformed zero limit separately uses FR-823's invalid-value at the
  limit member, not the incomplete-search disposition.

- **V1-RUN-020 — fixture-selected I11 adapter.** FR-182-AC-1..5,
  FR-329-AC-1..3, interface_011; IT-078 is the actual external-adapter
  integration target (IT-071 composes pure domain results). Use I11's existing
  `authorize(typed decision, authority grant, adapter manifest)` and
  `reconcile(request,idempotency key,receipt)` boundary, with the following
  explicitly selected **fixture-only adapter manifest** `refund-fixture/1`.
  This is a closed qualification fixture contract inside FR-329's JsonObject
  members, not a new native-run API or a claim that an adapter is implemented.

  The manifest selects adapter `fixture/refund-adapter/1`, operation `refund`,
  actor `fixture/operator`, subject `order:O1`, action `refund:RF1`, and one
  argument `amount` in exact integer cents, equal to the decision's approved
  `parameters.amount`. Its grant predicate requires
  equality of actor, action and subject to the decision, scope exactly
  `order:O1/refunds`, and rights exactly `["refund"]`. Its clock is a
  fixture monotonic integer-nanosecond clock: decision instant0, initial
  dispatch1, retry2, expiry1000; authorize requires dispatch<expiry. The
  canonical request equality is RFC8785/JCS byte equality. Its stable key
  derivation is the JCS text of the three-string array
  `["fixture/refund-adapter/1","decision:D1","refund:RF1"]`; the key is
  caller-owned as FR-329 specifies and is deterministically derived from the
  FR-182 adapter/decision/effect triple. No hash or ambient identity is used.

  Exact decision JsonObject:
  `{"identity":"decision:D1","result":"result:R1","action":"refund:RF1","actor":"fixture/operator","subject":"order:O1","time_ns":"0","parameters":{"amount":{"type":"integer","value":"1200"}}}`.
  Exact authority_grant JsonObject:
  `{"actor":"fixture/operator","action":"refund:RF1","subject":"order:O1","scope":"order:O1/refunds","expiry_ns":"1000","rights":["refund"]}`.
  Exact effect_request JsonObject:
  `{"adapter":"fixture/refund-adapter/1","operation":"refund","arguments":{"amount":{"type":"integer","value":"1200"}},"identity":"request:Q1"}`.
  The immutable result identity `result:R1` and recommended action identity
  `refund:RF1` are exact supplied fixture inputs. The decision object above
  is their selected record at I11; it makes no claim about executing or proving
  the upstream result. This adapter recipe checks authorization, request
  identity and reconciliation after the caller supplies that decision.

  Start with empty pending-request and receipt history. At dispatch1 authorize
  the above D1/grant/manifest/parameters; persist Q1 before transport. The
  adapter's simulated transport receipt JsonObject is exactly
  `{"identity":"receipt:T1","request":"request:Q1","adapter":"fixture/refund-adapter/1","kind":"accepted","time_ns":"1"}`.
  Construct FR-329 EffectDecisionReceipt with contract_version exactly
  `filament.effect-decision/v1`, the exact decision/grant/key/request/receipt
  above, effect_observation absent, and lineage exactly
  `{"retries":[],"duplicates":[],"supersessions":[],"refusals":[]}`.
  All JsonObjects and the outer object are canonically serialized with JCS.
  This fixes all required outer fields and the selected fixture's inner schema.

  Independent observations: authorization produces exactly one pending Q1 and
  one attributed T1, but no business-effect truth. Reconcile the identical Q1
  and key with T1 at retry2: request count remains1, request identity Q1 and
  receipt identity T1 remain unchanged; record the retry in lineage instead
  of minting Q2. Crash after Q1 persistence before transport, then retry the
  same tuple: reconciliation resumes Q1 and cannot create a distinct effect
  identity. Change amount1200 to1201 while retaining the key: key/input
  contradiction refuses before dispatch and request count stays1. Change the
  grant subject to order:O2 with the unchanged D1 in a fresh empty history: authority mismatch refuses
  before dispatch and request count stays0. The fixture's typed observations
  are I11's `authorized request`, `refusal`, and `one attributed outcome`;
  FR-182/329 do not assign a universal diagnostic enum or JSON error pointer,
  so the corpus must not invent a product code/cause/locus for these outcomes.

  The effect observation is a separate admitted QObs input, never T1 relabelled.
  Use the complete constructor
  `filament-observation/tests/authority.rs::qualified_with_window_and_closure("window:O1","closure-definition:windows")`:
  it binds source:payments,
  schema:refund/v1, binding:refund, signal:refund, order:O1, USD12.00,
  event-time10, ingestion11, complete declared window and exact producer
  authority. Feed its actual admitted observation through that owner's
  authority::observation::derive/read boundary. Only this separate authority
  observation may support the refund business effect; Q1/D1/T1 alone cannot.
  Its existing Order-shipment causal relationship must not be claimed to be
  an FR-111 compensated-payment relationship; the adapter identity/receipt
  separation is the assertion of this row.

  The fixture manifest makes the selected equality, clock and key choices
  explicit and reviewable. The shared specification need not standardize a
  universal grant expiry syntax or adapter key algorithm to qualify this one
  named adapter. No new shared semantic decision is inferred from the missing
  implementation. Actual adapter execution remains unobserved in this
  spec-first recipe.
