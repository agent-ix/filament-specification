---
id: FR-271
title: "Diagnostic code vocabulary"
type: FR
object: enumeration
relationships:
  - target: ix://agent-ix/filament-specification/FR-047
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-003
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-008
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-009
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-062
    type: references
---
# FR-271: Diagnostic code vocabulary

## Description

When a producer reports a failure, the reader SHALL match its machine-readable code as an exact catalogued spelling rather than as a normalized alias or an English message match.

The members below are the code families named by the **proposed** native
diagnostic interpretation
([native diagnostics catalog](../../../proposals/filament-v1/definitions/native-diagnostics.md)),
which is "**Proposed, not adopted or implemented.**" They are extracted, not
adopted. Each member's closed cause-variant set is typed by
[FR-272](FR-272-typed-diagnostic-cause.md). Spellings are exact: "Hyphenated and
underscored spellings stay exact; they are not normalized aliases" (proposed
catalog).

## Values

| Value | Description |
| --- | --- |
| `invalid_syntax` | Ungrammatical source. "An ungrammatical index/slice is not a recognized profile extension." |
| `unsupported_construct` | A recognized form prohibited by the exact selected profile, or a recognized form that a normative rule of a producer-facing artifact excludes (the checked package's "Forms the package excludes", FR-322-AC-267; cause `expression-form`, the detail names the construct and the rule), or (cause `not-yet-implemented`) a valid complete-V1 source form or declaration input that the producer's support set does not build; the source is not wrong, which FR-452 classes as an implementation gap. A source form or declaration input is refused this way; `unimplemented_capability` is for a valid complete-V1 meaning that is not a source form or declaration input (a capability of the selected producer). "Presence in unreachable syntax does not erase the refusal." |
| `unknown_language` | An unrecognized or wrongly-roled language selection. |
| `unknown_edition` | An unrecognized or wrongly-roled edition selection. |
| `unknown_profile` | An unrecognized or wrongly-roled profile selection. "A known package/diagnostic interpretation used as a clause profile" is a wrong selection role. |
| `unknown_wire` | An unsupported selected payload wire, "even if its outer reference envelope is well formed". |
| `unknown_required_feature` | A required feature that is unknown or unsupported in the selected consumer/profile scope. "A recognized name is not implementation support." |
| `missing_import` | A requested typed dependency that is not present in the owning scope. |
| `missing_declaration` | A requested name that is not present in the owning scope. |
| `ambiguous_declaration` | A visible name or clause resolving to distinct conflicting declarations or authorities, including two checked-package nodes declaring the same qualified name. |
| `invalid_package` | A malformed, incomplete, conflicting (two unequal checked packages or documents for one identity) or cyclic package definition, including feature-set mismatch, or a checked-package application whose operation identity, operator class, required law, lock-selected law, mode, member or type-pinned mode is unknown or inconsistent or a checked-package declaration that disagrees with its nominal qualified declaration. |
| `invalid_model_binding` | A model binding with a wrong role, selection, export or context, a conflicting binding, unpreserved model meaning, or a specialization cycle, redefinition-target mismatch, derivation conflict, malformed domain package declaration or port-direction violation. "Missing versus explicit null may not be collapsed into a generic absent value." |
| `ill_typed` | A type, unit, operator-eligibility, literal-ambiguity or non-Boolean-root typing failure, a parameter or result variance, multiplicity-narrowing, effect-escape or subsetting-type conformance failure, or an identity-observing form over a `symmetric` population (FR-381). |
| `undefined_expression` | Definedness not proved for a potentially evaluated operation, or a redefinition refinement not constructed or proved. "Failure to prove definedness is not logical violation." |
| `wrong_snapshot` | A wrong or forbidden observation, invocation, anchor or pre-read. |
| `invalid_runtime_input` | Malformed, incomplete, conflicting or wrongly-mapped runtime input. "A missing observation under a valid mapping is a different code." |
| `unavailable_observation` | A required artifact, valuation or scope premise that is not available. Named by FR-008-AC-4: "Missing sequence data receives unavailable_observation." |
| `incomplete_population` | A population whose membership is not established. "Unknown membership is not an empty or complete population." |
| `dangling_reference` | A reference absent from a population admitted as complete. "Without that complete population, use the incomplete-population outcome instead." |
| `population_delta_mismatch` | A declared delta disagreeing with the observed pre/post change. |
| `frame_violation` | A change to an object, field or State root not permitted by the declared frame. |
| `resource_exhausted` | A work item that could not proceed under the effective limit and accounting contract. "A maximum fixed by the language is not a caller work budget." |
| `cancelled` | A work item stopped by a caller cancellation source. |
| `unsupported_projection` | A requested capability kind with an empty candidate set (no registrant advertises it, or the named backend does not), an obligation form the one candidate's negotiation arm does not discharge, or an unbounded extent on a bounded-only advertisement with no finite bound or a routed backend whose tool is unavailable. "It cannot reclassify a valid source as malformed." |
| `projection_binding` | An upstream refusal carried with its originating structured IR/mapping cause. |
| `invalid_projection_correspondence` | A loss of correspondence between exact source and derived identities. |
| extraction_requires_run | Wire spelling `extraction-requires-run`. An extraction refused because of the requested command mode. |
| extraction_package_conflict | Wire spelling `extraction-package-conflict`. An extraction refused because of conflicting compilation inputs. |
| extraction_clause_count | Wire spelling `extraction-clause-count`. An extraction refused on binding cardinality. These three extraction refusals "cannot share only an English distinction". |
| `runtime_invariant` | A named established evaluator or input invariant broken. "It is a failed evaluation, not a false predicate." |
| `io_error` | An explicitly authorized tool or adapter I/O operation failed; evaluators never emit it for a semantic value. |
| `malformed_command` | A CLI command or option set failed structural validation. |
| `invalid_identifier` | A typed identity failed validation. |
| `output_serialization` | A validated result could not be encoded under the selected output wire contract. |
| output_failure | Wire spelling `output-failure`, exact as written. An admitted request whose result was produced and whose named output could not be written: an export's target file (a missing parent directory, a denied permission, a full device; FR-817) or a replay results row that fails to encode (FSL FR-862). Category internal-failure, exit `30`. It differs from `output_serialization`, which refuses a result the selected output wire contract cannot encode, and from an existing file at the output path, which is an admission refusal. |
| `invalid_render_context` | A render request selected an output form unsupported by its typed view; cause `unsupported-render-form`, payload `view` and `form`, category refusal, exit `20`. |
| `invalid_view_request` | A `view-request/1` document (FR-304) that names an unknown view kind, a subject that names no node of the package, or a non-positive `bound`; causes `unknown-view-kind`, `unknown-view-subject` and `invalid-bound`, category refusal, exit `20`. |
| `invalid_evidence_attachment` | An `evidence-attachment/1` document (FR-310) with an edge endpoint that equals no node, an endpoint pairing the relation table does not admit, a repeated node or an unknown relation; causes `unknown-identity`, `kind-mismatch`, `duplicate-identity` and `unsupported-relation`, category refusal, exit `20`. |
| `invalid_counterexample_lineage` | A `counterexample-lineage/1` document (FR-312) with an unresolved parent, a domain-invalid transformed revision or a revision whose scoped failure differs from its parent's; causes `unknown-parent`, `domain-invalid` and `verdict-changed`, category refusal, exit `20`. |
| `invalid_source_identity` | A required source label (authority or identity) is empty or only whitespace, or the source path is empty. Its causes are `blank-label` and `empty-path`. |
| `invalid_source_map` | A source map was non-monotone, out of bounds or split a UTF-8 scalar. |
| `cardinality_out_of_bound` | A constructed, converted or supplied collection whose occurrence or member count lies outside its type's inclusive cardinality bound (FR-144). |
| `foreign_reference` | A supplied identity belongs to a different authority, universe, model or subject domain than the position requires. Its causes are `foreign-universe`, `foreign-model-selection` and `foreign-type`. |
| `ambiguous_dispatch` | A dispatched operation call for which some closed subtype of the receiver's static type has no applicable method or several undominated methods. No source or registration order resolves it. |
| `unimplemented_capability` | Valid complete-V1 meaning that is not a source form or declaration input is not implemented by the selected producer; distinct from prohibited source, unsupported backend projection and `unsupported_construct`/`not-yet-implemented`. |
| `environment_refused` | A built execution backend that translates the entry cannot run it because the host denies a resource the backend needs (cause `environment-refused`, resource `executable-memory`); payload `backend` and `resource`, the `resource` set having `executable-memory` as its only member; the backend and the entry are valid, so it is not `unimplemented_capability`, and no caller budget governs the resource, so it is not `resource_exhausted`; it is not an internal error. Category unsupported. |
| `parity_failure` | Two implementations required to agree produced different typed verdicts or values for the same subject/input. |
| `invalid_capability` | A requested or advertised capability selection that names no FR-290 kind, an unknown kind or mode, a known kind that does not apply to its claim's declaration family, an unsupported vocabulary identity, a duplicate registered backend, no extent classification, an unregistered or arm-less backend, candidates inconsistent with the manifest or named backend, or several candidate backends with none named. |
| `duplicate_selection` | A second domain-package model selection of an already-selected identity. A package selects at most one version of a domain-package identity. |
| `conflicting_declaration` | Two declarations at the S3 compile or link that must be unique resolving to one identity: two `operation-body` declarations resolving to one operation identity (FR-151), or two tasks with one name. Dimensions of one name in different packages, or in a package and the unit of compilation, are distinct dimensions and refuse nothing (FR-142 "Namespaces"). |
| `stage_limit_exceeded` | A compiler stage S1-S4, E4 emission, request output retention, the I2 reader, the FR-330 ContractPackage reader, a family `check`, `replay` or `route` reached one of its own stage limits. Its limits are caller-configured FR-461 settings carried by the stage limits (FR-323) (the FR-330 ContractPackage reader's are the members of its own limits argument, FR-330), not the work-budget meter of `resource_exhausted`; the two are distinct. |
| `invalid_model_transition` | A caller-supplied model-transition identity refused by its original native constructor or identity encoder: a noncanonical operation/receiver/argument document, an explicitly null receiver, or structural terms with no RFC 8785 encoding. Category refusal, never an inferred invariant fault. FR-272 preserves its closed native cause and actual transition site. |
| `noncanonical_wire` | A JSON wire document that its RFC 8785 encoding does not carry as written: a number whose exact value that encoding loses, with cause `inexact-integer` or `inexact-number` at its `document_pointer`, or, for a reader that requires canonical bytes as the checked-package V2 reader does (FR-322), any other bytes, as a refusal about the byte stream. |
| `unknown_contract_version` | A document whose contract version is not the exact version the reader admits; the document is not a package of that contract. |
| `malformed_wire` | A wire whose JSON syntax or closed structure the reader's schema refuses, including a nested shape outside its closed grammar. |
| `duplicate_member` | A JSON member name repeated in one object of the wire. |
| `unknown_member` | A member outside the closed member set of the object that holds it. |
| `unknown_required_capability` | A package that requires a capability the reader does not know. |
| `invalid_semantic_graph` | A semantic graph that breaks the reader's graph rules: a dependency, key, owner or term order the artifact refuses. |
| `unsupported_node_tag` | A node whose `node_tag` is outside the closed tag set (FSL ADR-013 O-14, QC-19). |
| `inexact_decimal` | Strict `exact` met a decimal rounding step: a nonzero digit would be discarded. |
| `inexact_conversion` | Strict `exact` met a rounding step of a carried-quantity conversion: the converted value is not on the target carrier's scale grid. |
| `decimal_out_of_domain` | A decimal result outside its target `Decimal[..]` domain. |
| `division_out_of_domain` | A `div` quotient or a `rem` remainder outside the bounded consumer's domain. Only the member the operator exposes is checked; the refused member is not exposed. |
| `modulo_out_of_domain` | A Euclidean `mod` remainder outside the bounded consumer's domain. |
| `text_length_out_of_domain` | A text value whose profile length is outside its declared `Text[..]` bounds. |
| `integer_out_of_domain` | An exact conversion or arithmetic result outside its target integer domain. |
| `rational_out_of_domain` | An exact rational arithmetic result, or the value of a conversion into a `Rational[..]` domain (FR-149 rational narrowing, FR-478 text conversion, FR-142 carried-quantity conversion into a `Rational[..]` carrier), outside its target `Rational[..]` domain; or an exact quantity conversion into a bounded quantity result whose converted magnitude is outside the inclusive unit bounds (FR-142, FR-322). |
| `ieee_not_exact` | Strict IEEE `exact` met an inexact, overflowing or tiny-and-inexact result. Only the would-be flags are reported. |
| `ieee_nan_payload_not_representable` | An explicit IEEE width conversion of a NaN whose payload does not fit below the target width's quiet bit. |
| `ieee_rational_out_of_domain` | An explicit IEEE-to-`Rational` conversion whose reduced rational is outside the target `Rational[..]` domain. |

## Identity and comparison

- **Identity kind** — *value*. A code is an exact string with no identity of its
  own; it is compared componentwise.
- **Key** — the code spelling itself, taken together with the catalog selection
  that resolves it ([FR-270](FR-270-diagnostic-catalog.md)), because
  FR-047-AC-2 requires that "every emitted machine code resolves to the selected
  catalog". Matching is exact and case-sensitive: hyphenated and
  underscored spellings "stay exact; they are not normalized aliases" (proposed
  catalog). Message text, locale and rendering never participate — FR-047-AC-1:
  "Changing/localizing human-readable messages leaves the same typed failure's
  stage, code and cause details unchanged"; FR-047: "Diagnostic
  formatting/localization cannot change classification".
- **Key order** — lexicographic over the spelling, for collection comparison
  only. It carries no causal meaning and expresses **no severity, precedence or
  preference ordering between codes**. The catalog forbids choosing a broader
  alternative: "A producer cannot choose a broader listed alternative to discard
  a distinction that it knows."
- **Causal order** — none. Where one diagnostic names an upstream diagnostic,
  that upstream diagnostic is a referenced identity, not an ordering: "Related
  declarations and upstream diagnostics retain their own exact source/catalog
  identities rather than being flattened into a string" (proposed catalog).
- **Absence** — a diagnostic with no resolvable code has an absent code and
  compares only to absence. It is never defaulted to a member and never recast:
  an unknown code "refuses interpretation of that diagnostic while retaining its
  original bytes and available provenance. It cannot be recast as a known
  failure, an empty diagnostic list or a successful assessment" (proposed
  catalog).

## Scope: producer-minted codes

This vocabulary is the **producer's**. Its members are the code families a
producer emits when it reports a failure about the source it is processing, and
[FR-047](../../functional/foundation/FR-047-emit-typed-located-causes.md)'s
catalogued-classification obligation is what they answer to.

A code a **consumer** mints for a refusal it raises about its own operations is
not a member of this table and is not governed by it. Such a code lives in that
consumer's own namespace, and this specification fixes no spelling convention for
it. A consumer code whose spelling equals a member spelling here is a different
code in a different namespace: it never resolves to a member of this table, and
matching is by selected catalog and exact spelling together, never by spelling
alone.

That is a scope boundary, not permission to collide. Because resolution is by
catalog and spelling together, a consumer reusing a published family's spelling
for a different meaning produces two codes that read alike and resolve
differently, which is exactly the hazard the catalog's "not normalized aliases"
rule guards against.

FR-283 now selects the separate projection-refusal catalog and its exact
kebab-case spellings. That resolves the cross-namespace question without
settling unselected native literals or treating spelling as a global convention.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-271-AC-1 | Each member's value equals the exact spelling named by the proposed catalog, and an underscored spelling does not match a hyphenated one. | Inspection |
| FR-271-AC-2 | A code that does not resolve in the selected catalog compares to absence and is not mapped onto a member by substring or message match. | Analysis |
| FR-271-AC-3 | The key order over code spellings is not cited as a severity or precedence ordering. | Analysis |
| FR-271-AC-4 | Localizing the message accompanying a diagnostic leaves its code unchanged. | Analysis |
| FR-271-AC-5 | A code minted by a consumer for its own refusal does not resolve to a member of this table, even when its spelling equals a member spelling. | Analysis |
| FR-271-AC-6 | The values table has exactly one row for each of `invalid_source_identity` and the eleven evaluator value-refusal codes: `inexact_decimal`, `inexact_conversion`, `decimal_out_of_domain`, `division_out_of_domain`, `modulo_out_of_domain`, `text_length_out_of_domain`, `integer_out_of_domain`, `rational_out_of_domain`, `ieee_not_exact`, `ieee_nan_payload_not_representable` and `ieee_rational_out_of_domain`. | Test (TC-233) |
| FR-271-AC-7 | The values table has exactly one row for each of `unknown_contract_version`, `malformed_wire`, `duplicate_member`, `unknown_member`, `unknown_required_capability`, `invalid_semantic_graph` and `unsupported_node_tag`, the codes of the FR-322 reader vocabulary that no other row holds. | Test (TC-233) |
| FR-271-AC-8 | The values table has exactly one row for `output_failure`, whose wire spelling is `output-failure`, and FR-272 gives it the one cause `output-failure`; an export whose target file cannot be written reports that code and cause (FR-817-AC-15). | Inspection (TC-2047) |
| FR-271-AC-9 | The selected catalog classifies original model-transition `NotCanonicalJson`, `NullReceiver` and identity-encoding `IdentityRefusal::NonCanonical` as caller refusals in the `invalid_model_transition` family, distinct from wire canonicality, malformed input, resource denial and an invariant fault. FR-272 and the native-diagnostics catalog agree on exactly `noncanonical-text`, `null-receiver` and `noncanonical-identity` for that family. | Inspection |

## Resolved catalog namespaces

The catalog makes spelling load-bearing — "Hyphenated and underscored spellings
stay exact; they are not normalized aliases" — while requirements use two
conventions:

- **Bare snake_case literals.** FR-003-AC-2: "A span splitting a UTF-8 scalar
  receives invalid_source_map." FR-008-AC-4: "Missing sequence data receives
  unavailable_observation." FR-009-AC-3: "Coincident object labels from
  different universes receive foreign_reference."
- **Kebab-case projection literals.** FR-062 Outputs names six values and FR-283
  now places them in `filament.protocol.projection-refusal/v1-draft.1`. They are
  outside this native producer catalog and have no normalized aliases here.

The complete-V1 native producer catalog assigns `invalid_source_map`,
`foreign_reference` and `unavailable_observation` the exact snake-case members
listed above. FR-283 independently resolves its six-member projection namespace;
those kebab-case codes do not alias native members.

## Resolved retained code spellings

The former underscored `invalid_quire_context` is removed from this closed
catalog, with no alias or acceptance period. A current-catalog reader SHALL
refuse its interpretation while retaining the original diagnostic and
provenance, as for any unresolved code. This does not rename the native
hyphenated `invalid-quire-context` for a genuine Quire SemanticContext failure,
nor the Quire tool stages `quire-context` and `quire`.

The values table fixes the seven previously meaning-only spellings as
`io_error`, `malformed_command`, `invalid_identifier`, `output_serialization`,
`invalid_render_context`, `invalid_source_identity` and `invalid_source_map`.
It additionally fixes `unimplemented_capability` and `parity_failure` for the
complete-V1 lifecycle, `cardinality_out_of_bound` for FR-144 collection
construction and FR-145 conversion, `ambiguous_dispatch` for FR-151 link-time
dispatch selection, `invalid_capability` for FR-290 capability-kind admission
and candidate-set negotiation, `duplicate_selection` for a second selection of
an already-selected domain-package identity, `stage_limit_exceeded` for a stage
limit, `noncanonical_wire` for a JSON number that RFC 8785 cannot carry
exactly and for the FR-322 V2 reader's non-canonical bytes, and
`inexact_decimal`, `inexact_conversion`, `decimal_out_of_domain`,
`division_out_of_domain`, `modulo_out_of_domain`,
`text_length_out_of_domain`, `integer_out_of_domain`, `rational_out_of_domain`,
`ieee_not_exact`, `ieee_nan_payload_not_representable` and
`ieee_rational_out_of_domain`, one refusal code per evaluator value refusal.
FR-272 types every cause, including the causes of `foreign_reference` for
FR-153 and FR-204, the checked-package operation variants,
`declaration-nominal-mismatch` and `ambiguous-name`, `unproved-exhaustiveness`
for FR-146, the `unbounded-extent` and `tool-unavailable` causes of
`unsupported_projection`, the `stage_limit_exceeded` causes, the
`noncanonical_wire` causes, and the `invalid_source_identity` causes; `operator-ineligible` remains `ill_typed`. Matching remains catalog-qualified and exact.


## Dependencies

- [FR-047](../../functional/foundation/FR-047-emit-typed-located-causes.md) establishes the
  catalogued-classification obligation.
- [FR-003](../../functional/foundation/FR-003-bind-source-correspondence.md),
  [FR-008](../../functional/foundation/FR-008-preserve-sequence-semantics.md),
  [FR-009](../../functional/foundation/FR-009-preserve-object-identity.md) and
  [FR-062](../../functional/protocol/FR-062-project-results-to-portable-verification.md)
  supply the FR-spelled code literals recorded above.
- [Native diagnostics catalog](../../../proposals/filament-v1/definitions/native-diagnostics.md)
  is the proposed, non-adopted source of the members.
- [FR-200](FR-200-filament-assessment-domain.md) supplies the identity
  discipline.
- [FR-283](../protocol/FR-283-projection-refusal-code.md) defines the separate
  projection-refusal namespace.

## Status

Accepted complete-V1 diagnostic-code contract.
