---
id: SR-16731
title: "Base review of the IR-1673 invariant preservation FSpec change"
type: SpecReview
analysis: base
scope: "FR-196, TC-218, FR-485, FR-832, FR-483"
review_set: subset
---

## Summary

Reviewed the new Kani preservation mapping and its TC-218 coverage against the operation-contract, type-invariant, and settlement requirements. The change keeps initial-state and preservation obligations distinct, identifies the admitted inputs and the returned outcome, and specifies a replayable bound counterexample; no base-checklist defect found.

### Review selection

- Scope: small (measured: one requirement and one test case; one new preservation rule and its criterion)
- Methods: base, ears-conformance, integrity, evidence
- Reason: the change adds a new criterion and normative wording in one FR, requiring wording, consistency, and evidence checks.
- Skipped: dependency, failure-domain, risk-complexity, scope-boundary, security, object review, criterion-strength: not selected by the small-scope decision table.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found | FR-196-AC-7; TC-218; FR-485; FR-832; FR-483 |
