---
id: FR-306
title: "Execute through equivalent backends"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/AD-004
    type: references
  - target: ix://agent-ix/filament-specification/FR-195
    type: references
  - target: ix://agent-ix/filament-specification/FR-201
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-193
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-specification/FR-305
    type: references
  - target: ix://agent-ix/filament-specification/FR-460
    type: references
---

# FR-306: Execute through equivalent backends

## Description

When a checked entry is executed through the interpreter, an ahead-of-time
(AOT) backend or a just-in-time (JIT) backend, the backend SHALL return the
interpreter's exact outcome.

The producer SHALL recompute every `prove`, `analyze` and `generate` result on
each invocation; no result is cached or reused between invocations.

## Inputs

A checked package, the selected entries, arguments, objects and accounting
limits, including the explicit accounting identity
`filament.value.accounting/v1` or `filament.value.accounting/v2`, the selected
execution backend and its preparation limits.

## Outputs

The interpreter's exact evaluation outcome, or a typed preparation failure.

## Execution backends

The interpreter, AOT and JIT backends implement one execution-backend
interface. Each prepares the selected entries of one checked package, and
only a checked package is a preparation input. An entry a backend cannot run
settles `unsupported` for that entry only. The interpreter is the reference:
it defines what a checked package means, and counterexample replay runs only
through it.

The caller selects the backend in the request. The CLI selection is
`--engine interpreter|aot|jit`, with `interpreter` as the default. A name
outside that set refuses as an unknown argument (exit 20). A name in the set
whose backend the binary does not link refuses before any stage as
unsupported (exit 21). A backend never substitutes another backend.

