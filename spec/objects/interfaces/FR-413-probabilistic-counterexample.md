---
id: FR-413
title: "Probabilistic counterexample and witness scheduler"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-411
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-412
    type: references
  - target: ix://agent-ix/filament-specification/FR-181
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
---

# FR-413: Probabilistic counterexample and witness scheduler

## Description

When an exact probabilistic provider refutes a bound, it SHALL emit a
`ProbabilisticCounterexample` with exactly the members below, and replay SHALL
reproduce it with no provider present before the item settles `refuted`.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| initial_state | Integer | 1..1 |  |
| binding | JsonObject | 0..1 |  |
| instance | JsonObject | 0..1 |  |
| bound | ProbabilisticBound | 1..1 |  |
| scheduler | JsonObject | 0..1 |  |
| evidence | JsonObject | 1..1 |  |

## Field sources

Type and Multiplicity above were derived from the retained text below. Where that text does not state a value, or states a form the table cannot hold, the row is listed here.

| Field | Derivation note |
|---|---|
| initial_state | index of the initial state in the subject |
| binding | the `over` binding; JSON object, or null (absent); `proposals/backend-provider-v1/schema.json` `ProbabilisticCounterexample.binding` |
| instance | the `on each` object of the failing instance; JSON object, or null for an `on origin` claim; `proposals/backend-provider-v1/schema.json` `ProbabilisticCounterexample.instance` |
| bound | the exact claim-bound object in the closed forms below; `proposals/backend-provider-v1/schema.json` `ProbabilisticBound` |
| scheduler | WitnessScheduler{entries} as defined in this document; present under every scheduler and under a workload over a timed subject with free delays; absent under a workload that leaves no choice |
| evidence | exactly one of: path set, subsystem certificate, undefined path; JSON object tagged by `type`; `proposals/backend-provider-v1/schema.json` `ProbabilisticCounterexample.evidence` |


The value has two parts: the `WitnessScheduler` and the
`ProbabilisticCounterexample` that carries it with its evidence.

### `WitnessScheduler`

`WitnessScheduler{entries}`: for each product state the evidence names, its
product state key and its choice. A choice is a scheduled identity; after a
draw with several post-states, the post-state key chosen per drawn vector;
over a timed subject under every scheduler, a unit delay or an identity; over
a timed subject under a workload with free delays
([FR-420](../../functional/analysis/FR-420-sample-stochastic-timed-models.md),
[FR-421](../../functional/temporal/FR-421-check-probabilistic-timed-claims-exactly.md)),
per drawn vector of the given delays, the delay of each racing identity whose
delay is free. Under every scheduler with
no fairness set the witness is memoryless and deterministic, except for the
derived TS-5 observation-admissibility policy of a timed idle tail. For a claim
with a fairness set, or for that timed idle policy, it may be memoryless and
randomized: each entry may give a
distribution over choices with exact rational probabilities in the form
`{"type":"randomized","choices":[{"choice":c,"probability":p}, ...]}`.
It SHALL contain at least two alternatives with distinct `choice` values;
each `probability` SHALL be an exact rational in `(0, 1]`, and the
probabilities SHALL sum exactly to 1. The alternatives use the same choice
values the entry could carry directly: a scheduled identity, a post-state key
where a draw has several post-states, or a free delay. The wire schema fixes
the wrapper and member shapes; replay checks distinctness, positivity, the
upper bound and exact sum. The randomized witness must be fair: every bottom
strongly connected component of the chain it induces on the evidence's states
meets the fair-end-component condition of FR-406 when a fairness set is authored.
For a derived TS-5 expected-elapsed policy, replay instead checks the original recurrent
continuation for almost-sure observation and time progress, including after
the objective first holds. The canonical idle choices are exactly the
singleton ProductAction arrays `["enter-idle-delay"]`, `["idle-delay"]` and
`["idle-observe"]`, the same bodies that a certificate policy uses (FR-412).
They carry no operation identity or additional member. Replay rederives which
one is enabled in the actual timed state; a delay is not an observation.
For a
long-run refutation with a fairness set, where the infimum need not be
attained, the provider mixes the actions the optimum leaves out with
probability `2^-k`, raising `k` until the induced chain's exact value is past
the threshold, and the evidence is that chain's `long-run` certificate. It is
defined on the evidence's states only.

