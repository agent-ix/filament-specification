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
| EB-11 | A checked package with two selected entries: the AOT capability declaration supports the first entry and its selected accounting identity, but a construct in a transitive callee of the second is outside the declaration | Admission occurs before emission; the first entry has an artifact; the unsupported second entry names the construct and occurrence and settles `unsupported` with no artifact or checkpoint; the interpreter and any other backend are not invoked as substitutes | FR-306-AC-10 |
| EB-12 | Two callers in the selected package closure reach the same checked callee occurrence; a shared expression node occurs twice in that callee; also supply an unrelated selected entry and a foreign-package occurrence outside the closure | Checkpoints bind to the exact FR-322 occurrence reached through each call; the callee occurrence identity is preserved across callers and its two source occurrences remain distinct; unrelated-entry and outside-closure foreign-package bindings are rejected | FR-306-AC-10 |
| EB-13 | Generate the selected entry twice from the same checked package, entry, generator/toolchain identity, target, selected accounting identity and preparation settings. Hold the checked package and entry fixed; for the negative run preserve every non-ABI artifact payload byte and mutate only its ABI field. Also run the unchanged matching-ABI artifact | Repeated artifact and checkpoint bytes match. The ABI-only mutation is a typed preparation refusal before any entry executes (asserted with an execution counter); the matching ABI artifact reaches and completes execution | FR-306-AC-11 |
| EB-14 | Independently specify one checked entry with a two-element sum whose summand calls a checked helper, and use identical arguments, objects and limits for interpreter and AOT. Under V1, use `filament.value.accounting/v1` and `work_units=1`: the paid prefix is the first `collection.visit` (snapshot `work_units=1`); the first denied event is the first summand `function.call`, at that helper call's checked occurrence, with attempted charge 1. Under V2, use `filament.value.accounting/v2` and the paired schedule vector: pay `evaluation.call` at `/body/call` (`work_units=1`), then deny `evaluation.collection-visit` at `/body/fold/0` with attempted charge 1 and unchanged snapshot `work_units=1`. Also submit unknown `filament.value.accounting/v99` and cross the V1 request with a V2 artifact (and vice versa) | For each selected identity, interpreter and AOT produce `incomplete` with the same exact policy identity, denied event, source occurrence, limit, attempted charge, typed cause and unchanged paid snapshot; no later event is charged. The V1 and V2 paid prefixes and denied events differ exactly as specified. The unknown and crossed-identity requests refuse before entry execution | FR-306-AC-12, STD-794 |

## Expected Results

Every backend returns the interpreter's exact outcome.
