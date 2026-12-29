---
id: FR-412
title: "Probability certificate and its checker"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-411
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-201
    type: references
---

# FR-412: Probability certificate and its checker

## Description

When an exact probabilistic provider proves a bound, it SHALL emit a
`ProbabilityCertificate` with exactly the members below, and the checker SHALL
accept it, by re-enumerating the product and checking the stated conditions in
exact rationals with no provider present, before the item settles `proved`.
For the `stationary-survival/v1` profile below, the profile's independently
checked recurrence and accounting replace product re-enumeration only as
specified there; every other exact certificate retains this requirement.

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
| conditional | JsonObject | 0..1 |  |

## Field sources

Type and Multiplicity above were derived from the retained text below. Where that text does not state a value, or states a form the table cannot hold, the row is listed here.

| Field | Derivation note |
|---|---|
| identity | JSON object `{node_id, model, ordinal}`; `proposals/backend-provider-v1/schema.json` `CertificateIdentity` |
| objective | JSON object; `proposals/backend-provider-v1/schema.json` `ProbabilityCertificate.objective` |
| kind | string tag lower, upper, exact, long-run or conditional |
| values | array of `{state, value}` objects; `value` is an exact rational object, or in an expected-reward `exact` proof profile the exact positive-infinity marker `{"positive_infinity": true}`; `proposals/backend-provider-v1/schema.json` `ProbabilityCertificate.values` |
| ranking | array of `{state, rank}` objects; `proposals/backend-provider-v1/schema.json` `ProbabilityCertificate.ranking` |
| policy | array of `{state, choice}` objects; `proposals/backend-provider-v1/schema.json` `ProbabilityCertificate.policy` |
| components | for `long-run`: per component, its value, a gain-bias pair and, under `minimum` or `maximum`, its `policy` rows |
| conditional | for `conditional`: JSON object tagged by `mode`, `ratio`, `optimum` or `vacuous`; `proposals/backend-provider-v1/schema.json` `ProbabilityCertificate.conditional` |


`ProbabilityCertificate{identity, objective, kind, values, ranking, policy,
components, conditional}`:

| Member | Content |
| --- | --- |
| `identity` | The item's obligation identity, the structural `{node_id, model, ordinal}` of FR-418-AC-9, that binds the proof to the exact subject and claim it proves. `node_id` is the canonical structural `NodeId` of FR-201, including recursively nested structural node keys in `path`; the backend-provider-v1 schema defines this as `CertificateNodeId`/`CertificatePathSegment`. This is certificate identity JSON, not a checked-package-v2 wire `NodeId`: checked-package-v2's `PathSegment` remains exactly string, `NodeIndex` or `OperandSlot`, and the checked-package reader reconstructs the canonical structural key from those graph references. |
| `objective` | The target or decided states, the reward, the optimisation, and the claim's fairness set when it states one. The optimisation is `minimum` or `maximum` over every scheduler. Under a workload, it is `workload` when the checker's product has exactly one choice at every state; otherwise it is `workload-minimum` for a `>=` bound and `workload-maximum` for a `<=` bound. The residual choices are the scheduler's free-delay and time-passing choices (a unit delay against the idle delay), so the bound is decided on the corresponding extremum of the choices the workload leaves to the scheduler. Exception: for an `expected-elapsed` form whose least expected time is `+infinity`, `optimization` is `minimum` under every scheduler and `workload` under a workload, regardless of residual choices; `values` and `ranking` are empty and the checker rederives the infinity. The Stationary-survival exact profile has the exact objective members specified below. |
| `kind` | `lower`, `upper`, `exact`, `long-run` or `conditional`. |
| `values` | One value per product state the certificate names, keyed by product state key (FR-411). A finite value is an exact rational object (a dyadic value is an exact rational). An expected-reward `exact` proof profile also admits the exact marker `{"positive_infinity": true}` for a state whose exact expected reward is `+infinity`; no other profile or certificate kind admits that marker. |
| `ranking` | For `lower` and `exact` except the Stationary-survival exact profile, and for `upper` under a fairness set with the optimisation `minimum`: one natural number per named state. A `lower` certificate under a fairness set with the optimisation `minimum` carries none ("Fair minimum"). For an expected reward, `exact` and `upper` carry it and `lower` carries none ("Expected reward"). For `long-run` under a fairness set with the optimisation `minimum` or `maximum` (never under `workload`), and for a long-run bound certificate (`lower` or `upper` carrying `components`), it is the progress ranking of "Long-run certificate wire shape and witnesses": rank 0 at the states of the `components` components, a positive rank at every other undecided state. |
| `policy` | In the fair-minimum (FSL FR-1041), value-bounds (FSL FR-1042) and finite-horizon measure (FSL FR-1043) checker profiles: optional per-state hints, checked by Policy hints below. In FSL FR-201's closed `filament.probability-objective/reachability/v1` exact document profile and the Stationary-survival exact profile: absent, by the corresponding profile rules below; it is not an optional hint there. Outside those five profiles, for `kind` `exact` under minimum or maximum objectives including workload variants and an `optimum` certificate's `post` part: required, with exactly one current action choice per checked undecided state. For the `reset` part of an `optimum` certificate: required, with one choice per waiting state: a transition identity, `{"type": "reset"}`, or with a fairness set a randomized choice over them. |
| `components` | For `long-run` and for a long-run bound certificate: per component, its pair's value (`ρ_C` except that a mixed weighted component carries `ρ_+`), a gain–bias pair and, under `minimum` or `maximum`, its `policy` rows (FR-412 "Long-run certificate wire shape and witnesses"). A mixed weighted component (FR-412 "Weighted long-run under every scheduler") also carries `zero_weight`. One entry per maximal end component (under a fairness set, per maximal fair end component) of the every-action graph the checker rebuilds, reachable from an initial state, whether or not the optimising scheduler enters it: a missing or an extra entry is rejected `malformed` at `{"member": "components"}`. |
| `conditional` | For `conditional`, the certificate of a conditioned reading (FR-407 "Conditioned values"): `{mode: "ratio", numerator, denominator}`, `{mode: "optimum", post, reset}` or `{mode: "vacuous"}`, each part an `exact` certificate of this form. |

A certificate names its states and carries no qualitative sets; the checker
recomputes them.

In the structural `identity`, `model` is the optional domain package that
owns the obligation, not the model referenced as the claim's subject
(FR-479). The member is required on the wire: it is null when no domain
package owns an authored claim, and otherwise that owner's nonempty identity.
Neither omission nor substitution of the subject's model identity denotes
the same obligation.

For an expected-elapsed timed idle-tail policy, the wire SHALL admit the canonical
singleton ProductAction arrays `["enter-idle-delay"]`, `["idle-delay"]` and
`["idle-observe"]`, directly or as alternatives in the existing
`{"type":"randomized","choices":[{choice,probability},...]}` wrapper.
These are FSL FR-196's existing action bodies, not operation aliases. Each
alternative carries exactly `choice` and an exact rational `probability`;
the wrapper carries exactly `type` and at least two `choices`. Extra array
members, unknown idle tags and object-shaped aliases are malformed. The
independent checker SHALL still rederive each action's enabledness and the
timed policy's TS-5 observation/time progress on its original continuation,
with exact positive choice probabilities summing to 1. This derived
admissibility can require a randomized policy without authored fairness.

Every state key in `values`, `ranking`, `policy`, each component's `bias`
and a state-located rejection SHALL preserve FR-411's complete product key:
the `over` binding, the `on each` instance and its activation phase, the
model state key, monitor state and accumulator, including the measure's
activation flag. For the intermediate states of FSL
FR-196 / ADR-028 SCH-2, it SHALL also preserve the pending scheduled
identity and drawn vector. For an exact-only form, the absent monitor and
accumulator remain absent. A model state key alone SHALL NOT stand for
a bounded or intermediate product state.

FSL FR-196 / ADR-028 PR-4 own the complete canonical octet basis:
`["filament.probability-product-key/v1", binding, instance, activation, model, monitor, accumulator, pending]`
in RFC 8785 UTF-8, with every component present and actual None as null,
except that a reset process over more than one canonical initial root uses
the same array followed by `root`, the zero-based index in FR-101's canonical
initial-root order. The component is present in every key of that reset
process and omitted in all other cases; a single-root key and a key without
a reset process retain the original eight-member bytes exactly. A reset
edge returns to the initial state for the key's `root`.
`instance` is the reference of the `on each` object the state is read for
and `activation` is `"waiting"` or `"active"`; both are null for an
`on origin` claim. Two states that differ only in instance or activation
phase are distinct states.
FR-331 transports those complete octets as `ProbabilityProductKey` in
each existing `state` row member and at `{product_key}` in a rejection.
The model is the full canonical simulation-state body;
formula monitors embed the complete parsed FR-338 array. The checker
SHALL admit every component under the actual subject/claim and compare
complete decoded canonical octets. Distinct accumulator values,
digital tail modes, pending action/draw vectors and genuine empty drawn
vectors SHALL remain distinct; None is not a fabricated zero component.

## Checker

The conditional timed delay-weighted long-run family of
[FR-725](FR-725-timed-product-probability-certificate.md) has its own exact
member sets, reset endpoint or General region-corner rows and document-level realization. Its
transported component gain equals its dimensionless ratio value; centered
gain is derived as gain minus value, exactly 0. Its top routing/ranks apply
only before commit, and its causal recipe proves open-endpoint sharpness.
Those conditional rules replace the ordinary gain, stationary-witness and
ranking rules below only for that joint timed family. General's
`region-corner-envelope/v1` rows are exact on its rebuilt abstract graph;
only the original initial envelope is equated with dense-time semantics.
In an original conditional context, a General `long-run` part may discharge
the exact abstract `post` role or the long-run `numerator` role under
FR-725's role-bound universal and sharpness proof, without claiming exact
concrete continuation values throughout an activation region. Its
denominator/reset proofs and original activation history remain governed by
the conditional rules below. Other forms retain
their exact member sets and gain conventions unchanged.

`check_probability_certificate` recompiles the package and re-admits the
subject. Except for the Stationary-survival exact profile below, it
re-enumerates the product through the native transition relation and monitor:
every reachable product state for an `upper`, `exact` or `long-run`
certificate, and the named states and their successors for a `lower` one. It
recomputes the decided states, the `Prob0` and `Prob1` sets, the components
and, with a fairness set, the maximal fair end components (FR-411) by its own
graph code, and checks the conditions below in exact rationals. It solves no
equation and runs no iteration. The Stationary-survival exception replaces
only that generic product enumeration, qualitative-set/component
classification, per-product-state Bellman equations, and finite-horizon
ranking/progress obligations with its source partition, closure, monitor and
recurrence proof below. It does not replace subject/claim identity, admitted
request and source validation, exact wire parsing, comparison to the original
threshold, or FR-203 settlement. It adds no exception for any other profile.

On acceptance, the checker SHALL report the **derived selected policy** to
its local consumer and test caller. This checker-local acceptance report
contains the finite association from each complete probability product key
where the Policy hints rule selects an action to that independently rebuilt
action, whether inferred without a hint or verified from a present hint.
It contains exactly one selected action per such checked undecided
state and retains the action's complete identity: an identity action,
the specific `PostState` choice, or terminal stutter. The consumer can
inspect each selected action and use the association as its checked policy;
selection is not inferred from certificate rows after acceptance. This
report is checker output, outside the wire `ProbabilityCertificate` and
FR-331 result envelope; it defines no new serialized member or action form.
A rejected certificate returns its typed rejection rather than this
acceptance report.

