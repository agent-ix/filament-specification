---
id: FR-433
title: "Carry and replay protocol counterexamples"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-736
    type: references
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/US-006
    type: implements
  - target: ix://agent-ix/filament-specification/FR-181
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-197
    type: references
  - target: ix://agent-ix/filament-specification/FR-425
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-426
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-429
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-430
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-363
    type: references
  - target: ix://agent-ix/filament-specification/FR-785
    type: references
---

# FR-433: Carry and replay protocol counterexamples

## Description

When a counterexample over a protocol subject is produced or replayed, the
analyzer SHALL carry the protocol members stated below and settle its replay
by re-executing it through the protocol system as stated below.

## Inputs

A counterexample over a protocol subject, and the subject's checked package,
initial states, universes, bindings and resolved memory models.

## Outputs

The counterexample wire; and on replay, `reproduced-with-evaluated-witness`,
an `inconclusive` result with cause `replay-parity`, or a typed refusal.

## Behavior

### Wire

A protocol counterexample is the model-check counterexample object with the
members `kind`, `initial_state`, `prefix`, `loop`, `over_binding`, `fairness`
and `trace_position`, read as for a model subject, and these protocol
members:

| Member | Value |
| --- | --- |
| `subject` | `{"type":"protocol-subject","protocol":"<qualified-name>","over":<encoded>,"roles":<map from role ident to binding>}`, with `"capacities":<map from capacity name to "<decimal>">`, the capacity binding ([FR-785](FR-785-bind-symbolic-channel-capacities.md)), present exactly when the clause has a symbolic channel capacity |
| `prefix`, `loop` steps | `{transition, post_state}` with `send_record` exactly on a `send` and `recovery_summary` exactly on a `finish`; `transition` is the step's protocol transition identity ([FR-426](FR-426-apply-protocol-steps.md)) or the terminal-stutter identity, `post_state` the State locus object `{"key": <StateKey>}` (FR-331) of its post-state, and `send_record` the step's send record in the form FR-426 gives |
| `fairness` | the resolved fairness set over the protocol subject, each member with its target and origin ([FR-430](FR-430-apply-protocol-fairness.md)) |
| `blocked` | for `kind: deadlock`, the last state's blocked-thread list ([FR-429](FR-429-report-protocol-deadlocks.md)); absent otherwise |
| `max_live_instances` | for an `on each` subject, the instance budget the run used |

On a `finish` step, `recovery_summary` is a sibling of `transition` and
`post_state`, outside the transition identity. Its value is the instance's
pre-state recovery summary from
[FR-736](FR-736-explore-every-compensation-outcome-and-summarize-instance-recovery.md):
`untriggered`, `pending`, `recovered`, `partially-recovered` or `unrecovered`.
The finish thread identifies the instance whose fact it carries. The summary
is not an attempt or registration outcome, and no other step carries it.

The rest points, binders, queues and memory component of each position are
data a renderer recomputes; the post-state key already binds them. A
missing, extra or mistyped member refuses before replay.

### Port reference

Each control node of a protocol's causal relation has two ports: `enter`,
where control reaches the node, and `exit`, where control leaves it. A
protocol-analysis replay walks the relation from port to port, and when a
recorded step is not a successor of the port the walk stands at, it reports
that port so a reader can find the node in the checked package without the
walk. A *port reference* is the closed JSON object

```json
{"node": <CheckedNodeId>, "port": "enter"}
```

with `node` the control node's `CheckedNodeId` in its FR-322 JSON form and
`port` exactly `enter` or `exit`. It carries no other member. A walk
disagreement with reason `step-not-successor` carries the port reference as
its `port` member (FR-323 "Replay result rows"); a disagreement with any
other reason carries none. A reader SHALL refuse a port reference with a
missing or extra member, or with a `port` other than `enter` or `exit`.

### Replay

Replay SHALL recompile the package, re-admit the initial state, universes and
bindings, build the protocol system under the counterexample's resolved
memory models and instance budget, and re-execute each step:

1. A step whose transition identity is not enabled at its pre-state, or a
   loop whose last post-state is not its entry state, refuses
   `invalid_runtime_input`/`invalid-value`.
2. A `send` step
   without a `send_record`, or any other step with one, is a wire-shape defect
   and refuses before replay, like any missing or extra member.
   A `finish` step without its wrapper `recovery_summary`, a different step
   with one, or a value outside the FR-736 summary set likewise refuses
   before replay. A summary inside `transition` does not supply the wrapper
   member.
   During replay of both `prefix` and `loop`, each enabled `finish` step's
   carried summary is compared with the actual FR-736 recovery summary of
   that finish thread's instance in the reached pre-state. A different
   legal summary label settles `inconclusive`, cause `replay-parity`,
   rather than reproducing the counterexample. This semantic disagreement
   is distinct from an out-of-set label's structural refusal.
