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

Except for the delay-weighted long-run families below, the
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

### Region-corner initial-envelope projection

For `projection = region-corner-envelope/v1`, the provider SHALL use the
separate closed General arm of `ProbabilityCertificate`, jointly selected by
`timed.form = delay-weighted-long-run` and that projection. Its `timed`
members, profile, unit, scale and directional semantics are the existing
delay-weighted members above. Its realization SHALL be exactly
`{"kind":"corner-limit/v1"}`. Neither reset projection admits this recipe,
and General admits neither `fixed/v1` nor `reset-epsilon/v1`.

For an unconditioned reading the root members SHALL be exactly `identity`,
`objective`, `kind`, `values`, `ranking`, `policy`, `components`, `realization`,
with `kind = long-run`. Values, component gain/value/bias, ranks, canonical
row order, exact rational objects and transient routing reuse their existing
owners. Component gain is the ratio and its centered gain is zero. These
are values on the independently rebuilt finite abstract graph. The accepted
statement is the ORIGINAL INITIAL dense-time envelope; it SHALL NOT assert
that a concrete continuation value is constant throughout a region, or that
a corner's closed boundary is a lawful physical wait.

Optimization SHALL be the original [FR-412](FR-412-probability-certificate.md)
`minimum`, `maximum`, `workload`, `workload-minimum` or `workload-maximum`.
Minimum variants require `liminf`, maximum variants require `limsup`; for a
single-chain `workload`, the reading is `liminf` for the original `>=`
comparison and `limsup` for `<=`. The checker SHALL compare the original
claim, resolved workload and residual scheduler choices before reading values.
Fairness SHALL be the original checked probability fairness set, strictly
ordered by complete canonical record octets with no duplicates. Each record
reuses the shared probability fairness value:
`{fairness_kind,granularity,target:{kind:operation,declaration,name}}`, with
weak/strong kind, whole/each granularity, the actual declaring model type's
structural NodeKey and the existing Identifier. It is NOT the temporal
envelope's `{kind,operation,granularity}` value. The schema names this shared
value `ProbabilityFairnessRecord`; its properties are not certificate-owned
members under [FR-331](FR-331-backend-provider-envelope.md).

An `on each` or conditioned claim SHALL retain its original binding,
instance, activation and [FR-407](../../functional/analysis/FR-407-state-probabilistic-claims.md)
conditioning. A conditional root has exactly `identity`, `objective`, `kind`,
`values`, `conditional`, with `kind = conditional`; its existing
`ratio`, `optimum` or `vacuous` members and role-bound proofs remain
[FR-412](FR-412-probability-certificate.md)'s. A General `long-run` part in
the `post` role, or the `numerator` role when its form is long-run, has exact
values on the rebuilt ABSTRACT graph in the original conditional context,
rather than an ordinary `kind = exact` row set. Its keys retain the original
first-activation history, instance and active phase. These rows SHALL NOT
claim exact concrete continuation values throughout a first-activation
region. Only the whole original initial envelope, starting with all clocks
zero and preserving activation history, is identified with the concrete
semantics by the universal bound and causal limiting family below. It SHALL
NOT be reinterpreted as a newly authored on-origin claim. The other numerator,
denominator and reset roles retain their existing role-specific exact proof
obligations; independently optimized numerator and denominator do not prove
a conditional optimum. Vacuous values are empty and vacuity is rebuilt from
the original activation/fair-continuation relation. Outer conditional roots
carry no component or realization recipe of their own.

### General complete keys and control

The General projection SHALL use FSL FR-196/FR-920's same complete
eight-slot product-key and boundary-region key owner, with the original
`binding`, `instance`, `activation`, discrete state, accumulator and pending
identity/draw. The existing root-indexed reset-process exception of
[FR-412](FR-412-probability-certificate.md) remains owned by that reset part.
KeyText is the existing unpadded base64url of complete JCS key octets;
PostState bodies embed the RAW complete key array. No discovery index,
synthetic field name, clock mask, additional outer slot or arbitrary JSON
monitor is an identity extension point.

