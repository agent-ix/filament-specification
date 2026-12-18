---
id: FR-272
title: "Typed diagnostic cause"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/FR-047
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-271
    type: references
  - target: ix://agent-ix/filament-specification/FR-274
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-101
    type: references
---
# FR-272: Typed diagnostic cause

## Description

When a producer classifies a failure, the producer SHALL carry a closed discriminated cause variant with the payload its variant requires rather than a free-form string map or an English summary.

The proposed catalog states the rule directly: "The producer determines code and
cause from typed variants at the failing operation. A cause is a closed
discriminated value with the payload required by its selected variant, not a
free-form string map. Serialization emits its stable tag; formatting/
localization reads it and does not select it. Expected/actual values are typed
selections, kinds, domains or locations, not English summaries"
([native diagnostics catalog](../../../proposals/filament-v1/definitions/native-diagnostics.md),
"Common structured context"). FR-047 Behavior requires the same discrimination:
"Cause details distinguish materially different refusals sharing a broader
category, including missing versus conflicting definitions, wrong anchor versus
missing observation, unknown syntax versus prohibited recognized construct, and
unproved definedness versus runtime logical violation."

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| code_family | String | 1..1 | |
| variant_tag | String | 1..1 | |
| required_payload | String | 1..1 | |
| location | String | 0..1 | |
| referenced_identities | String | 0..* | |

## Where the fields come from

| Field | Source and note |
|---|---|
| `code_family` | [FR-271](FR-271-diagnostic-code-vocabulary.md). The code family whose closed variant set the cause is drawn from. |
| `variant_tag` | proposed catalog, "Required distinguishing causes". The selected variant, one of the closed set for that family. "Serialization emits its stable tag." |
| `required_payload` | proposed catalog, per-family row. The payload "required by its selected variant". Values are "typed selections, kinds, domains or locations, not English summaries". |
| `location` | [FR-274](FR-274-diagnostic-location-kind.md), FR-047-AC-4. "Original source/model/clause loci and identities remain attached where available." |
| `referenced_identities` | proposed catalog. "Related declarations and upstream diagnostics retain their own exact source/catalog identities rather than being flattened into a string." |

The variant sets are **closed and mandatory**: "These are mandatory refinements
when the named failure occurs. A producer cannot choose a broader listed
alternative to discard a distinction that it knows. The selected producer
interface may carry additional nonsemantic explanatory context, but that context
cannot replace a required cause field or variant" (proposed catalog).

## Closed cause variants by code family

Extracted verbatim in substance from the proposed catalog's "Required
distinguishing causes" table. It is proposed, not adopted.

