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

Verify that checked-package/v3 binds to the one accounting mechanism through
its fixed root `accounting_identity` value. The prior format string is unknown.

## Test Procedure

Validate a complete checked-package/v3 fixture with the updated schema. Remove
the root `accounting_identity` member and replace its value with
`filament.value.accounting/v1` in separate copies. Change only
`contract_version` to the prior format string in another copy. Finally,
add the former root member `accounting_policy` in another copy, and append
accounting-identity definitions under both `temporal_profile` and
`assurance_profile` roles in separate copies of `lock.profile_selections`.
In another copy, change an existing selection to role `execution_accounting`
with the accounting definition. Keep every other member equal in each case.

## Expected Results

| Case | Expected result |
| --- | --- |
| `filament.checked-package/v3` complete fixture | Admitted under the new accounting format. |
| Missing or foreign root `accounting_identity` | Refused by the fixed schema binding. |
| Former root member `accounting_policy` | Refused as `unknown_member` at `/accounting_policy`. |
| Accounting identity in `temporal_profile` or `assurance_profile` selection | Refused as `malformed_wire` at `/lock/profile_selections/{i}/definition/identity`. |
| Prior checked-package format string | Refused as an unknown format. |
| `execution_accounting` in `lock.profile_selections.items` | Refused by the closed schema; the format itself identifies the one accounting. |

## Oracle

The checked-package schema and the contract version string are the oracle.
