---
id: TC-238
title: "Admit unbounded temporal forms only under their selected profiles"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-048
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-090
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-367
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-250
    type: verifies
---

# TC-238: Admit unbounded temporal forms only under their selected profiles

## Description

Grammar-admission mutation controls for the interval-less
`temporal-unary-unbounded`/`temporal-relation-unbounded` edition
([AD-012](../assurance/AD-012-unbounded-temporal-operator-grammar.md)). Confirms
the bare spelling is admitted under `filament.temporal.infinite-trace/v1` and
that event-position false-extension admits only FR-090's exact capture-free
on-origin Record root `always holds(p)` with its role bound to an event-position
authority. Other profiles and forms retain their profile refusals.

## Test Procedure

For each of `always`, `eventually`, `once`, `historically`, `until`, `release`,
`since` and `triggered`, author the bare interval-less spelling (no `[a,b]` or
`[a,*]`) with a `holds(...)` operand, once under a clause selecting
`filament.temporal.infinite-trace/v1` and once under each of
`filament.temporal.event-position.false-extension/v1`,
`filament.temporal.fixed-sample.false-extension/v1` and
`filament.temporal.timestamped-event.finite-window/v1`. Repeat with a bracketed
`[a,b]` interval and with an `[a,*]` spelling under all four profiles, and
author `always (holds(fail) implies eventually always[0,10] holds(healthy))`
and `once[1,1] holds(p) since holds(q)` under all four profiles. Independently mutate the selected profile identity on one accepted
infinite-trace source while keeping its bytes otherwise fixed. Under
event-position, also author the exact capture-free on-origin Record root
`always holds(p)` with a configured event-position clock role; repeat it with a
missing or wrong-kind clock binding, a capture, a nested operator, another
bare operator, another root, and a non-Record subject. For the admitted source,
exercise predicate values `[true, false, false, true]`, `[true, true]`, and an
empty open prefix; insert a refused value between accepted observations.
Repeat the exact shape as a checked-package handoff using the existing
`temporal_interval` member with `interval: null`, then mutate the root,
capture, subject, profile, and selected clock authority independently.

## Expected Results

The bare interval-less spelling is admitted under
`filament.temporal.infinite-trace/v1` (FR-048-AC-9, FR-090-AC-7). Under
event-position false-extension, only the capture-free on-origin Record root
`always holds(p)` with the configured event-position authority is admitted; all
other bare forms receive `unsupported_construct` naming their exact construct
span, owning declaration and selected profile, as AD-003's required diagnostic
dispositions state for a recognized form prohibited by the selected profile.
Fixed-sample and timestamped-event refuse every bare form the same way. The
bracketed `[a,b]` form parses identically under all four profiles,
unchanged from its pre-edition behavior. `[a,*]` parses as a lower-bounded
operator under `filament.temporal.infinite-trace/v1` and receives
`unsupported_construct` under each of the other three profiles (FR-048-AC-10,
FR-367-AC-7). The two nested formulas are admitted under
`filament.temporal.infinite-trace/v1` with their interval and unbounded operators
nested as written, and under each bounded profile their interval-less
operators receive `unsupported_construct` (FR-090-AC-7, FR-367-AC-1, FR-250-AC-6). Mutating only the selected profile identity on the
accepted infinite-trace source moves it to the same `unsupported_construct`
disposition, without a partial or approximated parse. The admitted root
reports online breaches at absolute positions 1 and 2 for `[true, false, false,
true]`; closing the trace adds no breach, while closing `[true, true]` yields
true. The empty open prefix remains pending, and an empty closed trace retains
the existing refusal. A refused value consumes no position or breach position.
The matching strict checked-package root with `interval: null` is admitted only
with the same profile, subject, origin, capture and configured clock authority;
mutations that break any condition refuse at the checked-package stage. The
existing explicit `[a,b]` event-position checks retain false-extension
semantics and remain outside this exception.
