---
id: FR-408
title: "Settle probabilistic claims with statistical evidence"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-406
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-407
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-181
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-409
    type: references
  - target: ix://agent-ix/filament-specification/FR-410
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-363
    type: references
---

# FR-408: Settle probabilistic claims with statistical evidence

## Description

When a `probabilistic-satisfaction` item names `statistical` evidence, the
provider SHALL sample behaviours of the subject under the claim's workload
with the `filament.simulation.sampler/v1` sampler, decide the claim's event or
measure on each sample, and decide the claim from the counts with the method
the request names, at the claim's own confidence parameters.

## Inputs

An admitted claim ([FR-407](FR-407-state-probabilistic-claims.md)) under a
workload, with its confidence parameters; the request's method, seed,
`min_cycles`, `max_witnesses`, worker count `workers` and `StatisticalLimits`
(FR-331).

## Outputs

A `measured` result ([FR-409](../../objects/protocol/FR-409-measured-decision.md),
[FR-410](../../objects/interfaces/FR-410-statistical-verdict.md)), or an
incomplete or unsupported result with its typed cause, among them `confidence-beyond-precision`.

## Behavior

### Admission

At negotiation, before any sample is drawn, the provider settles the item
`unsupported` with:

- `missing-confidence` when the claim states no confidence parameters;
- `every-scheduler` when the claim's scheduler clause is `under every
  scheduler`, with or without a fairness set;
- `exact-only-form` when the claim's form is an exact-only form (FR-407);
- `confidence-beyond-precision` when a regenerative request's `min(α', β')` has
  no quantile bound, that is, when the lower `Φ` bound at 16 is below
  `1 − min(α', β')` (about `min(α', β') < 10^-57`).

At negotiation the provider also settles `invalid-request` with
`invalid_capability`/`not-statistical` a request that names the sequential
method for a mean of a fraction (see "Sequential method"), or the exact
binomial method for a mean of a fraction or a long-run fraction (see "Exact
binomial method"). No engine runs for that item, and the disposition is its
one terminal accounting record.

While sampling, the provider stops the run and settles the item `unsupported`
with:

- `not-markov` when a drawn step breaks FR-406's Markov condition, at the
  first such step;
- `not-stochastic` over a timed subject when a racing identity's operation
  declares no `delay` declaration, at the first state where it races
  ([FR-420](FR-420-sample-stochastic-timed-models.md));
- `not-stochastic` with the idle-tail payload `state` and `idle_tail` over a
  timed subject, at the first sample in trace-index order whose reading depends
  on the stutter stamps of an idle tail (FR-420 "Windows on an idle tail");
- `total-above-draw-range{total}` when a sampled choice's integer total exceeds
  `2^256`, at the first such choice (the sampler definition).

A sample on a dense idle tail that the provider cannot yet decide over every
completion stops the run and settles the item `incomplete`,
`idle-tail-undecided{state, reason}` (FR-420 "Undecided completions").

### Tests and Bonferroni

The claim holds for every initial state and every `over` binding, so the
provider runs one statistical test per (initial state, binding) pair, `m`
tests in all, each at `α' = α / m` and `β' = β / m`. The family-wise errors
then stay within the claim's `α` and `β` whatever the dependence between
tests. Under an admitted symmetry declaration whose group leaves the workload
and every random-parameter distribution invariant, the provider runs one test
per orbit of pairs, the least pair in key order, and `m` counts orbits.

### Sampling and trace indices

Sample `i` of test `j` starts from test `j`'s initial state and uses trace
index `i · m + j` of the sampler; no draw selects the start. At each step the
sampler draws once for the scheduler (operation by weight, then scheduled
identity uniformly), then once per random parameter in declaration order,
each by exact integer weights with its own choice index (FR-181). Distinct
trace indices give independent draws.

### Fixed-sample method (Okamoto)

For an event with true probability `p`, the provider draws
`N = ⌈ln(1 / min(α', β')) / (2 ι²)⌉` samples and reports the interval
`[p̂ − ι, p̂ + ι]` around the exact estimate `p̂`. For a `>= θ` bound the test
**accepts** when the interval lies at or above `θ`, **rejects** when it lies
below `θ`, and is **undecided** otherwise; a `<= θ` bound is symmetric. For
the strict reduced bound of `quantile q of M >= c` (FR-407) the test accepts
only when the interval lies strictly below `q`; an interval whose upper end
equals `q` is undecided. The
same `N` decides a mean of a fraction, whose values lie in `[0, 1]`.

### Sequential method (SPRT)

For `>= θ` the test is Wald's sequential probability ratio test of
`H0: p >= p0` against `H1: p <= p1`, `p0 = θ + ι`, `p1 = θ − ι`. Each counted
sample adds `ln(p1 / p0)` when the event holds and
`ln((1 − p1) / (1 − p0))` when it fails. The test **rejects** when the sum
reaches `ln(1 / α')` and **accepts** when it reaches `ln(β')`. A `<= θ` bound
swaps the roles of the hypotheses. The run stops at the first decision or at
the `max_samples` budget. The sequential method decides a probability bound or
a quantile; a request naming it for a mean of a fraction, whose samples are
not Bernoulli, settles `invalid-request` with
`invalid_capability`/`not-statistical` at negotiation, and the fixed-sample
method decides that form.

### Exact binomial method (Clopper–Pearson)

The exact binomial method decides a probability bound or a quantile from the
same fixed sample as the fixed-sample method: it draws Okamoto's
`N = ⌈ln(1 / min(α', β')) / (2 ι²)⌉` counted samples, computed as above, and
counts the `k` samples on which the event holds. With `X` a binomial count of
`N` trials, write `G(k, p) = Pr(X >= k)` and `L(k, p) = Pr(X <= k)` at success
probability `p`. For a `>= θ` bound the test:

- **accepts** when `G(k, θ) <= β'`;
- **rejects** when `L(k, θ) <= α'`;
- is **undecided** when neither holds, or when both hold (possible only when
  `α' + β' > 1`, because `G(k, θ) + L(k, θ) > 1`).

