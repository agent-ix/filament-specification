---
id: SR-825
title: "Base review of exact probability corpus requirements"
type: SpecReview
analysis: base
scope: "FR-825, IT-079, exact-probability-corpus-v1"
review_set: all
---
# Base review of exact probability corpus requirements

## Summary

Reviewed FR-825 and IT-079 against the base checklist, FR-809, and the exact-probability-corpus-v1 schema, manifest, generator, inputs, and retained results. The fixed row set, exact-oracle forms, command provenance, tolerance/version fields, and seeded-control bytes are closed and linked.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found in the base checklist. | FR-825, IT-079, proposals/exact-probability-corpus-v1 |
