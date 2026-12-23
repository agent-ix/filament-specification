---
id: IT-003
title: "Qualify the current verification reference contract"
type: IT
relationships:
  - target: "ix://agent-ix/filament-specification/FR-017"
    type: verifies
  - target: "ix://agent-ix/filament-specification/FR-486"
    type: verifies
  - target: "ix://agent-ix/filament-specification/FR-014"
    type: verifies
  - target: "ix://agent-ix/filament-specification/FR-660"
    type: verifies
---
# IT-003: Qualify the current verification reference contract

## Objective

Qualify the published structural schema, Verification's strict reader, and
exact reference binding in a live report.

## Target Integration

The standard's published schema, Verification Contracts' generated Rust
types and offline E02 validator, and Verification's strict reader and report
assembler.

## Preconditions

Missing inputs fail setup; they do not skip or pass. All work is local.

## Inputs

The published current schema, actual current producer references for all six
verification roles, and individual mutations specified by
[TC-002](../test-cases/TC-002-verification-role-refusals.md) and
[TC-975](../test-cases/TC-975-compare-required-feature-sets.md). Use the raw
duplicate-member fixture for strict intake. For the report route supply a real
Verification run and exact externally prepared disposition input, including
an alternate payload supplied under the same selected reference.

Producer fixture intake has caller-selectable byte and JSON value limits
with defaults of 1 MiB and 65,536 values. On exhaustion it reports incomplete
with the limit, its value and the setting that raises it.

## Test Procedure

1. Read the schema from the standard's publication interface and validate
   current and adverse shapes (30 seconds).
   - IT-003-SC-01: Validation agrees with each structural expectation. A
     valid nonempty role, or structurally valid projection mismatch, can
     still fail the consumer's role or projection check.
2. IT-003-SC-02: Withdrawn.
3. Pass the packet through Verification's strict reader and report assembler
   (30 seconds).
   - IT-003-SC-03: The reader returns the designated role, identity, version
     and projection outcomes. Reordered features match the same proof. The
     report accepts the exact disposition payload and refuses substituted
     bytes under the same reference.
4. Load the same schema bytes into E02 code generation and offline
   validation (30 seconds).
   - IT-003-SC-04: Both standalone and E02 generated Rust types round trip
     each required explicit null and an empty feature array. Omitting each
     required nullable field refuses in both generated paths. The offline
     public E02 validator accepts populated input and result roots containing
     explicit nulls and refuses a root with the affected nullable field
     omitted or the former shape under the current selectors.

## Expected Results

Complete qualification requires observed evidence for SC-01, SC-03 and SC-04.
Record schema validation and strict consumer outcomes separately. The
report run establishes exact binding of the supplied disposition, with human
review provenance governed by Verification's report contract.

## Metadata

Priority: High. Automation: Rust command/file/API tests. Status: planned.

## Dependencies

- [FR-017](../functional/foundation/FR-017-select-verification-artifact-roles.md)
- [FR-486](../functional/foundation/FR-486-compare-required-features.md)
- [FR-014](../functional/foundation/FR-014-read-exact-wire.md)
- [FR-660](../functional/ecosystem/FR-660-version-the-wire-the-published-files-and-the-consumer-facades.md)
- [IT-002](IT-002-independent-reference-consumer.md) retains the broader FS02/FS05 independent-consumer gate.
