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

Generate and run a healthy fixture with `increment(a, b)`, checked
`requires(a <= 1 && b <= 1)` and `ensures(result == a + b)`, a
`proof_for_contract` harness, and a caller using `stub_verified(increment)`.
Use caller and contract domains covering the complete joint input set
`{(0,0), (0,1), (1,0), (1,1)}`; require the raw contract and caller report
entries to succeed and the aggregate to report the caller `proved`.

Then use a relationally narrowed contract proof whose premise is `a == b`.
The proof still ranges each argument over `{0,1}` separately, but excludes the
caller-reachable joint tuple `(0,1)`. Require the raw narrowed contract proof
and caller reports to succeed and independently confirm `(0,1)` is reachable
under the caller's checked domains and premises. The aggregate must withhold
caller proof credit specifically for the missing joint coverage.

In a second healthy, otherwise complete run-set evidence record, replace only
the current successful contract result with an otherwise matching successful
contract result from another invocation. Keep the current successful caller
result and all other entries unchanged. The aggregate must reject the
cross-invocation join. Separately mutate only the canonical generated contract
artifact while retaining declaration, occurrence and harness identities; the
proof/caller artifact-identity join must fail closed.

In another fixture run, mutate only the Rust body to return `a + b + 1`,
retaining the checked package, contract, caller and harness identities. Inspect
the raw report and require the contract proof entry to fail while the caller
entry is successful; then assert the aggregate withholds caller `proved`. In a
selected-caller run, use the normal `--harness` path so the current contract
proof entry is absent; the aggregate must reject it.

Exercise each malformed-report control independently against an otherwise
healthy paired run: remove the contract entry, duplicate it, assign it a
different checked identity, mark it failed, or mark the run trusted. Each
mutation must withhold caller proof credit.

## Expected Results

The healthy run reports the caller `proved` only when both exact harness
results are present and successful in the same invocation and their checked
package/source lock, declaration, contract occurrence, exact generated
contract artifact identity, caller/call-site, signature, Rust target and
generated identities match, and the contract proof covers the complete joint
reachable valuation set. The relationally narrowed run has successful raw
contract and caller reports but receives no credit because `(0,1)` is outside
the proof premise. The wrong-body raw report shows a failed contract harness
and a successful caller harness before aggregation. The selected-caller run,
cross-invocation substitution, generated-contract mutation and each malformed
report mutation withhold caller proof credit; the stale substitution is tested
inside an otherwise complete paired run, not a caller-only run.
