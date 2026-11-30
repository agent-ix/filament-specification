---
id: TC-393
title: "Memory budgets, bound-limited states and verdicts"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-439
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-437
    type: verifies
---

# TC-393: Memory budgets, bound-limited states and verdicts

## Description

Check the memory budgets, their defaults, bound-limited and boundary states,
the `memory-bound-reached` cause and its precedence, the statement of the
budget in every result, and garbage collection keeping loops finite.

## Test Procedure

Build protocol `Loop` with `parallel P memory tso`: branch `w` stores `x := 1`
then `x := 0` inside a `repeat` with no maximum and a guard that stays true, so it never terminates,
and branch `r` loads `x` once. Check `always holds(true)` and the variants
below through the real local Rust boundary, recording verdict, cause,
bound-limited state count and method.

## Vectors

| Vector | Variant | Expected result |
| --- | --- | --- |
| MB-01 | `max_store_buffer` 2 | `inconclusive`, cause `memory-bound-reached` naming `max_store_buffer`, value 2, the count of bound-limited states and the member that raises it; no bound-limited state is terminal or a deadlock |
| MB-02 | no budget member | runs with 4; method states `max_store_buffer` 4, reached |
| MB-03 | MB-01 with claim `always holds(x.v = 0)` | `refuted` with a counterexample within the budget |
| MB-04 | `max_store_buffer` 2 and 3 | the same obligation identity |
| MB-05 | MB-01 with a state constraint that also cuts states | cause `constraint-reached` |
| MB-06 | the `on each` subject of TC-381 with a `tso` `parallel`, `max_live_instances` 1 and `max_store_buffer` 1, both reached | cause `memory-bound-reached` |
| MB-07 | (a) TC-390's `SB` under `ra`; (b) `SB` in which both threads load `x` after `Sx`; (c) a branch repeating, with no maximum and a guard that stays true, a `relaxed` store of the constant `x := 1` and then a `relaxed` load of `x`, with `max_messages` 1 and `always holds(true)` | in (b), `x0` is removed in the step after which no running thread's current view points at it, while the message views and `S` still do; in (a) and (b), after `join all` each location keeps one message and the run states `max_messages` 4, not reached; (c) settles `proved`, states `max_messages` 1 not reached, and holds one live message of `x` in every state (FR-437-AC-4) |
| MB-08 | TC-390 SB-02 | `proved` verdicts and refutations both state the budget used and whether it was reached |
| MB-09 | MB-01 with an empty population `extras` and the claim `always (holds(x.v = 1) implies holds(lookup<M::Cell>(extras, x) absent undefined .v = 0))`, while the run also reaches bound-limited states | `refuted`, cause `undefined-evaluation`, not `inconclusive` with `memory-bound-reached`; the counterexample carries the memory component and replays |
| MB-10 | the load-buffering litmus (TC-391 LT-06), whose two branches each load one location then store the other, as an item resolved to `ra`, then to `sc`, then to `tso`; a variant with both loads made `acquire`; a variant with one load made `acquire` | under `ra` the terminal record `warnings` hold two `memory.load-buffering-shape{load, store}` warnings, one per branch, each naming that branch's load and store, and the value, label, basis, counterexample and obligation identity equal the same request settled without the warnings; under `sc` and `tso` and in the both-`acquire` variant no warning; in the one-`acquire` variant one warning, for the other branch (FR-439-AC-9) |
| MB-11 | `SB` (TC-390) resolved to `sc`, `tso` and `ra` with one registered temporal candidate whose descriptor has no `memory_models`, and one whose descriptor has `memory_models` [`sc`, `tso`, `ra`] | the first candidate is a candidate for the `sc` item only; the second for all three (FR-439-AC-9) |
| MB-12 | a thread `u` running `fence seq_cst; fence seq_cst` with no other thread; then `u` running `fence seq_cst; Y := 1; fence seq_cst` with `Y := 1` a release store, with no other thread | in the first, the first fence is absent from the SC event graph after the second fence; in the second, it is present after the second fence while `Y`'s message is live, because the message view covers the first fence and not the second (FR-437-AC-13) |
| MB-13 | under `ra`, with a second branch that has not yet accessed `x`, a thread whose `choice` runs either a `relaxed` store `x := 1` then a `send` on `ch`, or the `send` then the store, with no `receive` | the two states after both steps have different state keys that differ only in the queue entry's `view`, whose `at` maps `x` to depth `"0"` and to depth `"1"` respectively (FR-437-AC-15) |
| MB-14 | under `ra`, one branch has `F(x); Store(y)`, with `F` a declared RMW whose selected application preserves shared `x` but changes a branch-local register; another branch touches `x` and `y` to make them shared; vary F's ordering over `relaxed`, `release`, absent, `acquire`, `acq_rel` and `seq_cst` | for `relaxed`, `release` and absent, exactly the pair (F, Store); for `acquire`, `acq_rel` and `seq_cst`, no pair. F's actual shared pre/post values are equal, its execution chooses a read depth and no write slot, and no new message is added |
| MB-15 | under `ra`, one branch has `Load(x, relaxed); F(z); Store(y)`, with unchanged shared RMW F as in MB-14, and the other branch makes all three locations shared; use the same six written orderings | for `relaxed`, `release` and absent, exactly (Load, Store) and (F, Store); for `acquire`, `acq_rel` and `seq_cst`, no pair |
| MB-16 | under `ra`, use a declared RMW W whose actual shared post-state changes its location: (a) `W(x, relaxed); Store(y)`; (b) `Load(x, relaxed); W(y, relaxed)`; (c) `Load(x, relaxed); W(z, acquire); Store(y)`; another branch makes the locations shared | (a) and (b) have no pair; (c) has exactly (Load, Store). W remains one writing RMW; it is neither a load/store endpoint nor the warning predicate's acquire-load barrier |
| MB-17 | under `ra`, `R(x, relaxed); Store(y)`, with one R transition identity admitting both an unchanged and a writing shared post-state; also `Load(x, relaxed); R(z, acquire); Store(y)` with both such R successors | the first has exactly (R, Store) from the unchanged alternative; the second has exactly (Load, Store) from the writing alternative. Neither transition-only deduplication nor the acquire alternative removes another alternative's pair |
| MB-18 | MB-14's relaxed unchanged RMW followed by a store to the same shared location, then MB-14 and MB-15 resolved to `sc` and `tso` | no warning in any variant |
| MB-19 | under `ra`, an enclosing branch has `Load(x, relaxed); parallel Inner { branch a Store(y); branch b Load(x, relaxed); } join all [a, b]; Store(y)`, with a separate outer branch making x and y shared | the enclosing load pairs only with the enclosing store after the join; the inner load and store produce no sibling pair, and the enclosing load produces no pair with the inner store |
| MB-20 | under `ra`, one branch has `Load(x, relaxed); Store(y)` and the other branch's writers of x and y have selected preconditions that are false at the supplied observation; potential footprints still reserve backing | no warning on either source or checked-package input: the disabled writers contribute no enabled footprint, so potential backing does not make x or y shared |

Run MB-14 through MB-20 through both source and strict checked-package
subjects with the same observation and domain selections. Compare the
terminal JSON warning endpoints with the specified transition identities;
each positive warning remains outside the result, counterexample and
obligation identity. Application or classification budget stops retain
their existing stop outcome and never become a successful empty-warning
pre-check.

## Expected Results

Every verdict, cause, count and method statement matches the table.
