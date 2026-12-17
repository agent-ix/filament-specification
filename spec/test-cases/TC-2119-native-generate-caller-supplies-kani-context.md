---
id: TC-2119
title: "Native generation admits caller-supplied Kani context"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-834
    type: verifies
---

# TC-2119: Native generation admits caller-supplied Kani context

## Description

Verify [FR-834-AC-19](../functional/tooling/FR-834-carry-generate-requests-and-results-as-documents.md#acceptance-criteria),
[FR-834-AC-20](../functional/tooling/FR-834-carry-generate-requests-and-results-as-documents.md#acceptance-criteria)
and [FR-834-AC-26](../functional/tooling/FR-834-carry-generate-requests-and-results-as-documents.md#acceptance-criteria).
The caller owns the proof ceilings, customer subject path, optional crate path
and optional unwind bound; generation-stage limits do not supply or replace
them.

## Test Procedure

1. Submit one request containing a `proof-harness` item and a `kani` object
   with `memory_bytes: 1048576`, `wall_clock_ms: 0`, a valid nonempty Rust
   `subject_path`, `crate: "crate/Cargo.toml"`, and `unwind: 16`. Place the
   request document under `/work/cases/request.json`; the manifest names a
   package with exactly one library target. Observe that the authored crate
   path is echoed unchanged and that `/work/cases/crate/Cargo.toml` reaches the
   Kani generation context. Repeat with two proof-harness items and verify both
   receive the same request-level context.
2. Exercise the valid numeric boundaries: `memory_bytes` 1 and
   `9007199254740991`; `wall_clock_ms` 0 and `9007199254740991`; and `unwind`
   1 and 1024. Verify each exact value reaches the context. In particular,
   verify zero wall-clock remains zero rather than becoming a default or a
   generation-stage limit. Then omit `unwind` and verify the Kani generation
   context contains no explicit bound, leaving the selected toolchain's default
   in force.
3. Remove `kani`; then try a missing member, duplicate member, unknown member,
   zero `memory_bytes`, `memory_bytes` or `wall_clock_ms` of
   `9007199254740992`, fractional/string/boolean/null ceiling values, invalid
   `subject_path`, an empty `crate`, and `unwind: 0`, `1025`, or a
   fractional/string/boolean/null value. For each malformed whole-request case,
   verify `invalid-request`, exit `20`, no item settlement and no item
   generator call. Verify an invalid Rust path is refused during executor
   preparation after source/package admission but before backend candidate
   selection and item generation.
4. Submit a request with only `aot-crate` or `runtime-monitor` items and no
   `kani` object; then add a `kani` object. Verify the former proceeds without
   Kani context and the latter refuses before generator dispatch.
5. With a valid request-level `kani` object that omits `crate`, submit a
   linked postcondition item with a supported sibling and verify only the
   linked item settles `invalid-request`/`missing-member` for
   `/request/kani/crate`; the sibling still generates. Repeat with a frame and
   an invariant-preservation item. Submit value-validity, precondition and
   plain-invariant proof-harness items without `crate` and verify they do not
   settle for a missing crate.

## Expected Results

- Valid context values pass unchanged to every proof-harness item. The authored
  crate string remains echoed and its resolved path reaches the generation
  context. An omitted unwind bound leaves the selected toolchain default in
  force. A zero wall-clock ceiling is preserved as the caller's immediate
  execution ceiling.
- Missing, malformed, or target-inapplicable Kani context refuses the whole
  request before any generator invocation and produces no item or artifacts.
- A missing crate refuses only a linked proof-harness item that calls user
  code; siblings continue, and value rules, preconditions and plain invariants
  do not require the crate member.
- Non-proof targets do not receive an inferred or default Kani context.

