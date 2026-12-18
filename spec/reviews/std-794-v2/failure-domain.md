---
id: SR-79401
title: "Failure-domain review of STD-794 accounting v2"
type: SpecReview
analysis: failure-domain
scope: "FR-461-AC-18; TC-426-LS-15; value-accounting-v2.md; value-accounting-v2-stop-vectors.json"
review_set: all
---

## Summary

Reviewed refusal, limit-denial, cancellation and settlement behavior across
the selected accounting identity and ordered events. The vector cases preserve
the paid prefix and name the pending cancellation or denied event.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No failure-domain issues found. | FR-461-AC-18, TC-426-LS-15 |
