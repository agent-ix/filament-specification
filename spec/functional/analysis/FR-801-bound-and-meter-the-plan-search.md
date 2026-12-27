---
id: FR-801
title: "Bound, meter and complete the plan search"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-650
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-800
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-461
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-181
    type: references
---

# FR-801: Bound, meter and complete the plan search

## Description

When the planner searches the plan space of FR-800, it SHALL explore only
plans whose length is a value of the declaration's `domain`, SHALL bound
the search by named limits, and SHALL report
`optimal` or `infeasible` only after a complete exploration of that bounded
space, and `incomplete` naming the limit, its value and its setting
whenever a limit, a deadline or a cancellation stops it first.

## Inputs

The plan space (FR-800); the request's planner limits, deadline and
cancellation; the evaluation meter's `value limits and stops` limits.

## Outputs

A complete exploration that FR-650's result and certificates are built
from, or an `incomplete` stop record.

## Behavior

### The bounds

- The plan length SHALL be bounded by `max D`, the greatest value of the
  `domain` type; a plan whose length is not a value of `D` is never a
  result, although its prefixes are explored when a longer length is in `D`.
- Argument domains are finite (FR-800), so each state has finitely many
  steps and the bounded space is finite.

### The planner limits

The planner's limits type SHALL have these members, each a limit under
FR-461 Behavior 5 with the engine name `plan_search`:

| Member | Setting | Charged |
| --- | --- | --- |
| `max_states` | `plan_search.max_states` | one per distinct search node admitted (below) |
| `max_certificate_entries` | `plan_search.max_certificate_entries` | one per certificate entry the search writes |
| `max_state_key_bytes` | `plan_search.max_state_key_bytes` | FR-181's state-key byte limit, per key |

Each member is an unsigned 64-bit count, and a request that leaves a member
unset receives its published default:

| Member | Type | Default |
| --- | --- | --- |
| `max_states` | unsigned 64-bit integer, at least 1 | 10000000 search nodes |
| `max_certificate_entries` | unsigned 64-bit integer, at least 1 | 16777216 entries |
| `max_state_key_bytes` | unsigned 64-bit integer, at least 1 | 1048576 bytes |

The defaults follow the other engines' published defaults for the same
kind of resource: `max_states` is the model checker's state default;
`max_certificate_entries` is the certificate checkers' edge default, since a
plan certificate is read by the same kind of checker; and
`max_state_key_bytes` bounds one canonical state key at one mebibyte, far
above any finite model's key and well below the certificate byte ceiling.
The search has no work-unit limit: no member charges invocations, policy
monitor updates, goal evaluations, frontier comparisons or checker reads, and
`max_work`, `max_check_work` and `max_steps` are not members. The evaluation
meter's defaults are the value limits of FR-461 Behavior 6, not members of
this table.

- **Overriding.** A caller sets a member through the limits type's setter in
  the library, the plan request's `limits` member under the bare member
  name (FR-805), or `--limit plan_search.<member>=<n>` on the CLI (FR-461
  Behavior 3). A set member replaces its default for that request only; an
  unset member keeps its default. The outcome's `limits` member lists all
  three by setting name with the value in force, defaults filled (FR-805).
- **Invalid values.** A value of 0, a negative value, a non-integer, or an
  integer above 18446744073709551615 refuses the request
  `invalid_runtime_input`/`invalid-value` at the member's pointer
  (`/limits/<member>`) before any search; a value of the wrong JSON kind
  refuses `invalid_runtime_input`/`wrong-value-kind` there; an unknown member
  of `limits` refuses `invalid_runtime_input`/`unknown-member` there; and an
  unknown setting name on the CLI refuses as FR-461-AC-4 states (FR-805,
  FR-806).

The settings are distinct from the verification planner's
`planner.max_steps` (FR-492): the two engines share no limit, and
`plan_search.max_work`, `plan_search.max_steps` and `plan_search.max_check_work` are not settings.

