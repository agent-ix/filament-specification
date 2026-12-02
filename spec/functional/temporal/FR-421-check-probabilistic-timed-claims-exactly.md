---
id: FR-421
title: "Check probabilistic timed claims exactly"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-640
    type: references
  - target: ix://agent-ix/filament-specification/FR-641
    type: references
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-411
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-415
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-420
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-416
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-322
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-407
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-725
    type: references
---

# FR-421: Check probabilistic timed claims exactly

## Description

When a `probabilistic-satisfaction` item over a timed subject names `exact`
evidence, the exact provider SHALL read the subject through the route "Closed
and strict conditions" admits for its claim: digital clocks, as a
probabilistic timed automaton, or clock regions.

When the exact provider settles such an item, it SHALL settle only a verdict
that holds on the timed runs of FR-416.

When such an item's subject has a continuous delay distribution, whose
probabilities exact evidence cannot state, the exact provider SHALL settle the
item `unsupported` with `delay-distribution{operation}`; every other subject and
claim of this class SHALL settle an exact verdict.

## Inputs

A timed subject ([FR-415](FR-415-declare-clocks-and-timed-models.md)) with
its operations' `delay` declarations, and a probabilistic claim with its scheduler
clause ([FR-420](../analysis/FR-420-sample-stochastic-timed-models.md)).

## Outputs

An [FR-411](../analysis/FR-411-settle-probabilistic-claims-exactly.md) exact
verdict over the digital process or the region process, as "Closed and strict
conditions" admits; an `incomplete` stop while the admitted route cannot decide
a case; or, for a continuous delay distribution only, `unsupported` with
`delay-distribution{operation}`. While a case of "Time-window measures" is
pending QSL-3683, that item settles `unsupported` with the diagnostic
`unsupported_construct`/`not-yet-implemented` and no `cause`, as that section
states; this is a stop, not a verdict, and replaces no criterion.

## Behavior

### Delays

The provider reads each `delay` declaration from its `delay_distribution`
node of the checked package ([FR-640](../../objects/interfaces/FR-640-carry-probabilistic-model-declarations-in-the-checked-package.md)),
and the items it settles are the timed rows of FR-641.

`under every scheduler`, with or without a fairness set, chooses every delay
no distribution gives and every scheduled identity, and random arguments are
drawn by FR-406. A `discrete` delay distribution applies under every
scheduler as it does under a workload: the race draws given delays with their
probabilities, so the subject is a Markov decision process decided by its
minimum and maximum. When two or more identities draw the least delay, the
scheduler picks them one at a time at that instant, among those not yet
picked that are still enabled, each pick after the outcome of the one
before, and once none is left every identity draws afresh.

