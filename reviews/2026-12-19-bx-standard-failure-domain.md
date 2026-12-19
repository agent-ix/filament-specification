---
id: SR-804
title: "Failure-domain review of bounded execution standard requirements"
type: SpecReview
analysis: failure-domain
scope: "value-accounting.md; FR-181, FR-306, FR-460, FR-451; STD-801/802 acceptance and their named proposal/schema counterparts"
review_set: subset
---

## Summary

Checked the final diff for deadline lifecycle, storage ownership, physical and semantic stop shapes, and diagnostic steps. The final definitions and provider projections preserve the design's top-level physical distinction, while semantic limits retain their `needed` field.

### Review selection

- Scope: large (4 requirements touched, cross-cutting value definition/schema and execution routes)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary
- Reason: the change introduces shared value-limit, storage and stop rules across routes and formats.
- Skipped: evidence: no corpus evidence review was selected by the method table; ears-conformance: rules span multiple requirements; risk-complexity: not required by the measured change; criterion-strength: criteria are concrete enough for this pass.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-810 | high | The standards-wide removal leaves native-runtime and provider stop schemas describing old accounting exhaustion and charge-point causes. A reader can therefore still require a legacy stop shape after the value-limit rewrite unless the downstream schema/requirements are migrated with the definition. | STD-801; FR-331; FR-323; value-accounting.md |
| FND-811 | medium | TC-210's cancellation vector currently expects the prior `incomplete` representation and does not test the newly specified portable stop record or that a stop is never a verdict. Update the vector alongside the new stop definition. | FR-181; TC-210 |
| FND-812 | medium | TC-226 must explicitly distinguish deterministic value/search-limit outcomes from backend-local deadline/cancel stops; otherwise the requirement's new failure-domain guarantee can regress without detection. | FR-306-AC-1; TC-226 |
| FND-827 | high | Resolved by the current definition fix: finite deadlines now propagate from intake through publication; external routes cannot disable them, and streaming records/batches are bounded. | value-accounting.md; QSL-4936 §7 R5 |
| FND-828 | medium | Resolved by the current definition fix: suspended tasks and pending operands are explicitly charged to session storage. | value-accounting.md; QSL-4936 §7 R1 |

## Final dispositions

FND-810, FND-811 and FND-812 are resolved by the migration of provider/runtime stop projections and the explicit TC-210/TC-226 vectors. FND-827 and FND-828 remain resolved. The final workspace/storage representation is a nested `PhysicalStop` under top-level `Physical`; it has an explicit class, setting, byte bound and requested amount and is distinct from semantic value-limit fields.
