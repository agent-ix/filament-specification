---
id: TC-353
title: "Probabilistic claim forms, confidence parameters and evidence routing"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-407
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-408
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-290
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-640
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-475
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
---

# TC-353: Probabilistic claim forms, confidence parameters and evidence routing

## Description

Admit each claim form, apply the quantile reduction, check confidence-parameter identity rules, and route items by evidence kind without substitution.

## Test Procedure

Run each claim/provider vector through the real local Rust boundary named by the requirement and compare the complete typed result with the expected result. Checked-package clock-predicate shape vectors are V2 package inputs for schema qualification; they do not assert FSL source lowering or resolve NodeRef targets. PF-32 and PF-33 are downstream FSL semantic-reader contract vectors and are not run by this FSpec Rust crate. PF-36 through PF-39 are long-run semantic vectors for the native FSL reader/provider/checker boundary; their numerical results are not qualified by this FSpec crate's transport-schema tests. Register a statistical-only backend for RT vectors unless the vector says otherwise.

## Models

The models below are defined here in full; the citation names the FSL design record each one comes from. `ev` selects `filament.temporal.event-position.false-extension/v1`, `inf` selects `filament.temporal.infinite-trace/v1` and `timed` selects `filament.temporal.timed/v1`.

- **`Health`** and **`NoFault`** (from FSL ADR-024 §7.1). One object `n: Node { healthy: Boolean }`, initially `healthy = true`. Operation `Node::tick(fault)` has post `healthy = pre(healthy) and not fault`, with `random Node::tick(fault) ~ { true: 1, false: 9999999 };` and `workload Steady on Health { weight Node::tick = 1; }`. `NoFault` is `probabilistic NoFault using ev on Health under Steady on origin with alpha 0.01, beta 0.01, indifference 0.0005 { probability >= 0.999 [ always[0, 1000] holds(n.healthy) ] }`. Its exact value is `(9999999/10000000)^1000`.
- **`Service`** and **`P95`** (from FSL ADR-024 §7.2). One object `s: Server { phase: Phase, attempts: Int[0, 2] }`, `Phase` one of `Idle`, `Busy` and `Done`, initially `phase = Idle` and `attempts = 0`. `Server::request` has pre `phase = Idle` and post `phase = Busy and attempts = 0`. `Server::attempt(d, outcome)` has pre `phase = Busy` and post `attempts = pre(attempts) + 1`, with `phase = Done` when `outcome = Ok` or `pre(attempts) = 1` and `phase = Busy` otherwise. `Server::reset` has pre `phase = Done` and post `phase = Idle`. The declarations are `random Server::attempt(d) ~ { 1 ms: 90, 3 ms: 7, 12 ms: 3 };`, `random Server::attempt(outcome) ~ { Ok: 98, Fail: 2 };`, `reward duration on Server::attempt = d;` and `workload Steady on Service { weight Server::request = 1; weight Server::attempt = 1; weight Server::reset = 1; }`. One operation is enabled at each state. `M` is the measure `accumulate duration from holds(s.phase = Busy) until holds(s.phase = Done) within 10`. `P95` is `probabilistic P95 using ev on Service under Steady on origin with alpha 0.01, beta 0.01, indifference 0.01 { quantile 0.95 of (accumulate duration from holds(s.phase = Busy) until holds(s.phase = Done) within 10) <= 5 ms }`. `Pr(M <= 5 ms) = 24233/25000` and `Pr(M <= 2 ms) = 4491/5000`.
- **`Avail`**, **`LongRun`** and **`Monthly`** (from FSL ADR-024 §7.3). One object `v: Server { up: Boolean }`, initially `up = true`. `Server::tick(fail)` has pre `up` and post `up = not fail`; `Server::repair(ok)` has pre `not up` and post `up = ok`. The declarations are `random Server::tick(fail) ~ { true: 1, false: 1999 };`, `random Server::repair(ok) ~ { true: 9, false: 1 };` and `workload Steady on Avail { weight Server::tick = 1; weight Server::repair = 1; }`. `LongRun` is `probabilistic LongRun using ev on Avail under Steady on origin with alpha 0.01, beta 0.01, indifference 0.0002 { long_run_fraction holds(v.up) >= 0.999 }`, exact value `1800/1801`. `Monthly` is `probabilistic Monthly using ev on Avail under Steady on origin with alpha 0.01, beta 0.01, indifference 0.005 { probability >= 0.99 [ fraction holds(v.up) over [0, 10000] >= rational(999, 1000) ] }`, whose probability is about `0.959`.

