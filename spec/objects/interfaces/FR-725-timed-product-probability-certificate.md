---
id: FR-725
title: "Timed-product probability certificate"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-412
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-421
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-416
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-640
    type: references
  - target: ix://agent-ix/filament-specification/FR-407
    type: references
  - target: ix://agent-ix/filament-specification/FR-751
    type: references
---

# FR-725: Timed-product probability certificate

## Description

When an exact probabilistic provider proves a bound on a
`probabilistic-satisfaction` item over a timed subject (FR-421), it SHALL emit
an FR-412 `ProbabilityCertificate` whose objective also names the clock
reading the proof used, and whose state keys are complete timed product
states. The certificate attests one fact: the exact value it gives at the
initial state is the claim's value on the dense-time semantics of the subject,
over the runs and schedulers FR-416 "Time divergence" admits. For an every-scheduler
claim that value is the minimum or maximum over those schedulers. Under a
workload, the `optimization` member follows FR-412: it is `workload` when the
checker's product has exactly one choice at every state; otherwise it is
`workload-minimum` for a `>=` bound and `workload-maximum` for a `<=` bound.
The residual choices are the scheduler's free-delay and time-passing choices
(a unit delay against the idle delay), so the bound is decided on the
corresponding extremum of the choices the workload leaves to the scheduler.
For an `expected-elapsed` form whose least expected time is `+infinity`, this
rule has an exception: optimization is `minimum` under every scheduler and
`workload` under a workload, regardless of residual choices; `values` and
`ranking` are empty, and the checker rederives the infinity.

Except for the conditional delay-weighted long-run family below, the
certificate states values only. It carries no clock route the checker
trusts, no region successor relation, no race outcome, no end component, no
time-lock and no activation set: the checker re-derives each of them from the
checked package and the claim (FR-751), so a certificate cannot make an
unsound reading pass by naming it.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| identity | JsonObject | 1..1 |  |
| objective | JsonObject | 1..1 |  |
| kind | String | 1..1 |  |
| values | JsonObject | 0..* |  |
| ranking | JsonObject | 0..* |  |
| policy | JsonObject | 0..* |  |
| components | JsonObject | 0..* |  |
| realization | JsonObject | 0..1 |  |

## Field sources

| Field | Derivation note |
|---|---|
| identity | FR-412 `identity` |
| objective | FR-412 `objective` plus the `timed` member below |
| kind | FR-412 `kind`: `lower`, `upper` or `exact`; conditional `long-run` below |
| values | FR-412 `values`, keyed by the timed product state keys below |
| ranking | FR-412 `ranking` |
| policy | FR-412 `policy` |
| components | Independently rebuilt maximal nonterminal endpoint components |
| realization | Causal concretization of the existing top and component policies |

## Members

The members are FR-412's, with these additions and restrictions:

| Member | Content |
| --- | --- |
| `objective.timed` | `{route, unit, scale, form}`. `route` is `digital` or `region`. `unit` is the subject's time unit (FR-415). `scale` is the positive integer by which every time constant of the model, the claim and its `discrete` delays is multiplied to become an integer: their least common denominator in that unit. `form` names the claim form: `reach`, `until`, `always`, `deadline`, `bounded-window`, `expected-elapsed`, `elapsed-quantile` or `time-window-measure`. |
| `kind` | `lower`, `upper` or `exact`, except for the conditional `long-run` family below. |
| `values`, `ranking`, `policy` | Keyed by the complete timed product state key below. |

The `route`, `unit`, `scale` and `form` are stated so that a reader of the
certificate can see which reading it claims; the checker computes each of them
itself and refuses a certificate whose stated member differs
(`invalid_runtime_input`/`invalid-value`, objective mismatch), before it reads
any value.

### Delay-weighted long-run family

