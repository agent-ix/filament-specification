---
id: SR-168606
title: "Risk and complexity review of FR-196 function-contract abstraction"
type: SpecReview
analysis: risk-complexity
scope: "FR-196-AC-12, FR-196-AC-13, TC-2128, TC-2129"
review_set: subset
---

## Summary

Scored the new contract abstraction gate for technical risk and volatility. The tool accepts an assumption-based caller result even when its contract proof fails, so the result join is the highest-risk implementation point.

### Review selection

- Scope: large (measured: 1 requirement and 2 test cases; novel trust boundary and external verifier behavior)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary
- Reason: incorrect pairing can turn an invalid contract into a false proof.
- Skipped: ears-conformance: unavailable in installed SpecReview schema; grammar is clean. Object review: no new object type. Security analysis: not an auth/security feature.

## Risk register

| Requirement | Technical risk | Volatility | Drivers | Mitigation |
| --- | --- | --- | --- | --- |
| FR-196-AC-12 | High | Medium | Kani's driver does not suppress caller success when a function contract fails; contract APIs are experimental. | Keep calls inline until the runner joins both exact results; retain healthy, wrong-contract, caller-only and identity controls. |
| FR-196-AC-13 | High | Medium | The abstraction adds postcondition and havoc/type assumptions that must not be omitted or misclassified. | Require Codegen's typed assumption integration and mutation controls before enabling substitution. |

## Top hazards

1. FR-196-AC-12: caller proof credit can be unsound if result aggregation trusts Kani's caller entry or process exit alone.
2. FR-196-AC-13: unlisted havoc/type assumptions can silently expand the trusted premise set.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found; the requirement keeps substitution disabled until its mitigating mechanisms are delivered. | FR-196-AC-12, FR-196-AC-13 |