The boundary-region model body is exactly
`["boundary-region",discrete,unit,scale,clocks,claimClock,tail,cornerCoordinates]`.
The General corner uses integral LCD base-unit coordinates; no wire
ticks-per-unit member is added. Each clock row retains the existing
`[identity,integer,cap,fractionClass]` shape and its ordinary region meaning.

Every General model-clock identity SHALL be the original authenticated
`clock_place` document with exactly `type = clock_place`, `object`, `field`
and `path`: the existing object reference, declaration field identity and
resolved slot path of a bound Clock argument. Every possible slot is
represented in the existing canonical clock-place order. Inactive slots have
their independently derived canonical zero entry and do not advance. Source
caps include every P, activation and fair-enabled clock atom and close
backward through all possible carries. The full LCD SHALL enumerate all
direct resets AND all nested static `Written::Fresh` reset constants,
including those in collections or behind an unexecuted branch, together with
the existing claim, guard, invariant and Given-support constants.

The claim-clock slot SHALL have a distinct COMMIT alternative
`["commit",B,integer,fractionClass]`, with canonical unsigned decimal strings,
joint ordinary region fraction ranks and the last corner coordinate. Its
cap is `B+1`: B is the least current Given delay in scaled ticks, or zero
for an all-free plan. COMMIT measures elapsed since the CURRENT plan,
starts at zero exactly once, is unaffected by authored resets/carries, and
is removed after the completed operation/race. For a Given plan the lawful
physical wait is at most B and equals B if the original minimum tie includes
a Given identity; a free-only winner finishes strictly before every Given
delay, including when its closure corner equals B. The all-free cap-one
COMMIT has no deadline invariant. Neither the Deadline nor the Elapsed role
may stand in for COMMIT.

The shared native control owner SHALL admit exactly these monitor tuples
for General; arities are closed. `b` is the held Boolean predicate,
`K_ready`, `K_fire` and `K_physical_pre` are complete KeyText references,
`S` is the existing raw canonical Schedule triple, `G` is the complete array
of `[S,delay]` pairs sorted by Schedule with canonical nonnegative integral
scaled delays, and `T`/`R` are sorted distinct Schedule arrays:

```text
["delay-long-run","region-ready",b]
["delay-long-run","region-free",b,K_ready]
["delay-long-run","region-given",b,K_ready,G]
["delay-long-run","region-fire",b,K_ready,G,T]
["delay-long-run","region-wait",b,K_fire]
["delay-long-run","region-tied",b,K_fire,R]
["delay-long-run","region-operation",b,K_physical_pre,S]
```

These are respectively ready, free-wait, given-vector, fire, committed-wait,
tied and operation-pending stages. Fire carries the ORIGINAL full nonempty
minimum tie T and the actual pre-fire region/corner. Wait references that
complete target fire key, without a cyclic self-reference. Tied retains the
immutable fire key and its nonempty remaining due identities, never a prior
tied key; initial PM-2 shares derive from the original ready key and are
unchanged by disabling another identity after a selected operation. Each
actual operation changes data/clocks and reads the new P. Operation-pending
uses the existing canonical pending-transition/current-draw identity, even
for an empty draw vector; its causal post choice follows that public draw.
The given-vector stage makes the ENTIRE Given vector public before ANY
free proposal is selected. A free-wait stage retains its original ready key
and cannot initiate a fresh Given race at its later virtual clocks.

For an inactive on-each instance `b = false` is the canonical inactive
sentinel and P is not evaluated. Only original actual positions evaluate
activation; the first true activation switches permanently to active and
samples P there. Accounting, region, unit-delay, given, draw and dispatch
stages do not create an observation or activate a claim. Held P and the
original activation phase persist across all such virtual stages.

### General causal reconstruction and sharpness

