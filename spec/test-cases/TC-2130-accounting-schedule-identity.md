---
id: TC-2130
title: "Checked packages use the new accounting format"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-322-AC-684
    type: verifies
---
# TC-2130: Checked packages use the new accounting format

## Description

Verify the checked-package format bump installs the one new accounting
mechanism without a policy selector. The prior format string is unknown.

## Test Procedure

Validate a complete checked-package/v3 fixture with the updated schema. Change
only `contract_version` to the prior format string and validate again. As a
closed-schema control, add `accounting_policy` at the root and an
`execution_accounting` row to the lock. Keep every other member equal; the
control checks rejection of extra members and does not negotiate accounting.

## Expected Results

| Case | Expected result |
| --- | --- |
| `filament.checked-package/v3` complete fixture | Admitted under the new accounting format. |
| Prior checked-package format string | Refused as an unknown format. |
| Added policy root member or lock selector | Refused by the closed schema; the format itself identifies the one accounting. |

## Oracle

The checked-package schema and the contract version string are the oracle.
