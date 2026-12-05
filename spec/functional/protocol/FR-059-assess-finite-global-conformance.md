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
receive `Received of Sent`, then parallel branches containing events `Left`
and `Right`, joined by `join all`, and finally event `Done` and `finish`.
All constraints hold. All observed steps belong to one role `R`; the channel
sends from `R` to `R`.

A complete recording holds the send, receive, `Left`, `Right`, `Done` and
finish, with their exact instance and binding facts. Its local-order and
correlation relation orders `Sent` before `Received`, both branch completions
before `Done`, and `Done` before finish: `R`'s local order is `Sent`,
`Received`, `Left`, `Right`, `Done`, finish, and the correlation pairs the
send and receive. Its closed closure record holds every
required premise. A second admitted recording exchanges `Left` and `Right`
in that local order; both orders are permitted by the protocol's parallel
branches. Neither recording asserts that its role's local order is an edge
of the protocol definition.

| Subject | Recording assessment |
| --- | --- |
| The send/receive communication | One causal-order obligation, witnessed by the correlated send and receive |
| The checked `message` edge `Sent` to `Received` | A second causal-order obligation with the same endpoint observations, retained separately |
| Root sequence and parallel branch/join enter/exit wiring | No additional causal-order row and no synthetic port observations; enabledness and join control enforce both required branch completions |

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

### Recording obligation entries on the wire

The per-obligation results of a recording assessment are the `obligations`
array of a `global-conformance` result item of the `filament-outcome/1`
document ([FR-520](../tooling/FR-520-carry-analyze-requests-and-results-as-documents.md),
[FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)). Each
entry is `{obligation, verdict, cause, basis, witness}`: `obligation` is
`{kind, node[, instance]}`; `verdict` is `satisfied`, `violated` or `pending`;
`cause` is present only with `violated` and is one of `unexpected`,
`missing`, `misordered`, `duplicated` and `wrongly-correlated`, the lower-case
kebab spelling of this requirement's causes; `basis` is `observed`; and
`witness` is the array of the recording's observation indices that show the
verdict, in the order stated below. This is the one place the wire is
decided. A writer and a reader SHALL use these spellings and no other, and a
reader SHALL refuse another `verdict`, `cause` or `kind` spelling in an
entry with `invalid_result`/`unknown-cause` at the entry's pointer (FR-331
"Wire spellings of result causes and proof bases"). No new diagnostic code is
added: a verdict is a result, not a refusal, and the refusals of a recording
document stay FR-737's `invalid_runtime_input`.

**Channel premise.** The obligation of one channel
([FR-054](FR-054-bind-channel-premises.md)) is the entry with `kind`
`channel-premise` and `node` the channel's declared name, with no `instance`.
Its verdict, cause and witness are:

| Observed | `verdict` | `cause` | `witness` |
| --- | --- | --- | --- |
| A second delivery of one send under `at-least-once`, `unknown` or an interval whose upper bound admits it, with the closure not `closed` or the premise otherwise undecided | `pending` | absent | `[]` |
| A second delivery of one send under `at-most-once`, `exactly-once-premise` or an interval whose upper bound is at most 1 | `violated` | `duplicated` | the indices of the receive observations of every delivery of that send, ascending |
| Under a `fifo` ordering policy, two receives of one FIFO key partition whose order reverses the order of their sends | `violated` | `misordered` | the send indices then the receive indices of the first reversed pair, each pair ascending |
| A delivery count below the interval's lower bound in a `closed` recording | `violated` | `missing` | the send index |

The distinction FR-054 draws between an admission refusal and a
channel-premise violation is kept: a premise the protocol does not admit is
refused before any verdict, and a recording that breaks an admitted premise
is a `violated` entry.

