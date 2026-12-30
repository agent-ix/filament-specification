---
id: SR-834
title: "Risk and complexity review of exact probability corpus requirements"
type: SpecReview
analysis: risk-complexity
scope: "FR-842, IT-080, exact-probability-corpus-v1"
review_set: all
---
# Risk and complexity review of exact probability corpus requirements

## Summary

The corpus keeps a small set of fixed workloads and one deterministic seeded
control. NoFault-1000 produces large exact numerators, but its model is a
1,000-step chain and both external checkers complete in the recorded run. The
generator's byte output is retained and hashed. Tool-version drift is visible
in each run record and does not silently change the oracle or the result.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | The fixed horizons and explicit tool configuration bound the comparison inputs; the largest exact result is retained as a text log and checked without floating-point conversion. | FR-842-CON-1 to CON-3, IT-080-SC-02 to SC-04 |
