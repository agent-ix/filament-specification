---
id: FR-043
title: "Evaluate identity and reachability in explicit finite graphs"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-005
    type: implements
  - target: ix://agent-ix/filament-specification/FR-204
    type: references
---
## Description

When evaluating an admitted finite-graph relation, the evaluator SHALL use the declared typed universe and qualified snapshot without substituting structural records, ambient lookups or a path cutoff.

## Inputs

A complete finite typed object environment, exact universe/snapshot identities, references, resolved edge field, `graph.max_nodes`, `graph.max_edges` and a bounded workspace grant for queue and visited-key storage.

## Outputs

An identity/reachability result with retained bindings, or a typed model/binding/refusal or incomplete execution.

## Behavior

Identity equality uses universe, stable object type and object ID, preserving snapshot qualifiers for reads. Traversal requires the same type/universe/snapshot and one-or-more edges over Ref(T), Option(Ref(T)) or ordered Seq(Ref(T),N). Check a discovered target before suppressing repeated expansion; expand each identity at most once. Reference cycles are permitted while structural containment remains acyclic. No opaque scalar gains navigation or implicit heterogeneous relation semantics.

Under the selected `filament.model.complete/v1` definition, "the same type" for traversal means conformance to the static edge type: in `reaches(a, b, e)`, `a` and `b` are `Reference<S>` values whose types conform to the owner `T` of edge `e`, `e` targets `Reference<T>`, identity keeps each object's most-specific type, and a snapshot mismatch is `wrong_snapshot`. Exploration is breadth-first in discovery order; edges are read in the edge value's own order (sequence order for `Seq`, the single target for `Ref` or a present `Option`). Each distinct object identity is expanded at most once and each edge element is examined once. The graph stage owns independent `graph.max_nodes` and `graph.max_edges` bounds over those visit events and reserves its queue and visited-key storage under a checked byte workspace bound before growth. Exhausting a graph bound is an operation-owned search stop; a byte admission denial is a nested physical workspace stop. These bounds do not charge nested value operations or add counters to the semantic value-limit set. The start is discovered but not reached, so `reaches(a, a, e)` is true only when an edge of `e` returns to `a` (a self-loop or a cycle), as FR-043-AC-2 requires; each target is checked for a snapshot mismatch or dangling reference and tested against `b` before its expansion is suppressed.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-043-AC-1 | The same typed object identity compares equal across pre/post of one universe while its field reads keep their respective observations; matching labels in different universes/types cannot substitute. | Test (TC-043) |
| FR-043-AC-2 | An isolated object does not reach itself; a self-loop or cycle back to the start does. Empty/absent outgoing edges stop expansion. | Test (TC-043) |
| FR-043-AC-3 | Branching ordered edges and duplicates preserve the reachability result without repeated expansion; a path longer than an implementation convenience threshold is not reported unreachable. | Test (TC-043) |
| FR-043-AC-4 | Duplicate objects, dangling targets in a declared-complete universe, mismatched traversal snapshots/types and unsupported edge shapes refuse; unavailable completeness stays incomplete. | Test (TC-043) |
| FR-043-AC-5 | Exhausting `graph.max_nodes` or `graph.max_edges` returns an operation-owned search stop rather than false; workspace denial returns nested `PhysicalStop{class: workspace}` before growth. The stop identifies the configured bound and requested bytes where applicable. An opaque UUID or recursive record cannot act as the missing graph representation. | Test (TC-043) |

## Dependencies

- [Detailed draft contract](../../../proposals/filament-v1/state-contract.md).
- [Shared grammar](../../../proposals/filament-v1/shared-grammar.md).

Accepted by FS03. Historical definitions and their acceptance remain separate;
this artifact does not establish implementation coverage.