- Every expression evaluation the search or the checker performs (the
  model's operations, clauses and invariants, the policy clauses, the goal
  and the objective) SHALL apply the eight semantic value limits in the
  [value limits and stops](../../../proposals/filament-v1/definitions/value-accounting.md)
  definition. A value-limit stop carries the portable stop record.
- A reached stage-owned planner limit SHALL stop the search with
  `incomplete`, naming that limit and its configured bound. It does not
  report a generic evaluator counter or denied operation charge.
- A caller cancellation stops it `incomplete` with `cancelled{source:
  requested}`, and the request deadline with `cancelled{source: deadline}`
  (FR-331 incomplete causes).
- An `incomplete` result SHALL carry the explored counts (`states`, `nan_objectives`,
  `undefined_objectives`) and, when an admissible plan was found, the best one found so far
  as FR-650 `feasible`; it never claims optimality or infeasibility.
- A state at which a model invariant cannot be decided is not expanded
  (FR-650), so an exploration that excluded one is not complete: the run
  settles `incomplete` with cause `invariant-undetermined` naming the
  invariant, carries the best plan found that passes through no such state,
  and feeds no certificate.

### Search nodes and completeness

- A *search node* SHALL be the tuple of the FR-181 canonical state key, the
  state of every named policy clause's monitor or automaton, safety or not
  (FR-803; a clause's state is the states of all its instances, in instance
  order), the step count so far and, for
  each per-step sum or count over `steps` that the goal or the objective
  reads, its accumulated exact value. Two prefixes with equal nodes have
  equal sets of admissible completions and equal objective contributions,
  so the search expands one of them.
- A per-step sum objective (FR-802) MAY drop the accumulated value from the
  node and keep only the prefix with the better accumulated value (cost
  dominance), because a completion adds the same cost to each.
- When the goal or the objective reads `steps` other than through a per-step
  sum or count (an indexed read, a comparison of two steps, an order-sensitive
  query), the search SHALL NOT merge prefixes: every node is a distinct plan
  prefix. The space is still finite.
### Exploration order

The *canonical sequential exploration* SHALL be this one order, so that the
reported plan, every count and every `incomplete` document are fixed by the
request alone (FR-804):

1. **Frontier.** The search expands nodes layer by layer, breadth-first by
   step count: every node of step count `k` before any node of step count
   `k + 1`, for `k` from 0 to `max D - 1`. Layer 0 is the initial node.
2. **Order within a layer.** The nodes of a layer are expanded in ascending
   order of these keys, the first differing key deciding: for a per-step
   sum objective, the accumulated value, ascending for `minimize` and
   descending for `maximize` (FR-802 comparison); then the node's
   representative prefix in FR-804's step order. A node's *representative
   prefix* is the prefix that admitted it; when a later prefix reaches an
   admitted node, the representative becomes the later prefix only when its
   accumulated value is strictly better (cost dominance), so equal values
   keep the earlier prefix.
3. **Expansion.** A node's successors are generated in FR-804's step order:
   operations in declaration order, then receivers, then arguments in the
   canonical value order of their types, and each invocation's distinct
   outcomes in FR-804's `(result, post-state)` order.
4. **Admission order.** The initial node is admitted first, counting one
   `max_states`. In a native state-model search, each
   operation/receiver/arguments invocation of an expanded node is attempted
   whether or not it is disabled or yields an admitted outcome; every
   distinct `(result, post-state)` outcome of that invocation is covered by
   the one invocation, and nondeterministic invocations are supported. Raw
   frame trials rejected by the postcondition or typed state admission are
   evaluation-accounting events only. The complete invocation outcome list is
   established before any outcome from it is admitted to the search; an
   evaluation-accounting stop during its enumeration stops `incomplete`,
   without assigning ordinals from a partial list. For each admitted
   outcome, in canonical outcome order, the policy clauses' monitors or
   automata are updated (FR-803) in the request's `policy` order, stopping at
   the first safety monitor that rejects; then, if a node with the same key is
   already admitted, the outcome is compared with it and nothing more;
   otherwise the new node is admitted, counting one `max_states`.