3. A lasso is checked against the fairness set over the protocol step
   classes; an unfair loop refuses `invalid_runtime_input`/`invalid-value`.
4. For `kind: formula`, the formula is evaluated over the replayed behaviour,
   with positions and counted distance read by
   [FR-431](FR-431-count-protocol-steps-for-intervals.md). The evaluator
   returning false at `trace_position` settles
   `reproduced-with-evaluated-witness`; true settles `inconclusive`, cause
   `replay-parity`.
5. For `kind: deadlock`, replay enumerates every protocol step at the last
   state, checks that none is enabled, that the state is not intended and
   that it is not instance-limited, and recomputes the blocked-thread list.
   Agreement on all of these settles `reproduced-with-evaluated-witness`; an
   enabled step, an intended state or a different blocked list settles
   `inconclusive`, cause `replay-parity`.

6. For an FR-364 `undefined-evaluation` envelope, replay re-evaluates the expression
   that `where` names at `trace_position`, the prefix's last position: the
   claim's formula for an authored claim, or the protocol expression for an
   undefined protocol expression ([FR-426](FR-426-apply-protocol-steps.md)).
   The undefined value with the carried locus and reason settles
   `reproduced-with-evaluated-witness` and the item `refuted`, cause
   `undefined-evaluation`; a defined value, or an undefined value with another
   locus or reason, settles `inconclusive`, cause `replay-parity`.

Replay reads no engine state. Two engines that return different valid
counterexamples for one item both replay.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-433-AC-1 | The `Fill` deadlock counterexample carries the steps `fork(Both)` and `attempt(A)` as protocol transition identities with post-state keys, `kind: deadlock` and the blocked list, and replays to `reproduced-with-evaluated-witness`. | Test (TC-387) |
| FR-433-AC-2 | A counterexample whose step is not enabled, or whose loop does not close, refuses `invalid_runtime_input`/`invalid-value`. | Test (TC-387) |
| FR-433-AC-3 | A liveness counterexample whose loop starves a branch under the scheduler constraints refuses as unfair; the same loop under a `scheduling adversarial` clause replays. | Test (TC-384, TC-387) |
| FR-433-AC-4 | A deadlock counterexample whose last state enables a step, or whose recorded blocked list differs from the recomputed one, settles `inconclusive`, cause `replay-parity`. | Test (TC-387) |
| FR-433-AC-5 | A counterexample with a missing `subject`, an extra member or a mistyped transition identity refuses before replay. | Test (TC-387) |
| FR-433-AC-6 | Every refutation vector of TC-376 to TC-386 replays to `reproduced-with-evaluated-witness`. | Test (TC-387) |
| FR-433-AC-7 | The `undefined-evaluation` counterexample of an undefined recovery predicate replays to `reproduced-with-evaluated-witness` and the item `refuted`, cause `undefined-evaluation`; the same counterexample with its last step changed so that the predicate is defined at `trace_position` settles `inconclusive`, cause `replay-parity`. | Test (TC-387) |
| FR-433-AC-8 | Each `send` step of a counterexample carries a `send_record`; a `send` step without a `send_record` and a non-`send` step with one refuse before replay as a missing or extra member. Each `finish` carries its instance's pre-state `recovery_summary` beside `transition` and `post_state`, outside the identity; missing, misplaced, non-finish or out-of-set summary members refuse before replay. In both prefix and loop, a different legal summary label from the actual finishing instance's reached pre-state settles `inconclusive`, cause `replay-parity`. | Test |
| FR-433-AC-9 | A protocol-analysis walk that stops at the `exit` port of checked node N because the next recorded step is not its successor reports the port reference `{"node": <N as its CheckedNodeId JSON>, "port": "exit"}`; a reader refuses a port reference with `port` `inside`, with `node` removed, and with an extra member. | Test (TC-2010) |

## Dependencies

- [FR-181](../runtime/FR-181-simulate-finite-executions.md) owns the
  post-state key and replayable traces.
- [FR-426](FR-426-apply-protocol-steps.md), [FR-429](FR-429-report-protocol-deadlocks.md),
  [FR-430](FR-430-apply-protocol-fairness.md) and
  [FR-431](FR-431-count-protocol-steps-for-intervals.md) own the identities,
  blocked threads, fairness set and positions replay reads.

## References

- Design: filament-spec-language ADR-027 PX-1, PX-2, PD-4 and QS-8; the
  model-subject counterexample in ADR-018 CX-1 to CX-5.
- Tickets: Linear STD-140; paired QSL-396.
