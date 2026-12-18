---
id: SR-168602
title: "Failure-domain review of FR-196 function-contract abstraction"
type: SpecReview
analysis: failure-domain
scope: "FR-196-AC-12, FR-196-AC-13, TC-2128, TC-2129"
review_set: subset
---

## Summary

Checked the trust boundary and failure modes for contract-based call replacement. The requirement makes missing, failed, trusted, mismatched and ambiguous proof evidence fail closed.

### Review selection

- Scope: large (measured: 1 requirement and 2 test cases; one new proof trust boundary)
- Methods: base, failure-domain, integrity, dependency, evidence, risk-complexity, scope-boundary
- Reason: a false caller proof can result from a failed or omitted prerequisite contract proof.
- Skipped: ears-conformance: unavailable in installed SpecReview schema; grammar is clean. Object review: no new object type. Security analysis: not an authentication or authorization change.

## Trust-boundary checks

- **Prerequisite proof missing or failing:** caller entry success cannot yield `proved`; TC-2128 covers both.
- **Wrong contract/body:** the body-only mutant leaves checked identities intact and requires the contract proof to fail; caller proof is withheld.
- **Selected caller or trusted contract:** omitted proof entry or trusted abstraction cannot authorize substitution.
- **Identity crossing:** checked package/source lock, declaration, contract occurrence, signature, Rust target and generated harness identities are joined; ambiguous or repeated entries withhold credit.
- **Assumptions:** `requires` is a call-site assertion; postconditions and havoc/type-validity constraints are explicitly typed in TC-2129.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found | FR-196-AC-12, FR-196-AC-13 |
