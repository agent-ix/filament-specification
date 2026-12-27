---
id: FR-420
title: "Interpret and sample stochastic timed models"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-640
    type: references
  - target: ix://agent-ix/filament-specification/FR-405
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-406
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-408
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-415
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-181
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-416
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-407
    type: references
---

# FR-420: Interpret and sample stochastic timed models

## Description

When a probabilistic claim over a timed subject names a workload, the
provider SHALL draw each declared delay from its distribution, with each undeclared
delay left to the scheduler.

## Inputs

A `time dense` timed subject ([FR-415](../temporal/FR-415-declare-clocks-and-timed-models.md))
with its operations' `delay` declarations ([FR-405](FR-405-declare-probabilistic-models.md)),
or, for sampling only, a `time tick` subject ("Tick subjects");
a workload; a probabilistic claim ([FR-407](FR-407-state-probabilistic-claims.md));
for statistical evidence, the request's grid exponent `q`, `max_sample_steps`
and `StatisticalLimits`.

## Outputs

The measure on timed behaviours under the workload, statistical results
([FR-408](FR-408-settle-probabilistic-claims-statistically.md)) whose samples
are timed behaviours, an `incomplete` limit or `idle-tail-undecided` stop, or an
`unsupported` result with cause `not-stochastic`.

## Behavior

### Delay distributions

A `delay` declaration is carried in the checked package as a
`delay_distribution` node ([FR-640](../../objects/interfaces/FR-640-carry-probabilistic-model-declarations-in-the-checked-package.md)),
and the provider reads the family and its parameters from that node.

An operation's `delay M::o ~ D;` declaration gives one of these families, every
parameter an exact rational and every delay a time quantity converted exactly
to the model's unit (FR-142):

- `uniform` — uniform over the identity's window;
- `uniform[a, b]` — uniform over the delays in `[a, b]`, conditioned on the
  window;
- `exponential(λ)` — rate `λ`, a positive exact rational per time unit,
  conditioned on the window;
- `discrete { d1: w1, …, dn: wn }` — finitely many distinct non-negative
  delays with positive exact rational weights, conditioned on the window.

Uniform over a set is uniform in length; over a set of zero length it is
uniform over its finitely many points. The delay of an operation with a
`delay` declaration is **given**; the delay of an operation with no `delay` declaration
is **free**: it is nondeterministic, and no distribution is implied for it.

### Windows

At a timed state `(s, v)`, the **window** of a scheduled identity is the set
of delays `d` for which `(s, v + d)` is reached by an admissible delay and the
identity's data precondition and guard hold there. A window is a finite union
of intervals with exact rational ends, open or closed. An identity with an
empty window, or whose given distribution has zero mass in its window, does
not race.

### The race

Under a workload, at each timed state every racing identity with a given
delay draws its delay from its distribution conditioned on its window. The
scheduler then chooses, after those draws, a delay in the window of each
racing identity with a free delay. The smallest delay wins: the model delays
by it and takes the winning identity with its random arguments drawn
(FR-406). When several identities tie at the smallest delay, the workload
orders them without replacement by the original identity shares defined below;
the model delays once and takes them in that order at the same instant,
each only when it is still enabled at its turn.
Every identity redraws at the new state. With every racing delay given, the
timed subject under the workload is a Markov chain over timed states; free
delays make it a Markov decision process, and a bound compares the minimum
(for `>= θ`) or the maximum (for `<= θ`) over the free delays' choices.

A timed state where an identity with an unbounded window has `uniform` has no
defined race and settles `unsupported`, `not-stochastic{state, identity}`,
`identity` the identity at fault, the first in the sampler's canonical identity
order where several are. A state where no identity races and delay is bounded
is a time-lock, whether every window is empty or some window is non-empty and
holds no mass of its given distribution; it names no identity and is settled as
"Sampling timed runs" states. A quiescent state where no identity races takes
the idle tail (FR-161).

### Original identity shares in a tie

