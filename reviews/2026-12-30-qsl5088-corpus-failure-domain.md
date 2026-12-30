---
id: SR-826
title: "Failure-domain review of exact probability corpus requirements"
type: SpecReview
analysis: failure-domain
scope: "FR-840, IT-080, exact-probability-corpus-v1"
review_set: all
---
# Failure-domain review of exact probability corpus requirements

## Summary

Reviewed failures around missing executables, malformed or absent model inputs, generator drift, and disagreement between external results and exact oracles. The schema distinguishes recorded and censored tool runs; the integration procedure does not promote censored rows to results. Current recorded logs contain matching exact outputs from both tools.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found in the failure-domain analysis. | FR-840, IT-080, proposals/exact-probability-corpus-v1 |
