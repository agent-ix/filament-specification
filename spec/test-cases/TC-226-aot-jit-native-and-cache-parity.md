---
id: TC-226
title: "AOT JIT native parity"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-306
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
---

# TC-226: AOT JIT native parity

## Description

Compares AOT and JIT runs with the interpreter. Planned.

## Test Procedure

| Row | Input | Expected | AC |
| --- | --- | --- | --- |
| EB-01 | Every entry of the conformance corpus and of generated programs through the interpreter, AOT and JIT, including undefined, refused and budget-exhausted runs | Each backend returns the interpreter's outcome, typed cause, location, loss records and `incomplete` charge point, and no outcome names a backend | FR-306-AC-1 |
| EB-02 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-2 |
| EB-03 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-3 |
| EB-04 | `--engine fast` and `--engine gpu`; `--engine jit` on a binary that does not link the JIT; an entry the JIT cannot translate | Each unknown selector exits `20` before any stage; an unavailable linked selector exits `21` before any stage; that entry settles `unsupported` and the interpreter is not run in its place. No GPU selector is accepted until FR-306 is amended after backend approval. | FR-306-AC-4, FR-306-AC-10 |
| EB-05 | An injected JIT internal error; a JIT preparation over its code-size limit | Exit `30` with no verdict; a typed preparation limit failure naming the limit, its value and its setting | FR-306-AC-5 |
| EB-06 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-201-AC-8 |
| EB-07 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-6 |
| EB-08 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-7, FR-331-AC-38 |
| EB-09 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-8 |
| EB-10 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-9 |
| EB-11 | A checked package has a selected caller whose sibling call sites reach callees A and B. Both callees contain unsupported `(arithmetic, Float64, divide)` constructs; A also contains two such occurrences, `A-first` and `A-later`, ordered in A's own serialized `source_map` array. Keep all three failing construct rows fixed. In the first valid package, place the caller's call-site row for A before B, while B's failing construct row occurs earlier in the overall source-map array than A's. In the second valid package, reverse only the two sibling call-site rows; keep all failing construct rows fixed. | Breadth-first discovery reaches A first in the first package, so refusal names A's `A-first` occurrence and tuple, selected by A's own array order despite B's globally earlier failing row. In the second package it reaches B first, so refusal names B's failing occurrence and tuple. Each unsupported result occurs before emission and produces no artifact/checkpoint. This distinguishes call-site discovery order from global failing-row order and checks within-callee occurrence order. | FR-306-AC-11 |
| EB-12 | Two callers in the selected package closure reach the same checked callee occurrence; a shared expression node occurs twice in that callee | Checkpoints bind to each exact FR-322 occurrence; the callee occurrence identity is preserved across callers and its two source occurrences remain distinct | FR-306-AC-13 |
| EB-13 | Submit a selected-entry binding naming an unrelated entry, then a package-qualified occurrence from a foreign package outside the admitted closure | The unrelated entry returns typed `PreparationError::MissingLoweredEntry` and the foreign package returns typed `PreparationError::PackageCorrespondence`; each fails the complete prepare before artifact or checkpoint emission | FR-306-AC-13 |
| EB-14 | Generate the selected entry twice from the same checked package, entry, generator/toolchain identity, target, fixed accounting identity, preparation settings and matching ABI. For a negative run hold the checked package/entry and every non-ABI artifact payload byte fixed, mutating only the artifact ABI field. Also submit the unchanged matching-ABI artifact. | Repeated artifact and checkpoint bytes match. The ABI-only mutation returns `PrepareFailure::AbiMismatch` before child invocation (asserted with an execution counter); the matching-ABI artifact reaches and completes execution. | FR-306-AC-12 |
| EB-15 | Present the preceding format strings `filament.checked-package/v2`, `filament.codegen.aot-translation/v1` and `filament.codegen.aot-checkpoints/v1` at their respective admission boundaries; present the current v3/v2/v2 strings with `filament.value.accounting/v2`; then present an otherwise valid current `filament.codegen.aot-translation/v2` document carrying `filament.value.accounting/v1` | Each preceding string is a typed unknown-format refusal before admission or execution. The current formats admit only `filament.value.accounting/v2`; the identity-v1 document is a typed refusal before admission or execution; no fallback reader is attempted | FR-306-AC-12 |
| EB-16 | Use the checked source `p(3)` where `p(x) = x < 5 and x >= 0 and x != 8`; set `work_units=1` and make all other limits adequate. Use the current checked-package/artifact/checkpoint formats carrying `filament.value.accounting/v2`; do not use a standalone event vector as the oracle. | Grant `evaluation.call` at the root application, then deny `Span(0)` at the checked body-root `and` occurrence before the first short-circuit split; snapshot `work_units=1`, next charge 1, attempted total 2, no value. Interpreter and AOT agree on the outcome, exact event, source occurrence, typed cause and unchanged paid snapshot. No later checkpoint is charged. | FR-306-AC-14 |
| EB-17 | With the fixture's translated-node count N and artifact bytes B, prepare at N/B and at N−1/B−1; cancel during generation after a fixed translated-node prefix | Exact N/B limits succeed; each one-under limit returns `PrepareFailure::Limit` naming the respective preparation counter. Cancellation returns `PrepareFailure::Cancelled`, no prepared artifact, and no logical evaluation stop | FR-306-AC-15 |
| EB-18 | Generate two selected entries, one containing an unsupported operation and one fully supported | The unsupported entry settles with its exact typed tuple and source occurrence and has no artifact/checkpoint; the supported sibling still has its artifact and checkpoint | FR-306-AC-11 |

## Expected Results

Every backend returns the interpreter's exact outcome.