With `F` the one-step operator of the objective (the workload's average; the
minimum or maximum over actions; for `workload-minimum` or `workload-maximum`,
the workload's average over drawn outcomes with the minimum or maximum over
the choices the workload leaves to the scheduler—free delays and time-passing
choices (a unit delay against the idle delay); or the policy's action), and
values fixed at
decided, target and `Prob0` states:

- **Upper**: `F(y) <= y` at every state, so the value, the least fixed point,
  is at most `y`.
- **Lower**: `x <= F(x)` at every named state, and every non-target state with
  `x > 0` has (under the workload, under the policy, or for a minimum under
  every action) a successor with positive probability, `x > 0` and a smaller
  rank; then `x` is at most the value. An unnamed successor counts as the
  objective's least value: 0 for a probability or an expected reward, `−q`
  for FR-411's shifted reward of a quantile, so an unnamed state never
  raises a lower bound.
For an FR-413 subsystem refutation of an unwindowed `eventually`, `always`, or
`until` claim over an `INFINITE-TRACE` subject, the existing `lower`
certificate kind SHALL certify the probability of the claim's violating or
satisfying side under the workload or witness-induced chain, according to the
claim bound. The wire shape remains
`ProbabilityCertificate{identity, objective, kind: lower, values, ranking}`
and the objective remains bound to the original claim; no producer-supplied
target set or qualitative classification is added. The checker SHALL
enumerate the complete reachable finite induced claim-product chain,
including its claim-monitor state. The checker SHALL evaluate each temporal
predicate at its checked claim occurrence, profile, and binding, advance the
claim monitor, and absorb each product state where the monitor has decided:
the decided product state has only its monitor-preserving self-loop for this
analysis. The checker SHALL derive bottom strongly connected components
after this absorption and classify them by the monitor decisions they
contain. A component with an accepting decision is accepting; one with a
rejecting decision is rejecting. For `eventually E`, E decides acceptance;
for `always P`, not P decides rejection; for `A until B`, B decides
acceptance and a state where neither A nor B holds decides rejection. A
component with no decided monitor state is rejecting for `eventually` and
`until`, and accepting for `always`. This order prevents a component from
mixing outcomes that the claim monitor has already decided. These
classifications include implicit terminal stutter and preserve each claim's
predicate and monitor semantics.

For a `greater-or-equal` claim bound `θ`, the checker SHALL define R as the
union of rejecting components and treat R as the targets of an auxiliary
reachability lower check. Every R state has value 1; the named values and
ranks SHALL establish a lower bound on reaching R using the ordinary `lower`
inequalities and progress rule. The checker SHALL independently confirm that
R is closed and has the claim's rejecting classification. The lower bound
`r` refutes `greater-or-equal` only when `r > 1 − θ`. For a `less-or-equal` bound
`θ`, the checker SHALL instead define R as the union of accepting components,
establish a lower bound on reaching R under the same rules, and refute
`less-or-equal` only when `r > θ`. Because
every path in a finite induced chain eventually enters a bottom component,
these target events are exactly the violating sides of their respective
bounds. This role does not change other `lower` certificate meanings or
accept a proof-side certificate as a refutation without FR-413's comparison.

- **Policy hints**: this rule applies only to the **fair-minimum**
  ([FSL FR-1041](ix://agent-ix/filament-spec-language/FR-1041)),
  **value-bounds** ([FSL FR-1042](ix://agent-ix/filament-spec-language/FR-1042))
  and **finite-horizon measure**
  ([FSL FR-1043](ix://agent-ix/filament-spec-language/FR-1043)) checker profiles.
  In these three profiles, no certificate requires a policy member or row.
  The
  checker SHALL independently rebuild the current actions at every
  undecided state it checks: all reachable undecided states for `upper` and `exact`,
  and only named undecided states for `lower`, retaining the lower rule's
  least-value treatment of unnamed successors. Each action is checked against
  its profile's per-state conditions; conditions quantified over all actions
  remain quantified over all actions. Fair-minimum `exact` retains its
  existential tight-action and rank-progress rule below, including AC-13's
  certificates without policy rows.
  Outside these three profiles, the Reachability exact profile below and the
  Stationary-survival exact profile below, whose `policy` is strictly absent
  rather than a hint, for `kind` `exact` under
  `minimum`, `maximum`, `workload-minimum` or `workload-maximum`, including
  the `optimum` conditional certificate's exact `post` part, the checker
  SHALL require `policy` and exactly one current action choice for each
  checked undecided state; it SHALL reject a missing member or missing
  state's choice `malformed` at member `policy`, without inferring a
  replacement action. Each required choice must satisfy the Exact rule's
  equality and applicable ranking conditions. The `optimum` certificate's
  `reset` part requires its policy row for every reachable waiting state,
  with the properness and coverage conditions in Conditional below.
  In the three named profiles, when a checked state's optional `policy` row is absent, the checker
  SHALL accept the per-state conditions exactly when some rebuilt action
  satisfies every applicable condition at that state, including the
  inequality and the ranking condition when required, and SHALL select
  the first such action in canonical product-action order and include it
  in the checker-local acceptance report's derived selected policy defined
  above. One action
  SHALL satisfy all those conditions together; separate actions satisfying
  only the inequality or only the ranking do not suffice. After the
  existing shape and missing-rank checks, if no action satisfies the
  inequality the checker SHALL reject `inequality-fails` at that state;
  if some action satisfies the inequality but none of those satisfies the
  required rank progress, it SHALL reject `rank-broken` there. When a row is
  present, the checker SHALL require its existing `TransitionIdentity`
  choice, or the canonical ProductAction body of an admitted timed idle
  policy, to identify exactly one current rebuilt
  action and SHALL check that action against every applicable per-state
  condition. A nonexistent or ambiguous choice is rejected `malformed` at `policy`;
  a choice failing an inequality or ranking is rejected by the existing
  `inequality-fails` or `rank-broken` rule, even if another action would
  satisfy every condition. Reset choices remain confined to the existing
  conditional `reset` rules. Randomized choices remain confined to those
  rules except for the derived TS-5 timed idle policy above. The rebuilt action set includes
  terminal stutter and distinct `PostState` choices; an absent hint
  requires no fabricated operation or new wire choice form.
- **Exact**: both conditions, with equality.
- **Reachability exact**: for a document in
  [FSL FR-201](ix://agent-ix/filament-spec-language/FR-201)'s closed
  `filament.probability-objective/reachability/v1` exact document profile,
  `policy` SHALL be absent. This is strict absence, not a fourth Policy
  hints profile. The checker SHALL independently rebuild every reachable
  product state and verify Bellman equality `x = F(x)` for the objective's
  `minimum`, `maximum` or resolved `workload` operator at every undecided
  reachable product state, together with the decided-state values and the
  ranking conditions that profile requires. It reads, infers and selects no
  policy. As that profile requires, its `values` and `ranking` cover
  exactly the checker-rebuilt reachable states, and missing rank coverage
  is rejected `malformed` at `{"member": "ranking"}`, not `rank-missing`.
  The soundness condition is this: the undecided product that profile
  admits is acyclic and terminating, as its required ranks attest, so with
  the decided values fixed the Bellman operator `F` has a unique fixed
  point, which is the optimum. Equality `x = F(x)` at EVERY undecided
  reachable state therefore establishes the supplied values as that fixed
  point, the optimum, with no witness policy supplied or inferred. An
  inequality alone, or equality at only some undecided states, does not.
  This exception admits only every-scheduler
  `minimum` `AtLeast` proofs, `maximum` `AtMost` proofs and resolved
  `workload` proofs. It SHALL NOT admit a crossing-bound proof requiring a
  witness policy (`minimum` `AtMost`, `maximum` `AtLeast`). The checker
  SHALL NOT infer or select a witness for such a proof, which keeps the
  unsupported or refusal outcome that otherwise applies to it, unchanged.
  A document in this profile that carries `policy` is rejected under
  Absence below and is not read as a hint. The exception adds no profile,
  AST, discriminator, horizon field or wire member. Shapes outside that
  profile's admitted subsets remain unsupported by it.
- **Finite horizon**: the ranking is the remaining horizon, which the checker
  reads from the monitor state.
- **Finite-horizon measure**: over the product of an accumulate, steps or
  fraction measure (FR-407 "Bounded measures"), the decided states take the
  payoff of the form, which the checker computes from the measure's control
  and accumulator in the state's key: 1 or 0 for a comparison event;
  `[activated and M <= c]` (`M < c` for the `>= c` form) for the numerator
  and `[activated]` for the denominator of a quantile's `ratio` under a
  workload; FR-411's shifted reward `[activated] · ([M <= c] − q)` (or
  `[M < c]`) for a quantile under every scheduler; the completed fraction
  for a mean. Censored counts as above every threshold and an unactivated
  measure as not activated. The ranking is the remaining window. A quantile
  under every scheduler is on the claim's side when the shifted value at the
  initial state is at least 0 for `<= c` (an `exact` or `lower`
  certificate), or below 0 for `>= c` (an `exact` or `upper` certificate),
  or 0 with no activated state reachable from the initial state through
  tight actions, those whose `Q(y, a)` equals `y`.
- **Expected reward**: the same conditions with the reward added to `F`, and
  the states whose value exceeds every finite threshold recomputed by graph.
  In an expected-reward `exact` proof profile, a named state whose exact
  expected reward is `+infinity` SHALL use the exact `value` object
  `{"positive_infinity": true}`. The checker SHALL independently derive whether
  each named state's exact expected reward is finite or `+infinity` from its
  admitted graph and the certificate's objective. The checker SHALL NOT trust
  the marker as evidence. The checker SHALL reject the marker at a finite-valued
  state, or a finite rational at a state it derives as `+infinity`, with
  `inequality-fails` at that state. Lower and upper expected-reward bounds
  retain their existing rational witness semantics. When aggregating multiple
  initial roots, the checker SHALL compare their independently derived
  extended values, with every finite rational below `+infinity`, before
  applying the claim bound.
  The objective, value rows and root identities remain those of the existing
  expected-reward profile; the profile version does not change.
  Bounds swap the roles of the ranking: a `lower` certificate (`x <= F(x)`,
  under every action for a minimum, under the policy for a maximum) needs
  none, since an improper scheduler has value `+∞` and a proper one has a
  unique fixed point that dominates every post-fixed point; an `upper`
  certificate (`F(y) <= y`) carries a properness ranking, every non-target
  state having a successor of positive probability and smaller rank under
  the workload, under the policy for a minimum, or under every action for a
  maximum, because a non-target end component of cost 0 admits the finite
  pre-fixed point 0 although its value is `+∞`.
- **Fair minimum**: with a fairness set and the optimisation `minimum`, let
  `U` be the union of the maximal fair end components of the product
  restricted to the states where the target does not hold (FR-411
  "Reachability"). Values are 1 at target states and 0 at every state of
  `U`. The value is `1 − max Pr(not target until U)`, so the conditions are
  those of that maximum read for its complement. `exact`: at every other
  state `x = min_a Q_a(x)` over every action, and every such state with
  `x < 1` has a tight action (`Q_a(x) = x`) with a successor of positive
  probability and a smaller rank, the states of `U` and the states with
  value 1 having rank 0. `lower`: `x <= Q_a(x)` under every action, with no
  ranking, since a pre-fixed point of the maximum dominates it. `upper`:
  `Q_σ(y) <= y` under the policy and the same progress under the policy
  toward `U` and the states with value 1, so the policy reaches them almost
  surely and a fair continuation exists from each. With a fairness set and
  the optimisation `maximum` the conditions are those without a fairness
  set, because the supremum over fair schedulers is the maximum and a
  scheduler attaining it continues fairly once its value is decided.
- **Long-run**: per component, the gain–bias pair satisfies the multichain
  optimality equations for the reward `R · ([P] − ρ_pair)`, where `ρ_pair`
  is `ρ_+` for a mixed weighted component and `ρ_C` otherwise, with gain 0,
  as equalities under the component's policy and as inequalities over every
  action, plus an `exact`, `lower` or `upper` certificate for the expected
  component value.
- **Conditional**: for a conditioned reading (FR-407 "Conditioned values").
  The checker rebuilds the activating states, the states from which
  activation is reachable and the reset process itself, by its own graph
  code; no part of the certificate supplies them.
  An independently proved optional physical-lock end while Waiting, as
  [FR-421](../../functional/temporal/FR-421-check-probabilistic-timed-claims-exactly.md)
  "Optional ending under a workload" states, makes Reset an additional
  eligible choice even when first activation remains reachable. The checker
  SHALL retain every original outgoing action and check the same properness
  and root-specific coverage as for other optional Reset choices. Under a
  workload this competing end is residual nondeterminism, including when all
  racing delays are given: the conditional role is `optimum` with
  `workload-minimum` or `workload-maximum`, not `ratio`. A selected policy
  does not establish physical lockhood or absence of a residual choice.
  - `ratio`, only under the objective `workload` (a workload that leaves no
    choice): `numerator` and `denominator` are `exact` certificates over the
    same Markov chain, for `Pr(E and act)` (or `Ex(X · [act])`) and for
    `Pr(act)`, the reachability of the first activating states. Each passes
    its own conditions. At each initial state the certified value is the
    numerator's value over the denominator's; where the denominator is 0 the
    checker confirms by its own graph search that no activating state is
    reachable, and that instance holds vacuously.
  - `optimum`, under `minimum`, `maximum`, `workload-minimum` and
    `workload-maximum`: `post` is an `exact` certificate of the form's
    optimal value from every first activating state, over the product read
    from activation on. `reset` is an `exact` certificate over the reset
    process the checker rebuilt. It names waiting states only, and each
    terminal copy of a first activating state carries no row and takes
    `post`'s value at that key. `reset` is checked over proper schedulers,
    those that reach a terminal state with probability 1, with no `Prob0`
    or `Prob1` set computed in the reset process.
    - Its `values` satisfy `x <= F(x)` for a minimum, or `F(y) <= y` for a
      maximum, at every waiting state under every action, the reset action
      included.
    - Its `policy`, one choice per waiting state, attains them with
      equality.
    - Its `ranking` gives every waiting state a successor of positive
      probability under the policy with a smaller rank, so the policy is
      proper.

    `values`, `policy` and `ranking` each cover exactly the waiting states
    the checker rebuilt as reachable from the initial states, one row each.
    If that reset process has multiple canonical initial roots, coverage is
    per root: each reachable waiting state has a row for each root, whose
    complete FR-196 state key in the existing `state` member includes that
    root. Rows for otherwise identical waiting states from distinct roots
    therefore coexist. The checker rebuilds each reset edge to the initial
    state named by that row's root and checks each root-specific value
    inequality, policy equality and ranking progress independently.
    The rule that an unnamed successor counts as value 0 does not apply to
    `reset`: a waiting state with no row would let a maximum ignore a
    successor of high value. A missing, extra or duplicate row is rejected
    `malformed` at the incomplete member (`values`, `policy` or
    `ranking`), before any arithmetic, because coverage is a property of
    the certificate's shape and not of one state's value.

    A value reached only by staying in a waiting end component forever,
    such as 0 for a minimum, therefore never passes. The certified value is
    `reset`'s value at each initial state from which activation is
    reachable; at any other initial state the checker confirms vacuity by
    its own graph search.
  - `vacuous`: for a reading in which every instance is vacuous. It carries
    no parts and an empty `values`. The checker accepts it exactly when its
    own graph search finds no activating state reachable from any initial
    state, and under every scheduler with a fairness set none from which a
    fair continuation exists.

  A policy choice in `reset` is a transition identity, `{"type":
  "reset"}` (the reset process's step back to the initial state), or
  `{"type": "randomized", "choices": [{choice, probability}, ...]}` over
  two or more of those with exact positive probabilities that sum to 1.
  Without a fairness set a deterministic memoryless proper policy attains
  the optimum, so a randomized choice is never needed there and is
  rejected `malformed` at `policy`. With a fairness set the attaining fair
  policy may have to mix its choices inside a fair end component, as
  FR-413's fair witness does. So a randomized choice is admitted then, and
  the checker applies its weighted operator and checks the fair-end-
  component condition on the chain it induces.

The checker accepts a certificate that meets its conditions and puts the
initial state's value on the claim's side of the threshold: `lower` for a
proof of `>= θ` or `> θ`, or a refutation of `<= θ` or `< θ`; `upper` for a
proof of `<= θ` or `< θ`, or a refutation of `>= θ` or `> θ`; `exact` and
`conditional` for either, except that a
Reachability exact document is admitted only for that rule's proof
directions. A `conditional`
certificate is on the claim's side when its certified value is, and a
`vacuous` one is on the side of a proof. A `value-bounds` proof (FR-411)
carries a `lower` and an `upper` certificate; the one on the claim's side
meets this rule, and the other is checked by its conditions alone, so that
both ends of the reported interval are certified. A `lower` proof found on a
partial product (FR-411) is the one exception: it carries no `upper`
certificate, and its basis says `exploration: "partial"` and reports the
objective's least upper bound (FR-331). It refuses a certificate whose
`identity` differs from the item's with `invalid_runtime_input`/`conflicting-identity`.
A rejected certificate settles the item `inconclusive`,
`certificate-rejected{rule, at}`, `at` the complete product state key where
it failed, preserving the same components as the certificate's keys
(FR-411, FR-331): rule `inequality-fails` where an
upper, lower, exact or long-run condition above fails; at an initial state
where a `ratio` denominator is 0 although activation is reachable from
it, or where a `vacuous` certificate is offered and an activating state is
reachable; for a `conditional` certificate, the first failing part, checked
in the order `numerator`, `denominator` or `post`, `reset`, with that
part's own rule at `{product_key, part}`, `part` naming the failing part;
`rank-broken` also where a `reset` policy state has no successor of
positive probability under its choice with a smaller rank; `rank-missing` at a
named non-target state with `x > 0` and no rank; `rank-broken` at such a state
with no successor of positive probability, `x > 0` and a smaller rank; and
`threshold-missed` at the initial state when its value is not on the claim's
side of the threshold;
a checker stopped by a budget settles `incomplete`, `limit-reached` naming
the budget. The checker runs under the request's budgets; its cost is the
re-enumeration plus one pass over the edges.

### Long-run certificate wire shape and witnesses

A `long-run` certificate carries exactly one `components` entry per maximal end
component of the graph the checker rebuilds from every enabled action of every
product state reachable from an initial state (under a fairness set, per
maximal fair end component of that graph), whether or not the optimising
scheduler enters it. A non-mixed component has exactly the following shape;
a mixed weighted component additionally requires the existing `zero_weight`
object specified in "Weighted long-run under every scheduler":

```json
{"value": "<ρ_pair>", "gain": "<g>", "bias": [{"state": "<key>", "value": "<h>"}],
 "policy": [{"state": "<key>", "choice": <choice>}]}
```

Here `ρ_pair` is `ρ_+` for a mixed weighted component and `ρ_C` otherwise.
For a mixed component, `ρ_C` is computed only for the combination step and
is not this row's transported `value`. The required `zero_weight` carries
its separate scalar `ρ_0`, bias and witness policy. `value`, `gain` and each
bias `value` are exact rationals, and `state` is a product state key
(FR-412 "Field sources"). `policy` is present exactly when
the objective's optimisation is `minimum` or `maximum`, whatever the
fairness set (FR-411 "Long-run fractions"), and strictly absent under
`workload`, where no choice exists. A component's `policy` has one row for
every state of the component, each `choice` the action that state takes
(the same `choice` shapes as the top-level `policy` rows of "Policy hints",
a transition identity, a post-state choice, or the terminal action below). The checker rebuilds the
component, recomputes every action at every state of it, and checks, for the
reward `R · ([P] − ρ_pair)` (with `R = 1` unweighted, the delay weight under
`weighted by delay`, FR-407), the following at every state `s` of the
component with gain `g` and bias `h`:

- **Equalities under the component's policy.** `g + h(s) = r(s, a_σ) + Σ
  P(s' | s, a_σ) · h(s')` for the action `a_σ` the policy row names, with
  `g = 0` at the accepted `ρ_pair`, exactly (no tolerance);
- **Inequalities over every action.** `g + h(s) >= r(s, a) + Σ P(s' | s, a) ·
  h(s')` for every action `a` of `s` under `maximum`, and `<=` under
  `minimum`, so the pair is the optimum and not only a solution of the
  policy's chain.

A missing component policy under `minimum` or `maximum`, a row for a state
outside the component, a duplicated row, a choice that names no action of its
state, or a `policy` under `workload` is rejected `malformed` at
`{"member": "policy"}`; a failing equality or inequality is rejected
`inequality-fails` at the state. Components are in ascending order of their
least state key. A component's pair never reads another component's.

Where a policy row is required, including a component's `policy` and a
`zero_weight.policy`, its terminal choice SHALL be the existing FSL FR-196
ProductAction singleton body `["terminal-stutter"]`. The checker SHALL admit
that choice exactly when the independently rebuilt product enables no other
action at the row's state, under FSL FR-201's terminal definition. It SHALL
derive terminal enabledness from the rebuilt model, never from the row. A
terminal choice at a state with another enabled action, or any other choice at a
terminal state, SHALL be rejected `malformed` at `{"member": "policy"}` as a
choice naming no action of that state. A missing row at a terminal state
SHALL remain `malformed` at `{"member": "policy"}`; the one-row-per-state
coverage rule has no terminal exception. The terminal body is neither an
idle action nor an admitted alternative inside a randomized choice. It does
not change the weight rules below: a zero-reward terminal singleton uses the
main unweighted pair and no `zero_weight`, by the all-zero-component rule.

**The every-scheduler refutation witness.** For a long-run claim under
`minimum` or `maximum` over every scheduler, with no fairness set, the
refutation uses [FR-413](FR-413-probabilistic-counterexample.md)'s existing
`ProbabilisticCounterexample.scheduler` and subsystem `evidence`. Its
`WitnessScheduler.entries` name the actual deterministic stationary choice
at every undecided state reachable from the selected initial state under
that scheduler. The evidence is a `long-run` certificate over the induced
chain, not the proof over the every-action graph. Its component coverage and
policy equations are checked on that chain; a zero-weight bottom class
takes its unweighted fraction. No new certificate or witness member is added.

The positive-attaining `components[].policy` of a mixed-component proof
certifies `ρ_+`; it does not replace the refuting scheduler when the
violating value is attained by a zero-weight sub-component. Transient
routing to the selected zero-weight witness belongs to the actual
`WitnessScheduler`, not to `zero_weight.policy`. The latter remains
restricted to the witness's own zero-weight staying actions. The checker
rebuilds the chain induced by the actual scheduler, derives its bottom
components and stationary values by its own exact solve, and accepts a
refutation only when the induced long-run value violates the bound. A choice
that names no action of its state, a missing row for a reachable undecided
state, or a randomized row is `malformed` at `{"member": "policy"}`; an
induced value meeting the bound is `inequality-fails` at the initial state.
For `TwoLoop` initially at A, the minimum refutation stays at A and has value
0; the maximum refutation takes A to B and then stays at B and has value 1.
The alternating positive-attaining proof policy has value 1/2 and refutes
neither inclusive bound at 1/2. No row of the witness is history dependent,
since a stationary deterministic scheduler attains the optimum of a long-run
fraction. Under a fairness set the
same witness shape is accepted only when every bottom component of the induced
chain is fair for the set, which the checker decides by its own recomputation
(FR-411); an unfair induced chain is rejected `inequality-fails` at the initial
state. The fair infimum or supremum need not be attained (FR-411), and then no
witness exists and the refutation is a `lower` or `upper` certificate instead.

**Component coverage.** A missing entry, an extra entry (a set of states that is
not a maximal end component of the rebuilt graph, or that is not fair under the
fairness set), two entries for one component, and entries out of the ascending
order are each rejected `malformed` at `{"member": "components"}`, before any
equality or inequality is checked.

**Long-run combination values.** For a `long-run` proof of a `minimum` or
`maximum` objective, `values` has one value at every reachable undecided
product state, including states in components. Within each component `C`, all
states have the same value `v_C`. The checker compares this value with the
component optimum `ρ_C` and with the expected successor value for every enabled
action that exits `C`: under `minimum`, `v_C <= ρ_C` and `v_C <=
Σ P(s' | s, a) · values(s')`; under `maximum`, `v_C >= ρ_C` and `v_C >=
Σ P(s' | s, a) · values(s')`. At least one option must attain `v_C` by exact
equality: staying at `ρ_C` or taking an exiting action. If any component state
has a different value, a comparison fails, or no option attains the value, the
certificate is rejected `inequality-fails` at the component state (the first
component state for a missing attaining option). For each reachable undecided
state outside the components, `values(s)` equals the minimum or maximum,
respectively, of `Σ P(s' | s, a) · values(s')` over all enabled actions. A
failed equality is rejected `inequality-fails` at that state. These conditions
make the values the exact quotient solution, including the choice between
remaining in a component and taking an exit; fixing every component state to
`ρ_C` alone does not certify that choice.

**The progress ranking of a fair long-run.** A `long-run` certificate for a
claim that carries a fairness set, under `minimum` or `maximum`, carries
`ranking` (the member of "Field sources"), one natural number per reachable undecided product state: 0 at
each state of a `components` component and a positive rank at every other state. It
exists because the combination step (the expected component value reached) is a
reachability value over the states outside the components, and over a cyclic
unfair region plain Bellman equality admits spurious fixed points that a fair
scheduler never realises. The checker requires, in addition to the equalities
and inequalities above: rank 0 exactly at the states of the `components`
components (a ranked state of a component with a nonzero rank, or an unranked
state outside them, is rejected `rank-missing` at the state); and at every
ranked state outside the components, under `maximum` for the action of the
state's top-level `policy` row and under `minimum` for every enabled action,
a successor of positive probability with a strictly smaller rank (a state
without one is rejected `rank-broken` at the state). A `ranking` on a
certificate without a fairness set, or under `workload`, is rejected
`malformed` at `{"member": "ranking"}`; a missing `ranking` where required is
rejected `rank-missing` at the first unranked state. The ranking is the same
progress property as the fair-minimum profile's (FSL FR-1041), over this
certificate's state set.

**The fair refutation without a fair deterministic witness.** When the fair
infimum or supremum of a long-run fraction is not attained (FR-411), the
refutation of the bound is a certificate of `kind` `upper` (refuting
`>= t` by a bound `y < t` on the fair infimum) or `lower` (refuting `<= t` by
a bound `x > t` on the fair supremum) over the long-run objective. It carries
`components` exactly as above (each transported `value` is `ρ_pair`: `ρ_+`
for a mixed weighted component and `ρ_C` otherwise, with its gain–bias pair
and `policy`; a mixed component also carries `zero_weight`), and `values`,
`ranking` and top-level `policy` over the states outside the components.
Each component state's value is fixed at its component optimum `ρ_C`.
For a mixed component this is the combined value computed by "Weighted
long-run under every scheduler", not its transported `ρ_+`. The checker
accepts an `upper` when `F(y) <=
y` at every state outside the components and `y` at the initial states is on
the refuting side of the threshold, and a `lower` when `x <= F(x)` at every
named state with the ranking above, with `F` the one-step operator of the
objective; a value that is not on the refuting side is `threshold-missed` at
the initial state, and the component and ranking failures reject as above.
It is accepted only for an objective under a fairness set whose deterministic
witness does not exist: a fair deterministic witness whose induced chain is
fair is the witness of the previous paragraph and is preferred, and a bound
certificate offered where the witness exists is accepted when it checks.

**Weighted long-run under every scheduler.** `weighted by delay` over a timed
subject takes each step's delay as the weight, and `weighted by R` takes the
checked per-action weight `R(s, a)` of the claim (the weight unit FSL FR-199
checks for a workload, here read per enabled action). Both use the witness and
component shapes above with the reward `R(s, a) · ([P] − ρ_pair)`, where
`ρ_pair` is `ρ_+` in a mixed component and `ρ_C` otherwise; an action's
weight is the weight of the step that leaves its state. For a component `C` the checker derives, by its own graph code and from the checked weights: the staying actions `A_C(s)` of each state (the actions all of whose successors lie in `C`); an action's weight is 0 when every successor draw of it has weight 0. It derives the **zero-weight sub-components** of `C`, the maximal end components of the graph of the weight-0 actions in `A_C`, and for each such `Z` its staying actions `A_Z(s)`, the weight-0 actions of `A_C(s)` all of whose successors lie in `Z`. A state of `C` in no zero-weight sub-component belongs to none, even when every action it has is of weight 0. Under each scheduler, almost surely a behaviour that stays in `C` either takes an action of positive weight infinitely often and has its weighted reading, or from some step on takes only actions of one `A_Z` and has the unweighted reading of that suffix (FR-411, FR-407 "Directional long-run readings"). So the value of `C` is the smaller under `minimum`, and the larger under `maximum`, of the optimal weighted ratio `ρ_+` over the end components of `C` that hold an action of positive weight, and the optimal unweighted fraction `ρ_0` over the zero-weight sub-components.

- A component with no staying action of positive weight is its own single zero-weight sub-component. Its entry is the unweighted gain–bias pair (FR-411) with `value` its unweighted fraction, and it carries no `zero_weight`.
- A component with no zero-weight sub-component carries no `zero_weight`, and its entry is the weighted pair of the shapes above.
- A component with a staying action of positive weight and at least one zero-weight sub-component is **mixed**. Its entry carries:
  - **The weighted pair**: `value` `ρ_+`, `gain`, and `bias` and `policy` each with one row for every state of `C`. The equalities hold under the policy at every state of `C`, and the inequalities hold over every action of `A_C(s)`, for the reward `R(s, a) · ([P] − ρ_+)` with gain 0 at `ρ_+`. The checker also recomputes the recurrent classes of the chain the policy induces on `C` and requires at least one of them to select, with positive probability, an action of positive weight. A policy whose recurrent classes are all of weight 0 meets the equalities for every `ρ_+`, so this condition is what makes `ρ_+` attained. Without such a class the certificate is rejected `inequality-fails` at the least state key of `C`.
  - **`zero_weight`** `{"value": "<ρ_0>", "gain": "<g>", "bias": [...], "policy": [...]}` for the unweighted reward `r_0(s) = [P](s) − ρ_0`, with gain 0 at `ρ_0`. Its `bias` has one row for every state of every zero-weight sub-component of `C` and no other row, in ascending state-key order. Its `policy` has one row for every state of exactly one zero-weight sub-component `Z*`, the witness, and no other row, each `choice` an action of `A_{Z*}(s)`. The checker requires:
    - at every state `s` of every zero-weight sub-component `Z` and every action `a` of `A_Z(s)`, `g + h(s) <= r_0(s) + Σ P(s' | s, a) · h(s')` under `minimum` and `>=` under `maximum`;
    - at every state of `Z*`, equality for the action of its `policy` row.

    No other action enters: neither an action of positive weight nor a weight-0 action that leaves its `Z`. The inequalities put every zero-weight sub-component's optimum on the optimiser's side of `ρ_0`, and the equalities show a stationary policy inside `Z*` whose every recurrent class has unweighted fraction `ρ_0`; so `ρ_0` is the minimum (maximum) over the zero-weight sub-components of their optimal unweighted fraction. The two pairs may name the same states; each reads only its own `bias`.
- The component value `ρ_C` used by the combination step ("Long-run combination values") is `min(ρ_+, ρ_0)` under `minimum` and `max(ρ_+, ρ_0)` under `maximum` for a mixed component, and the pair's `value` otherwise. It is computed by the checker and never carried.

The following are rejected `malformed` at `{"member": "components"}` before any equation is checked: a `zero_weight` member on a component that is not mixed; its absence on a mixed component; a `zero_weight.bias` row for a state outside the zero-weight sub-components; a missing, duplicated or out-of-order `zero_weight.bias` row; and a weighted-pair `bias` that does not cover `C` exactly in ascending state-key order. Separately, `zero_weight.policy` rows must be in strictly ascending state-key order and cover exactly one zero-weight sub-component. A missing, duplicated or out-of-order policy row, a policy state set that is not exactly one zero-weight sub-component, or a `choice` outside `A_{Z*}(s)` is rejected `malformed` at `{"member": "policy"}`. A failed inequality or equality of either pair, or a gain other than 0, is rejected `inequality-fails` at the state. No weighted claim settles
`unsupported` for naming `Every`, for a delay weight or for an action weight.

**Replay of an initial-state verdict.** A refutation whose verdict is decided
at the initial states (an `always P` claim whose initial state does not
satisfy `P`, an `eventually` claim whose event cylinder is empty) is
refuted by the `lower` certificate on the absorbed initial state, the
accepting or rejecting union FR-412-AC-25 derives, and never by a path set.
A cycle in the raw graph, reachable from an initial state or not, SHALL NOT
refuse the replay: the item settles `refuted` with that certificate, no
path-set search runs and no path-set evidence is emitted, and the cyclic
induced chain beyond the decided states is checked by the bottom-component
rule of FR-412-AC-25, ranked `lower` certificates over cyclic chains included
(FR-412-AC-24, FR-412-AC-25). Only the fair-minimum profile (FSL FR-1041)
requires an acyclic order of the graph it is given; a ranking part of that
profile over a cyclic graph is rejected `inconclusive`, `certificate-rejected`
with rule `malformed` at `{"member": "ranking"}`, and that rejection leaves
the initial verdict unchanged. No other profile is refused for a cycle.

### Stationary-survival exact

FSL FR-741's required `stationary-survival/v1` route uses the versioned
objective profile `filament.probability-objective/stationary-survival/v1`.
This profile is admitted only for the fixed Even workload and the
origin-event-position `always[0,n]` state predicate described by FSL FR-741.
The top-level `ProbabilityCertificate` remains
`{identity, objective, kind, values, ranking, policy, components, conditional}`;
this profile adds no top-level member or alternate result envelope.

The request has two independent FR-741 selectors. The string
`options.exact_probability_route` selects execution (`product/v1` or
`stationary-survival/v1`). The string
`options.exact_probability_evidence` selects evidence (`expanded` or
`stationary-survival/v1`). Omission defaults only the selector that is
omitted: route omission means `product/v1`; evidence omission means
`expanded`. The complete compatibility matrix is:

| Execution selector | Evidence omitted | `expanded` | `stationary-survival/v1` |
| --- | --- | --- | --- |
| Omitted | Product, expanded | Product, expanded | Unsupported |
| `product/v1` | Product, expanded | Product, expanded | Unsupported |
| `stationary-survival/v1` | Stationary, expanded | Stationary, expanded | Stationary, compact |

Only the final cell permits this compact profile. An explicit `expanded`
preference always requires the legacy expanded certificate, including for
stationary execution. An incompatible pair is refused as `unsupported` at
the selected form before construction, with no alternative proof, numeric
entry, or product retry. The selectors leave the aggregate `required` flag,
claim identity, and independent verification obligation unchanged. FR-741's
selector admission remains authoritative: a non-string selector value
(including null) refuses the whole request at the request stage; for a
well-typed string, a missing prerequisite or unknown spelling/version
refuses only the affected item in route-then-evidence order. FR-412 defines
no additional request field or override.

For the compact form, `objective` SHALL contain exactly `profile`,
`optimization`, `horizon`, and `recurrence`. `profile` SHALL be the exact
version string above, `optimization` SHALL be `workload`, and `horizon` SHALL
be the original nonnegative integer `n`. `recurrence` SHALL contain exactly
`survival`, `squares`, `products`, and `accounting`. Each numeric entry in
`survival`, `squares`, and `products` SHALL be an existing FR-412 wire
`Rational` object: exactly `{numerator, denominator}`, with canonical integer
strings and positive denominator, reduced to lowest terms. No numeric string,
JSON number, or alternate rational encoding is admitted. `survival` SHALL be
the reduced rational 9999999/10000000. `squares` SHALL be an array of the
exact successive squares of `survival`, one `Rational` per entry, in
increasing exponent order `2, 4, 8, ...` through the greatest power of two
not exceeding `n`. `products` SHALL be an array of `Rational` accumulators,
one after each set bit of `n` processed from least-significant to
most-significant; the accumulator starts at rational 1, multiplies by
`survival` for bit 0, and by the square for exponent `2^i` at bit `i>0`.
For `n=0`, both arrays are empty and no arithmetic operation is performed.
Object-member order is RFC 8785 canonical JSON order, independently of these
semantic array orders; array order is significant and SHALL be exactly the
order just specified. No other field, ordering, or omitted intermediate is
admitted.

`accounting` SHALL be exactly
`{"profile":"filament.probability-accounting/stationary-survival-reference/v1"}`.
This version names the reference ordered-accounting rule below; it is not a
producer assertion of measured work or an allowance to skip a reference
operation. `kind` SHALL be `exact`. `values` SHALL contain exactly one row:
the complete FR-411 product key of the one initial state and the exact
Rational `survival^n`. `ranking`, `policy`, `components`, and `conditional`
SHALL be absent.

The checker SHALL apply deterministic refusals before arithmetic. An unknown
request selector spelling/version is the FR-741 item-local
`invalid_runtime_input/invalid-value` at the full offending option path; a
non-string selector is the FR-741 request-wide type refusal. A known but
incompatible route/evidence pair or incompatible claim/source is refused as
`unsupported` at the FR-741 selected form. An unknown `objective.profile` is
also `unsupported` at that selected form. A missing, extra,
duplicate, malformed, or incorrectly ordered objective, recurrence, or
accounting member is `malformed` at its owning FR-331 certificate member
(`objective` or `values` as appropriate); an unknown or incompatible
recurrence accounting profile is `malformed` at `{member: "objective"}`. A
wrong `kind` is `malformed` at `kind`. Missing,
extra, duplicate, malformed, or noncanonical rational entries and arrays of
the wrong length/order, or a well-formed horizon/optimization that differs
from the admitted request is `malformed` at `objective`. A well-formed
Rational in `survival`, `squares`, or `products` that has the right shape but
the wrong source-derived or recurrence value is `inequality-fails` at the
admitted initial product key. In `values`, an
incomplete or malformed product key, or a structurally valid key that is not
the sole initial key, is `malformed` at `values`. A structurally valid,
complete initial key paired with a well-formed but false Rational is
`inequality-fails` at that initial product key. These checks run before
arithmetic when the refusal class is structural. The `inequality-fails`
locus is always FR-331's complete probabilistic product-state locus
`{product_key}`, never a certificate-member locus.

For `n=0`, the independent checker SHALL establish only the admitted subject
and claim identity and read the initial state's predicate. If it holds, the
profile defines the reference endpoint as the exact rational 1 and accepts the
single root row with value 1. It SHALL NOT inspect any action, draw,
distribution, successor, failed-state closure, or recurrence operation.
Unequal or malformed unused action distributions do not change this endpoint.
The `n=0` executable event programs are initial-only controls, separately
derived by producer and checker from their own owners. Each includes request
and certificate/source admission, applicable owner-boundary cancellation
polls, dispatch entry and its counter update, subject/claim identity, complete
initial key admission, initial predicate evaluation, the exact-one result
check, proof-row and result admission/publication checks, and the required
final poll. It excludes outgoing transitions, actions, draws, distributions,
successors, failed-state closure, recurrence arithmetic, full product
construction, solver, topology, and terminal sweep. The accounting tests
inject cancellation and owner denial immediately before and after every
initial-only poll and operation, and compare the complete producer and
checker observable prefixes, partial charges, typed stop and locus. An
initial-only denial or cancellation is preserved; it is never bypassed by
the constant result 1.

For `n>0`, the checker SHALL independently recompile and re-admit the
original source and claim. It SHALL reconstruct the complete finite source
partition, prove all initial states are included (the admitted profile has
one), and check the fixed Even workload, the two equally weighted action
distributions, their matching draw identities and normalized masses, and the
healthy and failed successors. For `n=1`, it SHALL not read an outgoing
failed-state guard. For `n>=2`, it SHALL also prove failed-state closure:
the failed state disables both actions without evaluating either
postcondition. Every healthy draw SHALL return to the identical complete
initial model state. If a quotient is ever used, the checker SHALL prove its
equivalence relation over complete states and prove the class closed under
every admitted draw with the same distributions; labels or matching first
successors alone are insufficient. The checker SHALL rederive the
origin-event-position monitor and terminal behavior, including FR-187's unit
terminal stutter; after closure, the false-extension monitor remains
rejecting.

For `n>0`, the checker SHALL derive `survival` from the admitted source,
verify each square and each accumulator product exactly, and require the
final accumulator to equal the single `values` row. It SHALL independently
reconstruct the versioned reference-accounting trace from the admitted
request, source, and canonical certificate bytes. The producer's accounting
program and the checker's accounting program are distinct immutable programs,
each generated from that actor's pinned reference enumeration and owner calls;
producer events do not authorize skipping checker events. Each ordered leaf
identifies the reference operation, ordinal and subposition, source locus,
required incoming state, success-state transformation and exact failure-state
transformation. The program includes every applicable dispatch entry and
required cancellation poll; dispatch/candidate counters and their limit
checks; range construction, selection and value advancement; source and
monitor observations; allocation, reserve, resize, transfer and release by
owner; proof-row publication or rejection; continuation boundaries; and
successful and typed-failure exits. It preserves dispatches that occur
before a candidate denial and any resulting counter distinction.

For each independent owner and shared aggregate owner, each program SHALL
account for cumulative use, final live-byte delta, maximum and minimum
intermediate live-byte delta, and the ordered state transformation. Budget
checks use the actual incoming live amount, including temporary reserve-then-
release sequences, and reproduce the reference owner's saturation and
overflow behavior. A compressed concatenation or repeated-template summary
may skip a leaf only when the summary proves those values and ordered state
transformations exactly. If a summarized subtree can fail, replay SHALL
descend left-to-right; after each successful prefix it applies that prefix's
state transformation and continues. At the failing leaf it SHALL invoke the
original owner operation with the reconstructed operands and incoming state,
so the precise partial charge, typed denial, source locus, and diagnostic are
the reference result. The same rule applies to numeric operation sites whose
limb lengths, GCD path, reservation size, or lifetime overlap depends on
actual digits: execute them with their original funding hooks unless that
specific reduction is proved.

The producer event program SHALL preserve the ordinary builder's ordered
visits (for `n>0`, `n+2` state and `9n` edge or admission visits), solver
zero-time refinement (`12n+3`), topology (`10n+4`), values/mass/prefix
(`9n+2`) charges, terminal sweep, and retained product-key, topology and
reverse-value storage, plus its `n=0` initial-only control. In
source/reference order it includes initial and layer admission, the two
action distributions, each draw and zero term, normalized mass, terminal
values, half-term and prefix arithmetic, stored results, topology, terminal
sweep, comparison, arithmetic scratch and result-storage leases. Each Exact
arithmetic site uses the admitted Exact semantics for normalization and
cross-cancellation. The fixed-Even producer summary SHALL derive each
stationary term as its normalized rational coefficient times `survival^k`,
enumerate the finite changing-cancellation prefix, and derive the stabilized
numerator/denominator forms and zero/equality/parity branches. Bit-length
comparisons use exact capped powering. At each predicted first failure the
program reconstructs exact preceding operands and runs the boundary operation
normally. No logarithmic estimate or unchecked high-water estimate may
authorize skipping work.

The S6a checker event program is derived separately and SHALL replay, in
checker reference order, admission of the supplied value and each arithmetic
operand, occurrence counts, zero-product skips, equality-dependent doubling
or general addition, each prefix check and the final poll. It independently
derives arithmetic operands and branches from admitted source, request and
certificate bytes. It SHALL NOT charge or claim the producer's builder,
topology, terminal-sweep, or retained-backward-vector visits as checker
events. Each checker event retains its own owner, cumulative and live-byte
accounting, mandatory polls, exact typed failure and diagnostic. The checker
does not trust the producer trace to establish any of its own events.

All mandatory dispatch and cancellation polls in each actor's own program
SHALL remain at their original positions, with the same cancellation source
and stop-at-dispatch behavior.
Counter arithmetic may be batched only across a range whose individual
dispatch checks and observable state are reproduced; no bulk charge may
replace required repeated dispatches. If a callback, observer, or deadline
can change between polls, polling cannot be elided. If a summary is absent,
unproved, overflows, or cannot preserve funding, the producer and checker
execute the reference event program in order. If an explicitly requested
compact producer route completes the ordered work without a denial, it SHALL
not publish a numeric result, ordinary verdict, or substitute proof.

The independent S6a checker SHALL derive its own accounting program from the
admitted request, source and checker implementation. It may compare a
producer trace as evidence, but SHALL NOT trust a producer-supplied trace,
counter, high-water value, or typed in-memory row as authority. The checker
uses only canonical versioned bytes and admitted source to reconstruct the
trace and its operands. The accounting version names the fixed-Even reference
program and does not claim a measured or qualified summary. Any accounting
change that would alter legacy resource outcomes requires a new opt-in
version; this profile cannot relax existing legacy semantics.

The adjacent-limit control SHALL use the NoFault horizon-1000 reference
case: with a 23,254-bit rational bound, the root fits but the first surviving
half-term requires 23,255 bits, so the fresh checker reproduces the original
first denial at that half-term before accepting any root; with a 23,255-bit
bound and sufficient other request budgets it proceeds past that site. It
also checks the corresponding horizon-10 233/234-bit boundary, exact visit
counts, storage high-water and release on acceptance or stop, and cancellation
immediately before and after the first-denial site. The checker reads no
producer counters, accounting claim, typed in-memory row, or acceptance token;
it parses canonical versioned bytes in a fresh process and derives the trace.
It SHALL not build the time product, run the ordinary solver, retry at
interval precision, or publish an ordinary numeric result from ordered
preservation work for a required compact route.

Qualification evidence for this contract SHALL compare complete producer and
checker operation traces at horizons 10, 100, 300 and 1000, plus the
initial-only `n=0` control above. It SHALL include
zero-product, equal-product/doubling, cross-cancellation, allocation and
boundary controls, plus cancellation and denial injection at each checkpoint
of small exhaustive traces, every template transition, and immediately below,
at and above each owner threshold. For every run it SHALL compare the full
observable prefix, owner-specific cumulative and live/high/low deltas,
dispatch/candidate state, typed failure and diagnostic selection. An
unreduced site SHALL execute explicitly. These are required qualification
cases, not a claim that the profile or implementation has passed them.

This exception is limited to the fixed Even recurrence. It does not certify a
symbolic canonical decision, a general DTMC or MDP, a scheduler extremum, a
reward objective, or a claim with a different workload, predicate, binding,
draw identity, transition shape, or terminal rule. The profile is a
reward-free probability claim and does not admit negative rewards: FR-185 and
FR-187's existing `invalid_probabilistic_model`/`negative-reward` refusal,
reward name and argument order, first undefined evaluation, and prior S3
limit precedence remain in force, including for externally supplied checked
packages. Unsupported forms
retain their existing outcome. Route omission defaults to `product/v1`, and
evidence omission defaults to `expanded`, independently. Thus omitting both
retains product execution and expanded evidence; omitting only the evidence
preference on a stationary route retains stationary execution with expanded
evidence; and an explicit compact preference without explicit stationary
execution is unsupported.

## Identity and comparison

- **Identity kind** — *value*, compared componentwise.
- **Key** — every member above.
- **Absence** — a `lower` or `exact` certificate without `ranking` (except a
  fair-minimum or expected-reward `lower`, or the Stationary-survival exact
  profile), a fair-minimum or expected-reward `upper` without `ranking`, an
  `exact` certificate outside the three Policy hints profiles, the
  Reachability exact profile and the Stationary-survival exact profile under `minimum`,
  `maximum`, `workload-minimum` or `workload-maximum` (including an
  `optimum` certificate's `post` part) without `policy` or without exactly
  one current action choice at each checked undecided state, a
  Reachability exact or Stationary-survival exact profile document that
  carries `policy`, even an empty one, or a `long-run` certificate without
  `components`, a `conditional` certificate without `conditional`, with a
  `mode` other than `ratio`, `optimum` and `vacuous`, with a `ratio` under
  an objective other than `workload`, without a part its mode requires
  (`numerator`, `denominator`, `post`, `reset`), with a part whose `kind`
  is not `exact`, or with a `reset` part without `policy` or `ranking`, is
  rejected, `certificate-rejected{rule, at}` with rule `malformed` at
  `{member}`, the missing or wrong member's name (`mode` for a wrong or
  misplaced mode). Every `malformed` member locus is the member-only
  `{member}` form of [FR-331](FR-331-backend-provider-envelope.md), including
  a malformed member in a conditional part; it carries no `part`.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-412-AC-1 | The checker accepts the `Deliver` `exact` certificate (TC-363) (values `24/25`, `4/5`, 1 at delivered states, 0 at the two-loss state) after checking the minimum over both actions at each live state. | Test (TC-363) |
| FR-412-AC-2 | The checker accepts the `LongRun` `long-run` certificate (TC-362) (gain `1800/1801`, bias 0 at `up` and `−2000/1801` at `down`) by exact equality. | Test (TC-362) |
| FR-412-AC-3 | A certificate that violates one inequality settles `inconclusive`, `certificate-rejected` with rule `inequality-fails` at that state; a `lower` certificate with a missing rank, `rank-missing` at the unranked state; one with a rank that does not decrease, `rank-broken` at that state; one whose initial value is on the wrong side of the threshold, `threshold-missed` at the initial state; and a `lower` certificate without `ranking`, `malformed` at member `ranking`. | Test (TC-363) |
| FR-412-AC-4 | A certificate whose identity differs from the item's is refused `invalid_runtime_input`/`conflicting-identity`. | Test (TC-363) |
| FR-412-AC-5 | A `lower` certificate is checked over its named states and their successors only, with each unnamed successor at value 0 (at `−q` for a shifted reward). | Test (TC-363) |
| FR-412-AC-6 | The checker recomputes every qualitative set and component itself and reads no other output of the provider. | Test (TC-363) |
| FR-412-AC-7 | The checker accepts the `FairTerminates` `exact` certificate, whose objective names the fairness set, after recomputing that no fair end component exists. | Test (TC-363) |
| FR-412-AC-8 | Two named product states with the same model state but different monitor states or accumulators retain distinct keys in `values`, `ranking`, `policy`, component `bias` and state-located rejections after serialization and reading. Intermediate states that differ only in their pending action or draw also remain distinct; replacing either complete key with the model state key alone fails the comparison. | Test (TC-363) |
| FR-412-AC-9 | Over FR-407-AC-18's model, the `optimum` `conditional` certificate whose `post` values are 1 and `1/2` at the two first activating states and whose `reset` value at `s0` is `1/2` with policy `b` is accepted for `>= rational(1, 2)` and fails `threshold-missed` at `>= rational(3, 5)`; with `reset`'s value at `s0` set to the unconditioned `1/4` it is rejected `inequality-fails` at `{s0, part: reset}`, and with `post`'s `1/2` set to `3/5` it is rejected `inequality-fails` at that state with `part` `post`. The `ratio` certificate with numerator `3/8` and denominator `5/8` is accepted for `>= rational(3, 5)`; with denominator 1 it is rejected `inequality-fails` with `part` `denominator`. | Test (TC-2061) |
| FR-412-AC-10 | A `vacuous` certificate is accepted over FR-407-AC-18's variant where `g` is unreachable and rejected `inequality-fails` at the initial state over the model itself; a `conditional` certificate without `conditional` is rejected `malformed` at `conditional`, a `ratio` one without `denominator` `malformed` at `denominator`, a `ratio` one under the objective `minimum` `malformed` at `mode`, and one with mode `"workload"` `malformed` at `mode`. Two states that differ only in `instance` or only in `activation` keep distinct keys after serialization and reading. | Test (TC-2061) |
| FR-412-AC-11 | Over FR-407-AC-18's model with a further action `stay` that loops at `s0` without activating, for `>= rational(1, 2)` under every scheduler: the `optimum` certificate whose `reset` has value `1/2` at `s0` and at the state after `a` from which `g` is unreachable, policy `b` at `s0` and ranks 1 and 2 is accepted (`1/2 <= 1/2` under `stay`, the reset choice and `b`, `1/2 <= 1/4 + (3/4)(1/2) = 5/8` under `a`). A `reset` with value 0 at both states is rejected: with policy `stay` or the reset choice `rank-broken` at `{s0, part: reset}`, with policy `b` `inequality-fails` there (`F_b = 1/2`). The minimum over all schedulers, 0, is therefore never certified. | Test (TC-2061) |
| FR-412-AC-12 | On FR-412-AC-11's model, a maximum `reset` certificate for `<= rational(9, 10)` with `y(s0) = 1/2`, policy `b` and no row for the state `u` after `a` from which `g` is unreachable is rejected `malformed` at `values`, and does not prove the claim. Read with `u` counted as 0, it would pass `F_a(y) = 1/4 + (3/4)(0) = 1/4 <= 1/2`, although the true maximum is 1. With `u` at `1/2` it is rejected `inequality-fails` at `{s0, part: reset}`, since `F_a(y) = 1/4 + (3/4)(1/2) = 5/8 > 1/2`. Without a fairness set, a `reset` policy entry that is randomized is rejected `malformed` at `policy`. | Test (TC-2061) |
| FR-412-AC-13 | A model `W` whose live state `s` has the actions `wait`, back to `s` with probability 1, and `go`, to the target `g` and the non-target terminal `f` with `1/2` each, under `fair strong go`, minimum: the `exact` certificate with values `s` `1/2`, `g` 1, `f` 0 and ranks 1, 0, 0 is accepted for `>= 1/2` (`f`'s terminal stutter is a fair end component, so it lies in `U`); with `s` at 0 or `1/4`, which satisfy the minimum through `wait`, it is rejected `rank-broken` at `s`, and with its fairness set removed the `1/2` certificate is rejected `rank-broken` at `s`. The `lower` certificate `s` `2/5` with no ranking is accepted for `>= 2/5`, and `s` `3/5` is rejected `inequality-fails` at `s` (`Q_go = 1/2`). The `upper` certificate `s` `3/5` with policy `go` and rank 1 is accepted as the upper side of a value-bounds proof; `s` `1/4` with policy `wait` is rejected `rank-broken` at `s`. Over the variant whose `s` has a further action `drift` to a state `u` whose only action loops at `u`, `u` lies in `U` and the minimum at `s` is 0: values `s` 0, `u` 0 with ranks 1, 0 are accepted, and `u` at `1/2` is rejected `inequality-fails` at `u`. | Test (TC-2110) |
| FR-412-AC-14 | A workload chain whose state `s` goes to itself, to the target `g` and to the non-target terminal `f` with `1/3` each (value `1/2`): the `lower` certificate `s` `7/16`, rank 1, is accepted for `>= 2/5` and the `upper` certificate `s` `9/16` for `<= 3/5`; `lower` `5/8` and `upper` `7/16` are rejected `inequality-fails` at `s`, `lower` `7/16` for `>= 1/2` `threshold-missed` at `s`, and `lower` `7/16` without `ranking` `malformed` at `ranking`. Over `W` with no fairness set, maximum `1/2`: `upper` `s` `3/5` is accepted for `<= 3/5` (every action satisfies `Q_a(y) <= y`); `lower` `s` 1 with policy `wait` and rank 1 is rejected `rank-broken` at `s`, and `lower` `7/16` with policy `go` and rank 1 is accepted as the lower side of a value-bounds proof. | Test (TC-2110) |
| FR-412-AC-15 | `Retry`'s undelivered state has the action `try`, delivering with `1/2` and otherwise staying; delivered is terminal. For `quantile 0.5 of (steps from holds(true) until holds(delivered) within 4) <= 2` under its workload, the `ratio` certificate whose numerator has values `3/4`, `1/2`, 0, 0 at the active undelivered states of amounts 0, 1, 2 and above the bound, ranked by the remaining window 4, 3, 2, 1, and whose denominator is 1 there, is accepted. With `try` split into `fast` (`1/2`) and `slow` (`1/4`), for `quantile 0.4 of (…) <= 2` under every scheduler the `exact` shifted-reward certificate with values `3/80`, `−3/20`, `−2/5`, `−2/5` is accepted with side `AtLeast`; for `quantile 0.5` its values `−1/16`, `−1/4`, `−1/2`, `−1/2` are rejected `threshold-missed` at the initial state, and the level-0.4 certificate with `3/80` replaced by `fast`'s `9/40` is rejected `inequality-fails` there. `mean of fraction holds(delivered) over [0, 2]` under the workload has the exact initial value `5/12`. | Test (TC-2110) |
| FR-412-AC-16 | Over FR-412-AC-15's `fast`/`slow` model at level 0.5 (minimum `Pr(M <= 2) = 7/16`, shifted minimum `−1/16`), a `lower` certificate that names only the initial state, at value 0, is rejected `inequality-fails` there: each unnamed successor counts as `−1/2`, so `Q_fast = Q_slow = −1/2 < 0`. Counted as 0 instead, it would pass (`Q_fast = 1/4`, `Q_slow = 1/8`) and prove a claim that fails. | Test (TC-2110) |
| FR-412-AC-17 | For an active finite-window fraction measure over a terminal model state satisfying its predicate, with nonzero remaining window, the product continuation is undecided and its only action is terminal stutter advancing the monitor. With every completed payoff 1 and otherwise valid rows at value 1 and ranks equal to the remaining window where required, upper/minimum and lower/maximum certificates without policy rows are accepted. The checker-local acceptance report's derived selected policy names the existing terminal-stutter action at each checked undecided state, without an invented TransitionIdentity. | Test (TC-2110) |
| FR-412-AC-18 | At a checked undecided state with two PostState choices of one operation whose independently recomputed action values are `1/4` and `3/4`, an upper/minimum bound `1/2` with no policy row reports the first action satisfying all per-state conditions in canonical product-action order in the checker-local acceptance report's derived selected policy; the bound `1/8` is rejected `inequality-fails` because neither action satisfies it. For a lower/maximum bound `1/2`, no row is needed when the `3/4` action also satisfies required rank progress; if only that action satisfies the inequality but fails rank progress, the bound is rejected `rank-broken`, even when the other action satisfies rank progress. A lower certificate checks only named undecided states and uses the existing least value for unnamed successors. | Test (TC-2110) |
| FR-412-AC-19 | For distinct operations `low` and `high` with unambiguous TransitionIdentity hints and action values `1/4` and `3/4`, an upper/minimum bound `1/2` whose hint names `high` is rejected `inequality-fails` even though `low` would pass. On a variant where both operations have action value `3/4`, a lower/maximum bound `1/2` whose hint names an operation failing rank progress is rejected `rank-broken` even if the other operation satisfies both conditions. A nonexistent hint, or an identity ambiguous between AC-18's PostState choices, is rejected `malformed` at `policy` rather than replaced by another action. | Test (TC-2110) |
| FR-412-AC-20 | In the fair-minimum (FSL FR-1041), value-bounds (FSL FR-1042) and finite-horizon measure (FSL FR-1043) profiles, removing a policy member or row from an otherwise valid certificate is accepted exactly when some rebuilt action satisfies all profile per-state conditions; fair-minimum `exact` retains AC-13's no-policy tight-action results. A present hint must itself identify an existing satisfying action. Outside those three profiles and the Reachability exact profile (FR-412-AC-21 to FR-412-AC-23), an otherwise valid `exact` certificate under minimum or maximum objectives, including workload variants and an `optimum` certificate's exact `post` part, retains its required policy coverage; removing the member or one required state's choice is rejected `malformed` at the member-only locus `{"member": "policy"}`, without `part`. Older conditional `reset` coverage and properness rules remain unchanged. | Test (TC-2110) |
| FR-412-AC-21 | A model `Pick` whose one initial state `s`, which does not satisfy `P` (position 0 participates), has actions `a` and `b`, each reaching a `P` state with probability `1/2` and `3/4` respectively and otherwise a non-`P` terminal, with the origin-activated claim `eventually[0,1] holds(P)`, no binding, clocks, rewards or fairness. Documents in FSL FR-201's `filament.probability-objective/reachability/v1` exact profile with `policy` absent, decided states at 1 (accepting) and 0 (rejecting decided: the non-`P` successor at horizon 1, whose rejection is the last actual observation) with rank 0, and `s` ranked by its remaining event positions, are accepted as follows. The `minimum` document with `s` at `1/2` is accepted for `>= 1/2` (`AtLeast`) after the checker verifies `1/2 = min(1/2, 3/4)` at `s`. The `maximum` document with `s` at `3/4` is accepted for `<= 3/4` (`AtMost`) after it verifies `3/4 = max(1/2, 3/4)`. Over the resolved-workload variant leaving only `a`, the `workload` document with `s` at `1/2` is accepted for `>= 1/2` and for `<= 1/2`. The inequality-only `minimum` document with `s` at `2/5` for `>= 2/5`, and the `maximum` document with `s` at `4/5` for `<= 4/5`, are rejected `inequality-fails` at `s`. A reached `P` state valued `9/10` is rejected `inequality-fails` at that state, removing `s`'s rank row is rejected `malformed` at the member-only locus `{"member": "ranking"}`, without `part`, because that profile's `ranking` must cover exactly the checker-rebuilt reachable states, and the `maximum` `3/4` document for `<= 2/3` is rejected `threshold-missed` at `s`. | Test |
| FR-412-AC-22 | Over FR-412-AC-21's `Pick` with `policy` absent, the crossing-bound proofs `minimum` `<= 1/2` (`AtMost`, attained only by witness `a`) and `maximum` `>= 3/4` (`AtLeast`, attained only by witness `b`) are not admitted by the Reachability exact exception: neither settles `proved` through it, the checker infers and selects neither `a` nor `b` as a witness, and each keeps the unsupported or refusal outcome otherwise applicable to it, unchanged. | Test |
| FR-412-AC-23 | FR-412-AC-21's otherwise valid `minimum` `1/2` document for `>= 1/2`, carrying `policy` as an empty array, a row naming `a` (which satisfies the equality) or a row naming `b`, is rejected `malformed` at the member-only locus `{"member": "policy"}`, without `part`. It is not checked as an optional hint under Policy hints. FR-412-AC-20's results for the fair-minimum, value-bounds and finite-horizon measure profiles and for required-policy certificates are unchanged. | Test |
| FR-412-AC-24 | For an eventual-event refutation under a finite induced chain with initial `s` transitioning to event state `e` with probability `1/2` and event-free bottom state `a` with probability `1/2`, where `a` self-loops, the checker derives `{a}` as the event-free bottom target without a producer-supplied component set. The `lower` certificate with `x(s)=1/2`, `x(a)=1`, `x(e)=0`, and ranks 1 at `s`, 0 at `a` and `e` is accepted as a lower bound on `Pr(not eventually E)`; naming an event-containing component, changing the initial lower bound above `1/2`, or breaking the progress rank is rejected under the existing typed rules. Other `lower` certificate objectives retain their existing meaning. | Test (TC-432) |
| FR-412-AC-25 | For cyclic induced chains, the checker derives the accepting and rejecting bottom-component unions from each unwindowed `eventually E`, `always P`, and `A until B` claim's monitor and predicates. A `lower` certificate for the rejecting union refutes `>= 3/4` only above `1/4`; a lower certificate for the accepting union refutes `<= 1/4` only above `1/4`. Thus the `always` and `until` reproductions and the `eventually <=` case in TC-433 are accepted with bound `1/2`, while a missing/wrong union, a malformed lower certificate, or a value equal to `1/4` does not establish refutation. | Test |
| FR-412-AC-26 | Over a model with a component `C` of two states `u`, `v`, where `u` has actions `a` (to `v`) and `b` (to `u`), a `maximum` `long-run` certificate whose component row carries `value`, `gain`, `bias` and a `policy` with one row per state is accepted when the equalities hold under that policy and the inequalities hold for both actions at each state; changing one bias by `1/1000` is rejected `inequality-fails` at the state; removing the component's `policy`, adding a row for a state outside `C`, duplicating a row, or naming a choice that is no action of its state is rejected `malformed` at `{"member": "policy"}`; the same certificate under `workload` with a `policy` is rejected `malformed` at the same member, and without one is accepted. | Test (TC-362) |
| FR-412-AC-27 | Under `minimum` over every scheduler with no fairness set, a refutation of `long_run_fraction holds(P) >= 3/4` on a model where one deterministic scheduler yields `1/2` is accepted when its `policy` rows are deterministic and induce a chain whose recomputed long-run value is `1/2`; a witness whose induced value is `3/4` is rejected `inequality-fails` at the initial state; a randomised row, a row naming no action, or a missing row for a reachable undecided state is rejected `malformed` at `{"member": "policy"}`. Under a fairness set, the same witness is accepted only when every bottom component of its induced chain is fair for the set, and an induced chain with an unfair bottom component is rejected `inequality-fails` at the initial state. The unweighted and `weighted by delay` forms use the same witness shape. | Test (TC-362) |
| FR-412-AC-28 | Over a package whose raw graph holds a reachable cycle (a repeatable operation), an `always holds(P)` claim whose initial state does not satisfy `P` and an `eventually holds(E)` claim with an empty event cylinder are each refuted by the `lower` certificate on the absorbed initial state (FR-412-AC-25): the item settles `refuted`, no path-set search runs and no path-set evidence is emitted, and the item is not refused, not `unsupported` and not `inconclusive` for the cycle. A `lower` certificate with progress ranks over the same cyclic chain is accepted as FR-412-AC-24 and FR-412-AC-25 state. A fair-minimum certificate (FSL FR-1041) whose ranking part is given over a cyclic graph is rejected `inconclusive`, `certificate-rejected` with rule `malformed` at `{"member": "ranking"}`, and the refutation of the initial verdict is unchanged by it. | Test (TC-433) |
| FR-412-AC-29 | Over a model whose initial state `s0` chooses between a fair component `C1` (value `1/2`) and a two-state cyclic region `R` outside every component that a fair scheduler leaves (it can enter `C1` from `R`), under a fairness set, a `maximum` `long-run` certificate with the component row for `C1`, a top-level `policy` and a `ranking` giving `C1`'s states rank 0, `R`'s states ranks 1 and 2 and `s0` rank 3, each non-component state having a positive-probability successor of smaller rank under its policy action, is accepted. The same certificate with `R`'s two states each ranked 1 and pointing at each other is rejected `rank-broken` at the first such state (the spurious fixed point in which `R` retains the mass); with `ranking` removed it is rejected `rank-missing` at the first unranked state; with a nonzero rank on a `C1` state, `rank-missing` at that state; the same certificate with a `ranking` and no fairness set, or under `workload`, is rejected `malformed` at `{"member": "ranking"}`. Under `minimum` each enabled action of a ranked state must have the smaller-ranked successor. | Test (TC-2115) |
| FR-412-AC-30 | Over a model whose fair supremum of a long-run fraction is approached but not attained (a component action that must be taken with vanishing frequency), the refutation of `long_run_fraction holds(P) <= t` under a fairness set is a `lower` certificate carrying `components` (one entry per maximal fair end component, each `value` its `ρ_C`, gain–bias pair and `policy`), `values`, `ranking` and `policy`, and is accepted when `x <= F(x)` at every named state, the ranking progress holds and `x` at the initial states exceeds `t`; the refutation of `>= t` over the dual model is an `upper` certificate accepted when `F(y) <= y` and `y` at the initial states is below `t`. A bound on the wrong side of the threshold is rejected `threshold-missed` at the initial state; a missing, extra or duplicated component entry is rejected `malformed` at `{"member": "components"}` before any inequality is read; changing a component bias by `1/1000` is rejected `inequality-fails` at the state. | Test (TC-2115) |
| FR-412-AC-31 | Over `Pair` (FR-411-AC-18) extended with a third maximal end component `C3` that no optimising scheduler enters, a `long-run` certificate with entries for `C1` and `C2` only is rejected `malformed` at `{"member": "components"}`, the entry for `C3` is required, and an entry for a state set that is not a maximal end component of the every-action graph (for example half of `C1`) is rejected the same way; under a fairness set under which `C3` holds no fair end component, the entry for `C3` is an extra entry and is rejected, while the entries are accepted without it. Entries out of ascending order of their least state key are rejected at the same member. | Test (TC-2115) |
| FR-412-AC-32 | Over `Pair` with an action weight `R` (a declared weight `duration` of 1 on actions into `C1` and of 3 into `C2`) and over a timed `Pair` with `weighted by delay`, `long_run_fraction holds(P) weighted by duration >= 3/4` and `weighted by delay >= 3/4` under `Every` settle `proved` or `refuted` with the witness of FR-412-AC-27 and the component certificate of FR-412-AC-26 for the reward `R(s, a) · ([P] − ρ_pair)`, with `ρ_pair = ρ_+` in a mixed component and `ρ_C` otherwise, whose positive recurrent value is the weighted ratio `π_C(R · [P]) / π_C(R)` of the recurrent class the scheduler stays in. A component whose every recurrent class has weight 0 takes the unweighted fraction with its unweighted gain–bias pair. No weighted `Every` request settles `unsupported` for naming `Every`, a delay weight or an action weight. | Test (TC-2115) |
| FR-412-AC-33 | Over `TwoLoop` (A not P and B P; at A a weight-0 self-loop and a weight-1 action to B, at B a weight-0 self-loop and a weight-1 action to A; one maximal end component whose zero-weight sub-components are {A} and {B}), the `minimum` weighted long-run entry carries `value` 1/2, `gain` 0, bias 0 at A and 1/2 at B, and policy (A: to B, B: to A), and `zero_weight` with `value` 0, `gain` 0, bias 0 at A and 0 at B, and the single policy row (A: self-loop). It is accepted with component value 0. The `maximum` entry carries the same weighted pair and `zero_weight` `value` 1 with the single policy row (B: self-loop), and is accepted with component value 1. The `minimum` entry with `zero_weight` `value` 1/2 is rejected `inequality-fails` at A. With `zero_weight` policy (B: self-loop) and `value` 0 it is rejected `inequality-fails` at B. A `zero_weight` policy with rows at both A and B is rejected `malformed` at `{"member": "policy"}`. A `zero_weight` bias without B, or a missing `zero_weight`, is rejected `malformed` at `{"member": "components"}`. A weighted pair with `value` 0 whose policy selects both self-loops is rejected `inequality-fails` at A (no recurrent class of positive weight). Initially at A, `long_run_fraction holds(P) weighted by R >= 1/2` is refuted by the separate FR-413 witness that stays at A (value 0); `<= 1/2` is refuted by the witness that takes A to B and stays at B (value 1). The positive-attaining proof policy alone refutes neither bound. | Test (TC-2115) |
| FR-412-AC-34 | Certificate `identity.node_id` admits the exact canonical structural NodeId `{package: "pkg", path: ["claim", {package: "pkg", path: ["operand"], ordinal: 2}], ordinal: 7}` and rejects a path segment object missing any of `package`, `path` or `ordinal`, with an extra member, with an empty package, with an empty path, or with a mistyped member or nested segment. The checked-package-v2 `PathSegment` remains unchanged: a nested structural NodeId object used directly as a checked-package wire path segment is rejected; wire operands continue to use `NodeIndex`/`OperandSlot` as specified there. | Test |
| FR-412-AC-35 | For a `conditional` `optimum` certificate whose reset process is built from a model with multiple canonical initial roots, the producer emits each reachable waiting state's complete FR-196 key with that root's index in the existing `state` member. When distinct initial roots reach the same waiting product state, their root-indexed keys are distinct and both are present in the certificate rows. | Test |
| FR-412-AC-36 | In that multiple-root reset process, every `reset` choice in a `policy` row returns to the initial state identified by that row's root index. | Test |
| FR-412-AC-37 | In that multiple-root reset process, `values` contains exactly one row for every reachable waiting state under every initial root, and the checker validates each root-specific value inequality. A missing, extra or duplicate root-specific `values` row is rejected `malformed` at `{"member": "values"}` before arithmetic. | Test |
| FR-412-AC-38 | In that multiple-root reset process, `policy` contains exactly one row for every reachable waiting state under every initial root, and the checker validates each root-specific policy equality. A missing, extra or duplicate root-specific `policy` row is rejected `malformed` at `{"member": "policy"}` before arithmetic. | Test |
| FR-412-AC-39 | In that multiple-root reset process, `ranking` contains exactly one row for every reachable waiting state under every initial root, and the checker validates root-specific ranking progress. A missing, extra or duplicate root-specific `ranking` row is rejected `malformed` at `{"member": "ranking"}` before arithmetic. | Test |
| FR-412-AC-40 | When a multiple-root reset process requires a root component, a certificate row whose state key omits that component is rejected `malformed` at the incomplete certificate member (`values`, `policy` or `ranking`) before arithmetic, under the existing reset-row coverage rule. | Test |
| FR-412-AC-41 | For a single-root model or a model with no reset process, the producer and reader use the original eight-member FR-196 product-key bytes exactly; the certificate has no root member or trailing placeholder, and its existing `state` row shape is unchanged. | Test |
| FR-412-AC-42 | For a `long-run` `minimum` or `maximum` proof, `values` is constant on each component, lies on the optimizer's correct side of its component value `ρ_C` and every exiting action's expected successor value, and equals at least one of those options. Outside components, each state value equals the optimizer over all enabled actions' expected successor values. The checker rejects a wrong-side comparison, unequal component-state values, a missing attaining option, or a failed outside-component equality as `inequality-fails` at the failing state (or the component's first state when no option attains it). On the two-phase model of TC-2117, maximum values `0` at phase 0 and `1` at phase 1 are rejected because `go` has expected value 1, and minimum values `1` at both phases are rejected because the shared component value `v_C=1` exceeds `ρ_C=0`; the actual extrema are 1 for maximum and 0 for minimum, so the claims `<= 1/2` and `>= 1/2` are refuted. | Test (TC-2117) |
| FR-412-AC-43 | The backend-provider schema admits each of `["enter-idle-delay"]`, `["idle-delay"]` and `["idle-observe"]` as a certificate policy choice, directly and within the existing exact-rational randomized wrapper. It rejects an empty or extended idle array, an unknown idle tag, an object-shaped idle alias, a one-alternative randomized wrapper, a malformed probability or an extra wrapper or alternative member. Existing transition, reset and fair-reset randomized forms retain their admission. Action enabledness and TS-5 continuation progress remain independent-checker obligations. | Test (TC-431) |
| FR-412-AC-44 | `CertificateIdentity` admits all three required members `node_id`, `model` and `ordinal`, with `model` either null for an authored obligation without an owning domain package or its nonempty owner identity. It rejects an omitted member, empty or non-string/non-null model, malformed node or ordinal, and any extra identity member. A referenced subject model is not a replacement for a missing owner. | Test (TC-431) |
| FR-412-AC-45 | For a two-root model in the `filament.probability-objective/dtmc-expected-reward/v1` profile with exact value 2 at one root and `+infinity` at the other because a positive reward is earned on every loop, the `kind: exact`, `minimum` certificate for `>= 1` carries rational value rows for finite states and exactly `{"positive_infinity": true}` for each infinite-valued state. Replay derives the finite and infinite values from its admitted graph and objective, computes the minimum as 2, and accepts. Marking the finite root as infinite or supplying a finite rational for the infinite root is rejected `inequality-fails` at that product state. For a `kind: exact`, `maximum` claim with a finite `<=` bound on the same roots, the checker uses the `+infinity` maximum and does not accept the claim. | Test (TC-361) |
| FR-412-AC-46 | Over `SplitZero` (A not P, B P, D P; weight-0 actions A→{A: 1/2, B: 1/2}, B→A and a D self-loop; weight-1 actions B→D and D→A; zero-weight sub-components {A, B} with unweighted fraction 1/3 and {D} with 1), the `minimum` entry with weighted `value` 1, `zero_weight` `value` 1/3, bias (A 0, B 2/3, D 0) and witness policy (A: the branching action, B: to A) is accepted with component value 1/3, and `long_run_fraction holds(P) weighted by R >= 1/4` settles `proved`. `zero_weight` `value` 1/2 is rejected `inequality-fails` at a state of {A, B} for every bias. The `maximum` entry with `zero_weight` `value` 1, bias 0 at every zero-weight state and witness policy (D: self-loop) is accepted with component value 1. `>= 1/2` and `<= 3/4` settle `refuted`. | Test (TC-2115) |
| FR-412-AC-47 | Over a component whose state S has only a weight-0 action leaving every zero-weight sub-component, and whose only zero-weight sub-component {Y} is entered only by an action of positive weight, the `zero_weight` bias and policy name Y alone and are accepted. A `zero_weight` bias row at S is rejected `malformed` at `{"member": "components"}`. Over a component with one zero-weight sub-component of unweighted fraction 1/2 and weighted optimum 1/3, a `maximum` weighted pair claiming `value` 9/10 with a policy that stays in weight-0 actions is rejected `inequality-fails` at the least state key of the component. | Test (TC-2115) |
| FR-412-AC-48 | A reachable initial terminal state t satisfying P has only the implicit probability-one self-loop, with zero reward. Under both `minimum` and `maximum`, its long-run component with value 1, gain 0, bias t 0 and the single policy row (t: `["terminal-stutter"]`) is accepted. Under reward weighting its main entry is the same unweighted pair and has no `zero_weight`. Omitting t's row, using terminal stutter at a live state, or naming a transition identity at t is rejected `malformed` at `{"member": "policy"}`. The schema admits the exact terminal singleton choice and refuses the temporal terminal object, an empty or extended array, and a terminal action inside a randomized choice. Shape admission alone establishes neither terminal enabledness nor policy coverage nor the numerical value. | Test |
| FR-412-AC-49 | For the fixed Even profile at horizons 0, 1, 2, 10 and 1000, the checker accepts only the exact closed `objective` and `recurrence` members, canonical FR-412 Rational objects, increasing-power `squares`, low-to-high-set-bit `products`, versioned `accounting`, and one complete initial product key with value 1 at n=0 or `(9999999/10000000)^n` otherwise. At n=0 it reads only the initial predicate and preserves initial-only admission, dispatch/poll, evidence/result checks and any denial or cancellation. At n=1 it checks matching action distributions and successors but no outgoing failed-state guard. At n>=2 it also proves failed-state closure and identical complete healthy successor identity for every draw. It replaces generic product enumeration, qualitative graph classification, per-state Bellman equations and ranking only for this verified profile; common identity, request, threshold and settlement checks remain. Structural mutations are `malformed` at their owning FR-331 member; unknown selector strings are item-local `invalid-value`, non-string selectors are request-wide type errors, known incompatible route/evidence pairs and unknown objective profiles are `unsupported`, and unknown/incompatible recurrence accounting profiles are `malformed` at `objective`. A valid but non-root key is `malformed` at `values`. A well-formed but false recurrence power or root Rational is `inequality-fails` at the admitted complete initial product key. A fresh S6a checker reconstructs accounting from admitted source, request and bytes, including the n=1000 23,254/23,255-bit and n=10 233/234-bit adjacent first-denial controls. | Test |
| FR-412-AC-50 | At fixed-Even horizons 10, 100, 300 and 1000, independently generated producer and S6a checker programs preserve their own complete ordered operation traces, mandatory dispatch/cancellation polls, owner-specific and shared-owner cumulative use and live/high/low deltas, and exact typed denial/diagnostic by descending to the original boundary operation. Producer-only builder, topology, terminal-sweep and retained-backward-vector counts match their reference. Checker-only traces include supplied-value and operand admission, occurrence counts, zero-product skips, equality-dependent doubling or general addition, prefix checks and final polls; they do not charge the producer's builder or topology work. Controls cover zero and equal products, cross-cancellation, allocation, adjacent owner thresholds, each template transition, and cancellation at each small-trace checkpoint. The n=0 trace covers admission, dispatch/cancel polls, initial predicate/key, evidence/result checks, and a denial/cancellation at each such boundary; it excludes only outgoing/distribution/recurrence work. An input-dependent arithmetic site is run with original funding hooks unless its reduction is proved. Producer traces cannot authorize checker skips. A negative reward retains FR-185/FR-187 `invalid_probabilistic_model`/`negative-reward` refusal with existing argument order and prior S3 stop precedence; no recurrence certificate settles it. These cases define unqualified obligations and do not assert that any summary has passed. | Test |

### Conditional timed ratio qualification

The wire schema distinguishes FR-725's closed new family from existing
certificate forms. It does not establish equality of gain and value,
source-model key/control algebra, causal anchor coverage/interior, component
equations or recurrence progress. These are native independent-reader/checker
obligations; transport shape tests cannot discharge them.

## Dependencies

- [FR-411](../../functional/analysis/FR-411-settle-probabilistic-claims-exactly.md)
  produces the certificate and defines the product.
- [FR-201](../foundation/FR-201-canonical-identity-domain.md) defines the structural
  identity of the obligation.
- [FR-331](FR-331-backend-provider-envelope.md) carries the certificate in
  the result.
- [FSL FR-741](ix://agent-ix/filament-spec-language/FR-741) selects the
  stationary-survival route whose certificate this profile defines.

## References

- FSL ADR-028 CE-1 to CE-7, FS-9.
- K. Chatterjee, T. Quatmann et al., fixed-point certificates for MDP model
  checking, TACAS 2025; F. Funke, S. Jantsch and C. Baier, TACAS 2020.
- C. Baier, J. Klein, S. Klüppelholz and S. Märcker, conditional
  probabilities in Markovian models, TACAS 2014: the reset process of a
  `conditional` certificate.
- Ticket: STD-137 (paired with QSL-371); the fair-minimum, value-bounds and
  finite-horizon measure conditions: QSL-2158; the Reachability exact
  policy-free exception: QSL-2779.
