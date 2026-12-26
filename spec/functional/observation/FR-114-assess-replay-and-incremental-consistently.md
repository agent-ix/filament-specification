---
id: FR-114
title: "Agree replay and incremental settled assessment"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-009
    type: implements
  - target: ix://agent-ix/filament-specification/FR-161
    type: references
  - target: ix://agent-ix/filament-specification/FR-360
    type: references
  - target: ix://agent-ix/filament-specification/FR-094
    type: references
  - target: ix://agent-ix/filament-specification/FR-364
    type: references
---
## Description

For the same admitted observations, binding selection, immutable captures, and
progress/closure input, the assessment service SHALL produce the same settled
per-obligation disposition in batch replay and incremental assessment.

## Behavior

An open prefix that lacks decisive support, missing history, unsupported clauses,
resource exhaustion, and ambiguous membership SHALL remain explicit non-settled
or refused outcomes in both modes. An open subject with decisive witness or
decisive-counterexample support MAY retain its settled truth while its
progress/closure remains open; that result SHALL retain the exact settlement
basis and decision support. A replay result SHALL NOT claim execution by a
production monitor.

### Incremental state and step equality

An incremental assessment SHALL carry between observations exactly the state
the next observation needs: the positions an open activation or a past operator
can still read, each obligation's open future requirements or its settled
result, the progress ledger of [FR-094](../temporal/FR-094-interpret-progress-history-and-closure.md),
and the stamp order of retained observations. After each accepted observation
or progress call, each open obligation's disposition SHALL agree with batch assessment over that
prefix under the latest progress assertion and an open surrounding execution.
At finish, each still-open obligation SHALL agree with batch assessment over the
closed or open trace the end declares. At its deciding call, a settled obligation
SHALL retain the disposition of batch assessment for that input. That disposition,
including its report, settlement, category and truth, SHALL remain immutable at
later calls and at finish. Later evidence SHALL agree with batch assessment on
the category and truth of the settled obligation and on the definite breach
positions. The sole difference permitted by the identity window in the deciding
evidence is the explicitly omitted prefix under
[FR-364](../temporal/FR-364-replay-temporal-counterexamples.md). When a retained
value or work limit prevents evaluation, only the obligation that needs it SHALL
report a resource disposition. A refused or cancelled call SHALL leave the
carried state unchanged and SHALL emit no breach.
The carried state SHALL be restorable from a checkpoint, which is the
state-restoration contract FR-094-AC-6 requires of a restarted monitor, and a
checkpoint taken for another package or obligation set SHALL be refused.

### Breaches and retained evidence

The incremental temporal assessor SHALL report every definite breach for each
admitted trace kind, temporal profile and subject, including observed records and
model-object snapshots. A breach is:

- For `on each`, a violated activation, reported at its activation position.
  A guarded activation is selected when its guard holds.
- For `on origin` with a bounded or unbounded `always`, a position in its
  applicable window whose operand is false, reported at that position.
- For either activation form, an undefined value read by an open activation
  or operand, reported once at the position of the undefined value even if
  several activations read it.
- For any other `on origin` formula, the violation of its single activation.

The assessor SHALL report a breach once, at the first counted call at which the
breach is definite over the admitted positions and progress. Accepted observation
and progress calls are counted from one. An undecided earlier position SHALL neither
delay nor suppress a definite breach. When a breach becomes definite only at
finish under the profile's closed-trace rule, including applicable false
extension, the assessor SHALL report it at finish before the final summary.
Finish uses the count of preceding counted calls. Each later breach SHALL
have its own settled report at the reported
position while the original settled disposition is retained. A later breach of a
violated formula SHALL start its unwindowed evidence at the breach position. Undefined
evaluation retains its evidence through the reported position.

The assessor SHALL use its retention window for recent position identities and
SHALL carry any values that future evaluation still needs subject to the separate
retained-value limit. Expiring an identity SHALL neither advance the absolute
position nor settle an obligation. Where an identity expired within the prefix
that the otherwise equivalent report would cite, the incremental report SHALL
declare the lost prefix as FR-364 specifies. A clause that can have no later
breach SHALL release the evaluation state held for finding further breaches.

When the temporal analysis reports settlement basis `unsettled` (FR-243,
[FR-161](../temporal/FR-161-analyze-infinite-trace-properties.md)
`inconclusive`, [FR-360](../../objects/temporal/FR-360-infinite-trace-result-disposition.md)),
the QObs assessment SHALL agree with that non-conclusive disposition in both
batch and incremental modes and SHALL NOT resolve it to a settled truth in
either mode; agreement on `unsettled` requires the same progress identity, not
merely the same label.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-114-AC-1 | Batch and incremental assessment agree for a decisive-witness satisfied obligation, a decisive-counterexample violated obligation, and a missed-deadline obligation. | Test (TC-144) |
| FR-114-AC-2 | An open prefix without a recorded decisive witness or counterexample, incomplete history, and ambiguous membership remain distinct from violation in both modes. | Test (TC-144) |
| FR-114-AC-3 | Unsupported capability and exhausted retained state remain explicit and cannot become settled success. | Test (TC-144) |
| FR-114-AC-4 | For a temporal result carrying settlement basis `unsettled`, QObs batch and incremental assessment agree on the non-conclusive disposition and its exact progress identity, and neither mode resolves it to a settled truth. | Test (TC-239) |
| FR-114-AC-5 | Observations fed one at a time give, after each, the dispositions of the batch assessment over the prefix received; a settled violation stays unchanged at later observations; a refused out-of-order observation leaves the state unchanged; a checkpoint resumed gives the same later dispositions, and one taken for another package is refused. | Test (TC-1162) |
| FR-114-AC-6 | On stream inputs whose `always` condition is false at absolute positions 2, 5 and 6, the assessor emits exactly one breach at each position on the first definite counted call for each admitted pairing: a `Finite` trace without a ledger under `infinite-trace`, a `Progressed` trace under event-position or fixed-sample, and a `Timestamped` trace under finite-window. This applies to record-sample and model-object snapshot subjects where admitted. Each later breach leaves the first settled report, settlement, category and truth unchanged. An earlier undecided position does not delay a definite later one. | Test |
| FR-114-AC-7 | Event-position and fixed-sample `always (req implies eventually[0,3] ack)` report each missed request once, including a request decided by closed-trace settlement only at finish. For `on each` under infinite-trace, event-position, fixed-sample and finite-window profiles, the emitted positions match all violated activations. An undefined position read by two open activations is emitted once, and one single-activation formula emits at most one breach. | Test |
| FR-114-AC-8 | Against batch evaluation on generated traces, the reported positions equal the definite violated operand or activation positions and the undefined positions read while open. With a four-identity window the verdicts and positions agree with a larger window, with an FR-364 omission marker only on reports that lost part of their prefix. A trace within the window has identical deciding evidence. | Test |
| FR-114-AC-9 | Checkpoint and resume after a breach with an open activation reproduces the later breach sequence and the corresponding checkpoint bytes. A refused observation, refused progress assertion or cancelled call advances neither the count nor carried state and loses or emits no breach. A settled clause with no possible later breach releases its breach-evaluation state. | Test |

## Dependencies

- [Shared foundation](../../../proposals/filament-v1/shared-foundation.md).
- E owns temporal semantics; B owns protocol assessment semantics.

## Status

Accepted by FS04 for replay/incremental equivalence and explicit non-settled
outcomes. Executable full-stack assessment remains Planned.
