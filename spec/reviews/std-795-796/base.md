---
id: SR-79501
title: "Base checklist review of STD-795 and STD-796 accounting envelope amendments"
type: SpecReview
analysis: base
scope: "FR-323-AC-55..56; FR-331-AC-101..103; provider-v1 schema; TC-278 RE-47..48; TC-431 BP-103..104"
review_set: all
---

## Summary

Manual checklist review of the v2 accounting selector in FR-323 and its
provider boundary in FR-331. The diff adds an optional per-item policy
identity with a v1 default, a v2 stop descriptor, and explicit v1/v2
compatibility controls. The review workflow runner could not load its
installed `workflow-assets/dist/index.js`, so this record documents the
manual artifact review; it is not an enforced workflow receipt.

### Review selection

- Scope: large (measured: 2 requirements touched; a shared provider request/result format and stop-record boundary changed)
- Methods: base, ears-conformance, integrity, evidence, dependency, failure-domain, scope-boundary, risk-complexity, direct object review
- Reason: the new cross-boundary identity rule and event descriptor change a shared wire contract; error classes and compatibility need separate analysis.
- Skipped: none

The direct object review checked that no new Quire object archetype is
introduced and the existing `value_object` ownership remains unchanged; see
`object-review.txt`.

### Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | Initial wording implied identity appeared on provider result entries, but the schema places it on the terminal accounting record. The requirement now says the reader joins the result by `request_index` and checks the matching accounting echo. | FR-331-AC-101, AccountingRecord |

### Existing validation warnings

Quire reports the existing unresolved `ProtocolClaimKind` type on FR-331 line
116 and existing disallowed `verifies` edges to TC-372 and TC-431. These concern
the pre-existing envelope vocabulary and relationship schema. The changed
artifacts were grammar-clean and produced no new grammar finding.
