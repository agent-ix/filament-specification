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
  - target: ix://agent-ix/filament-specification/FR-236
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-736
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
  - target: ix://agent-ix/filament-specification/FR-520
    type: references
  - target: ix://agent-ix/filament-specification/FR-056
    type: references
  - target: ix://agent-ix/filament-specification/FR-057
    type: references
  - target: ix://agent-ix/filament-specification/FR-360
    type: references
  - target: ix://agent-ix/filament-specification/FR-461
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
step SHALL violate enabledness. A predecessor that is a `recommend` step ([FR-822](FR-822-declare-observe-only-protocol-boundaries-and-typed-recommendations.md)) of another role, as a rule-1 sequence predecessor with no message or correlation to the dependent step's role, is not an enabledness predecessor: it changes no state and sends no message, so no observer of the other role can order it. Its occurrence is still required by lifecycle matching ([FR-737](../../objects/interfaces/FR-737-protocol-execution-recording.md)-AC-17). A `recommend` predecessor of the same role and every non-recommend predecessor are unchanged.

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
[FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)). The
entry shape is FSL FR-990's (`obligation {kind, node, instance[, role_instance]}`,
`verdict`, `cause`, `basis`, `witness`) and the verdict rules are FSL FR-895's:
an obligation whose deciding observation is absent is `pending` while the
closure record is not `closed` and `violated` with cause `missing` once it is
`closed`, a verdict is never `satisfied` by the absence of a violation, and a
witness that names a receive and its send is `[receiving, sending]`. This
section does not restate that shape. It fixes the rows below, which FR-990 and
FR-895 leave open, and lists its deltas to that shape:

- `cause` is one of FR-059's five causes in lower-case kebab spelling
  (`unexpected`, `missing`, `misordered`, `duplicated`, `wrongly-correlated`).
- A `window` entry and a `compensation` entry carry `witness` with every
  verdict, not only `violated`: the observations the entry judges.
- A `compensation` entry may carry `violations` and `awaiting` (below).
- A `compensation` entry carries the distinct FR-236 outcome of each observed
  compensation attempt as `attempt_outcomes`, paired with that observation's
  index; an instance recovery summary is a separate result fact, never an
  attempt or registration label.
- A duplicate business effect is a `duplicate-effect` obligation with cause
  `duplicated`, distinct from delivery duplication and from an identity
  contradiction refusal.
