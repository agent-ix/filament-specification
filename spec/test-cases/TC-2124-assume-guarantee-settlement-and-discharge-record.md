---
id: TC-2124
title: "Assume-guarantee settlement of a failed component check and the discharge record"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-489
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-348
    type: verifies
---

# TC-2124: Assume-guarantee settlement of a failed component check and the discharge record

## Description

Verify FR-489-AC-15 to FR-489-AC-19 and FR-348-AC-5: a native composition
backend settles after its run's premise items as the planner would; a failed
component check refutes only with a real counterexample; the discharge record
carries the members a checker needs; certification stays `uncertified` until a
checker re-derives the record; environment scheduling constraints count in
the fairness implication and `weak each` never implies `weak whole`.

## Test Procedure

Use TC-2123's `M`, `A`, `B` and `S` (`PB::Capped` relies on `PA::Bounded`,
one shared subject). Run through the real local Rust boundary:

1. Answer `S`'s analyze item with a native composition backend after both
   premise items run; then build the FR-492 request holding the same two
   premise records and settle it through the planner. Repeat with
   `PB::Capped`'s item `inconclusive` (FR-489-AC-15).
2. Replace `PB::Capped` with `always holds(c.value <= 2)`. Then, with the
   original clause, supply for `PB::Capped` a `refuted` record whose
   counterexample is over another snapshot and does not replay on the shared
   subject. Then declare a liveness guarantee under `supplies fair weak whole`
   and supply a `refuted` lasso with a closure stutter step, and one that does
   not satisfy the supplied constraint (FR-489-AC-16, FR-348-AC-5).
3. Settle the positive case and read its discharge record; then remove, one
   per run, each member FR-489 "Outputs" lists for `assume-guarantee` and read
   the record again (FR-489-AC-17).
4. Settle the positive case with both premises `certified`: once with no
   checker, once with a `trusted` plugin premise, once after a checker
   re-derives the record and checks both certificates; then, with an
   `environment` member used as an assumption, once with no checker and once
   after the checker re-derives the record (FR-489-AC-18).
5. Make `PA::Bounded` conditional on (`weak`, `Op`, `whole`) and supply only
   (`weak`, `Op`, `each`); then add an `environment` member whose scheduling
   constraint is (`strong`, `Op`, `each`) (FR-489-AC-19).

## Expected Results

1. Both routes give the same label, cause, certification, counterexample or
   mismatch, and discharge record other than `run`, `by.guarantee` and each
   entry's `certificate`; the native record has no settlement basis member;
   each native `certificate` is the content digest of its premise item's
   certificate and each planner `certificate` is `null`. `proved` with the record in
   the first run, `inconclusive`, `premise-unproved` naming
   `PB::Capped`'s slot in the second. The native backend reads no record from
   another run.
2. `refuted`, `decisive-counterexample`, with the reachable violation and no
   `mismatch`; each other case `inconclusive`, `premise-unproved` naming that
   slot with `result` `refuted`, never `refuted`.
3. The record carries the rule, the snapshot and universe content digests, the
   run digest, the slot order `[0, 1]`, the conclusion fairness, the
   environment records, per component slot `A(G)`, `U(G)`, request position,
   key and certificate digest or `null`, and for the `rely` slot the peer slot
   0. Each removal makes the record unreadable.
4. `uncertified`; `trusted`; `certified`; with the environment member
   `uncertified` and then `certified`, each result carrying `conditional_on`
   with the environment record's name and the digest of its canonical bytes,
   and the discharge record's `environment` listing the same.
5. `refuted` with a `weaker` interface mismatch; then no mismatch, with the
   environment constraint in the conclusion fairness.
