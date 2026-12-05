---
id: TC-056
title: "Register compensation after effect success"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-056
    type: verifies
---
## Description

Verify effect-dependent, idempotent compensation registration and ordering.

## Test Procedure

Present one successful payment effect paired with one admitted compensation
definition, replay the same pair, then pair the same effect with a second
definition. Independently remove or change each static-definition and concrete
effect key member, substitute another subject kind, and rebind one complete
registration key to conflicting role, eligibility, retry, commit and recovery
facts. Replace the effect with failed attempts and duplicate deliveries. Present
a refund before the forward effect.

Publish the registration result of the replayed pair and of the
second-definition pairing as the `obligations` of a recording-mode
`global-conformance` item (FR-056-AC-6).

## Expected Results

The exact pair creates one idempotent registration; two definitions paired with
one effect create two registrations. Missing/wrong-kind key members and
conflicting rebinding refuse. Attempt/delivery-only cases create none; early
compensation reports an ordering violation and cannot repair registration
retrospectively.

The replayed pair yields one `compensation` entry and no created flag; the
second definition yields a second entry.
