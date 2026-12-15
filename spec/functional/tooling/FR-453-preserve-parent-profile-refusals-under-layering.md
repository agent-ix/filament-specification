---
id: FR-453
title: "Preserve a parent profile's refusals under its child profile"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/AD-003
    type: references
  - target: ix://agent-ix/filament-specification/FR-001
    type: references
  - target: ix://agent-ix/filament-specification/FR-301
    type: references
  - target: ix://agent-ix/filament-specification/FR-452
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-345
    type: references
---

# FR-453: Preserve a parent profile's refusals under its child profile

## Description

When a refinement test gate compares the parent and child side of an
AD-003 profile-layering case whose parent side refuses the unit with a typed
refusal and whose child side admits it or prohibits its form, the gate SHALL
report a regression naming the case and its edge.

When a parent layer admits its edge's distinguishing unit, the gate SHALL
report a regression naming the edge.

When a layer's witness unit is refused by the layer, or its witness item,
requested once from each candidate backend, settles `supported` under none
of them, the gate SHALL report a regression naming the layer.

## Inputs

A corpus of layering cases. A case names one layering edge and two source
units, the parent unit and the child unit, that are byte-equal except for
the identity string of one `profile` declaration. Each edge also has one
distinguishing unit and each layer one witness unit.

## Outputs

One case result per case, one result per edge for its distinguishing unit,
one result per layer for its witness unit, and one typed verdict for the run,
as
[FR-452](FR-452-preserve-admission-across-specification-revisions.md)
reports them. A command that reports the verdict uses FR-301's exit code;
the library returns typed result data and has no process exit status.

## Behavior

### Layering edges

