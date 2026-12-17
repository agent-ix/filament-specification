---
id: SR-1706
title: "Risk review of linked proof-tool rules"
type: SpecReview
analysis: risk-complexity
scope: "FR-331, FR-833, FR-290, FR-272, FR-483, FR-485, FR-197"
review_set: subset
---

## Summary

The principal risk is preserving result identity and replay ownership across linked tools while limiting the decimal-string exception to Verus's fixed solver stop.

### Review selection

- Scope: large (measured: seven requirements touched; shared result shape, tool routing and replay ownership changed)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary, risk-complexity
- Reason: the result wire admits a new fixed-limit representation and delegates linked-tool replay across components.
- Skipped: evidence: not a test-case-only change; ears-conformance: not selected for this multi-route change; criterion-strength: outcomes and values are concrete; security-analysis: no security-relevant behavior changed.

## Risk Register

| Req | Tech Risk | Volatility | Drivers | Mitigation |
| --- | --- | --- | --- | --- |
| FR-272 | Low | Low | Existing typed cause reused for a new selection outcome. | Keep the same closed cause and verify the named Verus target in vectors. |
| FR-290 | Medium | Medium | Phase-dependent routing must agree with the operation-to-tool table. | Keep explicit selection through phases 1–2 and add phase-specific command controls before phase 3 selection. |
| FR-331 | High | Medium | Shared wire now permits a decimal-string fixed Verus limit and binds it to backend/kind/setting. | Paired positive and adverse schema vectors; strict-reader tests must confirm the actual fixed product value. |
| FR-833 | High | Medium | Request admission, stop mapping and linked-tool selection cross CLI, Codegen and Driver. | Test explicit Verus, Kani refusal, unavailability and fresh invocation across two requests. |
| FR-483 | High | Medium | FSL evaluates returned images while Driver owns linked user-code replay. | Keep owner replay and bound-rule evaluation as separate assertions; test mismatched image and expected verdict. |
| FR-485 | High | Medium | Generic operation replay now has a linked-user-code exception while plugin and SMT behavior stays. | Preserve separate route controls for linked tools, plugins and internal SMT. |
| FR-197 | High | Medium | Model and bound user-code counterexamples use different replay paths. | Test the model facade route and Driver user-code route against the original selected source. |

## Top hazards

1. FR-331: a reader that accepts a decimal string on the wrong limit or backend can lose the fixed-limit guarantee; BP-88 and the strict reader must reject the mutations.
2. FR-483 and FR-485: applying an image from one implementation execution to a different rule or item could falsely settle a violation; preserve occurrence and item identity through the complete entry.
3. FR-290 and FR-833: phase 3 automation must not leak into the explicit-selection phases; retain the Kani refusal and unnamed-Kani controls.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | Risks have named mitigations in the criteria and owner boundaries; no additional high-volatility dependency is introduced by this spec change. | FR-331, FR-833, FR-290, FR-272, FR-483, FR-485, FR-197 |