`under W` resolves the scheduled identity and, through FR-420's race, every
delay a `discrete` distribution gives: each race outcome at a timed
state (each racing identity's delay drawn from its distribution conditioned on
its window, the smallest winning, ties ordered by `W`'s weights) is one
probabilistic edge with an exact rational probability. When every racing
identity's delay is so given, the subject under `W` is a Markov chain over
timed states, except for the optional ending choice below. The delay of an
operation with no `delay` declaration stays
the scheduler's choice, and the provider decides the claim over every
resolution of those delays, the bound read on their minimum or maximum. A
`uniform`, `uniform[a, b]` or `exponential` distribution makes the subject a
continuous-time process whose probabilities are in general not rational; it
has no exact reading and settles `unsupported`, `delay-distribution{operation}`,
and such claims are checked with statistical evidence (FR-420). A
timed state with no racing identity and a bounded delay is a time-lock, decided
below.

### Optional ending under a workload

At an actual model position independently established to be a physical
time-lock by [FR-416](FR-416-evaluate-timed-temporal-claims.md) "Time-locks",
the residual scheduler SHALL choose whether to take a legal end there or
continue, including under a workload whose every racing delay is given.
The workload assigns no probability or weight to this end. When continuation
is chosen, the original workload race, draw and identity probabilities apply
unchanged. An optional end retains every original outgoing action; it neither
forces an end nor makes a reachable activation unreachable. A local lock
with no continuation adds no choice.

The choice uses only the original history available at that position.
An accounting, delay-subdivision, dispatch or pending-draw stage creates no
new stopping opportunity, and no future draw may inform an earlier end.
Initial and actual-post activation observations precede any end at that
position: an already activated run is never discarded as nonactivating.

For a conditioned reading, an optional end while Waiting competes with a
continuation that can first activate, even when all racing delays are given.
The provider SHALL read this as residual workload nondeterminism under
[FR-407](../analysis/FR-407-state-probabilistic-claims.md) "Conditioned values",
using the existing `workload-minimum` or `workload-maximum` `optimum` role of
[FR-412](../../objects/interfaces/FR-412-probability-certificate.md), never a
`ratio` over a silently chosen stopping policy. The optional end permits Reset
in the waiting construction; properness, original-root coverage and the
exclusion of never-activating schedulers still apply. With no residual choice,
the resolved workload retains its chain and `ratio` reading.

### Closed and strict conditions

This section is the one rule for which route decides a claim. The provider
SHALL read a claim through digital clocks only where this section admits it;
every other claim is read through clock regions. The theorem that justifies
each admitted row is recorded with the route admission table of FSL ADR-038.

**The subject.** Digital clocks require every atomic clock constraint in a
guard, every time invariant and every timed interval of the claim to be
non-strict, no constraint that compares two clocks, and a subject in one of
two delay classes:

- **given**: every delay is given by a `discrete` distribution;
- **free**: no delay is given.

A subject in which some delays are given and others are not is in neither
class, and every claim over it is read through clock regions. A scheduler-chosen
delay beats a given one only by the strict comparison "chosen less than given",
which integer times lose (the `Overtake` model of TC-374), and no theorem shows
a narrower shape of such a subject safe. **Pending the region route:**
FR-421-AC-6 (TC-374 DG-06) and FR-413-AC-8 are stated over such subjects; they
keep their stated results, and until the region process is built the items stop
`incomplete`. This section sets no further condition on a workload race among
two or more identities with free delays; "Delays" states how it is read.

**Fairness.** No row below admits a claim that states a fairness set: no cited
statement covers fairness, and a constraint can be enabled only at instants
that integer times skip, or never enabled densely while integer times enable it
(FR-416 "Strong fairness over time"; the `FairLoop` model of TC-374). Such a
claim is read through clock regions.

**The claim.** Over such a subject, digital clocks decide only:

| Claim form | Delay classes | Fairness set |
| --- | --- | --- |
| Reachability and until over state predicates (predicates over the discrete state, with no clock atom), `expected accumulate ... until`, and a step-bounded or long-run measure that reads only the sequence of discrete steps | given, free | none |
| A deadline event `eventually[0, D] holds(P)` or `holds(A) until[0, D] holds(B)`, its `always[0, D]` complement, a `steps` or `accumulate` measure within a time horizon, and a `fraction` over `[0, h]` of a state predicate `weighted by R` for a reward `R` that reads no clock, each read `on origin` | given, free | none |
| `expected elapsed until holds(B)` | given, free | none |
| `M <= c` of an elapsed measure whose first position is position 0 on every run | given, free | none |
| A deadline event, or a `steps`, `accumulate` or `weighted by R` fraction measure within a time horizon, read from a later position (`on each`), and `M <= c` of an elapsed measure whose first position can follow position 0 | given only | none |
| A `weighted by delay` fraction over a time window, and a `weighted by delay` long-run fraction | given only | none |

**Time-locks.** A free subject is further restricted when a time-lock (FR-416
"Time-locks") is reachable. Then digital clocks decide only the maximum, over
schedulers and with no fairness set, of the probability of a reachability or
until event over state predicates, or of a deadline event read `on origin`,
which is also the minimum of the
probability of the matching `always`: the value an item takes for a `<=` bound
on `eventually` or `until` and for a `>=` bound on `always`. Everything else
leaves digital clocks: the minimum of such an event, the maximum of an
`always`, the minimum and the maximum of every expectation, and every other
measure. The `Split` and `Pinch` models of TC-374 show integer times returning
a wrong minimum and a finite value for an infinite expectation. That no
time-lock is reachable is established over the subject's dense runs; a digital
process with no time-lock does not establish it. A given subject needs no such
condition.

Every other claim is read through clock regions, closed or not: a strict
constraint or interval; any other bounded-window formula; a claim with a
fairness set; an unweighted
fraction over a time window; any other `elapsed` form; and any claim over a
subject outside these conditions. Each clock then keeps its integer
part, capped as below, whether its fractional part is zero, and the order of
the clocks' fractional parts, and time advances by symbolic time successor.
The region process gives the exact minimum and maximum on the dense runs;
walking a finer grid of clock values is not a region process.

Digital clocks miss dense values outside these rows. In a model where `a`
happens at a scheduler-chosen time in `[0, 1]` and `b` exactly 2 later,
`always[1, 2] holds(false)` has dense maximum 1 (`a` strictly between 0 and 1)
and digital maximum 0, because integer times put `a` at 1 or `b` at 2.

While the provider has not built the region process that an admitted claim
needs, or cannot decide it within the request's limits (the pending target
times of a nested monitor can grow without bound), the run stops `incomplete`
(FR-411), and settles neither `unsupported` nor a verdict it has not decided,
and never a verdict read from digital clocks. That stop replaces no criterion:
every exact value a criterion states stands.

