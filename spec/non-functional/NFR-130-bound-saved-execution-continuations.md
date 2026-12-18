---
id: NFR-130
title: "Bound saved execution continuation memory"
type: NFR
quality_attribute: reliability
relationships:
  - target: ix://agent-ix/filament-specification/FR-323
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-331
    type: constrains
  - target: ix://agent-ix/filament-specification/TC-2131
    type: verifies
---
# NFR-130: Bound saved execution continuation memory

## Statement

An execution path SHALL bound memory retained for pending work before selecting
or invoking that work. It SHALL refuse preflight when an interpreted task or
registered host body has no demonstrated continuation-footprint declaration,
or when that footprint exceeds the admitted reference envelope.

## Scope

This requirement covers pending evaluator events, structural continuation
state, and existing bulk-operation storage. It adds no work debit and no public
byte-limit stop. Variable-sized payload memory is charged to its existing
admitted occurrence or span/bulk capacity. Continuation metadata and handles
are fixed size.

## Reference envelope

The FSL reference envelope is 32 bytes per admitted live occurrence plus 256
bytes per live frame. Of each frame's 256 bytes, 128 are reserved for saved
continuation metadata, including bounded fixed-size handles. The implementation
attributes all other retained payload to its already admitted occurrence,
span or bulk capacity; it must not include unbounded owned backing in a frame.

Every interpreted task and registered host body declares and demonstrates its
worst-case saved continuation footprint per live frame, including out-of-line
backing. Validate the declaration before plan selection and before invoking a
body factory. Missing, unverified or over-envelope declarations refuse
preflight. Ordinary pending capacity is bounded by paid spans, structural
continuation storage by live occurrences and frames, and bulk storage by its
existing capacity grants.

## Measurement and Evaluation

| Metric | Target | Threshold | Method |
| --- | --- | --- | --- |
| Reachable interpreted tasks and registered host bodies with verified per-frame continuation bounds | 100% | 100% | Test |
| Missing, unverified or over-envelope continuation declarations admitted to execution | 0 | 0 | Test |
| Variable-sized continuation payload retained outside an existing occurrence/span/bulk capacity | 0 | 0 | Test |

## Verification

[TC-2131](../test-cases/TC-2131-bound-saved-execution-continuations.md)
checks the FSL reference envelope, preflight order, boundary sizes, out-of-line
backing, and the no-new-debit/no-public-stop rules.
