---
id: SR-833
title: "Evidence review of exact probability corpus requirements"
type: SpecReview
analysis: evidence
scope: "FR-825, IT-079, exact-probability-corpus-v1"
review_set: all
---
# Evidence review of exact probability corpus requirements

## Summary

The evidence criteria have direct checks: schema validation and input closure,
byte-identical regeneration, exact rational result comparison, per-tool version
and tolerance records, and a censor path that cannot masquerade as a result.
The retained PRISM 4.12 and Storm 2.0.0 logs each agree exactly with the five
row oracles. No timing result is used to establish exact parity.

### Review selection

- Scope: large (measured: two requirements; new shared corpus schema, seeded generator and retained tool-result interface)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary, ears-conformance, object review
- Reason: the contract links exact oracles, generated inputs and external tool evidence across a new versioned format.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | The named criteria are observable and the retained logs contain exact results for both configured tools. | FR-825-AC-1 to AC-5, IT-079-SC-01 to SC-06 |