Each row of the [header-selectable layers table](../../../proposals/filament-v1/definitions/README.md#header-selectable-layers) is a layer a `profile` declaration selects by naming its identity (FR-001).
The row carries the layer's identity, the layers it `requires`, its
`admitted_forms` definition, what it `admits` and its `witness_request`
(an FR-290 kind and an FR-331 extent classification). A layering edge is one AD-003 `requires` edge between two of those
layers. The gate covers exactly these six edges:

| Edge | Parent | Child |
| --- | --- | --- |
| E1 | `filament.state.core/v1` | `filament.state.queries/v1` |
| E2 | `filament.state.queries/v1` | `filament.state.graph/v1` |
| E3 | `filament.state.core/v1` | `filament.value.complete/v1` |
| E4 | `filament.state.graph/v1` | `filament.model.complete/v1` |
| E5 | `filament.value.complete/v1` | `filament.model.complete/v1` |
| E6 | `filament.model.complete/v1` | `filament.temporal.complete/v1` |

AD-003 forbids a child from weakening an inherited rule, so a unit the parent
refuses with a typed refusal stays refused under the child.

### One unit under both sides

- The parent unit has one `profile` declaration naming the parent layer, and
  the child unit names the child layer in the same declaration under the same
  alias, so every declaration's `using` names the same alias on both sides.
- A case whose two units differ in any byte outside that identity string is
  a tool failure naming the case.
- Each side's selected definitions follow FR-001: its layer and the layer's
  `requires` closure, plus the definitions the complete-value package selection gives for those layers, counting the layers an infinite-trace profile requires for a refinement's rows (FR-001).
- A case naming a pair of layers that is not one of E1 to E6 is a tool
  failure naming the case.
- Each side compiles in the running build. No outcome is recorded or
  written by hand; both sides are compiled.

### Comparison

For each case, with parent result `R` and child result `C`, the first
matching rule gives the case result:

The outcomes `prohibited` and `unsupported` use FR-452's classifications. A
side's compile refusal is `prohibited` only if every cause is
`unsupported_construct` with a profile-caused `declaration-form` or
`expression-form` cause naming that side's selected layer. A cause
`not-yet-implemented` or `unsupported_projection` makes the refusal
`unsupported` after FR-452's higher-priority tool-failure, typed-refusal and
incomplete-limit classifications, even when another cause is profile-caused.

1. either side is a tool failure: tool failure;
2. `R` is a typed refusal and `C` is a typed refusal: holds, reporting both
   sides' codes;
3. `R` is a typed refusal and `C` is admitted or prohibited: regression,
   naming the case, the edge and `R`'s codes;
4. `R` is a typed refusal and `C` is unsupported or incomplete: unresolved;
5. `R` is incomplete: unresolved;
6. `R` is unsupported: unresolved, because the gate cannot determine whether
   the parent admits or refuses the unit;
7. otherwise: not applicable.

A parent prohibits a form only when every cause of its compile refusal meets
FR-452's `prohibited` definition. Causes `not-yet-implemented` and
`unsupported_projection` are implementation gaps, never prohibitions, even
when another cause is profile-caused; FR-452's higher-priority tool-failure,
typed-refusal and incomplete-limit classifications still apply. A profile
prohibition gives not applicable because a child may add forms its parent
prohibits (AD-003). A parent implementation gap classified `unsupported` is
unresolved, as is a child implementation gap classified `unsupported` after
a typed parent refusal; in either case the gate cannot establish that the
child preserves the parent's refusals.
Verdict and evidence status are FR-452's; a reporting command uses its
FR-301 exit code.

### Each layer is a subset users pick

A layer is a real user subset when a user who selects it gets a smaller
language that registered backends serve. The gate checks
this against the running build in two parts:

- **Witness.** Each layer has a witness unit that uses the forms its
  `admits` statement names, for example a bounded-scalar invariant for
  state core. The witness selects only that layer and holds one clause, the
  witness item. Its required FR-290 kind and extent classification are the
  layer's `witness_request`: `operation-contract`, `bounded` for state
  core, state queries, state graph, complete model and complete temporal, whose
  witnesses are operation and invariant clauses; `value-validity`, `bounded` for complete
  value, whose witness is a Boolean clause over values. The gate compiles
  the witness, takes the registry's FR-290 candidate set for that kind,
  and submits the item in one FR-331 request per candidate, each naming
  that candidate's backend, so `negotiate_*` settles each through that
  backend's negotiation arm (FR-331-AC-4). The layer result is holds when
  the layer admits the witness and at least one candidate settles the item
  `supported`: some registered backend accepts the subset. Otherwise it is
  regression naming the layer and either the refusing stage or every
  candidate's backend identity and disposition; an empty candidate set is
  named as such.
- **Proper subset.** Each edge has a distinguishing unit that uses one form
  its child adds over its parent. The edge result is holds when the parent
  prohibits that form with `unsupported_construct` naming the parent layer
  and the child admits the unit, and regression naming the edge otherwise. A
  parent that admits its child's distinguishing unit adds nothing a user
  would select it for.

The distinguishing form of each edge is the one the child's definition file
adds: a named predicate or query for E1; a reference or `reaches` for E2;
whole-record equality or a `record` declaration for E3; conformance or
dispatch over a supertype for E4; object navigation for E5; a `time` member of a state model for E6.

filament-spec-language FR-345 implements this gate.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-453-AC-1 | On each of E1 to E6, a case whose unit the parent layer refuses with a typed refusal and the child layer admits is a regression naming the case, the edge and the parent's codes; verdict violation, exit 10. | Test (TC-414) |
| FR-453-AC-2 | On each of E1 to E6, a case both layers refuse holds and reports both codes, and a profile prohibition (`unsupported_construct` for which every cause is a profile-caused `declaration-form` or `expression-form` naming the parent layer), then the child admits, is `prohibited` and not applicable. After tool-failure, typed-refusal and incomplete-limit precedence, a `not-yet-implemented` or `unsupported_projection` cause makes the result `unsupported`, never `prohibited`, even when another cause is profile-caused. | Test (TC-414) |
| FR-453-AC-3 | A case whose two units differ outside the identity string of their `profile` declaration is a tool failure, verdict tool failure, exit 30. | Test (TC-414) |
| FR-453-AC-4 | A case naming a pair of layers that is not one of E1 to E6, such as state core and complete model, is a tool failure naming the case. | Test (TC-414) |
| FR-453-AC-5 | Each of the six layers, selected alone by a `profile` declaration, admits its witness unit, and its witness item, requested with the layer's `witness_request` kind and extent once from each candidate backend by name, settles `supported` under at least one candidate; with two candidates of which one supports and one does not, the layer holds. A layer that refuses its witness, or whose item settles `supported` under no candidate, gives a regression naming the layer and the stage, or each candidate's backend identity and disposition. | Test (TC-414) |
| FR-453-AC-6 | On each of E1 to E6, the parent prohibits the edge's distinguishing unit with `unsupported_construct` caused by a profile `declaration-form` or `expression-form` naming the parent layer and the child admits it; a parent that admits it gives a regression naming the edge, verdict violation, exit 10. | Test (TC-414) |
| FR-453-AC-7 | On E6, the distinguishing unit, a state model whose source writes `time M dense unit ms;`, is prohibited by `filament.model.complete/v1` with `unsupported_construct`/`declaration-form` caused by its profile, naming `filament.model.complete/v1` and the required layer `filament.temporal.complete/v1`, and is admitted under `filament.temporal.complete/v1`; E6's case over a unit both layers refuse holds, and E6's case over a unit that a fault makes the child admit gives a regression naming E6. | Test (TC-414) |
| FR-453-AC-8 | `filament.temporal.complete/v1`, selected alone by a `profile` declaration, admits its witness unit, a state model with `time M dense unit ms;`, a clock field, a reset, a guard `x >= 1 ms`, a time invariant and one `invariant` clause, and the invariant clause, requested with `operation-contract` and `bounded` from each candidate backend by name, settles `supported` under at least one candidate; an empty candidate set, or a set in which every candidate settles it `unsupported`, gives a regression naming `filament.temporal.complete/v1` and the empty set or each candidate's identity and disposition. | Test (TC-414) |
| FR-453-AC-9 | A typed-refused parent with a child compile refusal for which every cause is `unsupported_construct` with a profile-caused `declaration-form` or `expression-form` naming the child layer is a regression; a child implementation gap classified `unsupported` by FR-452 after a typed-refused parent is unresolved; and a parent implementation gap classified `unsupported` by FR-452 is unresolved with verdict unsupported and exit 21. A profile-prohibiting parent is not applicable. | Test (TC-414) |

## Dependencies

- [AD-003](../../assurance/AD-003-native-filament-language-charter.md) owns the
  profile hierarchy, its `requires` edges and the non-weakening rule.
- [FR-001](../foundation/FR-001-select-native-profile.md) owns profile
  selection by `profile` declaration.
- The [header-selectable layers table](../../../proposals/filament-v1/definitions/README.md#header-selectable-layers) owns each layer's `requires` edges, admitted-form set and accepting
  targets.
- [FR-452](FR-452-preserve-admission-across-specification-revisions.md)
  owns the case results, verdict and exit code.
- [FR-301](FR-301-expose-complete-cli.md) owns the severity order and exit
  codes.

## References

- Capability row V1-TOOL-012.
- filament-spec-language ADR-017 §2 RF-3, §6 Q-5; FR-345.
- Specification tickets STD-119 (owner ruling, option A), STD-117.

## Status

Proposed.
