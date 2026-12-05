---
id: TC-231
title: "Complete V1 qualification coverage"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-311
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-336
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

Copy the complete-V1 corpus and remove vector `V1-SRC-001-positive`. Qualify the copy: `V1-SRC-001` reports a `missing-required-vector` gap naming class `positive` and the capability, settles `incomplete` and not `passed`, and its per-class counts keep `selected` equal to `executed` plus `unexecuted`. Repeat removing the refusal vector (class `refusal`). Qualify the unmodified corpus in the default scope: a capability whose only `refusal` vector is authored but not executed by the selected subjects reports no gap, while a capability with a primary row and no authored vector of a class reports `missing-required-vector` for that class. The unmodified corpus reports exactly three such gaps, V1-TOOL-010 (no `refusal` vector, recorded in the corpus README under STD-707), V1-RUN-014 (`refusal` only, no `positive`) and V1-RUN-019 (`positive` only, no `refusal`); each settles `incomplete`. Verifies FR-311-AC-5, FR-311-AC-6 and FR-336-AC-18.
