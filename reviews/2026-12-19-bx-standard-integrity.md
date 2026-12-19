---
id: SR-802
title: "Integrity review of bounded execution standard requirements"
type: SpecReview
analysis: integrity
scope: "value-accounting.md; FR-181, FR-306, FR-460, FR-451; STD-801/802 acceptance and their named proposal/schema counterparts"
review_set: subset
---

## Summary

Reviewed the final definition, requirement and fixture edits for internal consistency against QSL-4936. The consumer inventory and cited test dependencies are complete, R5/R6 rules are explicit, and physical denials are separate from the semantic cause enum.

### Review selection

- Scope: large (4 requirements touched, cross-cutting value definition/schema and execution routes)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary
- Reason: the change introduces shared value-limit, storage and stop rules across routes and formats.
- Skipped: evidence: no corpus evidence review was selected by the method table; ears-conformance: rules span multiple requirements; risk-complexity: not required by the measured change; criterion-strength: the written criteria are testable but linked evidence is incomplete.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-804 | high | The broad no-accounting acceptance has no complete artifact inventory: FR-331, FR-323, FR-322 and conformance-corpus-v1/schema.json still normatively describe the old accounting vocabulary, while the ticket names only selected files. The requirement is not complete until those normative counterparts are migrated or the acceptance is explicitly narrowed. | STD-801; FR-331; FR-323; FR-322; conformance-corpus-v1/schema.json |
| FND-805 | medium | The revised FR-181 criterion adds a distinct-transition/same-post-key case but its cited TC-210 currently lacks that case; the criterion therefore has no test for one of its two decisive branches. | FR-181-AC-16; TC-210 |
| FND-806 | medium | FR-306-AC-1 is verifiable only if TC-226 gains explicit cases for value-limit predicate agreement, search-limit agreement and intentionally differing deadline/cancellation stops. The current criterion cites the existing general corpus test without identifying that coverage. | FR-306-AC-1; TC-226 |
| FND-822 | high | Resolved by the current definition fix: finite-by-default inherited deadlines, request shortening and route non-disableability are now explicit, including streaming monitors. | value-accounting.md; QSL-4936 §7 R5 |
| FND-823 | medium | Resolved in the final diff: the top-level cause set is unchanged; workspace/storage denial is represented as a nested `PhysicalStop` under top-level `Physical`, with explicit class, setting, byte bound and requested amount. Provider schemas and rejection tests enforce the distinction from semantic value stops. | value-accounting.md; FR-272; FR-323; FR-331; TC-426; TC-431; QSL-4936 §§3.4, 3.6, 7 R1-R2 |
| FND-824 | medium | Resolved by the current definition fix: it enumerates diagnostic uses and expressly forbids standard-field/vector/default-limit use, cross-backend/build comparison and outcome dependence. | value-accounting.md; QSL-4936 §7 R6 |

## Final dispositions

FND-804, FND-805 and FND-806 are resolved by the global requirement/schema migration and added TC-210/TC-226 coverage. FND-822, FND-823 and FND-824 are resolved; in particular workspace/storage stops use the nested physical shape and do not add a top-level cause or semantic `needed` field.