For `long_run_fraction holds(P) weighted by delay` read `on origin`, over
every scheduler with no authored fairness set, the reset-position family has
exactly these root members, all required: `identity`, `objective`, `kind`, `values`, `ranking`,
`policy`, `components`, `realization`. Kind is `long-run`. The objective has
exactly `profile`, `optimization`, `fairness`, `predicate_states`, `timed`:
profile `filament.probability-objective/timed-product/v1`, the empty checked
fairness set, and the sorted complete set of keys whose held predicate is
true. A true-predicate lock is in that set but still has payoff 0.

`timed` has exactly `route`, `unit`, `scale`, `form`, `semantics`, `reading`,
`projection`: route `region`, form `delay-weighted-long-run`, semantics
`directional-limits/v1`, projection `reset-position/v1` or
`observed-reset-position/v1`, the checked unit's
existing canonical JSON identity and its positive LCD scale as a canonical
decimal string. Optimization/reading is `minimum`/`liminf` for a `>=` claim
and `maximum`/`limsup` for `<=`. These tags identify the normative
[FR-407](../../functional/analysis/FR-407-state-probabilistic-claims.md)
reading, not a caller's alternative semantics. This family carries no
`targets`, `event`, `reward`, `weight`, `conditional` or top-level `unit`.

Each component has exactly `value`, `gain`, `bias`, `policy`. Transported
`gain` equals `value`, the dimensionless ratio `rho`; the centered gain in
the equations is derived as `gain - value = 0`. Bias has the checked time
unit. This exception to FR-412's ordinary zero-gain transport applies only
to this family. Every scalar uses the existing reduced exact rational object
`{"numerator":"<integer>","denominator":"<positive integer>"}`, without
leading zeroes, a plus sign or negative zero, never a slash scalar or float.

This staged procedure does not implement `on each` activation or conditioning.
Its product keys retain `instance = null` and `activation = null`, as the
shared key owner requires for `on origin`. An `on each` claim, including one
whose guard is always true, remains admitted to its full semantics but requires
the general region route; while that route is unavailable it settles with the
existing route-unavailable/region-mdp incomplete cause. It is never silently
read as `on origin`, refused at source admission, or certified with this
unconditional family. The checker binds this activation boundary from the
original checked claim before rebuilding or checking numerical values.

### Reset-position projection

The checker independently establishes these premises over every reachable
initial or actual post-operation position, including all scheduled identities
and finite nonrandom arguments of every authored, inherited, query, no-op and
empty-frame operation, including identities enabled only after waiting:

1. Complete nonclock states, object/collection shape, identities, random
   supports and full feasible post sets are finite within the request limits.
   Every initial live clock and every next live clock after an operation is
   zero, including carries, removed/new slots and post-state invariants.
2. Each total legal leaving delay is a finite union of bounded rational-end
   intervals, retaining strictness, uniformly `0 < tau <= d <= U < infinity`.
   Whole-flow guards, invariants and urgency hold, not just a representative.
3. Each interval has constant complete positive draw support, exact draw
   probabilities and EVERY feasible complete post alternative for each draw.
   A positive draw with no post state is not dropped or renormalized. The
   scheduler retains the actual total delay and current draw before choosing
   a post state. Different singleton/one-sided laws have distinct intervals.
4. P reads only the complete nonclock state at actual positions. A terminal
   idle tail is folded only when P is independently constant at all actual
   observations, with payoff its Boolean value. Every lock and reachable
   operation-free flow-to-lock choice has payoff 0. A nonterminal optional
   unbounded idle tail is not folded, and a merely convergent wait is not a lock.

A source wait projects to the next actual identity and TOTAL delay, its
original current draw, then its post choice. No model draw or observation is
inserted within the wait. Marginalizing private wait histories preserves the
conditional law and correlations without future information; conversely each
macro choice expands to an admissible whole wait and actual operation. Full
resets preserve the next root. Raw delay subdivisions add no operation-counted
state. A zero-duration/nonresetting authored no-op fails the premise; pure
expression evaluation is not a scheduled observation.

