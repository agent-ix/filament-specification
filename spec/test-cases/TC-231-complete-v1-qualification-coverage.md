---
id: TC-231
title: "Complete V1 qualification coverage"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-311
    type: verifies
---

# TC-231: Complete V1 qualification coverage

## Description

Validate one primary row per inventory capability, execute the vectors, then remove and mutate a required vector.

## Test Procedure

Use the subject and inputs named by FR-311. Execute its positive case, each declared boundary, and each explicit refusal/non-conclusive mutation through the real local Rust boundary; compare the complete typed result and artifact accounting with the criterion.

## Expected Results

Every positive and boundary result matches FR-311; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results.

## Case: missing required vector class

Copy the complete-V1 corpus and remove vector `V1-SRC-001-positive`. Qualify the copy: `V1-SRC-001` settles the `positive` class `unexecuted` with gap code `missing-required-vector` naming `positive`, and does not settle `passed` through its refusal vector. Repeat removing the refusal vector (class `refusal`). The unmodified corpus settles as before, and sibling capabilities are unaffected. Verifies FR-311-AC-5 and FR-336-AC-18.
