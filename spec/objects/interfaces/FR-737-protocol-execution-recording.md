---
id: FR-737
title: "Protocol execution recording document"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-433
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-059
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-035
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-287
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-247
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-288
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-236
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-822
    type: depends_on
---
# FR-737: Protocol execution recording document

## Description

A recorded execution of a deployed system, assessed for global conformance
(FR-059), SHALL be supplied as one `filament.protocol-recording/1` document.
A conformance evaluator SHALL read the document as below and SHALL refuse a
document that breaks a rule with `invalid_runtime_input`, naming the JSON
Pointer of the first offending member.

## Members

| Member | Value |
| --- | --- |
| `format` | the text `filament.protocol-recording/1` |
| `protocol` | the FR-288 qualified definition key of the protocol |
| `execution_instance` | required for an origin-activated protocol: the selected FR-287 workflow key `{authority, kind: "workflow-instance", identity: [byte, ...]}`; equal to the native recording item's selected binding |
| `lifecycle` | optional closed finite-prefix evidence `{initial_state, prefix, bindings, horizon}`, admitted by the original source/package operation as below; omission supplies no lifecycle authority |
| `observations` | an array, each entry one observation (below) |
| `local_order` | per role, the array of observation indices in the order that role performed or observed them |
| `correlations` | an array of `{send, receive}` pairs of observation indices, each pairing a receive with the send of the message it received |
| `closure` | an FR-247 complete-global-conformance closure record, with its state and premise identities |
| `identity` | optional: the recording's own document identity `{authority, identity}`, the spelling a state snapshot uses; an analyze request may state it instead (FR-821). It is not part of any closure-premise identity |

An observation is a closed object:

| Member | Value |
| --- | --- |
| `kind` | one of `send`, `receive`, `attempt`, `effect`, `event`, `commit`, `compensation-attempt`, `recovery`, `activate`, `spawn`, `retire`, `finish`, `recommend` |
| `node` | the qualified name of the protocol node it occurs at |
| `role` | the role name |
| `instance` | the optional typed FR-287 workflow-instance carrier, never a string; when omitted on origin it binds to the admitted `execution_instance` |
| `role_instance` | for an observation by a replicated role, the member reference `{authority, identity}`; absent for a static role |
| `keys` | the FR-287 runtime references the kind requires: a message key and a delivery key for a send or a receive, an attempt key, a business-effect key, a compensation-attempt key and its registration; none for a `recommend` |
| `record` | the bound record, in the canonical value form of the node's record type; for a `recommend`, the canonical FR-822 recommendation record |
| `outcome` | for an attempt or compensation attempt, the FR-236 per-attempt label; for recovery, an offered aggregate label that must equal owner evaluation |
| `evidence` | required on `activate` and `recovery`; permitted on `compensation-attempt` and required there when more than one checked compensation definition applies to its checked forward effect; forbidden on all other kinds; the closed evidence objects below |
| `occurrence` | for an effect, its exact occurrence `{path, ordinal}` in the selected protocol instance |
| `clocks` | an optional object mapping clock names to exact rational readings |

## Rules

### Execution binding

The original native recording item supplies conditional selected bindings
under [FR-520](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md).
Origin requires selected `execution_instance` and the equal recording header;
an omitted origin observation instance inherits that admitted key, and an
explicit annotation must equal it. Origin forbids `workflow_bindings`.
On-each instead forbids the origin selection/header and requires each
observation's own typed key, compared with its explicit selected
`workflow_bindings:{authority,entries:[{observation,instance,activation}]}`
entry. There is exactly one entry per original observation index, including
each equal replay index. Missing on-each carrier/entry leaves relationship
authority unavailable, not a default binding. An empty explicit entry set
with no observations binds no workflow and mints no per-instance summary.

The runtime producer separately selects the expected authority and opaque keys.
The original source/package owner admits the checked protocol/subject and each
key's relationship to a genuine workflow activation occurrence/lifetime in
this original invocation. The carrier supplies no credential/signature claim.
Document identity, closure, role population, equal payload, native ordinal,
array position or sorted key order supplies neither that selection nor its
lifetime relationship. Origin closure premises continue to omit `instance`.

