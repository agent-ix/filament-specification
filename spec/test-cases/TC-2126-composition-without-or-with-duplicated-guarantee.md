---
id: TC-2126
title: "Composition without a guarantee or with a duplicated guarantee"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-491
    type: verifies
---

# TC-2126: Composition without a guarantee or with a duplicated guarantee

## Description

Verify FR-491-AC-12: a vacuous composition and a duplicated `guarantee`
member are static refusals under every rule.

## Test Procedure

Use FR-491-AC-1's `Producer`/`Consumer` components. Under each of
`assume-guarantee`, `protocol-refinement`, `refinement-transfer` and
`interface`:

1. Declare `compose S` with two `component` members and no `guarantee`
   member.
2. Declare `compose S` with `guarantee Producer::Sends;` written twice.

Run each through the compiler, and separately emit a checked package whose
`component_composition` body carries the same defect and read it back.

## Expected Results

1. `invalid_model_binding`/`malformed-declaration` at the declaration, on the
   compiler and the reader, under every rule.
2. `invalid_model_binding`/`conflicting-binding` naming both `guarantee`
   members, on the compiler and the reader, under every rule.

No composition item or premise slot is derived in either case, and the unit's
other items are unaffected.
