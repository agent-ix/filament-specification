---
id: SR-835
title: "EARS and conformance review of exact probability corpus requirements"
type: SpecReview
analysis: ears-conformance
scope: "FR-842, IT-080, exact-probability-corpus-v1"
review_set: all
---
# EARS and conformance review of exact probability corpus requirements

## Summary

The requirement statements name the corpus, generator, recorder, and external
tool results as actors. Each statement has one normative behavior. The
acceptance criteria identify manifest fields, deterministic bytes, exact
oracles, tool configuration, and censored-run outcomes with observable tests.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | The requirement and integration procedure use specific actors and falsifiable row-by-row outcomes; Quire reports both documents grammar-clean. | FR-842, IT-080 |
