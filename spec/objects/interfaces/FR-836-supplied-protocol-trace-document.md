---
id: FR-836
title: "Read a supplied finite protocol trace document"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/FR-520
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-425
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-426
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-433
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-460
    type: depends_on
---
# FR-836: Read a supplied finite protocol trace document

## Description

When a caller supplies a finite protocol execution to an analyze request, the
reader SHALL admit it as the closed `filament.protocol-trace/v1` document
below before replaying its prefix over the request's checked protocol subject.

This supplied execution is distinct from the generated counterexample in
[FR-433](../../functional/protocol/FR-433-replay-protocol-counterexamples.md).
It carries neither a counterexample's claim nor a self-contained subject.

## Properties

The root is a JSON object with exactly the following permitted members.

| Field | Type | Multiplicity | Constraints |
| --- | --- | --- | --- |
| format | String | 1..1 | |
| identity | JsonObject | 1..1 | |
| initial_state | Integer | 0..1 | |
| prefix | JsonObject | 0..* | |

`format` is exactly `filament.protocol-trace/v1`. `identity` is the closed
document selection `{authority, identity}`, both non-empty strings, in the
provision spelling of [FR-331](FR-331-backend-provider-envelope.md).
`initial_state`, when present, is a JSON unsigned integer in
0..18446744073709551615 representable by the reader's native initial-state
index type; omission selects index 0. It indexes the checked subject's
admitted initial-state enumeration, not snapshot bytes or a state key.
The `prefix` member is required and is an array; its element multiplicity
above admits zero or more step objects, in execution array order.

No other root member is admitted. In particular, `subject`, `loop`,
`fairness`, `trace_position`, `kind`, `over_binding`, `blocked` and
`max_live_instances` are not members of this carrier. A root `steps` member
is not an alternative spelling of `prefix`.

## Behavior

### Step wrapper

Each prefix entry is a closed JSON object:

| Member | Multiplicity | Meaning |
| --- | --- | --- |
| `transition` | 1..1 | The protocol transition object defined by [FR-426](../../functional/protocol/FR-426-apply-protocol-steps.md), with the subject and occurrence identities of [FR-425](../../functional/protocol/FR-425-define-protocol-subjects-and-state-keys.md). |
| `post_state` | 1..1 | The closed State locus object `{"key": <StateKey>}` of [FR-331](FR-331-backend-provider-envelope.md); its key uses canonical unpadded base64url. |
| `send_record` | 0..1 | Required exactly when the transition is a `send`; forbidden on every other step. Its object has the send-record spelling defined by [FR-426](../../functional/protocol/FR-426-apply-protocol-steps.md). |
| `recovery_summary` | 0..1 | Required exactly on a `finish`, forbidden on every other step. The instance's pre-state summary is a sibling of `transition` and `post_state`, outside the transition identity, using the shared step-wrapper rule of [FR-433](../../functional/protocol/FR-433-replay-protocol-counterexamples.md) and its reference to FR-736. |

The referenced transition and send-record definitions remain authoritative;
this carrier introduces no aliases, alternate nested members or normalization
between distinct identity spellings.

### Provision and subject

The trace's two-label identity identifies a supplied document. It is not a
protocol instance, message, delivery, business effect, state key or step
position. The provision rules of
[FR-520](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md)
compare a stated selection with the declared identity, refuse duplicate
provision identities and refuse an unprovisioned item reference before item
execution. Reusing one identity in separate requests does not join their files.

The request supplies the checked package, protocol and `over` binding, role
bindings, snapshots and universes, capacity bindings, resolved memory/fairness
context and resource limits. None is replaced by a member of this document.
The prefix is finite: there is no supplied loop, fairness witness or
`trace_position`, and replay does not append a synthetic terminal-stutter
step to complete it.

### Admission

Before replay starts, the reader SHALL structurally admit every step,
including the nested transition and send-record members under their owning
definitions. A later malformed step cannot be hidden by an earlier stale
transition. The reader SHALL refuse missing, extra and mistyped members,
unknown format values, invalid State locus encodings and duplicate JSON
member names. Both identity labels SHALL be non-empty.

A structural trace refusal uses the existing `invalid_runtime_input`
diagnostic and the applicable `missing-member`, `duplicate-member`, `unknown-member`,
`wrong-value-kind` or `invalid-value` cause. An invalid initial-state number
is a shape refusal; a well-formed index with no corresponding admitted
initial state is a replay decline. Whole-request provision failures remain
the request refusals of
[FR-520](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md),
not evidence that a trace ran.

A trace defect pointer SHALL be an RFC 6901 JSON Pointer into the supplied
document, escaping `~` as `~0` and `/` as `~1` within each member token. A
step-associated defect retains its zero-based prefix position. This contract
specifies structural admission before semantic replay, but specifies no
choice of first defect among several structural defects in one document.

