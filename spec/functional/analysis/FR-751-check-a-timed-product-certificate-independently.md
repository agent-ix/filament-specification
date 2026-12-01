---
id: FR-751
title: "Check a timed-product certificate independently"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-725
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-412
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-421
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-416
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-420
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-640
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-407
    type: references
---

# FR-751: Check a timed-product certificate independently

## Description

When an FR-725 timed-product certificate is checked, the checker SHALL
rebuild the timed product from the checked package and the claim alone, with
its own abstraction, product, race and graph code and no part of the provider
that produced the certificate, and SHALL accept the certificate only when
FR-412's conditions hold on that rebuilt product. A `proved` result over a
timed subject SHALL count only after such a checker accepts its certificate.

The checker and the provider may share the qualified core's statement of the
concrete timed run (FR-416 "The timed run": exact clock values, delay
admissibility, the discrete step, positions and the outcome types) and the one
type, with its validator and encoder, of a certificate's wire members, a
product state key included. They may also share, as data only, two
declarations: the route admission table (the rows of FR-421 "Closed and strict
conditions" and the names of the conditions each row tests) and the mapping of
FR-416 "How claims read a time-lock" from a claim's kind and reading to the
value of a locked run. No code that tests a condition is shared. Every
abstraction of the run (integer clocks, regions, zones), with its successor,
race, monitor-progress and component code, is written separately in each, and
so is the detection of end components and time-locks: no fact found on an
abstraction (divergence, an end component, a time-lock) passes from one to the
other.

The checker exists so that a reviewer need not trust the provider's timed
reasoning, which is where the subtle errors live: a digital reading of a
strict guard, a distribution dropped from a race, a Zeno cycle counted as a
behaviour, an elapsed clock that keeps running after its measure completed.
Each of these changes the value; the checker catches each by deriving the
object itself rather than reading it from the certificate. A wrong row of the
shared table, or a wrong entry of the shared mapping, is a defect both sides
carry: only the theorem the row cites, review and the dense-time oracle of FSL
ADR-038 catch it.

## Inputs

An FR-725 certificate, the checked package (FR-322) with its timed-model and
`delay_distribution` nodes (FR-640), the item's claim identity, and the
request's budgets.

## Outputs

FR-412's accepted, rejected or stopped result.

## Behavior

### What the checker re-derives

The checker SHALL compute each of the following from the package and the
claim, and compare it with the certificate only where the certificate states
it:

1. **The route.** Digital exactly when FR-421 "Closed and strict conditions"
   admits the claim on digital clocks, the checker deciding each condition of
   that section itself: strictness (the strict comparison `M < c` that the
   `>=` quantile transform introduces included), the delay class, whether the
   claim states a fairness set, the claim
   form and the position it is read from, and, where that section requires it,
   that no time-lock is reachable on the dense runs, which the checker never
   reads from the digital product. It then looks the route up in the declared
   table. Region otherwise (FR-752).
2. **The scale and caps.** The least common denominator of every time
   constant in the model's unit, including resets, delay supports, the claim's
   bounds and thresholds; each clock's cap from its largest scaled compared
   constant.
3. **The moves.** Delay moves with their admissibility under the time
   invariants and urgency, discrete moves by FR-181's timed step, TS-5 idle
   tails, and on the region route each region's time successor.
4. **The races.** At every state where an identity with a `discrete` delay
   races, each racing identity's distribution conditioned on its window, the
   exact probability of each drawn vector, and the choices that remain to the
   scheduler (FR-752).
5. **Time divergence.** The maximal end components whose actions all take
   zero time, their exits, and the time-locks (FR-753).
6. **The measure.** The deadline or elapsed clock, the activation of an
   elapsed measure, its completion and censoring, and the quantile reward
   (FR-753). For a time-window measure (FR-421 "Time-window measures"), the
   window clock, each position's membership of the window, the measure's
   phase, its amount or its sums `t` and `T`, its completion and censoring,
   the value of a time-locked state (FR-416, FR-407) and the terminal
   payoff.
7. **The qualitative sets.** Targets, decided states, `Prob0` and `Prob1`,
   as FR-412 requires.
8. **The General initial envelope.** For
   [FR-725](../../objects/interfaces/FR-725-timed-product-probability-certificate.md)'s
   `region-corner-envelope/v1`, every static nested Fresh reset constant,
   authenticated all-slot clock identity, source live-place/carry closure,
   distinct COMMIT role, strict lawful cell before closure, original minimum
   tie/current-draw/causal-post law and all-proposal completion. The checker
   SHALL independently establish original activation/conditioning, physical
   source locks/idle continuations, arbitrary-history universal elapsed
   bounds, proper positive-progress finite controllers, fair/observation
   coverage and sharp causal corner-limit families from the original
   all-zero initial valuation. Neither supplied rows nor a source-shaped
   key supplies these facts. Exact abstract values do not assert exact
   concrete continuation values throughout a region.

### What the checker does not trust

The checker SHALL NOT read, as a fact about the subject, any of: the
certificate's stated route, unit, scale or form (compared only); the set of
keys the certificate names (every reachable state of the rebuilt product is
required for `upper` and `exact`); any transition, race outcome or
probability; any component, exit or time-lock; any activation or phase; a
product, value or classification the provider computed; or the provider's
claim that a verdict holds on the dense semantics. A key in the certificate
that the rebuilt product does not reach SHALL be rejected `malformed` at
`values`; a reachable state the certificate omits SHALL be rejected
`malformed` at `values` for an `upper` or `exact` certificate, except a
certificate of an infinite expected time (below), which names no state.

### Infinite expected time

The least expected elapsed time over every scheduler is infinite when no
scheduler reaches a target with probability one from the initial state. Its
certificate is an `exact` certificate with empty `values` and `ranking`: no
finite value or rank exists. The checker SHALL compute, on its own rebuilt
product and with its own graph code, the states from which some scheduler
reaches a target with probability one. When the initial state is outside that
set, the checker SHALL accept the certificate only for a `>=` bound that
carries no `values` row and no `ranking` row, rejecting a `<=` bound
`threshold-missed` and a certificate with a row `malformed`. When the initial
state is inside it the expected time is finite, and a certificate without
rows is rejected `malformed`. A `proved` result over such a value is
accepted only through this check.

### Order of checks

For FR-725's reset delay-weighted long-run families, the checker SHALL
check identity/member grammar; bind original claim/instances; compare
profile/form/scheduler/fairness/semantics/optimization/reading/route/unit/LCD/
projection; independently establish staged premises, full endpoint expansion
and terminal payoffs; compare key/predicate/component coverage; check bounded
bias, staging progress and closure-policy ratios; check continuation values,
policy and ranks; check complete recipe coverage/feasibility/sharpness; then
compare the original threshold. The first failure in that order and canonical
key order is the result. Positive recurrent components use ratio checks;
only transient continuation must reach a commit/payoff almost surely.
Resource stops remain incomplete. Other timed forms retain their stopping
and closed-member conditions.

For FR-725's General family, the checker SHALL check identity and closed
grammar; bind the original claim, instances and conditional roles; compare
the original objective, reading, fairness, route, unit, complete LCD and
projection; independently establish the General reconstruction premises;
compare whole-graph key/predicate/component coverage; check all-action
gain/bias bounds, positive-progress gain-optimal cores, independently derived
fair approximation controllers and their own positive rates, fair/observation
coverage and proper routing/ranks; establish the universal and sharp
initial-envelope bounds and any original conditioning proof; then compare
the original threshold. The first failure in this order and canonical key
order is the result. An unestablished route premise remains typed
`route-unavailable`/`region-mdp` incomplete; a malformed supplied member or
failed numerical obligation keeps its existing FR-412 rejection rule.

The checker SHALL refuse an identity mismatch, then check the member set
(FR-725), then compare the stated route, unit, scale and form, then rebuild
the product, then apply FR-412's conditions with FR-752's and FR-753's
timed rules, then the threshold. The first failure in that order, at the
first state in canonical key order, is the result.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-751-AC-1 | FR-725-AC-1's certificate with one value altered is rejected `certificate-rejected`, rule `inequality-fails`, at the first failing state; with its identity changed it is refused `invalid_runtime_input`/`conflicting-identity` before the product is rebuilt. | Test (TC-1768) |
| FR-751-AC-2 | The same certificate with `route` changed to `region`, or with `scale` changed to `2`, is refused as an objective mismatch, `invalid_runtime_input`/`invalid-value`; a key with the cap of `x` changed from 3 to 2 is rejected `malformed` at `values`. | Test (TC-1768) |
| FR-751-AC-3 | A certificate that omits one reachable state is rejected `malformed` at `values`; one that adds a key the rebuilt product does not reach is rejected the same way. | Test (TC-1768) |
| FR-751-AC-4 | The checker, run in a process that contains no part of the provider, accepts the certificates of FR-752-AC-1, FR-752-AC-3, FR-753-AC-1 and FR-753-AC-4 from their bytes and the package, and rejects each with one value altered. | Test (TC-1768) |
| FR-751-AC-5 | For each row of the route admission table and each entry of the locked-run mapping, the provider and the checker each give the expected route or value written by hand in the test, not derived from the shared declaration. | Test (TC-1768) |
| FR-751-AC-6 | Over TC-374's `Retx`, the checker accepts the `exact` certificate with empty `values` and `ranking` of the proof of `expected elapsed until holds(false) >= 3 ms` over every scheduler; with one value row added it is rejected `certificate-rejected`, rule `malformed`; and the certificate of `expected elapsed until holds(m.delivered) >= 1 ms` with its rows removed is rejected `malformed`. | Test (TC-1768) |
| FR-751-AC-7 | A checker process with no provider linkage accepts FR-725-AC-17/18/19's honest General evidence only after independently reconstructing every General premise and original conditioning. The corresponding altered bound, invented rounded tie, omitted loser proposal/COMMIT, missing nested Fresh reset/clock identity and changed law row are rejected. Missing native premise implementation never becomes numerical acceptance from the provider schema or qualification fixtures. | Test |

## Dependencies

- [FR-725](../../objects/interfaces/FR-725-timed-product-probability-certificate.md)
  defines the certificate.
- [FR-412](../../objects/interfaces/FR-412-probability-certificate.md)
  defines the conditions and rejections.
- [FR-752](FR-752-certify-region-and-every-scheduler-race-verdicts.md) and
  [FR-753](../temporal/FR-753-certify-time-divergent-and-elapsed-quantile-verdicts.md)
  define the timed rules.
