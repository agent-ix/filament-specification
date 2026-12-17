---
id: SR-16731
title: "Base review of the IR-1673 invariant preservation FSpec change"
type: SpecReview
analysis: base
scope: "FR-196, TC-218, FR-485, FR-832, FR-483"
review_set: subset
---

## Summary

Reviewed the new Kani preservation mapping and its TC-218 coverage against the operation-contract, type-invariant, and settlement requirements. Initial review found a conflict with FR-485's generic frame/post premises. The fix scopes the all-actual-outcomes rule to Kani bound-code harnesses, keeps frame/post checks separate, and the focused re-review passed.

### Review selection

- Scope: small (measured: one requirement and one test case; one new preservation rule and its criterion)
- Methods: base, ears-conformance, integrity, evidence
- Reason: the change adds a new criterion and normative wording in one FR, requiring wording, consistency, and evidence checks.
- Skipped: dependency, failure-domain, risk-complexity, scope-boundary, security, object review, criterion-strength: not selected by the small-scope decision table.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | medium | Resolved before final review: FR-196 now scopes Kani bound-code invariant checks to every actual outcome, including frame/postcondition failures, and keeps those checks independent. Focused re-review passed. | FR-196-AC-7; TC-218; FR-485 |
