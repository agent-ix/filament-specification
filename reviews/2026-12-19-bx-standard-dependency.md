---
id: SR-803
title: "Dependency review of bounded execution standard requirements"
type: SpecReview
analysis: dependency
scope: "value-accounting.md; FR-181, FR-306, FR-460, FR-451; STD-801/802 acceptance and their named proposal/schema counterparts"
review_set: subset
---

## Summary

Mapped the final definition and requirement changes to route schemas, deadlines and qualification vectors. The final diff migrates downstream accounting consumers, adds the missing test vectors and represents workspace/storage admission as nested physical stops.

### Review selection

- Scope: large (4 requirements touched, cross-cutting value definition/schema and execution routes)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary
- Reason: the change introduces shared value-limit, storage and stop rules across routes and formats.
- Skipped: evidence: no corpus evidence review was selected by the method table; ears-conformance: rules span multiple requirements; risk-complexity: not required by the measured change; criterion-strength: dependency edges and coverage gaps are the focus.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-807 | high | The common definition cannot be retired coherently while consumers continue to depend on its identity and members. FR-331, FR-323, FR-322, conformance-corpus-v1/schema.json and native-diagnostics/value-complete artifacts remain downstream counterparts and must be included in the migration or explicitly excluded from the no-accounting acceptance. | STD-801; FR-331; FR-323; FR-322; conformance-corpus-v1/schema.json |
| FND-808 | medium | The new FR-181-AC-16 branch needs a TC-210 vector for different transition identities sharing a post-state key; without it, the required test dependency is absent. | FR-181-AC-16; TC-210 |
| FND-809 | medium | FR-306's expanded parity requirement relies on TC-226 to prove three independent properties (value-limit, search-limit and interruption semantics); the test case must be updated to cover each before the requirement is evidence-backed. | FR-306-AC-1; TC-226 |
| FND-825 | high | Resolved by the current definition fix: downstream consumers now have the R5 finite-deadline lifecycle, including inheritance, shortening and routes barred from disabling it. | value-accounting.md; QSL-4936 §7 R5 |
| FND-826 | medium | Resolved in the final diff: workspace/storage denial is a nested `PhysicalStop` under top-level `Physical`, with `class`, `setting`, byte `bound` and `requested`, and no semantic cause or `needed`; schemas and tests exercise both classes and reject mixed shapes. | value-accounting.md; FR-272; FR-323; FR-331; TC-426; TC-431; QSL-4936 §§3.4, 3.6, 7 R1-R2 |

## Final dispositions

FND-807, FND-808 and FND-809 are resolved by migrating the identified normative/schema consumers and adding the missing TC-210/TC-226 evidence. FND-825 and FND-826 are resolved: the deadline lifecycle is explicit, and physical workspace/storage denials use the nested physical form with explicit class, bound and requested bytes.
