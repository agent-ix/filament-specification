---
id: SR-16734
title: "Evidence review of the IR-1673 invariant preservation FSpec change"
type: SpecReview
analysis: evidence
scope: "FR-196-AC-7, TC-218"
review_set: subset
---

## Summary

Checked whether TC-218 exercises the new FR-196-AC-7 claims. Its procedure covers a preserving operation, a breaking operation that also violates a postcondition or frame, multiple context invariants, receiver type invariants, an error return, and an empty admitted set; expected results specify the replayable preservation counterexample and vacuity disposition. The focused fix review confirmed the expected result covers the newly clarified independent assertion behavior.

### Review selection

- Scope: small (measured: one requirement and one test case; one new criterion and its evidence)
- Methods: base, ears-conformance, integrity, evidence
- Reason: the change adds a new criterion and normative wording in one FR, requiring wording, consistency, and evidence checks.
- Skipped: dependency, failure-domain, risk-complexity, scope-boundary, security, object review, criterion-strength: not selected by the small-scope decision table.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found | FR-196-AC-7; TC-218 |
