---
id: SR-831
title: "Integrity fix review of exact probability corpus formatting"
type: SpecReview
analysis: integrity
scope: "FR-842-CON-3, IT-080-SC-02"
review_set: subset
---
# Integrity fix review of exact probability corpus formatting

## Summary

Reviewed that the model source and property are preserved as canonical bytes and that row labels and transition targets stay associated with the seed-derived permutation. The retained model and generator criterion now share the same exact output contract.

### Review selection

- Scope: small (measured: one new corpus-output constraint and its linked integration criterion)
- Methods: base, integrity, evidence
- Reason: one new generation rule needs integrity and evidence checks in addition to the base checklist.
- Skipped: failure-domain, dependency, scope-boundary: the fix does not change failure behavior, dependencies or ownership boundaries; ears-conformance: the rule is a bounded structural encoding criterion.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found in the integrity fix review. | FR-842-CON-3, IT-080-SC-02 |