The checker SHALL independently rebuild the whole reachable General graph,
its exact key coverage, actual positions, lawful cells, actions, complete
current draws and post alternatives. Stage actions reuse Identity, PostState,
`["delay"]` and the existing idle action alternatives; there is no anonymous
action or nested macro-policy. A PostState selected after a Given vector
names ONE committed assignment cell. It is not a probability distribution
over free delays. The collection of selected rows SHALL be exactly a
row-factored FreeDelays policy under the existing original causal action
owner: every free identity has a legal proposal, and an all-proposal
completion is chosen after current public Given information and before the
physical wait or any future draw.

Before closure, the checker SHALL establish that each WHOLE legal delay
relation, including strict bounds, invariants and urgency, is nonempty.
It SHALL derive the complete constant law of original current random draws,
causal post alternatives and ordered tie feasibility on each actual typed
region/cell. Endpoint rounding SHALL retain the original minimum T and its
initial identity shares; it SHALL NOT manufacture a tie from equal rounded
numbers. Every original racer and actual no-op observation remains present.

Ordinary region paths SHALL preserve source live-place sets and lawful
invariants before closure. A primitive virtual edge either takes the actual
immediate region successor at abstract duration zero with a shared corner,
or stays in one region at duration one, shifting every unsaturated live
coordinate by one between corners of that region. Saturated coordinates
normalize to `M = cap-1`; an empty or fully saturated plateau retains its
genuine unit elapsed self-loop. Urgency forbids positive physical waiting
even on a zero-duration abstract edge. Authenticated simultaneous old-age
carries precede integer reset overrides; target liveness and ranks are
recomputed, and backward caps prevent a saturated source from becoming an
unsaturated carried target. The checker SHALL establish full-grid integral
resets and a causal bounded geometric error from the ORIGINAL all-zero
initial valuation, including COMMIT. This is not a claim about a fixed
arbitrary later concrete valuation with persistent offsets.

The checker SHALL derive physical source locks and idle continuations
independently. A schedulable zero-elapsed policy cycle is not a source lock.
All-zero end components retain their exits and no invented staying payoff.
Each component's policy rows SHALL select a gain-optimal CORE, which need
not itself be fair or have recurrent actual observations. From every state
of that component, every reachable nonterminal bottom class of the core
SHALL have positive elapsed, and its independently checked recurrent ratio
SHALL equal the component ratio rho. Such a core supplies a candidate
staying ratio only within a component independently established as
accepting for the original observation and fairness obligations through
the cover and approximation construction below. An observation-free core
alone supplies neither acceptance nor a source staying payoff. A
nonaccepting virtual end component contributes only its genuine exits;
independently source-derived terminal idle and lock payoffs retain their
existing meanings. All-action
gain/bias bounds, proper transient routing and bounded potentials SHALL
establish the universal directional elapsed bounds over arbitrary admitted
histories, including zero-elapsed excursions. A feasible bias whose tight
graph has only an improper zero policy does not establish sharpness.

For each accepting fair/observation communicating component, the checker
SHALL independently derive a finite cover using every internal action with
positive probability, and verify the original fairness, recurrent actual
observations and elapsed progress of that cover. The checker SHALL derive
proper finite approximation controllers by mixing the core with that cover:
`pi_delta = (1-delta)*pi_core + delta*pi_cover`, for rational `0 < delta < 1`.
It SHALL establish that the resulting chain is irreducible within that
component, satisfies the original fairness and observation obligations and
has positive elapsed in every reachable nonterminal bottom class. It SHALL
establish that its ratio rho_delta tends to rho as delta tends to zero;
the core's positive denominators and common recurrent ratio are obligations
of this limit, not a consequence of feasible bias alone. Proper top routing
commits finite component memory before this recurrent construction. The
same core/approximation distinction applies in the original conditional
part roles.

