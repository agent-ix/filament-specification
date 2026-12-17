---
id: SR-16732
title: "EARS review of the IR-1673 invariant preservation FSpec change"
type: SpecReview
analysis: ears-conformance
scope: "FR-196, TC-218"
review_set: subset
---

## Summary

Checked the new FR-196 behavior paragraph and AC-7 for direct, testable obligations. The text uses explicit SHALL/SHALL NOT for generation and counterexample behavior, and the criterion states the admitted set, operation call, outcomes, and vacuity result. The focused fix review also confirmed the Kani-specific scope and independent frame/post assertions are stated directly.

### Review selection

- Scope: small (measured: one requirement and one test case; one new criterion and its normative behavior)
- Methods: base, ears-conformance, integrity, evidence
- Reason: the change adds a new criterion and normative wording in one FR, requiring wording, consistency, and evidence checks.
- Skipped: dependency, failure-domain, risk-complexity, scope-boundary, security, object review, criterion-strength: not selected by the small-scope decision table.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found | FR-196 |
