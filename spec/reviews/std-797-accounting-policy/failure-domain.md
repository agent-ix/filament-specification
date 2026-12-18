---
id: SR-79704
title: "Failure-domain review of STD-797 accounting policy identity"
type: SpecReview
analysis: failure-domain
scope: "FR-322 accounting schedule selection; schema.json Selection; TC-2130; accounting-policy-selection-vectors.json"
review_set: subset
---

## Summary

Covered no selection, supported v2, duplicate and conflicting selections, noncanonical explicit v1, unknown identity, and wrong authority. Unsupported policy selection is refused before execution with no v1 fallback; malformed/duplicate package rows remain package admission failures.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No uncovered failure mode found in the selected policy-reference scope. | FR-322-AC-684, TC-2130 |
