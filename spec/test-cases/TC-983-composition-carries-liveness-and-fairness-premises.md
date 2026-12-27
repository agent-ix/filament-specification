---
id: TC-983
title: "Composition carries liveness and fairness premises"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-489
    type: verifies
---

# TC-983: Composition carries liveness and fairness premises

## Description

Compose two components and settle each premise, mismatch and cycle separately.

Scope: FR-489-AC-1 to FR-489-AC-14, including AC-13's fixed-point settlement precedence and AC-14's powerset iteration.

## Test Procedure

Components `Producer` and `Consumer` are checked packages that select one
shared model package and add no contract to its operations, so each edge
joins one shared subject (FR-176 "Shared subject"). `Consumer`'s
liveness guarantee `always (holds(received) implies eventually holds(done))`
depends on `Producer`'s `always eventually holds(sent)` under
`fair weak each Producer::send`, and relies on the safety guarantee
`always holds(sent_count >= received_count)`. Run through the real local Rust
boundary:

1. Supply all premises, each discharged by a proved guarantee naming its own
   subject, under a supported composition rule.
2. Supply the liveness dependency as one success flag; then as the four lists.
3. Supply the liveness dependency's guarantee over `Consumer` instead of
   `Producer`, then a weaker liveness claim, then a safety guarantee, each as
   a supplied guarantee that does not name a discharge record.
4. Declare `compose Sys rule assume-guarantee` over `Producer` and `Consumer`
   with `depends Producer::Sends on Consumer::Done` and
   `depends Consumer::Done on Producer::Sends` (a mutual progress cycle). Run
   it without a profile selection and with the exact profile selected but not
   bound to the declaration by `using`. Also run it under `rule interface`,
   `rule protocol-refinement` and `rule refinement-transfer` with the exact
   profile selected, bound by `using`, and a provider registered that answers
   `proved`. Then run the same cycle through the planner route with the exact held
   `filament.composition.guarantee-powerset/v1` profile and all component
   guarantees proved, recording each synchronous round and the final equality
   round. Mutate a recorded result's component package or guarantee clause;
   also supply an unauthorized peer assumption and a peer not proved in the
   preceding round.
5. Supply a premise discharged by an accepted plugin result carrying certification `trusted`; then a premise supplied only as an assumption with no plugin result; select an
   unsupported rule; fail a component check with a liveness lasso that does
   not satisfy the supplied fairness; deny a work-unit bound.
6. Supply a discharge record whose guarantee subject differs from its premise's
   subject; one whose identity names no settled result; one whose referenced
   result is `inconclusive`; add an unrelated supported claim to each request.
7. Give a `rely` a peer clause `Producer` declares no guarantee for; then give
   `Consumer`'s `rely` a declared peer guarantee conditional on a fairness
   constraint no `supplies` constraint implies; then, with both peer
   interfaces declared and not weaker, leave the peer guarantee's result
   absent, `tested`, `inconclusive`, and over `Consumer`'s subject.
8. In the selected profile cycle, make one provider return a valid `refuted`
   result under the exact previous-round assumption set whose counterexample
   is real (a reachable safety violation on the shared subject); separately submit
   malformed/mismatched evidence and provider outcomes `unsupported`,
   `incomplete` and cancellation. Also return `inconclusive`, `tested`,
   `measured`, `declined` and absent results, and exercise a stable proper
   subset. Exhaust `planner.max_steps` and an applicable FR-331 item-specific
   limit in separate runs.

## Expected Results

1. `proved`, `decisive-witness`, with the premise discharge record.
2. The flag refused `invalid_runtime_input`/`wrong-value-kind`; the four lists accepted.
3. Each `inconclusive`/`premise-unproved` naming the premise, premise undischarged.
4. With no profile selected, with the profile selected but not bound to the
   declaration, and under every rule other than `assume-guarantee` even when
   the exact profile is selected and bound, the existing composition item
   settles `unsupported`, `unsupported-requested-capability` naming kind
   `composition`, form `fixed-point` and both guarantees, before any provider
   call; no `fixed-point` request item is derived. With the exact held profile
   bound to an `assume-guarantee` declaration, the
   planner-local item records the empty initial set, each synchronous round's
   exact FR-492 requests/results under only the preceding-round authorized
   assumptions, the derived strictly growing sets and the final equality
   round. Only `proved` results enter the next set. Changed package/clause
   identity, an unauthorized assumption and a peer absent from the preceding
   round are refused; a stable full set discharges the cycle.
5. `proved` with certification `trusted` citing the plugin result; `inconclusive`/`premise-unproved` naming the premise and the assumption; `unsupported` naming the capability; `inconclusive`/`premise-unproved`; FR-360 `failed` with FR-241 `resource-incomplete` (FR-331 `incomplete`) naming the limit; the outcomes stay distinct.
6. The first two refused `invalid_runtime_input`/`invalid-value` naming the member; the third leaves the premise undischarged (`inconclusive`/`premise-unproved`); the unrelated claim settles in each.
7. The first two `refuted`, `decisive-counterexample`, `mismatch` naming
   `Producer`, the clause and `absent`, then `weaker`; each of the four others
   `inconclusive`/`premise-unproved`, never `refuted`.
8. A valid `refuted` result whose counterexample is real settles the
   composition `refuted` with its checked counterexample. Malformed/mismatched evidence is refused. Provider
   `unsupported`, `incomplete` and cancellation preserve their typed outcome
   and cause. `inconclusive`, `tested`, `measured`, `declined` and absent
   results add no guarantee; a stable proper subset then settles
   `unsupported`. Exhausting either bound settles typed `incomplete` without
   discharging a partial set; none of these outcomes is overwritten by stable-
   subset handling.