### Replay and outcomes

The replayer SHALL execute prefix entries in their array order, beginning at
the selected admitted initial state. Each transition and applicable send
record must agree with an enabled native successor under the checked
subject; its `post_state` must equal that successor's State locus.
On an enabled `finish`, the carried wrapper `recovery_summary` must also
equal the actual FR-736 summary of the finishing thread's instance in the
reached pre-state. A different legal label declines as invalid input at
that prefix position before any bare-success disposition. An out-of-set
label remains a structural refusal before replay.
Object member order and JSON whitespace establish no execution order. A state-key
spelling alone does not establish that the state is reached.

A step that is stale or not enabled declines as invalid input at its prefix
position. An unavailable selected initial state declines rather than proving
an empty execution. A structurally admitted empty or nonterminal prefix is
permitted. Bare success requires all three conditions: every supplied step
replays, no required temporal clause is evaluated, and no protocol expression
is undefined at any replayed state, including the last. Only then does the
prefix have the bare-success finite-replay disposition of
[FR-520](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md).
This success concerns that prefix, not all protocol executions. Required
clauses and undefined protocol expressions retain that requirement's existing
decisions, evidence and dispositions. Source and checked-package routes use
the same carrier and outcome rules.

### Resources

The read and replay SHALL run under the enclosing request's resource limits
and cancellation. Reaching a resource boundary retains the actual typed
limit or cancellation outcome; it is not successful replay or a fabricated
malformed-trace diagnosis. The stage rules of
[FR-460](../../functional/foundation/FR-460-bound-every-stage-by-resource-limits.md)
apply unchanged. This carrier defines no new limit member or nesting-depth
rule.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-836-AC-1 | A supplied document selects `filament.protocol-trace/v1`, its two-label identity and a prefix; root `steps` or counterexample-only members are refused. A provisioned reference selects its own request-local file, including when a separate request uses the same identity. | Test |
| FR-836-AC-2 | A valid supplied trace with `initial_state` omitted replays successfully. A valid trace with explicit `initial_state: 0` settles identically through source and checked-package routes, retaining its trace identity and replayed step count. | Test |
| FR-836-AC-3 | Each step has `transition` and `post_state`, with `send_record` exactly on a send and wrapper `recovery_summary` exactly on a finish under FR-433's rule. Missing, extra, misplaced or invalid conditional members and a missing post-state are refused with the actual member pointer and step position. | Test |
| FR-836-AC-4 | Invalid canonical base64url in a post-state key is refused at that key. A well-spelled but unreached state key, stale transition or different legal finish-summary label from the actual finishing instance's reached pre-state declines at the actual replay position instead of establishing successful replay. | Test |
| FR-836-AC-5 | A valid complete, nonterminal or empty bare prefix uses FR-520's finite-replay success without a synthesized temporal reading. A required formula and an undefined protocol expression retain their actual existing decisions; source and checked-package results agree. | Test |
| FR-836-AC-6 | Before executing an earlier stale step, structural admission refuses a later malformed wrapper or nested transition/send-record object. Missing, extra or mistyped nested members cannot be relabelled as a semantic stale step. | Test |
| FR-836-AC-7 | Duplicate JSON names at the root or within a step or its nested objects are refused before replay; duplicate provision identities remain whole-request refusals and are not duplicate-name detection. | Test |
| FR-836-AC-8 | Missing, empty, mistyped or extra identity labels refuse; a stated provision identity unequal to the declaration and a trace reference naming no provisioned document retain their existing request refusal. | Test |
| FR-836-AC-9 | A defect member containing `~` or `/` produces the corresponding RFC 6901 escaped pointer token; known step-member pointers and zero-based positions are retained. No fixed order among multiple structural defects is required. | Test |
| FR-836-AC-10 | Reading and replay preserve the enclosing request's resource and cancellation boundaries: denied work does not report successful replay, cancellation remains cancellation, and the actual typed reached-limit outcome is retained without a new carrier limit or depth setting. | Test |

## Dependencies

- [FR-520](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md)
  owns document provision, request context and finite-replay dispositions.
- [FR-425](../../functional/protocol/FR-425-define-protocol-subjects-and-state-keys.md)
  and [FR-426](../../functional/protocol/FR-426-apply-protocol-steps.md) own the
  unchanged subject, transition, occurrence and send-record spellings.
- [FR-331](FR-331-backend-provider-envelope.md) owns document selections, State
  loci and strict wire reading; [FR-433](../../functional/protocol/FR-433-replay-protocol-counterexamples.md)
  owns counterexample replay, a distinct document role.
- [FR-460](../../functional/foundation/FR-460-bound-every-stage-by-resource-limits.md)
  owns stage resource and depth rules.
