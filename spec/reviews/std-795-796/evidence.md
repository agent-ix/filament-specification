---
id: SR-79504
title: "Evidence review of STD-795 and STD-796"
type: SpecReview
analysis: evidence
scope: "FR-323-AC-55..56; FR-331-AC-101..103; TC-278; TC-431; tests/support/diagnostic_stream.rs"
review_set: all
---

## Summary

The updated test cases cover omitted and explicit v1, v2 on a dual-policy
reader, v2 on a v1-only reader, unknown and malformed identities, logical
denial, physical failure, mixed provider policies, the v1 projection charge
point, and the v2 stop descriptor. A Rust schema test exercises the closed
request and diagnostic shapes. Cargo execution is pending the coordinator's
ix-build receipt.

### Review selection

- Scope: large (2 requirements; shared provider boundary changed)
- Methods: base, ears-conformance, integrity, evidence, dependency, failure-domain, scope-boundary, risk-complexity
- Reason: combined review of the cross-boundary policy rule.
- Skipped: none

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | Schema tests prove shape admission; BP-104 separately defines the downstream strict-reader control for matching each item's policy echo. The standard repo does not claim to implement that provider reader. | TC-431 BP-104, FR-331-AC-101..103 |