### `ProbabilisticCounterexample`

`{initial_state, binding, instance, bound, scheduler, evidence}`:

- `initial_state` — the index of the initial state in the subject;
- `binding` — the `over` binding;
- `instance` — the reference of the `on each` object whose instance fails,
  the first failing instance in key order, or null for an `on origin` claim;
- `bound` — exactly one of the claim-bound forms below. The writer copies the
  checked claim's own comparison and threshold, and never rewrites a quantile
  comparison to its reduced comparison. The `quantile` form carries the
  claim's level separately from its measure threshold `threshold`.
- `scheduler` — the witness scheduler: present under every scheduler, and
  under a workload over a timed subject with free delays, where it carries the
  free delays' choices; absent under a workload that leaves no choice;
- `evidence` — exactly one of a path set, a subsystem certificate or an
  undefined path.

**Claim bound.** `bound` is a closed object with these form-specific members:

| `type` | Exact members | `comparison` | Additional rule |
| --- | --- | --- | --- |
| `probability` | `type`, `comparison`, `threshold` | `greater-or-equal` or `less-or-equal` | `threshold` is the exact FR-413 rational |
| `quantile` | `type`, `comparison`, `threshold`, `level` | `greater-or-equal` or `less-or-equal`, exactly as written on the quantile claim | `threshold` is the measure bound and `level` is its independent exact rational level with `0 < level < 1` |
| `mean-of-fraction` | `type`, `comparison`, `threshold` | `greater-or-equal` or `less-or-equal` | `threshold` is the exact FR-413 rational |
| `long-run-fraction` | `type`, `comparison`, `threshold` | `greater-or-equal` or `less-or-equal` | `threshold` is the exact FR-413 rational |
| `expected-total` | `type`, `comparison`, `threshold` | `greater-or-equal` or `less-or-equal` | the form of an `expected accumulate R until holds(B)` claim (FR-407); `threshold` is the exact FR-413 rational, in the reward's unit; a `StatisticalVerdict` never carries this form, since the claim is exact-only |
| `expected-elapsed` | `type`, `comparison`, `threshold` | `greater-or-equal` or `less-or-equal` | the form of an `expected elapsed until holds(B)` claim (FR-407); `threshold` is the exact FR-413 rational in the checked time unit; a `StatisticalVerdict` never carries this exact-only form |

The comparison and threshold are the checked claim's own values. For example,
a `probability <= θ` is written `{"type":"probability",
"comparison":"less-or-equal","threshold":θ}`; a `quantile q of M >= c`
keeps `comparison: "greater-or-equal"`, measure threshold `c`, and level
`q`. The checker may reduce a claim to another comparison internally, but a
writer SHALL NOT serialize that reduced comparison in place of the claim.

**Path set.** A finite list of finite product paths from the initial state,
each a list of steps in FR-181 trace step content plus each step's drawn
random vector (and, over a timed subject, its delay), such that:

- on each path the event is false (for `>= θ`) or true (for `<= θ`), or, for
  an exact-only form, the path's last state lies in a set the
  checker's qualitative computation places on the violating side (for
  example a state of value 0, or a state of a fair end component with no
  target state);
- the paths are pairwise prefix-free, so their cylinders are disjoint;
- their exact path probabilities establish the failing side: above `1 − θ`
  for `>= θ` and above `θ` for `<= θ`.

A path's probability is the product of its step probabilities under the
workload; under a workload with free delays, the product of the workload's
step probabilities with each free delay fixed by the witness scheduler; and
under every scheduler, the product of its draw probabilities and the witness
scheduler's choice probabilities. For other subjects, the provider emits a
path set when at most `max_witness_paths` paths reach the bound, most probable
first. Before starting that search for an unwindowed `eventually`, `always`,
or `until` claim over an `INFINITE-TRACE` subject, the provider SHALL determine
whether the original reachable graph contains a cycle other than implicit
terminal stutter. If it does, the provider SHALL NOT search for or emit a path
set for that claim, regardless of whether a finite path set could reach the
bound. For the cyclic subjects admitted by FR-412's event-avoidance
certificate role, the provider SHALL instead emit that subsystem certificate
when its bound comparison establishes refutation; other cyclic subjects do not refute
through path-set evidence under this requirement.

