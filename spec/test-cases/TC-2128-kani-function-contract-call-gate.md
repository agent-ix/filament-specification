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

Keep that free-function control, and add a bound-method control with a relevant
receiver pre-state. For example, use a stateful `Gate { enabled: bool }` and a
bound method `matches(&self, a: bool, b: bool) -> bool`, with checked premise
`self.enabled == (a == b)`, postcondition `result == (a == b)`, and a body that
returns `self.enabled`. The contract proof's admitted tuples are
`(enabled, a, b) = (true, false, false)`, `(false, false, true)`,
`(false, true, false)`, and `(true, true, true)`: each of the receiver
pre-state, `a`, and `b` still has both Boolean values in the proof domain. The
caller can reach `(true, false, true)`, which the relational premise excludes.
Require the raw bound-method contract proof and caller report entries to
succeed, and independently show that the caller's checked domains and premises
reach `(enabled=true, a=false, b=true)`. The aggregate must withhold caller
proof credit specifically because that joint receiver/pre-state and argument
tuple is absent from the proof domain, not because a raw report failed or an
identity did not match.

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

**Planned alias, unwind and cycle control.** In a stateful caller with a
shared alias, observe an allowed write through both views and retain an
independent off-frame observation. The healthy
replacement preserves both alias observations and the frame. Independently
omit the alias-preservation or unwind obligation from its proof, or make
the required receipts cyclic. If a defect is known during preparation,
inspect the ordinary body or the typed refusal. When only the completed
proof records expose the defect, inspect the caller's aggregate result.

## Expected Results

The healthy run reports the caller `proved` only when both exact harness
results are present and successful in the same invocation and their checked
package/source lock, declaration, contract occurrence, exact generated
contract artifact identity, caller/call-site, signature, Rust target and
generated identities match, and the contract proof covers the complete joint
reachable valuation set. Both relational controls have successful raw
contract and caller reports but receive no credit because their excluded joint
tuples are caller-reachable: `(0,1)` for the free function and
`(enabled=true, a=false, b=true)` for the bound method. The bound-method
control's proof domain still covers both values of each receiver/argument
marginal. The wrong-body raw report shows a failed contract harness and a
successful caller harness before aggregation. The selected-caller run,
cross-invocation substitution, generated-contract mutation and each malformed
report mutation withhold caller proof credit; the stale substitution is tested
inside an otherwise complete paired run, not a caller-only run. The alias and
unwind controls preserve the same call-site and scope. Preparation generates
no substitute for a known missing proof obligation or cyclic receipt, and
invalid completed proof records withhold caller proof credit
(FR-196-AC-14).
