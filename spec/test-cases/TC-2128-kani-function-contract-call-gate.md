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
harness, and a caller using `stub_verified(increment)`. Use a caller domain
`x in 0..=1` and a contract proof domain whose assumptions and bounds cover
both reachable values; require the aggregate to report the caller `proved`.
Then narrow only the contract-proof domain to `x = 0` while the caller still
reaches `x = 1`; assert that the contract result cannot authorize that caller.

In a second fixture run, mutate only the Rust body to return `x + 2`, retaining
the checked package, contract, caller and harness identities. Inspect the raw
report and require the contract proof entry to fail while the caller entry is
successful; then assert the aggregate withholds caller `proved`. In a third
run, select only the caller harness so its contract proof result is absent. As
a separate stale-evidence control, supply an otherwise successful matching
contract result from a prior invocation to the current caller-only run; the
invocation identity mismatch must withhold caller `proved`. Exercise the report
join with one contract entry removed, duplicated, assigned another checked
identity, marked failed, or treated as trusted.

## Expected Results

The healthy run reports the caller `proved` only when both exact harness
results are present and successful in the same invocation and their checked
package/source lock, declaration, contract occurrence, caller/call-site,
signature, Rust target, generated identities and non-vacuous proof-domain
coverage match. The narrow-domain, wrong-body, caller-only and stale-result
runs withhold caller proof credit. The wrong-body raw report shows a failed
contract harness and a successful caller harness before aggregation.