For `corner-limit/v1`, the checker SHALL establish causal lawful concrete
families approaching these approximation controllers and hence the original
initial envelope. For each chosen delta it SHALL first establish that
finite approximation controller's OWN positive elapsed rate c_delta, then
choose the geometric error budget eta relative to the desired total error
and c_delta. No rate uniform in delta or over all concrete histories is
presumed. A fair finite controller need not attain rho; an unfair core
alone is not fair sharpness evidence. The supplied recipe carries no epsilon, counter,
clock mask or controller. If any reconstruction or limiting premise is
unestablished, the required General route remains unavailable with the
existing `route-unavailable`/`region-mdp` incomplete result, never a guessed
value or `unsupported` for an admitted form. Transport qualification alone
does not establish these native premises or a numerical proof.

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
`weighted by R` or `weighted by delay`, read `on origin`. Its window clock takes the deadline clock's
slot as `["window", H, w]`: `H` is the scaled horizon `scale · h` and `w` the
scaled time since the activating position. `w` is 0 at position 0, is advanced
by every delay move while the measure is undecided, capped at `H + 1`, is reset
by no step and is frozen once the measure is decided. Its monitor and
accumulator components are FSL FR-196's alternatives, with the monitor's
`remaining` `null`, because the window is the clock and not a count of
positions: the monitor is `["measure", null, phase]` for `steps` and
`accumulate`, `phase` exactly one of `inactive`, `active`, `complete`,
`censored` and `unactivated`, and `["fraction", null, phase]` for the weighted
fraction. For a reward weight, `phase` is `collecting` until the reward of
the step leaving the window's last position has been read and `complete`
after it; the duration-weighted completion rule is below. The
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

For a finite elapsed-window fraction `weighted by delay`, the accumulator
SHALL be `["weighted-fraction", "delay", unit, true_sum, total_sum]`.
The literal `"delay"` distinguishes elapsed duration from a declared reward;
it is not a reward Identifier. `unit` SHALL be the authenticated timed
objective's time UnitId in the existing unit-key encoding. Both sums SHALL
be reduced exact nonnegative rationals in that unit, not scaled tick counts.
The declared-reward array alternative and its existing bytes are unchanged.
This alternative belongs only to a finite elapsed-window fraction; it
creates no untimed measure, expected-reward or long-run certificate family.

While the fraction is collecting, a legal delay contributes its duration
clipped to the part before the window's endpoint to `total_sum` and, when
the predicate holds at the last actual position, to `true_sum`. A delay
creates no position and does not change that predicate reading. A discrete
operation changes the held reading to its actual post-position's reading
and contributes no duration itself. At the endpoint the fraction is complete;
an operation or position exactly there has zero remaining duration. Splitting
a delay into private construction moves SHALL preserve the accumulated
duration and SHALL NOT add predicate observations. A legal quiescent suffix
contributes the remaining window duration using its held reading. A time-lock
before completion retains FR-407's time-lock value, rather than filling a
frozen run's missing duration. A window of zero duration retains two zero
sums and FR-407's undefined zero-weight reading, never a fabricated denominator.