5. **Denial.** An admission is denied when it would take `states` above
   `max_states`. The search stops at the first denied admission; `explored`
   reports the admitted nodes only, so `states` is the number of admitted
   nodes.

A parallel search SHALL report the counts and the plan of this order.

The native invocation rule does not enumerate FR-819's continuous hybrid
trajectories. Hybrid plans retain their schedule/enclosure semantics and
their per-applied-step search.

- The exploration is *complete* when every node reachable from the initial
  node by enabled steps within `max D` steps, and admissible as a prefix
  (FR-803), was expanded. Only a complete exploration yields `optimal` or
  `infeasible`, and only a complete exploration feeds a `potential` or
  `closure` certificate.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-801-AC-1 | Over FR-650-AC-1's counter with `plan_search.max_states` set to 2, the result is `incomplete` with `limit-reached{limit: max_states, value: 2, setting: plan_search.max_states}`, and rerunning with `--limit plan_search.max_states=1000` returns `optimal`. | Test (TC-1951) |
| FR-801-AC-3 | A cancelled run is `incomplete` with `cancelled{source: requested}`; a run past its deadline with `cancelled{source: deadline}`; each carries its best plan as `feasible` when one was found and never `infeasible`. | Test (TC-1951) |
| FR-801-AC-4 | Over a model where `inc, dec` returns to the start state, the search admits one node for the start state at each step count and reports `states` equal to the number of distinct nodes, not the number of plan prefixes. | Test (TC-1951) |
| FR-801-AC-5 | A goal `Reach.steps[0].operation = M::Op::double` disables merging: `states` equals the number of admissible prefixes, and the result is still `optimal` with the plan whose first step is `double`. | Test (TC-1951) |
| FR-801-AC-6 | Setting `limits.max_steps` to 1 on TC-986 case 1's settlement request stops that settlement at `planner.max_steps` and leaves the plan search's effective limits unchanged. Each of `--limit plan_search.max_work=1`, `--limit plan_search.max_steps=1` and `--limit plan_search.max_check_work=1` refuses as an unknown setting name under FR-461-AC-4. | Test (TC-1951) |
| FR-801-AC-7 | FR-650-AC-1's request with no `limits` member writes an outcome whose `limits` is exactly `{plan_search.max_states: 10000000, plan_search.max_certificate_entries: 16777216, plan_search.max_state_key_bytes: 1048576}`; the same request with `limits` `{max_states: 500}` lists `plan_search.max_states` 500 and the two other defaults. `limits.max_states` 0, `-1`, `1.5` and 18446744073709551616 each refuse `invalid_runtime_input`/`invalid-value` at `/limits/max_states`, `"10"` refuses `wrong-value-kind` there, and `limits.max_steps` and `limits.max_work` each refuse `unknown-member` at their pointer, each exit `20` before any search. | Test (TC-2003) |
| FR-801-AC-8 | Over the counter (FR-650 "The counter fixture"), `plan_search.max_states` 2 gives `incomplete` with `explored.states` 2 (the initial node and node `(2, 1)` admitted, the admission of the next node denied) and plan `null`, and `plan_search.max_states` 1 gives `explored.states` 1; two runs of each give byte-identical documents. | Test (TC-1951) |
| FR-801-AC-9 | TC-1951's invocation fixture with domain `Int[1,1]`, false goal and empty policy completes with `explored.states` 4: the initial node and the three distinct outcomes of one invocation, the other invocation being disabled. Rejected raw frame trials add no node. | Test (TC-1951) |
| FR-801-AC-10 | Withdrawn: the plan search has no work limit, so no work allowance stops it before an invocation. | Withdrawn |
| FR-801-AC-11 | Withdrawn: the plan certificate checker has no `plan_search.max_check_work` bound. | Withdrawn |

## Dependencies

- [FR-461](../foundation/FR-461-name-the-limit-value-and-setting.md) owns
  limit naming and the evaluation meter's settings.
- FR-181 owns the canonical state key and its byte limit.
- [FR-650](FR-650-plan-and-optimize-over-a-state-model.md) owns the result
  kinds built from a complete exploration.