A missing selected binding or required header refuses
`invalid_runtime_input`/`missing-member` at `/execution_instance` in its own
input. A missing/empty identity, wrong authority or wrong kind refuses
`invalid-value` at the child member. Two admitted keys that differ refuse at
`/execution_instance/identity`. These missing-key/header refusals apply to the
origin arm, including empty origin recordings; they do not require an origin
key on on-each. Direct batch/population/incremental entry points carry an
optional selected origin key and optional selected workflow carrier with the
same conditional legality. Wrong arms refuse. Without original native
subject/prefix authority, direct callers can check shapes, identities and raw
obligations but cannot authenticate on-each lifetimes or publish summaries.
No convenience entry generates a key. Incremental reads retain the original
full recording/carrier and await not-yet-read entries without rebinding them.

For selected entry `{observation:i,instance:K,activation:a}`, step `a` must be
the uniquely matched native workflow `StepKind::Activate` in the original
admitted full prefix. Its owner-provided started-instance coordinate follows
the actual created lifetime, never supplies identity bytes. That lifetime
starts at the genuine post-activation state and includes the actual removing
or finish transition, or reaches the exact final horizon while live; it
excludes every later action at a reused ordinal. Immediate removal cannot
authorize later reuse. Observation `i`'s lifecycle-bound action/delta must belong
to that lifetime and actual workflow. One complete external key names one
lifetime, and one selected lifetime has one complete key; several observation
entries/replays may share that pair. Equal trigger records/native coordinates
do not merge distinct activation occurrences.

Compare each selected key with the observed key exactly under the separately
selected authority. Wrong authority/kind or unequal identity, duplicate entry,
out-of-range selector, non-Activate claim, wrong-lifetime action, same key
rebound after removal or unequal keys for one occurrence is the precisely
typed evidence refusal at its selected member under
`/request/items/<item>/workflow_bindings/...`, retaining known raw rows.
Recording-side identity contradictions keep their recording-relative locus.
Missing authentic prefix/successor/action coverage leaves authority incomplete.
Preserve admitted occurrence/lifetime relationships under the original operation
for read-back; no replay or candidate-result-derived relationship is admitted.

### Activation and recovery evidence

`compensation-attempt.evidence` is exactly `{definition}` when present.
It carries the same structural compensation declaration identity as activation
and recovery, without trigger, checkpoint or record members. When exactly one
original checked compensation definition applies to the observation's actual
checked forward-effect node, omission resolves to that uniquely admitted
candidate. When more than one applies, evidence and its definition are required,
even if the registration labels differ. The original declaration owner proves
uniqueness; the first template, most recent activation, label convention, numeric
ordinal or offered native transition supplies no default. An explicit invalid
definition is never replaced by a sole candidate.

For `compensation-attempt`, `activate` and `recovery`, the evaluator SHALL admit
the required evidence shape, resolve the exact structural definition in the
actual originally selected source/package protocol and check its applicability
to the observation's actual checked forward effect as ordinary recording
admission. These checks precede every verdict, retained assessment/raw row,
safe-row projection and native prefix factory, whether lifecycle metadata is
present or absent. Missing required evidence refuses `invalid_runtime_input`/
`missing-member` at `/observations/<i>/evidence`; an empty evidence object names
`/observations/<i>/evidence/definition`. A malformed structural identity retains
the original shared key reader's typed error and available category-member locus:
`Shape` names the definition root; `Package`, `Path` and `Ordinal` name its
`package`, `path` and `ordinal` members, respectively; `Key` preserves the
available `EmptyPackage`, `EmptyPath` or `OrdinalOutOfRange` member attribution.
These errors carry no nested failing array index, so none is promised or
invented by rescanning, a second parser/walker or a dependency change. Original
allocation/admission failures keep their typed owner rather than becoming shape
errors. A well-shaped foreign,
unknown or effect-inapplicable definition refuses `invalid_runtime_input`/
`invalid-value` at `/observations/<i>/evidence/definition`. Extra evidence fields
refuse ordinary closed-shape `invalid-value` at the actual member. No such
ordinary admission failure retains an assessment or rows. This expressly changes
the former foreign/effect-inapplicable activation/recovery definition boundary:
those definitions are raw admission failures, not post-raw lifecycle refusals.