A `<= θ` bound swaps the two tails: it accepts when `L(k, θ) <= β'` and
rejects when `G(k, θ) <= α'`. For the strict reduced bound of
`quantile q of M >= c` (FR-407) the test accepts only when `L(k, q) < β'`, and
rejects when `G(k, q) <= α'`. Because `G(k, p)` rises and `L(k, p)` falls as
`p` rises, a test of a `>= θ` bound accepts with probability at most `β'` for
every `p < θ` and rejects with probability at most `α'` for every `p >= θ`,
at every `p`, inside the indifference region as well. Its coverage is
`finite-sample`.

The reported interval is the Clopper–Pearson interval of `k` in `N` at the
test's two levels. For a `>= θ` bound its lower end is the least `p` with
`G(k, p) >= β'` and its upper end the greatest `p` with `L(k, p) >= α'`; a
`<= θ` bound or a strict quantile bound swaps the levels (lower end at `α'`,
upper end at `β'`). The lower end is 0 when `k = 0` and the upper end is 1
when `k = N`. Each end is found by bisection over `[0, 1]` at dyadic
midpoints, 64 halvings, keeping the end outward: the reported lower end is
the bracket's lower end and the reported upper end its upper end, so the
reported interval contains the exact one. The decision reads the two tails
at `θ`, not the interval.

The exact binomial method decides a probability bound or a quantile. A mean
of a fraction, whose samples are not Bernoulli, and a long-run fraction,
which has no fixed sample, settle `invalid-request` with
`invalid_capability`/`not-statistical` at negotiation.

### Activation

A quantile claim is conditioned on activation. A sample that is not activated
is drawn and not counted: it advances the trace index and counts toward
`max_draws`, never toward `N`, `k` or the SPRT sum. Sampling cannot observe that
activation has probability 0, the case in which the claim holds vacuously
(FR-407): such a run draws only non-activated samples until `max_draws` and
settles `incomplete`, `limit-reached` naming `max_draws`. That is the expected
statistical outcome for the case, not a contradiction of the exact verdict.

### Regenerative method

For a long-run fraction, the provider samples one behaviour from `s0` and cuts
it into regeneration cycles at each return to `s0` (equal state key; over a
timed subject, the initial discrete state with every clock 0). Cycle `k`
contributes its weighted count `Y_k` of positions where `P` holds and its
total weight `L_k`. The estimate is `Â = Σ Y_k / Σ L_k`, and the interval
half-width is the Chow–Robbins half-width

