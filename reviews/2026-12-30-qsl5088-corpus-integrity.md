---
id: SR-827
title: "Integrity review of exact probability corpus requirements"
type: SpecReview
analysis: integrity
scope: "FR-840, IT-080, exact-probability-corpus-v1"
review_set: all
---
# Integrity review of exact probability corpus requirements

## Summary

Reviewed whether row identity, model/property inputs, exact rational expectations, tool versions, tolerances, and raw outputs remain linked without substitution. The schema fixes all five row IDs, closes both tool records, limits paths to model/result files under the corpus root, and rejects missing run metadata. Exact outputs are checked as rational strings, not converted to floats.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found in the integrity analysis. | FR-840, IT-080, proposals/exact-probability-corpus-v1 |
