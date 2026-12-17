---
id: SR-16733
title: "Integrity review of the IR-1673 invariant preservation FSpec change"
type: SpecReview
analysis: integrity
scope: "FR-196, TC-218, FR-485, FR-832, FR-483"
review_set: subset
---

## Summary

Checked that the Kani-specific mapping agrees with the operation-contract meaning and existing checked type-invariant and settlement rules. The initial draft conflicted with FR-485 by using frame/postconditions to restrict Kani preservation outcomes. The fix explicitly scopes the separate-assertion semantics to Kani bound-code harnesses; the focused re-review confirmed consistency. The selected invariant is a pre-state premise and a post-call assertion, initial-state remains separate, and errors remain outcomes.

### Review selection

- Scope: small (measured: one requirement and one test case; one new preservation rule and its criterion)
- Methods: base, ears-conformance, integrity, evidence
- Reason: the change adds a new criterion and normative wording in one FR, requiring wording, consistency, and evidence checks.
- Skipped: dependency, failure-domain, risk-complexity, scope-boundary, security, object review, criterion-strength: not selected by the small-scope decision table.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | medium | Resolved before final review: the Kani bound-code rule checks actual outcomes even when frame/postcondition assertions fail, while other FR-485 check-arm semantics remain unchanged. Focused re-review passed. | FR-196; FR-485; TC-218 |
