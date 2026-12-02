---
id: TC-2020
title: "Export package key and the export evidence verb"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-817
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-299
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-815
    type: verifies
---

# TC-2020: Export package key and the export evidence verb

## Description

Verify the compact export descriptor, complete generated-package key and
evidence binding. Scope: FR-817-AC-6, FR-817-AC-7, FR-817-AC-20,
FR-817-AC-21, FR-299-AC-6 and FR-815-AC-6. Equal descriptor metadata is an
adverse control, not evidence that two target artifacts are the same export.

## Test Procedure

1. Export the counter request twice, then once with `limits` `{"export.nodes": 99999}`.
2. Run `export --evidence <request>` over an evidence request naming step 1's
   `package` and `Bounded`, carrying the original request as nested `export`
   with `output` and `observer` removed.
3. Run `export --evidence <request> --output m.tla`.
4. Make four pairs of assembled exports, keeping source package identity and
   version, profile, generator and limits fixed within each pair. Vary only:

   | Pair | Changed admitted input | Fixture |
   | --- | --- | --- |
   | Initial state | one counter object's `value`, from `0` to `1`, in the supplied snapshot | a state model with no operations and the invariant `Zero` stating `value = 0` |
   | Protocol binding | `Hand`'s `over` binding from one admitted counter object key to another | FR-813-AC-12, with both keys present in the snapshot |
   | Replicated-role universe | the admitted universe from one role-instance key to two | FR-813's protocol subject with a replicated role and FR-520 universe documents |
   | Obligations | the ordered selection `["Low", "High"]` to `["High", "Low"]`, then `["Low"]` | two invariants over the same counter model |

   For each pair, require that the exported target bytes or ordered records
   differ, and compare the complete FR-299 keys and compact descriptors.
5. Submit evidence for the second export of each pair, carrying that export's
   original request as nested `export`, with `observer` and `output` removed.
   Check that the target-result verifier receives exactly the second ordinary
   export's bytes and selected record, and that native counterexample replay
   uses its name map. For the initial-state pair, submit a proof of `Zero`
   valid only for the `value = 0` export against the `value = 1` export.
6. Repeat the initial-state pair by editing the snapshot at the same path,
   leaving its request selection text unchanged. Submit the old artifact.
7. Omit nested `export` from an evidence request for `Low`; compare the
   re-derived package with the ordinary one-obligation default export.
   Repeat with a nested export naming an `output`, then an `observer`.

## Expected Results

- Step 1: `package` holds exactly `source_package`, `target_profile`, `generator` and `limits` with `export.output_bytes` 16777216, `export.nodes` 100000 and `export.work_units` 16777216; the first two are equal; the third differs.
- Step 2: an outcome document with operation `export` and one item for `Bounded`.
- Step 3: `invalid-request` naming `--evidence` and `--output`, exit 20, no file.
- Step 4: each pair has equal compact descriptors but unequal complete keys;
  target bytes are compared as bytes and records in their admitted order.
- Step 5: verification uses the re-derived second export, with no output file
  or observer run. Equal compact descriptors never reuse the first verdict.
  The proof of `Zero` for the first initial state does not check against the
  second export, so it produces no proved entry.
- Step 6: re-derivation reads the new snapshot contents and the old proof
  again produces no proved entry. An unchanged file path supplies no binding
  to the previous contents.
- Step 7: absence means exactly the default one-obligation export, with no
  supplied initial state, protocol bindings or universes; it does not restore
  the non-default selections from descriptor equality. Each supplied
  `output` or `observer` refuses `invalid_runtime_input`/`invalid-value` at
  that member and writes no file or observer result.
