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
  - target: ix://agent-ix/filament-specification/FR-272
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
limits under the sole accounting identity
`filament.value.accounting/v2`, the selected execution backend and its
preparation limits.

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

There is one accounting schedule: the coarse logical accounting identified
by `filament.value.accounting/v2` (STD-794). The identity is carried by the
bumped `filament.checked-package/v3`,
`filament.codegen.aot-translation/v2` and
`filament.codegen.aot-checkpoints/v2` formats. The capability declaration is
inside the AOT translation format; the AOT request is an in-memory typed value,
not a serialized format. The identity is not a selector or a caller choice.
Each changed format has one current version and one reader. The previous
checked-package/v2 string is unknown and rejected before admission or
execution; no legacy reader, conversion, alias or fallback is provided. Entry admission, artifacts,
checkpoints and stop records carry the same fixed identity. Preparation
`compile_work_units`, `code_bytes` and cancellation remain separate from
logical evaluation limits, stops and cancellation.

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
entry, fixed accounting identity, source form, resolved semantic type and operation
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
an unrelated entry or a foreign package outside the admitted closure fails
the complete preparation with a typed package or occurrence correspondence
refusal before any artifact or checkpoint is emitted.

An AOT artifact is bound to the checked-package ABI and fixed accounting
identity for which it was prepared. Before executing any entry, the AOT
backend checks the artifact ABI against the ABI of the selected checked
package. An ABI mismatch is a typed preparation failure before any entry
begins execution. The backend admits only
`filament.codegen.aot-translation/v2` and
`filament.codegen.aot-checkpoints/v2`, and verifies that each carries
`filament.value.accounting/v2`; an unknown format string is a typed refusal
before execution.
Repeating AOT generation with the same checked package, selected entries,
generator and toolchain identity, target, ABI, accounting identity, and
preparation settings produces byte-identical artifacts and checkpoint
bindings.

The normative JSON schemas for both AOT documents are defined here. Both are
RFC 8785 canonical JSON objects encoded as UTF-8 without a byte-order mark.
Readers reject noncanonical bytes, duplicate object member names, absent
required members, wrong JSON kinds, and every unknown member with a typed
`invalid_package` refusal; no extension-member or selector namespace exists.
Object member order is the RFC 8785 canonical order on the wire. Array order is
semantic as specified below. JSON strings are Unicode scalar strings, and all
indices and ordinals are canonical unsigned decimal strings (no sign, leading
zero, or numeric JSON representation), preserving the full FR-322 U64 domain.
`format`, package identities, entry identities, source keys, generator and
toolchain identities, target, node keys, forms, semantic types, operations,
and checkpoint-family names are exact strings in their owning schemas; readers
do not normalize them. `abi`, `node`, and `occurrence` values
are the corresponding typed FR-322 `PackageAbi`, checked semantic node,
structural node key, and source-map occurrence encodings, not display strings.

`filament.codegen.aot-translation/v2` has exactly three root members:
`format` (string, exactly `filament.codegen.aot-translation/v2`), `binding`
(object), and `nodes` (array). `binding` has exactly `closure` (array),
`entry` (string), `capability` (object), `abi` (typed `PackageAbi`), `target`
(string), and `producer` (object). `closure` is the ordered admitted package
closure; each element is exactly `{package, source_key}`, both strings, where
`package` is the FR-322 package identity and `source_key` is its exact source
key. `entry` is the selected checked entry identity. `capability` has exactly
`package`, `entry`, `accounting_identity`, and `tuples`; its `package` and
`entry` values are strings identifying the owning package and selected entry,
and `accounting_identity` is exactly the string
`filament.value.accounting/v2`. This nested member is the sole carrier of the
accounting identity in either AOT document's shared binding; there is no
parallel `binding.accounting` member. Each tuple is exactly
`{form, semantic_type, operation}`;
each value is an exact string, with `not-applicable` used only for a
non-applicable axis. `producer` has exactly `generator` and `toolchain`, both
exact owner-supplied identity strings; `target` is the exact requested target
identity.

Each `nodes` element has exactly `package_index` (canonical unsigned decimal
string indexing `binding.closure`), `node` (typed checked semantic node),
`structural_key` (typed FR-322 structural node key), and
`source_occurrences` (array). Each source occurrence has exactly
`package_index`, `source_map_index` and `occurrence`; the indexes are canonical
unsigned decimal strings and `occurrence` is the exact typed FR-322 source-map
occurrence. Node and occurrence arrays retain the deterministic order required
above and are not sorted by a reader.

