---
id: SR-828
title: "Dependency review of exact probability corpus requirements"
type: SpecReview
analysis: dependency
scope: "FR-842, IT-080, FR-809, exact-probability-corpus-v1"
review_set: all
---
# Dependency review of exact probability corpus requirements

## Summary

Reviewed the explicit dependency from FR-842 to FR-809, ADR-028 §16a's comparison rows, and the integration test's use of the corpus contract. The proposal owns input and result evidence only; it does not redefine probabilistic semantics or add a product route.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found in the dependency analysis. | FR-842, IT-080, FR-809, ADR-028 §16a |