For the same-instant tie, the provider SHALL retain
[ADR-024 PM-2](ix://agent-ix/filament-spec-language/ADR-024)'s original
Ready population: at the race's source state `s`, let `N_o = |E_o(s)|` be
the number of enabled scheduled identities of operation `o` as defined in
[FR-406](FR-406-interpret-probabilistic-models.md). These denominators are
immutable throughout this tie, including identities not due at the minimum.
At each pick, the eligible set consists only of original minimum-delay tied
identities not yet picked that are enabled in the evolving state.

While an eligible identity has positive operation weight, the provider SHALL
choose only among such identities, in proportion to their shares `w(o)/N_o`.
When none has positive operation weight, the provider SHALL choose among the
eligible zero-weight identities in proportion to `1/N_o`: zero counts as
weight one for this fallback, against the same original denominators.
The provider SHALL normalize these shares over the eligible set for that
pick, without redistributing a picked or disabled identity's share to its
operation's remaining identities. A positive-weight identity outside the
minimum-delay tie does not suppress its zero fallback.

The provider SHALL recheck eligibility after each firing. A disabled identity
is ineligible while disabled; if it becomes enabled again before the tie ends
and has not been picked, it retains its original share and operation weight.
Thus an eligible positive identity again excludes zero-weight identities even
after an earlier fallback pick. A picked identity never returns to the tie.
When no unpicked original tied identity is enabled, the tie ends and the next
race draws afresh; no later identity is added to this original tie.

For example, original Ready contains `A0`, `A1` of operation `A` and `B0` of
operation `B`, all due at the same minimum, with both operation weights 0.
Then `N_A = 2`, `N_B = 1`, and fallback shares are `1/2`, `1/2`, `1`.
The initial probabilities are `1/4`, `1/4`, `1/2`. After `A0` fires and
`A1`, `B0` remain enabled, their probabilities are `1/3`, `2/3`, not
`1/2`, `1/2`. If every identity remains enabled until picked, `B0` is last
with probability `2 * (1/4) * (1/3) = 1/6`, not `1/4`. This is exactly
the same tie law as weight one on both operations, as
[FR-406-AC-7](FR-406-interpret-probabilistic-models.md#acceptance-criteria)
requires; [TC-2118](../../test-cases/TC-2118-zero-weight-original-ready-tie-shares.md)
checks both discriminators.

### Events and measures in time

Under the timed profile, an event is a bounded-window formula decided by the
positions with time stamp up to its time horizon; an `elapsed` measure is a
time-stamp difference (FR-407), and `weighted by delay` weights each position
by the delay of the step that leaves it, clipped to the window as FR-407
states (a leaving step that crosses the horizon `h`, and an idle tail, give
`h − stamp`), so a long-run fraction is the fraction of time a predicate holds.

### Sampling timed runs

Statistical evidence requires every racing identity's delay to be given; a
free delay that races settles the item `unsupported`, `not-stochastic`, at the
first state where it races. A sample repeats the race from the initial state.
Each delay draw and each tie-break is one more choice of FR-408's step, with
its own choice index in the sampler preimage. A `discrete` draw selects by
exact integer weights. A `uniform`, `uniform[a, b]` or `exponential` draw
takes a uniform value `u` on the grid of `2^-q` from the generator and returns
the conditioned inverse distribution function at `u`, computed as "Delay from the grid value" below states with FR-408's
rational bounds, so every sampled delay is an exact rational; only an `exponential` delay is rounded up to the grid. A sampled delay is always one the
window includes. Where the quantile lands on an end the window excludes, or
beyond it, the delay is `2^-(q+1)` of the window interval's length inside that
end (for an unbounded interval, of the mean `1/λ` of an `exponential(λ)`), and an
included end is kept. A window part of a single point has no mass under a
continuous law, so a law races on the rest of the window. A law with no mass in its window does not race, except that `uniform` over a window made only of points, and `uniform[a, a]`, are uniform over those points (see "Delay from the grid value").
A sampled delay is the declared distribution quantised to that grid; the
`measured` result is a measurement of the quantised model, and its basis
records `q`. No universal `2^-q` bound is claimed for the difference between
the quantised and original distribution functions; rounding an exponential
delay as well as quantising its uniform input can exceed that bound. A
sample ends when its next position's time stamp passes the end of the event's
or measure's window, or at an idle tail. The window ends its time horizon after
the stamp of the activating position, and for `elapsed` after the stamp of the
first position where `A` holds (FR-407 "Elapsed"); before the position it is
measured from, no horizon ends the sample. Under `weighted by R` the step that
leaves a window position is drawn for its reward even when it lands after the
window's end, and adds no position. A sample that reaches a time-locked state
before its horizon ends there and is read over the positions it has, as
[FR-416](../temporal/FR-416-evaluate-timed-temporal-claims.md) "How claims read
a time-lock" states: an event not yet met is not met, an `always` that those
positions satisfy holds, and an `accumulate`, `steps` or `elapsed` measure
not yet completed is censored once activated and not activated where `A`
holds at none of those positions. A `fraction` or long-run fraction
reads such a run by FR-407 "Fraction" and as the exact route does
([FR-421](../temporal/FR-421-check-probabilistic-timed-claims-exactly.md)
"Time divergence"): the run counts 0 in the sample, for a fraction over a time
horizon where the time-lock is reached before its window completes, so a
sampler and the exact route agree on a model with a reachable time-lock. A
`weighted by R` fraction whose complete window weighs 0 in total has no value
(FR-407 "Fraction"): the sample evaluates undefined, a division by zero, and
the item settles as FR-408 "Undefined evaluation" states. A sample of a long-run
fraction that reaches a time-lock contributes 0 to the numerator and the
denominator of its cycle limit, and no `fraction` or long-run fraction item
settles `unsupported` on account of a time-lock. The time-lock-freedom item
([FR-417](../temporal/FR-417-settle-time-lock-freedom.md)) reports the
time-lock. A sample that takes more steps
than `max_sample_steps` before passing its horizon stops the run with
`incomplete`, `limit-reached` naming `max_sample_steps`, its value and the
request setting that raises it. `q`, `max_sample_steps` and the
`StatisticalLimits` members are request settings with published defaults;
the default of `max_sample_steps` is `2^24`.

### Tick subjects

Under `time tick O period p` no operation has a `delay` declaration (FR-405)
and every delay is 0
([FR-181](../runtime/FR-181-simulate-finite-executions.md)), so there is no
delay to draw, no delay is free and no race is run. A sample takes FR-408's
step, one scheduler draw and then the random parameters, and each position is
stamped `p` times the number of `O` steps up to it. A terminal state is
followed by stutter positions `p` apart.

### Windows on an idle tail

A sample reads the positions of its window (FR-407 "Time windows" and
"Elapsed"), a timed formula as well as a measure. Under `time tick` an idle
tail's stutter positions are fixed, and the sample reads each one stamped
within the window.

Under `time dense`, where a sample reaches an idle tail before its window ends,
every finite choice of strictly increasing stutter stamps after the idle tail's
first position and up to the window's end, the empty choice (`m = 0`) included,
is an admitted completion (FR-416 "Idle tail"). Where the idle tail's first position is stamped at
the window's end, the empty choice is the only one. A sample that reaches an
idle tail before its window has started, with predicates and a `when` guard
over the discrete state only, never starts it: it is not activated. A `when`
guard, or an `elapsed` measure's `A`, that reads a clock can start the window
at a stutter position; each completion then runs to the end of the window it
starts, and one that starts none is not activated. The sample's **reading** is
the value of a mean of a fraction, and for every other form whether the sample
is counted, whether its event holds and, for a quantile, its measure's value. A
sample whose reading is the same on every completion SHALL be settled with that
reading. Otherwise, except as "Undecided completions" admits, the provider
SHALL stop the run at the first such sample in trace-index order and settle the
item `unsupported`, `not-stochastic` with the idle-tail payload below. The
provider SHALL decide this over every completion, never over a chosen set of
values of `m` or of stamps.

Where the idle tail begins within the window and before its end, and every
predicate and `when` guard of the form reads the discrete state only:

- **Unweighted fraction.** Let `n` be the number of window positions up to and
  including the idle tail's first position (`n >= 1`), `k` the number of them
  where `P` holds, and `L` equal to 1 where `P` holds in the idle state and 0
  where it does not. With `m` stutter positions the value is
  `(k + m·L)/(n + m)`, which is monotone in `m` from `k/n` towards `L`. The
  value is the same for every `m` exactly when `k/n = L`. A comparison of it
  with a threshold `c`, `0 < c < 1`, has the same truth for every `m` exactly
  when it has the same truth at `k/n` and at `L`.
- **Weighted fraction.** The terminal stutter step has reward 0, so a
  `weighted by R` value is the same on every completion; `weighted by delay`
  gives the idle tail, where `P` is constant, the rest of the window (FR-407),
  the same on every completion.
- **`accumulate`, `steps` and `elapsed`** have the same value on every
  completion: a predicate that holds at no position up to the idle tail's first
  holds at no stutter position, so the positions `a` and `b` do not depend on
  `m`, and a measure activated with no `b` is censored on every completion.

Otherwise the completions are read as follows.

- **A timed formula** is read over the region abstraction of the stutter stamps
  with the claim's monitor, as
  [FR-421](../temporal/FR-421-check-probabilistic-timed-claims-exactly.md)
  "Admitted forms" reads it, from the sampled prefix. No delay is drawn on an
  idle tail, so every completion is found by reachability.
- **A `fraction`, `accumulate`, `steps` or `elapsed` measure whose predicate or
  `when` guard reads a clock** is read over every completion in the same way:
  the clock bounds of its predicates and guard cut the tail's stamps into
  finitely many intervals on each of which their truth is constant. A
  `weighted by R` fraction whose window starts before the idle tail and whose
  `when` guard reads no clock is the same on every completion, as above.

**Undecided completions.** The rule above is the criterion. A provider that
cannot decide a timed formula, or a form whose predicate or `when` guard reads a
clock, over every completion of a `time dense` idle tail MAY instead stop the
run at that sample and settle the item `incomplete`,
`idle-tail-undecided{state, reason}`: `state` the canonical timed state at the
idle tail's first position, and `reason` `clock-predicate` where a predicate or
`when` guard of the form reads a clock and `timed-formula` otherwise. A
decision that reaches a request limit stops `incomplete`, `limit-reached`
naming that limit, its value and the setting that raises it. Neither stop
settles a reading, a verdict or `unsupported`, and neither satisfies a criterion
that states one. The three forms of the first list above are always decided. A
release whose provider takes the `idle-tail-undecided` stop names it in its
release notes (QSL-3447).

The **idle-tail payload** of `not-stochastic` is `state`, the canonical timed
state at the idle tail's first position, and `idle_tail`, JSON `true`. No
identity races there, so the payload has no `identity` member; `idle_tail`
stands in its place
([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)).

Exact evidence is not affected: the stutter stamps are the scheduler's choice
there, and a bound is read on the minimum or maximum over them
([FR-421](../temporal/FR-421-check-probabilistic-timed-claims-exactly.md)).

### Delay from the grid value

Let the window's non-empty ranges, clipped to the law's support for
`uniform[a, b]`, be the disjoint intervals `I1 < I2 < …` in increasing order,
and `u` the grid value. A part of the window that is a single point has no
mass under a continuous law; `uniform` and `uniform[a, b]` over a window made
only of points are uniform over those points, chosen by FR-188's weighted choice with equal weights over the points in increasing order, and `exponential` over such a
window does not race. The raw delay is:

- `uniform`, `uniform[a, b]`: with `L` the total length of the intervals, the
  point at distance `u · L` along them in increasing order.
- `exponential(λ)`: let `t0` be the lower end of the first interval of positive
  length and `S(t)` the lower bound of `e^-(λ(t − t0))` from FR-408 (the lower
  end of the `e^-x` bounds). Each interval from `a` to `b` has mass
  `S(a) − S(b)`, with `S(b) = 0` when `b` is unbounded. Take `r = u · M` for the
  total mass `M`, walk the intervals in order subtracting each mass that is
  below `r` (the last interval is never skipped), and let `s = S(a) − r`
  inside the interval reached. If `s <= 0` the raw delay is that interval's
  upper end. Otherwise `s` is rounded down to 96 significant bits, except when
  the window is one unbounded interval, where `s = 1 − u` is exact; the raw
  delay is `t0 + ln_up(1/s) / λ`, with `ln_up` the upper bound of FR-408's
  logarithm bounds.

The sampled delay is the raw delay moved inside the interval as the excluded
end rule below states. The re-derivation of a recorded delay (FR-410) applies
this derivation rule exactly, in the record checker's own code and without
running the sampler's step or race procedure, so two readers agree on the
rational.

The grid `2^-q` applies to the draw value `u`, not to delays. A `uniform` or
`uniform[a, b]` delay is the exact point at length `u · L`, moved inside the
window by the excluded-end rule, and is never rounded to the grid. An
`exponential(λ)` delay is first moved inside the window by the excluded-end
rule and then rounded up to a multiple of `2^-q` of the model's unit. If the
rounded delay is outside the window interval it was drawn in, the delay is the
largest multiple of `2^-q` inside that interval; if the interval holds no such
multiple the sample ends as an undecided successor, so the item's `measured`
decision is `undecided` with cause `undecided-successor` (FR-331). This one rule
applies to every exponential sample.

### Regeneration and witnesses

The regenerative method cuts a timed run at each return to the initial
discrete state with every clock 0. A sampled witness over a timed subject
carries each step's delay, its draws (every racing identity's delay, the
losers included), its rewards and the run end, as FR-410 "Sampled witness"
states, and replays by FR-181 timed replay plus the draw
recomputation of FR-410, which recomputes each delay from the seed, trace
index, step, choice index and `q`.

**The timed regeneration point.** A timed run regenerates at a position whose
**regeneration key** equals the initial one. The key is the pair of the
discrete state key and the clock-state key: the exact rational value of every
clock, with the delay already drawn for each racing identity that is still
pending (FR-196's pending schedule and draw). The initial key is the initial
discrete state with every clock 0 and no pending draw, so a return to the
initial discrete state with any clock above 0, or with a draw still pending,
is not a regeneration point and does not cut the run. After a regeneration
point the future depends only on the key, because each racing identity's
delay is drawn afresh when it becomes enabled, so the cycles between
successive regeneration points are independent and identically distributed.
A clock that no step resets keeps the key from recurring, and a run that
reaches no regeneration point within `max_cycle_steps` steps stops with
`incomplete`, `limit-reached` naming `max_cycle_steps` (FR-408).

**Recurrence over the step support.** Before using the regenerative cycle
estimator for nonterminal behaviours, the provider SHALL establish that the
initial regeneration key is recurrent over the whole support of the request's
workload or timed race: every nonterminal state key reachable from the initial
key by a positive-probability step SHALL have a positive-probability path back
to the initial key. Checking only the sampled path does not establish
recurrence. Terminal behaviours retain the terminal-limit scoring below and
do not require a return to the initial key. Each distinct state visited by the
recurrence walk counts against storage and against `max_cycle_steps`; if the
walk reaches more than `max_cycle_steps` states before recurrence is
established, the run stops without a `measured` result as `incomplete`,
`limit-reached` naming `max_cycle_steps`. An undecided successor also prevents
recurrence from being established and keeps its `undecided-successor` outcome.
If the walk establishes that a reachable nonterminal state has no
positive-probability path back to the initial key, the provider stops without
a `measured` result or statistical decision as `incomplete`, `limit-reached`
naming `max_cycle_steps`. The provider SHALL stop without a `measured` result
or statistical decision as `incomplete`, `limit-reached` naming
`max_cycle_steps`, when recurrence cannot be established because a free delay
races, a continuous delay law runs on a model with clocks or a bounded time
window, or a race tie has more than four tied steps. An undecided successor
retains its `undecided-successor` outcome.

**Delay-weighted cycles.** For `long_run_fraction holds(P) weighted by delay`
(FR-407), cycle `k` contributes `Y_k`, the sum of the delays, clipped to the
cycle, of the positions where `P` holds, and `L_k`, the cycle's total delay,
each an exact rational from the sampled delays, so `Y_k / L_k` is the fraction
of the cycle's time spent in `P`. The estimate and its interval are those of
FR-408's regenerative method with these `Y_k` and `L_k`. A behaviour that reaches
a terminal state ends in an idle tail whose weight is unbounded, so its
long-run fraction is the limit `1` when `P` holds at the terminal position and
`0` otherwise, never a finite `Y_k / L_k`. When any sampled behaviour
terminates, the sampler draws independent behaviours from `s0`, each giving one
value `v_j` in `[0, 1]`: the terminal limit for a behaviour that terminates,
and its own ratio `Σ Y_k / Σ L_k` for a behaviour that completes at least
`min_cycles` cycles without terminating. The estimate is the mean of the
`v_j` and its interval is FR-408's fixed-sample interval `[v̄ − ι, v̄ + ι]` with its sample count
`N`, which FR-408 states also decides a mean of values in `[0, 1]`, not the Chow–Robbins half-width; only when no sampled
behaviour terminates does FR-408's single-behaviour regenerative estimate
apply unchanged. A cycle of total delay 0 (a run of zero-delay steps
that returns to the initial key) contributes `Y_k = L_k = 0` and does not
enter the denominator; a run whose every cycle has total delay 0 takes the
unweighted fraction `Σ [P] / Σ 1` over positions, the same limit FR-411
uses for a zero-weight component. The witness of a sampled run lists each
cycle's regeneration positions and delays and replays by FR-181 timed replay
and FR-410's draw recomputation.

### Every-behaviour claims

Non-probabilistic claims over a stochastic timed model read it as a timed
model and ignore distributions.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-420-AC-1 | On the `RareLate` vector, `reply` with `delay Call::reply ~ discrete { 1 ms: 90, 3 ms: 10 };` ties with `timeout` at 3 ms with probability `1/10`, the workload orders the tie evenly, and the event's exact probability is `1/20`. | Test (TC-374) |
| FR-420-AC-2 | Every sampled delay is an exact rational from the `2^-q` grid's conditioned inverse distribution function, `q` is recorded in the basis, and each sample replays with its delays. | Test (TC-374) |
| FR-420-AC-3 | A racing identity of an operation with no `delay` declaration settles a statistical item `unsupported`, `not-stochastic`; under exact evidence its delay is a scheduler choice and the bound compares the minimum or maximum. | Test (TC-374) |
| FR-420-AC-4 | An identity with an unbounded window and `uniform` settles `unsupported`, `not-stochastic{state, identity}`. A state with bounded delay and no racing identity, though an identity has a non-empty window, is a time-lock where the sample ends: on `Retx` under a workload with `delay Msg::send ~ discrete { 5 ms: 1 }` (TC-374 ST-04), `probability <= 0.5 [eventually[0 ms, 4 ms] holds(m.delivered)]` has estimate 0 and settles `measured: accepted`. | Test (TC-374) |
| FR-420-AC-5 | A sample exceeding `max_sample_steps` stops the run with `incomplete`, `limit-reached` naming `max_sample_steps`, its value and how to raise it; an omitted `max_sample_steps` is `2^24`. | Test (TC-374) |
| FR-420-AC-6 | With `reply` under `delay Call::reply ~ uniform;` the event's probability is 0, the statistical item settles `measured: accepted`, and the every-behaviour claim `NoLateReply` settles `refuted`. | Test (TC-374) |
| FR-420-AC-7 | A sample that reaches a state with no admissible positive delay and no enabled transition identity before its horizon ends there: on the TC-374 `Lock` model, `probability <= 0.5 [eventually[0 ms, 2 ms] holds(c.phase = B)]` has estimate 1 and settles `measured: rejected`, and `mean of (fraction holds(c.phase = B) over [0 ms, 2 ms]) <= 0.5` counts the locked run as 0, as does the exact route, so the estimate is 0 and it settles `measured: accepted` (FR-420-AC-19). | Test (TC-374) |
| FR-420-AC-8 | Under a workload with weight 0 on `Call::retry` and weight 1 on `Call::reply`, when both tie at the smallest delay and remain enabled, `reply` is taken first and `retry` second; when two weight-0 operations each have one original Ready identity tying with no eligible positive-weight identity, each order has probability `1/2`. For original Ready `A0`, `A1`, `B0` with operation weights `A = B = 0`, the worked case and [TC-2118](../../test-cases/TC-2118-zero-weight-original-ready-tie-shares.md) give `A1 = 1/3`, `B0 = 2/3` after `A0`, and `B0` last with probability `1/6` when all remain enabled. Positive-weight identities outside the minimum do not suppress fallback; exhaustion, disabling and re-enabling within the original tie preserve its original denominators and rechecked positive-first eligibility. The model's `delay` declarations are read from its `delay_distribution` nodes. | Test |
| FR-420-AC-9 | A timed model with two states `Up` and `Down`, `Up` lasting `delay ~ discrete { 1 ms: 1 }` and `Down` `discrete { 3 ms: 1 }`, each step resetting the one clock, has `long_run_fraction holds(phase = Up) weighted by delay` equal to `1/4`: every cycle has `Y_k = 1` and `L_k = 4`, the estimate is `1/4` with a zero-variance cycle sample and a positive half-width, `>= 1/5` settles `measured: accepted` and `>= 1/3` `measured: rejected`, and each sampled run replays with its delays; the unweighted fraction of the same model is `1/2`. | Test (TC-374) |
| FR-420-AC-10 | A return to the initial discrete state with a clock above 0 is not a regeneration point. Over `Loop` (state `A` initial with `x = 0`; `A` to `B` after `delay ~ discrete { 1 ms: 1 }`, no reset; `B` to `A` with weight 1 after 1 ms with no reset, or to `Z` with weight 1, `Z` to `A` after 1 ms resetting `x`), the return `B` to `A` has `x = 2 ms` and cuts no cycle, and every cut is a return `Z` to `A` where `x = 0` and no draw is pending; a variant of `Loop` in which no step resets `x` never reaches the initial key and settles `incomplete`, `limit-reached` naming `max_cycle_steps`, its value and the request setting. | Test (TC-374) |
| FR-420-AC-11 | A model whose initial state moves with weight 1 to a terminal state where `P` holds and with weight 1 to a terminal state where `P` does not settles a delay-weighted long-run fraction `>= 1/4` with estimate the mean of the run limits `1` and `0` (value `1/2`), an interval from FR-408's fixed-sample `N` and `ι`, and `measured: accepted`; the same model's `>= 3/4` settles `measured: rejected`. A cycle of total delay 0 contributes nothing to the denominator, and a run that is not time-locked and whose every cycle has total delay 0 takes the unweighted fraction; a run that reaches a time-locked state counts 0 in numerator and denominator, and `0/0` is not taken as the unweighted fraction, so the locked rule wins over that fall-back (FR-420-AC-19). | Test (TC-374) |
| FR-420-AC-12 | On `Send` (TC-374), `send` at 2 ms and `reply` 10 ms later, `mean of (fraction holds(phase = 1) over [0, 5 ms]) <= 0.25` reads the positions stamped 0 and 2 ms: every sample's value is `1/2`, the estimate is `1/2` and the item settles `measured: rejected`. With `reward cost` 1 on `send` and 3 on `reply`, the `weighted by cost` form reads the reward of `reply`, which lands at 12 ms, and the estimate is `3/4`. | Test (TC-374) |
| FR-420-AC-13 | On `Tick` (TC-374), `time tick` with period 2 ms, `mean of (fraction holds(phase = 1) over [0, 5 ms]) <= 0.25` reads the positions stamped 0, 0, 2 and 4 ms: the estimate is `3/4` and the item settles `measured: rejected`. `probability >= 0.5 [eventually[3 ms, 5 ms] holds(phase = 1)]` has estimate 1 and settles `measured: accepted`, and with the interval `[3 ms, 3 ms]` has estimate 0 and settles `measured: rejected`. No item settles `not-stochastic`. | Test (TC-374) |
| FR-420-AC-14 | On `Idle` (TC-374), `send` at 2 ms and then an idle tail, each of these is the same on every completion and is decided: `probability >= 0.5 [fraction holds(phase = 1) over [0, 5 ms] >= rational(2, 5)]` (estimate 1: `1/2` and the limit 1 are both at least `2/5`); the same with `<= rational(2, 5)` (estimate 0: neither `1/2` nor 1 is at most `2/5`); `mean of (fraction holds(phase = 0 or phase = 1) over [0, 5 ms]) <= 0.25` (value 1, `k/n = L = 1`, rejected); `mean of (fraction holds(phase = 2) over [0, 5 ms]) <= 0.25` (value 0, accepted); with `reward cost on send = 1`, `mean of (fraction holds(phase = 1) over [0, 5 ms] weighted by cost) <= 0.25` (value 0, accepted); `probability >= 0.5 [steps from holds(phase = 0) until holds(phase = 1) within 5 ms >= 2]` (steps 1, estimate 0); `probability >= 0.5 [steps from holds(phase = 0) until holds(phase = 2) within 5 ms <= 3]` (censored, estimate 0); `probability >= 0.5 [eventually[3 ms, 5 ms] holds(phase = 0)]` (estimate 0); and `probability >= 0.5 [always[3 ms, 5 ms] holds(phase = 1)]` (estimate 1). | Test (TC-374) |
| FR-420-AC-15 | On `Idle` (TC-374), each of these settles `unsupported`, `not-stochastic` with `state` the timed state just after `send`, `idle_tail` true and no `identity`: `mean of (fraction holds(phase = 1) over [0, 5 ms]) <= 0.25` (values `(1 + m)/(2 + m)`); `probability >= 0.5 [fraction holds(phase = 1) over [0, 5 ms] <= rational(3, 5)]` (true at `m = 0`, false for large `m`); and `probability >= 0.5 [eventually[3 ms, 5 ms] holds(phase = 1)]` (false with no stutter, true with one at 4 ms). On the variant whose `send` is at 5 ms the first claim's value is `1/2` and it settles `measured: rejected`. | Test (TC-374) |
| FR-420-AC-16 | A sampled delay is never one the window excludes. For the window `(2 ms, 4 ms]` and `uniform`, the draw at `u = 0` is `2 ms + (2 ms) / 2^(q+1)`: `3 ms` at `q = 0` and `9/4 ms` at `q = 2`; for the window `[2 ms, 4 ms]` it is `2 ms` at every `q`. | Test (FSL `fsl-eval` sampler unit tests; no TC vector) |
| FR-420-AC-17 | An `exponential(2)` delay over the window `(2 ms, ∞)` at `u = 0` and `q = 0`: the raw delay `2 ms` is excluded, so the excluded-end rule gives `2 ms + (1/2 ms) / 2 = 9/4 ms`, which rounds up to the multiple of `2^0 ms`, `3 ms`, inside the window, and `3 ms` is the delay. A `uniform` delay is never rounded to the grid: over `(2 ms, 4 ms]` at `q = 0` it is `3 ms`, and over `(2 ms, 5/2 ms]` at `q = 0` it is `2 ms + (1/2 ms)/2 = 9/4 ms`. | Test (FSL `fsl-eval` sampler unit tests; no TC vector) |
| FR-420-AC-18 | An `exponential` delay over an interval that holds no multiple of `2^-q` ms (`[1/2 ms, 3/4 ms]` at `q = 0`: the raw delay `1/2 ms` rounds up to `1 ms`, outside the interval, and no multiple lies inside) ends the sample as an undecided successor, so the item's `measured` decision is `undecided` with cause `undecided-successor`; over `(1 ms, 9/4 ms]` for `exponential(1)` at `q = 1` (grid `1/2 ms`) and `u = 1 − 2^-20`, the raw delay lies in `(2 ms, 9/4 ms)`, rounds up to `5/2 ms`, outside the interval, so the delay is the largest multiple of `1/2 ms` inside it, `2 ms`. | Test (FSL `fsl-eval` sampler unit tests; no TC vector) |
| FR-420-AC-19 | A sample of a `fraction` or long-run fraction that reaches a time-locked state before its horizon counts 0, the value the exact route gives (FR-421-AC-14), and keeps no `time-locked-sample` result: on the TC-374 `Lock` model, `mean of (fraction holds(c.phase = B) over [0 ms, 2 ms]) <= 0.5` has estimate 0 and settles `measured: accepted`, and the long-run fraction of the same model, weighted by delay or unweighted, is 0; a locked run counts 0 in numerator and denominator and `0/0` is not taken as the unweighted fraction, so this wins over the all-zero-delay fall-back of FR-420-AC-11, which applies only to runs that are not time-locked; the sampled and the exact value agree. | Test (TC-374) |
| FR-420-AC-20 | On `Wake` (TC-374), whose idle tail begins at the position stamped 1 ms (`phase = 1`, `x = 1 ms`, `x` never reset), each of these claims, whose predicate reads a clock, has a reading that differs between completions and settles at trace 0 either `unsupported`, `not-stochastic` with `state` the timed state just after `go`, `idle_tail` true and no `identity`, or `incomplete`, `idle-tail-undecided` with that `state` and `reason` `clock-predicate`, and never a `measured` decision: `quantile 0.5 of (elapsed from holds(c.x >= 2 ms) until holds(c.phase = 0) within 2 ms) <= 1 ms` (conditioned on activation: the empty completion starts no window and is not counted; a completion with a stutter position at 2 ms or later starts the window there, is counted and is censored, exceeding `1 ms`); and `mean of (fraction holds(c.x >= 2 ms) over [0 ms, 4 ms]) <= 0.25` (value 0 with no stutter position, `1/3` with one at 3 ms). | Test (TC-374) |
| FR-420-AC-21 | On `Wake` (TC-374), each of these claims, whose predicate reads a clock, has the same reading on every completion and is decided: `probability >= 0.5 [elapsed from holds(c.x >= 1 ms) until holds(c.phase = 1) within 2 ms <= 1 ms]` (`A` and `B` first hold at the idle tail's first position, so the elapsed time is 0 on every completion: estimate 1, `measured: accepted`); and `mean of (fraction holds(c.x >= 2 ms) over [0 ms, 1 ms]) <= 0.25` (the idle tail begins at the window's end, so the empty choice is the only completion: value 0, estimate 0, `measured: accepted`). | Test (TC-374) |
| FR-420-AC-22 | On `Wake` (TC-374), `probability >= 0.5 [eventually[0 ms, 1 ms] holds(k.phase = 0)]` under `on each (k: M::Call) when (k.x >= 2 ms)`, whose `when` guard reads a clock, is refused at checking `unsupported_construct`/`not-yet-implemented` at the read `k.x`, never `UnknownField`, so no sample is drawn and no `measured` decision is given (FSL FR-254-AC-13). Its idle-tail reading, either typed stop of FR-420-AC-20 at trace 0 and never `measured`, is tracked in QSL-3703. | Test (TC-374) |
| FR-420-AC-23 | A regenerative long-run fraction uses the cycle estimator only after every nonterminal state reachable from the initial key through positive-probability workload or timed-race steps can return to that key; terminal behaviours retain their terminal-limit score. A reachable nonterminal state with no positive-probability return path, a racing free delay, a continuous delay law on a model with clocks or a bounded time window, a race tie of more than four steps, or a recurrence walk that exceeds `max_cycle_steps` distinct states stops `incomplete`, `limit-reached` naming `max_cycle_steps`, with no `measured` result or statistical decision. The recurrence walk charges each visited state to storage. An undecided successor retains its `undecided-successor` outcome. | Test (TC-374) |
| FR-420-AC-24 | For `exponential(10000)` over the unbounded window at `q = 10` and `t = 0.0005` model units, the original delay CDF is `1 − e^-5` (approximately `0.9933`), while the quantised delay CDF is only the grid-zero input mass `1/1024` because every positive grid delay is at least `2^-10`; the difference exceeds `2^-q`. The run measures the quantised model and asserts no universal `2^-q` CDF-error bound. | Test (TC-374) |

## Dependencies

- [FR-405](FR-405-declare-probabilistic-models.md) declares `delay` declarations;
  [FR-406](FR-406-interpret-probabilistic-models.md) supplies the scheduler
  resolution; [FR-408](FR-408-settle-probabilistic-claims-statistically.md)
  supplies the statistical methods.
- [FR-415](../temporal/FR-415-declare-clocks-and-timed-models.md) and
  [FR-181](../runtime/FR-181-simulate-finite-executions.md) supply timed
  moves and replay.

## References

- FSL ADR-026 SD-1 to SD-5, SS-1 to SS-6, OV-8; FSL ADR-028 RU-6, TA-1a.
- Owner rulings: stochastic delays with statistical checking (recorded on
  QSL-373); a workload that gives delays resolves delay choice and leftover
  delay nondeterminism is a minimum or maximum (recorded on QSL-371).
- A. David et al., "Statistical model checking for networks of priced timed
  automata", FORMATS 2011.
- Ticket: STD-139 (paired with QSL-373); STD-137 (paired with QSL-371).
