---
id: SR-1704
title: "Failure-domain review of linked proof-tool rules"
type: SpecReview
analysis: failure-domain
scope: "FR-331, FR-833, FR-290, FR-272, FR-483, FR-485, FR-197"
review_set: subset
---

## Summary

The failure-domain review found typed outcomes for tool absence, stop, replay disagreement and post-probe loss, with sibling settlements retained.

### Review selection

- Scope: large (measured: seven requirements touched; linked and external routes share result and replay boundaries)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary, risk-complexity
- Reason: the rules include external tools, cancellation, bounded resources, and independent replay decisions.
- Skipped: evidence: vectors were added but this is not a test-case-only change; ears-conformance: not selected for this multi-route change; criterion-strength: explicit values and outcomes make the new criteria falsifiable; security-analysis: no security boundary change.

The failure modes examined were missing tools at either probe, tool loss after admission, fixed Verus solver exhaustion, request/deadline stops, nonreproducing counterexamples, and same-request result reuse. The changed rules retain typed stops, artifacts, sibling outcomes and owner replay; the no-reuse criterion forces a fresh invocation for a second admissible request.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No untyped stop, result relabeling, or replay-ownership gap found in the changed failure paths. | FR-331, FR-833, FR-290, FR-272, FR-483, FR-485, FR-197 |
