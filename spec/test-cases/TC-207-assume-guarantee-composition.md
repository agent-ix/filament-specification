---
id: TC-207
title: "Assume-guarantee composition"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-176
    type: verifies
---

# TC-207: Assume-guarantee composition

## Description

Compose compatible contracts, exercise the selected guarantee-powerset fixed
point, and reject interface mismatch or unsupported circular discharge.

## Test Procedure

Use the subject and inputs named by FR-176. Include a two-component
`assume-guarantee` cycle whose two guarantees each depend on the peer. Select
`filament.composition.guarantee-powerset/v1` by a source alias and hold its
exact definition in the checked-package lock. Execute the positive case, each
declared boundary, and each explicit refusal/non-conclusive mutation through
the real local Rust boundary; compare the complete typed result and artifact
accounting with the criterion.

For the selected cycle, supply the ordinary FR-492 component-guarantee results
by exact assumption key, one result for each guarantee in each synchronous
round. Exercise an initial empty proved set, a round that proves one guarantee,
a round that proves the other under only the prior-round peer, then a round
that proves both and the following equality round. Also try an exact key with
an undeclared peer and one with a peer not proved in the preceding round;
mutate the selected profile reference in the body, lock, and iteration record
separately. Exercise a stable proper subset and provider outcomes `refuted`,
malformed/mismatched evidence, `unsupported`, `incomplete`, cancellation,
`inconclusive`, `tested`, `measured`, `declined` and absent. Exhaust
`planner.max_steps` and one applicable FR-331 item-specific limit.

## Expected Results

Every positive and boundary result matches FR-176. For the selected cycle,
the record binds the exact profile definition, records each round's previous
proved set and each exact FR-492 request/result, admits only the source-
authorized previous-round assumptions, derives the sets from `proved` results,
and records strict monotone growth through the full set followed by equality.
The unauthorized and unavailable assumptions and each body/lock/record
identity mismatch are refused; a stable proper subset settles `unsupported`
only after valid non-refuting outcomes. A valid component `refuted` result
whose counterexample is real (FR-176 "Failed component check") settles the
composition `refuted` with its checked counterexample; one whose
counterexample is not real adds no guarantee. Malformed
or mismatched evidence is refused; provider `unsupported`, `incomplete` and
cancellation preserve their typed outcome and cause; `inconclusive`, `tested`,
`measured`, `declined` and absent results add no guarantee. The two exhausted
bounds settle typed `incomplete` without discharging a partial set. Cases
without a matching held profile and cycles under another rule remain
`unsupported` on the existing composition item before provider calls. All
other positive, boundary, refusal and non-conclusive results preserve source
and provenance, emit no approximation, and preserve independent sibling
results. This covers FR-176-AC-6 and FR-176-AC-7 as well as FR-176-AC-1 to
FR-176-AC-5.