**Quantile path sets.** A quantile claim is conditioned on activation
(FR-407), so its path set reads two masses rather than one sum. Each path is
either **violating** or **not activated**. For `<= c`, violating means
activated with `M > c`; for `>= c`, it means activated with `M < c`. `V` is
the exact sum of violating-path probabilities and `N` that of not-activated
paths. The paths left out have total mass `1 − V − N`, which bounds the mass
of activated, non-violating behaviours from above, so replay checks:

- `quantile level q of M <= c` (`Pr(M <= c | activated) >= q`): refute when
  `V > (1 − q) · (1 − N)`;
- `quantile level q of M >= c` (`Pr(M < c | activated) < q`): refute when
  `V > 0` and `V >= q · (1 − N)`;

An `on each` instance is conditioned on its activation the same way (FR-407
"Conditioned values"), and its path set reads the same two masses. A path is
**violating** when it activates and its event, read from the activating
position, is false for `>= θ` or `> θ`, or true for `<= θ` or `< θ`, and **not
activated** when it ends at a state from which no activating state is
reachable. The evidence refutes when `V > (1 − θ) · (1 − N)` for `>= θ`,
`V >= (1 − θ) · (1 − N)` for `> θ`, `V > θ · (1 − N)` for `<= θ`, and
`V >= θ · (1 − N)` for `< θ`. For a quantile form under `on each`, the
quantile path classification and formula above apply with activation meaning
the measure's activation.

A subsystem certificate for a quantile claim or an `on each` instance
carries a `lower` certificate for `V` and one for `N`, and the same rule
applies to their values.

**Subsystem certificate.** Otherwise the evidence is an FR-412 certificate,
on the chain the witness scheduler induces or under the workload, for the
violating quantity with value past the bound. For an unwindowed `eventually`,
`always`, or `until` claim on an admitted cyclic subject, the certificate is
the existing `lower` kind. Replay rebuilds the complete finite induced
claim-product chain, derives accepting and rejecting bottom-component unions
from the claim monitor and predicates, checks the lower certificate for the
bound's violating side as FR-412 specifies, and applies the claim comparison:
for `>= θ`, a lower bound `r` on reaching rejecting components must satisfy
`r > 1 − θ`; for `> θ`, `r >= 1 − θ`; for `<= θ`, a lower bound on reaching
accepting components must satisfy `r > θ`; for `< θ`, `r >= θ`. The objective remains bound to the original claim; the
producer supplies no component list or target-set classification. Long-run
refutations use the `long-run` certificate kind; expected-reward refutations
use the `lower` kind for `<= θ` or `< θ` and `upper` for `>= θ` or `> θ`, with the
expected-reward inequalities and properness checks of FR-412.

**Undefined path.** One finite product path from the initial state, in the
step content of a path-set path, of positive probability, ending at the
product state at which the claim evaluates undefined
([FR-411](../../functional/analysis/FR-411-settle-probabilistic-claims-exactly.md)).
The evidence is `{"type": "undefined-path", "path", "undefined"}`:

- `path` — the steps, in order, from the initial state to the state of the
  undefined read; empty when the read is at the initial state. Under every
  scheduler each step's choice is the witness scheduler's at its product
  state, and no product state repeats on the path, so a memoryless
  deterministic scheduler takes it;
- `undefined` — the FR-364 `undefined-evaluation{where, cause}` the read
  produced, equal to the item's result cause. Its `where` carries `locus`,
  the occurrence of the claim expression that has no value; `position`, the
  event position of the read; `initial_state` and `binding`, the pair; and
  `product_state`, whose `key` is the complete FR-411 product key of the
  state before the read (the pre-read monitor and accumulator, which an
  undefined value does not advance). `cause` is the catalogued reason.

