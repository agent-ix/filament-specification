---
id: FR-176
title: "Compose assume-guarantee protocol contracts"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-007
    type: references
---

# FR-176: Compose assume-guarantee protocol contracts

## Description

When composing protocol contracts, the analyzer SHALL prove compatibility and
discharge each component guarantee only from declared environment assumptions
and independently established sibling guarantees.

## Inputs

Component protocols, typed interfaces, assumptions, guarantees, dependency graph
and selected proof profile.

## Outputs

Compatible composition with discharged obligations, incompatibility witness,
typed unsupported, refused or inconclusive result.

## Behavior

Composition aligns exact role/message/channel/value identities. Every guarantee
records the assumptions used. A dependency cycle is discharged only with the
explicit sound fixed-point rule selected and held by the matching composition
profile; otherwise the existing composition item settles `unsupported` without
treating the cycle as self-justifying.

## Discharge fixed point

The analyzer forms a dependency graph whose nodes are qualified guarantees and
whose edges name the assumptions used in their proofs. Acyclic nodes are
discharged in topological order. A cyclic strongly connected component (SCC) is
accepted only when its `component_composition` declaration binds the exact
selected definition `filament.composition.guarantee-powerset/v1` (FR-491). Its
finite lattice is the powerset of the SCC's qualified guarantee identities,
ordered by subset, with bottom the empty set and top the complete SCC. The
profile identity is versioned: another lattice, proof rule or convergence rule
requires another exact definition identity.

For a cyclic SCC `G`, the profile starts at `S_0 = ∅`. In round `i`, each
guarantee `g` is checked under exactly `S_i ∩ D(g)`, where `D(g)` is the set of
peer guarantees named by `g`'s declared `rely` and `depends` members. The
component provider supplies the ordinary FR-492 component-guarantee result
under that exact assumption key. The next set is `S_(i+1) = S_i ∪ P_i`, where
`P_i` contains exactly the guarantees whose round result is `proved`. This is
synchronous: no proof from round `i` is an assumption of another check in round
`i`.

The transfer is deterministic by the exact request identity and result: one
result per guarantee and round, with no conflicting duplicate result. Its
soundness rule is assumption weakening: a valid proof under an authorized
assumption set remains valid under any superset of that set that contains only
the same SCC's declared peer guarantees. This rule makes the powerset transfer
monotone; a provider's increasing values alone are not evidence of soundness.
The checker validates each round result against its strict FR-492 request,
component subject, guarantee, exact assumption subset and selected profile
definition. The discharge record retains the profile `DefinitionRef`, every
round's assumption set and every exact request/result pair. It records no
provider-supplied value without the result that establishes it.

A valid `refuted` component result under that exact preceding-round assumption
set settles the composition `refuted` with its checked FR-331 counterexample.
A malformed or mismatched request/result is refused; an `unsupported`,
`incomplete` or cancelled provider outcome retains its typed cause. None is
replaced by stable-set handling. `inconclusive`, `tested`, `measured`,
`declined` and `absent` results add no guarantee; rounds continue while the
derived set grows, and a stable proper subset then settles `unsupported`.

When `S_(i+1) = S_i = G`, the SCC is discharged at the least fixed point. When
the set stabilizes before it is `G`, the cycle remains `unsupported`; a stable
proper subset does not discharge any guarantee of the SCC. If planner work
exceeds `planner.max_work`, or an exact provider item reaches one of its
applicable FR-331 item-specific limits, the composition is `incomplete` with
that typed limit. Each guarantee check and each recorded iteration is charged
to the planner before it is performed or retained. The finite lattice has at
most `|G|` strict growth rounds, followed by one equality check; no separate
unbounded convergence search is permitted. No guarantee in a cycle is
available as an assumption before the profile rule establishes the complete
fixed point.

The selected profile is a source identity, not arbitrary caller-supplied
lattice data. The checker resolves its versioned definition from the held
composition-profile definitions, requires the composition body's profile
reference to match exactly one `composition_profile` selection in the checked
package lock, and verifies the same `DefinitionRef` in the fixed-point record.
An absent, unheld or mismatched profile cannot authorize a cycle.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-176-AC-1 | Compatible components produce a composed graph and complete assumption-to-guarantee discharge record. | Test (TC-207) |
| FR-176-AC-2 | Type/protocol premise mismatch produces the smallest incompatible interface witness. | Test (TC-207) |
| FR-176-AC-3 | A circular proof dependency without the matching selected and held profile, or under a rule other than `assume-guarantee`, settles the existing composition item `unsupported` without treating the cycle as self-justifying. | Test (TC-207) |
| FR-176-AC-4 | A supported cyclic composition records every fixed-point iteration and its monotone convergence premise. | Test (TC-207) |
| FR-176-AC-5 | Changing a component identity, interface type or environment assumption invalidates every dependent discharge. | Test (TC-207) |
| FR-176-AC-6 | For the versioned guarantee-powerset profile, a cyclic SCC starts at the empty set, each synchronous round records one exact FR-492 request/result for each guarantee under only the previous round's declared peer subset, and only `proved` results enter the next set; a provider cannot add an unlisted or same-round assumption. The checker admits the complete fixed point only when the profile `DefinitionRef` matches the body and lock, and the record shows strict monotone growth to all guarantees followed by the equality round. | Test (TC-207) |
| FR-176-AC-7 | A result under assumptions `S` remains valid under every authorized superset `T`; the profile checker rejects a supplied round result whose exact key names an undeclared peer or an assumption unavailable in the preceding round. A valid `refuted` result settles the composition `refuted` with its checked counterexample; malformed evidence is refused, and provider `unsupported`, `incomplete` or cancellation preserves its typed outcome before stable-set handling. Only valid non-refuting results can end a stable proper subset as `unsupported`; exhausting `planner.max_work` or an applicable FR-331 item limit settles typed `incomplete` without a partial proof. | Test (TC-207) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