The checker SHALL derive the weighting from the original checked claim and
derive the time unit, elapsed clock, last actual reading, clipped durations,
phase and sums independently. It SHALL reject a Delay accumulator offered
for a reward-weighted claim or the reverse, an unknown weighting literal,
an unauthenticated time unit, or values whose keys differ from that rebuild.
These rules do not change FR-421's admission table or admit a free-delay
claim through the Given digital row.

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
| FR-725-AC-13 | The third disjoint General arm admits only the joint `delay-weighted-long-run`/`region-corner-envelope/v1` discriminator and the closed `corner-limit/v1` realization. It admits the five original optimization spellings and their required directional readings, and shared probability fairness records. Unknown or absent projections, mixed reset recipes, epsilon/counter/mask/controller members, wrong reading/optimization pairs and temporal-shaped fairness records are refused. Both old reset families and ordinary timed forms retain their original bytes and closed recipes. | Test |
| FR-725-AC-14 | General complete keys preserve binding, instance and waiting/active activation, all authenticated clock-place slots and the distinct COMMIT role. The seven closed monitor tuples round-trip through the shared native owner; an unknown stage, wrong arity, model-only key, synthetic clock alias, added key slot, borrowed Deadline/Elapsed role, altered ready/fire reference, omitted/extra Given or original tie identity, changed pending draw or reordered canonical set is rejected by the owner or independent reconstruction. Only PostState embeds a raw complete array; embedded monitor references are KeyText. | Test |
| FR-725-AC-15 | A conditional General certificate retains FR-407/FR-412's original ratio/optimum/vacuous roles and original instance/activation history. Its long-run post or long-run numerator rows are exact abstract values, not exact concrete continuation values throughout a region. An on-origin substitute, separately optimized numerator/denominator, omitted waiting/root-specific reset rows or unproved vacuity is rejected. Workload residual choices select the published workload extremum; inactive held P is false without reading P and virtual accounting stages do not activate or observe. | Test |
| FR-725-AC-16 | Native independent reconstruction admits honest original-source evidence only after strict lawful cells, all-proposal causal completion, complete current-draw/post/ordered-tie law, integral full-grid resets, valid live geometry, source locks/idle, universal elapsed bounds, proper positive progress, fairness/observation coverage and initial-envelope sharpness are established. An omitted premise leaves General unavailable; schema/qualification acceptance alone proves none of these numerical obligations. A zero-policy loop does not become a source lock or a staying payoff. | Test |
| FR-725-AC-17 | A persistent-offset model with setup delta in `(0,1)` has original initial infimum 0 and supremum 1 while concrete continuation gain `1-delta` varies within one region. Honest independently rebuilt General evidence is accepted; asserting a single exact concrete regional continuation, dropping the setup/activation history or changing a bound row is rejected. | Test |
| FR-725-AC-18 | With Given delay 1 and Free delay in `(0,1)`, equal initial identity weights, and the winning operation disabling the other, an original strict Free-only winner rounded to endpoint 1 retains probability 1, not the endpoint-tie value `1/2`. Honest native General evidence retains the original T, current law and COMMIT region; an invented rounded tie, absent loser proposal or removed COMMIT is rejected. | Test |
| FR-725-AC-19 | In the fresh-grid cycle, true phase 0 lasts exactly 1 ms; Grow creates Timer.x at 4500 us and enters false phase 1; Finish at Timer.x = 5 ms after exactly `1/2` ms resets the phase-0 clock and drops Timer. Honest native General evidence has exact ratio `2/3` and LCD 2, with a surviving observed age excluding the reset projections. Omitting/altering the nested Fresh constant, its live clock/place row, or a current law row is rejected. All static nested Fresh constants, including unexecuted branches, enter the independently rebuilt scale. Actual-position clock-P no-op and all-slot identity controls also remain required. | Test |
| FR-725-AC-20 | A single Call receiver has two A identities A0/A1 from nonrandom parameter `n in {0,1}` and one B identity, all Given delay 1, with workload operation weights A = B = 1. A0/A1 set separate flags; B records their conjunction, disables all identities and enters a quiescent idle success tail. Original initial per-identity shares are `1/4`, `1/4`, `1/2`; honest General evidence has long-run success expectation `(1/2)*(1/3) = 1/6`. Recomputing the remaining A operation weight after the first A, yielding `1/4`, is rejected against the original immutable fire law. | Test |
| FR-725-AC-21 | At true state s, A waits 1 and returns to s, B waits 1 and goes to false state t, and C at t waits 1 and returns to s, with strong fairness for B. Honest General evidence for the maximum initial envelope 1 uses the possibly unfair gain-optimal core A at s / C at t and independently established fair approximation controllers. Choosing B at s with any fixed rational probability `0 < delta < 1` has exact ratio `1/(1+delta)`, below 1 and tending to 1; increasingly sparse B/C excursions witness the fair limit. The checker accepts the envelope only after proving fair approximation coverage, proper routing, each controller's positive rate and the causal geometric error bound chosen after that rate. Treating core A alone as fair evidence, claiming a fixed delta controller attains 1, omitting the B/C cover or using an unestablished rate is rejected. | Test |
| FR-725-AC-22 | On the Timer-return model below, honest independently reconstructed General evidence establishes maximum initial envelope 1 using an observation-free positive-elapsed core inside an independently accepting covered component. Every finite approximation retains the original fairness, recurrent actual observations and positive elapsed. Acceptance requires proper routing, positive core denominators, common core ratio and converging approximation ratios; each approximation's own positive rate is established before its geometric error budget. The paired one-way clock-P model has both initial envelopes 0; admitting its virtual waiting core as an independent staying payoff is rejected. Source claims use the legal interior bound `rational(1,2)`. | Test |
| FR-725-AC-23 | On FR-421-AC-15's Given `Send` under its workload, `mean of (fraction holds(c.phase = 1) over [0 ms, 5 ms] weighted by delay) <= 0.5` is refuted with initial value `3/5`, and its `<= 0.6` form is proved with initial value `3/5`; an independent checker accepts their `time-window-measure` certificates. The terminal accumulator is `["weighted-fraction","delay",unit,["3","1"],["5","1"]]`, with the original ms UnitId: phase 0 lasts 2 ms and phase 1 contributes only the 3 ms before the endpoint, not the full 10 ms to reply. Delay subdivisions add no observation, and a post-position exactly at the endpoint adds no duration. Existing reward-weighted certificates of AC-4 retain their bytes and value `3/4`. | Test |
| FR-725-AC-24 | In the same two-step model with Given send delay `1/2 ms`, reply delay `3/2 ms` and window `[0 ms, 5/2 ms]`, the delay-weighted phase-1 fraction is `3/5`. The scale-2 digital product's terminal sums are physical durations `3/2` and `5/2` ms, encoded `["3","2"]` and `["5","2"]`, not tick counts 3 and 5. The final half millisecond in the quiescent phase-2 suffix contributes only to the denominator. A zero-duration window retains sums 0/0 and the existing undefined zero-weight reading; a time-lock before the endpoint retains FR-407-AC-27's value rather than being completed as a quiescent suffix. | Test |
| FR-725-AC-25 | For AC-23's honest certificate, replacing the Delay literal with a declared reward identity, changing either duration sum or the time unit, or replacing its complete phase with collecting fails independent reconstruction. The same Delay keys offered for AC-4's reward-weighted objective are rejected before numerical acceptance. An unknown literal `"elapsed"`, numeric weight, null time unit, added accumulator member, or noncanonical rational is refused as a malformed key; no case produces a numeric proof. | Test |

