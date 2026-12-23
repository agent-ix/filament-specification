---
id: TC-975
title: "Compare required feature sets"
type: TC
relationships:
  - target: "ix://agent-ix/filament-specification/FR-486"
    type: verifies
---
# TC-975: Compare required feature sets

## Description

Exercises decoded feature-set comparison during projection and proof matching.

## Test Procedure

Validate artifact and semantic references with empty, singleton and reordered
unique features. Submit a SemanticRef with different inner and outer language,
profile or feature membership, one mutation at a time. Submit escape-equivalent
duplicate features and an unknown feature. Look up a strict-reader proof with
reordered features, then repeat after changing one member. Separately reorder
two references in a sequence that the caller declares ordered.

## Expected Results

The same decoded feature set passes projection and proof lookup in either
order. A projection mismatch and duplicate decoded features refuse as
invalid-wire. An unknown feature refuses interpretation. A changed proof
member fails lookup and a changed sequence order fails ordered comparison.
