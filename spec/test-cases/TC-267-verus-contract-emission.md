---
id: TC-267
title: "Verus contract emission from FSL state contracts"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-350
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-290
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-483
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-353
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-354
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-833
    type: verifies
---

# TC-267: Verus contract emission from FSL state contracts

## Description

Check the initial linked Verus postcondition route and its typed
generation, tool and result boundaries. Supported authored clauses
correspond to their bound FSL clauses. The generated representation
checks establish the admitted entry domain and verify the exit domain.

## Test Procedure

Use the subject and inputs named by FR-350. Execute its
positive case, each declared boundary, and each explicit refusal/non-conclusive
mutation through the real local Rust boundary; compare the complete typed
result and artifact accounting with the criterion.

For the initial delivery, use the
[ConfigVersion construction](../../docs/v1-capability-inventory.md#abstraction-and-implementation-construction)
in a package with one library target. Supply the path to its `Cargo.toml`
and to the selected executable through FR-833 options. Keep the source
selection and relation fixed except where a vector changes them.

## Vectors

| Vector | Mutation | Expected disposition |
| --- | --- | --- |
| VER-01 | Request Verus verification of an emitted function whose model-level obligation the registered SMT backend already settled `proved`, with Verus not registered | Keeps the SMT settlement `proved` with its FR-354 certification and records a warning naming the absent Verus verification capability; the item settles `proved` |
| VER-02 | Use the false-returning, unchanged implementation, with request paths relative to the native prove request in a directory other than the working directory | Emits the entry range `requires` and the exit range and VersionAdvances `ensures`. Proves with `verus` basis for the named target, recording the actual Verus version and effective options, and certification `uncertified`. Its descriptor names the Driver build. The request echo preserves the relative option values. |
| VER-03 | Require certification for VER-02 | Settles `inconclusive` with `proof-not-certified` containing exactly VER-02's basis and `uncertified` certification. |
| VER-04 | Change the target to return true without changing the field | Settles `inconclusive` with `verus-obligation-unproved` and no counterexample. |
| VER-05 | Change the target to increment `number` and return true, without excluding entry value 1000 | The equation holds on the admitted entry range, but 1000 can become 1001. The exit range is unproved and the item settles as in VER-04. |
| VER-06 | Remove only the operation binding. Repeat with the operation restored but the field mapping removed, then with the field mapping restored to a nonexistent Rust field. | The first two refuse `missing_declaration`/`missing-name`. The third refuses `invalid_model_binding`/`malformed-declaration`. Each names the binding or missing element and emits no Rust for the affected item. |
| VER-07 | Narrow the mapped Rust field to `i8` while retaining `Int[0,1000]` | Refuses before generation `unsupported_projection`/`unsupported-requested-capability` with `form: "postcondition"` and `reason: "inexact-integer-representation"`. |
| VER-08 | Submit a local typed `RustLoopInvariant` emission request with the checked ConfigVersion `ParentOrder` occurrence and the explicitly selected bound function `store::Version::attempt_update`. Submit a local `Postcondition` sibling for `VersionAdvances` and the same target. | The invariant request refuses at generation before lowering, inspecting the function body or looking up a Rust loop. At the checked invariant locus, return `unsupported_projection`/`unsupported-requested-capability`, `form: "loop-invariant"`, `reason: "rust-loop-addressing"`. The invariant request emits no artifact and launches no verifier. The postcondition sibling produces its normal artifact. |
| VER-09 | Add one unpublished option, omit `crate`, omit `toolchain`, omit the map, supply an empty `toolchain`, or point `crate` at a workspace-only manifest in separate requests | Refuses each item `invalid-request`, exit `20`, with the exact FR-833 code, cause and option or input path. Each independent sibling keeps its result. |
| VER-10 | In independent runs make the selected verifier or its matching Rust toolchain unavailable, return a probe error, or exhaust a probe's own limit. Exercise both the selection and final pre-run probe. Keep a supported independent sibling. | The inventory still names the adapter. The affected item keeps `supported`, with one terminal result `unsupported`, category unsupported and exit `21` for a request with no more severe result. The diagnostic is `unsupported_projection`/`tool-unavailable` naming kind and backend. Its prior artifact carries no verdict. No verifier execution, proof basis or counterexample follows the failed probe. Sibling results are identical to their standalone controls. |
| VER-11 | At the FR-331 result-entry reader, alter VER-02 by omitting or adding a basis member or setting certification to `certified`. Separately add a cause member to VER-04 or change its result to `proved` or `refuted`. | Refuses before consumption under the FR-331 shape, certification and result rules. |
| VER-12 | Keep an unnamed prove item's checked occurrence, extent, and admitted registrations fixed. Add the Verus option keys without naming a backend. Repeat for a generic item and for the linked Verus-only inductive control in TC-271 NG-28. | Options alone leave the candidates and selected backend unchanged. The generic item still uses the generic candidate table. The linked Verus-only inductive item selects Verus by the checked obligation under FR-290. Validate any supplied options only for the already selected backend. |
| VER-13 | At the FR-331 result-entry reader, give both the entry and its item context the kind `value-validity` with the linked `verus` identity. Supply the otherwise valid VER-02 basis and the otherwise valid VER-04 cause in separate reads. Check the result-entry reader rather than the earlier request negotiation. | Both reads refuse `invalid_result`/`invalid-value`, at `/basis/type` for the basis and `/cause/type` for the cause. |
| VER-14 | In a separate admitted process-provider context whose backend label is `verus`, supply the VER-02 basis in a `trusted` proof and the VER-04 cause in an `inconclusive` result. Keep `operation-contract` and all other entry members valid. | Both reads refuse `invalid_result`/`unknown-cause`, at `/basis/type` and `/cause/type` respectively. |
| VER-15 | Use a controlled verifier invocation whose probes both report a verifier version different from the adapter build version. Capture its actual invocation independently. Use an option vector with at least two distinct argument strings in non-sorted order and a repeated argument. Repeat under the certification guard. | The item is `supported` and settles `proved`, category success and exit `0` when alone. The basis version is the observation shared by both probes. Its options equal the independently observed ordered option arguments including repetition and argument boundaries. The descriptor retains the adapter's version. The guarded run is inconclusive and retains the same basis and `uncertified` certification in `proof-not-certified`. |
| VER-16 | Use the VER-15 route but report two different Verus versions from the selected entry point, first at selection and then at final pre-run. Keep an independent sibling. | The item keeps `supported` and settles `unsupported`, category unsupported and exit `21` unless a more severe result exists. Its diagnostic is `unsupported_projection`/`tool-unavailable` and carries the separate exact `expected_version` and `observed_version`. It retains its earlier artifact without a verdict and launches no verification. The sibling's result is unchanged. |
| VER-17 | Let both Verus probes pass, then make the selected verifier unavailable at launch. Keep an independent sibling. | The item keeps `supported` and settles `failed`, category `internal-failure` and exit `30`. Its diagnostic is `unsupported_projection`/`tool-unavailable`, naming kind and backend. It retains its earlier artifact without a verdict, records no proof or counterexample, and leaves the sibling's result unchanged. |
| VER-18 (planned) | Check a uniquely resolved loop with well-typed ghost invariant and decreases hints, and separately check a recursive function whose proof uses a typed helper lemma/decreases hint. For each case, mutate the resolved span or executable closure; add `assume`, `admit` or `requires`; weaken `ensures`; and falsify the added lemma or decreases obligation. | Both healthy hints erase to their original executable closures and leave their original claims and premises unchanged. The loop initialization, back edges, exits and termination all discharge. The recursive function's proof obligation discharges with its checked helper/decreases hint. Each corresponding mutation fails to provide proof credit; an ill-bound or assumption-changing hint cannot authorize a weakened check (FR-350-AC-11). |
| VER-19 (planned) | Verify a bounded, explicitly selected integer scope in an `i64` implementation. Separately request an unbounded implementation claim, first with all verified arbitrary-precision receipts and then with one missing or bound to a different declaration, operation law, target or domain. | The first proof reports only its exact admitted finite scope. The genuine unbounded candidate depends on verified view and executable receipts for all reached operations. A missing or mismatched receipt cannot produce an unbounded proof or silently turn the request into a fixed-width check. A separate model result retains its own scope (FR-350-AC-12). |
| VER-20 (planned) | Present the retained Kani f32-division disagreement control as a candidate result for the corresponding Rust claim. Separately route the same claim only through a Verus operation/domain that has its own qualification; include a case with no qualified route. | The known-wrong Kani result remains quarantined and cannot settle the claim `proved` or `refuted`. A qualified Verus run is evaluated from its own artifact and evidence. With no qualified Verus or other route, the claim receives no proof credit and settles under FR-290; an independent sibling is unchanged (FR-350-AC-13). |

## Expected Results

For each supported authored clause, the emitted clause corresponds exactly
to that bound FSL clause. Inspect the representation checks separately.
For VER-02 and VER-05, entry range membership includes both 0 and 1000,
and both emit and check the exit-membership obligation. VER-02 discharges
it. VER-05 fails it when entry 1000 becomes exit 1001. An authored
precondition or invariant supplies no premise for these vectors. The Rust target is
the named implementation function, and Verus uses the AD-010 provider
contract.
A refuted clause returns a replayable counterexample. VER-04 and VER-05 do
not exercise that requirement because they provide no replayed witness.
Each mutation returns its exact typed disposition with source provenance
and preserves independent sibling results. VER-18 separately exercises a
loop and a recursive function; both healthy hints preserve their source
closure and both broken cases receive no proof credit. VER-20 preserves the
known f32-division disagreement only as a quarantine control; no Kani result
from it is consumed as code evidence.