`z · √(S² + max(1, L̄²)/n) / (L̄ · √n)`

for `n` complete cycles, `S²` the sample variance of `Y_k − Â · L_k`, `L̄` the
mean cycle weight and `z` the one-sided `1 − min(α', β')` standard normal
quantile. The `max(1, L̄²)/n` term keeps the half-width positive when `S²` is
0, as it is while every complete cycle has the same ratio `Y_k / L_k`, for
example before any cycle has left the regeneration state, so a degenerate
sample never yields a zero-width interval. Before using this estimator, the
provider SHALL establish recurrence of `s0` over the whole support of the
workload: every nonterminal state reachable from `s0` by a positive-probability
step SHALL have a positive-probability path back to `s0`. Checking only the
sampled behaviour does not establish recurrence. The recurrence walk SHALL
charge every distinct visited state to storage and `max_cycle_steps`; if more
than `max_cycle_steps` states must be visited before recurrence is established,
the run stops `incomplete`, `limit-reached` naming `max_cycle_steps`, with no
`measured` result. An undecided successor prevents recurrence from being
established and keeps its `undecided-successor` outcome. If the support walk
establishes a reachable nonterminal state with no return path to `s0`, the
provider stops `incomplete`, `limit-reached` naming `max_cycle_steps`, with no
`measured` result or statistical decision. The run stops once the
half-width is at
most `ι` and at least `min_cycles` cycles are complete, and decides as the
fixed-sample method. Its coverage is `asymptotic`; the fixed-sample and
sequential methods have coverage `finite-sample`. A cycle that does not return
to `s0` within `max_cycle_steps` steps stops the run with `incomplete`,
`limit-reached{limit, value, setting}` naming `max_cycle_steps`, its value and
the request setting that raises it, as every other budget does.

### Exact rational bounds

Counts, estimates, interval ends and thresholds are exact rationals. Each
logarithm, square root and normal quantile above is replaced by a lower and an
upper rational bound, each within `2^-64` of the true value, and every rounded
quantity is rounded outward, toward "undecided", so that no rounding can make
a decision that the true values would not make:

- **Okamoto.** `N` uses the upper bound of `ln(1 / min(α', β'))` and rounds
  up.
- **SPRT.** The provider keeps two sums. The lower sum adds each sample's
  increment at its lower bound, and the upper sum adds it at its upper bound,
  so the true sum lies between them. The rejection threshold `ln(1/α')` takes
  its upper bound and the acceptance threshold `ln(β')` its lower bound, both
  away from zero. The test rejects only when the lower sum reaches the
  rejection threshold, and accepts only when the upper sum reaches the
  acceptance threshold.
- **Regenerative half-width.** The half-width takes the upper bound of `z`,
  the upper square-root bound of the exact rational `S² + 1/n`, the exact
  rational `L̄` and the lower bound of `√n`, so the computed half-width is at
  least the true one. The run stops only when this upper bound is at most
  `ι`, and the interval uses it.

- **Exact binomial.** Each tail `G(k, θ)` and `L(k, θ)` is replaced by a
  lower and an upper bound as stated below. The test accepts or rejects only
  when the tail's upper bound meets its condition (for the strict quantile
  bound, when the upper bound of `L(k, q)` is below `β'`). During bisection a
  midpoint moves the lower end up only when the upper bound of `G` at it is
  below `β'`, and moves the upper end down only when the upper bound of `L`
  at it is below `α'`.

The bounds are computed as follows, all in integer arithmetic:

- `ln x` for a rational `x > 0`: write `x = 2^k · y` with `1 <= y < 2`; then
  `ln x = k · ln 2 + 2 · atanh((y − 1) / (y + 1))`, `ln 2 = 2 · atanh(1/3)`,
  and `atanh(u) = Σ u^(2n+1) / (2n + 1)` summed until the geometric tail bound
  `|u|^(2n+3) / ((2n + 3)(1 − u²))` is below `2^-70`; the partial sum and the
  tail bound give a lower and an upper rational bound. The series for `ln 2`
  stops at the tail bound `2^-(71 + b)`, with `b` the bit length of `|k|`, so
  that `k · ln 2` adds at most `2^-70` to the width whatever `k` is, and the
  bound on `ln x` is within `2^-64`.