After this raw qualification succeeds, a disagreement with the authentic native
template, registration, thread, generation, checkpoint, trigger, record or capture
remains the exact post-raw lifecycle-evidence refusal with the same admitted
assessment and funded safe rows. Original unavailable-owner, budget, allocation,
poison and cancellation failures retain their actual typed source and phase;
they are not malformed-definition aliases. Raw declaration qualification does
not establish a genuine native registration or lifecycle relationship.

`activate.evidence` is exactly `{definition, trigger, checkpoint}`.
`definition` resolves the checked structural compensation declaration;
`trigger` indexes the actual admitted trigger observation. A causing transition
at prefix index `k` requires `checkpoint:k+1`. Checkpoint 0 is the authentic
initial state. The original owner evaluates the guard and captures at their
original anchor, retaining exact values and the registration/thread delta.
Compensation registration and activation are folded into their causing
Event/send/receive transition. Native `StepKind::Activate` creates an on-each
workflow instance and is not a compensation-activation transition. An effect
is an Event carrying the genuine BusinessEffectOccurrence. Effect, trigger
and activation annotations may share a causing step only when its authentic
pre/post delta establishes all those roles.

`recovery.evidence` is exactly `{definition, checkpoint}`. Its bound native
`CEnd` or `CExpire` at index `k` requires `checkpoint:k+1`. The admitted
observation's recovery record must equal the native step's record. The existing
checked Boolean recovery predicate and frozen capture frame decide successful
or failed completion; an actual timeout transition decides timed-out completion.
An undecided predicate skips its successor and supplies no completion fact.
Offered `recovery.outcome` must equal that actual result. `pending` is not a
Boolean recovery-expression result. This contract introduces no
target/achieved/population bridge or multivalued recovery evaluator.

### Lifecycle prefix and final horizon

The closed `lifecycle` members have these meanings:

| Member | Value |
| --- | --- |
| `initial_state` | Nonnegative JSON integer selecting the authentic initial-state sequence of the original admitted model/protocol subject; never a supplied state key or workflow identity |
| `prefix` | Array of the full native protocol step wrappers defined by [FR-433](../../functional/protocol/FR-433-replay-protocol-counterexamples.md), in the ProtocolCounterexampleWire/ProtocolWireStep spelling |
| `bindings` | Array of closed `{observation, transition}` nonnegative integer indices into the original observations and supplied prefix |
| `horizon` | Closed `{observations:N, checkpoint:L}` with `N` exactly the original admitted recording's observation count and `L` exactly `prefix.len()` |

The evaluator SHALL retain raw transition JSON and match each wrapper uniquely
against genuine bounded native successors under the original admitted source
or package owner. ProtocolTransition has no standalone Deserialize codec.
The existing raw-step reader/matcher owns its encoding, required `send_record`
and full `post_state` comparison. On a `finish`, it also compares the wrapper's
`recovery_summary` with that instance's actual pre-state summary under the
FR-433 rule, like the other wrapper members. Every post key must equal the computed full
concrete protocol key, including lifecycle, captures and compensation threads;
a quotient key or caller-supplied state is no authority. No counterexample
envelope, source recompilation, invented step or second transition codec is
admitted by this interface.

Every relevant observation-class representative has exactly one matching
causing/completion step. Equal full-key replays with equal admitted facts may
bind several observation indices to that same step. Legitimate distinct
annotations of one atomic causing step may share it. Duplicate identical pairs
and contradictory multiple steps for one representative refuse. A caller may
not select an earlier summary horizon or a shorter recording slice.

### Recommend steps in the prefix

A native `recommend` step ([FR-822](../../functional/protocol/FR-822-declare-observe-only-protocol-boundaries-and-typed-recommendations.md),
FR-426 transition identity with `step` `recommend` and its `recommendation`
record) is a structural step. A `recommend` step changes no model value,
compensation registration or queue (FR-822); its successor differs from its
predecessor only by the control advance the protocol defines for that step, in
which the thread moves to its next cursor and binds its binder. The bound
prefix entry's `post_state` SHALL equal the full key of that native successor,
and any other claimed post key refuses `invalid_runtime_input`/`invalid-value`
at `/lifecycle/prefix/<k>/post_state`.

