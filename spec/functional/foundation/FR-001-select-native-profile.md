---
id: FR-001
title: "Select an explicit native language profile"
type: FR
relationships:
  - target: "ix://agent-ix/filament-specification/US-001"
    type: traces_to
  - target: "ix://agent-ix/filament-specification/FR-375"
    type: references
  - target: "ix://agent-ix/filament-specification/FR-090"
    type: references
  - target: "ix://agent-ix/filament-specification/FR-250"
    type: references
  - target: "ix://agent-ix/filament-specification/FR-322"
    type: depends_on
---
# FR-001: Select an explicit native language profile

## Description

When a source unit declares its language and profile, the conforming frontend shall select the exact admitted definition and record each selected profile's role.

## Inputs

UTF-8 source with language tag, edition and profile declarations.

## Outputs

Selected profile identities and roles, selected semantic-layer definitions, or a located unsupported-profile diagnostic.

## Behavior

The implementation target is `ix:native`, edition `1-draft`, the only edition
the standard defines; any other edition string, the retired `0-draft` included,
refuses `unknown_edition`/`unsupported-selection` at the edition string literal
([FR-500](../source-package/FR-500-select-the-edition-and-profiles-of-a-source-unit.md)).
The retired `state-finite/0-draft` profile and its `proposals/state-core`
definition and schema files remain as design record only. A unit may declare
no `profile`; it then selects no layer (FR-500). Grammar admission remains
distinct from successful typing, execution and backend support.

FS01 accepts `Filament` as the product/language name, `native Filament` as its
descriptive source-language name and `ix:native` as its stable machine identity.
It also accepts the composed `1-draft` profile hierarchy recorded by
[AD-003](../../assurance/AD-003-native-filament-language-charter.md). When a
frontend recognizes that hierarchy, the frontend shall select semantic profiles
by exact identity without treating recognition as compiler or backend support.

When a source unit selects the exact source-profile identity
`filament.assurance.certified/v1`, the frontend shall recognize it with
selection role `assurance_profile`.
This policy profile selects no semantic layer, admits no additional source
form, and does not change the definitions selected for the unit. The checked-
package lock retains the exact role and definition identity in
`profile_selections` ([FR-322](../objects/interfaces/FR-322-checked-package-artifact.md)).
FR-520, FR-820 and FR-824 apply the request default when an analysis or run
uses that package, including when the request uses a previously checked
package.

