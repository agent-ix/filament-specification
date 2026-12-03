---
id: FR-059
title: "Assess finite global protocol conformance"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-006
    type: implements
  - target: ix://agent-ix/filament-specification/FR-052
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-053
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-054
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-058
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-240
    type: references
  - target: ix://agent-ix/filament-specification/FR-247
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-464
    type: references
  - target: ix://agent-ix/filament-specification/FR-737
    type: references
  - target: ix://agent-ix/filament-specification/FR-426
    type: references
---
## Description

When requested for an admitted finite protocol and bound observation history, the conformance evaluator SHALL determine global conformance only against the protocol's exact causal, channel, activation, compensation and closure premises.

## Inputs

A linked finite protocol, exact request, qualified observations, decision-scope
and surrounding-execution progress/closure facts, the complete-global-conformance
closure record, resource limits and selected evaluator capability.

## Outputs

Per-obligation and global conformance results with an independently retained
complete-global-conformance closure state, exact violation or incompleteness
causes and provenance.

## Behavior

The evaluator SHALL accept any observation order consistent with the authored
partial order and channel premises. It SHALL report unexpected, missing,
misordered, duplicated and wrongly correlated events without repairing them.
Open or incomplete histories SHALL NOT establish complete global success: a
global result that no violation refutes and no run limit stops, over a pending
obligation or a closure record that is not `closed`, settles FR-360
`inconclusive` with cause `open-history`, or, over a recording whose protocol
has a fan-out node and whose activated replicated-role population the request
does not state, cause `incomplete-closure-scope` whatever the closure state
([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)). Batch
replay and settled incremental assessment over the same admitted facts SHALL
produce the same semantic results.

The complete-global-conformance closure record SHALL retain one state from
`closed`, `open`, `incomplete` or `contradicted` plus the exact required
execution, branch and workflow closure-premise identities. It is independent of
decision-scope closure, surrounding-execution closure, assessment execution and
completeness. Complete global success requires `closed` and every exact required
premise; a closed decision scope, settled per-obligation truth, completed
assessment or closed surrounding execution cannot substitute for a missing or
non-closed global premise. A strict reader SHALL refuse an omitted, duplicated,
cross-wired or scope-mismatched required premise.

### Recording causal-obligation scope

