---
id: TC-2130
title: "Checked packages select a stable accounting schedule identity"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-322-AC-684
    type: verifies
---
# TC-2130: Checked packages select a stable accounting schedule identity

## Description

Verify that the checked-package lock carries an explicit v2 accounting
schedule identity, preserves legacy package/v2 interpretation as accounting
v1, and makes the v2 selection part of structural package identity.

## Test Procedure

Use the independently authored cases in
`proposals/checked-package-v2/accounting-policy-selection-vectors.json`.
For each case, keep the package's other JSON members equal and change only
`lock.profile_selections`. Confirm that the legacy no-row package retains its
exact bytes/JSON value and selects v1; the single v2 row selects v2 and makes
the package structurally distinct; a repeated or conflicting accounting role
is refused at the later row; explicit v1 is refused as noncanonical; and an
unsupported identity or authority is refused before execution without a v1
fallback. Preserve every unrelated profile selection.

## Expected Results

| Case | Expected result |
| --- | --- |
| `legacy-absence` | Admitted; v1 selected by the package/v2 legacy rule; round-trip unchanged. |
| `explicit-v2` | Admitted; v2 selected; lock and package structural identity include the exact `DefinitionRef`. |
| `duplicate-same`, `conflicting-v1-v2` | Refused `invalid_package`/`conflicting-definition` at the later accounting row. |
| `noncanonical-explicit-v1` | Refused `invalid_package`/`invalid-value`; legacy v1 is represented by no row. |
| `unknown-identity`, `wrong-authority` | Refused before execution as unsupported; no fallback to v1. |

## Oracle

The JSON vector file is the hand-authored oracle. The schema checks the closed
selection shape; admission checks the supported identity and one-row rule.
