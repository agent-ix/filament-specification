---
id: TC-2091
title: "Typed map-value node admission"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
---

# TC-2091: Typed map-value node admission

## Description

Verify that the checked-package reader admits typed map-value nodes and rejects
malformed entry shape, wrong key or value type, dependency mismatch and path
mismatch. Scope: FR-322-AC-659.

## Test Procedure

1. Admit a map type with `Text` keys and `Integer` values, and a map-value node
   containing two ordered entry aggregates with `Text` and `Integer` literal
   terms per entry.
2. Admit the same map-value type with an empty body aggregate and a mixed entry of
   checked references and inline literal terms.
3. Mutate the positive to use a body that is not an aggregate, an entry with
   one reference, an entry with three references, a key of a different type,
   a value of a different type, a missing or extra dependency, and a path that
   omits or reorders a target.
4. Read the positive node through the typed package view and confirm its map
   type and ordered literal/reference key-value terms.

## Expected Results

- Steps 1 and 2 are admitted; the typed read retains source entry order and
  key/value roles.
- Step 3 refuses without returning a partial package. Shape, dependency, path,
  and key/value type defects refuse `invalid_semantic_graph` at the map-value
  node.
