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
| EB-04 | `--engine fast`; `--engine jit` on a binary that does not link the JIT; an entry the JIT cannot translate | Exit `20` naming the argument; exit `21` before any stage; that entry settles `unsupported` and the interpreter is not run in its place | FR-306-AC-4 |
| EB-05 | An injected JIT internal error; a JIT preparation over its code-size limit | Exit `30` with no verdict; a typed preparation limit failure naming the limit, its value and its setting | FR-306-AC-5 |
| EB-06 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-201-AC-8 |
| EB-07 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-6 |
| EB-08 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-7, FR-331-AC-38 |
| EB-09 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-8 |
| EB-10 | Withdrawn: it existed only for the result cache, which is removed | Withdrawn | FR-306-AC-9 |
| EB-11 | A checked package with two selected entries: the AOT generator supports the first and does not support a construct used by the second | The supported entry has an artifact; the unsupported entry settles `unsupported` with no artifact or checkpoint; the interpreter and any other backend are not invoked as substitutes | FR-306-AC-10 |
| EB-12 | One checked expression node used at two source occurrences in an entry, plus an occurrence in another selected entry | Each emitted checkpoint binds to its exact FR-322 source-map occurrence; repeated node identity does not collapse occurrences, and no checkpoint names an occurrence from another entry or package | FR-306-AC-10 |
| EB-13 | Generate the same selected entry twice with the same checked package, generator/toolchain identity, target, ABI and preparation settings; then present the artifact to a checked package with a mismatched ABI but the same entry name | The two artifact and checkpoint byte sequences match; the mismatched ABI is rejected as a typed preparation failure before the entry begins execution | FR-306-AC-11 |
| EB-14 | A supported AOT entry whose selected accounting limit denies the next logical charge at a generated checkpoint | AOT and interpreter both return `incomplete` with the same typed cause, source occurrence, limit, setting and charged prefix; no later checkpoint is charged | FR-306-AC-12 |

## Expected Results

Every backend returns the interpreter's exact outcome.