The step is covered by matching, never by skipping. The recording shows it as
one `recommend` observation. Its closed member set is `kind`, `node`, `role`
and `record`, plus `instance` and `role_instance`. `kind`, `node`, `role` and
`record` are its required shape members. `instance` and `role_instance` keep
exactly the presence, inheritance and disposition rules the other kinds have:
`instance` inherits the admitted `execution_instance` on origin, and on on-each
an observation without its own typed key leaves relationship authority
unavailable under [Execution binding](#execution-binding), not a
`missing-member` refusal; `role_instance` is present for a replicated role and
absent for a static one. The evaluator SHALL match the step as below:

- The prefix wrapper of the step must equal a genuine native `recommend`
  successor that the protocol offers at that prefix position.
- Exactly one `recommend` observation is bound to the step in `bindings`.
- The observation's `node` resolves to the checked protocol node by identity,
  never by spelling, and that checked node and the observation's `role` must
  equal the step's checked node and role.
- The observation's `record` must equal the step's canonical FR-822
  recommendation record in every member (`type`, `node`, `role`, `actor` when
  present, `instance`, `operation`, `receiver` and `arguments`).

These cases are not conforming, in three classes that keep the boundaries of
[Authority failure and retained recording facts](#authority-failure-and-retained-recording-facts):

Ordinary recording admission (closed shape), which retains no assessment or
raw rows:

| Case | Disposition |
| --- | --- |
| The observation carries a member other than `kind`, `node`, `role`, `record`, `instance` and `role_instance` | `invalid_runtime_input`/`unknown-member` at that member |
| The observation lacks `node`, `role` or `record` | `invalid_runtime_input`/`missing-member` at that member |
| The observation's `node` resolves to no checked `recommend` control of the protocol | `invalid_runtime_input`/`invalid-value` at `/observations/<i>/node` |

Post-raw lifecycle evidence refusals, which retain the known raw rows and
recording identity and omit the summary and global proof:

| Case | Disposition |
| --- | --- |
| The wrapper's `post_state` is any key other than the full key of the native successor, including a changed model value, compensation registration or queue, or control not advanced | `invalid_runtime_input`/`invalid-value` at `/lifecycle/prefix/<k>/post_state` |
| The bound observation's checked node or `role` differs from the step's checked node or role | `invalid_runtime_input`/`invalid-value` at `/lifecycle/bindings/<j>/transition` |
| The bound observation's `record` differs from the step's canonical record | `invalid_runtime_input`/`invalid-value` at `/observations/<i>/record` |
| A second observation is bound to the same `recommend` step | `invalid_runtime_input`/`invalid-value` at the later entry `/lifecycle/bindings/<j>/transition` |

Unavailable authority, FR-059's incomplete-input disposition with known raw
rows retained:

| Case | Disposition |
| --- | --- |
| No observation is bound to the `recommend` step | missing coverage: lifecycle authority unavailable |
| The wrapper at position `k` claims a recommendation the protocol does not offer there (another operation, receiver, argument vector, role or node, or no enabled `recommend`), like every other prefix mismatch | missing coverage: no genuine native covering prefix, lifecycle authority unavailable, never an `invalid-value` refusal at `/lifecycle/prefix/<k>` |
| The prefix omits a `recommend` step that a later step depends on, so the later wrapper at position `k` is not a successor the protocol offers there | missing coverage: lifecycle authority unavailable; the omission is never conforming |
| An on-each `recommend` observation has no typed `instance` | relationship authority unavailable, as for every other kind |

A `recommend` observation has no runtime key, so the equal-replay rule for
keyed observations never lets two observations share one `recommend` step.

### Closed scope and causal coverage

Summary scope is all checked compensation definitions and registrations of
every originally admitted workflow instance, across all `N` observations.
It includes all relevant effects, triggers, attempts, compensation effects,
recoveries, cend/timeouts and selected commits. It is not a caller-selected
subset of registrations or facts convenient for a desired label.

The evaluator SHALL require coverage in both directions before publishing any
instance summary. Every relevant admitted observation class must match its
native step or verified folded delta, including records, captures, attempts,
outcomes and observed late cend. Conversely, every prefix step or pre/post delta
that creates, activates, captures, attempts, commits, completes, expires, closes
or otherwise changes a scoped registration, thread or summary must have the
corresponding admitted recording fact in the same horizon. An unobserved cend,
expiry, registration or activation cannot change the summary. Only genuinely
structural settling/control steps with no independent observation and no
lifecycle/capture/summary-authority delta may be unbound; a `recommend` step
is not one of them and needs its one bound observation (above). Unobserved or
unsupported causal/model dependencies leave authority unavailable.

After legitimate replay/atomic-role contraction, bindings must preserve every
relevant `local_order` edge and send/receive correlation, hence their transitive
causal order. Distinct physical actions require strictly increasing transition
indices. Equality is permitted only for verified atomic roles or replay aliases,
never for distinct send/receive, attempts, effects or completion actions. An
enabled native prefix cannot repair a mapped causal inversion. Concurrent
classes may take a consistent interleaving, but differing possible summary
facts under insufficient evidence leave authority unavailable. Prefix order
never adds edges to the raw recording's causal relation.

The origin FR-287 workflow key joins its admitted original execution. On-each
joins each explicit selected opaque key to its admitted original activation
occurrence/lifetime through FR-520's carrier, then follows that genuine lifetime
in native states. It never joins by bare ordinal, matching label or payload.
Exact business-effect identity and checked node/thread-path/occurrence ordinal
must join the genuine BusinessEffectOccurrence; checked template plus effect
must join the actual RegistrationKey and lifecycle delta. Cross-definition,
cross-workflow and same-text foreign joins refuse. Internal instance/thread
ordinals remain coordinates and never become an external workflow key.

The selected workflow carrier establishes that identity relationship only.
It is not a raw recording fact covering native workflow Activate, and no
admitted workflow-start observation arm has yet been identified. It therefore
cannot discharge the reverse lifecycle-delta coverage above. Compensation
`activate.evidence` remains a folded compensation delta, not workflow-start
evidence. Actual on-each summaries remain unavailable until genuine
original-owner workflow-start evidence is supported under unchanged coverage;
there is no inferred exception, new observation arm or partial promotion.

Each summary comes only from the authentic state at final checkpoint `L`,
covering all original scoped observations and lifecycle changes. Intermediate
activation checkpoints cannot hide a later observed cend. Final state and
original closure must agree on covered finish, selected commit and closed
registration facts; open future history supplies no completion. A genuinely
bound empty origin can use verified `L:0` when no relevant action is present.
The original operation retains admitted checkpoint/binding/coverage facts for
read-back; result validation does not run the engine again.

### Authority failure and retained recording facts

Raw causal/ordering/retry obligations are assessed independently first. A
well-formed protocol-deviating recording may have no enabled native covering
prefix. Missing coverage, appended native-valid but unobserved cend, truncation
before an observed cend, unavailable checkpoint or disabled optional witness
step leaves lifecycle authority unavailable. It yields FR-059's existing
incomplete-input disposition with known raw rows retained, not a repaired run,
fabricated pending summary or invalid-recording reclassification.

After ordinary checked-definition/effect admission above, explicit malformed
or contradictory native lifecycle metadata has its own typed
evidence refusal: `invalid_runtime_input`/`invalid-value` or `missing-member`,
at `/lifecycle/...`, `/observations/<i>/evidence/...` or, for a bound
`recommend` observation whose record differs from its matched step,
`/observations/<i>/record`. This includes
out-of-range indices, forged native identity/record joins, contradictory bindings,
impossible claimed post keys, checkpoint other than `k+1`, earlier horizon and
explicit causal inversion. Undefined native lifecycle members refuse `unknown-member` at their
member. Retain independently decided raw rows and recording identity with that
precisely identified evidence refusal; omit summary/global proof. Ordinary
recording admission and identity contradictions retain their original refusal
rules and gain no partial-row exception.

The source/package replay and read-only registration/status access remain in
the existing native lifecycle owner under original budgets, memory, cancellation
and subject authority. Known `Activated` with its authentic live compensation
thread supplies Pending; missing lifecycle/completion evidence alone does not.

### Observation and closure admission

- **Causal order.** The recording's causal order is the transitive closure
  of `local_order` and `correlations`. No timestamp, clock reading, array
  position or key order supplies causal order (FR-226 "Causal order").
- **Absence.** An absent observation is never defaulted. An absent
  `clocks` reading leaves a window undecided, never satisfied.
- **Identity.** One complete key re-observed with equal facts is replay of
  one subject. The same key with different facts is an identity
  contradiction, and the document is refused (FR-058).
  For compensation registration, activation, recovery and attempts, the complete
  scope includes the original workflow key, actual admitted checked compensation
  definition, opaque registration label and actual registration/effect generation.
  An attempt additionally retains its supplied compensation-attempt key in that
  scope. Equal labels under different actual definitions are distinct subjects,
  not replay or an identity contradiction; equal facts under the same complete
  qualified key replay once. Unequal facts under that key retain the existing
  first-differing-member refusal, including `/outcome`. `retry_of` resolves only
  inside the same definition-qualified registration lifetime. Native slot/thread
  ordinals cannot replace the actual effect occurrence or generation. The one
  observed business effect applies to all its checked compensation definitions
  without being duplicated or relabeled per definition; attempt and recovery
  facts join only their admitted definition and registration scope.
- **Identity contradiction diagnostic.** Reusing an attempt, effect,
  compensation-attempt or other required complete observation key with unequal
  binding facts is refused as `invalid_runtime_input` / `invalid-value`. The
  diagnostic names the JSON Pointer of the first unequal member in the later
  observation, not merely its observation index. Compare members in this fixed
  order: `kind`, `node`, `role`, `instance`, `role_instance`, `keys` (keys by
  UTF-8 member name), `record`, `outcome`, `clocks` (keys by UTF-8 member name),
  then `occurrence` (`path` before `ordinal`), then `evidence` (`definition`,
  `trigger`, `checkpoint` in that order). When an object member is present
  on only one observation, the pointer names that member in the later
  observation, even if it is absent there. Escape each JSON Pointer token by
  replacing `~` with `~0` and `/` with `~1`. The refusal never emits an
  obligation or duplicate-effect fact for the contradictory observation.
- **Closure.** Complete global success needs `closure` in state `closed`
  with every required premise (FR-059-AC-5).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-737-AC-1 | A document with each member well formed is read. A missing `protocol`, an observation `kind` outside the list, a `local_order` index with no observation, and a correlation pairing two sends are each refused at their pointer. | Test (TC-1784) |
| FR-737-AC-2 | Reordering `observations` while renumbering `local_order` and `correlations` consistently yields the same causal order, and changing only clock readings changes no causal edge. | Test (TC-1784) |
| FR-737-AC-3 | One message key with two delivery keys reads as two deliveries of one message; one business-effect key repeated with equal facts reads as one effect; the same key with a different record is refused as an identity contradiction. | Test (TC-1784) |
| FR-737-AC-4 | Reusing a business-effect key with an unequal `record` or `occurrence.ordinal` refuses as `invalid_runtime_input`/`invalid-value` at `/observations/<later>/record` or `/observations/<later>/occurrence/ordinal`, respectively. Equal replay is retained once, while a distinct key for the same occurrence remains a duplicate-effect fact under FR-059. | Test |
| FR-737-AC-5 | Two different FR-236 labels for one exact definition-qualified compensation-attempt/admitted-observation pair refuse as an identity contradiction at the later observation's `/outcome`; a single exact label is published with its attempt observation, never substituted for an aggregate recovery result. The same opaque attempt label under another actual admitted definition is a distinct attempt, not this contradiction. | Test |
| FR-737-AC-6 | Origin source and package recordings with zero observations, exact closure and equal selected/header opaque workflow keys admit that key unchanged. Missing selected/header keys, empty identity, wrong authority/kind and key substitution with unchanged document identity refuse at the specified member; textual instance annotations refuse. | Test |
| FR-737-AC-7 | After ordinary checked-definition/effect admission, a genuine causing step's folded registration/activation delta admits the exact trigger, definition, registration, captures, anchor and checkpoint k+1. Binding compensation activation to on-each StepKind::Activate, forged trigger/checkpoint, wrong native identity or capture/record substitution refuses as typed evidence retaining actual raw rows; effect/trigger/activation may share one verified causing step. Foreign or effect-inapplicable activation definitions instead refuse ordinary admission without rows under AC-13. | Test |
| FR-737-AC-8 | Native cend evaluates the admitted Boolean recovery record and frozen captures on source and package routes: true yields recovered, false unrecovered, actual timeout timed-out, and undecided supplies no successor. Offered labels must match. Pending comes only from an authentic final Activated registration and live compensation thread, never an evaluated-Pending predicate or absent completion. | Test |
| FR-737-AC-9 | A numeric initial-state selector and existing raw full native step wrappers match genuine bounded successors, required send_record and full concrete post keys. Negative/string/out-of-range selectors, forged post keys, wrong records and checkpoint other than k+1 refuse at their evidence member; no standalone ProtocolTransition decoder or supplied state authority is accepted. | Test |
| FR-737-AC-10 | Every relevant observation and every lifecycle/capture/thread/summary-changing native step/delta in all original workflow/definition/registration scope has coverage in the other direction. Appended unobserved cend/expiry/registration or truncation before observed completion leaves authority unavailable, retaining raw findings on incomplete-input; a valid prefix alone proves no summary. | Test |
| FR-737-AC-11 | Exact workflow/effect-occurrence/template/RegistrationKey joins and mapped local-order/correlation edges hold after legitimate replay/atomic contraction. On-each keys are admitted against separately selected authority and genuine original activation lifetimes; same-key rebinding after ordinal reuse, unequal keys for one lifetime, wrong-lifetime actions and non-Activate selectors refuse at the selected member. Missing relationships/native authority remain incomplete. Foreign joins, inverse edges or collapsed distinct actions refuse; equal replay adds no transition and only final exact N/L supplies summaries. Selected carrier entries do not cover workflow Activate as raw facts: without a genuine admitted workflow-start observation arm, unchanged bidirectional coverage keeps actual on-each summaries unavailable. | Test |
| FR-737-AC-12 | A raw compensation-before-effect or over-bound attempt remains its exact violated row when no native-valid covering prefix exists. After ordinary definition qualification, missing coverage yields incomplete-input; explicit contradictory native lifecycle metadata yields its exact typed evidence refusal and locus, both retaining known rows without summaries/global proof. Ordinary recording admission, including foreign/unknown/effect-inapplicable definitions on attempt, activate or recovery, gains no partial-row exception. | Test |
| FR-737-AC-13 | Source and genuine-package compensation-attempt observations with more than one actual checked definition applicable to their checked forward effect require closed evidence `{definition}`, even with differing registration labels: missing evidence or definition refuses missing-member at its exact observation member. Exactly one applicable definition permits omission and produces the same raw facts as its explicit matching definition; explicit invalid evidence never falls back. For compensation-attempt, activate and recovery, malformed structural identities retain the original shared key-reader typed error and available Shape/Package/Path/Ordinal/Key category-member locus, without inventing unavailable nested array indices or a second parser; extra evidence fields refuse closed-shape invalid-value at the member, and foreign/unknown or same-protocol wrong-effect definitions refuse invalid_runtime_input/invalid-value at evidence/definition before any assessment/rows/native factory. Former activation/recovery foreign-definition controls assert this no-row boundary. A raw-admitted definition A bound to a genuine definition B native transition instead retains the actual A rows and exact post-raw lifecycle refusal; checkpoint/trigger/record/capture controls retain their post-raw boundary. | Test |
| FR-737-AC-14 | Two actual checked definitions for one effect may share workflow, opaque registration and compensation-attempt labels while retaining two distinct qualified attempts and definition-local recoveries. Equal replay under one complete qualified key retains the first original representative once; changing only outcome under that same key refuses at the later /outcome, while changing to another valid definition gives a distinct attempt. retry_of never crosses definition/registration lifetimes. Interleaving the two definitions' observations with unchanged supplied causality preserves their own outcomes/witness indices without extra native physical steps; reused non-live native slot ordinals never merge actual business-effect generations. | Test |
| FR-737-AC-15 | An origin recording whose prefix holds a `recommend` step before the step it recommends (an observe-only role's `Main/Advise` before another role's bound `attempt` at `Main/Apply`), with exactly one `recommend` observation bound to that step whose `node`, `role` and `record` equal the step's checked node, role and canonical FR-822 record, has lifecycle authority available: it does not yield incomplete-input or an evidence refusal, and, against the otherwise equivalent protocol without the `Advise` control assessed over its own genuine prefix (`Main/Apply` alone) with the `attempt` observation alone, the recording with `Advise` has exactly one extra satisfied `Advise` enabledness row (FSL FR-895 gives one enabledness row per observation, so `Apply`'s witness index shifts from 0 to 1), while the raw global result, closure, lifecycle authority and every common row are equal after mapping corresponding observation indices, witnesses included; the result is not refuted. Raw enabledness treats a `recommend` predecessor of another role per FSL FR-895 rule 1 (the recommend exception), so the recommendation neither makes `Apply` undecided nor violates enabledness. The omission cases stay on the original protocol (AC-17). | Test |
| FR-737-AC-16 | A `recommend` prefix wrapper claiming a recommendation the protocol does not offer at that position (another operation, receiver, argument vector, role or node, or no enabled `recommend`) is classified like every other prefix mismatch, as missing coverage that leaves lifecycle authority unavailable under FR-059's incomplete-input with the known raw rows retained, never as an `invalid-value` refusal at `/lifecycle/prefix/<k>`; a bound `recommend` observation whose `node`, resolved by checked node identity rather than spelling, or whose `role` differs from the step refuses `invalid_runtime_input`/`invalid-value` at `/lifecycle/bindings/<j>/transition`; one whose `record` differs from the canonical FR-822 record in any member (`type`, `node`, `role`, `actor`, `instance`, `operation`, `receiver`, `arguments`) refuses at `/observations/<i>/record`; each of these lifecycle evidence refusals (binding and record) retains the known raw rows and recording identity. A `recommend` observation carrying any member other than `kind`, `node`, `role`, `record`, `instance` and `role_instance` (for example `keys`, `outcome`, `evidence` or `occurrence`) refuses `unknown-member` at that member, and one lacking `node`, `role` or `record` refuses `missing-member` there, each as ordinary recording admission that retains no assessment or raw rows. A `recommend` observation by a replicated role that carries its `role_instance` and an explicit origin `instance` equal to the admitted `execution_instance` is admitted and matched like one that inherits `instance`; an on-each `recommend` observation without its typed `instance` leaves relationship authority unavailable and is not refused `missing-member`. | Test |
| FR-737-AC-17 | A recording that omits the recommendation before `Main/Apply` is never accepted as conforming: with the `recommend` step absent from the prefix, the `Main/Apply` wrapper is not a successor the protocol offers there and is classified as missing coverage, FR-059's incomplete-input with the known raw rows retained, not an `invalid-value` refusal at `/lifecycle/prefix/<k>`; with the step present but no observation bound to it, lifecycle authority is unavailable and the result is FR-059's incomplete-input; with two observations bound to it, the later binding refuses `invalid_runtime_input`/`invalid-value` at `/lifecycle/bindings/<j>/transition`. | Test |
| FR-737-AC-18 | A bound recommend step whose `post_state` equals the native successor key, with only control advanced, is admitted; a claimed post key with a changed model value or unadvanced control refuses `invalid_runtime_input`/`invalid-value` at `/lifecycle/prefix/<k>/post_state`. | Test |

## Dependencies

- [FR-059](../../functional/protocol/FR-059-assess-finite-global-conformance.md):
  the assessment that reads the recording.
- [FR-035](../../functional/foundation/FR-035-bind-ecosystem-subjects.md),
  [FR-287](../protocol/FR-287-authority-qualified-runtime-subject-reference.md),
  [FR-247](../protocol/FR-247-complete-global-conformance-closure-state.md)
  and [FR-288](../protocol/FR-288-qualified-protocol-definition-identity.md).
