---
id: SR-79701
title: "Integrity review of STD-797 accounting policy identity"
type: SpecReview
analysis: integrity
scope: "FR-322 accounting schedule selection; schema.json Selection; TC-2130; accounting-policy-selection-vectors.json"
review_set: subset
---

## Summary

Compared the role, authority/identity pair, legacy absence semantics, and vector cases. The v1 legacy meaning is explicitly bound to the checked-package/v2 format; v2 requires the exact `agent-ix`/`filament.value.accounting/v2` pair. Explicit v1 is rejected to keep one canonical legacy representation.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No integrity issues found. | FR-322-AC-684, schema.json, TC-2130 |