The read is the first undefined one on the path: every earlier position's
reads are defined, and the claim's monitor or measure is still undecided at
the read, so the claim reads that value. A path that the claim decides
before the read is no evidence, because the claim never reads the value.

## Replay

A refutation of the conditional delay-weighted long-run family carries the
FR-725 ratio certificate and its single document-level realization. Replay
checks the original claim/directional reading, full independently rebuilt
endpoint product, components, top continuation and causal endpoint recipe.
An open endpoint is not a literal timed step: the checked harmonic recipe
establishes its limiting ratio. A separate concrete rational timed-chain
witness requires literal delay/action replay and independently solved
bottom-class pathwise ratios. This exception to a stationary concrete
witness is confined to the new FR-725 family; old witness member sets remain.

`replay_probabilistic_witness` recompiles the package and re-admits the
subject's initial state and universes. For a path set it re-executes each path
through the native transition relation with FR-181 replay, selects each
step's successor by its post-state key, checks that each drawn value lies
in its support and, under every scheduler or for a free delay under a
workload, that each step takes a choice the witness scheduler gives positive
probability at its product state and, with a
fairness set, that the witness is fair; it recomputes each path probability
exactly, evaluates the event, checks prefix-freeness and checks the sum
against the bound; for a quantile claim or an `on each` instance it classifies each path as
violating or not activated, checking by its own graph search that a
not-activated path ends where no activating state is reachable, recomputes
`V` and `N`, and checks the rule above that applies; it checks that
`instance` names an object of the claim's `on each` population in the start
snapshot. For a subsystem certificate it applies the witness
scheduler to rebuild the induced chain over the certificate's states and runs
the FR-412 checker. For an unwindowed `eventually`, `always`, or `until` claim
on a cyclic subject, replay also rebuilds the complete finite induced
claim-product chain, derives its accepting and rejecting bottom-component
unions, and checks the FR-412 event-avoidance lower certificate for the
union that violates the claim bound. It then applies the claim comparison:
for `>= θ`, the lower bound on the rejecting union must exceed `1 − θ`; for
`<= θ`, the lower bound on the accepting union must exceed `θ`. Replay
SHALL not interpret a bare engine value or proof-side acceptance as a
refutation. The claim comparison is required even when the
provider's proof-side checker accepts the claim.
For a long-run or expected-reward certificate, replay checks the respective
FR-412 certificate conditions and then applies the strict refutation
comparison; proof-side acceptance alone does not settle `refuted`. For an
undefined path it re-executes the path as a path
of a path set, checks that its exact probability is positive, rebuilds the
monitor or measure along it, and evaluates the claim's reads at each
position: the first undefined value, at the position, product state, locus
and catalogued reason `undefined` names, agrees, and the item's
`undefined-evaluation` cause must equal `undefined`. A defined value at
that position, an earlier undefined value, a different locus, reason or
product state, or a path the claim decides before the read disagrees. The
bound plays no part.

Agreement settles `refuted`, `decisive-counterexample`. Disagreement settles
`inconclusive`, `replay-parity`. Replay refuses as FR-181 replay refuses:
`invalid_runtime_input`/`invalid-value` for a step that is not
enabled, a value outside its support, a choice that is not the scheduler's,
or a path set that is not prefix-free.

A path of a path set on which the event is false is also a counterexample for
the every-behaviour claim "the event holds on every behaviour" (FR-161).

## Identity and comparison

- **Identity kind** — *value*, compared componentwise; paths in their stated
  order.
- **Absence** — `scheduler` is absent exactly under a workload that leaves no
  free delay; a missing `scheduler` under every scheduler or under a workload
  with free delays, and every other absent member, refuses with
  `invalid_runtime_input`/`missing-member`.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-413-AC-1 | The `P95` refutation at 2 ms replays from a one-path set of probability `343/5000`, each drawn value checked against its parameter's value set. | Test (TC-364) |
