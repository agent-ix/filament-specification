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

## Case: incremental monitor streams

Validate `V1-RUN-004-positive` and `V1-RUN-004-refusal` against the corpus
schema. In independent copies, omit, duplicate or add a file role, substitute
a refusal disposition, remove either value member, add a third member, use a
fractional or out-of-range exit code, or replace the output string with an
array, an empty string, CRLF lines or a stream missing its final LF. Each
copy fails schema validation. Adding `request.records` or referencing an
unlisted source in the request fails runner preflight (FR-311-AC-7).

Execute each unmodified request with its listed source and exact `bytes`
input. Compare every output byte and the exit code. The positive case emits
four events and a summary, settles Reaches true and Never false at step 3 and
exits 10. The refusal case emits two events and a summary, refuses record
index 4 and exits 0. Its summary reports five records, one refusal and two
covered ledger positions. Independently change the expected exit, remove
or duplicate an event, exchange two events, alter a ledger byte or drop the
final LF. Each change prevents a match (FR-311-AC-8).

## Case: missing required vector class

Copy the complete-V1 corpus and remove vector `V1-SRC-001-positive`. Qualify the copy: `V1-SRC-001` reports a `missing-required-vector` gap naming class `positive` and the capability, settles `incomplete` and not `passed`, and its per-class counts keep `selected` equal to `executed` plus `unexecuted`. Repeat removing the refusal vector (class `refusal`). Qualify the unmodified corpus in the default scope: a capability whose only `refusal` vector is authored but not executed by the selected subjects reports no gap, while a capability with a primary row and no authored vector of a class reports `missing-required-vector` for that class. Compare the reported class gaps with the missing positive and refusal classes of every authored primary row. Each affected capability settles `incomplete`, retains a worse outcome or remains `uncovered`. Verifies FR-311-AC-5, FR-311-AC-6 and FR-336-AC-18.

## Case: single accounting schedule stop expectations

Run the corpus call limits and expected stops under the single
`filament.value.accounting/v2` schedule. Check that the expected stop records
use its event descriptor and that an unknown event is refused. The corpus has
no accounting selector or inferred default, and the prior accounting format
string is unknown (FR-336-AC-29).
