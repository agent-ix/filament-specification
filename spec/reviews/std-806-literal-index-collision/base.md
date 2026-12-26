---
id: SR-806001
title: "Base specification review — collection literal/index collision"
type: SpecReview
analysis: base
scope: "FR-144-AC-36..40; TC-1320; TC-189; collection literal and indexing typing"
review_set: subset
---

## Summary

The checklist found no ID, terminology, or linkage defect in the focused change. The new rule is attached to FR-144's existing unique-expected-type rule and distinguishes a genuinely dual well-typed reading from a lone indexing or literal reading.

### Review selection

- Scope: small (measured: 1 requirement touched, one new name-resolution rule and five criteria; no shared type, format, or ADR)
- Methods: base, ears-conformance, integrity, evidence
- Reason: the wording changes one requirement and adds criteria whose collision, literal-preservation, and unique-index cases need direct falsification checks.
- Skipped: dependency: the only existing normative links are the unchanged FR-144 dependencies; no dependency edge changes

## Verdict

**PASS** — no independent base-checklist finding.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No additional base-checklist finding. | - |
