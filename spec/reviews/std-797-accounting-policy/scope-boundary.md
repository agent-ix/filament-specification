---
id: SR-79705
title: "Scope-boundary review of STD-797 accounting policy identity"
type: SpecReview
analysis: scope-boundary
scope: "FR-322 accounting schedule selection; schema.json Selection; TC-2130; accounting-policy-selection-vectors.json"
review_set: subset
---

## Summary

FR-322 owns package-carried selection, format compatibility, and structural package identity. The accounting definition owns event schedule meaning. A consumer checks support before execution. This adds one closed role to the existing carrier and intentionally leaves all other profile rows, package fields, and contract version unchanged.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No responsibility boundary was widened or duplicated. | FR-322-AC-684 |
