---
id: SR-79706
title: "Risk and complexity review of STD-797 accounting policy identity"
type: SpecReview
analysis: risk-complexity
scope: "FR-322 accounting schedule selection; schema.json Selection; TC-2130; accounting-policy-selection-vectors.json"
review_set: subset
---

## Summary

The main migration risk is interpreting historical packages consistently. Binding absence to the legacy v1 schedule by checked-package/v2 format, while requiring explicit v2 and refusing unsupported identities before execution, gives old package bytes a stable meaning without silently changing their schedule. The added vectors make duplicate and unknown selections reviewable.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No unresolved high-impact complexity risk found for this additive selection. | FR-322-AC-684, TC-2130 |