- `node` is the obligation's checked identity spelled as FR-990 spells every
  `node`, never a display name; for a channel it is the channel's checked
  identity (the order fixture's channel `Order` is `Order`).

The corresponding FSL FR-990 and FR-895 writer and reader contracts change
together with these deltas. A reader SHALL refuse
an entry whose `verdict`, `cause` or `obligation.kind` is outside its closed
set with FR-272 `invalid_result`/`invalid-value`, and one whose `violations`
or `awaiting` member holds a value outside its closed set the same way, each at
its RFC 6901 pointer relative to the result entry that carries the array
(`/obligations/<i>/verdict`, `/obligations/<i>/cause`,
`/obligations/<i>/obligation/kind`, `/obligations/<i>/violations/<j>`,
`/obligations/<i>/awaiting/<j>`); an absent required
member is `missing-member` and an undefined member `unknown-member`. No code or
cause is added to FR-271 or FR-272: a verdict is a result, not a refusal, and
the refusals of a recording document stay FR-737's `invalid_runtime_input`.

**Channel premise.** One entry per channel
([FR-054](FR-054-bind-channel-premises.md)), `kind` `channel-premise`, no
`instance`. Per channel, a send's delivery count `d` is the number of distinct
delivery keys correlated to it. The assessment settles the first row that
applies, in this precedence (a send or receive is chosen by the lowest
observation index when several qualify), and the entry carries that row's cause
and witness only:

| Row | Applies when | `verdict` | `cause` | `witness` |
| --- | --- | --- | --- | --- |
| 1 | A receive's correlated send is on another channel or carries another message key (an identity fact of the recording, not of occupancy) | `violated` | `wrongly-correlated` | `[receive, send]` |
| 2 | Some send has `d` above the delivery policy's upper bound (1 for `at-most-once` and `exactly-once-premise`, `hi` for an interval); the lowest such send | `violated` | `duplicated` | the receive indices of its deliveries, ascending, then the send index |
| 3 | `fifo`: two sends of one channel and FIFO key value, the first before the second in their role's local order, whose receives are observed in the opposite order, each send's receive being its lowest-index receive. Pairs are ordered by the earlier send's index, then the later send's index; the least pair is cited | `violated` | `misordered` | the two receive indices in the order the receiver observed them, then the two send indices in the order the sender performed them |
| 4 | Under `reject` overflow, the count of sends of the channel exceeds its literal capacity plus the count of its receives in the recording as a whole (a count-only witness); the lowest-index send beyond that count. Occupancy at a moment is not defined over a partial order, so no other capacity violation is decided. `block` and `loss` raise no row | `violated` | `unexpected` | `[send]` |
| 5 | Some send has `d` below the lower bound (1 for `at-least-once` and `exactly-once-premise`, `lo` for an interval); the lowest such send; recording `closed` | `violated` | `missing` | `[send]` |
| 6 | No row above applies and the recording is not `closed`, or the policy is `unknown`, or the capacity is symbolic with no binding, or the premise depends on queue occupancy (a `loss` or `reject` overflow policy on a channel whose count-only witness of row 4 does not apply): occupancy is not defined over a partial order | `pending` | absent | `[]` |
| 7 | No row above applies, the recording is `closed` and every premise held | `satisfied` | absent | `[]` |

Row 5 applies only to a `closed` recording; in an open one the shortfall is
row 6. A second delivery under `at-least-once` is within the bound and
violates nothing. A premise the protocol does not admit is refused before any
verdict, as FR-054 requires.

**Window.** The inclusive await-timeout or compensation-deadline obligation is
the entry with `kind` `window`, `node` the await or effect node and its
`instance`. Its `witness` is the one observation index whose clock reading it
judges. A reading inside the inclusive interval is `satisfied`; a reading
outside it is `violated` with `unexpected`; no reading is `pending` while the
recording is not `closed`, and `violated` with `missing` and an empty `witness`
once it is. The reading is the exact rational of the observation's `clocks`
member (FR-737); no array position, key order or model timeout supplies it.

**Compensation registration.** One registration
([FR-056](FR-056-register-compensation.md)) is one entry with `kind`
`compensation`, `node` the forward effect's node, and `instance`. The
registration key is not a member: the entry count is its only public trace, so
the registry's `created` flag has no wire member. The first observation of a
key creates its entry, every replay of the same complete key adds no entry and
no `witness` index, and a key paired with a second admitted definition has a
second entry. A key reused with a different record is FR-737-AC-3's identity
contradiction, refused before any entry. The `witness` is the index of the
registering effect observation, then the indices of the registration's
`compensation-attempt` and `recovery` observations in observation order, then
the index of the selected commit observation when one was observed. It is the
same whatever the verdict or violation, so an effect or a recovery with no
attempt is still named.

Each compensation entry also carries `attempt_outcomes`, an array in the order
of the distinct `compensation-attempt` observations named by its `witness`.
Each member is `{observation, outcome}`, where `observation` is the zero-based
index into FR-737's `observations` and `outcome` is that observation's exact
FR-236 per-attempt label (`failed`, `timed-out`, `pending` or `successful`).
An attempt replayed with the same complete identity and equal facts contributes
one member; two labels for one exact attempt/observation pair are an identity
contradiction and refuse under FR-737. Recovery-relation aggregate outcomes
remain separate facts and never replace an attempt label. `attempt_outcomes`
is required on every compensation row, including `[]` when no attempt occurred,
and forbidden on other kinds. Equal complete-key replays collapse before both
witness and attempt publication; distinct subject kinds never collapse merely
because their public fields are equal. The middle witness segment merges
distinct admitted attempt and recovery representatives by numeric observation
index, retaining the registering effect first and the selected commit last
even when those indices are numerically out of order. Thus effect 0, attempt 1,
recovery 2, attempt 3 yields `[0,1,2,3]` and attempt observations `[1,3]`.
This presentation order establishes no causal relation.

Each complete recording result also carries `instance_recovery`, one `{instance, outcome}` fact for
each protocol instance in the assessed scope. `instance` is that instance's
FR-287 key; `outcome` is FR-736's exact summary (`untriggered`, `pending`,
`recovered`, `partially-recovered` or `unrecovered`). The fact is sorted by
FR-287 instance-key order and is distinct from every compensation entry,
attempt outcome and recovery-relation fact. A protocol without `on each` has
one instance fact for its single execution. Apply FR-736's partition exactly:
`untriggered` when none of the instance's registrations activated; `pending`
when any activated registration is pending; otherwise `recovered` when all
activated registrations succeeded, `partially-recovered` when successes
coexist with a failed or timed-out registration, and `unrecovered` when an
activated registration exists but none succeeded. These facts derive from the
original native registration lifecycle at the exact final covered checkpoint,
including authentic Activated state and its live compensation thread. Missing
lifecycle authority and attempt labels supply no substitute state.