The finite expansion retains both closure endpoints of each interval (one
for a closed singleton), with exactly three edges per operation:
`R -> B` selects its interval/endpoint, charging total delay `d` and true
duration `b*d`; `B -> D` draws the original random outcome with its exact
probability, even for singleton support; `D -> R'` retains EVERY feasible
actual post-state choice, even a unique one. B/D add zero time and no
observation. R' reads the new predicate. Flow-to-lock choices end at decided L.

Keys reuse the complete shared boundary-region product-key owner. A row's
`KeyText` is URL-safe base64 without padding of its canonical JCS bytes.
The existing PostState action is `["post-state",KeyArray]`, where KeyArray
is the RAW canonical complete product-key array, never KeyText. Identity is
the existing `["identity",[operation JSON,receiver JSON,arguments array]]`.
The existing monitor slot has exactly these alternatives:

- R: `["delay-long-run","reset",b]`, b Boolean, all live ages/corners zero,
  no pending draw and running tail.
- B: `["delay-long-run","endpoint",b,source,identity,I,side]`, source the
  full source R KeyText, identity its actual Identity action, I exactly
  `{lower,lower_closed,upper,upper_closed}`, bounds canonical natural decimal
  strings in LCD ticks, closed flags Boolean. Equality requires both closed
  and side `point`; otherwise side is `lower` or `upper`. Discrete state is
  the source state, region/corner the independent one-sided approach,
  pending absent, tail running. The interval/source preserves total delay
  even when geometry saturates and disambiguates different laws at one bound.
- D: the SAME endpoint monitor/region/corner as B and the existing actual
  pending-identity/current-random-vector member; distinct even for one draw.
- L: `["delay-long-run","stop",b,source,"lock"]`, the independently reached
  locked region/corner, no pending draw, derived payoff 0.

These rows are the explicit `reset-position/v1` projection, not permission
to omit raw-graph rows under any other family.

### Observed-reset-position projection

When `projection` is `observed-reset-position/v1`, the checker SHALL derive
exactly the following canonical retained clock set from the original checked
model, independently of the certificate:

1. The seed fields are every clock-field declaration read by an authored
   guard, invariant, objective, urgency or applicability condition,
   probability law or feasibility law. A clock-parameter read contributes
   every field in that parameter's declared target range; a parameter with
   no listed target range contributes ALL clock fields of the model.
   Include every authored branch, identity and argument, without removing
   reads because a selected policy or current state does not execute them.
2. Use every declared clock-carry or collection-write dependency from a
   source clock field into a destination clock field, including every branch
   and possible parameter target. Starting with the seed fields, add a
   source field whenever its destination is retained, and repeat to a fixed
   point. The retained fields are exactly this LEAST fixed point, using the
   checked declarations' identities. No additional field may be retained,
   even when it is unrelated and always reset.
3. Retain every possible live object or collection slot of each retained
   field, including a slot that becomes live later. The shared key owner's
   existing canonical clock-place order orders those places.

The checker SHALL use this same derivation for source reconstruction and
projected-key coverage. A supplied mask, certificate rows, optional
conservative superset or selected-policy reachability cannot choose its
membership. The causal proof below must still establish that this declared
dependency closure captures every influence of an omitted age; an
unestablished influence requires the general route rather than a different
retained set under this tag.

The checker SHALL establish the reset-position premises with every original
initial live age zero, but with the post-operation reset premise applied to
the retained places: every retained next-live age is zero after EVERY actual
operation and feasible complete post choice. The remaining premises,
including the bounded uniformly positive total leaving delays, nonclock P,
on-origin reading, every-scheduler optimization and empty authored fairness
set, remain unchanged. A surviving observed age requires the general route;
it is not a reset merely because a selected execution never reads it.

