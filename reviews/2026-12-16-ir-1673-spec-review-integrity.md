---
id: SR-16733
title: "Integrity review of the IR-1673 invariant preservation FSpec change"
type: SpecReview
analysis: integrity
scope: "FR-196, TC-218, FR-485, FR-832, FR-483"
review_set: subset
---

## Summary

Checked that the Kani-specific mapping agrees with the operation-contract meaning and existing checked type-invariant and settlement rules. The selected invariant is a pre-state premise and a post-call assertion; the initial-state check remains separate. Type invariants and operation contracts stay distinct, and errors remain outcomes. No integrity issue found.

### Review selection

- Scope: small (measured: one requirement and one test case; one new preservation rule and its criterion)
- Methods: base, ears-conformance, integrity, evidence
- Reason: the change adds a new criterion and normative wording in one FR, requiring wording, consistency, and evidence checks.
- Skipped: dependency, failure-domain, risk-complexity, scope-boundary, security, object review, criterion-strength: not selected by the small-scope decision table.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found | FR-196; FR-485; FR-832; FR-483 |