This runtime assurance profile is distinct from Quoin's review-policy
`AssuranceProfile` (Quoin [FR-095](ix://agent-ix/quoin/FR-095)) and change
assurance verification receipt (Quoin [FR-065](ix://agent-ix/quoin/FR-065)).
It records neither review operations nor change-assurance evidence; it selects
only the default proof-certification policy.

When a source unit selects the exact identity
`filament.composition.guarantee-powerset/v1`, the frontend shall recognize it
with selection role `composition_profile`. This is a versioned composition
capability, not a semantic layer: it adds no source forms and is recorded in
the checked-package lock. A composition may bind it by its `using` alias as
FR-491 states; only that exact selected definition authorizes the fixed-point
rule, and its checked-package body repeats the exact definition reference for
the reader to join with the lock (FR-322).

The earlier `state-finite/1-draft` replacement proposal is superseded as an
adoption candidate. Its bounded admission constraints are carried into the
composed state definitions and [FR-019](FR-019-admit-native-source-profile.md),
but its identity is neither enabled nor aliased to a historical or composed
profile. When a selected definition is unavailable, the frontend shall refuse
at the selected source location without falling back to another definition.

### Header-selectable layers

Every AD-003 state, value, model and timed-model layer is header-selectable:
`filament.state.core/v1`, `filament.state.queries/v1`, `filament.state.graph/v1`,
`filament.value.complete/v1`, `filament.model.complete/v1` and
`filament.temporal.complete/v1`. The [header-selectable layers table](../../../proposals/filament-v1/definitions/README.md#header-selectable-layers) gives each layer's identity, the layers it requires, its admitted-form
definition and the FR-290 kind and extent its witness requests.

- When a `profile` declaration names a layer's identity, the frontend shall
  select that layer and every layer its `requires` closure names, and no
  layer that requires it.
- When the unit's selected layers include `filament.value.complete/v1`, counting the layers a governing infinite-trace profile requires for a refinement's rows (below), the frontend shall select the definitions the [package selection](../../../proposals/filament-v1/definitions/value-complete.md#package-selection) selects for the unit; otherwise it shall select exactly the `edition`.
- A `profile` declaration naming one of the three integer-division law
  definitions selects that law, not a layer
  ([FR-570](../expressions/FR-570-select-the-integer-division-law-from-a-unit-header.md)).
- When a declaration's `using` names that profile's alias, the frontend
  shall admit the declaration under exactly the selected layer's
  admitted-form set, which includes the sets of the layers it requires.
- When a refinement declaration's `using` names the infinite-trace profile
  alias, the frontend shall admit its row expressions under exactly
  `filament.value.complete/v1`, `filament.model.complete/v1` and their `requires`
  closure, which that profile requires when it governs a refinement. Those
  layers count toward the unit's selected layers for the package selection: the unit then receives the `always` roles and, for
  a row using `div` or `rem`, the `integer_div_rem` trigger and its exactly-one
  integer-division law, so the package identity names the definitions the rows
  run under. A row expression form outside that set is refused as the
  expression-form bullet below states.
- If such a declaration uses a declaration form outside that set, then the
  frontend shall refuse it with `unsupported_construct`, cause
  `declaration-form`, at the declaration, naming the selected layer.
- If such a declaration uses an expression form outside that set, then the
  frontend shall refuse it with `unsupported_construct`, cause
  `expression-form`, at the expression, naming the selected layer.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-001-AC-1 | A unit selecting the admitted initial definition receives that exact definition identity. | Test (TC-005) |
| FR-001-AC-2 | A unit selecting an unknown profile receives unknown_profile. | Test |
| FR-001-AC-4 | An unavailable selected profile receives a located refusal; selecting it cannot execute under another profile or reuse that profile's semantic subject. | Test (TC-005) |
| FR-001-AC-5 | For each of the six layers, a unit whose `profile` declaration names the layer and whose declarations use only that layer's forms is admitted, and its selected definitions are the layer and its `requires` closure and no layer that requires it; a state-layer unit selects the `edition` row and no other qualification row, and a complete-value, complete-model or complete-temporal unit selects the rows the package selections of the complete-value, complete-model and complete-temporal roots select. | Test (TC-005) |
| FR-001-AC-6 | A unit selecting `filament.state.core/v1` that declares a named predicate refuses `unsupported_construct`/`declaration-form` at the declaration, and one that calls `filter` refuses `unsupported_construct`/`expression-form` at the call, each naming `filament.state.core/v1`; both units selecting `filament.state.queries/v1` are admitted. | Test (TC-005) |
| FR-001-AC-8 | A unit whose `profile` declaration names `filament.temporal.complete/v1` and whose declarations use a `time` member, a `Clock` field and an atomic clock constraint is admitted, and its selected definitions are the layer, `filament.model.complete/v1`, `filament.state.graph/v1`, `filament.state.queries/v1`, `filament.value.complete/v1`, `filament.state.core/v1` and no layer that requires the layer, with the definitions the package selections of the complete-value, complete-model and complete-temporal roots select. The same unit with a `profile` declaration naming `filament.model.complete/v1` refuses the `time` member `unsupported_construct`/`declaration-form` at the declaration, naming `filament.model.complete/v1` and the required layer `filament.temporal.complete/v1`. | Test (TC-005) |
| FR-001-AC-9 | A unit selecting `filament.assurance.certified/v1` is admitted with the same source forms as the unit with no profile; it selects no semantic layer, and its checked-package lock contains exactly one `assurance_profile` selection for `{authority: "agent-ix", identity: "filament.assurance.certified/v1"}`. | Test (TC-005) |
| FR-001-AC-10 | A unit selecting `filament.composition.guarantee-powerset/v1` selects exactly one `composition_profile` lock entry for that definition, adds no source forms or semantic layer, and a composition `using` its alias binds the same identity in its checked-package body. | Test (TC-985) |
| FR-001-AC-7 | A refinement governed by the infinite-trace profile admits a `mod` row and an `a div b` row in a unit whose own declarations select no layer; the unit's package selection then holds the `always` roles and exactly one integer-division law (`selection_trigger_unsatisfied` when no law is selected), and its `definition_selections` name the floor law when the unit's `integer_division_profile` selects floor and the Euclidean law when it selects Euclidean; a Boolean field row `ready = protocol Fill` naming a protocol declared in the unit refuses `unsupported_construct`/`expression-form` at the `protocol` token, naming `filament.protocol.complete/v1`, the layer that admits the form and that the rows' layer set lacks. | Test (TC-310) |

## Dependencies

- [US-001](../../usecase/US-001-understand-native-meaning.md) supplies the user need.
- [Detailed contract or implementation evidence](../../../proposals/state-core/profile.md) supplies the scoped context.
- [Native-source amendment](../../../proposals/native-source-1-draft/README.md) preserves the superseded candidate and its carried-forward constraints.
- [AD-003](../../assurance/AD-003-native-filament-language-charter.md) fixes the language name, profile hierarchy and support-stage boundaries.
- The [header-selectable layers table](../../../proposals/filament-v1/definitions/README.md#header-selectable-layers) lists the layers.
- The [complete temporal definition](../../../proposals/filament-v1/definitions/temporal-complete.md) owns `filament.temporal.complete/v1`.
- [FR-322](../objects/interfaces/FR-322-checked-package-artifact.md) preserves exact source-profile selections in the checked-package lock. [FR-520](../tooling/FR-520-carry-analyze-requests-and-results-as-documents.md) consumes that selection when applying the default to package-backed analysis requests.
- [FR-375](../analysis/FR-375-declare-model-refinement.md) admits refinement
  declarations; their rows are admitted under the layers the governing
  infinite-trace profile requires (FR-090, FR-250), and those layers count for the package selection.

## Status

Accepted FS01 selection and evolution requirement. The released historical
profile implements a bounded subset; each composed semantic profile and backend
retains its independently tracked implementation and qualification status.
