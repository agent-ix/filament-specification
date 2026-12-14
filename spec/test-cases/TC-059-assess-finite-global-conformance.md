---
id: TC-059
title: "Assess finite global conformance"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-059
    type: verifies
---
## Description

Verify global conformance across permitted concurrency and adverse finite histories.

## Test Procedure

Replay every causally valid S1/S2 interleaving with payment and refund. Inject
unexpected, missing, misordered, duplicate-effect and cross-workflow events.
Compare open/incomplete histories and settled batch versus incremental inputs.
For a global-conformance claim, retain the exact required execution, branch and
workflow closure-premise set and exercise `closed`, `open`, `incomplete` and
`contradicted` complete-global-conformance closure states. Independently omit,
duplicate, cross-wire, change scope on and change identity on every required
premise; substitute decision-scope closure, surrounding-execution closure and
completed assessment execution for the global closure record in turn. Keep one
independently settled per-obligation truth fixed through every mutation.

Assess a recording of a protocol with a fan-out node, with no activated
replicated-role population stated and no obligation violated, under a `closed`
and an open closure record; then state the population, once with a complete
`closed` record and once with an obligation pending (FR-059-AC-6).

Assess the worked recording in FR-059's "Worked recording scope"
(FR-059-AC-7). Independently enumerate the communication, checked `message`
edge and sequence/branch/join wiring from the admitted protocol. Compare both
interleavings of `Left` and `Right` in role `R`'s local order. Keep both causal-order
rows even when their public fields and witnesses are equal. Remove `Right`
while retaining `Done`, once with open closure and once with closed closure;
then retain `Right` causally after `Done`. Remove `Done` and finish from an
open history. Do not add observations for enter/exit ports or fork/join.
Separately reorder the observation array, renumbering every local-order and
correlation index consistently while retaining the same causal relation.
Repeat the subject-inventory check for an attempt-to-effect edge.

Assess channel-premise and window recordings: `at-least-once` with a second
delivery open and closed, `exactly-once-premise` with the same, a reversed
`fifo` pair, a closed shortfall, a channel both duplicated and misordered;
a window reading at the bound, one past it and absent, open and closed;
a registration observed twice, and an open and a closed failed saga with no
commit observation; and readers' entries with an unlisted spelling
(FR-059-AC-8 to AC-10, AC-12 to AC-14).

Assess a protocol `Review` in which an observe-only role's `Advise` (a FR-822
`recommend`) precedes another role's `Apply` in sequence, with no message or
correlation to that role (FR-059-AC-22). Observe `Advise` then `Apply` with every
other prerequisite met. Controls on `Review`: a required same-role event before
`Apply` omitted while the cross-role `Advise` is present, once open and once
closed; and a cross-role non-recommend predecessor of `Apply` omitted, once open
and once closed. Omit `Advise` and assess lifecycle matching.

Assess a second protocol `Solo`, in which one role `Worker`, which is not
observe-only and so may attempt (FR-822 refuses `attempt` only behind an
observe-only boundary), performs a `recommend` `Advise` and then an `attempt`
`Apply` in sequence. Controls on `Solo`: `Apply` before `Advise` in `Worker`'s
local order, open; and `Advise` omitted, once open and once closed.

## Expected Results

Valid interleavings conform. Every adverse event names its obligation;
open/incomplete inputs never report complete success; settled batch and
incremental semantic results agree exactly. Complete global success occurs only
with the exact `closed` complete-global-conformance closure record and full
required premise set. Every omitted, duplicate, cross-wired, wrong-scope or
wrong-identity premise prevents complete success or refuses the record, while
the independently settled per-obligation truth remains unchanged. The fan-out recording
without a population settles `inconclusive`, cause `incomplete-closure-scope`,
under either closure state; with the population it settles `proved`, and
`inconclusive`, cause `open-history`, with an obligation pending.

The worked example retains two distinct causal-order rows for the
communication and its checked `message` edge and no separate causal-order
rows for sequence/branch/join wiring. Valid interleavings agree.
`Done` with `Right` absent is pending while open
and violated with cause `unexpected` once closed; `Done` causally before
`Right` violates immediately. Open input without `Done`/finish never proves
complete success. The checked `effect` edge retains its causal-order row.
Missing evidence cannot be repaired by dropping a control condition or fabricating a
virtual observation.

The channel and window entries settle as FR-059 tables state, with one cause by
precedence and the stated witness order. A replayed registration adds no entry
and no created flag appears. The open missing commit is `pending` with
`awaiting`; the closed failed saga settles by the closed rule. Each unlisted
spelling is refused `invalid_result`/`invalid-value` at its relative pointer.

`Review`: `Apply` is satisfied, with one extra satisfied `Advise` enabledness row.
The omitted same-role event and the omitted cross-role non-recommend
predecessor each leave `Apply` pending while open and violated when closed.
Omitted `Advise` on `Review` is incomplete at lifecycle matching
(FR-737-AC-17). `Solo`: `Apply` before `Advise` in `Worker`'s local order
violates enabledness even while open, and the omitted same-role `Advise` leaves
`Apply` pending while open and violated when closed.