### FR-725-AC-22

The Timer-return model has one Call initially at phase 0, x = 0 and an
empty Timer sequence of capacity one. There are no Given delays, fairness
or urgency. P is `phase = 0 and x <= 1 ms`. Free Grow requires phase 0 and
x > 0, carries Call.x, sets phase 1 and creates exactly one Timer with
x = 0 and n = 0. The sole time invariant is
`forall(e in ts: e.x <= 1 ms)`. Finish requires phase 1 and
`forall(e in ts: e.x >= 1 ms)`; it restores phase 0, resets Call.x to zero
and drops the Timer, restoring the original discrete state.

For every finite wait of N ms, N > 0, before Grow, the original true observation is
held through N, Grow observes false, and Finish observes true after exactly
one false millisecond. Repeating the cycle has ratio `N/(N+1)`, tending to
1. Native reconstruction preserves every full source post and live clock
row, including Call.x carried at N, the fresh Timer and its removal. The
positive-elapsed waiting core may supply ratio 1 only through the accepting
return component and the required cover and limiting construction. Treating
the core alone as an observing execution, dropping the return detour or a
source-law row, or claiming a finite fixed-N cycle attains 1 is rejected.
Never taking Grow instead requires qualified idle observations at advanced
clocks; its true prefix is finite and its long-run payoff is 0.

The paired one-way model starts with late = false and x = 0, with
P = `not late and x <= 2 ms`. Its only free operation Send requires
`not late and x > 1 ms`, sets late = true permanently and resets x = 0. It has
no invariant, Given delay, fairness, urgency or return to a true-P actual
position. Sending makes P permanently false; never sending eventually reads
P false at qualified idle observations. Both initial envelopes are 0.
Replacing those advanced idle readings with held truth, or admitting the
virtual true-held positive waiting loop without an accepting return
component, is rejected.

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
