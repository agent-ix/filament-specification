---
id: SR-806
title: "Object review of bounded execution standard"
type: SpecReview
scope: "value-accounting.md; FR-181, FR-306, FR-460, FR-451; provider, runtime, checked-package and corpus schema counterparts"
review_set: subset
---

# Object review: bounded execution standard

## Summary

The final requirement objects, linked test objects and provider schema were checked for semantic integrity. The final diff migrates downstream owners, provides TC-210/TC-226 evidence and uses a nested physical stop projection for workspace/storage denials.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-816 | high | The provider, runtime, checked-package and corpus schemas remain owners of accounting-specific fields and must be migrated with the replacement definition to satisfy STD-801. | FR-331; FR-323; FR-322; conformance-corpus-v1/schema.json |
| FND-817 | medium | TC-210 lacks the distinct-transition/same-post-state case required by FR-181-AC-16. | FR-181-AC-16; TC-210 |
| FND-818 | medium | TC-226 needs explicit evidence for the revised backend value-limit, search-limit and interruption contract. | FR-306-AC-1; TC-226 |
| FND-831 | high | Resolved by the current definition fix: it now defines the finite R5 deadline lifecycle and the external routes that cannot disable it. | value-accounting.md; QSL-4936 §7 R5 |
| FND-832 | medium | Resolved in the final diff: workspace/storage denials use nested `PhysicalStop` classes under top-level `Physical`, with explicit `class`, `setting`, byte `bound` and `requested`; the provider schema and adverse tests reject top-level causes and semantic `needed` fields for them. | value-accounting.md; FR-272; FR-323; FR-331; TC-426; TC-431; QSL-4936 §§3.4, 3.6, 7 R1-R2 |

## Final dispositions

FND-816, FND-817 and FND-818 are resolved by the migrated normative/schema owners and TC-210/TC-226 evidence. FND-831 and FND-832 are resolved. The final physical denial form states class, setting, byte bound and requested bytes while preserving semantic `needed` for value/search stops.

| Priority | Finding | Repo | Impact |
| --- | --- | --- | --- |
| P1 | The shared value-limit and stop data shape remains referenced by `FR-331`, `FR-323`, `FR-322` and `proposals/conformance-corpus-v1/schema.json`, which still expose accounting-specific fields. Align these owners with the replacement definition in the same block or narrow the stated acceptance. | filament-specification | Multiple route/provider contracts can disagree about stop and limit records. |
| P2 | Resolved: TC-210 covers distinct transition identities with equal post-state keys. | filament-specification | TC-210's successor-order vectors exercise the edge-identity boundary. |
| P2 | Resolved: TC-226 identifies value-limit, search-limit and backend-local deadline/cancellation vectors. | filament-specification | EB-01, EB-11 and EB-12 exercise the parity and interruption distinctions. |