The checker SHALL establish a causal projection and lifting of histories
that forgets only the other clock ages. The projection preserves complete
nonclock states, object and collection shape, actual operation identities
and observation positions, every original current draw and its probability,
and every feasible complete post alternative. No no-op or empty-frame
operation, racer, observation or fairness event is erased. The discarded
ages give no additional information beyond the preserved timed history,
and cannot affect future retained ages, legal delays, applicability, P,
draw probabilities or feasible post choices. Thus corresponding histories
have the same residence numerator and denominator, with no future draw
information available to a choice.

Under this tag, the existing shared key encoder includes exactly the
independently derived retained clocks and their corners. The existing
R/B/D/L monitors, row KeyText, raw PostState target, component equations,
progress proof and realization grammar remain unchanged. A nonzero
discarded post age does not become a nonzero retained R age. The checker
SHALL compare the complete projected reachable coverage before numerical
acceptance. Failure to establish any premise requires the general region
route, with the existing incomplete outcome while it is unavailable.

This discriminator adds no certificate member, supplied clock mask, key
slot or legacy fallback. The checker SHALL continue to apply the full-source
scan to `reset-position/v1`; it never infers this observation reduction from
that tag or from omitted clock rows. Schema admission of either tag proves
only transport shape, not the source-derived projection premises.

### Components, continuation and progress

The checker rebuilds the FULL reachable R/B/D/L graph from every initial root
and every action before comparing coverage. Values has exactly one row per
key, in canonical order. Each independently rebuilt maximal nonterminal end
component has one entry, ordered by least key, whose bias/internal
deterministic policy rows cover EVERY key of that component, including one
the optimizer never visits. Decided idle/lock keys belong to no component.

At D the lifted bias is the optimizer over all internal feasible next R
biases; at B it is their exact current-draw probability average. At R every
internal endpoint satisfies `h(R) >= (b-rho)*d + h(B)` for maximum,
reversed for minimum; selected R, forced B and selected D actions are
equalities. The first bias in canonical component order is 0. These finite
rows are bounded, with no arbitrary saturated-coordinate extrapolation.
The checker derives `delta=tau/3` and bounded staging potential
`q(R)=0, q(B)=-2*delta, q(D)=-delta`, giving
`d + E[q(next)] - q(current) >= delta` on EVERY recurrent expanded edge.
It does not impose this per-move bound on arbitrary raw delay subdivisions
or decided payoff edges. Bounded bias/progress justifies pathwise liminf or
limsup bounds; selected bottom-class ratios independently establish sharpness.

Continuation values include all actual component exits and staying payoff
`rho`; bias optimization uses INTERNAL choices only. A component's common
value `v_C` lies on the optimizer's correct side of every exit and staying
option, with at least one equality. Outside components, each value equals
the all-action Bellman optimum. Commit exactly when `v_C=rho_C`, derived by
the checker, then use the component policy. Top policy/ranking rows cover
exactly NONterminal NONcommitted keys. Each selected action preserves value
and has a positive-probability smaller-natural-rank successor; committed or
decided destinations have implicit rank 0. This proves almost-sure arrival
at a commit/payoff; recurrent component policies are not required to stop.
Missing/extra/duplicate coverage is malformed; failed equations/inequalities
or ranks use the existing FR-412 typed rules at the complete product key.

### Realization grammar and sharpness

The required document-level realization has exactly one of these forms:

```text
{"kind":"fixed/v1"}
{"kind":"reset-epsilon/v1","anchors":[Anchor, ...]}
Anchor = {"scope":Scope,"state":KeyText,
          "choice":["post-state",KeyArray],"anchor":Rational}
Scope = ["quotient"] | ["component",KeyText]
```

A component scope is its independently rebuilt least COMPLETE key. Each
anchor refers to one selected OPEN R-to-B choice in the existing top or
component policy, including transient top choices and unvisited components.
Its exact rational is strictly inside that SAME legal interval in scaled
ticks. Every such choice has exactly one anchor; closed/point, B/D,
unselected and foreign choices have none. Anchors sort quotient first, then
component scopes by least key, then source key and canonical action bytes.
Duplicate tuples, missing/extra anchors, unknown kinds/members,
per-component realization, duplicated policies, epsilon/counter overrides
and noninterior anchors are rejected. Empty anchors are noncanonical: use
fixed/v1, permitted exactly when all scoped selected endpoints are closed.