- `√x`: the integer square root of `⌊x · 2^140⌋` and its successor, scaled by
  `2^-70`, give the lower and upper bounds.
- the standard normal quantile `z_{1−δ}`: the search starts at the bracket
  `[0, 1]` and doubles its upper end (1, 2, 4, 8, 16) until the lower `Φ`
  bound at the upper end reaches `1 − δ`; it then bisects at midpoints, with
  `Φ` evaluated at the precision of the last doubling's upper end `u`, until the
  bracket is narrower than `2^-65`, and the upper end is used. `Φ(z) = 1/2 +
  (1/√(2π)) Σ (−1)^n z^(2n+1) / (2^n n! (2n + 1))`, each `Φ` evaluation is
  bounded by the alternating series' next term, `π` by Machin's formula, and
  `1/√(2π)` by the square roots of the bounds on `2π`. A `Φ` bound of width `W`
  places the bracket's end within `W / φ(z)` of the quantile, and `φ` falls as
  `z` grows (`log2(1 / φ(z)) < 3z²/4 + 2`), so a fixed `2^-70` tail meets
  `2^-64` only where `φ` is large (it misses by a factor near `4 · 10^6` at
  `δ = 10^-10`). The `Φ` and `π` series therefore stop at the tail bound
  `2^-(72 + ⌈3u²/4⌉)`, and the square roots of `2π` are taken at the scale
  `2^-B` with `B = 72 + ⌈3u²/4⌉` (the integer square root of `⌊2π · 2^(2B)⌋`
  and its successor, scaled by `2^-B`), so `W / φ(z)` stays at most `2^-65`.
  For `δ <= 1/2` the upper end is at least `z_{1−δ}` and within `2^-64` of it;
  for `δ > 1/2` the search returns an upper bound near 0, which is outward-safe
  and not within `2^-64` of the negative quantile.

- `e^-x` for a rational `x >= 0` (the exponential delay of FR-420): `x = 0`
  gives the bounds `[1, 1]`. For `0 < x < 512`, halve `x` until `y = x / 2^n <= 1/2`;
  the alternating series `e^-y = Σ (−y)^k / k!` is summed until a term is below
  `2^-528`, and the partial sum plus and minus that first omitted term give
  the lower and upper bound of `e^-y`, each rounded outward to a multiple of 2^-528;
  squaring both bounds `n` times, rounding outward to a multiple of `2^-528`
  after each squaring, gives bounds on `e^-x` within `2^-480`. For `x >= 512`
  the bounds are `[0, 2^-512]`. A negative `x` is an internal fault.
- a binomial tail at a rational `p` with `0 < p < 1`: each value is held as
  a lower and an upper binary floating bound `m · 2^e`, `m` a non-negative
  integer of at most `P = 96 + ⌈log2(N + 1)⌉` bits and `e` an unbounded
  integer, and every operation rounds the lower bound down and the upper
  bound up to `P` bits. The term `t_0 = (1 − p)^N` is computed by squaring
  and multiplying, and `t_(i+1) = t_i · (N − i) · p / ((i + 1) · (1 − p))`;
  `G(k, p)` is the sum of `t_k` to `t_N` and `L(k, p)` the sum of `t_0` to
  `t_k`, added in index order. With at most `8(N + 1)` roundings of relative
  size `2^(1 − P)`, each bound is within a relative `2^-90` of the true tail,
  so neither bound underflows to 0 and their ratio stays near 1 for every
  `N`. At `p = 0` and `p = 1` the tails are exact: `G(k, 0)` is 1 when
  `k = 0` and 0 otherwise, `G(k, 1)` is 1, and symmetrically for `L`. Each
  tail evaluation charges its `N + 1` terms to the clause meter.

The decision is a function of the counts alone and is identical on every
platform.

### Undefined evaluation

