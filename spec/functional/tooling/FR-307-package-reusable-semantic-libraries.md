---
id: FR-307
title: "Package reusable semantic and domain libraries"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-002
    type: references
  - target: ix://agent-ix/filament-specification/FR-132
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-375
    type: references
  - target: ix://agent-ix/filament-specification/FR-353
    type: references
  - target: ix://agent-ix/filament-specification/FR-451
    type: references
---

# FR-307: Package reusable semantic and domain libraries

## Description

When importing a reusable Filament library, the linker SHALL resolve its exported
declarations, semantic definitions and model dependencies, and record its
direct library selections in the package lock.

## Inputs

Library package, export table, dependencies and supplied libraries.

## Outputs

Resolved qualified exports and dependency closure, or a conflict, cycle or
identity refusal.

## Behavior

A library exports its named declarations without acquiring a second source
authority. An importing package uses an imported name as a call `a::f(…)` of
an exported function whose parameter and result types are package-independent,
the use FR-322's `dependency_reference` admits. Imports are qualified;
diamond dependencies must reach one structurally equal package.

## Abstraction-binding value-view export

The binding export for an admitted FR-353 abstraction relation includes the
`ValueView` attached to each bound field, operation parameter and result in
the FR-451 abstraction-relation node, including every recursive
`name`/`rust_name` member mapping. The export carries the same FSL type or
declaration identity and value-view terms without reinterpretation. Kani,
Verus and concrete execution read this one export for both input construction
and output decoding; none infers a view from Rust type spelling or maintains
a second Rust-to-FSL mapping. An export that omits, changes or disagrees with
the checked `ValueView` refuses before use as `invalid_model_binding`/
`unpreserved-model-meaning`. This export defines semantic meaning only; it
does not assert that any consumer has a lowering for that meaning.

## Library resolution contract

A library is identified by its library identity, the `name` of its
CheckedPackage V2. Resolution selects one library per identity and produces a
closed acyclic lock graph. Diamond paths unify only when they reach
structurally equal packages (FR-322). Imports never inject
unqualified names implicitly.

## Import binding and export identity

