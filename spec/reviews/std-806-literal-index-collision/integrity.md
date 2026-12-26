---
id: SR-806003
title: "Integrity review — collection literal/index collision"
type: SpecReview
analysis: integrity
scope: "FR-144 collection literal typing and indexing; TC-1320 and TC-189"
review_set: subset
---

## Summary

The rule is consistent with FR-144's existing context-sensitive literal typing and FR-144's indexing rule: an expression with two well-typed readings refuses, while a unique well-typed reading remains available. It does not make `set`, `bag` or `orderedSet` reserved binder names, and it does not change literal behavior where no same-spelled binding is visible.

## Verdict

**PASS** — no contradiction or missing boundary found.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found. | FR-144-AC-10, FR-144-AC-31..40 |
