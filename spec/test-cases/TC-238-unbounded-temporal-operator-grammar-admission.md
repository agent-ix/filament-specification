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

1. Exercise bare `always`, `eventually`, `once`, `historically`, `until`,
   `release`, `since` and `triggered`, bracketed `[a,b]` and lower-bounded
   `[a,*]` under infinite-trace, event-position, fixed-sample and
   timestamped-event. Keep the bare operator matrix outside the exact
   event-position exception. Include the mixed formulas
   `always (holds(fail) implies eventually always[0,10] holds(healthy))`
   and `once[1,1] holds(p) since holds(q)`. At S3 source checking only,
   compare an infinite-trace Record clause with `eventually holds(p)`
   against the same clause selecting event-position false-extension. Use
   the same clause body and canonical clock role spelling in both inputs.
   Supply no configured clock to either S3 input. Exercise a valid bare
   timed root with its timed binding under FR-766 as a separate positive.
2. Check the capture-free `on origin` Record root `always holds(p)` under
   event-position with its configured event-position authority. Independently
   change the activation to `on each`, introduce a capture, nest an operator,
   replace the root with another bare operator, or change the subject to a
   non-Record. Separately keep the exact shape and omit the configured
   authority or supply a wrong-kind authority for the same occurrence and
   clock role. Emit the admitted source as a strict checked package and
   run the package controls in TC-303.
3. Feed true, false, false, a refused reading, then false at the next accepted
   position. Repeat with authenticated progress from the admitted prefix
   through the first two breaches, followed by the same refused reading and
   final false. Close with authenticated completeness. Also exercise an
   all-true prefix with open, authenticated complete and incomplete
   boundaries, an empty open and closed prefix, and a typed predicate refusal
   or stop before any false and after the first decisive false.

## Expected Results

1. Infinite-trace admits the bare and mixed forms and retains the bracketed
   and lower-bounded forms. The bounded profiles retain the bracketed form
   and refuse ineligible bare and lower-bounded forms with
   `unsupported_construct` at the construct span, naming the declaration
   and selected profile (FR-048-AC-9, FR-048-AC-10, FR-090-AC-7,
   FR-367-AC-1, FR-367-AC-7, FR-250-AC-6). At S3 the infinite-trace
   `eventually holds(p)` clause is admitted and the event-position mutation
   receives the located `unsupported_construct` profile refusal. The
   independently well-bound timed positive is admitted under FR-766.
2. The exact root passes source shape checking and emits a strict package
   with the existing `temporal_interval` member and `interval: null`. The
   activation, capture, nesting, operator and subject mutations refuse at
   source shape checking. Missing and wrong-kind configured clocks retain
   the existing typed authority binding refusals before emission or
   evaluation. A syntactically valid clock role alone does not admit either
   binding. The explicit `[a,b]` event-position form continues to use
   false-extension and remains outside embedded generation.
3. Breaches occur at absolute positions `[1,2,3]`. The refused reading
   produces no breach and does not consume position 3. The origin's result
   remains false with the first failed operand at position 1. Resuming the
   progressed prefix emits only the new breach at 3. Closure adds no visit
   or breach. The all-true open prefix stays pending, authenticated complete
   nonempty closure settles true, and incomplete closure retains its typed
   disposition. Empty open input is pending and empty closed input is
   refused. A typed predicate refusal or stop before any false remains
   non-Boolean, and one after the first false does not replace its evidence.