The request selects exactly one accounting identity for the run. V1 and V2
are distinct schedules; neither identity is inferred from limits or counters.
The carrier's admitted format supplies its policy binding: the legacy
`filament.checked-package/v2` bytes bind V1 and remain byte-for-byte valid;
they are never edited or relabeled. A successor checked-package format binds
V2 through its required accounting-identity member. A legacy request format
that uniquely binds V1 remains a V1 request; a successor request format
requires its explicit V2 member. A missing required member or a malformed
binding refuses as `malformed accounting binding`. A well-formed identity
outside the reader's supported set refuses as `unsupported accounting
policy`. Only after each carrier's own identity is admitted does the consumer
compare request, package, artifact, capability declaration and checkpoint;
different recognized identities refuse as `accounting policy mismatch`.
Thus old V2 package bytes presented to a dual-policy consumer with a V2
request are a mismatch, while a V2-only consumer given those V1-bound bytes
reports unsupported V1. No default, request, parent carrier, artifact or
capability declaration supplies a missing required member. The selected
identity is bound through entry admission, artifact, checkpoints and stop.
V1 retains the schedule published by `filament.value.accounting/v1`; V2 uses
only `filament.value.accounting/v2` (STD-794). Neither identity is converted,
aliased or tolerated as the other.

An AOT or JIT run returns the same outcome as the interpreter for the same
package, entry, arguments, objects and accounting limits:

1. **Determinism.** The result depends only on those inputs. Generated code
   reads no clock, random source, environment or thread state, and visits
   collections in the interpreter's canonical order.
2. **Exact arithmetic.** Every value operation has the kernel's exact
   semantics: integers and rationals are exact, and decimal and IEEE
   operations follow the selected profile exactly. A machine-width fast path
   is used only where a checked bound shows the exact result fits.
3. **Outcomes.** Completed, undefined, refused and incomplete outcomes match
   the interpreter's, with the same typed cause, the same location and the
   same loss records.
4. **Budgets.** For every accounting limit, the run is `incomplete` at the
   same charge point and limit as the interpreter's run.
5. **Limits.** Size and work are bounded by the caller's limits, checked
   explicitly, never by depth (FR-460); host stack exhaustion is never the
   failure. Compile work and code size are bounded by the preparation limits,
   and reaching one is a typed limit failure of preparation.
6. **Failures.** An internal backend error is an internal failure (exit 30)
   and never a verdict.
7. **No effects.** Generated code performs no I/O and calls only the kernel
   and the semantic-value runtime.

The outcome carries no member naming the backend that ran. Code generation
negotiates per node before emission, and an item not settled `supported`
emits nothing (FR-331-AC-2).

The AOT generator's consumer-facing capability declaration is owned by the
generator preparation seam. Each declaration row identifies the selected
entry, accounting identity, source form, resolved semantic type and operation
(or an explicit `not-applicable` value for an axis that does not apply), and
declares support only for that exact tuple. A form-only declaration does not
qualify all types or operations of that form. The declaration contains only
qualified tuples; it is not an allowlist of guessed or unqualified forms.

Before emitting any artifact for an entry, the generator checks the entry and
all transitively called checked functions in the admitted package closure
against those tuples. It orders the closure deterministically: begin with the
selected entry, visit each callable declaration once in breadth-first order,
and append newly reached callees in the order of their call occurrences in
the owning package's admitted serialized `source_map` array. Within a
declaration, examine its semantic occurrences in that same array order. Do not
sort or reconstruct the array. Each occurrence key is package-qualified by
the checked package or dependency identity and its original array index; thus
equal node/role/ordinal keys in different admitted packages remain distinct.
The resulting breadth-first discovery ordinal, followed by that
package-qualified occurrence key, totally orders unsupported candidates. A
declaration already reached is enqueued only once, at its first call
occurrence. The first unsupported construct is the first failing candidate in
that order; this does not depend on hash iteration or code-generation walk
order. An unsupported result names the construct, its form, resolved type and
operation axes, and exact checked source occurrence; it settles that entry
`unsupported` with no artifact or checkpoint. Admission is per entry, so a
supported sibling may still produce its own artifact. No interpreter or other
backend substitutes for an unsupported entry.

Each emitted accounting checkpoint is bound to its exact FR-322 checked
package source-map occurrence, including occurrences reached through
transitive calls in the admitted package closure. A callee occurrence keeps
its own identity when reached from multiple callers; distinct occurrences of
a shared expression remain distinct checkpoints. An occurrence belonging to
an unrelated entry or a foreign package outside the admitted closure cannot
be used for the binding.

An AOT artifact is bound to the checked-package ABI and accounting identity
for which it was prepared. Before executing any entry, the AOT backend checks
the artifact ABI against the ABI of the selected checked package. An ABI
mismatch is a typed preparation failure before any entry begins execution.
The backend then checks each carrier's accounting binding and compares the
admitted request, package, artifact, declaration and checkpoint identities. It classifies a missing or
malformed required binding as `malformed accounting binding`, an identity not
implemented by this consumer as `unsupported accounting policy`, and
different recognized identities as `accounting policy mismatch`; each is a
typed preparation refusal before execution.
Repeating AOT generation with the same checked package, selected entries,
generator and toolchain identity, target, ABI, accounting identity, and
preparation settings produces byte-identical artifacts and checkpoint
bindings.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-306-AC-1 | The AOT and JIT backends return the interpreter's outcome, typed cause, location, loss records and `incomplete` charge point for every entry of the conformance corpus and of generated programs, and the outcome names no backend. | Test (TC-226) |
| FR-306-AC-2 | Withdrawn: it existed only for the result cache, which is removed; results are recomputed on every invocation. | Withdrawn |
| FR-306-AC-3 | Withdrawn: it existed only for the result cache, which is removed; results are recomputed on every invocation. | Withdrawn |
| FR-306-AC-4 | `--engine` outside `interpreter`, `aot` and `jit` refuses as an unknown argument (exit 20); a named backend the binary does not link refuses before any stage as unsupported (exit 21); an entry a backend cannot translate settles `unsupported` for that entry only, and no backend substitutes another. | Test (TC-226) |
| FR-306-AC-5 | A JIT or AOT internal error is an internal failure (exit 30) and never a verdict, and reaching a preparation limit is a typed limit failure of preparation naming the limit, its value and its setting. | Test (TC-226) |
| FR-306-AC-6 | Withdrawn: it existed only for the result cache, which is removed; results are recomputed on every invocation. | Withdrawn |
| FR-306-AC-7 | Withdrawn: it existed only for the result cache, which is removed; results are recomputed on every invocation. | Withdrawn |
| FR-306-AC-8 | Withdrawn: it existed only for the result cache, which is removed; results are recomputed on every invocation. | Withdrawn |
| FR-306-AC-9 | Withdrawn: it existed only for the result cache, which is removed; results are recomputed on every invocation. | Withdrawn |
| FR-306-AC-10 | Before emitting any selected AOT entry, the generator reports through its preparation seam qualified `(source form, resolved semantic type, operation)` tuples per entry and policy, then checks the entry and all transitively called checked functions in the admitted package closure. It selects the first unsupported construct by the specified deterministic breadth-first declaration and canonical source-map occurrence order; the disposition names every applicable tuple axis and exact occurrence and settles `unsupported` with no artifact or checkpoint. Supported siblings remain independently available and no backend substitutes. Every emitted checkpoint is bound to its exact FR-322 source occurrence, including transitive callees; a callee occurrence keeps its identity across callers, while unrelated entries and foreign packages outside the closure are rejected. | Test (TC-226) |
| FR-306-AC-11 | For the same checked package, selected entries, generator and toolchain identity, target, ABI, explicit accounting identity and preparation settings, repeated AOT generation produces byte-identical artifacts and checkpoint bindings. Before execution the consumer rejects an artifact ABI that differs from the selected checked package ABI as a typed preparation failure. Each carrier's admitted format supplies its own accounting binding: legacy checked-package/v2 bytes bind V1; successor package bytes require V2. Missing/malformed binding, unsupported identity and recognized cross-carrier mismatch are separately typed refusals before execution. Artifacts and checkpoints bind to one exact identity and cannot cross between V1 and V2. | Test (TC-226) |
| FR-306-AC-12 | For a supported AOT entry and an explicitly selected V1 or V2 schedule whose limit denies the next logical charge at a generated checkpoint, AOT returns the interpreter's same `incomplete` outcome, typed cause, exact denied event and source occurrence, limit, setting, and unchanged paid snapshot. No later checkpoint is charged, and cross-policy or unknown-policy requests refuse before execution. | Test (TC-226) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.

## References

- Linear STD-141; FSL ADR-029 EB-1 to EB-8, CA-1 to CA-5, RU-5.