### Recovery authority and incomplete publication

The evaluator SHALL establish registration lifecycle state from
[FR-737](../../objects/interfaces/FR-737-protocol-execution-recording.md)'s
original-owner admitted finite-prefix evidence before applying FR-736's
unchanged five-state partition. Existing recovery expressions remain defined
Boolean predicates over their records and captures. A decoded activation or
supplied recovery label is not authority.

| Admitted evidence | Registration state | Publication |
| --- | --- | --- |
| Complete closed trigger scope, no matching true trigger, including all guards checked false | Inactive, no aggregate | Excluded from activated set; all inactive yields `untriggered` |
| Open trigger scope or unavailable guard/captures, with no affirmative lifecycle checkpoint | Activation unknown | Declined `incomplete-input`; no five-way fact |
| Authentic final checkpoint reaches Activated with exact captures/anchor and a still-live compensation thread | Known activated lifecycle awaiting completion | `pending` takes precedence over completed siblings |
| Authentic cend Boolean true/false or native timeout transition | Recovered/Unrecovered/TimedOut | Apply FR-736 partition |
| Claimed activation but no authentic final covered lifecycle authority, open or closed | Lifecycle unknown | Declined `incomplete-input`; never inferred pending/failure |

If any in-scope summary lacks final closed-scope coverage, the evaluator SHALL retain independently
computed obligations, their attempt outcomes and the selected recording identity
on the existing recording-mode disposition result. It SHALL omit the entire
`instance_recovery` member and any global proof or complete-success result.
The existing native declined cause is `incomplete-input`; typed diagnostic
details identify `activation-authority-unavailable` or
`recovery-authority-unavailable`, the exact registration and typed instance,
and actual activation/completeness/execution facts. These detail discriminators
are not new catalog causes. No sixth recovery summary is admitted.

A closed missing-recovery compensation row remains `violated`/`missing` when
independently decided. It supplies no lifecycle state or summary. A genuine
final Activated checkpoint with its live thread is affirmative Pending evidence;
missing cend alone is not. An undecided Boolean recovery evaluation skips its
successor, never creates an evaluated-Pending relation. A false observed guard
in an open trigger scope establishes no inactivity.

Raw recording obligations are assessed independently before lifecycle evidence.
If protocol deviations have no enabled causally consistent covering prefix,
retain their exact violated rows, witnesses and attempts on incomplete-input.
Never omit an over-bound attempt, reorder compensation-before-effect or repair
the recorded run to obtain an authoritative summary.