The complete-unit import is `import "L" [as a];`. It names library identity
`L` and nothing else: it carries no version and no digest, and any other
token after the identity string, a `version` or `digest` token included, is
`refused { code: invalid_syntax, cause: unexpected-token }` at that token.
`L` is the FR-322 library identity: a non-empty string compared byte for
byte, with no segment structure. A supplied library is one library's
source, offered under its identity `L` alone, with no version string, and
optionally its own `refinement_internals` value (on a replay request, its `dependencies` entry's optional `refinement_internals`, absent meaning the empty list), the library's internal step
lists ([FR-375](../analysis/FR-375-declare-model-refinement.md)); the value
changes the library's refinement nodes, and a refusal
of it refuses the whole compilation. The
import selects the library supplied under `L`. The linker compiles it
through the same stages as the importing unit, resolving its own imports
against the same supplied libraries, and the CheckedPackage V2 that compile
yields, named `L`, is the library's selection in the importing package's lock
(the entry `{identity: L}`). At most one library is supplied per
identity; a second library supplied under an identity already supplied is
`refused { code: invalid_package, cause: conflicting-definition }` when the
dependency input is built, before any compile and whether or not the two
differ, naming both supplied libraries by their identity (a duplicate definition), and an import
whose identity no supplied library has is
`refused { code: missing_import, cause: missing-selection }` at the import's
identity string.
An export identity is (library identity, export node_id in that library's
graph). Imported declarations are named only as `a::Name`. The grammar makes
`as` optional: an import without `as` still selects and verifies the library,
but binds no qualifier and brings no name into scope. No import brings
unqualified names into scope, so a use of an imported name without its
qualifier, including every use of a name from an import without `as`, is
`refused { code: missing_declaration, cause: missing-name }`. When two imports
bind the same qualifier, each use is
`refused { code: ambiguous_declaration, cause: ambiguous-name }` and lists both
import paths.

`a::Name` resolves in two steps. First `a` resolves to exactly one package:
the library package whose import binds qualifier `a`, selected by its locked
identity. Then `Name` resolves only through that package's
FR-322 `declaration` members: `qualified_name` is the package-local declaration
path, and the export node is the single node of that package whose
`declaration.qualified_name` equals the path `Name` spells, compared segment by
segment and byte for byte, with no case folding, Unicode normalization, suffix
match or search in another package. This covers scalar, composite and bounded
types, functions, declared value constants, models, protocols, claims and every
nominal kind; builtin and anonymous nodes carry no declaration and are never
exports. No
node of the library carrying that name is
`refused { code: missing_declaration, cause: missing-name }`. A resolved
export is admitted in the importing package as FR-322's `dependency_reference`
rule states: as the callee of a call to a function no type node reachable from
whose signature carries a `declaration`. Any other use of a resolved export,
such as `a::R` for an exported record `R` or a call of a function returning
`R`, is `refused { code: ill_typed, cause: operator-ineligible }` at the use.
The linker never recovers an export from source occurrences, source-map regions, display text,
node order or a node's body; a library whose own graph carries a duplicated
name or a declaration that disagrees with its nominal qualified declaration is
already refused by the FR-322 reader and exports nothing.

Resolution takes the transitive import closure in declaration order. Every
import of identity `L` in one compile selects the one library supplied under
`L`, so its paths reach one package. When checked packages are linked,
two dependency paths reach library identity `L` through the selections their
packages' locks record, and they unify only when the packages supplied for
`L` are structurally equal. Any other combination is
`refused { code: invalid_package, cause: conflicting-definition }`, and the
refusal lists both dependency paths, including paths through the dependency
packages' own locks. Structurally unequal packages under one identity never unify. An import
cycle is `refused { code: invalid_package, cause: definition-cycle }`, whose
dependency-edge payload lists the cycle path. A dependency closure that holds
the importing package's own identity, directly or through a library, is such a
cycle: it is never a `conflicting-definition` of that identity, whether or not
the packages under it are structurally equal. FR-322 states where a reader of
checked packages locates it. The importing package lock records
only libraries the unit imports directly, one selection per identity in ascending
identity order. Its closure is derived from those entries and each admitted
dependency package's own lock; a transitive-only identity needs no entry in the
importer's lock. The producer emits exactly those direct imports in its
`dependency_selections`. A transitive-only identity listed by the importer
is not canonical producer output, even if the package it names matches the
derived closure. The reader does not infer which imports were direct from the lock.


## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-307-AC-1 | A dependency diamond whose paths reach one structurally equal package resolves one exact export identity and reproducible lock. | Test (TC-227) |
| FR-307-AC-2 | Conflicting definitions, import cycles or ambiguous unqualified names refuse with dependency paths. | Test (TC-227) |
| FR-307-AC-4 | An import binds the library supplied under its identity, recorded as the lock selection of that identity; a conflicting diamond or import cycle is `invalid_package` with its paths, and a duplicate qualifier is `ambiguous_declaration`; an import cycle uses cause `definition-cycle`, and a name from an import without `as` is `missing_declaration`. | Test (TC-227) |
| FR-307-AC-5 | Withdrawn: the content-hash identity (package id, node key, digest or stale comparison) this criterion tested is removed. | Withdrawn |
| FR-307-AC-6 | `import "test/geometry" as g;` binds to the library supplied under the identity `test/geometry` and no other, and the lock selection of `test/geometry` is that identity; an import carrying a `version` or `digest` token after its identity string is `invalid_syntax`/`unexpected-token` at that token; two libraries supplied under one identity, whether or not they differ, are a duplicate definition, `invalid_package`/`conflicting-definition`, before any compile, naming both by their identity; an import of an identity no library is supplied under is `missing_import`/`missing-selection` at its identity string; and with `test/geometry` exporting a record `R` and a function `f` over builtin types, `g::f(x)` is admitted and a use `g::R` is `ill_typed`/`operator-ineligible` at the use. | Test (TC-227) |
| FR-307-AC-7 | For a chain A imports B and B imports C, producing A emits exactly B in A's `dependency_selections`, while B emits exactly C in its own lock; A's derived closure includes B and C. An A lock that also lists C is not canonical producer output, although a reader does not enforce direct-only form from the lock alone. | Test |
| FR-307-AC-8 | For one checked abstraction-binding item, the FR-307 export exposes every FR-451 `ValueView` unchanged and associates it with its field, parameter or result. Kani, Verus and concrete execution consume that exported view for input construction and output decoding; an omitted or changed view refuses `invalid_model_binding`/`unpreserved-model-meaning`. No exported view is reconstructed from Rust spelling or held in a second mapping. | Test |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
