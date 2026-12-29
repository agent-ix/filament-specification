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
2. With all three tools available, run once with no `--oracle` option and verify that SANY, TLC and Lean do not run. Then select each with its matching `--oracle` option in separate runs; verify SANY parses the TLA+ file, TLC returns the expected invariant verdicts for the counter and lock, and Lean elaborates each Lean golden file with no error or `sorry`.
3. Repeat each explicitly selected oracle run with that tool unavailable. Verify the selected oracle is recorded as unavailable and the golden-comparison result is unchanged; the other oracles remain unselected.
4. With no `--measure-benchmarks` option, verify no timing qualification runs. Then select it, measure FSL and TLC elapsed wall time for each comparable latest-target row, and compute the median FSL/TLC wall-time ratio for each row.
5. Inspect the crate dependencies.

## Expected Results

- Step 1: byte-equal.
- Step 2: no oracle runs in the default invocation; each selected available oracle returns its expected parse, verdict or elaboration result.
- Step 3: each selected but unavailable oracle is recorded unavailable, and golden comparison remains unchanged.
- Step 4: measurement runs only when explicitly selected, and each comparable row's median FSL/TLC wall-time ratio is at most 1.0; state counts and internal work need not match.
- Step 5: no target library dependency.
