---
id: SR-836
title: "Domain object review of exact probability corpus v1"
type: SpecReview
analysis: base
scope: "FR-840, IT-080, proposals/exact-probability-corpus-v1"
review_set: all
---
# Domain object review of exact probability corpus v1

## Summary

This direct object review covers the versioned manifest, row, oracle and tool
run shapes. The schema closes each object and the manifest fixes the five row
identities. Rational or expression oracles remain distinct. Every row has one
Storm and one PRISM run; a recorded run carries its version, tolerance,
command, result and output path, while a censored run has only its specific
reason. Model and result paths are restricted to files inside the corpus root.

The manifest is a qualification fixture contract, not a runtime payload passed
between bounded contexts. FR-840 is its owning requirement and the schema is its
closed structural projection; no separate domain entity is missing. This
repository has no separate `object-review` analysis enum in the installed
SpecReview schema, so this direct method is recorded as a base SpecReview and
identified explicitly here.

## Findings

| ID | Severity | Summary | Refs |
| --- | --- | --- | --- |
| FND-001 | low | No issues found in the closed corpus row object and its cross-references. | FR-840, IT-080, exact-probability-corpus-v1 |

## Verdict

Clean.
