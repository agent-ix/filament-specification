---
id: SR-805
title: "Scope and boundary review of bounded execution standard requirements"
type: SpecReview
analysis: scope-boundary
scope: "value-accounting.md; FR-181, FR-306, FR-460, FR-451; STD-801/802 acceptance and their named proposal/schema counterparts"
review_set: subset
---

## Summary

Allocated the final definition change across value operations, storage owners, runtime routes, providers and conformance consumers. Downstream owners and TC-210/TC-226 evidence are included, and workspace/storage denials preserve the design's nested physical boundary.

### Review selection

- Scope: large (4 requirements touched, cross-cutting value definition/schema and execution routes)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary
- Reason: the change introduces shared value-limit, storage and stop rules across routes and formats.
- Skipped: evidence: no corpus evidence review was selected by the method table; ears-conformance: rules span multiple requirements; risk-complexity: not required by the measured change; criterion-strength: criteria are concrete enough for this pass.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-813 | high | The standard owns a cross-route value-limit and stop contract, but the enumerated change misses downstream owners in FR-331, FR-323, FR-322 and the conformance-corpus schema. Those artifacts still define provider/runtime wire fields and reader outcomes in accounting terms; leaving them untouched violates the stated no-accounting acceptance and splits ownership of the stop format. | STD-801; FR-331; FR-323; FR-322; conformance-corpus-v1/schema.json |
| FND-814 | medium | FR-181-AC-16 adds a second transition-identity branch but does not yet have its corresponding TC-210 vector. The test artifact must cover the simulator's edge identity boundary. | FR-181-AC-16; TC-210 |
| FND-815 | medium | FR-306 changes execution outcome ownership across backends; TC-226 must explicitly cover deterministic value/search limits separately from non-identical deadline/cancel stops to test that boundary. | FR-306-AC-1; TC-226 |
| FND-829 | high | Resolved by the current definition fix: the intake/publication path owns inherited monotonic deadlines, request shortening and external-route restrictions. | value-accounting.md; QSL-4936 §7 R5 |
| FND-830 | medium | Resolved in the final diff: no workspace/storage causes were added. Those denials are nested `PhysicalStop` classes under top-level `Physical`, with explicit class, setting, byte bound and requested amount, in line with QSL-4936 §3.6 and R1/R2; semantic stops retain `needed`. | value-accounting.md; FR-272; FR-323; FR-331; TC-426; TC-431; QSL-4936 §§3.4, 3.6, 7 R1-R2 |

## Final dispositions

FND-813, FND-814 and FND-815 are resolved by migrating the downstream owners and adding the missing TC-210/TC-226 coverage. FND-829 and FND-830 are resolved; the only physical denial change is the explicit nested `PhysicalStop` shape, not an expansion of top-level causes.