The epsilon counter starts 0 and increments only on each completed D-to-R
operation. Commit preserves it and changes lookup scope. The actual total
delay `(1-1/(n+2))*endpoint + anchor/(n+2)` is chosen BEFORE the next draw.
Each independent component sharpness execution starts at 0; a finite counter
shift preserves the limit. No counter is stored in a key. Full-law/reset
premises causally couple closure and realization with the same current draws
and selected posts: for maximum interval width W, cumulative true/total
duration error is at most `W*sum(i<n) 1/(i+2)`, while elapsed time is at least
`n*tau`, so ratio error tends to 0. The checker independently solves selected
bottom-class ratios/probabilities. Strict-endpoint sharpness follows from
that causal recipe, never literal enabledness of an excluded endpoint.

This exact first-stage procedure does not narrow source admission. Outside
its premises the full directional semantics and general region route remain
required. Until that route is implemented, the producer reports the existing
route-unavailable/region-mdp incomplete cause, never a guessed value or an
unsupported admitted form. Resource/cancellation stops remain typed incomplete.

## Timed product state keys

A timed product state key is FR-412's complete product state key whose model
component is a timed state:

- **Digital.** The discrete state; per clock its integer value in scaled
  units, at most its cap; the deadline, elapsed or window clock of the claim
  when its form has one, with its bound; and the TS-5 tail mode (running, idle-ready
  or idle-delayed). A clock's cap is one plus the largest scaled constant it
  is compared with; a clock never compared has cap one. Under every
  scheduler, a state at which identities tied at a race's least delay remain
  to be picked (FR-421 "Delays") is a state of its own: its key also names
  the tied identities not yet picked that are still enabled there, in
  canonical order, and not the drawn delay, which its clocks already
  include. That name is a third alternative of the key's pending member,
  beside none and an identity with its random draw; every other key keeps
  its pending member byte for byte, and a pending member that mixes the
  alternatives is malformed. FSL FR-920 states the bytes.
- **Region.** The same, except that each clock, the deadline clock and the
  elapsed clock carry their integer part (at most the cap), whether the
  fractional part is zero, and the position of the fractional part in the
  order of the nonzero fractional parts of all clocks of the state (equal
  fractions share a position, positions are numbered from one without gaps).
  A clock at its cap carries a zero fraction.
- **Boundary region.** For an expected-elapsed form on the region route, the
  region key together with its corner: one integer per clock, in clock order,
  that is a vertex of the closure of the region the state approaches. Corners
  make the infimum and supremum of an expected elapsed time exact on regions,
  which a region alone does not give, because a region does not fix how long
  a delay inside it lasts.

An elapsed-quantile form's elapsed clock is reset when the measure activates,
stops when the measure completes or is censored, and is capped at the
measure's window plus one; its activation flag and phase are the monitor
component of the key. Two keys that differ in any of these members are
different states.