When assessing an [FR-737](../../objects/interfaces/FR-737-protocol-execution-recording.md)
recording, the evaluator SHALL retain a causal-order obligation for each
communication and a separate causal-order obligation for each `message` or
`effect` edge of the checked protocol's
[derived causal relation](../../objects/interfaces/FR-464-checked-package-protocol-node-bodies.md#derived-causal-relation).
The communication and the checked edge remain distinct assessment subjects
even when their public kind, endpoints, instance and observed witness are
equal. Equal public projections SHALL NOT merge those obligations.

The `sequence`, `branch` and `join` edges are control-flow wiring, not
additional recording causal-order subjects. When assessing those edges, the
evaluator SHALL enforce their ordering and branch/join conditions through the
observed steps' enabledness and the applicable control obligations. When
interpreting [FSL FR-895](ix://agent-ix/filament-spec-language/FR-895)'s
per-FR-052-edge recording obligation, the evaluator SHALL use this recording
scope rather than require a separate causal-order row for a virtual port
edge. Every edge remains in [FR-052](FR-052-represent-bounded-control.md)'s
causal graph, and every protocol step retains its enabling conditions. An
untaken alternative does not supply a predecessor, and sibling parallel
branches remain unordered until their declared join requires them. A missing
required predecessor SHALL remain undecided while the history is open and
violate enabledness when the history is closed; an
observed predecessor that does not causally precede its dependent observed
step SHALL violate enabledness.

When determining recording evidence, the evaluator SHALL use only admitted
observations, their local order and correlations, together with the declared
control and closure premises. Enter/exit ports and structural moves supply no
observation, timestamp or array-position ordering. In particular,
[FR-426](FR-426-apply-protocol-steps.md)'s structural settling moves are not
steps or positions, and a virtual port SHALL NOT require a fabricated
recording entry. A fork or join may be an execution step without being an
FR-737 observation kind; its control condition still has to hold. Excluding a
separate virtual-edge row SHALL NOT satisfy an enabledness or control
obligation whose deciding evidence is absent, or establish complete success
over a non-closed history.

### Worked recording scope

Consider one protocol instance whose root sequence contains a send `Sent`, a
receive `Received of Sent`, a choice `Decide` with a selected `yes` body
containing event `Chosen` and an untaken `no` body containing event `Other`,
then parallel branches containing events `Left` and `Right`, joined by
`join all`, and finally event `Done` and `finish`. All constraints hold and
the choice guard selects only `yes`. All observed steps belong to one role
`R`; the channel sends from `R` to `R`.

A complete recording holds the send, receive, selected-case observation,
`Chosen`, `Left`, `Right`, `Done` and finish, with their exact instance and
binding facts. Its local-order and correlation relation orders the selected
choice before its body, `Sent` before `Received`, both branch completions
before `Done`, and `Done` before finish: `R`'s local order is `Sent`,
`Received`, `yes`, `Chosen`, `Left`, `Right`, `Done`, finish, and the
correlation pairs the send and receive. Its closed closure record holds every
required premise. A second admitted recording exchanges `Left` and `Right`
in that local order; both orders are permitted by the protocol's parallel
branches. Neither recording asserts that its role's local order is an edge
of the protocol definition.

| Subject | Recording assessment |
| --- | --- |
| The send/receive communication | One causal-order obligation, witnessed by the correlated send and receive |
| The checked `message` edge `Sent` to `Received` | A second causal-order obligation with the same endpoint observations, retained separately |
| Root sequence, selected choice and branch/join enter/exit wiring | No additional causal-order row and no synthetic port observations; enabledness and choice/join control enforce the selected path and both required branch completions |
| Untaken `Other` | No predecessor of `Done`; its absence does not require an observation of the untaken branch |

Both branch orders conform. Reordering only the observation array, with all
indices in local order and correlations renumbered consistently, changes no
semantic result. If `Done` is observed but `Right` is absent, `Done`'s
enabledness stays pending while open and is
violated with cause `unexpected` once closed: `join all` has not been
established. If `Done` causally precedes an observed `Right`, its enabledness
is violated even while open. Removing `Done` and finish from an open history
leaves the undecided obligations and closure pending, never proved. No case
is repaired by adding a virtual join observation or omitting the join
condition.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-059-AC-1 | Valid split-shipment and payment/refund observations conform under each permitted branch interleaving. | Test (TC-059) |
| FR-059-AC-2 | Unexpected, missing, causally misordered, duplicate-effect and cross-workflow observations identify their exact violated obligation. | Test (TC-059) |
| FR-059-AC-3 | An open or incomplete history remains pending/incomplete even when no violation has yet been observed, and its global result settles `inconclusive` with cause `open-history`, never `proved`. | Test (TC-059) |
| FR-059-AC-4 | Settled incremental and batch replay results agree for the same protocol, inputs, progress and closure identities. | Test (TC-059) |
| FR-059-AC-5 | Complete global success is available only with a `closed` complete-global-conformance closure record carrying every exact required execution, branch and workflow premise; independently omitting, duplicating, cross-wiring or changing each premise prevents complete success or refuses the record without changing an independently settled per-obligation result. | Test (TC-059) |
| FR-059-AC-6 | A recording of a protocol with a fan-out node, whose request states no activated replicated-role population and in which no obligation is violated, settles its global result `inconclusive` with cause `incomplete-closure-scope`, never `open-history` and never `proved`, with a `closed` closure record and with an open one; the same recording with the population stated and a `closed` record carrying every required premise settles `proved`, and with that population and an obligation pending settles `open-history`. | Test (TC-059) |
| FR-059-AC-7 | The worked recording scope retains separate communication and checked `message`-edge causal-order obligations despite equal public projections, emits no separate causal-order obligations or fabricated observations for its sequence/branch/join ports, and enforces their meaning through enabledness/control: either branch interleaving conforms, the untaken choice body is not a predecessor, `Done` without `Right` is pending while open and violated with cause `unexpected` once closed, `Done` causally before an observed `Right` violates immediately, and an open history without `Done`/finish never establishes complete success. An analogous checked `effect` edge remains a separate causal-order subject. | Test |

## Dependencies

- [FR-052](FR-052-represent-bounded-control.md) through [FR-058](FR-058-preserve-retry-and-partial-recovery.md).
- E/F temporal and observation contracts.
