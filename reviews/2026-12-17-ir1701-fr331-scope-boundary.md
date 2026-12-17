---
id: SR-022
title: "Scope-boundary review of FR-331 effective-range field loci"
type: SpecReview
analysis: scope-boundary
scope: "FR-331-AC-95, FR-331 proof-scope format, TC-431 BP-93"
review_set: subset
---

## Summary

Checked responsibility allocation for writing, transporting, and validating field loci. FR-331 owns the shared wire shape; the producer supplies a checked declaration or parameter locus and field-name path; the FSL reader validates the path against the admitted checked type; source and package routes share the same contract.

### Review selection

- Scope: large (measured: one requirement criterion and one shared wire format changed, with one linked requirement and one test case checked)
- Methods: base, integrity, dependency, failure-domain, scope-boundary, object review
- Reason: this document records the scope-boundary lens selected for a shared result-format change.
- Skipped: evidence: no evidence-only change; EARS conformance: no EARS pattern or modality changed; risk-complexity: no new algorithm or resource claim; security: no trust or authorization boundary changed; criterion-strength: AC-95 remains concretely falsifiable.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found. The change adds no new component or API boundary and leaves Driver result-entry custody unchanged. | FR-331-AC-95, TC-431 BP-93 |