A time-window-measure form (FR-421 "Time-window measures") is a `steps` or
`accumulate` measure within a time horizon `h`, or a `fraction` over `[0, h]`
`weighted by R`, read `on origin`. Its window clock takes the deadline clock's
slot as `["window", H, w]`: `H` is the scaled horizon `scale · h` and `w` the
scaled time since the activating position. `w` is 0 at position 0, is advanced
by every delay move while the measure is undecided, capped at `H + 1`, is reset
by no step and is frozen once the measure is decided. Its monitor and
accumulator components are FSL FR-196's alternatives, with the monitor's
`remaining` `null`, because the window is the clock and not a count of
positions: the monitor is `["measure", null, phase]` for `steps` and
`accumulate`, `phase` exactly one of `inactive`, `active`, `complete`,
`censored` and `unactivated`, and `["fraction", null, phase]` for the weighted
fraction, `phase` `collecting` until the reward of the step leaving the
window's last position has been read and `complete` after it. The
accumulator is `["steps", activated, amount]` for `steps`,
`["reward", activated, reward, unit, amount]` for `accumulate` and
`["weighted-fraction", weight, unit, true_sum, total_sum]` for the weighted
fraction, each member as FR-196 defines it: `amount` the exact amount reached
since `a`, or `["above-bound"]` for every amount above the claim's threshold,
and `true_sum` and `total_sum` the exact weighted count `t` and total weight
`T` of the window's positions read so far. Censoring is a phase, never an
amount. FSL FR-920 owns the canonical bytes of these members and states them
for the `time-window-measure` form beside its `elapsed-quantile` key slot
(QSL-3672). The key names no time-lock: the checker values a time-locked
state from its own window clock and monitor, as FR-416 "How claims read a
time-lock" and FR-407 "Fraction" read it (FR-751).

## Carriage

The certificate travels in the FR-331 terminal record of the item it proves,
as every FR-412 certificate does. It is not a checked-package member: a
checked package (FR-322) carries the inputs the checker re-derives the timed
product from (the timed-model nodes, the `delay_distribution` nodes of FR-640
and the probabilistic claim), never a proof about them.

## Identity and comparison

- **Identity kind** — *value*, compared componentwise.
- **Key** — every member above.
- **Absence** — FR-412's rules apply. Outside the conditional family,
  `components` and `realization` remain forbidden. A certificate with any member beyond
  those above, such as a list of components, time-locks, races or regions,
  is rejected `certificate-rejected` with rule `malformed` at `{member}`, the
  extra member's name.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-725-AC-1 | On TC-374's `Retx`, the exact proof of `Deadline` at 0.99 over every scheduler carries a certificate whose `objective.timed` is `{route: digital, unit: ms, scale: 1, form: deadline}`, whose keys give `x` the values 0 to 2 and the deadline clock 0 to 5, and whose initial value is `99/100`; a checker run without the provider accepts it. | Test (TC-1767) |
