---
id: SR-168607
title: "Scope-boundary review of FR-196 function-contract abstraction"
type: SpecReview
analysis: scope-boundary
scope: "FR-196-AC-12, FR-196-AC-13, TC-2128, TC-2129"
review_set: subset
---

## Summary

The standard owns when a contract may replace a call and what assumptions the abstraction introduces. Codegen owns constructing the Kani invocation, joining exact proof and caller evidence, and emitting the typed implementation manifest.

### Review selection

- Scope: large (measured: 1 requirement and 2 test cases; allocation of proof-gating responsibility across FSpec and Codegen)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary
- Reason: this is a new boundary between verifier output and provider proof credit.
- Skipped: ears-conformance: unavailable in installed SpecReview schema; grammar is clean. Object review: no new object or serialized wire type. Security analysis: no authentication or authorization surface.

## System context

```mermaid
flowchart LR
  FSL[FSL checked identities and function claim]
  CG[Codegen generated proof set and typed assumptions]
  Kani[Kani contract and caller harness results]
  Envelope[FR-331 provider result]
  FSL --> CG
  CG --> Kani
  Kani -->|same-invocation result entries| CG
  CG -->|only joined successful proof| Envelope
```

## Responsibility allocation

| Requirement | Owning component | Class |
| --- | --- | --- |
| FR-196-AC-12 normative eligibility and public proof result | FSpec FR-196 / Codegen producer | cross-cutting |
| Exact Kani run, identity join and result classification | Codegen Kani runner | infrastructure |
| FR-196-AC-13 assumption meaning | FSpec FR-196 | core |
| Typed assumption record and mutation controls | Codegen typed assumption integration | cross-cutting |

Kani 0.68 is an external dependency. The spec does not delegate proof credit to its process exit code; Codegen must verify the paired entries and retain the checked source identity.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found | FR-196-AC-12, FR-196-AC-13 |
