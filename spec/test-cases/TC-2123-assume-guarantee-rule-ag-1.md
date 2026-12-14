---
id: TC-2123
title: "Assume-guarantee rule AG-1: scope, shared subject, weakening, fairness and real refutation"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-176
    type: verifies
---

# TC-2123: Assume-guarantee rule AG-1: scope, shared subject, weakening, fairness and real refutation

## Description

Verify FR-176-AC-8 to FR-176-AC-15: rule AG-1 settles an acyclic
`assume-guarantee` composition `proved` only when its six conditions hold,
refuses claims outside its scope, compares subjects by model, effective
contracts and content digests, fills slots by weakening, applies the
restricted fairness implication with environment scheduling constraints,
keeps real refutations, and leaves every cycle `unsupported` on a route that
settles from its own run's premise items.

## Test Procedure

Use a domain package `M` with a Counter `c` (`value: Int[0, 3]`, operation
`inc`) and initial snapshot `start` holding `c.value = 0`. Component packages
`A` and `B` each select `M` and declare no contract on `M`'s operations.
`A::Bounded` is `always holds(c.value <= 3)`; `B::Capped` is the same clause.
Declare `compose S rule assume-guarantee` over `PA from A using M` and
`PB from B using M`, with `guarantee PA::Bounded; guarantee PB::Capped;` and
`rely PB::Capped on PA::Bounded;`. Run through the real local Rust boundary:

1. Settle `S` with both component items `proved`. Then, one per run: add the
   mutual `rely PA::Bounded on PB::Capped`; make `PA::Bounded`'s result
   `inconclusive`; make `B`'s snapshot `start` differ in bytes; supply a
   fairness constraint no `supplies` constraint implies; remove
   `guarantee PA::Bounded` so the `rely` interface is absent (AC-8).
2. In four runs: make `guarantee PB::Capped;` name a probabilistic claim of
   `B`; make it name a hyperproperty declaration of `B`; replace `PB::Capped`
   with a clause of `B` under the counted-window profile, keeping the `rely`
   edge to the infinite-trace `PA::Bounded`; make `PA::Bounded`'s item bounded
   with one domain bound different from `PB::Capped`'s item (AC-9).
3. Give `B` another model package; give `B` a `pre` clause on `M::Counter::inc`;
   give `B`'s snapshot `start` the same label and different bytes; in each,
   keep the native subject key (`initial_states`, `proof_bounds`, `universes`)
   equal to `A`'s (AC-10).
4. Offer for `PB::Capped`'s slot (assumption set `{PA::Bounded}`): a `proved`
   record made under no assumptions; a `proved` record naming a peer outside
   the set; a `refuted` record and an `inconclusive` record made under no
   assumptions (AC-11).
5. On a model where operation `Op` has two identities, each enabled only in
   one of two states that a toggling operation alternates, declare a liveness
   guarantee under (`weak`, `Op`, `whole`). Supply only
   (`weak`, `Op`, `each`); then (`strong`, `Op`, `each`); then an
   `environment` member whose scheduling constraint is
   (`weak`, `Op`, `whole`) (AC-12).
6. Replace `PB::Capped` with `always holds(c.value <= 2)` so a reachable
   state violates it; then use a liveness guarantee refuted by a lasso with a
   closure stutter step, and one refuted by a lasso that does not satisfy a
   `supplies` constraint (AC-13).
7. On the planner library route, select and hold
   `filament.composition.guarantee-powerset/v1` for a two-guarantee cycle in
   which one liveness guarantee holds only under its peer's supplied fairness;
   make its round-0 result `refuted` by a lasso that does not satisfy that
   fairness (AC-14).
8. On a route that settles from its own run's premise items, select two
   invariants that rely on each other with the powerset profile selected and
   held; then two liveness guarantees `eventually holds(a)` and
   `eventually holds(b)` that depend on each other over a model that does
   neither (AC-15).

## Expected Results

1. `proved`, `decisive-witness` for the base case; no mutation settles
   `proved`.
2. In order: `missing_declaration`/`missing-name` at the member, twice, with
   no item derived; `unsupported`, `unsupported-requested-capability`,
   `detail` kind `composition`, form `assume-guarantee`, `reason` `item-kind`
   naming the counted-window guarantee; the same with `reason` `extent`
   naming the edge. No premise result is read in the last two.
3. Each `unsupported` with `reason` `subject`; equal native subject keys do
   not change it.
4. The unassumed `proved` record fills the slot and the record names used set
   `[]`; the record naming an outside peer does not fill it; neither the
   `refuted` nor the `inconclusive` record fills it.
5. `inconclusive`, `premise-unproved` naming the `fairness` slot derived
   from (`weak`, `Op`, `whole`) with only `weak each`; `proved` with `strong each`; `proved`
   with the environment constraint, the discharge record listing it in the
   conclusion fairness.
6. `refuted`, `decisive-counterexample`, carrying the reachable violation;
   each liveness case `inconclusive`, `premise-unproved`, `result` `refuted`,
   the component item keeping its own `refuted` record.
7. The round adds no guarantee and the composition is not `refuted`.
8. Both settle `unsupported`, form `fixed-point`, both guarantees in edge
   order, before any premise is read; neither is ever `proved`.
