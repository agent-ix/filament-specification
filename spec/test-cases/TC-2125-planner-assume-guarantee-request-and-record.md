---
id: TC-2125
title: "Planner assume-guarantee request: weakening, documents, real refutation and record"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-492
    type: verifies
---

# TC-2125: Planner assume-guarantee request: weakening, documents, real refutation and record

## Description

Verify FR-492-AC-23 to FR-492-AC-28 over the `filament.planner-settlement/v1`
request of TC-2123's composition `S`.

## Test Procedure

Build `S`'s request with slots `[0]` `PA::Bounded` (`assumptions` `[]`), `[1]`
`PB::Capped` (`assumptions` `[0]`) and `[2]` the `rely`, the guarantee pool
holding slot 0's pair, `discharges` `[{slot: 2, guarantee: 0}]` and
`documents` listing `start` and the Counter universe with their content
digests. Run through the real local Rust boundary:

1. Supply slot 1's `proved` pair with no `assumptions_used`; then with
   `assumptions_used` `[0]`; then with `[2]`, `[0, 0]` and `[1, 0]`; then a
   `refuted` and an `inconclusive` pair with no `assumptions_used`
   (FR-492-AC-23).
2. Remove `documents`; then give one entry an uppercase digest, a 63-digit
   digest, swap two entries, drop the `start` entry; on a context-bound
   settlement, change one digest (FR-492-AC-24).
3. Make slot 0 `refuted` by a reachable violating state that replays on the
   shared subject and slot 1 `inconclusive`; then make slot 0 the liveness
   guarantee `eventually holds(c.value = 3)` under no fairness, its item
   selecting `stutter_closure`, refuted by a
   lasso whose loop is the one-step closure stutter. In a profiled cycle, make a round's slot-0
   result a `refuted` lasso that does not satisfy a supplied fairness
   constraint with the other members `proved` (FR-492-AC-25).
4. Settle the positive request with both premises `certified` and read the
   planner result; then point the `discharges` entry at a pool entry whose
   premise result differs from slot 0's (FR-492-AC-26).
5. Add both a cycle and an absent interface; then a counted-window guarantee
   and an absent interface; then only the absent interface; then make the
   peer conditional on (`weak`, `Op`, `whole`) with only (`weak`, `Op`,
   `each`) supplied, and add an environment scheduling constraint
   (`weak`, `Op`, `whole`) (FR-492-AC-27).
6. Give `PA::Bounded` the fairness constraint (`weak`, `Op`, `whole`) and
   discharge it by an `environment` member whose scheduling constraint is
   that constraint; then discharge it by an equal `supplies` constraint with
   no environment member (FR-492-AC-28).

## Expected Results

1. Slot 1 `proved` with used set `[]`, then `[0]`, in its outcome and its
   discharge entry; the three malformed arrays refused
   `invalid_runtime_input`/`invalid-value` at
   `/slots/1/result/assumptions_used`; the `refuted` and `inconclusive` pairs
   never make the slot `proved`.
2. `missing-member` for the absent member; `invalid-value` at the entry or at
   `/documents` for each other defect; the changed digest refused at its entry.
3. `refuted`, `decisive-counterexample`, with slot 0's counterexample, no
   `mismatch` and no `cause`; then `inconclusive`, `premise-unproved` naming
   slot 0 with `result` `refuted`; the cyclic round adds no guarantee and the iteration continues.
4. `discharge` with `rule`, `run.digest` equal to the content digest of the
   request's canonical bytes, `order` `[0, 1]`, `fairness`, `environment`, and
   per component entry `assumptions`, `assumptions_used`, `premise`,
   `documents` and `certificate`; the `rely` entry's `by` names slot 0 and pool
   index 0; certification `uncertified`. The substituted pool entry is refused
   `invalid-value` at the `discharges` entry. No FR-331 result entry member
   carries the record.
5. The cycle answer; the scope answer `unsupported`, `reason` `item-kind`;
   `refuted` with `mismatch` `reason` `absent`; a `weaker` mismatch; then no
   mismatch.
6. With the environment member, `discharge.environment` and a top-level
   `conditional_on` each hold `{name, digest}` for the record, the digest
   over its canonical bytes; with the `supplies` constraint, no
   `conditional_on`. Both results have the same `certification`.