**Window.** The inclusive await-timeout or compensation-deadline
obligation is the entry with `kind` `window` and `node` the await or
effect node, with its `instance`. Its `witness` is the one observation index
whose clock reading it judges. A reading inside the inclusive interval is
`satisfied` with no `cause`; a reading outside it is `violated` with `cause`
`unexpected`; no reading is `pending` in a recording that is not `closed`
and `violated` with `cause` `missing`, and an empty `witness`, in a `closed`
one. The reading is the exact rational of the observation's `clocks` member
(FR-737); no array position, key order or model timeout supplies it.

**Compensation registration.** One registration
([FR-056](FR-056-register-compensation.md)) is one entry with `kind`
`compensation`, `node` the forward effect's node, and `instance`. The
registration key is not a member: the entry count is its only public
trace, so the registry's `created` flag has no wire member. The first
observation of a key creates its entry, and every replay of the same complete
key adds no entry and no `witness` index; a key that is paired with a second
admitted definition has a second entry. Its `witness` lists the registering
effect observation, then the compensation attempt and recovery observations of
the registration in observation order. A key reused with a different record
is FR-737-AC-3's identity contradiction, refused before any entry. The
`verdict` and `cause` are the entry's own (FR-057, FR-058):

- `satisfied`: the registration has a settled recovery and no violation.
- `pending`: no violation and the recording is not `closed`, or an ordering
  input is missing (below). A missing input is never `violated` and never
  `satisfied`, in a `closed` recording as in an open one.
- `violated`: an outcome label outside `successful`, `failed` and `timed-out`
  is `unexpected`; a registered obligation with no recovery in a `closed`
  recording is `missing`; and the four violations below.

**Violations.** A `violated` compensation entry that breaks an ordering or
retry rule carries `violations`, a nonempty array of the closed spellings
below, in this order and without repeats; an entry violated for another
reason omits it:

| `violations` value | Rule | Witness adds |
| --- | --- | --- |
| `registration-after-commit` | the registration follows the compensation's selected commit (FR-057-AC-3) | the commit and the registering effect indices |
| `compensation-before-forward-effect` | a compensation attempt or effect precedes its forward effect (FR-056-AC-4, FR-057-AC-3) | the attempt index and the forward-effect index |
| `compensation-after-commit` | a compensation attempt, effect or recovery follows the selected commit (FR-057-AC-3) | the commit index and the attempt index |
| `retry-bound-exceeded` | a registration has more distinct attempt keys than its authored finite maximum, the initial attempt counting (FR-058-AC-8) | the indices of the over-bound attempt observations |

The entry's `cause` is `misordered` when any of the first three is present,
and `duplicated` when only `retry-bound-exceeded` is. A commit other than the
compensation's selected one adds no violation, and `commit never` selects
none. An entry `pending` for a missing input carries `awaiting`, a nonempty
array of the closed spellings `registration`, `forward-effect`,
`compensation-effect` and `commit`, in that order: the spelling of each
ordering input the assessment lacked (FR-057-AC-4, AC-8).

