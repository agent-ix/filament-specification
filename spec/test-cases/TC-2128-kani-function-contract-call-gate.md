---
id: TC-2128
title: "Gate Kani call abstraction on the exact function contract proof"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-196
    type: verifies
---
# TC-2128: Gate Kani call abstraction on the exact function contract proof

## Description

Check that a Kani caller is credited only when its exact checked function
contract has a successful proof in the same run set.

## Test Procedure

Generate and run a healthy fixture with `increment(x)`, checked
`requires(x < 2)` and `ensures(result == x + 1)`, a `proof_for_contract`
harness, and a caller using `stub_verified(increment)`. In a second run, mutate
only the Rust body to return `x + 2`, retaining the checked package, contract,
caller and harness identities. In a third run, select only the caller harness
so its contract proof result is absent. Exercise the report join with one
contract entry removed, duplicated, assigned another checked identity, marked
failed, or treated as trusted.

## Expected Results

The healthy run may credit the caller as `proved` only when both exact harness
results are present and successful in the same invocation and their checked
package/source lock, declaration, contract occurrence, signature, Rust target
and generated identities match. The wrong-body run does not credit the caller
as `proved`, even if its Kani harness entry says success. The caller-only run
and every malformed or trusted proof entry withhold caller proof credit.
