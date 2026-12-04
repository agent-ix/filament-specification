---
id: TC-2120
title: "Native generation admits clocks and extensions as the analyze request does"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-520
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-834
    type: verifies
---

# TC-2120: Native generation admits clocks and extensions as the analyze request does

## Description

Verify [FR-520-AC-16](../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md#acceptance-criteria),
FR-520-AC-17,
[FR-834-AC-21](../functional/tooling/FR-834-carry-generate-requests-and-results-as-documents.md#acceptance-criteria)
and FR-834-AC-22. `clocks` and `extensions` are rows of FR-520's shared member
table, so analyze and generate admit them by one definition.

## Test Procedure

1. Submit a `native-analyze/1` source request with `clocks`
   `{"events":{"kind":"event_position","sequence_authority":"events"}}` over a
   unit declaring `temporal Unused using ep over (s: Sample) clock "events" on
   origin {...}` and one item for that clause. Verify the clause compiles with
   an `event_position` binding named `events` and the item settles. Repeat
   without `clocks` and verify `invalid-request`, exit `20`, `details.cause`
   `missing-clock-selection`. Repeat with `clocks` and `package` and verify
   the whole request refuses naming `clocks`.
2. Submit a request whose `extensions` member holds one valid FSL FR-660 entry,
   once with `program` and once with `package`. Verify both are admitted, that
   the source route compiles the unit selecting the entry and that the package
   route reads the package against the entry as its definition catalog. Repeat
   each route with an entry FSL FR-660 refuses and verify the refusal is at
   the entry's pointer.
3. Submit the step 1 request as a `native-generate/1` request with a test
   registry whose provider advertises `temporal-satisfaction` `bounded` with
   `fairness_kinds: []` and records the claim it is given, and one
   `temporal-satisfaction` item for the clause. Verify the provider is called
   once for that clause, over a package whose `temporal_bindings` row holds
   the `event_position` clock `events`. Repeat without `clocks` and verify
   `invalid-request`, exit `20`, `missing-clock-selection`, and that the
   provider is not called.
4. Submit generate requests with `clocks` beside `package`, and with a `clocks`
   entry that has an unknown `kind` or an empty `sequence_authority`. Verify
   whole-request `invalid-request`, exit `20`, naming `clocks` (or the entry's
   pointer), before any generator runs. Submit a valid `extensions` member
   beside `program` and beside `package` and verify both are admitted.

## Expected Results

- The analyze and generate requests admit `clocks` and `extensions` alike and
  refuse the same malformed or misplaced forms.
- A generate request gives every item the same compile as an analyze request
  over the same source.