Explicit malformed/contradictory lifecycle metadata uses its precisely typed
evidence refusal with existing `invalid_runtime_input` code/cause and original
document/evidence locus. The same disposition retains known raw rows and
recording identity while omitting the whole instance summary and global proof.
This evidence refusal is distinct from both unavailable authority and raw
protocol violations. Ordinary malformed recording admission/identity refusal
gains no partial-row exception. The closed terminal diagnostic remains
`{code,cause,detail}`; typed native/item diagnostic and original-owner source
context establish lifecycle provenance, never a detail-string parse or generic
invalid-input code alone.

Complete results still require one fact per original admitted instance,
including the genuinely bound empty origin execution. Only incomplete-input
and the precisely identified lifecycle-evidence refusal permit the omissions
above. Retained rows establish neither a successful capability primary nor
global success. Other independently assessed items keep their ordinary results.

The authority horizon is all original `N` observations and final prefix
checkpoint `L`. Coverage is bidirectional for every original workflow,
definition and registration: all relevant observations match native steps or
folded deltas, and all lifecycle/capture/thread/summary-changing native deltas
match recording facts. Preserve mapped local order/correlations after valid
replay/atomic contraction and exact workflow, effect-occurrence and
RegistrationKey joins. Intermediate checkpoints, appended unobserved cend,
truncated observed completion or a convenient registration subset supply no
summary authority. Result read-back reuses retained admitted coverage/final-state
facts under the same operation without rerunning the engine.

### Strict recording result admission

The public byte reader SHALL validate closed recording rows and child members
before accounting/identity consistency: required witness first, then contents,
required compensation `attempt_outcomes`, and required complete-result
`instance_recovery`, with the two precisely distinguished non-complete forms
above. Canonical JSON and duplicate-member rejection precede
these checks. Preserve the enclosing document/item locus separately from the
entry-relative RFC 6901 pointer. Shape/schema validation must not replace the
typed `invalid_result`/{`invalid-value`, `missing-member`, `unknown-member`}
diagnostic with a generic schema error.

The reader SHALL reject unknown row/child members, invalid closed values,
noninteger or negative indices, duplicate attempt references, conflicting
labels, attempt indices outside the witness or in a different order,
duplicate/unsorted instance keys and invalid typed instance carriers.
`violations` and `awaiting` are compensation-only, nonempty, ordered and unique
when applicable; `awaiting` is pending-only and absent once closed. Nonviolated
rows omit cause; violated rows require their applicable cause. Recording and
exploration cause vocabularies retain their distinct discriminators. The
heterogeneous containing outcome item is not closed by these subtree rules.

Byte-only admission cannot establish original recording index bounds or the
truth of an otherwise valid outcome label. The original admitted native
operation SHALL perform the additional recording-reference validation while
its selected checked package, documents, runtime binding and original ledgers
remain live. It resolves the exact original recording; checks row ownership,
definition/registration/instance, bounds against its observation count, kind,
complete keys, exact original labels, replay representatives, merged witness
order and selected commit; and validates summaries from admitted evidence.
It executes assessment once and never re-executes compensation operations.
Source/package and mixed-item paths use the same owner. A large index or
wrong-but-valid label refuses `invalid_result`/`invalid-value` at the offending
witness/attempt observation or outcome pointer. Absent original authority
reports unsupported context; no caller-built JSON context replaces it.

Admission and every subsequent read consume the same original cumulative
native-join/identity allowance and retained recording read-work ledger.
Additional reader ceilings cannot replenish spent work. Cancellation and
poisoned/denied ledgers retain their typed classification; reached limits
retain limit, value and setting. The original source chain, catalog cause,
outer locus and result-relative pointer survive native error publication.

**Duplicate business effects.** When distinct business-effect keys establish
the same exact effect occurrence, the assessment publishes one
`duplicate-effect` obligation for each later distinct effect, with cause
`duplicated` and `witness` `[first-effect-observation, duplicate-effect-observation]`
in that order. Select the observations by a deterministic causal linear
extension: repeatedly choose a causally minimal remaining effect observation;
when several are minimal, choose the one with the least FR-287 business-effect
identity key. Each later observation is paired with the first observation in
that extension. This makes the selected key order independent of array
position; witness indices still refer to the supplied recording array.
Replaying either complete effect identity adds no duplicate obligation. A
reused key with unequal binding facts is instead refused as an identity
contradiction under FR-737; it is never reported as a duplicate.

