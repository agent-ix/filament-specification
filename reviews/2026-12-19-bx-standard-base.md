---
id: SR-801
title: "Base review of bounded execution standard requirements"
type: SpecReview
analysis: base
scope: "value-accounting.md; FR-181, FR-306, FR-460, FR-451; STD-801/802 acceptance and their named proposal/schema counterparts"
review_set: subset
---

## Summary

Reviewed the final value-limits/stops diff, downstream requirements, schemas and fixtures against QSL-4936 §§3.4, 3.6 and 7. The final state closes the global consumer migration and evidence gaps; workspace/storage stops use nested physical classes with explicit byte bounds and requested sizes.

### Review selection

- Scope: large (4 requirements touched, cross-cutting value definition/schema and execution routes)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary
- Reason: the change introduces shared value-limit, storage and stop rules across routes and formats.
- Skipped: evidence: no corpus evidence review was selected by the method table; ears-conformance: rules span multiple requirements; risk-complexity: not required by the measured change; criterion-strength: criteria are concrete enough for this pass.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-801 | high | STD-801 requires no normative text or schema to name the old charge and cumulative accounting fields, but its file list omits live counterparts such as the backend-provider/native-runtime/checked-package requirements and the conformance-corpus schema. Those still name the accounting definition, charge points or counters, so completing only the listed scope would leave the acceptance false. | STD-801; FR-331; FR-323; FR-322; conformance-corpus-v1/schema.json |
| FND-802 | medium | FR-181-AC-16 now requires different transition identities with an equal post-state key to remain distinct, but TC-210 only covers equal transition identities with equal or differing post-state keys. Add the missing vector to make the new rule observable. | FR-181-AC-16; TC-210 |
| FND-803 | medium | FR-306-AC-1 assigns the new semantic/value-limit/search-limit parity and interruption distinctions to TC-226, but the criterion does not identify vectors for these new cases; verify or add explicit cases for value-limit predicates, deterministic search stops and backend-local deadline/cancel stops. | FR-306-AC-1; TC-226 |
| FND-819 | high | Resolved by the current definition fix: it now requires a finite inherited monotonic deadline through publication, request shortening, non-disableability for external routes and per-record/batch streaming-monitor bounds. | value-accounting.md; QSL-4936 §7 R5 |
| FND-820 | medium | Resolved in the final diff: workspace/storage denials project as nested `PhysicalStop` classes under top-level `Physical`, with explicit class, setting, byte bound and requested bytes; neither adds a cause or semantic `needed`. Definition, provider schema, FR-272/323/331, TC-426/431 and positive/adverse schema tests now agree with QSL-4936 §3.6 and R1/R2. | value-accounting.md; FR-272; FR-323; FR-331; TC-426; TC-431; QSL-4936 §§3.4, 3.6, 7 R1-R2 |
| FND-821 | medium | Resolved by the current definition fix: it states diagnostic-only uses, excludes the field and conformance vector, forbids cross-backend/build comparisons and default limits, and limits exact-value assertions to same-build reproduction. | value-accounting.md; QSL-4936 §7 R6 |

## Final dispositions

FND-801, FND-802 and FND-803 are resolved by the bounded accounting consumer migration and the added TC-210/TC-226 evidence cases. FND-819, FND-820 and FND-821 are resolved as described above. The physical stop is represented only as a nested physical class, with explicit byte `bound` and `requested`; semantic value/search limits retain `needed`.