A sampled undefined evaluation is a rejection, by the FR-363 rule for every
model engine. When the claim's event, measure or activation evaluates
undefined at a position of a drawn sample, counted or not, the provider SHALL
stop the run and settle `measured: rejected` with cause
`undefined-evaluation`, whose `where` names the test index, the trace index,
the position, the state key there and the locus of the expression that
has no value, and whose `cause` names the undefined value's catalogued
reason. The sample is recorded as the run's first sampled witness
([FR-410](../../objects/interfaces/FR-410-statistical-verdict.md)), and its
replay reproduces the undefined value at that position. One undefined sample
decides the rejection, whatever the counts, so it carries no error bound.

### Stops, budgets and identity

A sample whose expansion stops (FR-181) stops the run with that cause. A
contract evaluated undecided during a step settles undecided with cause
`undecided-successor`. The budgets are `StatisticalLimits{max_samples,
max_draws, max_cycle_steps}` plus time and the clause meter; each is set by
the request, with the published default FR-461 gives it. Reaching any of them
stops the run with `incomplete`, `limit-reached{limit, value, setting}`,
naming the budget, its value and the request setting that raises it. When a
fixed-N method computes required sample count `N` before sampling and `N`
exceeds `max_samples` or `max_draws`, it SHALL stop before drawing and the
cause SHALL additionally carry `required: N`; the configured bound is
`value`. This member is absent from every other `limit-reached` cause. A
caller cancellation stops the run with `incomplete`, `cancelled{source}`, whose
`source` is the cancellation cause, `requested` when the caller cancels and `deadline` when the caller's deadline ends the run; the backend's own time limit settles `limit-reached` or `timed-out`. Neither records a `measured` value. The method, `min_cycles`, the seed and the
budgets are recorded in the result and are outside the obligation identity.

### Workers

The request carries `workers`, a positive integer, the number of threads that
may draw samples at once, set by the request setting `statistical.workers`
and defaulting to 1 when the request names none. It is a resource choice, not
a budget: it stops no run, takes no row in `StatisticalLimits` or the limit
table (FR-461), and enters neither the obligation identity nor the provenance.
This section registers the setting; FSL FR-191 "Workers" states the same
semantics for the engine, and where the two texts differ this section governs
the statistical settings.

- When the request carries `workers` 0, the provider SHALL refuse the item at
  negotiation, before any sample is drawn, with the typed refusal
  `invalid_runtime_input`/`invalid-value` naming `statistical.workers`, settling
  the item `invalid-request`; the cause is never `invalid_capability`/
  `not-statistical`, no engine runs for that item, and the refusal is its one
  terminal accounting record.
- A sample is a function of the seed, the sampler and its trace index alone,
  so the provider MAY draw samples of different trace indices concurrently.
  The provider SHALL merge samples in trace-index order, and SHALL charge
  `max_samples`, `max_draws` and `max_cycle_steps`, and run the method's
  stopping rule (Okamoto's `N`, the SPRT bounds, the regenerative cycle
  count), in that merge order.
- While a run draws, the provider SHALL hold at most `workers` samples drawn
  and not yet merged, so a run stopped at a trace index has drawn at most
  `workers - 1` samples beyond it. The provider SHALL discard those samples,
  and they SHALL appear in no count, estimate, witness or provenance range.
- For every `workers` of 1 or more the provider SHALL return the same
  decision, counts, estimates, witnesses, provenance, stop (limit and value),
  certificates, findings and verdict as the one-worker run.
- When the caller cancels a run, the provider SHALL return counts and
  estimates equal to the one-worker run stopped at the trace index the merge
  reached, and no sample of a higher trace index; the index reached MAY
  differ between runs.

### Reproducibility