**Absence is decided by the closure record, once.** A missing input of a
compensation entry (registration, forward effect, compensation effect or the
selected commit) is not observed. While the recording is not `closed`, such an
entry with no violation shown is `pending` and carries `awaiting`, a nonempty
array of the closed spellings `registration`, `forward-effect`,
`compensation-effect` and `commit` (the four `MissingOrderingInput` variants,
in that order). Once the recording is `closed`, absence means the observation
did not occur: a selected `commit Node` with no commit observation means no
commit happened, so no after-commit violation arises and the entry settles by
the ordinary closed rule (`violated` with `missing` where the recovery of a
registered obligation is absent, `satisfied` when the compensation after the
failure is complete and recovered), and an attempt with no forward effect
observation violates `compensation-before-forward-effect`. A closed entry
carries no `awaiting`. A closed recording with a forward effect and no
activating failure, no commit and no compensation is untriggered (FR-055-AC-2,
FR-736): the registration is inactive, nothing is owed, and the entry is
`satisfied`, not `missing`; while the recording is open the activation is
unknown (FR-055-AC-3) and the entry is `pending`. FR-057-AC-4 and AC-8's pending applies to the open
recording and to a runtime check with no closure record.

**Violations.** A `violated` compensation entry that breaks an ordering or
retry rule carries `violations`, a nonempty array of the closed spellings
below, in this order and without repeats; an entry violated for another
reason omits it:

| `violations` value | Rule |
| --- | --- |
| `registration-after-commit` | the registration follows the compensation's selected commit (FR-057-AC-3) |
| `compensation-before-forward-effect` | a compensation attempt or effect precedes its forward effect, or the forward effect is absent from a closed recording (FR-056-AC-4, FR-057-AC-3) |
| `compensation-after-commit` | a compensation attempt, effect or recovery follows the selected commit (FR-057-AC-3) |
| `retry-bound-exceeded` | a registration has more distinct attempt keys than its authored finite maximum, the initial attempt counting (FR-058-AC-8) |

The entry's `cause` is `misordered` when any of the first three is present and
`unexpected` when only `retry-bound-exceeded` is: an over-bound attempt is an
observed step the protocol does not permit, not a duplicate effect (FR-058,
FR-236). A commit other than the compensation's selected one adds no
violation, and `commit never` selects none.

**Algebra resource refusal.** A compensation limit crossed during assessment
is neither an entry nor an `invalid_runtime_input`. The item settles
`incomplete` (FR-360 `failed`, execution `resource-incomplete`) with the
FR-331 cause `limit-reached{limit, value, setting}`
([FR-461](../foundation/FR-461-name-the-limit-value-and-setting.md)), adds or
changes no compensation entry for the refused observation, and invokes no
compensating operation. The six limits are members of the item's
`temporal.limits` (FR-331, FSL FR-636), each a `PositiveCount`, with FR-461
setting name `conformance.<member>` and published default:

| `limit` (`value` names it) | Counts, per scope | Default |
| --- | --- | --- |
| `max_compensation_definitions` | the compensation definitions inspected for one established effect | 10000 |
| `max_compensation_registrations` | the derived registrations held by one registry | 10000 |
| `max_compensation_order_nodes` | the nodes in one authored causal order | 40000 |
| `max_compensation_order_edges` | the edges in one authored causal order | 100000 |
| `max_compensation_attempts` | the attempt facts of one registration | 10000 |
| `max_compensation_identity_bytes` | the bytes in any one offered protocol identity | 65536 |