| Code or code family | Closed variants | Required payload |
| --- | --- | --- |
| `invalid_syntax` | `unexpected-token`, `unexpected-end`, `invalid-token`, `invalid-escape`, `diagnostic-list-cut` | The actual token/source span when available and the expected syntactic category. `diagnostic-list-cut` is the last diagnostic of a parse that stopped reporting independent syntax errors at its diagnostic bound or at its parse work budget: it is located at the first unreported error when the diagnostic bound is reached, and at the token at which the budget ran out when the work budget is, and retains the bound and which setting was reached (the diagnostic bound or the work budget), the setting that raises it; the outcome stays a refusal, because the unit is already refused. |
| `unsupported_construct` | `declaration-form`, `expression-form`, `not-yet-implemented` | For the first two, the recognized form, owning declaration and the exact selected profile that prohibits it; a form that a normative rule of a producer-facing artifact excludes (FR-322-AC-267) retains the construct and that rule instead of a profile. For `expression-form` reported by a hybrid provider whose method does not decide the construct ([FR-193](../../functional/analysis/FR-193-analyze-continuous-hybrid-models.md) "Solver result on the wire"), `backend`, the provider whose class excludes it, takes the place of the profile beside the existing members, keyed `form` and `declaration`, with `mode`, `variable` for a flow, and `locus`, the construct's FR-331 `Locus`, since a provider's class and not a profile excludes it and the source is valid. For `not-yet-implemented` (a valid complete-V1 source form or declaration input that the producer's support set does not build; the source is not wrong), the unbuilt feature's name, its owning declaration and the exact selected profile. |
| `unknown_language`, `unknown_edition`, `unknown_profile` | `unsupported-selection`, `wrong-selection-role` | The supplied selection and required role. |
| `unknown_wire` | `unsupported-wire` | The actual selected wire and expected artifact role. |
| `unknown_required_feature` | `unknown-feature`, `unsupported-feature` | The feature and selected consumer/profile scope. |
| `missing_import`, `missing_declaration` | `missing-selection`, `missing-name` | The requested typed dependency/name, owning scope and referring locus; during model intake, the ModelSelection, or the referring IR node identity, absent node identity and the referring node's FCD `origin`. |
| `ambiguous_declaration` | `ambiguous-name`, `conflicting-authority` | The visible name/clause and the distinct conflicting declaration/authority selections and loci; a checked-package V2 `ambiguous-name` retains the duplicated `declaration.qualified_name` and both node ids in ascending node-id order; for two refinement nodes, which carry no `declaration`, it retains the duplicated `body.name` instead. A source identifier refused because it is in [FR-402](../interfaces/FR-402-hyperproperty-obligation-identity.md)'s reserved slot form has no second declaration: its `ambiguous-name` retains the identifier, its declaring source region as the locus, and the slot tag (`slot`, `op`, `rcv` or `arg`) the name decodes as. |
| `invalid_package` | `malformed-json`, `missing-member`, `duplicate-member`, `unknown-member`, `wrong-value-kind`, `invalid-value`, `stale-node-key`, `definition-cycle`, `conflicting-definition`, `incompatible-definition`, `feature-set-mismatch`, `unknown-operation`, `operation-class-mismatch`, `operation-law-missing`, `operation-law-mismatch`, `operation-law-unselected`, `operation-mode-mismatch`, `operation-member-mismatch`, `operation-mode-type-mismatch`, `declaration-nominal-mismatch`, `missing-timed-model`, `timed-node-reference`, `duplicate-clock-place`, `malformed-clock-place`, `clock-without-dense-time`, `missing-file`, `malformed-file`, `unknown-format`, `unjoined-row`, `native-witness`, `refused-file` | The actual field/index path or dependency edges/feature sets appropriate to that variant; `stale-node-key` identifies an identity-bearing owner-model edge that does not match its corresponding structural operand segment; `conflicting-definition` for a duplicate definition retains both unequal values (the two packages or documents supplied under one identity) at the second one; timed-model causes retain the root, failing timed node and exact member or dependency path; `clock-without-dense-time` on a checked-package V2 tick source retains the offending clock-place node and its `model` binding pointer; under `filament.model.complete/v1`, `definition-cycle` also covers a call-graph cycle through an FR-151 dispatch edge and retains its call edges; each of the eight operation variants retains the application node_id, the pre-order ordinal of the application in that node, the leaf path (empty for the operation itself) and the supplied operation identity and class, plus the expected class, required law role, supplied law and its role's catalogued definitions, unselected law, required mode kind and supplied mode, required member kind and supplied member, or supplied mode value and the values pinned by the operand and result types, respectively (for a clause application the role is its profile-selection role and the catalogued definitions are the lock profile selections of that role, and a `profile_operator` member mismatch also retains the operators the selected profile defines); `declaration-nominal-mismatch` retains the node_id, its `declaration.qualified_name` and its `node_id.path`; the six handoff-file causes (`missing-file`, `malformed-file`, `unknown-format`, `unjoined-row`, `native-witness`, `refused-file`) retain the handoff file they name and, for `unknown-format`, the foreign `format` string, for `unjoined-row` the first unjoined row, for `native-witness` the native code and structural locus, and for `refused-file` the equality-file refusal variant (FSL FR-850) |
| `invalid_model_binding` | `wrong-artifact-role`, `wrong-model-selection`, `wrong-export`, `wrong-context`, `conflicting-binding`, `unpreserved-model-meaning`, `specialization-cycle`, `redefinition-target`, `derivation-conflict`, `malformed-declaration`, `port-direction` | The required/actual declaration or contract, referring location and affected meaning; `wrong-export` for a systems-model kind adds required kind, actual kind (`none` for no kind) and both declaration keys; `specialization-cycle` the cycle's type declaration keys in path order; `redefinition-target` every redefining member's declaration key and the resolved targets; `derivation-conflict` both derivation paths; `malformed-declaration` the IR node identity and invalid member path; `port-direction` the connection's declaration key, its declared direction and both port directions; every model intake and model feature variant adds the IR node identity it names and that node's FCD `origin` verbatim (FR-154): a source origin's `sourceIdentity`, `path` and span as given, or a generated origin's `generatorIdentity`, `generatorVersion` and `inputIdentities` as given, with no span; a node whose `origin` is missing or malformed adds none. |
| `ill_typed` | `type-mismatch`, `unit-mismatch`, `operator-ineligible`, `ambiguous-literal`, `non-boolean-root`, `variance-parameter`, `variance-result`, `multiplicity-narrowing`, `effect-escape`, `subsetting-type`, `identity-observing-form`, `invalid-time-quantity` | The operator/input locus and expected/actual named type, unit or kind; `invalid-time-quantity` for a checked-package V2 timed source retains the source node and its `unit` binding pointer; `identity-observing-form` adds the breaking node's form and the `symmetric` population's declaration key (FR-381); each conformance variant adds the redefining and redefined effective member identities, the axis (and parameter index), the expected and actual effective type, typed multiplicity or effect entry, and every contributing declaration key in effective-identity order. |
| `undefined_expression` | `unproved-range`, `unproved-nonzero`, `unproved-presence`, `unproved-decrease`, `unproved-refinement`, `unproved-exhaustiveness` | The potentially evaluated operation, exact operand/read identity and applicable guard/anchor context; for `unproved-decrease`, the recursive component cycle, call edge and failed measure obligation; for `unproved-refinement`, the redefining field, the writing operation and the obligation `field-domain`, `field-presence` or `no-proof-form`; for `unproved-exhaustiveness`, the scrutinized union's declaration identity, the `case` expression's arm set and the failed obligation `duplicate-arm`, `unknown-member`, `arm-arity` or `missing-arm`. |
| `ambiguous_dispatch` | `multiple-undominated`, `no-applicable` | The called effective operation, the closed subtype for which selection fails, every candidate effective method identity and, for `multiple-undominated`, every dominance pair among the candidates. |
| `cardinality_out_of_bound` | `below-minimum`, `above-maximum` | The collection type, its inclusive bound, the formed count and the constructing or converting expression locus, or, for a supplied snapshot or input collection value, its actual input path. |
| `wrong_snapshot` | `wrong-observation`, `wrong-invocation`, `wrong-anchor`, `forbidden-pre-read` | Required and supplied observation/invocation/anchor selections, or the exact prohibited read. |
| `invalid_runtime_input` | `malformed-json`, `missing-member`, `duplicate-member`, `unknown-member`, `wrong-value-kind`, `invalid-value`, `wrong-role-mapping`, `conflicting-role-mapping`, `absent-key`, `abstract-instance`, `subsetting-violation`, `conflicting-identity` | The actual input path, owning required role and supplied mapping when relevant; `absent-key` adds the population binding, requested key and query locus; `abstract-instance` the member record and its abstract type's declaration key; `subsetting-violation` the subsetting field's declaration key, object and values outside the subsetted feature; `conflicting-identity` both member records; `duplicate-member` on a supplied `Set` or `OrderedSet` adds the input path of the earlier equal element; `invalid-value` on the decline of a claim or state-graph form by a digital-clock route (FR-416) adds `not_digitisable`, and no other cause carries it. |
| `unavailable_observation` | `missing-required-artifact`, `missing-required-valuation`, `incomplete-scope` | The required role/scope, selected input and exact missing premise. |
| `incomplete_population` | `missing-required-artifact`, `missing-required-valuation`, `incomplete-scope`, `unclosed-subtypes` | The required role/scope, selected input and exact missing premise; `unclosed-subtypes` adds the ModelSelection, the population declaration key, the queried type and every uncovered conforming type. |
| `foreign_reference` | `foreign-universe`, `foreign-model-selection`, `foreign-type` | The required and supplied object universe, ModelSelection key or effective type identity, respectively, and the operation locus. |
| `dangling_reference` | `absent-target-in-complete-population` | The reference identity, exact required universe and admitted completeness selection. |
| `population_delta_mismatch`, `frame_violation` | `delta-disagreement`, `unauthorized-change`, respectively | The invocation, pre/post selections, affected object/field or State root, and the declared delta/frame permission. |
| `resource_exhausted` | `insufficient-next-charge`, `allocation-failed`, `reservation-size-overflow`, `intake-limit-exceeded` or `input-bytes-exceeded`; for `insufficient-next-charge`, retain the assigning limits type's stage (`value-evaluation` for every `ScalarLimits` counter with accounting contract `filament.value.accounting/v2`, `model-normalization` for every `ModelNormalizationLimits` counter, `population-admission` for every `PopulationAdmissionLimits` counter), independent of the diagnostic's FR-273 producer stage, and the closed accounting stop descriptor: fixed identity, cause, event, consumed count, paid snapshot and cause-arm fields. Scalar counter settings are `accounting.<counter>`; `live_occurrences` uses `evaluation.live_occurrences`. `projection-retention`, `result-retention` and `live-occurrence` pair only with `projection_bytes`, `result_units` and `live_occurrences`. Allocation and size-overflow causes retain their existing typed native payloads; intake and output-byte ceilings retain their distinct existing size payloads. |
| `cancelled` | `caller-cancelled` | Retain the limits type's stage label (as for `resource_exhausted`) and a cancellation stop descriptor with fixed accounting identity, pending event, consumed count, unchanged paid snapshot and cancellation source. No counter, configured bound, setting, next charge or attempted amount is present. |
| `duplicate_selection` | `duplicate-identity` | The repeated domain-package `identity` and both the already-selected and newly-requested domain-package document. |
| `conflicting_declaration` | `duplicate-declaration` | `subject`: the repeated resolved declaration identity, whatever its declaration kind (the operation identity or `DeclarationKey` that two operation bodies resolve to after local aliases are resolved or the name two tasks share) and `related`: both declarations, each with its label span or, for a domain package declaration, its selection row and IR node identity, in source-unit order and then lock order. No partial package or dispatch table is produced. |
| `stage_limit_exceeded` | `input-bytes-exceeded`, `output-bytes-exceeded`, `logical-storage-exceeded`, `token-count-exceeded`, `node-count-exceeded`, `edge-count-exceeded`, `occurrence-count-exceeded`, `diagnostic-count-exceeded`, `work-budget-exceeded`, `rational-bits-exceeded` | `kind`: the exceeded limit's kind, as one exact cause-tag spelling of this row (for example `input-bytes-exceeded` or `node-count-exceeded`), `bound`: its configured bound, `actual`: the count the denied charge would have reached, `setting`: the limit's FR-461 setting name (for example `s3.nodes`), and the source location where it was reached, when known. No cause names a depth (FR-460). The request output owner reports `output-bytes-exceeded` for `emit.output_bytes`. E4 reports `logical-storage-exceeded` for `emit.use_location_storage` and `work-budget-exceeded` for `emit.use_location_work_units`. The I2 native join reports `logical-storage-exceeded` for `i2.native_join_storage`. S1's token ceiling carries `token-count-exceeded`. The S3 exact-value ceiling (the bit length of a written rational, decimal or quantity magnitude, and of a distribution total) carries `rational-bits-exceeded`, with `setting` `s3.rational_bits`. The I2 reader's edge, occurrence and source-map, and diagnostic-entry limits carry `edge-count-exceeded`, `occurrence-count-exceeded` and `diagnostic-count-exceeded`, respectively. The FR-330 ContractPackage reader reports a limit stop as `stage_limit_exceeded` at stage `package_read`, with the cause its incomplete `limit_kind` selects one-to-one: `bytes` carries `input-bytes-exceeded`, `nodes` `node-count-exceeded`, `edges` `edge-count-exceeded`, `occurrences` `occurrence-count-exceeded` and `work` `work-budget-exceeded`; its `limit` is the cause's `bound`, its `consumed` the `actual`, its `path` the location (FR-274), and `setting` is `CheckedPackageReadLimits.<limit_kind>`, the member name of the reader's limits argument and not an FR-461 dotted setting (FR-330). It reports no `diagnostic-count-exceeded`: a ContractPackage has no diagnostics collection. |
| `invalid_model_transition` | `noncanonical-text`, `null-receiver`, `noncanonical-identity` | For `noncanonical-text`, retain `site`, the original transition site: exactly `{type: "operation"}`, `{type: "receiver"}` or `{type: "argument", index: U64String}`. `index` is the original zero-based native argument index, as an exact canonical unsigned decimal string. For `null-receiver`, retain exactly `site: {type: "receiver"}`. For `noncanonical-identity`, omit `site`: the original identity-encoding refusal has none. These are the original native `NotCanonicalJson`, `NullReceiver` and transition-identity `IdentityRefusal::NonCanonical`, respectively. No message, input path, operation name or fabricated site substitutes for that classification. Input-byte and allocator refusals retain their existing distinct mappings. |
| `noncanonical_wire` | `inexact-integer`, `inexact-number` | `document_pointer`: the RFC 6901 pointer of the first such number in document order, each member name escaped (`~` as `~0`, `/` as `~1`) and each array element named by its decimal index. `inexact-integer` is a number whose text denotes a whole value of magnitude above 2^53 (9007199254740992), however it is spelled; `inexact-number` is any other number whose text's exact decimal value differs from the exact value of the shortest round-trip text of its nearest IEEE 754 double. The checked-package V2 reader's refusal of non-canonical bytes (FR-322) is about the byte stream and carries neither cause nor `document_pointer`. |
| `unknown_contract_version` | None; the code is the whole classification, as for noncanonical_wire | `locus`: the node_id of the node at which the reader reached it, and `document_pointer`, each when the reader has one. Also `contract_version`: the received version string, exact and unnormalized. |
| `malformed_wire` | None; the code is the whole classification, as for noncanonical_wire | `locus`: the node_id of the node at which the reader reached it, and `document_pointer`, each when the reader has one. |
| `duplicate_member` | None; the code is the whole classification, as for noncanonical_wire | `locus`: the node_id of the node at which the reader reached it, and `document_pointer`, each when the reader has one. |
| `unknown_member` | None; the code is the whole classification, as for noncanonical_wire | `locus`: the node_id of the node at which the reader reached it, and `document_pointer`, each when the reader has one. |
| `unknown_required_capability` | None; the code is the whole classification, as for noncanonical_wire | `locus`: the node_id of the node at which the reader reached it, and `document_pointer`, each when the reader has one. |
| `invalid_semantic_graph` | None; the code is the whole classification, as for noncanonical_wire | `locus`: the node_id of the node at which the reader reached it, and `document_pointer`, each when the reader has one. |
| `unsupported_node_tag` | None; the code is the whole classification, as for noncanonical_wire | `locus`: the node_id of the node at which the reader reached it, and `document_pointer`, each when the reader has one. |
| `unsupported_projection` | `unsupported-requested-capability`, `unbounded-extent`, `tool-unavailable`, `missing-fairness-premise` | The exact admitted subject, requested claim/target and selected backend; for `unsupported-requested-capability`, the item's FR-290 kind (`kind`), its `requirements` when it carries them (FR-193), and any named backend when the candidate set is empty, or the obligation form the one candidate's negotiation arm does not discharge (`form`) with the reason the arm gives for it (`reason`); when an explicit backend differs from the backend required by the operation-to-tool table, retain `backend` as the selected backend and `required_backend` as the required backend; for a refusal that names models, their names (`models`); for `unbounded-extent`, the kind, the candidate and its advertised modes; for `tool-unavailable`, the kind and the routed backend, with FR-331 result `unsupported` at probe or `failed` after a passing probe; for `missing-fairness-premise`, the temporal item and the first constraint of its fairness set, evaluated over a supplied trace that carries no enabledness (FR-362). |
| `invalid_capability` | `absent-kind`, `unknown-kind`, `inapplicable-kind`, `unknown-vocabulary`, `unknown-mode`, `duplicate-backend`, `absent-extent`, `unknown-backend`, `inconsistent-candidates`, `ambiguous-backend`, `absent-evidence-kind`, `unknown-evidence-kind`, `invalid-domains`, `invalid-fairness-kinds`, `invalid-dynamics`, `invalid-memory-models`, `invalid-state-graph-forms`, `value-validity-not-unbounded`, `not-statistical`, `unknown-option`, `invalid-option-value` | The request item index, or the backend identity for a registration cause; the exact supplied kind or mode for `unknown-kind` and `unknown-mode`; for `inapplicable-kind`, `request_index`: the request item index, `capability`: the item's FR-290 kind label and `family`: its claim's FR-290 declaration-family label, absent when the claim node has none (FR-290 "Declaration-family applicability"); the backend identity for `invalid-state-graph-forms`; the backend identity and the modes its manifest advertises for `value-validity`, in manifest order, for `value-validity-not-unbounded`, which only applies to external plugin providers and FSL-internal SMT covered by FSL FR-968, never linked Kani or Verus or the general registry, where a bounded-only `value-validity` registrant is valid (FR-290 "Advertised mode"); the supplied vocabulary identity or its absence, and the refused carrier, for `unknown-vocabulary`; the repeated identity and the refused registration's manifest for `duplicate-backend`; the named unregistered backend, or registered backend with no negotiation arm, for `unknown-backend`; every offending candidate for `inconsistent-candidates`; every candidate in candidate order for `ambiguous-backend`; the request item index and the named method for `not-statistical`; for `unknown-option`, `request_index`: the request item index, `backend`: the named backend and `option`: the least option name in byte order that the backend's manifest does not publish (FR-779); for `invalid-option-value`, `request_index`, `backend`, `option`: the least option name in byte order whose value the backend refused, and `value`: that option's value as the item wrote it (FR-779); the backend identity and the defect (`absent`, `not-a-list`, `unknown-label`, `duplicate-label`) for `invalid-fairness-kinds`, with the member as supplied for `not-a-list` and the offending element for `unknown-label` and `duplicate-label`; the backend identity and the defect (`not-a-list`, `empty`, `unknown-label`, `duplicate-label`, `missing-bounds`) for `invalid-dynamics` (FR-193), with the member as supplied for `not-a-list`, the offending element for `unknown-label` and `duplicate-label`, and the absent limit name for `missing-bounds`. For `invalid-memory-models`, retain the backend identity and the defect (`empty`, `duplicate-label` or `non-temporal`), with the offending model label for `duplicate-label`; this registration cause names only a defective `memory_models` member (FR-331). |
| `invalid_probabilistic_model` | `random-read-in-precondition`, `repeated-support-value`, `duplicate-distribution`, `invalid-weight`, `value-outside-type`, `state-read-in-reward`, `reward-type`, `negative-reward`, `incomplete-workload`, `duplicate-weight`, `unknown-operation`, `delay-on-untimed-model`, `foreign-workload`, `qualitative-threshold`, `partial-confidence`, `duplicate-reward`, `invalid-confidence`, `quantile-over-fraction`, `fraction-bound-out-of-range`, `unbounded-event`, `not-state-predicate`, `trace-subject`, `over-not-object-type`, `not-temporal-profile` | The declaration or claim locus, the operation, parameter, reward, workload, profile, bound, operand or confidence parameter named, and the offending value, argument vector or read. |
| `invalid_timed_model` | `duplicate-time-source`, `clock-without-dense-time`, `clock-write`, `clock-presence-unwritten`, `clock-read-outside-constraint`, `clock-comparison`, `clock-bound-not-constant`, `negative-clock-constant`, `time-invariant-shape`, `urgent-guard-reads-clock`, `model-time-on-untimed-model`, `invalid-interval`, `invalid-task-set`, `rate-one-hybrid` | The declaration locus, the clock, constraint, interval, task or hybrid variable named, and the offending value. |
| `invalid_result` | `measured-with-truth`, `missing-member`, `unknown-member`, `wrong-value-kind`, `invalid-value`, `certification-mismatch`, `unknown-cause` | The result item index and the offending member as `document_pointer`: its RFC 6901 pointer relative to the entry that carries it, the result entry or the `counterexamples` entry a `refuted` result names, the empty pointer naming the whole entry. `missing-member` names the first absent required member and `unknown-member` the first member the entry's result or spelling does not define, each first in member-name order (RFC 8785). `wrong-value-kind` names a member whose JSON kind is not the kind its domain takes, and `invalid-value` a member of the right kind outside its FR-331 domain. `certification-mismatch` names `/certification` of a `proved` entry whose `certification` is one of FR-331's three values but not the one FR-331 fixes for that proof's basis and backend, with `expected`: that fixed value, absent where FR-331 fixes none, and `actual`: the received value. For `unknown-cause`, a spelling outside FR-331's closed set or, in a plugin's entry, a core-only basis or cause (FR-331), the received spelling of the result cause or proof basis. A reader reports the first defect in FR-331's reading order ("Result entries"). A value inside the subset of FR-331's closed sets that its backend may send that the reader's own types cannot hold is not an invalid result; it refuses `unknown_required_feature`/`unsupported-feature`. |
| `projection_binding`, `invalid_projection_correspondence` | `upstream-refusal`, `correspondence-loss`, respectively | The originating structured IR/mapping cause and exact source/derived identities. |
| `extraction-requires-run`, `extraction-package-conflict`, `extraction-clause-count` | `wrong-command-mode`, `conflicting-compilation-inputs`, `binding-cardinality`, respectively | The requested mode, conflicting selectors or actual count. |
| `output-failure` | `output-failure` | None in `details` (`null`); the message names the output that failed, the target path as the request gave it or the zero-based results row position. The outcome's `last_stage` is the greatest stage reached before the write. |
| `invalid_render_context` | `unsupported-render-form` | `view`: the kind of the view the request renders (`package`, `node`, `outcome`, `counterexample`, `trace` or `state-graph`), and `form`: the requested output form (`json`, `text` or `dot`). A `render` request (FR-300) refuses this way when it asks for a form the view has no rendering in: `dot` for a view other than `trace` and `state-graph`. A form the view has is never refused this way. |
| `invalid_view_request` | `unknown-view-kind`, `unknown-view-subject`, `invalid-bound` | `member`: the RFC 6901 pointer of the offending member (`/view`, `/subject` or `/bound`) and the value it holds. |
| `invalid_evidence_attachment` | `unknown-identity`, `kind-mismatch`, `duplicate-identity`, `unsupported-relation` | `member`: the RFC 6901 pointer of the first offending member in document order. |
| `invalid_counterexample_lineage` | `unknown-parent`, `domain-invalid`, `verdict-changed` | `member`: the RFC 6901 pointer of the first offending member in document order. |
| `unimplemented_capability` | `backend-not-supplied`, `untranslatable-entry`, `unimplemented-meaning` | For `backend-not-supplied`, `backend`: the requested execution backend (`interpreter`, `aot` or `jit`) that is not available to the run, because the caller did not supply it or the producer has not built it. For `untranslatable-entry`, `backend`: the execution backend that cannot run the entry; `construct`: the kind of the entry's first construct, in clause-node order, that the backend cannot translate (`expression-form`, `value-type` or `operation`); `construct_name`: that construct's form name, value type's canonical name or operation node key; and `location`: its source location. For `unimplemented-meaning`, `capability`: the name of the valid complete-V1 meaning the selected producer does not implement. Each is category unsupported. |
| `environment_refused` | `environment-refused` | `backend`: the execution backend (`aot` or `jit`) that is built and whose entry translates but cannot run; `resource`: the host resource the backend needs and the host denies, from the closed set whose only member is `executable-memory` (a host denial of executable memory, for example a refused `PROT_EXEC` mapping); a further member is a change to this requirement. Category unsupported (exit 21). It is neither `unimplemented_capability` (the backend is built and the entry translates), `resource_exhausted` (a larger budget does not help) nor an internal fault. |
| `invalid_source_identity` | `blank-label`, `empty-path` | For `blank-label`, `label`: the first of `authority` and `identity` whose value is empty or only Unicode `White_Space` scalars; for `empty-path`, nothing further. The label check runs first and the first blank label wins; `empty-path` only when every label is non-blank. No source region. |
| `inexact_decimal` | `nonzero-discarded-digit` | `expected`: the target type's declared domain, whose maximum scale is the rounding step's target scale. |
| `inexact_conversion` | `inexact-conversion` | `expected`: the target carrier of the quantity conversion. |
| `decimal_out_of_domain` | `outside-domain` | `expected`: the target `Decimal[..]` domain. |
| `division_out_of_domain` | `quotient-outside-domain`, `remainder-outside-domain` | `expected`: the bounded consumer's integer domain; the cause names the exposed member that fails it, the quotient for `div` or the remainder for `rem`. |
| `modulo_out_of_domain` | `outside-domain` | `expected`: the bounded consumer's integer domain. |
| `text_length_out_of_domain` | `outside-domain` | `expected`: the declared `Text[..]` bounds and profile. |
| `integer_out_of_domain` | `outside-domain` | `expected`: the target integer domain. |
| `rational_out_of_domain` | `outside-domain` | `expected`: the `Rational[..]` result domain, or the bounded quantity target as `Quantity<unit-identity>[min, max]` with its exact FR-154 unit identity and canonical reduced rational endpoints (FR-140; FR-142, FR-322). The bounded-quantity form retains no converted magnitude. |
| `ieee_not_exact` | `rounding-required` | `expected`: the target IEEE width; `flags`: the would-be flag set, the flags the same operation would return under `nearest-even` (FR-148). |
| `ieee_nan_payload_not_representable` | `payload-exceeds-target` | `expected`: the target IEEE width; `actual`: the source IEEE width. |
| `ieee_rational_out_of_domain` | `outside-domain` | `expected`: the target `Rational[..]` domain. |
| `runtime_invariant` | `established-invariant-broken` | The named violated evaluator/input invariant and originating stage/context. For the invariant `identity-byte-bound-reached` (originating context `population.identity`), also `kind`: the encoder limit kind reached, exactly one of `canonical-bytes`, `input-bytes` or `object-bytes`, `bound`: the identity byte bound derived from the population's members (not a configured value) and `required`: the amount the encoding needed. |

The catalog attaches non-collapsing rules to individual rows, retained here
verbatim: "An ungrammatical index/slice is not a recognized profile extension"
(`invalid_syntax`); "Presence in unreachable syntax does not erase the refusal"
(`unsupported_construct`); "A known package/diagnostic interpretation used as a
clause profile is the latter" (`unknown_*` selections); "A recognized name is not
implementation support" (`unknown_required_feature`); "A missing artifact cannot
supply an invented actual value" (`invalid_package`); "Missing versus explicit null may not be collapsed
into a generic absent value" (`invalid_model_binding`); "Failure to prove
definedness is not logical violation" (`undefined_expression`); "A missing
observation under a valid mapping is a different code" (`invalid_runtime_input`);
"Unknown membership is not an empty or complete population"
(`unavailable_observation`, `incomplete_population`); "Without that complete
population, use the incomplete-population outcome instead" (`dangling_reference`);
"A maximum fixed by the language is not a caller work budget" (`resource_exhausted`,
`cancelled`); "It cannot reclassify a valid source as malformed"
(`unsupported_projection`); "These three refusals cannot share only an English
distinction" (the extraction refusals); "It is a failed evaluation, not a false
predicate" (`runtime_invariant`).

## Identity and comparison

- **Identity kind** — *value*. A cause has no identity of its own and is
  compared componentwise.
- **Key** — (`code family`, `variant tag`, `required payload`). Equality is
  componentwise over exactly these and nothing else. Rendering is excluded on
  the strongest available grounding: FR-047-AC-1 requires that
  "changing/localizing human-readable messages leaves the same typed failure's
  stage, code and cause details unchanged"; FR-047 states "Diagnostic
  formatting/localization cannot change classification"; the catalog states
  "Serialization emits its stable tag; formatting/localization reads it and does
  not select it" and "A cause is a closed discriminated value with the payload
  required by its selected variant, not a free-form string map". Message text,
  locale, display stage labels and display paths therefore never participate in
  the key. Additional nonsemantic explanatory context carried by the producer
  interface does not participate either: it "cannot replace a required cause
  field or variant".
- **Key order** — lexicographic over (`code family`, `variant tag`, payload
  components in their stated order), for collection comparison only. It carries
  no causal meaning and expresses **no severity or precedence ordering** between
  codes or between variants.
- **Causal order** — none in general. An upstream diagnostic named by a
  `projection_binding` `upstream-refusal` cause is a **referenced identity, not
  an ordering**: "Related declarations and upstream diagnostics retain their own
  exact source/catalog identities rather than being flattened into a string"
  (proposed catalog).
- **Absence** — an absent key component compares only to absence. The catalog is
  explicit: "Unavailable context is explicitly unavailable; byte zero, an empty
  path or a name-search match cannot masquerade as a located failure."
  FR-047-AC-4 adds that "diagnostics do not reconstruct a location by searching
  for a repeated name". A missing payload component is never defaulted, and
  "Missing versus explicit null may not be collapsed into a generic absent
  value" for `invalid_model_binding`.

## Model-transition caller refusals

A producer SHALL classify the original native model-transition refusals as
`invalid_model_transition` with the exact three variants and payloads above.
This is the caller-refusal policy for unencodable exploration keys and
transition identities (FSL FR-101), not evidence of a broken invariant. The
producer SHALL retain the original constructor's operation-before-receiver-
before-argument precedence and the actual first argument index; it SHALL NOT
reparse input, infer a site from a name or replace the original cause.
`noncanonical-text` includes malformed JSON and otherwise valid JSON unequal
to its RFC 8785 re-encoding. `null-receiver` names an explicitly supplied JSON
`null`, not an absent receiver. The native constructor checks receiver
canonicality before it can report `NullReceiver`; that variant can occur only
at the receiver, with no argument index. `noncanonical-identity` preserves the distinct
native identity-encoding refusal and has no constructor site.

The diagnostic's `detail` is exactly `{site}` for the first two variants and
absent for `noncanonical-identity`. Site objects are closed: only the argument
arm has an `index`, which is required. The causes are reserved to this code;
unknown causes, cross-code pairings, missing or extra payloads and guessed
sites SHALL be refused. The existing input-byte limit and native allocation
outcomes SHALL NOT be reclassified as one of these semantic refusals.

When those existing input-byte or allocation outcomes originate in an
`InvalidModelTransition`, their existing detail SHALL additionally retain the
original typed `site` above. That optional context changes neither their
catalog pair nor their existing limit/requested fields. A corresponding
`IdentityRefusal` has no site, so its producer SHALL omit it. A present site
SHALL satisfy the same closed native site grammar; an absent original site
SHALL NOT be reconstructed from input text or error class.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-272-AC-1 | Each listed code family carries exactly the closed variant set recorded above, with no added or removed variant. | Inspection |
| FR-272-AC-2 | Two causes with the same code family and variant tag but different required payloads compare unequal. | Analysis |
| FR-272-AC-3 | Changing or localizing the human-readable message leaves the cause key unchanged. | Analysis |
| FR-272-AC-4 | A cause with an unavailable payload component compares only to absence and is not represented by byte zero, an empty path or a name-search match. | Analysis |
| FR-272-AC-5 | An upstream refusal retains the originating diagnostic's own identity rather than a flattened string. | Inspection |
| FR-272-AC-6 | Each model-domain refusal of FR-150 through FR-154 carries its named variant of `missing_import`, `missing_declaration`, `ambiguous_declaration`, `invalid_model_binding`, `ill_typed`, `undefined_expression`, `ambiguous_dispatch`, `incomplete_population`, `invalid_runtime_input` or `foreign_reference`, and `unavailable_observation` gains no model variant. | Test (TC-196) |
| FR-272-AC-7 | Every checked-package V2 operation and declaration refusal cause is listed in exactly the native-diagnostics row of its code (`invalid_package` for the eight operation causes, `declaration-nominal-mismatch`, `ill_typed` for `operator-ineligible`, `ambiguous_declaration` for `ambiguous-name`), the V2 Diagnostic schema admits each cause only with that code, no two refusals share a cause, every published operation mutation records its cause and that cause's code, and a package reports the first refusal of its lowest node_id, an application's own identity, law, mode and member causes before its argument applications' refusals, and those before its own `operator-ineligible`. | Test (TC-233) |
| FR-272-AC-8 | An unproved `case` exhaustiveness obligation of FR-146 carries `undefined_expression` with cause `unproved-exhaustiveness`, naming the scrutinized union, the arm set and the failed obligation, and no other code family gains a case-exhaustiveness variant. | Test (TC-264) |
| FR-272-AC-9 | Each FR-290 capability refusal carries `invalid_capability` with exactly its named cause, a no-capable-backend or unsupported obligation form carries `unsupported_projection`/`unsupported-requested-capability`, an unbounded extent without a finite bound carries `unsupported_projection`/`unbounded-extent`, a routed tool absence carries `unsupported_projection`/`tool-unavailable`, and no cause maps a refused label to an FR-290 member. When phases 1 or 2 explicitly select `kani` for an operation whose table requires `verus`, the refusal keeps `backend: kani` and `required_backend: verus` and performs no dispatch. | Test (TC-271, TC-282) |
| FR-272-AC-10 | The native-diagnostics `stage_limit_exceeded` row and this requirement's `stage_limit_exceeded` row each list exactly `input-bytes-exceeded`, `output-bytes-exceeded`, `logical-storage-exceeded`, `token-count-exceeded`, `node-count-exceeded`, `edge-count-exceeded`, `occurrence-count-exceeded`, `diagnostic-count-exceeded`, `work-budget-exceeded` and `rational-bits-exceeded` and name the `kind`, `bound`, `actual` and `setting` payload keys with distinct output-retention and input-byte causes. The two `duplicate_selection` rows each list exactly `duplicate-identity`. | Test (TC-233) |
| FR-272-AC-11 | The native-diagnostics row and this requirement's row of each code list exactly these causes: `invalid_source_identity` `blank-label` and `empty-path`; `division_out_of_domain` `quotient-outside-domain` and `remainder-outside-domain`; `inexact_decimal` `nonzero-discarded-digit`; `inexact_conversion` `inexact-conversion`; `ieee_not_exact` `rounding-required`; `ieee_nan_payload_not_representable` `payload-exceeds-target`; and `decimal_out_of_domain`, `modulo_out_of_domain`, `text_length_out_of_domain`, `integer_out_of_domain`, `rational_out_of_domain` and `ieee_rational_out_of_domain` each `outside-domain`. Each code's two rows name exactly these payload keys: `label` for `invalid_source_identity`; `expected` and `flags` for `ieee_not_exact`; `expected` and `actual` for `ieee_nan_payload_not_representable`; and `expected` for each other code. `label` and `flags` stand in this requirement's canonical payload-name list. | Test (TC-233) |
| FR-272-AC-12 | The native-diagnostics and FR-272 `invalid_source_identity` rows each check the labels `authority` and `identity` in that order before the path, the first blank label deciding `blank-label`, and each reports `empty-path` only when every label is non-blank. | Test (TC-233) |
| FR-272-AC-13 | The catalog writes each payload value as one exact ASCII string: a domain or carrier as one of `Int[lo, hi]`, `Decimal[lo, hi; smin, smax]`, `Rational[lo, hi; dmin, dmax]` and `Text[min, max; profile]` with FR-038 integer bounds, `, ` inside a group and `; ` between groups; a bounded quantity target as `Quantity<unit-identity>[min, max]`, where the unit identity is the exact FR-154 identity URI and each endpoint is a canonical reduced rational spelling from FR-140; an IEEE width as `binary32` or `binary64`; a flag set as its flags in FR-148's order `invalid`, `divide_by_zero`, `overflow`, `underflow`, `inexact`, joined by `,`; and a label as `authority` or `identity`. The bounded-quantity spelling is diagnostic text, not source syntax. | Test (TC-233; TC-280) |
| FR-272-AC-14 | Withdrawn: the replay refusal of a recompiled checked package that differs from a supplied one is removed; replay compares nothing against a supplied package. | Withdrawn |
| FR-272-AC-15 | The native-diagnostics row and this requirement's row of `invalid_probabilistic_model`, `invalid_timed_model` and `invalid_result` each list the same closed cause set, and each probabilistic, timed or result refusal of FR-405, FR-407, FR-409, FR-410, FR-415, FR-416, FR-419, FR-193 and FR-255 carries its named cause from that set; `invalid_capability` adds `absent-evidence-kind` and `unknown-evidence-kind` for FR-290's evidence kinds and `not-statistical` for FR-408's method check. | Test (TC-350, TC-358, TC-367) |
| FR-272-AC-16 | The `resource_exhausted` rows in native diagnostics and FR-272 name the same five causes. For `insufficient-next-charge`, both specify the limits type's stage label and the closed event stop fields, counter-setting mapping and event-counter pairings; allocation denial, checked size overflow, intake ceiling and output-byte ceiling retain their distinct typed payloads. The `cancelled` row specifies its closed cancellation stop without budget fields. | Test (TC-233, TC-431) |
| FR-272-AC-17 | The native-diagnostics row and this requirement's row of `conflicting_declaration` each list exactly `duplicate-declaration` and name `subject` and `related`, and FR-271 holds one `conflicting_declaration` row. | Test (TC-233) |
| FR-272-AC-18 | The native-diagnostics row and this requirement's row of `runtime_invariant` each list exactly `established-invariant-broken` and, for the invariant `identity-byte-bound-reached` (originating context `population.identity`), name `kind`, `bound` and `required`, each a canonical payload name below. | Test (TC-233) |
| FR-272-AC-19 | The `stage` an `insufficient-next-charge` cause retains is the stage label the denying accounting contract assigns to the denying counter: the native-diagnostics and FR-272 `resource_exhausted` rows and `value-accounting.md` state `value-evaluation` for every `ScalarLimits` counter with accounting contract `filament.value.accounting/v2`, `model-normalization` for every `ModelNormalizationLimits` counter (including `ancestor_steps` and `family_steps`), whichever checking stage charges it, and `population-admission` for every `PopulationAdmissionLimits` counter; the `cancelled` row names the same rule; this `stage` is a charge-record payload field independent of the diagnostic's FR-273 producer stage. | Test (TC-233) |
| FR-272-AC-20 | The native-diagnostics row and this requirement's row of `unsupported_construct` each list exactly `declaration-form`, `expression-form` and `not-yet-implemented`; a refinement declaration using a feature its producer has not built (FR-375-AC-14) refuses `unsupported_construct`/`not-yet-implemented` retaining the feature name, the owning declaration and the selected profile identity, and the same refusal with another feature name compares unequal (FR-272-AC-2). | Test (TC-047) |
| FR-272-AC-21 | A ContractPackage reader incomplete result is `stage_limit_exceeded` at stage `package_read` with the cause the FR-272 `stage_limit_exceeded` row maps from its `limit_kind` one-to-one (`bytes`, `nodes`, `edges`, `occurrences`, `work` to `input-bytes-exceeded`, `node-count-exceeded`, `edge-count-exceeded`, `occurrence-count-exceeded`, `work-budget-exceeded`), `bound` its `limit`, `actual` its `consumed`, the FR-274 `json_path` location its `path` (absent for `bytes`, whose record has no `path`), and `setting` the name FR-330 gives; the reader reports no `diagnostics` stop. | Test (TC-937) |
| FR-272-AC-22 | The native-diagnostics row and this requirement's row of each of `unknown_contract_version`, `malformed_wire`, `duplicate_member`, `unknown_member`, `unknown_required_capability`, `invalid_semantic_graph` and `unsupported_node_tag` list no cause variant and name `locus` and `document_pointer`, and `unknown_contract_version` also names `contract_version`; `locus` and `contract_version` are canonical payload names, and `locus` is the structural node_id `{package, path, ordinal}`, not an FR-274 location. | Test (TC-233) |
| FR-272-AC-23 | The native-diagnostics row and this requirement's row of `invalid_result`, and FR-331's "Result entries" table, each list exactly `measured-with-truth`, `missing-member`, `unknown-member`, `wrong-value-kind`, `invalid-value`, `certification-mismatch` and `unknown-cause`, and the two rows each name `document_pointer`, `expected` and `actual`. | Test (TC-233) |
| FR-272-AC-24 | The native-diagnostics row and this requirement's row of `invalid_render_context` each list exactly `unsupported-render-form` and name the `view` and `form` payload keys, and neither row lists another cause. The outcome is category refusal, exit `20`. The current catalog has no `invalid_quire_context` entry and a strict reader refuses its interpretation without translation; native `invalid-quire-context` and the tool stages `quire-context` and `quire` retain their genuine Quire context/extraction meaning. | Test (TC-233) |
| FR-272-AC-25 | The native-diagnostics row and this requirement's row of `unimplemented_capability` each list exactly `backend-not-supplied`, `untranslatable-entry` and `unimplemented-meaning`, and name the `backend`, `construct`, `construct_name`, `location` and `capability` payload keys. | Test (TC-233) |
| FR-272-AC-26 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: `invalid_package` has no `source-integrity` cause, and the V2 schema's `Diagnostic` `cause_tag` enumeration lists none. | Test (TC-233), retired |
| FR-272-AC-27 | The native-diagnostics row and this requirement's row of `invalid_capability` each list `inapplicable-kind` and `invalid-state-graph-forms`; each names the `inapplicable-kind` payload keys `request_index`, `capability` and `family` (the FR-290 kind label and declaration-family label), and each says that `invalid-state-graph-forms` retains the backend identity; `request_index` and `family` stand in this requirement's canonical payload-name list. An item whose kind does not apply to its claim's declaration family carries `invalid_capability`/`inapplicable-kind` with those keys, and two such refusals that differ only in `family` compare unequal (FR-272-AC-2). | Test (TC-233, TC-271) |
| FR-272-AC-28 | The native-diagnostics row, the FR-271 values row and this requirement's row of `environment_refused` each list exactly the cause `environment-refused`, name the `backend` and `resource` payload keys, state category unsupported, and state that the `resource` set has `executable-memory` as its only member; in none of the FR-271 values table, FR-272 and native-diagnostics.md does the `unimplemented_capability` row or the `resource_exhausted` row list `environment-refused`, and a check of any one of those three files fails unless that file's own `environment_refused` row satisfies all of the above. | Test (TC-233) |
| FR-272-AC-29 | When a built backend whose entry translates runs on a host that denies executable memory, that entry settles with category unsupported, code `environment_refused`, cause `environment-refused`, `backend` equal to that backend and `resource` equal to `executable-memory`, and no `unimplemented_capability`, `resource_exhausted` or runtime-fault diagnostic is emitted for it; running the same entry again under a larger work budget on the same host gives the identical diagnostic, and the same entry on a host that grants executable memory runs on that backend without an `environment_refused` diagnostic. | Test (TC-047) |
| FR-272-AC-30 | The native-diagnostics row and this requirement's row of `invalid_syntax` each list `diagnostic-list-cut`; a parse of a unit holding more independent syntax errors than its diagnostic bound, or one whose work budget runs out while it recovers, ends its report with one `invalid_syntax`/`diagnostic-list-cut` diagnostic located at the first unreported error, retaining the bound and the setting reached, and the outcome is a refusal (exit 20), not incomplete. | Test (TC-1649) |
| FR-272-AC-31 | A hybrid provider's `unsupported_construct`/`expression-form` for the flow `v' = -a / (1 + v)` of `Moving` carries `detail` `form`, `declaration`, `mode`, `variable` `v`, `backend` and `locus` and no profile, and is admitted; the same cause from the checker for a form a profile prohibits still carries the profile. | Test (TC-2049) |
| FR-272-AC-32 | The native-diagnostics row and this requirement's row of `invalid_capability` each list `value-validity-not-unbounded`, name its payload (the backend identity and the modes the manifest advertises for `value-validity`) and scope it only to the external-provider path covered by FSL FR-968: plugin providers and FSL-internal SMT. A bounded-only external provider on that path is refused with `invalid_capability`/`value-validity-not-unbounded` carrying its backend identity and `["bounded"]`, and does not register; the general registry admits the same bounded-only manifest (NG-02, NG-05, NG-06) and never raises this cause. Linked Kani and Verus are Codegen-integrated linked backends, not external providers under FR-968, and this cause is not raised for either linked backend. | Test |
| FR-272-AC-34 | The native-diagnostics row and this requirement's row of `invalid_capability` each list `invalid-memory-models`; each states that this registration cause names only a defective `memory_models` member and retains the backend identity and the defect `empty`, `duplicate-label` or `non-temporal`, with the offending model label for `duplicate-label`. Neither row assigns these memory-model defects to `invalid-dynamics`. | Test |
| FR-272-AC-35 | Model-transition diagnostics preserve the refusal family `invalid_model_transition` and exactly its three causes. `noncanonical-text` admits each original operation, receiver and argument site, preserving index `"0"` and `"18446744073709551615"`; `null-receiver` admits only the receiver site; `noncanonical-identity` has no site/detail. Missing, unknown, cross-code or extra causes/site/payload members, a non-argument index, absent argument index, numeric/negative/padded/overflow index and any fabricated identity site are refused. Existing input-byte/allocation pairs retain an original constructor site when supplied and omit it for an identity refusal; their existing fields and all other diagnostic pairs remain unchanged. | Test |
| FR-272-AC-33 | This requirement's cause table and the checked-package V2 `Diagnostic` pairing each list `stale-node-key` only under `invalid_package` and associate it with the exact identity-bearing owner-model edge plus its mismatching structural key segment; no other code lists `stale-node-key`. A refusal using this pair exposes the edge pointer as its primary locus and the offending protocol clause as its graph-node locus. | Test (TC-233) |
| FR-272-AC-36 | A missing operation agreement retains the selected checked operation and the operand domain. A missing Rust target retains the existing missing name, owner and referring site. A probe mismatch preserves expected and actual observations without execution evidence. | Test |

## Canonical cause payload contract

For a linked Kani operation-contract refusal, preserve the checked clause
locus, selected backend, kind and form in
`unsupported_projection`/`unsupported-requested-capability`. For exact
generation use the applicable closed reason:

| Reason | Detail in addition to `kind`, `form`, `backend` and `locus` |
| --- | --- |
| `missing-operation-agreement-proof` | `operation`, the selected catalog operation name, and `domain`, the operand's checked domain key |
| `inexact-representation` | `slot`, the checked entry-value locus, including its field path when present |
| `unsupported-form`, `missing-body`, `no-exact-lowering`, `no-contract-level-reading`, `no-implementation-engine` | No additional payload required |

A missing bound uses FR-331's separate disposition. An absent operation
binding retains `invalid_model_binding`/`malformed-declaration`. When a
linked item needs a call and the checked binding's target Rust method is
absent, the item settles by the `invalid-request` disposition with
`missing_declaration`/`missing-name`, retaining the missing key, its owner
and the referring site. Model elements missing from the context of an
already bound oracle follow FR-485's `declined/incomplete-input` rule.
A host denying the required execution boundary retains the original
diagnostic on `declined/refused` and identifies which boundary was
unavailable in FR-331 accounting.

On the linked runner's `unsupported_projection`/`tool-unavailable`,
retain the kind, backend and either the missing tool in `absent` or the
probe version in `observed_version`. On disagreement keep the selection
observation in `expected_version` and the final observation in
`observed_version` as FR-331's "Backend tool" specifies. FR-331 separately
owns evidence of execution.

Cause payload fields use these exact ordered names when applicable:
`subject`, `stage`, `definition`, `capability`, `label`, `expected`, `actual`,
`site`,
`flags`, `path`, `document_pointer`, `related`, `kind`, `bound`, `limit`, `setting`, `consumed`,
`upstream`, `requested`, `required`, `accounting_contract`, `next_charge`, `charge_point`, `limit_kind`, `contract_version`, `locus`, `request_index`, `family`, `backend`, `required_backend`, `resource`, `option`, `not_digitisable`, `form`, `reason`, `models`. In an `unsupported_projection`/`unsupported-requested-capability` cause, `kind` is the item's FR-290 kind label, `form` the obligation form the arm does not discharge, and `reason` the arm's closed reason word for it (for example FR-485 "Frame"'s `no-contract-level-reading`); for a table mismatch `backend` is the explicitly selected backend and `required_backend` is the table's required backend; `models` is, where the arm names the models of a refusal, the array of those models' names, the context model first (FR-485 "State record" `cross-model-state`). `not_digitisable` is `{rule, span: {start, end}}`: `rule` one of `clock-atom`, `second-bounded-operator`, `two-sided-interval`, `nested-bounded-operator`, `fairness-over-clock-constraint`, `always-possible` and `unique-path`, and `span` the byte range in the unit source of the declined part. `option` is a backend option name an FR-331 request item carries (FR-779). `setting`
names the FR-461 setting that raises a limit. `kind` names a limit's kind as one exact ASCII string, the cause-tag spelling FSL emits for it (for example `input-bytes-exceeded`, `node-count-exceeded`) or, for `identity-byte-bound-reached`, the encoder limit kind as the `runtime_invariant` row spells it, never prose; `bound` its configured value, or for `identity-byte-bound-reached` the byte bound derived from the population's members; `required` the amount a failed encoding needed; `limit` is the effective limit of an `insufficient-next-charge` charge record. `label` names which
source label a refusal concerns and `flags` a would-be IEEE flag set.
`contract_version` is the contract version string an `unknown_contract_version` refusal of a contract reader received, exact and unnormalized. `locus` is the node_id `{package, path, ordinal}` of the node at which a reader refusal was reached (FR-330); it is a node identity, not an FR-274 location kind, which a reader's `path` rides in. `request_index` is the zero-based FR-331 position of a request item, and `family` an FR-290 declaration-family label; `capability` in an `invalid_capability` cause is an FR-290 kind label. `document_pointer` is the RFC 6901 pointer of a value in a JSON document. Absent inapplicable fields are
omitted, never encoded as empty placeholders. Collections inside a field use
their owning semantic order or canonical key order. Unknown required fields
refuse; unknown optional fields are permitted only by a later selected wire
revision.

## Dependencies

- [FR-047](../../functional/foundation/FR-047-emit-typed-located-causes.md) establishes the
  typed-cause obligation and the rendering-exclusion rule.
- [Native diagnostics catalog](../../../proposals/filament-v1/definitions/native-diagnostics.md)
  is the proposed, non-adopted source of the closed variant sets.
- [FR-271](FR-271-diagnostic-code-vocabulary.md) supplies the code families.
- [FR-274](FR-274-diagnostic-location-kind.md) supplies the location kinds.
- [FR-200](FR-200-filament-assessment-domain.md) supplies the identity
  discipline.

## Status

Accepted complete-V1 typed-cause contract.