| FR-413-AC-2 | The `Deliver` refutation at 0.97 replays from a one-path set of probability `1/25` whose steps take the witness scheduler's choice `send_b`. | Test (TC-364) |
| FR-413-AC-3 | The `Monthly` refutation replays from a subsystem certificate through the FR-412 checker. | Test (TC-364) |
| FR-413-AC-4 | A path set that is not prefix-free, a step that departs from its scheduler, and a drawn value outside its parameter's value set each refuse `invalid_runtime_input`/`invalid-value`; a recomputed sum below the bound settles `inconclusive`, `replay-parity`. | Test (TC-364) |
| FR-413-AC-5 | A refutation with a fairness set carries a randomized witness whose path probabilities include its choice probabilities; replay checks that every bottom component of the induced chain is fair, and an unfair witness settles `inconclusive`, `replay-parity`. | Test (TC-364) |
| FR-413-AC-6 | Engines may return different valid witnesses; a vector checks that the returned evidence replays, not that it equals a stored witness. | Test (TC-364) |
| FR-413-AC-7 | An undefined path re-executes with positive probability and replays to the undefined value with the item's locus and reason, settling `refuted`; the same path ending at a state where the claim is defined settles `inconclusive`, `replay-parity`. | Test (TC-364) |
| FR-413-AC-8 | A refutation under a workload over a timed subject with a free delay carries a witness scheduler whose entries give that delay per drawn vector of the given delays; replay checks each step's free delay against it, and the same counterexample without `scheduler` refuses `invalid_runtime_input`/`missing-member`. | Test (TC-374) |
| FR-413-AC-9 | A quantile refutation replays by the two-mass rule: for `quantile level q of M >= c` it refutes when `V > 0` and `V >= q · (1 − N)`, equality included, so the `Two` refutation of `quantile 0.5 of M >= 3` (`V = 1/2`, `N = 0`) replays; for `quantile level q of M <= c` it refutes only when `V > (1 − q) · (1 − N)`; a path set whose activation probability is below 1 refutes only when its not-activated mass `N` is counted. | Test (TC-364, TC-360) |
| FR-413-AC-10 | Under FR-407-AC-18's workload, `on each (x: T) when (g) { probability >= rational(2, 3) [E] }` is refuted by a path set naming `x` as its `instance`, with violating mass `V = 1/4` (`b`, then the event false) and not-activated mass `N = 3/8` (`a`, then the state from which `g` is unreachable): `1/4 > (1/3) · (5/8)`. The same paths without the not-activated path refute nothing, since `1/4` is not above `1/3`; and a counterexample without `instance` refuses `invalid_runtime_input`/`missing-member`. | Test (TC-2062) |
| FR-413-AC-11 | Over a `Coin` model whose `drop(b)` with `b = 0` deletes the coin (each `b` with probability `1/2`), the claim `probability >= 0.5 [ always[0,3] holds(c.v = 0) ]` is refuted by `{"type": "undefined-path", "path": [drop with b = 0], "undefined": {"type": "undefined-evaluation", "where": {locus, position: 1, initial_state: 0, binding, product_state}, "cause": "absent-key"}}`, the locus that of `c.v`; replay reproduces it at thresholds 0.5 and 0.01 alike. The same evidence with `position` 0, with the path `drop` with `b = 1` (where `c.v` is defined), or with another catalogued `cause` settles `inconclusive`, `replay-parity`; without `undefined` it fails the backend-provider schema. | Test (TC-2111) |
| FR-413-AC-12 | The backend-provider schema admits `fr413-randomized-witness-scheduler`, whose two distinct choices have exact probabilities `1/3` and `2/3`. | Test (TC-431) |
| FR-413-AC-13 | The backend-provider schema rejects `fr413-randomized-witness-scheduler-single-choice` as `malformed_wire` at `scheduler.entries[0].choice.choices`, because the randomized choice has fewer than two alternatives. | Test (TC-431) |
| FR-413-AC-14 | `FR413-R2-probabilities-do-not-sum-to-one` is schema-valid, then the reader refuses `invalid_runtime_input`/`invalid-value` at the scheduler entry's `choice` because its exact probability sum is not 1. | Inspection |
| FR-413-AC-15 | `FR413-R3-duplicate-choice` is schema-valid, then the reader refuses `invalid_runtime_input`/`invalid-value` at the scheduler entry's `choice` because its alternatives repeat a choice. | Inspection |
| FR-413-AC-16 | On FR-412-AC-24's induced chain, the `probability >= 3/4 [eventually E]` counterexample carries a deterministic scheduler and the `lower` certificate for `Pr(not eventually E)` with initial bound `1/2`; replay derives `{a}` as the event-free bottom target, checks the certificate, and applies `1/2 > 1 − 3/4` to settle `refuted`. Removing the scheduler, supplying an event-containing component, or using a lower bound at or below `1/4` prevents refutation. | Test (TC-432) |
| FR-413-AC-17 | A `ProbabilisticCounterexample.bound` has exactly one FR-413 form: `probability`, `mean-of-fraction`, and `long-run-fraction` each carry exactly `type`, `comparison`, and `threshold`; `quantile` carries exactly those plus `level`. The schema admits these four type spellings (`expected-total` is FR-413-AC-19) and each comparison permitted by FR-407, preserves the checked claim's comparison and threshold, and keeps quantile `level` separate from its measure threshold. It refuses missing or extra members, an unknown type or comparison, and a non-rational threshold or level; the result reader also refuses a quantile level outside `0 < level < 1` or a bound not equal to the checked claim. | Test (TC-431, TC-358) |
| FR-413-AC-18 | On a cyclic `INFINITE-TRACE` subject with an unwindowed `eventually`, `always`, or `until` claim, provider path-set search does not start and no path set is emitted, even when a finite set of paths would cross the bound. For an admitted subject, replay derives the accepting/rejecting bottom-component unions and verifies the `lower` certificate for the violating side: the lower bound exceeds `1 − θ` for `>= θ` and exceeds `θ` for `<= θ`. TC-433 covers the `always`, `until`, and `eventually <=` reproductions. | Test |
| FR-413-AC-19 | The `bound` of a counterexample to an `expected accumulate R until holds(B) <= c` or `>= c` claim is exactly `{"type": "expected-total", "comparison", "threshold"}`, with `comparison` `less-or-equal` or `greater-or-equal` as the claim writes it and `threshold` the exact `c` in the reward's unit. The `ProbabilisticBound` schema admits both and refuses the form with a `level` or any other extra member; the `StatisticalVerdict.bound` schema refuses `expected-total`. | Test (TC-431) |
| FR-413-AC-20 | The `bound` of an `expected elapsed until holds(B)` counterexample has exactly `type: "expected-elapsed"`, the claim's `comparison` (`less-or-equal` or `greater-or-equal`) and its exact rational `threshold` in the checked time unit. The backend-provider schema admits both comparisons and refuses a missing member, a strict or unknown comparison, a non-rational threshold, a `level` or any other extra member. `StatisticalVerdict.bound` refuses this exact-only form. | Test (TC-431) |
| FR-413-AC-21 | A timed expected-elapsed counterexample carries the canonical idle ProductActions directly in its scheduler or as alternatives of its existing randomized wrapper, including the exact `3/4` IdleDelay and `1/4` IdleObserve distribution. The schema rejects a one-alternative wrapper, an extra wrapper or alternative member and a non-rational probability. Replay checks the closed action body, enabledness, distinct alternatives, positive probabilities with exact sum 1, and original TS-5 continuation progress; schema admission alone establishes none of those semantic facts. | Test (TC-431) |

## Dependencies

- [FR-411](../../functional/analysis/FR-411-settle-probabilistic-claims-exactly.md)
  produces the counterexample.
- [FR-412](FR-412-probability-certificate.md) checks subsystem evidence.
- [FR-181](../../functional/runtime/FR-181-simulate-finite-executions.md)
  supplies step content and replay.

## References

- FSL ADR-028 WS-1 to WS-6, FS-9.
- Ticket: STD-137 (paired with QSL-371); the undefined-path members: QSL-2158.
- `proposals/backend-provider-v1/vectors.json` contains the randomized witness scheduler acceptance and refusal vectors.