Re-running with the same subject, claim, method, `min_cycles`, seed and
sampler reproduces every sample, count and decision. A rerun with a new seed
is a new, independent measurement of the same obligation.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-408-AC-1 | A claim with no confidence parameters, an every-scheduler clause, or an exact-only form settles `unsupported` at negotiation with `missing-confidence`, `every-scheduler` or `exact-only-form` respectively, and no engine runs; a step that breaks the Markov condition stops the run at that step while sampling and settles `unsupported`, `not-markov`. | Test (TC-353) |
| FR-408-AC-2 | Okamoto's `N` for `α = β = 1/100`, `m = 1` is 9,210,341 at `ι = 1/2000` and 23,026 at `ι = 1/100`, and the decision follows the interval's position against `θ`. | Test (TC-355) |
| FR-408-AC-3 | SPRT accepts or rejects at the thresholds `ln(β')` and `ln(1/α')` from the per-sample increments, and on the `P95` vector (TC-355) at `<= 2 ms` it settles rejected. | Test (TC-355) |
| FR-408-AC-4 | A not-activated sample advances the trace index and counts toward `max_draws` only. | Test (TC-355) |
| FR-408-AC-5 | The regenerative method on the `LongRun` vector (TC-356) settles accepted with coverage `asymptotic`; a run whose cycle does not return to `s0` within `max_cycle_steps`, or whose support walk proves a reachable nonterminal state cannot return to `s0`, settles `incomplete`, `limit-reached{limit, value, setting}` naming `max_cycle_steps`, its value and the request setting that raises it, with no `measured` value or statistical decision. | Test (TC-356) |
| FR-408-AC-6 | With two initial states each test runs at `α/2` and `β/2`; a symmetric pair whose workload and distributions are invariant runs one test. | Test (TC-357) |
| FR-408-AC-7 | Every logarithm and square root, and every normal quantile for `δ <= 1/2`, is a rational bound within `2^-64`; `N`, the SPRT sums and thresholds and the regenerative half-width round outward toward undecided, so a sum or half-width within the rounding error of a threshold gives undecided; two runs on different platforms with the same inputs give identical counts and decisions. | Test (TC-355) |
| FR-408-AC-8 | Reaching `max_samples`, `max_draws`, `max_cycle_steps`, time or the clause meter settles `incomplete`, `limit-reached` naming the budget, its value and the request setting that raises it; a caller cancellation settles `incomplete`, `cancelled{source}` with `source` `requested`, never `limit-reached`; neither records a `measured` value. | Test (TC-356) |
| FR-408-AC-9 | Re-running with the same seed reproduces every sample and the decision; the method, seed and budgets are outside the obligation identity. | Test (TC-355) |
| FR-408-AC-10 | A request naming the sequential method for a mean of a fraction settles `invalid-request` at negotiation with `invalid_capability`/`not-statistical`, and no sample is drawn. | Test (TC-355) |
| FR-408-AC-11 | A run in which the claim evaluates undefined on a drawn sample stops at that sample and settles `measured: rejected`, cause `undefined-evaluation` naming the test index, trace index, position, state key, expression locus and catalogued reason, with that sample as its first sampled witness, which replays to the same undefined value. | Test (TC-359) |
| FR-408-AC-12 | The regenerative half-width is the Chow–Robbins half-width `z · √(S² + max(1, L̄²)/n) / (L̄ · √n)`, rounded outward, and is positive when the sample variance is 0: on a fixture whose every cycle is identical (length 1, `P` holding), `L̄ = 1` and the half-width is `z / n`; the run does not stop at `min_cycles` 1000, and with `z = z_{0.99} ≈ 2.3263478740` and `ι = 1/5000` it stops at exactly `n = 11632`, the least `n` with `z / n <= ι`. | Test (TC-356) |
| FR-408-AC-13 | With `α = β = 1/100`, `m = 1`, `ι = 1/10` and `probability >= 0.9`, the exact binomial method draws `N = 231` counted samples, as Okamoto's method does. Of `k` holding samples, it accepts for `k >= 219` (`G(219, 9/10) ≈ 0.006343`, `G(218, 9/10) ≈ 0.012772`), rejects for `k <= 196` (`L(196, 9/10) ≈ 0.008772`, `L(197, 9/10) ≈ 0.014642`), and is undecided for `197 <= k <= 218`, while Okamoto's method on the same counts accepts only at `k = 231` and rejects only for `k <= 184`. At `k = 219` the exact Clopper–Pearson ends, each truncated after 20 digits, are `0.90351472792271070929…` (lower) and `0.97621175445884490995…` (upper); the reported lower end is at most the exact lower end and within `2^-64` of it, and the reported upper end is at least the exact upper end and within `2^-64` of it; the coverage is `finite-sample`. | Test (TC-355) |
| FR-408-AC-14 | A request naming the exact binomial method for a mean of a fraction or a long-run fraction settles `invalid-request` at negotiation with `invalid_capability`/`not-statistical`, and no sample is drawn. Each binomial tail the method reads is a pair of binary floating bounds within a relative `2^-90` of the true tail, and a tail whose exact value lies below its level by less than the rounding error, so that its upper bound exceeds the level, gives undecided; two runs on different platforms give identical counts, tail bounds, interval ends and decisions. | Test (TC-355) |
| FR-408-AC-15 | When a statistical request carries `workers` of 1, 2, 4 or 64, the provider returns the decision, per-test counts, estimates, witnesses, provenance, certificates, findings, verdict and stop (limit and value) byte-equal to the one-worker run's, including when a sampler test double finishes the sample of a higher trace index first, and a run stopped by `max_samples` 100 with `workers` 4 counts no sample beyond trace index 99. | Test (TC-356) |
| FR-408-AC-16 | When a statistical request carries `workers` 0, the provider refuses the item at negotiation with `invalid_runtime_input`/`invalid-value` naming `statistical.workers`, settling it `invalid-request` with a cause that is not `invalid_capability`/`not-statistical`, and draws no sample; when the request names no `workers`, the run uses 1 worker; and `statistical.workers` has no member in `StatisticalLimits`, so no `limit-reached` result names it. | Test (TC-356) |
| FR-408-AC-17 | When the caller cancels a run with `workers` 4, the provider settles `incomplete`, `cancelled{source}` with counts and estimates equal to the one-worker run stopped at the trace index the merge reached, and the result carries no sample of a higher trace index. | Test (TC-356) |
| FR-408-AC-18 | When a run with `workers` 4 stops at `max_samples` 100, a sampler test double that counts draws started records at most 103 draws and, at every moment, at most 4 samples drawn and not yet merged; a provider that draws further ahead fails. | Test (TC-356) |
| FR-408-AC-19 | For Okamoto `NoFault` with `N = 9,210,341`, `max_samples` 1,000,000 settles before drawing with `incomplete`, `limit-reached{limit: max_samples, value: 1,000,000, setting: statistical.max_samples, required: 9,210,341}` and zero samples/draws; setting `max_draws` to 1,000,000 instead reports `limit: max_draws` and `setting: statistical.max_draws` with the same `required`; either limit equal to N permits the run. | Test (TC-355) |
| FR-408-AC-20 | For a delay-weighted long-run fraction over a timed subject, the regenerative method cuts at the timed regeneration key of FR-420 (discrete state and every clock, no pending draw) and weights each cycle by delay; over FR-420-AC-9's `Up`/`Down` model the estimate is `1/4`, the item settles `measured` with coverage `asymptotic` and the half-width of this section, and a model that never reaches the initial key settles `incomplete`, `limit-reached` naming `max_cycle_steps`. | Test (TC-374) |
| FR-408-AC-21 | The bounds on `e^-x` are `[1, 1]` at `x = 0`, `[0, 2^-512]` at `x >= 512`, and elsewhere a pair within `2^-480` that contains the true value: at `x = 1` the lower bound is at least `0.367879441171442321595523770161460867445` and the upper at most `0.367879441171442321595523770161460867446`; at `x = 10` they lie within `[0.0000453999297624848515355915155605506102379, 0.0000453999297624848515355915155605506102380]`. | Test (FSL `fsl-eval/src/simulation/bounds.rs::tests::exp_neg_brackets_its_true_value`; no TC vector) |

## Dependencies

- [FR-406](FR-406-interpret-probabilistic-models.md) and
  [FR-407](FR-407-state-probabilistic-claims.md) supply the measure and forms.
- [FR-181](../runtime/FR-181-simulate-finite-executions.md) and the
  [sampler definition](../../../proposals/filament-v1/definitions/simulation-sampler.md)
  supply weighted, indexed draws.
- [FR-409](../../objects/protocol/FR-409-measured-decision.md) and
  [FR-410](../../objects/interfaces/FR-410-statistical-verdict.md) carry the
  result.

## References

- FSL ADR-024 ST-1 to ST-10, RX-1, RP-1 to RP-3; FSL ADR-026 SS-5.
- A. Wald, *Sequential Analysis*, 1947; M. Okamoto, 1959; H. L. S. Younes and
  R. G. Simmons, CAV 2002; P. W. Glynn and D. L. Iglehart, 1988.
- Ticket: STD-137 (paired with QSL-371).