## Vectors

| Vector | Input | Expected result |
| --- | --- | --- |
| PF-01 | Each FR-407 form over a model subject with one scheduler clause | Admitted; FR-290 kind `probabilistic-satisfaction` |
| PF-02 | `under Steady` naming a workload of another model | `foreign-workload` |
| PF-03 | A quantile claim over a subject where activation fails on some behaviours and one behaviour is censored | Not-activated behaviours are excluded from the conditional probability; the censored behaviour exceeds every finite threshold |
| PF-04 | `quantile 0.95 of M <= 5 ms` and `probability >= 0.95 [M <= 5 ms]` conditioned on activation over SP-01 | Same verdict; the conditional probability is `24233/25000` |
| PF-05 | `probability >= 1 [E]`; a threshold `5000 us` against a `duration` in ms | `qualitative-threshold`; exact conversion to `5 ms` |
| PF-06 | A claim with `alpha` and `beta` but no `indifference`; the same property at two confidence sets | `partial-confidence`; two distinct obligation identities |
| PF-07 | Changing the evidence kind, method or a budget of one item | Obligation identity unchanged |
| PF-08 | `Avail` with `reward cost on Server::tick = 1;` and `reward cost on Server::repair = 2;`, claim `long_run_fraction holds(v.up) weighted by cost >= 0.9` | Admitted; evaluates the weighted ratio |
| PF-09 | `Two` is one object `t: Box { done: Boolean }`, initially `done = false`, with `Box::go(d)` (pre `not done`, post `done`), `random Box::go(d) ~ { 1: 1, 3: 1 };`, `reward cost on Box::go = d;` and `workload W on Two { weight Box::go = 1; }`; `M` is `accumulate cost from holds(not t.done) until holds(t.done) within 1`, which is 1 or 3 with probability `1/2` each; claims `quantile 0.5 of M >= 3` and `quantile 0.5 of M >= 1` under `W` | Admitted; the first reduces to `Pr(M < 3 | activated) < 0.5`, which is false at `1/2`; the second reduces to `Pr(M < 1 | activated) < 0.5`, which is true at 0 |
| PF-10 | PF-09's `Two` with `M` changed to `accumulate cost from holds(t.done and not t.done) until holds(t.done) within 1`, which never activates; `quantile 0.5 of M >= 3` and `quantile 0.5 of M <= 1`, each under `W` and under every scheduler, with exact evidence; then `quantile 0.5 of M <= 1` under `W` with `alpha 0.01, beta 0.01, indifference 0.05`, statistical evidence and `max_draws` 100 | The claims hold vacuously and each exact item settles `proved`; the statistical item draws 100 non-activated samples and settles `incomplete`, `limit-reached` naming `max_draws`, value 100 |
| PF-11 | A `probabilistic` claim whose subject is a trace subject; `NoFault` with its `using` alias selecting a profile that is not a temporal profile; `NoFault` with `over (k: Int[0, 3])`, and with `over (o: Other)` for an object type no population of `Health` admits; `NoFault` with `over (m: Node)` | `trace-subject`, naming window aggregates; `not-temporal-profile`, naming the profile; `over-not-object-type` at the parameter's name, twice; admitted |
| PF-12 | `NoFault` with the event `always holds(n.healthy)`; `Deadline` (TC-374) with its event `eventually[0 ms, 4 ms] holds(m.delivered)`; under `inf`, `probability >= 0.99 [eventually holds(n.healthy)]`, `[eventually[0, 5] holds(n.healthy)]`, `[eventually[2, *] holds(n.healthy)]`, `[eventually eventually holds(n.healthy)]` and `[eventually true]` | `unsupported_construct` at the construct span (FR-048-AC-9); admitted; admitted as a reachability form; `unbounded-event`, twice; `not-state-predicate` at the operand, twice |
| PF-13 | `Monthly` as written; its event with threshold `0`, `1` and `rational(3, 2)` | Admitted; `fraction-bound-out-of-range` naming the bound, three times, never `qualitative-threshold` |
| PF-14 | `quantile 0.95 of (fraction holds(v.up) over [0, 10]) <= rational(1, 2)` over `Avail` under `Steady` | `quantile-over-fraction` |
| PF-15 | `NoFault` with `indifference 0.002`; with `alpha 1` | `invalid-confidence` naming `indifference` (`θ + ι = 1.001`); `invalid-confidence` naming `alpha` |
| PF-16 | `LongRun` with its scheduler clause written `under Steady fair weak Server::tick`; the same with `under every scheduler fair weak Server::tick` | `invalid_syntax`/`unexpected-token` at `fair`; admitted, with the fairness set in the obligation identity |
| PF-21 | On `Two`, parse and decide both quantile claim forms (`<=` and `>=`) at `level = 1/2`; verify the exact probability, mean-of-fraction, long-run-fraction and expected-reward forms use the comparisons admitted by FR-407 | The source operators are retained; quantile keeps `level` separate from its measure threshold and uses the two FR-407 readings |
| PF-22 | The timed traces of FR-407-AC-21, read by unweighted fractions over time windows | `2/3`, `1/3`, 1 and `1/2` (FR-407-AC-21) |
| PF-23 | The traces and rewards of FR-407-AC-22 and FR-407-AC-23 | `3/4` and 0; steps 2 and accumulate 4; censored; not activated |
| PF-24 | The `time tick` behaviour of FR-407-AC-24 | `3/4`, `3/4` and `1/2` |
| PF-25 | The idle-tail behaviours of FR-407-AC-25 | `(1 + m)/(2 + m)`; `1/2` where the idle tail begins at the window's end |
| PF-26 | The elapsed and steps traces of FR-407-AC-26 | 3 and censored; 4; censored; 3 and not activated; not activated |
| PF-27 | The time-locked behaviour of FR-407-AC-27, read by fractions over `[0, 5]`, `[0, 1]` and `[0, 2]` | 0 and 0 over `[0, 5]`; 1 and 1 over `[0, 1]`; `1/2` unweighted and 1 weighted over `[0, 2]` |
| PF-28 | The zero-weight behaviour of FR-407-AC-28, read by `fraction holds(P) over [0, 1]` weighted by `R` and unweighted | Weighted: window {first position}, total weight 0, undefined (division by zero); unweighted: `1/1 = 1` |
| PF-29 | Schema qualification places a NodeRef with the `clock_predicate` identity path at each closed `probabilistic_claim` body position: `from`, `until`, `predicate`, `left`, `right`, and `activation.guard` for `on each ... when` | The FSpec schema admits each reference shape. It does not resolve the target kind or Boolean type; the later FSL claim-body reader owns those checks and the dependent claim identity |
| PF-30 | PF-29 package vectors with a clock constraint bound `1 s` versus `1000 ms`, with `ge` versus `gt`, and with reversed DNF part or within-part constraint order | FR-640-AC-14: equivalent unit spelling and source order yield identical canonical bodies and structural ids; comparison changes yield different predicate and claim ids |
| PF-31 | Schema mutations: empty `parts`; an empty part; omit/duplicate the `predicate` binding; make its value bare or nested instead of a reference term; remove all constraints; nest the constraints aggregate; add an extra field | FR-475-AC-6 and FR-322-AC-555: the schema admits PF-29 positives and refuses each malformed closed shape at the expression body |
| PF-32 | Resolve the `predicate` reference of a checked `clock_predicate` to itself or to another `clock_predicate` node | FR-475-AC-7: the later FSL semantic reader refuses the recursive predicate target at its reference target locus |
| PF-33 | Resolve one bare constraint reference of a checked `clock_predicate` to a Boolean expression node rather than a `clock_constraint` node | FR-475-AC-7: the later FSL semantic reader refuses the wrong-kind constraint target at its reference target locus |
| PF-34 | A schema-valid checked package carries a claim that references `clock_predicate` before the FSL reader route admits it | FSL returns a typed unsupported result until a route reads the form; this vector is not run by the FSpec Rust crate |
| PF-35 | An FSL source claim uses an on-each clock-reading predicate in its `when` guard | Check-time typed refusal; no checked package or provider item is emitted. This vector is not run by the FSpec Rust crate and remains the QSL-3703 consumer contract |
| PF-36 | Two states `T` and `F`, predicate true only in `T`; at each state operations `stay` and `switch` respectively retain and toggle it; each takes exactly one time unit and resets the sole clock. A deterministic history scheduler alternates blocks in `T` and `F` of lengths `B_k = 2^(2^k)`, switching once between consecutive blocks. Read the delay-weighted, unweighted and constant-positive-reward long-run fractions. | Every history diverges in time. At successive block ends the fraction approaches 1 and 0 alternately, so `liminf = 0`, `limsup = 1` and both midpoint bounds fail on this admitted scheduler (FR-407-AC-29). A provider must not infer convergence from divergence or replace this history by a stationary one |
| PF-37 | A current fair random draw chooses one of two closed deterministic cycles with probability `1/2` each. The first has true residence 1 and false residence 1; the second has true residence 3 and false residence 1. Read a delay-weighted long-run fraction from before the draw. | Each class has a convergent pathwise ratio, respectively `1/2` and `3/4`; both directional expectations are `5/8`. The pooled ratio `(1 + 3)/(2 + 4) = 2/3` is not the claim value (FR-407-AC-30) |
| PF-38 | A run reaches a time-lock with `P` true; compare runs reaching a quiescent idle tail with `P` constant true or constant false, with arbitrary finite prefixes and admissible positive idle-tail delays. | Both time-lock readings are 0. Both delay-weighted idle-tail readings are 1 for true and 0 for false (FR-407-AC-31) |
| PF-39 | One clock is reset by each of two alternating operations. In the true phase the leaving guard/invariant admits delays `(1, 3]`; in the false phase the only leaving delay is 1. Compare free-delay long-run fractions weighted by delay, unweighted, and weighted by a declared reward of 1 per operation. | Delay-weighted lower infimum `1/2` and upper supremum `3/4`; the causal family `d_n = 1 + 1/(n + 2)` realizes the limiting infimum, and constant `d = 3` attains the maximum. Both other weightings are `1/2`. Subdividing a wait without taking an operation preserves every result (FR-407-AC-32) |
| RT-01 | `P95` with confidence parameters naming `statistical`, then naming `exact` with no exact candidate | Routed to the statistical backend; `unsupported`, `unsupported_projection`/`unsupported-requested-capability` |
| RT-02 | A claim `under every scheduler` naming `statistical`; `NoFault` with no confidence parameters naming `statistical`; an expected-reward claim naming `statistical` | `unsupported`, `every-scheduler`; `missing-confidence`; `exact-only-form`; no engine runs |
| RT-03 | An item with no evidence kind; with evidence kind `approximate` | `invalid-request`, `invalid_capability`/`absent-evidence-kind`; `unknown-evidence-kind` |
| RT-04 | `P95` with confidence parameters requested once per evidence kind, both backends registered | Two items, routed one to each backend, with separate terminal records; each item's limits that are omitted take their published defaults |
| RT-05 | `Health` with `tick`'s post loosened so that `fault = false` has two post-states, a claim with confidence parameters naming `statistical` | Negotiation settles `supported`; sampling stops at the first drawn step with two post-states and settles `unsupported`, `not-markov{state, transition, post_states}` naming both post-states |

## Expected Results

Each form, refusal and routing decision is exactly as stated; negotiation never substitutes one evidence kind for the other.