| FR-725-AC-2 | With `send`'s guard `x > 1 ms`, the proof of `Deadline` carries `route: region`; two of its keys that differ only in the fractional order of `x` and the deadline clock stay distinct after serialization and reading, and replacing a region key with the digital key of the same integer parts fails the comparison. | Test (TC-1767) |
| FR-725-AC-3 | A certificate with an added `components` or `time_locks` member is rejected `certificate-rejected`, rule `malformed`, at that member; a checked package emitted for a timed claim contains no certificate node. | Test (TC-1767) |
| FR-725-AC-4 | On TC-374's `Send` with `reward cost` 1 on `send` and 3 on `reply`, the exact refutation of `mean of (fraction holds(c.phase = 1) over [0 ms, 5 ms] weighted by cost) <= 0.25` under its workload (FR-421-AC-15) carries a certificate whose `objective.timed` is `{route: digital, unit: ms, scale: 1, form: time-window-measure}`, whose keys carry the window clock `["window", 5, w]` with `w` at most 6, the fraction monitor and the sums `t` and `T`, and whose initial value is `3/4`; a checker run without the provider accepts it. The same certificate with one key's `w` raised by 1, and FR-421-AC-16's `steps` certificate with one key's phase `complete` replaced by `censored`, each name a key the rebuilt product does not reach and omit a reachable state, and each is rejected `certificate-rejected`, rule `malformed`, at `values` (FR-751-AC-3); with `form` changed to `deadline` the certificate is refused `invalid_runtime_input`/`invalid-value`, objective mismatch, before any value is read. | Test (TC-1767) |
| FR-725-AC-5 | A conditional reset-position certificate has exactly the required root/objective/timed/component/realization member sets. Minimum/liminf and maximum/limsup are admitted. Missing/extra/unknown members, another scheduler/fairness basis, wrong metadata and nonobject rational values are refused. Existing timed forms reject components, realization and the three new timed metadata fields. | Test |
| FR-725-AC-6 | Fixed/v1 has no anchors; reset-epsilon/v1 requires nonempty closed anchor rows for transient and component strict endpoints. State/source/scope use KeyText; PostState targets use raw KeyArray. Missing/extra/duplicate anchors, foreign/unselected/closed/intermediate choices, unknown members, epsilon/counter overrides, noninterior/nonreduced rational anchors and noncanonical order are refused. | Test |
| FR-725-AC-7 | On FR-407-AC-32's two-phase cycle, maximum value and gain both transport exact 3/4 and fixed/v1, accepted independently; gain changed to 0 is rejected. Minimum carries an interior anchor and checks to the causal limiting 1/2. Existing untimed long-run certificate bytes are unchanged. | Test |
| FR-725-AC-8 | Missing R/B/D/L coverage, B merged with singleton-draw D, omitted positive draws/post alternatives/unvisited components or altered predicate coverage are rejected against independent enumeration. Zero-time/nonresetting authored no-ops fail the staged premise; positive-time full-reset no-ops remain operations. | Test |
| FR-725-AC-9 | The otherwise-valid two-phase reset model with a delay-weighted claim read `on origin` may use this staged family. The same claim `on each` with an always-true guard, or a guard reached with probability below 1, remains admitted but reports the existing required-general-region route-unavailable incomplete outcome; neither is certified as on-origin. The staged raw-key shape rejects nonnull instance or activation, and native claim binding rejects an origin-shaped certificate offered for either on-each claim before numerical checks. | Test |
| FR-725-AC-10 | On FR-407-AC-32's two-phase cycle with a second, initially zero clock that survives operations but affects no retained age or reading, an independently established observed-reset projection preserves the exact extrema `1/2` and `3/4`. Derivation includes all selectable clock-parameter targets and carry dependencies. A surviving observed clock or a discarded age that can affect a retained age, legal delay, applicability, probability or feasible post prevents this projection; changing only the tag or omitting rows never establishes it. Every actual operation and observation remains represented. | Test |
| FR-725-AC-11 | The closed delay-long-run schema admits `reset-position/v1` and `observed-reset-position/v1` with otherwise-valid fixed and strict-endpoint certificates. It refuses an unknown or absent projection, a supplied clock mask or extra root/timed/component member, and either declared projection offered to the legacy family. Existing reset-position certificates retain their original transport shape and full-source premises. Schema acceptance does not establish AC-10's semantic premises. | Test |
| FR-725-AC-12 | In AC-10's model, let observed clock `x` govern the cycle, unobserved carried `y` affect no reading or retained age, and an unrelated clock `z` reset at every operation without being read or carried into `x`. The canonical retained field set is exactly `{x}`: both `y` and `z` are absent from the projected keys. The native checker rejects a certificate that additionally retains `z`, although it is always reset. A listed clock parameter contributes every declared target; an unlisted target range contributes all model clock fields, and a carry into a retained field adds its source before all-slot expansion. This membership is independent of the supplied rows and selected policy. | Test |

## Dependencies

- [FR-412](FR-412-probability-certificate.md) defines the certificate and its
  checker.
- [FR-421](../../functional/temporal/FR-421-check-probabilistic-timed-claims-exactly.md)
  defines the digital and region readings.
- [FR-751](../../functional/analysis/FR-751-check-a-timed-product-certificate-independently.md)
  defines what the checker re-derives.

## References

- M. Kwiatkowska, G. Norman, D. Parker and J. Sproston, "Performance analysis
  of probabilistic timed automata using digital clocks", 2006.
- M. Kwiatkowska, G. Norman, R. Segala and J. Sproston, "Automatic
  verification of real-time systems with discrete probability
  distributions", 2002 (the region MDP).
- M. Jurdziński, M. Kwiatkowska, G. Norman and A. Trivedi,
  "Concavely-priced probabilistic timed automata", 2009 (boundary regions).