### Digital clocks

Every constant of the model, the claim and the `discrete` delays is scaled to an
integer by their common denominator. A digital timed state is the discrete
state with an integer value per clock, capped at the clock's largest compared
constant plus one. A delay move adds one unit to every clock below its cap and
is admissible when the time invariants hold after it and the state is not
urgent; a discrete move is FR-181's timed step with integer clocks.

Take a closed, diagonal-free probabilistic timed automaton and a scheduler
under which time diverges with probability 1. Rounding every time stamp of a
run with one fixed threshold gives an integer-time run with the same discrete
steps, and for each threshold some integer-time scheduler gives each rounded
run the probability that the dense scheduler gives the runs that round to it.
So the minimum and maximum of a reachability probability and of an expected
time to a target are equal on the digital and dense runs, and every delay a
witness takes is a valid dense delay. This says nothing about a value that
turns on the order or absence of time stamps measured from a position a
scheduler or a draw can place off the integer grid, which is why "Closed and
strict conditions" admits no such value outside the given class.

### Admitted forms

Every bounded-window formula FR-407 admits under the timed profile is decided.
Unbounded reachability and until over state predicates; deadline events
`eventually[0, D] holds(P)` and `holds(A) until[0, D] holds(B)` with `D`
closed, by one extra digital clock that no step resets, capped at `D + 1`; and
`expected elapsed until holds(B)`, each delay move carrying one unit of time
as its reward. `always[0, D] holds(P)` is the complement of
`eventually[0, D] holds(not P)`, a minimum read as one minus the other's
maximum. Every other bounded-window formula, a punctual interval and an
interval operator nested under another included, is decided over the product
of the region process with the claim's monitor. The monitor SHALL give the formula's FR-416
pointwise value on every behaviour of the product, and SHALL keep whatever
pending target times that value needs.

Every form above, deadline events included, reads its predicates at the
positions of the timed run only (FR-416 "The timed run"). The stamps of
terminal stutter positions after a quiescent state are the scheduler's choice
(FR-416 "Idle tail"), so a minimum or maximum ranges over them as over every
other scheduler choice.

The provider SHALL resolve the probabilistic claim's exact
`{declaration NodeRef, occurrence}` through
`checked_term_data.probabilistic_claims` and report its verdict against that
identity. If two claims have equal display names or source spans, the provider
preserves their distinct declaration identities and reports against the
selected identity. A missing, foreign, wrong-kind or mismatched claim identity
is an FR-322 checked-package refusal before FR-421 evaluation.

### Time-window measures

