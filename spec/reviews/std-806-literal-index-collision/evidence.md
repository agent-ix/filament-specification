---
id: SR-806004
title: "Evidence review — collection literal/index collision"
type: SpecReview
analysis: evidence
scope: "FR-144-AC-36..40; TC-1320 collision and sole-index cases; TC-189 ordinary literal case"
review_set: subset
---

## Summary

TC-1320 exercises all three collision spellings with exact same-named sequence bindings and checks a same-named index when literal typing is impossible. TC-189 checks the three ordinary literals without same-spelled bindings. Each new criterion names the matching fixture, expected type, and observable `ambiguous-literal` or admitted result.

## Verdict

**PASS** — the authored fixtures falsify the new collision rule and preserve the literal path.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No evidence gap found in the stated fixture procedure and expected outcomes. | FR-144-AC-36..40 |
