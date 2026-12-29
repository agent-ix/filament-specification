---
id: TC-1977
title: "Export golden text and optional target oracles"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-818
    type: verifies
---

# TC-1977: Export golden text and optional target oracles

## Description

Verify byte-exact golden comparisons and explicitly selected SANY, TLC and Lean oracles. Scope: FR-818-AC-1 to FR-818-AC-5.

## Test Procedure

1. Export every corpus request and compare with its golden files.
2. With no `--oracle` option, verify that SANY, TLC and Lean do not run; then select each with its matching `--oracle` option and record only that oracle.
3. For each selected oracle, verify tool absence is recorded as unavailable and does not change the golden-comparison result.
4. Inspect the crate dependencies.

## Expected Results

- Step 1: byte-equal.
- Step 2: selected TLC returns expected invariant verdicts when available. Every comparable row in the latest target has median wall time at most 1.0 second; state counts and internal work need not match.
- Step 3: selected Lean has no error and no `sorry` when available.
- Step 4: no target library dependency.
