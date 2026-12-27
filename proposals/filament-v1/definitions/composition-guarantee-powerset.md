# `filament.composition.guarantee-powerset/v1`

The profile identity and normative semantics are defined for the FSpec
composition contract; executable qualification remains separate.

This definition is the fixed-point capability for cyclic assume-guarantee
composition in FR-176, FR-489 and FR-491. A checked composition selects it by
source identity and binds the same exact `DefinitionRef` in its checked-package
body and lock (FR-001, FR-322). Its identity is
`{authority: "agent-ix", identity: "filament.composition.guarantee-powerset/v1"}`.

For a cyclic strongly connected component (SCC), let `G` be its finite set of
qualified component-guarantee identities. The carrier is `P(G)`, ordered by
subset, with bottom `∅` and top `G`. Starting from `S_0 = ∅`, synchronous round
`i` checks each guarantee `g` under exactly `S_i ∩ D(g)`, where `D(g)` is its
source-authorized set of peer guarantees. A guarantee enters `S_(i+1)` exactly
when its strict FR-492 result for that request is `proved`; previously proved
guarantees remain in the set. No result from the current round may be used as
an assumption in that round.

The profile's transfer is total over admitted round requests: each guarantee
and round has exactly one strict FR-492 request/result pair, or the run ends
with that request's typed refusal, unsupported result, incomplete result or
cancellation. A missing result is not an empty or inconclusive success. The
transfer is deterministic by the complete request identity, and conflicting
results for one identity are invalid. Its sound monotonicity rule is proof
weakening: a valid proof established under an authorized peer set `A` remains
valid when checked under any authorized superset `B` (`A ⊆ B ⊆ D(g)`). Only
proved peers from the preceding round are authorized, so no external,
unlisted or same-round assumption may enter a request.

Because each valid proof only adds a member of finite `G`, the derived sets
are monotone and there are at most `|G|` strict growth rounds followed by one
equality round. Equality at `G` discharges the SCC. Equality at a proper subset
does not prove the remaining guarantees and settles unsupported. A valid
component refutation under the preceding proved assumptions settles the
composition refuted with that checked counterexample. Malformed provider
evidence, an unsupported provider result, an incomplete result or cancellation
preserves its typed refusal/outcome and is never overwritten by the stable
proper-subset outcome. Non-proof, non-refuting results add no guarantee.

The discharge record binds the profile definition and retains every round's
prior proved set and the exact FR-492 request/result for each guarantee. The
checker recomputes every next set from those results; provider-supplied set
summaries have no authority. The planner counts settlement steps against
`planner.max_steps`. Provider work remains subject to the exact FR-331 item
limits and settings.