**Algebra resource refusal.** A compensation limit crossed during
assessment is neither an entry nor an `invalid_runtime_input`. The item
settles `incomplete` (FR-360 `failed`, execution `resource-incomplete`)
with the FR-331 cause `limit-reached{limit, value, setting}`, as FR-990-AC-5
specifies for a run limit, with no compensation entry added or changed for
the refused observation and no compensating operation invoked. `limit` is one
of `max_compensation_definitions`, `max_compensation_registrations`,
`max_compensation_order_nodes`, `max_compensation_order_edges`,
`max_compensation_attempts` and `max_compensation_identity_bytes`, naming
respectively the retained definitions, registrations, causal-order nodes,
causal-order edges, attempt facts and identity byte payloads. `value` is the
effective inclusive ceiling. `setting` is `options.compensation_limits.` and
the `limit` name: a `global-conformance` item MAY carry
`options.compensation_limits`, an object of those six members, each a
positive `Count`; an absent member takes the owner maximum, and a member
above the owner maximum is clamped to it. A candidate that would exceed the
ceiling by one is refused and an exact-ceiling candidate is admitted.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-059-AC-1 | Valid split-shipment and payment/refund observations conform under each permitted branch interleaving. | Test (TC-059) |
| FR-059-AC-2 | Unexpected, missing, causally misordered, duplicate-effect and cross-workflow observations identify their exact violated obligation. | Test (TC-059) |
| FR-059-AC-3 | An open or incomplete history remains pending/incomplete even when no violation has yet been observed, and its global result settles `inconclusive` with cause `open-history`, never `proved`. | Test (TC-059) |
| FR-059-AC-4 | Settled incremental and batch replay results agree for the same protocol, inputs, progress and closure identities. | Test (TC-059) |
| FR-059-AC-5 | Complete global success is available only with a `closed` complete-global-conformance closure record carrying every exact required execution, branch and workflow premise; independently omitting, duplicating, cross-wiring or changing each premise prevents complete success or refuses the record without changing an independently settled per-obligation result. | Test (TC-059) |
| FR-059-AC-6 | A recording of a protocol with a fan-out node, whose request states no activated replicated-role population and in which no obligation is violated, settles its global result `inconclusive` with cause `incomplete-closure-scope`, never `open-history` and never `proved`, with a `closed` closure record and with an open one; the same recording with the population stated and a `closed` record carrying every required premise settles `proved`, and with that population and an obligation pending settles `open-history`. | Test (TC-059) |
| FR-059-AC-7 | The worked recording scope retains separate communication and checked `message`-edge causal-order obligations despite equal public projections, emits no separate causal-order obligations or fabricated observations for its sequence/branch/join ports, and enforces their meaning through enabledness/control: either branch interleaving conforms, `Done` without `Right` is pending while open and violated with cause `unexpected` once closed, `Done` causally before an observed `Right` violates immediately, and an open history without `Done`/finish never establishes complete success. An analogous checked `effect` edge remains a separate causal-order subject. | Test |
| FR-059-AC-8 | A recording of a channel under `at-least-once` with a second delivery of one send settles that channel's `channel-premise` entry `pending` with no `cause`; the same recording under `exactly-once-premise` settles it `violated` with `cause` `duplicated` and a `witness` of the receive indices of both deliveries; a `fifo` channel whose receives reverse their sends' order settles `violated` with `cause` `misordered`. Each entry's `node` is the channel name and carries no `instance`; changing only timestamps or clock readings changes none of them. | Test (TC-059) |
| FR-059-AC-9 | A `window` entry whose observation reads a clock at an interval bound is `satisfied` with `witness` of that one index; the same observation read one past the bound is `violated` with `cause` `unexpected` and the same `witness`; an observation with no reading is `pending` while the recording is not `closed`; and a `closed` recording gives `violated`/`missing` with an empty `witness`. Changing only the array position of the observation changes no entry. | Test (TC-059) |
| FR-059-AC-10 | Observing one successful effect twice with the same registration key yields one `compensation` entry, whose `witness` is unchanged by the replay, and no member of the result names a created flag; pairing the effect with a second admitted definition yields a second entry; a missing commit observation for a selected `commit Node` yields a `pending` entry with `awaiting` `["commit"]` in a `closed` recording, never `violated`, `missing` or `satisfied`. | Test (TC-059) |
| FR-059-AC-11 | A `global-conformance` item whose compensation definitions exceed `options.compensation_limits.max_compensation_definitions` by one settles `incomplete` with cause `limit-reached` `{limit: max_compensation_definitions, value: <the ceiling>, setting: options.compensation_limits.max_compensation_definitions}` and adds no compensation entry, while a population equal to the ceiling is admitted; each of the other five limits refuses at one over with its own `limit` spelling. | Test (TC-062) |

## Dependencies

- [FR-052](FR-052-represent-bounded-control.md) through [FR-058](FR-058-preserve-retry-and-partial-recovery.md).
- E/F temporal and observation contracts.
