---
id: TC-2017
title: "Recommend steps carry typed records and keep state"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-822
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-426
    type: verifies
---

# TC-2017: Recommend steps carry typed records and keep state

## Description

Verify the `recommend` step, its recommendation record and its place in
traces and replay. Scope: FR-822-AC-3, FR-822-AC-6 and FR-426-AC-22.

## Test Procedure

1. Explore a clause holding `recommend Advise by Auditor on
   Orders::Order::refund contracts [] as (r: Boolean) { true };` from an order
   with `total = 5`, and a thread at `recommend Advise by R on M::Cell::bump
   contracts [BumpPre]` over cells with `v` 0 and 1.
2. Take a counterexample through a `recommend` step and replay it unchanged,
   then with the record's `arguments` altered.
3. Check the clause with a guard that reads `r`.
4. Use a protocol over order `o1`, with a readable captured reference `paid`
   to payment `p1` and a relationship `settles` containing only `(p1, o1)`.
   Add `related by settles (paid, input)` to `Advise`, keeping its operation
   precondition, constraint and gate true. Explore and replay its step, then
   repeat with `paid` bound to `p2`, which settles only `o2`. Also explore
   the latter case with the annotation removed. Repeat the annotated cases
   inside an observe-only boundary.
5. Add a second annotation `related by approves (paid, input)` whose
   relationship does not contain `(p1, o1)`, then exchange the two annotation
   positions. Replay an alleged `Advise` step with `paid` bound to `p2`,
   where both annotations fail, in each source order.
6. Put a read of `r` in a `related by` end expression; separately replace an
   end by a scalar identifier equal to an object's key.

## Expected Results

- Step 1: one `recommend` step per application whose selected precondition
  holds (none where `v` is 1); each identity has `step` `recommend` and a
  `recommendation` record of `type` `protocol-recommendation` with `node`,
  `role`, `operation`, `receiver` and `arguments`; every successor keeps the
  predecessor's `semantic` key member and compensation registrations.
- Step 2: the counterexample carries the record in its step; the unchanged
  replay reproduces; the altered replay refuses.
- Step 3: `ill_typed`/`type-mismatch` at the read.
- Step 4: `(p1, o1)` enables the recommendation, whose successor keeps the
  model state and compensation registrations, and its unchanged replay
  reproduces. `(p2, o1)` enables no step and the thread waits. Removing the
  annotation restores the step. The observe-only boundary changes none of
  these results.
- Step 5: the missing second relationship disables the step in both orders.
  Each alleged replay step refuses `invalid_runtime_input`/`invalid-value`
  at the step, naming `Advise` and the first failing annotation in that
  source order. Equal payloads or identifiers do not establish either link.
- Step 6: the recommend binder read refuses `ill_typed`/`type-mismatch` at
  the read; the scalar end refuses `ill_typed`/`type-mismatch` at that end.
