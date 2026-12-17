---
id: SR-1705
title: "Scope-boundary review of linked proof-tool rules"
type: SpecReview
analysis: scope-boundary
scope: "FR-331, FR-833, FR-290, FR-272, FR-483, FR-485, FR-197"
review_set: subset
---

## Summary

The scope review confirms Driver owns linked-tool replay, FSL owns claim evaluation, and the external-plugin/SMT route keeps its existing replay rules.

### Review selection

- Scope: large (measured: seven requirements touched; responsibility for linked-tool replay is clarified across Driver and FSL)
- Methods: base, integrity, dependency, object review, failure-domain, scope-boundary, risk-complexity
- Reason: the change allocates tool, replay, evaluation and wire responsibilities across independently owned components.
- Skipped: evidence: criteria and vectors were added but not alone; ears-conformance: not selected for this boundary change; criterion-strength: changed criteria are observable; security-analysis: no authentication or authorization changes.

## System Context

```mermaid
flowchart LR
  caller([prove caller]) --> fsl[FSL request and result facade]
  fsl --> codegen[Codegen negotiation and linked-tool adapter]
  codegen --> driver[Driver dispatch and tool-result replay]
  driver --> kani[linked Kani executable]
  driver --> verus[linked Verus executable]
  driver --> fsl
  driver -->|bound user-code replay images| fsl
  fsl -->|model counterexample replay| fsl
  plugins[external plugin providers] --> fsl
  smt[FSL-internal SMT route] --> fsl
```

## In-Scope Responsibilities

- FR-331 defines shared descriptor, result and typed stop wire semantics.
- FR-290 defines capability matching, explicit linked Verus selection and the phase 3 automatic-selection boundary.
- FR-833 admits prove requests, applies resource stops and returns per-item settlements.
- FR-272 defines the typed cause reused for unsupported requested capability.
- FR-483 and FR-485 define claim settlement and FSL evaluation of returned bound images.
- FR-197 defines Driver-owned linked-tool replay routing and the request/result boundary.

## External Dependencies

| Dependency | Type | Assumed or Guaranteed | Contract |
| --- | --- | --- | --- |
| Kani and Verus executables | External tools | Assumed only after bounded version/availability probes; absence and post-probe loss have typed outcomes | FR-331 tool probes and result mapping |
| Plugin providers | External processes | Their wire results are admitted and replayed by the existing external-provider path | FR-331 and FSL FR-968 |
| Bound user-code replay | Driver execution route | Guaranteed by owner replay before the settled entry reaches FSL | FR-197 and FR-485 |
| Model replay | FSL replay facade | Guaranteed by the native owner route | FR-197 |

## Responsibility Allocation

| Requirement | Owning Component | Class |
| --- | --- | --- |
| FR-272 | Shared typed diagnostic catalog | cross-cutting |
| FR-290 | Codegen capability negotiation | core |
| FR-331 | Shared backend envelope | infrastructure |
| FR-833 | FSL prove request/result boundary | core |
| FR-483 | Codegen check-arm settlement with FSL rule evaluation | core |
| FR-485 | FSL operation-contract evaluator | core |
| FR-197 | Driver replay dispatch and FSL replay facade | infrastructure |

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | Component ownership, trust boundaries and external-provider exception are stated without a second replay owner for linked user-code results. | FR-331, FR-833, FR-290, FR-272, FR-483, FR-485, FR-197 |
