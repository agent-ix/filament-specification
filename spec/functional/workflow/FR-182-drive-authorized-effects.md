---
id: FR-182
title: "Drive authorized idempotent workflow effects"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-012
    type: implements
  - target: ix://agent-ix/filament-specification/AD-008
    type: references
  - target: ix://agent-ix/filament-specification/FR-822
    type: references
  - target: ix://agent-ix/filament-specification/FR-835
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-329
    type: references
  - target: ix://agent-ix/filament-specification/FR-287
    type: references
---

# FR-182: Drive authorized idempotent workflow effects

## Description

When an application accepts a typed formal decision, the workflow boundary SHALL require explicit authority and an idempotency identity before requesting an external effect.

## Inputs

The typed recommendation (the FR-822 record), its [approval](#approval), the
authority grant, the admitted adapter manifest
([FR-835](../../objects/interfaces/FR-835-effect-adapter-manifest.md)), the
supplied current instant `now` (the adapter reads no clock) and the adapter's
recorded request and receipt state.

## Outputs

Rejected recommendation (a typed refusal reason below), effect request plus
attributed receipt, `DeliveryRejected`, or typed adapter failure/incomplete
outcome (including `UncertainDelivery`).

## Behavior

Evaluators emit recommendations only. The adapter validates authority scope,
binds one decision to one idempotency key and records request/receipt identities.
Retries reconcile the same request. A transport receipt is not a business effect;
effect observations re-enter through the observation authority contract.

## Effect-adapter protocol

The evaluator emits an immutable recommendation. A human or policy decision
binds its identity, actor, authority grant, decision time and approved effect
parameters. The adapter derives one idempotency key from the adapter identity,
the approved decision occurrence and the effect identity, persists the pending request before
transport, and reconciles retries against that record. A reused key is valid
only for byte-identical canonical request content. Transport receipts update
delivery state; separately observed domain events establish business effect and
re-enter evaluation as new evidence. No evaluator or analyzer invokes an
adapter directly.

This is the observe-or-recommend boundary of every model run: running a model (evaluation, simulation, exploration, analysis and replay)
applies a protocol `attempt`, `effect` or `commit` only to the model state the
run holds, and every result it returns (a verdict, a counterexample, a
simulated behaviour, an enabled step) is a recommendation. The language
implementation that runs models SHALL perform no external business side
effect, start no process, open no network connection and hold no adapter.

The run-wide boundary composes with the source-level observe-only boundary of
[FR-822](../protocol/FR-822-declare-observe-only-protocol-boundaries-and-typed-recommendations.md):
a role or control written `observe` additionally leaves the model state the
run holds unchanged, its `recommend` controls emit typed recommendation
records naming the action they recommend, and a run that selects `boundary`
`observe-only` treats every step of the protocols it runs as observe-only.

## Approval

An approval is a closed canonical JSON document (RFC 8785) from a trusted human
or policy approver, supplied through the approval channel:

| Member | Value |
| --- | --- |
| `actor` | the approver identity |
| `decided` | the decision instant |
| `recommendation` | the exact canonical FR-822 recommendation record it approves |
| `occurrence` | `{result, instance}`: `result` is the `{authority, identity}` of the analysis result document that emitted the record, and `instance` is the FR-287 workflow-instance key `{authority, kind: "workflow-instance", identity: [byte, ...]}` of the workflow subject |

The adapter derives the effect request from the approval and the manifest
entry; the caller supplies no part of it.

## Authorization

`authorize` checks, in this order, before it writes anything:

1. The manifest is admitted (FR-835).
2. The supplied recommendation is byte-equal to `approval.recommendation`.
   Otherwise `ApprovalMismatch`; this refuses a substituted operation,
   receiver, node or argument vector.
3. The recommendation's `operation` names a manifest entry E. Otherwise
   `OperationNotInManifest`.
4. `approval.actor` is in E's `approvers`. Otherwise `UnapprovedActor`.
5. The grant's `actor` equals `approval.actor` and its `action` equals E's
   `effect`. Otherwise `AuthorityMismatch`.
6. The grant's `subject` equals the canonical `receiver` of the
   recommendation. Otherwise `AuthorityMismatch`.
7. The grant's `scope` equals E's `scope`. Otherwise `ScopeMismatch`.
8. The grant's rights include every right in E's `rights`. Otherwise
   `RightsMissing`.
9. `grant.issued <= approval.decided <= now < grant.expiry`. Otherwise
   `Expired`.

The adapter never mints authority.

## Occurrence and key

The idempotency key is the RFC 8785 text of
`[manifest.adapter, approval.occurrence, E.effect]`. The derived request is
`{adapter, operation: E.effect, arguments, identity: key}`, with `arguments`
byte-identical to the approved record's `arguments`.

The pending record persists the full approval (`actor`, `decided`,
`recommendation`, `occurrence`), the grant and the derived request. On reopen
the adapter rebuilds an index from each occurrence to its key from the pending
records. Authorization precedes the occurrence lookup: an input that fails one
of the ordered checks above refuses with that check's reason and writes
nothing, whether or not its occurrence is recorded. A redelivered approval
whose grant has expired refuses `Expired`, and a changed grant lacking a
required right refuses `RightsMissing`, not `KeyConflict`. For an input that
passes every check, `authorize` looks up the occurrence before it admits any
key:

- the same approval, grant and request for a recorded occurrence is a retry of
  that key;
- any different approval, grant, effect or request for a recorded occurrence
  is `KeyConflict`, with no second pending record and no transport call;
- two separately approved occurrences are two keys and two requests, even when
  their recommendation records are byte-identical.

Reconciling a key that is already pending (resending it and admitting its
acknowledgements below) does not pass through `authorize`; a grant that
expires after the pending record was written does not refuse that
reconciliation.

## Delivery

For a pending key the adapter:

1. checks the transport-call allowance; a call over the allowance is an
   operational fault and writes nothing;
2. commits a write-ahead dispatch record `{key, at}`, where `at` is the
   supplied instant of the attempt;
3. sends the derived request through a transport that meets the FR-835
   transport obligation.

Every dispatch of a key carries the same request identity. On reopen or retry
the adapter resends only by that identity; it never derives a fresh request.
An `in-flight` answer or a transport fault ends the attempt as the typed
incomplete outcome `UncertainDelivery`; the key stays pending for a later
resend, which the transport deduplicates.

## Acknowledgement intake

One intake path admits every acknowledgement: the answer to a send, an
externally redelivered acknowledgement, and each stored acknowledgement read
on reopen. Before any write it checks that:

- `kind` is `accepted` or `rejected`;
- the acknowledgement `identity` is nonempty;
- `request` equals the derived request identity and `adapter` equals the
  manifest's `adapter`; otherwise `ReceiptMismatch`;
- the key has at least one dispatch record; an acknowledgement for a pending
  key with none (after a crash before dispatch, or a call the allowance
  denied) refuses `NotDispatched`, writing no event, making no send and
  producing no receipt, on delivery and on every redelivery after reopen;
- `first_dispatch.at <= time <= now`, where `first_dispatch` is the earliest
  dispatch record of the key; an earlier time is `StaleReceipt` and a later
  time is `ReceiptMismatch`.

A second acknowledgement for a key that is canonically identical to the first
is recorded as a duplicate and enters `lineage.duplicates`; any difference is
`AckConflict`, writes nothing and leaves the first acknowledgement standing.
An accepted acknowledgement yields the FR-329 receipt in the FR-835 spelling. A
`rejected` acknowledgement is recorded and yields the typed outcome
`DeliveryRejected` with no receipt. Reopen re-checks each stored event with the
same predicates, rebuilds its indexes and writes nothing.

## Observed effect

The delivery outcome and the observed effect are separate. An accepted
acknowledgement yields a receipt with no `effect_observation`; it records
delivery and never advances the workflow. The adapter records an observed
effect for a key, once, only from an attributed observation by the entry's
`observer` (FR-835), and only when all of these hold:

1. The observer supplies an FR-737 recording item that FSL settles with
   lifecycle authority, not incomplete-input. The recording, its
   `assessed_root.observation` and the invocation below have the observer's
   authority (otherwise `ObservationAuthorityMismatch`), and the item's and the
   recording header's `execution_instance` equal `approval.occurrence.instance`
   (otherwise `InstanceMismatch`, even when the item and header agree).
2. The `recommend` observation bound to the recommending step (`Main/Advise`
   in the reference workflow) has a `record` byte-equal to
   `approval.recommendation`. FR-737 matches that record only against the step
   the protocol offers, which another enabled application can satisfy; a
   different valid recommendation, for example for another receiver, gives
   `ObservationSubjectMismatch`.
3. A selected invocation document has the request identity as its identity,
   and its operation, receiver and ordered arguments equal the approved
   recommendation's `operation`, `receiver` and `arguments`. The selected pre
   and post snapshots name that invocation; the post snapshot is the one
   `assessed_root.observation` names, and the assessed subject is that
   receiver. Otherwise `ObservationSubjectMismatch`.
4. The native transition at the applying node (`Main/Apply` in the reference
   workflow) applies the approved application: its operation, receiver and
   ordered arguments equal the approved recommendation's. FR-426 lets that
   step choose its own application, so a genuine native successor with another
   argument vector or receiver gives `ObservationSubjectMismatch`.
5. The receiver's field values in the pre and post snapshots equal the model
   values before and after that native transition, and those values differ.
   Unchanged values give `NoDomainChange`; values unequal to the native ones
   give `DomainChangeMismatch`.
6. The `attempt` observation keyed to this request identity has the FR-236
   outcome `successful` and is bound through `lifecycle.bindings` to that
   native transition.

A `failed`, `timed-out` or `pending` attempt, an unbound attempt, an
authority-unavailable result or a missing observation records no observed
effect and leaves the key delivered but unobserved. No refusal here writes an
event. Replaying an observation for a key already observed adds no event and
calls no transport. Only an observed effect produces a receipt with
`effect_observation` (same key, request and transport receipt) and only it
lets the post snapshot become the next run's initial state.

## Recovery

A compensating decision is its own approval, occurrence and key. The adapter
reports a workflow instance recovered only when FR-059's `instance_recovery`
entry for the exact `approval.occurrence.instance` has `outcome` `recovered`
(FR-736) and every compensating request the adapter issued for that instance
appears, keyed to its request identity, as a covered `compensation-attempt`
observation in the same complete recording. Any other outcome
(`partially-recovered`, `unrecovered`, `pending`, `untriggered`), an absent
entry or a missing compensating request is not recovered. FR-236 per-attempt
facts are never read as recovery, and the original request is never reissued
or altered.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-182-AC-1 | A valid authority and fresh idempotency key issue one typed request and retain an attributed receipt. | Test (TC-211) |
| FR-182-AC-2 | Duplicate delivery with the same decision/key does not request a second external effect. | Test (TC-211) |
| FR-182-AC-3 | Missing/mismatched authority, reused key with different inputs or receipt/effect substitution refuses. | Test (TC-211) |
| FR-182-AC-4 | Crash-and-retry after pending-request persistence reconciles the same request without issuing a distinct effect identity. | Test (TC-211) |
| FR-182-AC-5 | Only an attributed domain observation can establish the business effect; recommendation, decision and transport receipt cannot. | Test (TC-211) |
| FR-182-AC-6 | Exploring and simulating a protocol whose `attempt` applies an operation that writes a model field changes only the returned model states; the run issues no adapter request, starts no process and opens no connection, and the language implementation's evaluation and analysis components have no dependency on an adapter, process or network facility. | Test (TC-1523) and Inspection |
| FR-182-AC-7 | Simulating a protocol whose observe-only role `Auditor` holds a `recommend` of an operation that writes a model field, under the default run mode, returns behaviours whose `recommend` steps carry recommendation records and keep the model state, while an `attempt` by another role of the same operation changes the returned model states; the run issues no adapter request for either; under `boundary` `observe-only` the same protocol refuses at the `attempt` before any step. | Test (TC-2019) |
| FR-182-AC-8 | `authorize` binds the approval before any pending record: a recommendation that differs from `approval.recommendation` in any member refuses `ApprovalMismatch`; a grant whose actor differs from the approval's or whose action differs from the entry's effect, or whose subject differs from the record's receiver, refuses `AuthorityMismatch`; and a grant with `approval.decided` before `issued`, or `now` at or after `expiry`, refuses `Expired`. Each refusal leaves zero events in the adapter's store and zero transport calls. | Test |
| FR-182-AC-9 | The key is the RFC 8785 text of `[adapter, occurrence, effect]`. For inputs that pass every authorization check, the same approval delivered again, including after a drop and reopen, is a retry of one key and one request; a different recommendation, grant or request for the same occurrence, including after reopen, refuses `KeyConflict` with one pending record and zero sends after the conflict; two results that emit byte-identical recommendation records give two occurrences, two keys and two requests. A redelivery of a recorded approval after its grant expired refuses `Expired`, and a changed grant for a recorded occurrence that lacks a required right refuses `RightsMissing`, each with no event and no send; reconciling the already pending key after that expiry still resends by its request identity. | Test |
| FR-182-AC-10 | The transport-call allowance is checked before the dispatch record is written, and a call over it writes nothing and sends nothing. A first send that stays in flight, followed by a drop, a reopen and a resend answered `in-flight`, yields `UncertainDelivery` without a fresh request; once the delayed application completes, the next resend by the same identity returns the original acknowledgement, and one effect is applied in total. A different canonical request under the same identity is refused by the transport (FR-835). | Test |
| FR-182-AC-11 | Every acknowledgement passes one intake: an unknown `kind`, an empty identity, or another request or adapter refuses before any write; with pending at instant 1 and the first dispatch at 5, an acknowledgement timed 3 refuses `StaleReceipt` and one timed after `now` refuses `ReceiptMismatch`, each with no write and no send; a canonically identical redelivery after reopen adds exactly one duplicate event and one `lineage.duplicates` entry with no send, a different second acknowledgement refuses `AckConflict` with no write; a `rejected` acknowledgement yields `DeliveryRejected` with no receipt; and two reopens leave the event count and bytes unchanged. | Test |
| FR-182-AC-12 | An accepted acknowledgement yields a receipt with no `effect_observation` and does not advance the workflow. The effect is observed, once, only when the observer's settled recording item matches the approval instance, the bound `Main/Advise` record is byte-equal to `approval.recommendation`, the invocation matches the request identity and the approved operation, receiver and ordered arguments, the native `Main/Apply` transition applies that same operation, receiver and argument vector, the receiver's pre and post snapshot values equal the native `Main/Apply` before and after values and differ, and the attempt keyed to this request is `successful` and bound to that transition. A genuine `Main/Advise` record for a receiver other than the approved one (with two receivers enabled), or a genuine native `Main/Apply` successor (with matching invocation and snapshots) that applies another argument than the approved one, refuses `ObservationSubjectMismatch` and does not advance. A post snapshot still at the pre value refuses `NoDomainChange`, a different value `DomainChangeMismatch`, another invocation or receiver `ObservationSubjectMismatch`, another authority `ObservationAuthorityMismatch`, and agreeing item and header keys that differ from the approval instance `InstanceMismatch`; a `failed`, `timed-out`, `pending` or unbound attempt, or a missing observation, leaves the key unobserved; none of these writes an event, and a replayed observation adds no event and no transport call. | Test |
| FR-182-AC-13 | An instance whose FR-059 `instance_recovery` entry for the exact approval instance is `recovered`, with every compensating request the adapter issued for it covered as a `compensation-attempt` observation in the same recording, is reported recovered. A `partially-recovered`, `unrecovered` or `pending` entry, an absent entry, or a `recovered` entry missing one issued compensating request is not recovered, even when every compensation attempt is `successful`; the original request is never reissued. | Test |
| FR-182-AC-14 | With the pending record at instant 1 and no dispatch record (the adapter stopped after the pending record, or the call allowance denied the dispatch), an otherwise matching acknowledgement timed 3 refuses `NotDispatched` with no event, no send and no receipt at intake at 3 and again after a reopen at 4. After the first dispatch at 5, replaying that same acknowledgement refuses `StaleReceipt` with no event and no receipt, because its time is before the first dispatch. A valid acknowledgement timed at or after 5 and no later than `now` is admitted. | Test |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
