---
id: TC-1200
title: "Native-runtime arguments and results use their canonical forms"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-550
    type: verifies
---

# TC-1200: Native-runtime arguments and results use their canonical forms

## Description

Native-runtime arguments use FR-181 typed canonical forms and completed
results use the run-value form FR-550 specifies. Scope: FR-550-AC-1.

## Test Procedure

Build one FR-323 request per FR-181 kind listed in FR-550-AC-1, selecting an identity function with an argument in that kind's typed canonical form, and run it on the reference runtime.

## Expected Results

Each item completes with the same semantic value in its outcome run-value
form, a rational normalized and a set's elements in canonical order. In
particular, the sequence argument `{"type":"sequence","elements":[{"type":"integer","value":"3"},{"type":"integer","value":"1"}]}` returns `{"sequence":[{"integer":"3"},{"integer":"1"}]}` with occurrence order retained.
