---
id: TC-043
title: "Evaluate identity and reachability in explicit finite graphs"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-043
    type: verifies
---
## Description

Accepted portable controls for [FR-043](../functional/foundation/FR-043-evaluate-finite-graph-relations.md).
No executable test or observed coverage is claimed.

## Test Procedure

Construct explicitly finite isolated, self-loop, two-node cycle, branching/duplicate-edge and long-chain environments. Compare pre/post identities and same labels in another universe/type. Independently introduce duplicate object keys, a dangling edge, a snapshot mismatch, unsupported edge shape, missing completeness, `graph.max_nodes` one below the next discovery, `graph.max_edges` one below the next edge examination, and a workspace grant one byte below the checked queue/visited-key reservation.

## Expected Results

Results distinguish positive-length reachability from reflexive equality, preserve exact graph identity and terminate by finite visited identities. Each graph bound produces its operation-owned search stop before the denied visit; the byte case produces nested `PhysicalStop{class: workspace, bound, requested}` before growth. Refusals/incompleteness remain typed; no cutoff, missing node or unsupported representation produces a false unreachable result.
