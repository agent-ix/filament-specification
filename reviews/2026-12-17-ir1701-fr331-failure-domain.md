---
id: SR-021
title: "Failure-domain review of FR-331 effective-range field loci"
type: SpecReview
analysis: failure-domain
scope: "FR-331-AC-95, FR-331 proof-scope reader behavior, TC-431 BP-93"
review_set: subset
---

## Summary

Checked malformed, stale, ambiguous, and semantically invalid field paths. The wire schema rejects empty and non-string paths and prevents `members` on authored-precondition or state-constraint; the checked reader rejects unknown fields, wrong declaring nodes, and fields that are not bounded integers.

### Review selection

- Scope: large (measured: one requirement criterion and one shared wire format changed, with one linked requirement and one test case checked)
- Methods: base, integrity, dependency, failure-domain, scope-boundary, object review
- Reason: this document records the failure-domain lens selected for a shared result-format change.
- Skipped: evidence: no evidence-only change; EARS conformance: no EARS pattern or modality changed; risk-complexity: no new algorithm or resource claim; security: no trust or authorization boundary changed; criterion-strength: AC-95 remains concretely falsifiable.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found. Refusal location is the effective-range entry's `/locus`, and whole-locus ordering and uniqueness prevent ambiguous duplicate field scopes. | FR-331-AC-95, TC-431 BP-93 |
