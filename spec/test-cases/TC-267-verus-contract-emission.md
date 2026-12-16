---
id: TC-267
title: "Verus contract emission from FSL state contracts"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-350
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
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

Emit Verus `requires`/`ensures`/loop-invariant clauses from a bound FSL state
contract onto a named implementation Rust function and verify them.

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
| VER-08 | Select an obligation that requests Rust-loop invariant emission | Refuses before generation with the same code and cause and `form: "loop-invariant"`, `reason: "rust-loop-addressing"`. |
| VER-09 | Add one unpublished option, omit `crate`, omit `toolchain`, omit the map, supply an empty `toolchain`, or point `crate` at a workspace-only manifest in separate requests | Refuses each item `invalid-request`, exit `20`, with the exact FR-833 code, cause and option or input path. Each independent sibling keeps its result. |
| VER-10 | With a valid selection, make the chosen verifier unavailable before the probe | The linked registry inventory still names the adapter. The supported item settles `unsupported` with the FR-290 warning and `tool-unavailable` cause. An existing model-only proof is preserved in the VER-01 case. |
| VER-11 | Read the VER-02 proof after omitting a basis member, adding a basis member, setting certification to `certified`, or presenting the basis in a plugin's `trusted` entry. Read the VER-04 result after adding a cause member, changing the result tag to `proved` or `refuted`, or attributing it to another backend. | Refuses before consumption under the FR-331 closed shape, certification and origin rules. |
| VER-12 | Repeat an unnamed prove item with the linked Verus registration absent and present. Then add the Verus option keys without naming a backend. | Registration preserves the unnamed item's candidate set and terminal result. Options alone never add Verus to its candidate set. |

## Expected Results

Every positive and boundary result matches FR-350; emitted clauses correspond
exactly to the bound state contract's precondition, postcondition and
invariant; emission targets only a named implementation Rust function; Verus
registers under the same AD-010 provider contract as Kani and the SMT backend.
A refuted clause returns a replayable counterexample. VER-04 and VER-05 do
not exercise that requirement because they provide no replayed witness.
Each mutation returns its exact typed disposition with source provenance
and preserves independent sibling results.
