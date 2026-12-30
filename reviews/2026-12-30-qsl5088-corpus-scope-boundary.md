---
id: SR-829
title: "Scope-boundary review of exact probability corpus requirements"
type: SpecReview
analysis: scope-boundary
scope: "FR-842, IT-080, exact-probability-corpus-v1"
review_set: all
---
# Scope-boundary review of exact probability corpus requirements

## Summary

Reviewed the corpus boundary against engine implementation, external tool behavior, and benchmark measurement. FSpec owns canonical inputs, exact row oracles and external outputs. FSL remains the product engine and measurement consumer; no approximate solver, production route, or execution-accounting requirement is introduced.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found in the scope-boundary analysis. | FR-842, IT-080, proposals/exact-probability-corpus-v1 |