An absent member takes its default, which is the owner maximum. A member above
its default is refused before assessment, as FR-636-AC-7 refuses an invalid
limit: item `invalid-request`, `invalid_runtime_input`/`invalid-value` naming
`/temporal/limits/<member>`; nothing is clamped. These settings only lower a limit: at the owner maximum no setting raises it,
and the result's `setting` names the member that lowers it. They are request
members only; the CLI `--limit` option (FR-461 Behavior 4) does not accept
`conformance.*`. A candidate that would exceed the effective ceiling by one is
refused and an exact-ceiling candidate is admitted. The FSL FR-636 amendment
adding these members is owned by QSL-4281.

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
| FR-059-AC-8 | Over a recording of one `at-least-once` channel with a second delivery of one send, the `channel-premise` entry is `pending` with no `cause` and `witness` `[]` while the closure record is `open` and `satisfied` when it is `closed` and every premise held; the same recording under `exactly-once-premise` is `violated`/`duplicated` with `witness` the receive indices of both deliveries then the send index. Each entry's `node` is the channel's checked identity with no `instance`, and changing only timestamps or clock readings changes none of them. | Test (TC-059) |
| FR-059-AC-9 | A `window` entry whose observation reads a clock at an interval bound is `satisfied` with `witness` of that one index; read one past the bound it is `violated`/`unexpected` with the same `witness`; with no reading it is `pending` while the recording is not `closed` and `violated`/`missing` with an empty `witness` once it is. Changing only the array position of the observation changes no entry. | Test (TC-059) |
| FR-059-AC-10 | Observing one successful effect twice with the same registration key yields one `compensation` entry whose `witness` is unchanged by the replay, and no member of the result names a created flag; a second admitted definition yields a second entry. In an open recording a selected `commit Node` with no commit observation gives `pending` with `awaiting` `["commit"]`; in a closed failed-saga recording (forward effect, failure, compensation attempt, recovery, no commit observation) the same entry has no `awaiting` and is `satisfied`, and with the recovery removed it is `violated`/`missing`; a closed recording with the forward effect and no failure, commit or compensation is `satisfied`, and the same open is `pending`. | Test (TC-059) |
| FR-059-AC-11 | Over a `global-conformance` item in which the compensation definitions inspected for one established effect exceed `temporal.limits.max_compensation_definitions` by one, the item settles `incomplete` with `limit-reached` `{limit: max_compensation_definitions, value: <the effective ceiling>, setting: conformance.max_compensation_definitions}` and no compensation entry is added, while a count equal to the ceiling is admitted; each of the other five limits behaves the same at its own scope (registrations per registry, order nodes and edges per authored causal order, attempts per registration, bytes per offered identity) with its own spelling and default; a request member above its default is refused `invalid-request`, `invalid_runtime_input`/`invalid-value` at `/temporal/limits/<member>`, with no clamp. | Test (TC-062) |
| FR-059-AC-12 | A reader refuses an entry with `verdict` `unknown`, with a `cause` of `Duplicated`, with `obligation.kind` `compensate`, and with a `violations` value `after-commit`, each `invalid_result`/`invalid-value` at its `/obligations/<i>/...` pointer, and an entry with an unlisted member `unknown-member` at `/obligations/<i>/<member>`. | Test (TC-059) |
| FR-059-AC-13 | A `fifo` channel whose receives reverse their sends' order is `violated`/`misordered` with `witness` the two receive indices in the order observed then the two send indices in the order performed, citing the least reversed pair by earlier send index then later send index; a channel that is both duplicated and misordered reports `duplicated` only. | Test (TC-059) |
| FR-059-AC-14 | In a closed recording an `at-least-once` send with no delivery makes the `channel-premise` entry `violated`/`missing` with `witness` `[send]`, and the same recording open gives `pending`; a receive correlated to a send of another channel is `violated`/`wrongly-correlated` with `witness` `[receive, send]`, and under a `loss` or `reject` policy whose count-only witness does not apply the entry is `pending`, because occupancy is not defined over a partial order. | Test (TC-059) |
| FR-059-AC-15 | Each observed compensation attempt retains its exact FR-236 label in witness order; later recovery never rewrites it. At the original fully covered final native checkpoint, no activation yields untriggered; authentic Activated plus live compensation thread yields pending and takes precedence; otherwise all Recovered yields recovered, mixed Recovered with Unrecovered/TimedOut yields partially-recovered, and activated registrations with none Recovered yield unrecovered. Complete results carry one separate typed instance_recovery fact per admitted instance; absent authority follows AC-17. Boolean recover has no evaluated-Pending result. | Test |
| FR-059-AC-16 | Each `duplicate-effect` obligation for one exact effect occurrence has cause `duplicated` and a witness pairing the first observation with one later observation in the deterministic causal linear extension; ties between unordered effects use the least FR-287 business-effect identity key. Equal replay adds no obligation, and unequal facts for a reused key cause refusal as an identity contradiction. | Test |
| FR-059-AC-17 | Unknown activation or unavailable fully covered final lifecycle authority yields existing declined/incomplete-input with known rows/recording identity retained and global proof/whole instance_recovery omitted, open or closed. Closed missing recovery retains its violated/missing row. An authentic Activated registration with live thread supplies known pending; no completion evidence alone does not. Raw protocol deviations lacking any enabled covering prefix remain their actual violations, never repaired or reclassified invalid recording. | Test |
| FR-059-AC-18 | Source and package witnesses for effect0, attempt1, recovery2, attempt3 merge as `[0,1,2,3]`, with attempt outcomes `[1,3]`; equal replay adds nothing, effect remains first, selected commit remains last, and consistently remapped arrays preserve these presentation rules without inventing causal edges. | Test |
| FR-059-AC-19 | The byte reader refuses missing mandatory empty witness, missing compensation attempts, attempts on another kind, unknown child members, duplicate/conflicting references, invalid violation/awaiting order, invalid summary/key and complete-result missing summaries with exact catalog cause and entry-relative pointer. Only explicit incomplete-input or the actual typed lifecycle-evidence refusal admits summary/global-proof omission; ordinary invalid-recording admission does not. | Test |
| FR-059-AC-20 | Under the same original admitted source/package operation, an in-range JSON integer outside the recording count and a wrong-but-valid attempt label refuse at their observation/outcome pointer, even when byte-only vocabulary checks pass. Wrong recording identity, registration or selected instance refuses; repeated reads consume remaining original joins/read work, cancellation and reached-limit details remain typed, and a byte-only external caller cannot claim recording-reference validity. | Test |
| FR-059-AC-21 | Source and package final horizon/coverage rejects unobserved appended completion, truncated observed completion, omitted registrations and intermediate summary checkpoints. Explicit forged joins, post keys, causal inversion or contradictory bindings retain known rows under their typed lifecycle-evidence refusal with exact existing code/cause/locus. Original-owner context proves that provenance; generic invalid-input or a parsed detail string cannot grant the partial-row exception. | Test |
| FR-059-AC-22 | The recommend exception applies only to a `recommend` step (FR-822) of another role as a rule-1 sequence predecessor of the dependent step, with no message or correlation to its role. Positive case: an observe-only role's `Advise` before another role's `Apply` in sequence, with `Apply` observed and every other prerequisite met, leaves `Apply` satisfied, neither undecided nor violated, and adds one satisfied `Advise` enabledness row. Controls: a required same-role event before `Apply` that is omitted, with the unrelated cross-role `Advise` present, leaves `Apply` pending while open and violated when closed; a cross-role non-recommend predecessor that is omitted leaves `Apply` pending while open and violated when closed; on a protocol with one non-observe-only role performing `Advise` then `Apply`, `Apply` before `Advise` in its local order violates enabledness even while open, and an omitted `Advise` leaves `Apply` pending while open and violated when closed; other control and join obligations are preserved. An omitted `Advise` stays incomplete at lifecycle matching (FR-737-AC-17). | Test (TC-059) |

## Dependencies

- [FR-052](FR-052-represent-bounded-control.md) through [FR-058](FR-058-preserve-retry-and-partial-recovery.md).
- E/F temporal and observation contracts.