A `steps` or `accumulate` measure within a time horizon `h`, and a `fraction`
over `[0, h]` `weighted by R`, each read `on origin` (the second row of "Closed
and strict conditions"), are decided over the digital process with one extra
digital clock, the **window clock**, and the measure's monitor. The window
clock is 0 at the activating position, which `on origin` makes position 0 at
stamp 0; every delay move advances it while the measure is undecided, capped at
`h + 1`, no step resets it, and it is frozen once the measure is decided. A
discrete post-state reached while the window clock is at most `h`
is a position of the window. The window is read from the activating position,
not from the first position where `A` holds (FR-407 "Time windows"); only an
`elapsed` measure starts its time where `A` holds.

The monitor SHALL give the measure's FR-407 value on every behaviour of the
product. A `steps` or `accumulate` measure is in exactly one of the phases
`inactive`, `active`, `complete`, `censored` and `unactivated` (FR-725), and
keeps its amount exactly up to the claim's threshold `c`, every amount above `c`
being one value. A weighted fraction keeps the exact weighted count `t` and
total weight `T` of the window's positions, each position weighed by the reward
of the step that leaves it even when that step lands past `h` (FR-407 "Time
windows"). The window's positions are fixed when the window completes (FR-407
"Fraction"), but the weight of its last position is the reward of the step
that leaves it, which is taken after the window has completed and lands past
`h`: the fraction stays `collecting` until that step is taken and its reward is
added to `T`, and to `t` where `P` holds at that position, and only then is
`complete`, with value `t/T`. A last position that only the zero-reward
terminal stutter step leaves, a time-locked position included, weighs 0
(FR-407-AC-27). Over TC-374's `Send` with `reward cost` 1 on `send` and 3 on
`reply`, the window `[0, 5]` completes at 5 ms, and the fraction completes at
12 ms, when `reply` leaves the position stamped 2 ms: `t/T = 3/(1 + 3)`
(FR-421-AC-15).
A run that ends in a time-lock is read as FR-416 "How claims read a time-lock"
states: a `steps` or `accumulate` measure active at the time-lock is censored,
and one whose `A` holds at none of the run's positions is not activated; a
fraction counts 0 when the time-lock is reached before its window completes,
and keeps the value it has at the window's end otherwise, a time-lock at a
position stamped exactly `h` after the activating position being reached when
the window completes. FR-407-AC-27 states the vectors: over positions stamped 0
and 2, the second a time-lock, `P` true only at the first, whose leaving step
has reward 1, the fraction over `[0, 5]` is 0, over `[0, 1]` it is 1, and over
`[0, 2]` it is `1/2` unweighted and 1 weighted. The certificate is FR-725's,
with form `time-window-measure`. A weighted fraction whose sums grow on a
zero-delay cycle of positive reward has no finite product, and the run stops
`incomplete` at the request's `max_states` (FR-411).

A weighted fraction whose complete window weighs 0 in total has no value
(FR-407 "Fraction"): the claim evaluates undefined, and the item SHALL settle
`refuted`, cause `undefined-evaluation`, with an FR-413 undefined path, as
FR-411 "Undefined evaluation" and FSL ADR-018 UE-1 and RU-5 read a claim that
evaluates undefined at a state reached with positive probability. **Pending
QSL-3683:** the exact timed route has no undefined path for a timed product;
until it has one, such an item settles `unsupported` with the diagnostic
`unsupported_construct`/`not-yet-implemented` and no `cause`, as FSL
FR-203-AC-22 settles a claim form the exact engine cannot yet decide, never
`proved` and never a value.

**Scope pending QSL-3683.** The provider decides these forms under `W` with
every racing delay given, where the subject is a Markov chain
(FR-421-AC-15 to FR-421-AC-17), and under every scheduler where the admitted
route is the digital process, on the minimum or maximum (FR-421-AC-18). The
Description requires an exact verdict for the same forms under `W` with a free
delay, and where the admitted route is the region process, as well; until the
provider decides them (QSL-3683), an item on digital clocks under `W` with a
free delay, and an item on a region process the provider builds (the route of
a strict clock constraint), settle `unsupported` with the diagnostic
`unsupported_construct`/`not-yet-implemented` and no `cause` (FSL
FR-203-AC-22), and never a verdict it has not decided. That stop is a known gap against this requirement, not a result it
admits, and it replaces no criterion. An item whose region process the
provider does not build (one with a fairness set, one over a subject mixing
given and free delays, or one over a free subject with a reachable time-lock
and no strict clock constraint) settles `incomplete`, route unavailable, as
FR-421-AC-13 reads an unbuilt region process, and never `unsupported`.

### Time divergence

A probabilistic item admits schedulers under which time diverges with
probability 1 (FR-416 "Time divergence"), and reads a run that ends in a
time-lock as FR-416 "How claims read a time-lock" states. The provider finds
zero-time cycles by an end-component decomposition and decides the item over
the process with every end component that holds no delay move made transient:
its states take the value of their best exit for the objective. An end
component with no exit, and a state from which time cannot advance and no
discrete move is enabled, is a time-lock. A `fraction` or long-run fraction
counts a run that ends in a time-lock as 0, for a fraction over a time horizon
a time-lock reached before its window completes (FR-407 "Fraction"), so the sampler
([FR-420](../analysis/FR-420-sample-stochastic-timed-models.md)) and this route
agree. On the region process the
progress test is the one
[FR-753](FR-753-certify-time-divergent-and-elapsed-quantile-verdicts.md)
states. The time-lock-freedom item
([FR-417](FR-417-settle-time-lock-freedom.md)) reports time-locks as a
property of their own.

### Evidence

Under every scheduler, a witness scheduler chooses between a unit delay and
an identity at each digital state. Under a workload with free delays, the
witness scheduler chooses each free delay, in units on a digital process, per drawn vector of the
given delays (FR-413). A timed path of a path set carries each step's delay and
replays by FR-181 timed replay; at its last timed state no admissible discrete
step precedes the event's time horizon, which replay checks from the guards
and time invariants. A free step the witness scheduler declines is not
evidence that no admissible discrete step precedes the horizon: a path that
waits at a quiescent state records its entry into the idle tail as a step of
the witness, which replay checks as that scheduler's choice. A certificate is an FR-725 timed-product certificate, keyed by digital or
region product states, and the checker rebuilds the digital or region process
itself (FR-751, FR-752, FR-753). The digital process's size grows
with the scaled constants and is bounded only by the request's `max_states`.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-421-AC-1 | On the `Retx` vector, `Deadline` at 0.99 over every scheduler settles `proved`, `exact-value{99/100}` at equality, with maximum `9999/10000`. | Test (TC-374) |
| FR-421-AC-2 | `Deadline` at 0.995 settles `refuted` by a one-path set of probability `1/100` with losses at 2 ms and 4 ms, and replay checks that the next `send` needs time past 4 ms. | Test (TC-374) |
| FR-421-AC-3 | `MeanTime` settles `proved`, `exact-value{20/9 ms}` for the maximum expected time, with minimum `10/9 ms`. | Test (TC-374) |
| FR-421-AC-4 | A strict guard is decided over clock regions and settles an exact verdict; a `discrete` delay under every scheduler is applied and the item settles an exact verdict; a zero-delay cycle is decided with its delay-free end component made transient; `always[0 ms, 4 ms] holds(P)` is decided as a complement; a time-locked state ends its run; only a `uniform` or `exponential` delay with exact evidence settles `unsupported`, `delay-distribution{operation}`. | Test (TC-374) |
| FR-421-AC-5 | Under a workload whose every racing delay is `discrete`, the timed subject is a Markov chain and the exact value of the all-`discrete` `RareLate` variant is `1/20`. | Test (TC-374) |
| FR-421-AC-6 | Under a workload, an operation with no `delay` declaration has its delay chosen by the scheduler, and the bound compares the minimum or maximum over those choices: on the all-`discrete` `RareLate` variant with `reply`'s delay free, the maximum is `1/2` and the minimum 0, and `probability <= 0.01` settles `refuted` with a witness scheduler that takes `reply`'s delay 3 ms. | Test (TC-374) |
| FR-421-AC-7 | For two probabilistic claims with equal display names and source spans but distinct declaration identities, a punctual-interval form and an elapsed form of the selected declaration each settle an exact verdict reported against that declaration's identity, never `unsupported`. The selected declaration and its `claim` occurrence are resolved through FR-322-AC-297; the result retains the selected NodeRef and occurrence. | Test (TC-374) |
| FR-421-AC-8 | Over the `Split` model (TC-374), closed and diagonal-free, whose two branches can each finish only for one end of the first delay's window and time-lock otherwise, `probability >= 0.25 [eventually[0 ms, 3 ms] holds(c.phase = Done)]` under every scheduler never settles `proved`, the minimum being 0: it settles `refuted` with `exact-value{0}`, or `incomplete` while the region process is not built. | Test (TC-374) |
| FR-421-AC-9 | Over the `Burst` model (TC-374), `probabilistic` claim `mean of (fraction holds(phase = 1) over [0, 1 ms]) <= 0.7` never settles `proved`: stutter stamps inside one unit make the fraction `(1 + m)/(2 + m)` for every `m >= 0`, with supremum 1. | Test (TC-374) |
| FR-421-AC-10 | Over the `Overtake` model (TC-374), closed and diagonal-free with no time-lock, whose delays are partly given and partly free, `probability <= 0.6 [eventually holds(c.phase = DDone)]` under `W` never settles `proved`, the maximum being 1: it settles `refuted`, or `incomplete` while the region process is not built. | Test (TC-374) |
| FR-421-AC-11 | Over the `Skew` model (TC-374), closed and diagonal-free with every delay free, `probability <= 0.6 [fraction holds(c.phase = U or c.phase = V2) over [0 ms, 2 ms] weighted by delay >= rational(1, 4)]` under every scheduler never settles `proved`, the maximum being 1: it settles `refuted`, or `incomplete`. | Test (TC-374) |
| FR-421-AC-12 | Over the `Pinch` model (TC-374), closed and diagonal-free with a reachable time-lock, `expected elapsed until holds(c.phase = Done) <= 2 ms` under every scheduler never settles `proved`, the maximum being infinite: it settles `refuted`, or `incomplete` while the region process is not built. | Test (TC-374) |
| FR-421-AC-13 | Over the `FairLoop` model (TC-374), closed and diagonal-free with every delay free and no time-lock, `probability >= 0.9 [eventually holds(c.done)]` under every scheduler with `fair strong Gate::t` never settles `proved`, the minimum being 0: it settles `refuted`, or `incomplete` while the region process is not built. | Test (TC-374) |
| FR-421-AC-14 | Over the TC-374 `Lock` model, `mean of (fraction holds(c.phase = B) over [0 ms, 2 ms]) <= 0.5` counts the run that ends in the time-lock at `(B, x = 1 ms)` as 0, so its value is 0 and it settles `proved` with an exact verdict that agrees with the sampled value (FR-420-AC-19). | Test (TC-374) |
| FR-421-AC-15 | On TC-374's `Send` with `reward cost` 1 on `send` and 3 on `reply`, under its workload, every racing delay given, the subject is a Markov chain read on digital clocks with scale 1, whose one run has positions stamped 0, 2 ms and 12 ms with `phase` 0, 1 and 2. `mean of (fraction holds(c.phase = 1) over [0 ms, 5 ms] weighted by cost) <= 0.25` reads the window of the positions stamped 0 and 2 ms: the first weighs 1 (`send`) with `phase = 1` false, the second weighs 3 (`reply`, which lands at 12 ms, past the window) with it true, so the run's value and the mean are `3/(1 + 3) = 3/4`, and the item settles `refuted`, `exact-value{3/4}`. `over [0 ms, 1 ms]` reads the first position only, `0/1 = 0`, and settles `proved`, `exact-value{0}`. With `reply`'s delay `3 ms` the third position, stamped 5 ms, is in the window and weighs 0, being left by the terminal stutter step, so the value is `3/(1 + 3 + 0) = 3/4` and the item settles `refuted`. Each verdict carries an FR-725 `time-window-measure` certificate with that initial value, which a checker run without the provider accepts. This criterion states the `under W` reading with every delay given; the same forms under every scheduler are FR-421-AC-18's, and under `W` with a free delay they are required by the Description as well and are tracked in QSL-3683 ("Time-window measures"). | Test (TC-374) |
| FR-421-AC-16 | On FR-421-AC-15's `Send` (`reply` at 12 ms), under the same workload, `probability >= 0.5 [steps from holds(c.phase = 0) until holds(c.phase = 2) within 12 ms <= 2]` reads the window of every position stamped at most 12 ms, the window being closed at 12 ms and the idle tail beginning there: the positions stamped 0, 2 ms and 12 ms. `a` is the first and `b` the third, the steps into the second and third count 2, and `2 <= 2` holds on the one run, so the probability is 1 and the item settles `proved`, `exact-value{1}`. `probability >= 0.5 [accumulate cost from holds(c.phase = 0) until holds(c.phase = 2) within 12 ms <= 4]` sums `1 + 3 = 4 <= 4` and settles `proved`, `exact-value{1}`. Each verdict carries an FR-725 `time-window-measure` certificate that a checker run without the provider accepts. The scope is FR-421-AC-15's; the remainder is tracked in QSL-3683. | Test (TC-374) |
| FR-421-AC-17 | On the same `Send`, `probability >= 0.5 [steps from holds(c.phase = 1) until holds(c.phase = 2) within 11 ms <= 5]` and `probability >= 0.5 [accumulate cost from holds(c.phase = 1) until holds(c.phase = 2) within 11 ms <= 5]` read the window from the activating position, position 0: the positions stamped 0 and 2 ms. `a` is the second position and `B` holds at no position of the window, the third being stamped 12 ms, past 11 ms, so each measure is censored and exceeds 5; the probability is 0 and each item settles `refuted`, `exact-value{0}`, by a one-path set of probability 1 that replays. A window started where `A` holds, at 2 ms, would reach 13 ms and take in the third position, giving 1 step, cost 3 and probability 1; this criterion fails that reading. The scope is FR-421-AC-15's; the remainder is tracked in QSL-3683. | Test (TC-374) |
| FR-421-AC-18 | On FR-421-AC-15's `Send` (`reply` at 12 ms) with the same rewards, under every scheduler: each race state has one drawn outcome with one winner and the state stamped 12 ms is quiescent, so each item's minimum and maximum are the workload's value. `mean of (fraction holds(c.phase = 1) over [0 ms, 5 ms] weighted by cost) <= 0.25` settles `refuted`, `exact-value{3/4}`, its maximum, with an FR-413 subsystem certificate on the chain the witness scheduler induces; `probability >= 0.5 [steps from holds(c.phase = 0) until holds(c.phase = 2) within 12 ms <= 2]` and `probability >= 0.5 [accumulate cost from holds(c.phase = 0) until holds(c.phase = 2) within 12 ms <= 4]` settle `proved`, `exact-value{1}`, their minimum, each with an FR-725 `time-window-measure` certificate whose `optimization` is `minimum`; a checker run without the provider accepts each certificate, and no item settles `unsupported`. | Test (TC-374) |
| FR-421-AC-19 | On TC-374 DG-19's single-root `Stop` model under its all-given workload, the conditioned long-run minimum is `1/2` and maximum is 1: a `>= rational(3, 4)` bound refutes at `1/2`, and a `<= rational(3, 4)` bound refutes at 1, with `workload-minimum` and `workload-maximum` `optimum` evidence respectively. An independent checker retains the activation action and accepts optional Reset only from the independently proved Waiting physical lock, with properness and original-root coverage. The initial-Waiting control is numeric 0, never vacuous; the initially active lock control is also 0. The variant with no Waiting physical lock has no stopping choice, reads `ratio` on the resolved chain and has value `1/2`. | Test |

## Dependencies

- [FR-411](../analysis/FR-411-settle-probabilistic-claims-exactly.md) supplies
  the exact methods, verdicts and evidence.
- [FR-415](FR-415-declare-clocks-and-timed-models.md) and
  [FR-420](../analysis/FR-420-sample-stochastic-timed-models.md) supply the
  timed model and delays.
- [FR-416](FR-416-evaluate-timed-temporal-claims.md) supplies the timed
  profile.
- [FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)
  supplies the checked probabilistic claim declaration identity and occurrence
  through `checked_term_data.probabilistic_claims` (FR-322-AC-297).

## References

- FSL ADR-038 (route admission table); FSL ADR-028 TA-1, TA-1a, TA-2 to TA-7,
  RU-6; FSL ADR-026 SS-7.
- Owner ruling recorded on QSL-371: a workload that gives delays makes the
  timed subject a Markov chain, exact on the exact engine, and leftover delay
  nondeterminism is a minimum or maximum.
- M. Kwiatkowska, G. Norman, D. Parker and J. Sproston, "Performance analysis
  of probabilistic timed automata using digital clocks", 2006.
- Ticket: STD-139 (paired with QSL-373); STD-137 (paired with QSL-371).
- QSL-3324 (draco:QSL:arch ruling of 2026-11-25): FR-416's pointwise meaning
  governs the monitor; the earlier "one deadline clock per interval operator
  occurrence" could not hold it and is withdrawn. Second ruling (route):
  every bounded-window form other than a deadline event (or its complement)
  over state predicates is read through clock regions.
- QSL-3672 (draco:QSL:arch rulings of 2026-11-28): a time-lock before `A`
  holds leaves a measure not activated, and one after it censors the measure;
  a complete window of total weight 0 is undefined (FR-407 "Fraction"). QSL-3683 tracks the
  time-window measures outside `under W` with every delay given, and the timed
  undefined path.
