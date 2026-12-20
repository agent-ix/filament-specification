---
id: TC-002
title: "Refuse role and reference identity substitutions"
type: TC
relationships:
  - target: "ix://agent-ix/filament-specification/FR-017"
    type: verifies
  - target: "ix://agent-ix/filament-specification/FR-004"
    type: verifies
  - target: "ix://agent-ix/filament-specification/FR-014"
    type: verifies
---
# TC-002: Refuse role and reference identity substitutions

## Description

Accepted portable contract and negative controls for FR-017-AC-2–5. The
negative controls isolate structural validity from intended-role matching. This artifact does not claim executed portfolio coverage.

## Test Procedure

Start with [TC-001](TC-001-verification-roles.md)'s six valid references. For
each requested role, substitute generated-artifact, each other verification
role and an unselected nonempty role, leaving the other members unchanged.
Separately substitute an empty role, add an unexpected member, omit a
required member, change the envelope version and change the artifact-reference
version. For references to a property, source subject, binding, dependency
closure and run artifact, mutate authority, identity, wire identity and wire
version individually. Submit draft-1 artifact, semantic, source-map and
migration envelopes to the current reader. Submit the old five-member
ArtifactRef and old references containing revision or digest members with the
current selectors.

For conflict detection, use the same kind, authority, identity and exact
bytes with two separately supported wire selections. Read them in one
reader, then combine two proofs produced by separate readers. Present a raw
input whose `wireVersion` key occurs twice, once with an escape-equivalent
spelling and an unsupported value. Present a separate otherwise valid input
with just the unsupported selector.

## Expected Results

Nonempty substituted kinds pass structural validation and refuse exact role
matching. Invalid shapes, including the historical shapes with current
selectors, refuse as invalid-wire. The four draft-1 forms and independent
unsupported envelope and artifact-reference versions refuse as
unsupported-version. Every exact-reference mutation fails equality. Refusals
return no reference or binding.

Both changed-wire cases receive `identity_content_conflict`. The duplicate
selector receives `invalid-wire` before dispatch. The independently
unsupported selector receives `unsupported-version`.