`filament.codegen.aot-checkpoints/v2` has exactly three root members:
`format` (string, exactly `filament.codegen.aot-checkpoints/v2`), `binding`
(with exactly the translation binding schema), and `sites` (array). The
checkpoint `binding` MUST be byte-for-byte equal to the translation `binding`
after RFC 8785 canonicalization; a mismatch is a typed preparation refusal
before admission or execution. Each `sites` element has exactly `family` and
`occurrence`: `family` is exactly `function_call` or `span`, the complete
vocabulary of statically emitted checkpoint families; `occurrence` uses the
same package-index/source-map-index/typed-occurrence shape as a translation
source occurrence. No other family string is admitted. Both schemas are the
sole current translation and checkpoint document formats. Their shared
binding carries the fixed identity only at
`binding.capability.accounting_identity`; neither format has an accounting
selector, policy field, or duplicate identity member.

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
| FR-306-AC-10 | `--engine gpu` and every selector outside `interpreter`, `aot` and `jit` refuse as an unknown argument before any stage; no engine is substituted. A future GPU selector is unavailable until its backend is approved and this requirement is amended. | Test (TC-226) |
| FR-306-AC-11 | Before emission, the generator reports qualified `(source form, resolved semantic type, operation)` tuples for the fixed accounting identity. It checks each entry and its transitive closure in breadth-first declaration and canonical source-map occurrence order; the first unsupported construct names every applicable tuple axis and exact occurrence and returns a typed per-entry `unsupported` result with no artifact or checkpoint for that entry. A supported sibling still produces its artifact and checkpoint. | Test (TC-226) |
| FR-306-AC-12 | For identical checked package, entries, generator, toolchain, target, ABI and preparation inputs, repeated AOT generation produces byte-identical artifacts and checkpoint bindings. When `fsl-aot` receives the built artifact from the generator, it compares that artifact's ABI with the same-run `PackageAbi`; an ABI mismatch returns `PrepareFailure::AbiMismatch` before any child invocation and the diagnostic is `invalid_package`/`abi-mismatch` with FR-272's typed `subject`, `expected` and `actual` payload (no input path). The sole admitted formats are `filament.checked-package/v3`, `filament.codegen.aot-translation/v2` and `filament.codegen.aot-checkpoints/v2`. Each AOT document has only the fixed identity `filament.value.accounting/v2` at `binding.capability.accounting_identity`; the identity is not duplicated elsewhere in the binding. The exact prior checked-package string `filament.checked-package/v2` returns a typed unknown-format refusal before admission. A current translation/v2 or checkpoint/v2 document whose `binding.capability.accounting_identity` is `filament.value.accounting/v1` returns a typed refusal before admission or execution. The capability declaration is covered by the translation format; the request is not serialized. | Test (TC-226) |
| FR-306-AC-13 | Every checkpoint binds the exact FR-322 source occurrence, including transitive callees; one callee occurrence retains its identity across callers and distinct occurrences remain distinct. An unrelated entry returns typed `PreparationError::MissingLoweredEntry`; an occurrence from outside the admitted closure returns typed `PreparationError::PackageCorrespondence`. Each is a whole-preparation refusal before any artifact or checkpoint is emitted. | Test (TC-226) |
| FR-306-AC-14 | For a supported AOT entry whose logical limit denies the next charge at a generated checkpoint, AOT returns the interpreter's same `incomplete` outcome, typed cause, exact denied event and source occurrence, limit, setting, and unchanged paid snapshot under `filament.value.accounting/v2`. No later checkpoint is charged. | Test (TC-226) |
| FR-306-AC-15 | Preparation `compile_work_units` or `code_bytes` exhaustion returns `PrepareFailure::Limit`; preparation cancellation returns `PrepareFailure::Cancelled`. Neither produces an artifact or logical evaluation stop. | Test (TC-226) |
| FR-306-AC-16 | Readers admit only the exact FR-306 translation/v2 and checkpoint/v2 RFC 8785 schemas: each requires the specified member set and JSON kinds; an absent required member returns `invalid_package`/`missing-member`, a duplicate member returns `invalid_package`/`duplicate-member`, a value of the wrong JSON kind returns `invalid_package`/`wrong-value-kind`, and an unknown member (including an added accounting selector or duplicate `binding.accounting` field) returns `invalid_package`/`unknown-member`. Each reader validates the closed `function_call`/`span` family vocabulary. Translation and checkpoint `binding` objects are exactly equal after canonicalization, including closure/source keys, selected entry, capability declaration with its sole fixed `accounting_identity`, same-run ABI, target, and producer/toolchain identities; any shape, binding or family mismatch refuses before admission or execution. | Test (TC-226) |

## Dependencies

- Sibling FSpec PR #1126 (STD-794) owns the FR-322, FR-323, FR-331 and
  FR-460 format definitions. Those owner formats must align with this
  one-accounting contract before FR-306 is mergeable.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.

## References

- Linear STD-141; FSL ADR-029 EB-1 to EB-8, CA-1 to CA-5, RU-5.
