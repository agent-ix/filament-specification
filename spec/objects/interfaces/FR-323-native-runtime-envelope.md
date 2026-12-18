---
id: FR-323
title: "Native runtime request and result envelope"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/interface_005
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-180
    type: references
  - target: ix://agent-ix/filament-specification/FR-375
    type: references
  - target: ix://agent-ix/filament-specification/FR-340
    type: references
  - target: ix://agent-ix/filament-specification/FR-342
    type: references
  - target: ix://agent-ix/filament-specification/FR-341
    type: references
  - target: ix://agent-ix/filament-specification/FR-550
    type: references
  - target: ix://agent-ix/filament-specification/FR-207
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-461
    type: references
---

# FR-323: Native runtime request and result envelope

## Description

When a checked package is executed or replayed, the producer SHALL use the immutable NativeRuntimeEnvelope contract below rather than an untyped map, display string or implementation-local structure.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| contract_version | String | 1..1 |  |
| request_id | String | 1..1 |  |
| package | JsonObject | 1..1 |  |
| byte_provision | JsonObject | 0..1 |  |
| selection | String | 0..* |  |
| state_environment | JsonObject | 1..1 |  |
| limits | JsonObject | 1..1 |  |
| stage_limits | JsonObject | 0..1 |  |
| results | JsonObject | 0..* |  |
| replay | JsonObject | 0..1 |  |

## Field sources

Type and Multiplicity above were derived from the retained text below. Where that text does not state a value, or states a form the table cannot hold, the row is listed here.

| Field | Derivation note |
|---|---|
| contract_version | exactly `filament.native-runtime/v2` |
| package | exact FR-322 checked-package reference |
| byte_provision | present on a replay request only |
| selection | ordered clause/function identifiers |
| state_environment | JSON object: typed anchors, values, object populations, frames and invocation captures (retained bullet) |
| limits | the scalar limits for the one logical accounting mechanism |
| stage_limits | present on a replay request |
| results | one ordered typed disposition per selected item |
| replay | present only on a replay request; carries one of `function`, `frame_operation` or `state_clause` (sub-members, see Field sources); a function request also carries its actual invocation `DocumentRef` and caller-selected FR-207 `ObservationIdentity` |


- `contract_version` — exactly `filament.native-runtime/v2`; the former `/v1` format is unknown.
- `request_id` — the identity assigned to the request, compared as an exact string. It is not computed from the other members.
- `package` — exact FR-322 checked-package reference; a non-replay request
  carries the reference alone, and the reference is the same checked-package v3
  document a replay request carries (a corpus schema for a non-replay request is
  added when the first non-replay corpus vector lands). A request that
  selects an existing package by path (FSL FR-100, FR-1039) carries the
  reference as one closed selection: `{"file": P}` or
  `{"file": P, "equality": E}`, `P` the path of a checked-package v3 file
  and `E`, an optional string, the path of that package's equality witness
  file (FSL FR-531's equality file, the `equality.json` an FSL FR-517
  handoff writes); or `{"directory": D}`, the path of an FSL FR-517 handoff
  directory. Either form MAY carry `source_package`, the closed
  `{identity, version}` object of FSL FR-1039. `equality` is admitted on the
  file form only. The equality rows
  of a file selection come only from `E`, read by the same strict reader
  the directory form uses for its `equality.json`, and never from the
  package bytes (FSL FR-850, FR-531, FR-533). A file selection without
  `equality` over a package whose `checked_term_data.equality_decisions` is
  non-empty refuses `invalid_package`/`missing-file` at
  `/request/package/equality`, exit 20, before any member runs; with no
  equality decision it runs. `equality` beside `directory`, or an
  `equality` that is not a string, refuses `invalid-request` naming
  `package.equality` before any selected file is opened. In a replay request `package` is the proved
  FR-322 checked-package document itself (its `contract_version` is the constant
  `filament.checked-package/v3`), which supplies the package `name`, its lock
  `sources` and, when its lock has one, the lock's `refinement_internals`; the
  request's `dependencies` are separate `{identity, sources}` entries, as the
  corpus schema's `$defs.ReplayRequest` states them
  (`proposals/conformance-corpus-v1/schema.json`). Definition and
  domain-package documents are reached through `byte_provision` by the
  identity the recompiled sources name.
  `sources` is the proved package's own FR-322 lock `sources`
  (`package.lock.sources`).
  `dependencies` holds one entry per library identity in the proved package's
  derived closure (its direct selections plus the closure of every selected
  dependency), in ascending UTF-8 byte order of `identity`, each
  `{identity, sources}` plus the optional `refinement_internals`
  below: `identity` is that library's and `sources` is that dependency package's own FR-322 lock
  `sources`. A replay request also carries `refinement_internals`, on
  `package.lock` and on each `dependencies` entry (the schema's optional
  `DependencyEntry.refinement_internals`, a non-empty list when present and the
  empty list when absent), when and only when the
  corresponding lock has one (FR-322); it is that lock's value, since a
  recompile with the list dropped would compile its refinements with an
  empty list. The producer obtains these from
  the proved package and the admitted packages recursively, including
  transitive-only packages, and invents none. The executor recompiles each
  dependency from its entry's `sources` and supplies it under the entry's
  `identity` to every direct or transitive import of that identity (FR-307),
  then recompiles the proved package from `package.lock.sources` and uses the
  result. The replay compares no recompiled package with any supplied or
  recorded package; a replay reads the proved package document only for its
  `name`, lock `sources`, lock `refinement_internals`, `temporal_bindings` rows
  and lock `dependency_clock_selections` (FR-322). It refuses with the first of these, each rule
  applied over all entries, in entry order, before the next rule, and
  yields no result:
  1. before any recompile, entries not in strictly ascending UTF-8 byte
     order of `identity`, a repeated identity included, refuse
     `invalid_package`/`invalid-value` at `/dependencies`;
  2. building the dependency input refuses an entry whose source has the
     authority and identity of the proved package's source or of another
     entry's source as `invalid_package`/`conflicting-definition`, naming
     both (at `/dependencies/<n>/sources` for the `n`th entry); then the recompile's own refusals, FR-307's among them: an import
     whose identity no entry supplies refuses
     `missing_import`/`missing-selection`; each import binds to the entry
     named by its selecting package's own direct lock, including locks of
     recompiled dependencies;
     the recompile of a library declaration whose clock name has no
     `dependency_clock_selections` entry refuses `missing-clock-selection`,
     and one whose entry's kind is not the kind its profile needs refuses
     `clock-kind-mismatch` (below);
  3. an entry that no import in the recompiled dependency tree reaches refuses
     `invalid_package`/`invalid-value` at `/dependencies`;
  4. after every recompile, a `dependency_clock_selections` entry that no
     recompiled library declaration reads refuses `unused-clock-selection`
     at `/package/lock/dependency_clock_selections/{i}`.
  The recompile of the proved package takes its clock configurations from
  its `temporal_bindings` rows (each row's `clock_name` and `clock`), and the
  recompile of every dependency takes them from the proved package's
  `dependency_clock_selections` entries alone, never from a program row of the
  same clock name; a request carries no clock configuration, so a replay
  recompiles every unit under exactly the configuration the proof ran under,
  and a package that omits an entry its producer had to write fails its replay
  instead of borrowing a program row. Rule 2's `missing-clock-selection`
  names the clock and the library whose declaration reads it and is located at
  `/package/lock/dependency_clock_selections`; its `clock-kind-mismatch` is
  located at the entry's `clock/kind`. Clock usage is known only once every
  unit is recompiled, so the unused-entry refusal is rule 4.
  An edit that removes or retypes an export the proved package uses
  makes the recompile itself refuse at rule 2 (`missing_declaration` or
  `ill_typed`).
- `byte_provision` — present on a replay request only: the bytes of every
  source and definition input the replay recompiles, each keyed by the
  `{authority, identity}` its lock `sources` entry names, and every
  domain-package document, keyed by the identity its own `package.identity` member declares (FSL ADR-013 QC-1), the entries forming one ordered provision whose position is the request's position (FR-336), with no version, digest or expected value compared. A second domain-package document under one package-identity key is a duplicate definition and refuses `invalid_package`/`conflicting-definition`, even when its bytes are identical (AC-25). This domain-definition rule does not govern invocation or snapshot artifacts selected for function-source observation provenance: those retain FR-197's artifact-kind-qualified identity binding, identical-byte repetition and differing-content conflict rules. The executor obtains every recompilation input from this
  provision and never from a path, environment variable or search location.
  Before any recompile, an input the `package` reference names that the
  provision does not carry refuses `missing_import`/`missing-selection`,
  naming the requested `{authority, identity}` or the requested
  domain-package identity, and the member of
  the `package` reference that names it.
- `selection` — ordered clause/function identifiers.
- `state_environment` — typed anchors, values, object populations, frames and invocation captures.
- `limits` — the scalar limit object for the single accounting mechanism:
  `ScalarLimits`,
  plus `PopulationAdmissionLimits` when the request binds a population.
  Work maps to `work_units`, output to `result_units`, and retained runtime
  projections to cumulative `projection_bytes`; allocation sizes otherwise use
  the high-water size counters. A zero limit admits zero units. The supplied-value
  amendment below adds `limits.supplied` without adding fields to either
  existing accounting object or changing its identity, units or defaults.
- `stage_limits` — present on a replay request. Its exact accepted names are
  `s1.input_bytes`, `s1.tokens`, `s1.nodes`, `s1.work_units`,
  `s1.diagnostics`, `s3.nodes`, `s3.input_bytes`, `s3.work_units`,
  `s3.rational_bits`, `s3.decimal_scale`, `s3.decimal_literal_scale`,
  `s3.decimal_literal_scale_total`, `environment.ancestor_steps`,
  `environment.work_units`, `model.declaration_records`,
  `model.sequence_maximum`, `model.derivation_facts`,
  `model.effective_declarations`, `model.dispatch_candidates`,
  `model.work_units`, `model.ancestor_steps`, `model.family_steps`,
  `admission.population_members`, `admission.work_units`,
  `admission.ancestor_steps`, `observation.input_bytes`,
  `observation.objects`, `observation.values`, `identity.input_bytes`,
  `i2.input_bytes`, `i2.nodes`, `i2.edges`, `i2.occurrences`,
  `i2.diagnostics`, `i2.work_units`, `i2.native_join_storage`,
  `accounting.integer_bits`, `accounting.decimal_digits`,
  `accounting.scale_expansion`, `accounting.text_input_bytes`,
  `accounting.text_scalars`, `accounting.normalized_scalars`,
  `accounting.unit_edges`, `accounting.value_occurrences`,
  `accounting.work_units`, `accounting.result_units`,
  `accounting.projection_bytes`,
  `dependency.libraries`, `dependency.import_edges`,
  `dependency.source_bytes`, `library.definitions`,
  `library.dependency_edges`, `library.artifact_bytes`,
  `library.single_artifact_bytes`, `intake.input_bytes`,
  `model_check.max_states`, `model_check.max_transitions`,
  `model_check.max_automaton_states` and `emit.output_bytes`, and, only in a
  request whose `ModelGraph` evidence carries a zone certificate,
  `certificate_check.max_certificate_edges`,
  `certificate_check.max_certificate_bytes` and `zone_check.max_check_work`.
  These entries set their corresponding recompile-stage, package-emission,
  accounting or replay-checker bounds; an omitted `accounting.*` entry retains the corresponding explicit member of `accounting_limits`, while other omitted bounds retain their published defaults. The three certificate-check entries
  bound that replay's re-check of the zone certificate, which stops at one of
  them as the item's own check does and settles `Stopped` naming the limit, its
  value and its setting; each omitted bound remains at its published default
  (FR-460). `replay.input_bytes` is not a `stage_limits` entry: the caller
  supplies it to the replay reader. Any other known setting, or an unknown
  name, is refused with `invalid_runtime_input`/`unknown-member` naming that
  exact entry before replay work.
- `results` — one ordered typed disposition per selected item, each item settled independently; every supplied argument value and every completed value is the FR-181 typed canonical form of its declared type, and a population argument names a supplied binding ([FR-550](../../functional/runtime/FR-550-carry-native-runtime-arguments-and-per-item-results-as-typed-canonical-values.md)).
  Supplied conversion/admission limit, input, cancellation, storage and
  capacity stops carry the typed `supplied` context below, never an
  evaluated-call limit record. An existing pre-call `InternalFault` instead
  retains the separate native fault route specified below.
- `replay` — present only on a replay request, and absent otherwise. It
  carries: the originating counterexample identity and expected originating
  verdict; the `ReplaySource` (`Witness` or `Input`, FR-197); the *replay
  target* (below); for a function request, `invocation`, the actual invocation
  document reference (the exact four identity labels `authority`, `identity`,
  `revision_namespace` and `revision` from FR-012), `observation`, the exact
  FR-207 `ObservationIdentity` supplied by the caller for the observation
  under which this replay reads values, and `arguments` keyed by
  parameter node id; the
  semantic profile selections; for a function request, `occurrence_key`, the failing node's
  occurrence key (`node_id`, `role`, `ordinal`, FR-322 `source_map` key); the proof bounds
  and declared domains carried from the obligation identity; the trace
  position; and the `backend` member (FSL ADR-013 O-19). No replay member is
  inferred from the package or from the non-replay properties above (QC-8).
  The invocation reference is the source identity used by FR-207 invocation
  binding roots; it is not `request_id`, the selected observation identity, or
  an identity reconstructed from the function target. `observation` is the
  independent identity used by FR-207 path roots. The producer takes it from
  the caller's selected observation and binds it to the observation selected
  by the replay source; it never derives or copies it from `invocation`,
  `request_id`, the package, or a function target. A missing or source-mismatched
  identity refuses the request before evaluation.

  For a function `Witness` or `Input` source, the independent observation
  selection is the invocation-document-to-pre-snapshot resolution specified
  by [FR-197](../../functional/ir-proof/FR-197-replay-backend-counterexamples.md#function-source-observation-selection).
  The source invocation's authority/identity pair selects its immutable
  invocation artifact, whose existing `pre.identity` reference selects the
  snapshot; the snapshot's declared pair is compared with
  `replay.observation`. This adds no source or request member. The document
  forms declare two labels and do not authenticate the invocation reference's
  revision labels; the existing four-label source/request equality and
  invocation path-root identity remain unchanged.

  For a function target, the selected `Witness` or `Input` source arm also
  carries its own `invocation` `DocumentRef`, the identity of the invocation
  represented by that transcript or assignment set. The request's
  `replay.invocation` SHALL equal that independently selected source
  reference exactly, across all four labels, before evaluation. This source
  member selects provenance only: it does not supply or replace function
  arguments, and the decoder does not derive it from the transcript,
  assignments, request id, snapshot, object environment or function target.
  A `frame_operation` or `state_clause` target has no `invocation` member on
  either the source arm or `replay`; a decoder refuses either member on those
  target arms. The two reference members are therefore present together only
  for a function target.

The *replay target* of a replay request is exactly one of three members, and
the others are absent (never `null`, an empty name or a placeholder):

- `function`: the selected function's `QualifiedName`, for the replay of a
  function's counterexample. Beside it, the optional member
  `function_owner` names the library that declares the function: the
  identity of one of the recompiled unit's direct imports, a non-empty
  string. Absent, `function` names a function the unit declares; present, it
  names a function of that library, which replay executes against the
  library's checked package, recompiled from the request's `dependencies`
  entry of that identity. The owner is part of the target and is never
  inferred from the name or from the `dependencies` list, because one name
  can be declared by the unit and by an imported library at once, and the
  two are different functions. `function_owner` is present only beside
  `function`;
- `frame_operation`: `{object, operation}`, `object` the `QualifiedName` of the
  object type, process or state machine that declares the operation and
  `operation` its `Identifier` ([FR-340](FR-340-checked-package-frame-location.md),
  [FR-342](FR-342-checked-package-operation-anchor-body.md)), for the replay of
  an operation's frame. A retained frame request SHALL use FR-336's separate
  `native-frame-replay/2` mapping with the fixed
  `accounting_identity` `filament.value.accounting/v2` and existing typed
  `WitnessEnvelope<FrameCounterexample>`. At retained-reader intake, the
  Driver SHALL refuse `native-frame-replay/1` as
  `invalid-request`/`unknown-format` (exit 20), before package resolution or
  backend selection. This transport does not make `native-replay/1` a frame
  entry or infer the family payload from its transcript. The Driver/Codegen
  retained reader resolves the request-owned operation/item independently of
  the envelope and calls the existing FSL
  frame executor; the producer-side constructor is unchanged;
- `state_clause`: the state clause's own declared `QualifiedName` (the
  clause's name, such as `VersionUnchanged`, never the name of the object
  type or operation it constrains), the clause being an invariant, a
  precondition or a postcondition ([FR-341](FR-341-checked-package-state-clause-body.md)), for the replay of a state clause's counterexample. A
  precondition or a postcondition of an operation is a state clause and
  selects by `state_clause`, not by `frame_operation`: the frame and the
  clause are two obligations of one operation, and the target names the one
  refuted. A declared claim that is not a state clause also selects by
  `state_clause`, by its own declared `QualifiedName`: a temporal clause, a
  state-graph claim and a hybrid claim (a temporal clause whose `over`
  parameter is typed by a `hybrid-decl`,
  [FR-193](../../functional/analysis/FR-193-analyze-continuous-hybrid-models.md)
  "Hybrid claims"). One member names every declared claim, because the
  claim's declared name is unique in its package's one claim namespace and
  the counterexample's own type tells the replay which check to run. A
  replay request whose `state_clause` names a hybrid claim carries the
  item's FR-331 `HybridCounterexample` as its witness payload, and, for an
  item refuted through an accepted FR-652 `validated-witness`, that
  certificate as the `replay` sub-member `certificate` (pointer
  `/replay/certificate`), in FR-652's closed `validated-witness` form; the
  executor replays its trace by FR-193 "Trace replay" against the
  recompiled claim and its hybrid model, checks the carried witness by
  FR-652 when exact replay cannot decide the trace, and its row is the
  `hybrid` arm ("Replay result rows"). `certificate` is present only on a
  request whose `state_clause` names a hybrid claim: the executor SHALL
  refuse it on any other request `invalid_runtime_input`/`unknown-member`
  at `/replay/certificate`, after decode and before recompile, and SHALL
  refuse a `certificate` whose `type` is not `validated-witness`
  `invalid_runtime_input`/`invalid-value` at `/replay/certificate/type`;
  a witness FR-652 rejects is not a refusal but a replay result, settling
  the row `inconclusive` as an absent witness does.

When the producer builds a replay request, the producer SHALL carry exactly one
of the three members. A frame request carries no `arguments` and no occurrence
key: the invocation and the frame's identity travel in the frame packet's own
payload, the single carrier of that identity (FSL FR-116, ADR-017 PF-4). A
state-clause request carries no `arguments` and no occurrence key either: the
observation the clause is evaluated over travels in the state-clause packet's
payload, and the clause's node and `claim` occurrence on that packet's
envelope (FSL FR-122).
The replay target is the one item a replay request selects and `results`
carries its one disposition; on a frame or a state-clause request `selection`
holds no entry for it, and a function request is otherwise unchanged.

The executor SHALL refuse a replay request, in this order and with the first
that applies:

1. at decode, before the byte-provision rule and any recompile: a request with none of
   the three members, `invalid_runtime_input`/`missing-member` at `/replay`; a
   request with more than one, `invalid_runtime_input`/`invalid-value` at the
   pointer of the last member present in the order `function`,
   `frame_operation`, `state_clause` (`/replay/frame_operation` for a request
   with `function` and `frame_operation`, `/replay/state_clause` for any request
   carrying `state_clause` with one or both other members); a frame or a state-clause request that carries
   `arguments` or an occurrence key, `invalid_runtime_input`/`unknown-member`
   at `/replay/arguments` or at `/replay/occurrence_key`; a request carrying
   `function_owner` with no `function`, `invalid_runtime_input`/`unknown-member`
   at `/replay/function_owner`; and a `function`
   request with no `occurrence_key`, `invalid_runtime_input`/`missing-member`
   at `/replay/occurrence_key`;
2. the resolution of the replay target against the recompiled package.

The executor SHALL resolve a `function` with no `function_owner` by
`QualifiedName` among the recompiled unit's own declarations. It SHALL
resolve a `function` with a `function_owner` among the declarations of that
library's recompiled checked package and SHALL NOT search the unit's own
declarations, refusing, before any argument join or call and with no charge:
a `function_owner` that is not one of the recompiled unit's direct imports,
a library the request carries in `dependencies` only as a transitive import
included, `missing_import`/`missing-selection` at `/replay/function_owner`
naming the owner and the unit's package; a name the library declares no
function for, `missing_declaration`/`missing-name` naming the target and the
library; and a function whose signature names a type of the library's own
package, so that no importing package can call it,
`ill_typed`/`operator-ineligible` naming the target. The `dependencies`
carriage rules above are unchanged: the owner is resolved among the direct
imports the recompile binds. The executor SHALL resolve a
`frame_operation` by FR-342's operation resolution, refusing: no declaration
named by `object`, or no operation member of that name, or an operation with
no frame node, `missing_declaration`/`missing-name` naming the target; an
`object` that names a node that cannot declare operations (a record value
type, an event type) or an operation it only inherits,
`invalid_model_binding`/`malformed-declaration` naming the target; and a name
that two supertypes expose, `ambiguous_declaration`/`ambiguous-name`.

The executor SHALL resolve a `state_clause` by declared name among the
recompiled package's state clauses and declared claims (temporal clauses,
state-graph claims and hybrid claims), refusing a name that declares none of
them, a function's name included, `missing_declaration`/`missing-name`
naming the target.

## Supplied-value phase amendment

This is the successor `filament.native-runtime/v2` envelope. The former `/v1`
format is unknown; no compatibility reader or alternate version is defined.
The closed validation, byte-provision/dependency precedence and replay-only
members are defined by this format. The authoritative producer/consumer reader
must implement and qualify this shape before claiming it is supported.

### Request ceilings

For a request that supplies function arguments, the effective typed `limits`
SHALL additionally carry `supplied: { admission_work_units,
conversion_work_units, numeric_magnitude_bits }`. All three members SHALL be exact unsigned 64-bit
ceilings, with no other members in this object. Admission bounds A; conversion
bounds H when witness/input conversion occurs. A direct call over already
constructed values does not consume H merely because its ceiling is carried.
Requests with no supplied-value phase retain their existing limit objects
and may omit `supplied`; a supplied-value request lacking an effective
applicable ceiling SHALL NOT be admitted with an unbounded or evaluator-derived
fallback. Zero admits zero logical units.

FSL FR-277 owns the A/H units and defaults; FSL FR-098 and FR-255 carry the
same names. The members are `supplied.admission_work_units` (A) and
`supplied.conversion_work_units` (H), each with the published default
16777216 units. Caller API omission SHALL be resolved from each field's own
published default into this complete effective wire object before
consumption and request identity calculation. Existing ScalarLimits and
population omission/default rules SHALL NOT change. A default is never
derived from the evaluation allowance, the population admission ceiling or
any stage setting.

`stage_limits` SHALL accept exactly the names listed in Field sources. The
separately supplied `replay.input_bytes` reader bound is not a `stage_limits`
entry. A recognized setting outside the listed set, an unknown setting or a
depth name SHALL refuse with `invalid_runtime_input`/`unknown-member` naming
the exact entry before replay work. Neither supplied field is in the accepted
set; placing it there SHALL refuse by its exact name before replay work.
Changing either effective supplied ceiling SHALL change request identity,
not package identity, with package/input/selection/options otherwise fixed. Holding
both effective ceilings and those other inputs fixed SHALL retain request
identity. Replay/non-replay structural separation is unchanged.

A and H SHALL each retain one cumulative budget across all supplied arguments
and nested helpers, using the original caller Cancel. One actual event has
ONE initiating owner: conversion-triggered FSV work spends H; direct/final
membership spends A, with final replay membership retaining the admission
budget already spent. Neither budget resets on entry/cache/helper/argument
boundaries, seeds the other, nor debits the evaluator Meter. FSL FR-098's
converted-node C and semantic occurrence limits remain per argument with
their original units and zero call-meter debit. Population admission is
independent and SHALL NOT be renamed or repurposed as A.

### Numeric magnitude bound

The `limits.supplied` object carries a third member,
`numeric_magnitude_bits` (B): an exact unsigned 64-bit count of bits, the
caller-owned finite magnitude bound for supplied Integer and Rational
admission, with the published default 4096 bits. It is the only carrier of B.
B is not `integer_bits` of `ScalarLimits` (an evaluation counter that keeps
its own meaning and its `u64::MAX` default), is not a FSL family check
constant, and is not declared per type or per argument. The effective wire
object is complete: `admission_work_units`, `conversion_work_units` and
`numeric_magnitude_bits` are its only members and all three are required on
the wire.

1. **Default.** B has the published default 4096, like A and H each has its
   own. Caller API omission SHALL resolve to 4096 in the complete effective
   wire object before consumption and request identity calculation. Nothing
   else derives B: not `integer_bits`, A, H, the evaluation allowance, the
   population ceiling, a stage setting, a declared type, or `u64::MAX`. A
   stated B, including 0, overrides the default exactly.
2. **Identity.** B is part of the effective `limits.supplied` object. A
   request that omits B and a request that states 4096 have the SAME request
   identity; a request stating any other B (4095, 4097) has a different
   request identity, not a different package identity. Two requests that state
   the same B with the other inputs fixed have the same identity.
3. **Malformed B.** On the wire, a missing `numeric_magnitude_bits`, or one
   that is not an exact JSON unsigned integer in u64 range (negative,
   fractional, above the u64 range, `null`, a string or any other type), or
   that appears in `stage_limits`, is a typed input refusal before
   consumption, as an incomplete or malformed `limits.supplied` object is.
4. **Omitted B.** An omitted B means the published default 4096; there is no
   separate unsupported outcome in this envelope. (A FSV-level caller that
   passes NO B to FSV supplied admission still receives FSV's typed
   `UnsupportedHelper { family: NumericDomain }`; that is FSV's own contract,
   outside this envelope.)
5. **Coverage, value-in-domain.** Every Integer or
   Rational operand of one value-in-domain comparison is checked against B
   after the initiating event is charged and before that comparison runs, in
   this order, the first operand over B deciding. Integer: `value`, `lower`,
   `upper` (3 operands). Rational (a numerator interval plus a denominator
   interval, FSV `RationalDomain`): `value-numerator`, `value-denominator`,
   `numerator-lower`, `numerator-upper`, `denominator-lower`,
   `denominator-upper` (6 operands). An operand's size is the bit length of
   its absolute value, with zero counted as ONE bit (QSpec
   `proposals/filament-v1/definitions/value-accounting.md`, `bits(x)`, "zero is
   one"; filament-exact FR-380 Inputs: zero has magnitude length one). Every value
   therefore has bit length at least 1: B = 0 admits no operand and B >= 1
   admits zero. An operand is within B when its bit length is at most B; at
   the default, a value of 4096 bits is admitted and a value of 4097 bits is
   refused. B applies in whichever phase initiates the comparison, and a
   declared endpoint is checked against B like a supplied value. The bounded
   kernel helper exists under filament-exact FR-380, and the FSV caller exists.
6. **Coverage, type-link comparison (NORM).**
   FSV FR-109 "Nested retained type": type-link comparisons carry input-sized
   numeric data. The `type-comparison` event (one compared pair of chain
   links) is charged first; then, before the endpoint equality runs, every
   numeric endpoint of the pair is checked against B by the same bit-length
   rule (zero is one bit). For an Integer type-to-type comparison there are 4
   operands: `type-link-expected-lower`, `type-link-expected-upper`,
   `type-link-actual-lower`, `type-link-actual-upper`. For a Rational pair
   there are 8: each of those four names with a `-numerator` and
   `-denominator` suffix on the matching interval, checked in the order
   expected, then actual, numerator interval before denominator interval,
   lower before upper. For a Decimal pair there are 4:
   `type-link-expected-lower-coefficient`,
   `type-link-expected-upper-coefficient`,
   `type-link-actual-lower-coefficient`,
   `type-link-actual-upper-coefficient`, each the coefficient of the named
   Decimal endpoint, checked in the order expected, then actual, lower before
   upper (a Decimal endpoint's scale is not a bounded operand). The first
   over B stops ON the charged `type-comparison` event with the same `limit`
   cause below, `event: type-comparison`. The bounded cancellable
   type-to-type equality helper and its FSV caller exist and implement this
   rule for Integer, Rational and Decimal pairs, with tests over every
   endpoint.
7. **Over B.** An operand above B yields the `limit` cause below with
   `field: supplied.numeric_magnitude_bits`, `limit_kind:
   numeric_magnitude_bits`, `limit` = B, and an `operand` member naming the
   operand from the lists above (type-link operands carry the `type-link-`
   prefix). The row's definitions hold unchanged. B is a per-operand
   magnitude bound with no cumulative counter, so its owning counter's
   successful prefix is the context member `consumed` = 0, `next_charge` = the operand's bit
   length (the denied amount) and `counter` = consumed + next_charge = the
   same bit length. The stopping event is reported in `event`
   (`value-visit` or `type-comparison`) and the initiating owner in `phase`.
   The disposition is that of an A/H limit denial (`incomplete`; replay
   `inconclusive`/`NoValue`). The numeric comparison is not performed, so no
   operand is compared, truncated or widened and no unbounded continuation
   exists.
8. **Budgets and order.** The size checks charge no A or H unit of their own
   and the evaluator Meter nothing. The initiating event is charged first
   (FSV FR-109: poll and request one unit when ValueVisit, or the type
   comparison, is requested; only after a successful charge perform it), then
   the qualified helper runs under that one logical event (filament-exact FR-380
   Behavior 6 / AC-6). For the value path the comparison is at most two
   Integer comparisons (Integer) or four (Rational) of at most B bits. An
   over-B operand stops on that charged event: the A (or H) budget spend of
   the initiating phase INCLUDES that one event, and no separate preflight
   seam exists and the helper never runs before the event's charge. Neither
   budget resets or is refunded.

Qualification: a B check discharges the "actual finite operand bounds" premise
of FSL FR-277 AC-6 and FSV FR-109 AC-7 for Integer and Rational value-in-domain
membership once its reviewed typed mapping exists, and for type-link
comparison, which the type-link helper and its FSV caller now provide. It does
not qualify Decimal value-in-domain membership, temporary storage,
cancellation response or typed mapping.

Rationale: B lives beside A and H because `limits.supplied` is the closed
caller-owned pre-call carrier that never derives from evaluation limits;
`integer_bits` is an evaluator counter whose default is `u64::MAX`, so reusing
it would inherit that default or let evaluation limits bound admission. B has
a published default because FSL FR-277 requires every enforced bound to be a
caller limits field with a published default; omission therefore normalizes
into request identity as for A and H. An over-B operand reuses the catalogued
`limit` cause with a new field name and an `operand` locator instead of a new
cause arm or code, and reports the stopping event and magnitude in the fields
the row already defines. Conversion-time numeric leaf materialization is not
bounded by B here.

### Pre-call result context

For an observed supplied-phase limit, input, cancellation, storage or capacity
stop, the affected ordered result SHALL carry exactly this closed context
in `supplied`. Existing `InternalFault` stops are outside this five-arm
context and SHALL use the separate native fault route below:

`{ phase, parameter, event, locus, consumed, cause }`.

- `phase` SHALL be `admission` or `conversion`, the actual initiating owner.
- `parameter` SHALL be the zero-based declared parameter position, or `null`
  only when genuinely unavailable. Replay arguments remain keyed by parameter
  node id; this context does not change those request keys.
- `event` SHALL be the actual owning logical event: one of `value-visit`,
  `type-comparison`, `child-scheduling`, `descriptor-query`,
  `witness-preflight`, `witness-materialization`, `converted-node` or
  `value-occurrence`. The first four use FSV FR-109's definitions/order;
  type comparison is exactly ONE compared PAIR OF chain LINKS including the
  initial pair, with no extra entry. The other events/counters use FSL
  FR-098, not new semantic ChargePoints. Cancellation outside a scheduled
  event has `event: null`, not a fictional step.
- `locus` SHALL preserve the owning producer's actual typed input/value/source
  locus, or `null` when unavailable; no fabricated empty path/span.
- `consumed` SHALL be the exact u64 successful prefix of the owning counter:
  cumulative for A/H, per argument for C/occ. It never includes a denied step.
- `cause` SHALL use one of the closed forms below. These are envelope
  distinctions, not new kernel/native catalog code spellings.

| Cause form | Required meaning and payload |
| --- | --- |
| `{ kind: limit, limit_kind, field, limit, next_charge, counter }` | Actual pre-call bound denial. `field` names the actual owning caller field; `limit_kind` is its counter, `limit` its configured u64 ceiling, `next_charge` the exact nonnegative denied amount. For A/H it is one. For `supplied.numeric_magnitude_bits` the cause also carries `operand` and no other limit cause does; the supplied-context member `consumed` (not a cause field) is 0 and `next_charge` and `counter` are the operand's bit length (see Numeric magnitude bound rule 7). `counter` is the checked attempted count, or the explicit tagged value `{overflow: true}` when counter representation overflows. No narrowing/wrapping; the denied A/H event is unperformed/unspent (an over-B numeric operand instead stops on its charged initiating event, see Numeric magnitude bound rule 8). |
| `{ kind: input, native }` | Actual invalid kind/domain/member input with original FSL InputRefusal/FSV membership cause and provenance, never a fabricated limit or failed predicate. |
| `{ kind: cancelled, native }` | Original caller Cancel cause and provenance, including Requested vs Deadline where observed; never a fresh token or work exhaustion. |
| `{ kind: storage, native, requested, unit }` | Actual allocator denial at fallible reservation before mutation. Preserve the measured request exactly and its native `bytes` or `additional-elements` unit; do not convert the amount into work units. |
| `{ kind: capacity, native }` | Actual checked representation-size/capacity failure, distinct from allocator denial and cumulative counter overflow; preserve its original operation and measured quantities where available. |

`native` SHALL be the original CLOSED typed cause/provenance from the selected
owning producer contract: its interface/stage, diagnostic catalog/code/cause
when applicable, and actual payload. It is not an untyped map, an English
message or a newly guessed kernel variant. QSL-675 FR-090/096 and FSV FR-109
own those payloads; this envelope embeds their reviewed typed form without
renaming native fields or reclassifying a declaration EnvironmentFailure/Stop
as supplied membership. An unavailable native variant/serialization mapping
blocks qualification of that dependent cause arm; it is not a new runtime
unsupported or unavailable-mapping error. This amendment supplies envelope
placement, not a private export or an invented source API.

A limit has disposition `incomplete` (replay: `inconclusive`/`NoValue`
with the phase-marked pre-call limit record); invalid supplied input retains its
existing typed refusal; actual cancellation/storage/capacity retain the
owning operation's existing typed failure classification, with this phase
context. No new blanket `failed` classification is selected for those causes.
A pre-call stop SHALL yield no partial admitted value/replay agreement and
report zero semantic evaluation consumption, with no evaluated FunctionCall
or fabricated accounting event descriptor. Replay preserves FSL's inconclusive/NoValue
settlement for a pre-call limit and the distinct existing invalid/cancel/
storage/capacity boundaries. Input byte/dependency/recompile refusals retain
their existing precedence and are not wrapped as supplied-phase work.

`supplied` SHALL be absent on evaluated semantic outcomes. An evaluated
accounting stop carries the complete closed `filament.value.accounting/v2`
stop descriptor: `accounting_identity`, `cause`, `event`, `consumed` and the
complete `paid_snapshot`, plus exactly the fields for its cause arm. A budget
denial includes `counter`, `configured_bound`, `setting`, `next_charge` and
`attempted`; cancellation includes `limit` equal to `consumed` and no next
charge; injected denial carries no budget fields. A pre-call limit uses the
separate envelope context above and SHALL NOT instantiate an evaluated stop
record. No reader may fabricate a kernel event, omit its phase provenance or
count A/H/C as evaluator work. Result identity includes the complete actual
typed disposition and supplied context when present.

### Existing pre-call fault route

An existing `ReplayRefusal::Fault(InternalFault)` detected during conversion
SHALL remain a native internal-failure result, not a sixth `supplied.cause`
arm. Its result SHALL omit `supplied` and preserve the original fault
diagnostic, stage, invariant identifier and typed provenance. Replay SHALL
retain its existing `TerminalValue::Failed` classification and unavailable
replay basis, not an ordinary InputRefusal/Inconclusive settlement. The
absence of `supplied` does not imply evaluation occurred: the original
detecting operation and stage SHALL retain its pre-call origin.

This explicitly preserves the converter's FSL-owned `replay` faults naming
`converted-payload`, `converted-slots`, `converted-elements` or
`one-converted-argument`. These retain their own identifiers, not a received
kernel CheckedInvariantCause, an input error, capacity denial or an evaluated
invariant. The receiving mapping SHALL NOT synthesize a kernel payload or
replace the detecting stage/invariant. A received typed kernel fault, when
actually present, retains its distinct original typed provenance under
FSL FR-096; no blanket conversion to a FSL-owned fault is permitted.

Fault propagation SHALL add no meter event or fault-specific helper debit,
perform no later conversion/evaluation/result retention, and return no
partial value or replay agreement. Earlier actual successful helper spend
SHALL NOT be reset/refunded; semantic evaluation consumption for a
pre-evaluation conversion fault remains zero. A genuine evaluated fault
retains its actual prior semantic charges instead. No mandatory evaluated
event descriptor or FunctionCall is fabricated for the pre-call fault.
The original native typed fault serialization remains its owning reviewed
contract, not an opaque map or newly invented cause/field here. Qualification
of that binding is separate from preserving the fault route: inability to
serialize it cannot justify coercion into one of the five supplied arms.

### Qualification prerequisites

Every supported supplied path SHALL satisfy FSL FR-277 AC-6 / FSV FR-109
AC-7: authoritative helper operation, actual finite input/operand bounds,
finite work AND peak temporary storage, original-Cancel response boundary,
fallible reservation where needed and reviewed native typed mapping. Logical
event counts alone do not prove these premises. Cold/warm caches retain
identical counts/first denial for identical input/environment/nonzero incoming
budget. Checked representation overflow and reservation denial are distinct.
After removing a storage denial, retry SHALL retain the already-successful
budget prefix and original Cancel, with no reset/refund. Its fresh comparison
attempt SHALL use identical input/environment and the SAME initial nonzero
already-spent prefix. Independently enumerated retry/fresh logical sequences
SHALL agree in cumulative spend and first-denial record at one-less, and
membership result/spend at exact ceiling; membership equality alone is not
the oracle. No denied reservation/event is spent and no partial state survives.

Missing proof is an implementation qualification BLOCKER, not any fabricated
invalid/limit/storage/unsupported result. Decimal requires reviewed IR-718
SPEC capability implemented through IR-719 and actual typed integration;
the tiny [0,100], coefficient 1 at scale 0, min/max scale 2 allocation
falsifier remains required. Positive Decimal replay remains mandatory once
enabled. Future union requires the reviewed public declaration/member/helper
baseline after IR-713. The unchanged QSL-503 full 10,000-level fixture, its
29,998/29,999 occurrence and 39,996/39,997 evaluator controls remain with
FSL TC-830/831/906, not replaced or qualified by this envelope proposal.

## Replay result rows

A replay's `results` document holds one row per replayed item: the FSL
FR-072 replay result in its wire spelling. A row is a closed JSON object
whose `arm` member names which of the seven replay-result arms it is, and
whose other members are exactly that arm's. Every arm is spelled, because a
replay's outcome document carries its rows unchanged (FSL FR-286) and its
text renders each row's `arm` and `settlement` (FSL FR-865): a row that could
not be written would leave a replay that ran with no result to show. A
writer SHALL write each arm's members and no other; a reader SHALL refuse a
row with an unknown `arm`, a missing member or an extra member.

Members every arm carries:

- `arm`: `witness`, `input`, `observed-temporal`, `model-graph`,
  `protocol-analysis`, `hybrid` or `refinement`.
- `settlement`: the arm's own settlement. `witness`, `observed-temporal`,
  `model-graph`, `protocol-analysis`, `hybrid` and `refinement` settle
  `reproduced-with-evaluated-witness` or `inconclusive`; `witness`, `model-graph`,
  `hybrid` and `refinement` also `incomplete`, and `hybrid` also
  `reproduced-with-validated-witness` (FR-652); `input` settles `reproduced-without-witness`,
  `inconclusive` or `incomplete`, never `reproduced-with-evaluated-witness` (FSL FR-072).
- `category`: the FSL ADR-013 O-16 category in its wire spelling.

Arm members:

| `arm` | Members beside `arm`, `settlement` and `category` |
| --- | --- |
| `witness` | `value` (the Boolean evaluated value, or `null` when the replay completed none); `charges` (the FR-336 `ScalarLimits` object); `resolved_regions` (ordered source regions); `record` (the FR-351 separating-witness record, or `null`); `disagreement` (present exactly when `settlement` is `inconclusive`: the typed cause, `kind` `verdicts`, `no-value`, `witness` or `hybrid-trace`, with its `proved` and `replayed` verdicts); `limit` (present exactly when an accounting stop occurred: the full closed v2 stop descriptor, including its fixed identity, cause, event and paid snapshot); `semantic_incomplete` (present exactly when the replay stopped on an admitted semantic-incomplete outcome, which settles `incomplete`; an accounting stop settles `inconclusive` for `witness` and `input` and carries `limit`, never `semantic_incomplete`: the semantic-incomplete `code`, `cause`, `fields`, `location` and FR-207 `value_path`, retaining their typed source values); `supplied` (present exactly for a pre-call stop: the "Pre-call result context" object) |
| `input` | the `witness` arm's members, with `record` always `null` |
| `observed-temporal` | `position` (the packet's trace position, decimal ASCII with no leading zero); `outcome` (the typed temporal outcome, spelled as FR-352's `disposition.temporal` row of its kind, with that row's members beside `kind` except `counterexample`, which a replay row never carries because the packet it replays is the counterexample: `holds`, `violated`, `undefined`, `insufficient-data`, `pending`, `missing-fairness-premise`, `incomplete` or `window-limit-reached`, with the exception below); `undefined_locus` (the `FormulaNodeId` of the first atom observed undefined, as a bare JSON number, or `null`); `parity` (present exactly when `settlement` is `inconclusive`: `{expected, expected_position, actual_locus}`, `expected` `{"kind": "formula"}` or `{"kind": "undefined-evaluation", "locus", "cause"}`, `actual_locus` the `FormulaNodeId` of the first atom the replay observed undefined, as a bare JSON number, or `null`); `charges`; `limit` (as for `witness`) |
| `model-graph` | `evaluated_predicates` (ordered `{role, value}` objects, `role` `target`, `from` or `to`, `value` Boolean, in evidence evaluation order); `closure_nodes` (decimal string or `null`); `first_target` (the unpadded base64url state key of the first target state of a replayed trap closure, or `null`); `disagreement` (present exactly when `settlement` is `inconclusive`: the typed cause, as for `witness`); `limit` (present exactly when `settlement` is `incomplete`: `{limit, value, setting}`, FR-394's `limit-reached` members, with `limit` the stopped limit's name, `value` its configured bound as a decimal string, and `setting` the name of the request limits member that raises it, for example `{"limit": "max_states", "value": "1", "setting": "model_check.max_states"}`) |
| `hybrid` | `replay` (FR-193's replay object `{"static": s}` or `{"static": s, "exact": e}`, with `e` also `{"outcome": "reproduced"}` when exact replay reproduced the trace); `counterexample` (present exactly when `settlement` is `reproduced-with-evaluated-witness`: the `HybridCounterexample` exact replay reproduced, its `kind` the replay's own; or `reproduced-with-validated-witness`: the request's `HybridCounterexample`, whose `validated-witness` the replay accepted again by FR-652, since exact replay cannot decide it); `disagreement` (present exactly when `settlement` is `inconclusive`: FSL FR-450's `{"cause": "hybrid-trace", "disagreement": {"type": "not-reproduced"` or `"not-exact", "counterexample": ...}}` with the request's complete counterexample); `limit` (present exactly when `settlement` is `incomplete`: `{limit, value, setting}`, `limit` `work_units`, `value` its configured bound as a decimal string and `setting` `accounting.work_units`) |
| `protocol-analysis` | `disagreement` (present exactly when `settlement` is `inconclusive`: `{"kind": "walk", "reason": R}`, `R` one of `unknown-choice`, `not-must-merge`, `step-not-successor`, `action-mismatch`, `wrong-branch`, `not-the-stated-divergence` and `cut`, with `port`, the FR-433 port reference `{"node": <CheckedNodeId>, "port": "enter"` or `"exit"}`, for `step-not-successor` and for no other reason) |
| `refinement` | `target` (`{"refinement": N}`, the selected refinement declaration, never a state-clause name); `disagreement` (present exactly when `settlement` is `inconclusive`: `kind` `verdicts` or `no-value` with its `proved` and `replayed` verdicts, or `kind` `failure` with `expected` and `recomputed`, two different failure objects of the closed list under "Refinement failure disagreement", and no `proved` or `replayed` verdict; `kind` `witness` and `hybrid-trace` are refused); `limit` (present exactly when `settlement` is `incomplete`: `{limit, value, setting}` as for `model-graph`) |

- A `witness` or `input` row whose `settlement` is `incomplete` has `category`
  `incomplete`; its `value` is `null`. Its semantic-incomplete payload is
  separate from an accounting `limit` and the two are mutually exclusive.
- A `model-graph` or `hybrid` row's `category` is `success`, `inconclusive`
  or `incomplete` with its settlement, a `hybrid` row's `success` also for
  `reproduced-with-validated-witness`; a `protocol-analysis` row's is `success`
  for `reproduced-with-evaluated-witness` and `inconclusive` otherwise; a
  `refinement` row's is `success` with `reproduced-with-evaluated-witness`,
  `inconclusive` with `inconclusive` and `incomplete` with `incomplete`; an
  `observed-temporal` row's is its `outcome`'s FR-352 category.
- An `observed-temporal` row's `outcome` departs from FR-352's row in one
  kind, because a replay row is read standalone, without the
  counterexample or the run result beside it. An `undefined` outcome is
  `{"kind": "undefined", "position", "reason"}`: it drops `counterexample`
  and carries `reason`, the undefined value's catalogued reason (the reason
  FR-352's `outcome` gives an `undefined` row), spelled as the
  counterexample's undefined-evaluation envelope spells its `cause`
  (FR-364), so a reader learns why the formula was undefined from the row
  alone. A `window-limit-reached` outcome is FR-352's row, which has the
  `model-graph` `limit` shape: `limit` is `max_window_values`, `value` the configured bound as a
  decimal string and `setting` `monitor.max_window_values`, the request
  limits member that raises it (FSL FR-255).
- Inside `outcome`, `position`, `count` and `min_count` are unsigned JSON
  integers, as in FR-352; `undefined_locus`, `actual_locus` and a
  `formula_node` locus are bare JSON numbers. The row's own `position` and
  `parity.expected_position` are decimal strings with no leading zero, as
  the replay packet's trace position is written.
- The `model-graph`, `protocol-analysis` and `refinement` arms carry no
  `charges`: their replays run under the model-check limits a `limit` names,
  not the scalar accounting meter.

### Refinement failure disagreement

The native refinement replay result (FR-379 "Native replay result") projects
onto the `refinement` row as follows. `RefinementReplayOutput` `status`
`reproduced-with-evaluated-witness` is `settlement` the same; `inconclusive`
is `settlement` `inconclusive`, with the native `cause.cause` renamed
`disagreement.kind` (`verdicts`, `no-value` or `failure`, its other members
unchanged); `stopped` is `settlement` `incomplete`, with the reached limit
written as `limit` `{limit, value, setting}`; `target` is copied.

A `failure` disagreement carries `expected`, the failure the counterexample
records, and `recomputed`, the failure the replay completed and derived
instead. The pair is written only when a replay completed and recomputed a
failure that is not the recorded one. Where replay recomputes no failure it
stays `verdicts` with `replayed` `success`; where it completes no value it
stays `no-value`; a budget stop stays `incomplete`; a replay whose record is
equal to the recorded one but whose witness trace differs stays `verdicts`,
never `failure`.

Each of `expected` and `recomputed` is one closed object whose `kind` is one
of the following, with exactly the listed members and no other. `initial` and
every `position`, including `where.position`, are `U64String` as in
FR-379-AC-14: a canonical unsigned 64-bit decimal string, `0` or
`[1-9][0-9]*` not above 18446744073709551615, never a JSON number; a reader
refuses a numeric, non-canonical or overflowing value. The liveness kinds carry
no `position`. A `transition` is FR-181's source transition identity
`{type, operation, receiver, arguments}` as FSL `shared_wire/transition.rs`
writes it, a reference's `identity` being the lowercase hexadecimal of the
UTF-8 bytes of the object identity. A `row` is the one string FSL writes for
a mapping row: `field <type> <field>`, `object <type>`,
`argument <operation> receiver`, `argument <operation> parameter <i>` or
`history <type> <field> <operation>`, each declaration in its declaration
identity text (FSL `outcome/counterexample.rs`, `mapping_row`):

| `kind` | Members beside `kind` |
| --- | --- |
| `initial-not-abstract` | `initial` |
| `stutter-changed`, `no-abstract-match` | `position` |
| `abstract-step-rejected` | `position`, `transition` (as above), `cause` (`{"kind": "precondition", "clause": C}`, `{"kind": "frame", "code": CatalogCode}` or `{"kind": "postcondition"}`) |
| `abstract-clock-guard` | `position`, `operation` |
| `abstract-time-invariant` | `position`, `model` |
| `undefined` | `position`, `row` (as above), `where` (without `transition`), `reason` |
| `undefined-contract` | `position`, `clause`, `where` (with `transition` when the undefined clause is a transition guard), `reason` |
| `divergence` | `constraint` (the closed `Fairness` shape, or `null`), `protocol_class` (string or `null`) |
| `abstract-unfair`, `hidden-unfair` | `constraint` |
| `refusal-not-permitted` | `position`, `label` (`{step, binder: [{field, value}]}`, the closed `ObservationLabel`, `value` in its FR-181 canonical form) |
| `terminal-success-mismatch` | `position`, `direction` (`concrete-only` or `abstract-only`) |

For `undefined` and `undefined-contract` the encoding is lossless over what
replay compares. `where` is `{position, state_key, locus, transition?, time?}`:
the FR-379 `where` of an undefined evaluation, `position` the failure's own
position, `state_key` the concrete state key in the unpadded base64url
spelling the counterexample uses, `locus` the locus of the expression that has
no value; `transition` is present exactly on an `undefined-contract` whose
undefined clause is the guard of a guarded transition (a `transition` as
above) and is refused on `undefined`, and `time` is present exactly over a timed subject
(`{stamp, clocks}`, exact rationals in the timed-point spelling). `reason` is
the catalogued undefined reason in its FR-352 spelling. `undefined_locus` is
the `locus` member of `where`, not a separate member.

Comparison is member by member: the row or clause, `position`, `state_key`,
`locus`, `transition`, `time` and `reason` for the two undefined kinds;
`transition` by canonical transition identity; `clause`, `operation`,
`model` and `protocol_class` byte for byte; `constraint` by its canonical
form; a `label` by `step` and the ordered effective `binder` fields with
`value` equal in canonical JSON; and every other member exactly. Two failures
are the same only when `kind` and every member agree; the same `kind` with one
member different (same position and a different rejection cause, the same
lasso kind and a different constraint, `undefined` rows of equal row and
position differing only in `reason`, `state_key` or `time`, or
`undefined-contract` failures of the same clause differing only in two
distinct valid guarded `transition` values) is a legal pair. A lasso failure
is derived in two separate steps. Strong versus weak fairness decides whether
the constraint is violated: a strong constraint is violated when enabled at
some mapped state of the fair loop and taken by no edge, a weak one when
enabled at every state and taken by none (FSL FR-899). The kind is then
selected independently: a loop of only stutter steps, including a fair
concrete terminal stutter, is `divergence` (FR-379), a loop that takes abstract
steps is `abstract-unfair`, and a hidden-candidate graph with no cycle
satisfying `F_A` is `hidden-unfair`.

A strict reader SHALL refuse, `invalid_result` at `/disagreement`, a `failure` whose
`expected` and `recomputed` are equal, with either missing, with a member
missing or extra on the pair or on a failure object, with a member of another
variant (for example `position` on `hidden-unfair`, `constraint` on
`stutter-changed`, `transition` on an `undefined` mapping row, or a `where`
with a missing or extra member), with a `transition` on an `undefined` mapping
row, with an unknown `kind`, or with a `proved` or `replayed` member. It SHALL
refuse an `undefined` or `undefined-contract` member whose `where.position`
differs from its `position`, `invalid_result` at
`/disagreement/expected/where/position` for `expected` and at
`/disagreement/recomputed/where/position` for `recomputed`. A `failure` disagreement is accepted only on a
`refinement` row; a `witness`, `input`, `model-graph`, `hybrid` or
`protocol-analysis` row carrying one is refused, and a `refinement` row with
`disagreement.kind` `witness` or `hybrid-trace` is refused.

## Outcome-to-verdict map

QSpec fixes the replay outcome-to-verdict map once per FSL ADR-013 O-16
category (FND-009; QC-8); no request instance selects or overrides a
category's verdict.

- When a replay outcome is settled, the producer SHALL apply the verdict
  fixed for the outcome's FSL ADR-013 O-16 category.
- The producer SHALL settle no agreement for an `Undefined` outcome or for
  a refused `FamilyOutcome` (its `Refused` case, FSL ADR-011 #209 FND-008
  S6a stage), regardless of the `replay` property's expected originating
  verdict.

## Identity and validation

Two requests are equal exactly when every semantic input and limit is equal, compared componentwise, and two results exactly when their canonical per-item results are also equal. Neither `request_id` nor any result identity is computed from those members.
The request/report format is `filament.native-runtime/v2`. It carries the one
logical accounting mechanism and its new stop records. The former `/v1`
format string is unknown. Unknown format strings, missing required members,
duplicate keys, out-of-domain values and non-canonical encodings refuse before
consumption.

## Single accounting format

There is no accounting policy selector, caller default or policy association
join. The generic corpus `ReplayRequest` has no accounting identity or policy
member; its checked package carries FR-322's required fixed root
`accounting_identity` equal to `filament.value.accounting/v2`, binding the
request to the single accounting contract. The native-runtime v2 format itself
identifies the one accounting mechanism. An extra `accounting_policy` member
is refused as unknown by the closed request schema. A request or result using
the former `/v1` string is refused as unknown format before consumption.
The request's package, inputs, recordings and evidence are validated under
their own typed contracts; no member presence or numeric limit value selects a
different accounting schedule. Logical denials use the new public stop record.
Physical failure keeps its existing typed error with no added snapshot field.
After failure, the owning account's `snapshot()` read returns the eleven
consumed-counter fields with the prior committed grants unchanged.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-323-AC-1 | Every selected item yields exactly one value, false/violation, refusal, undefined, incomplete or failed disposition; `undefined` is its own disposition carrying its reason and locus. Evaluator invariant failure remains `runtime_invariant`/`established-invariant-broken`; an actual constructor/input-boundary fault retains QSL-675's reviewed original fault provenance and is not relabelled a failed evaluation. Supplied input, cancellation, storage and capacity stops retain their owning typed classifications, not a newly invented invariant fault. | Analysis |
| FR-323-AC-2 | Replay uses the same evaluator and inputs rather than a generated-oracle shortcut. | Analysis |
| FR-323-AC-3 | Missing anchors, exhausted limits and false predicates remain distinct. | Analysis |
| FR-323-AC-4 | The outcome-to-verdict map assigns one verdict per FSL ADR-013 O-16 category, fixed independently of any request; an `Undefined` outcome and a refused `FamilyOutcome` never settle agreement. | Test (TC-273) |
| FR-323-AC-5 | A replay request's `byte_provision` supplies every source and definition input the replay recompiles, each located by the `{authority, identity}` its lock `sources` entry names, and every domain-package document, an entry of the ordered provision located by the identity it declares; the executor reads no recompilation input by path, environment variable or search location. Before any recompile, a named input the provision does not carry refuses `missing_import`/`missing-selection` naming the requested `{authority, identity}`, or the requested domain-package identity, and the `package` member that names it; a second domain-package document under one package-identity key is a duplicate definition and refuses `invalid_package`/`conflicting-definition`, including identical bytes, as AC-25 requires. Invocation and snapshot provenance artifacts instead follow FR-197-AC-26's separate kind-qualified artifact policy. | Test (TC-277) |
| FR-323-AC-6 | A replay request's `replay` property carries the `ReplaySource`, the replay target (`function`, `frame_operation` or `state_clause`), for a function request arguments keyed by parameter node id, the semantic profile selections, for a function request the failing node's occurrence key, the proof bounds and declared domains, the trace position and the `backend` member; a non-replay request carries no `replay` property. | Test (TC-278) |
| FR-323-AC-7 | A replay request's `package` is the proved checked-package document, whose lock `sources` are the proved package's own, and the request carries one `dependencies` entry per identity in its derived closure, in ascending UTF-8 identity order, each carrying that dependency's `identity` and own lock `sources`, including transitive-only dependencies. The executor refuses by the first rule of its order: swapped or repeated entries `invalid_package`/`invalid-value` at `/dependencies` before any recompile; an entry whose source shares the authority and identity of another source `invalid_package`/`conflicting-definition` naming both; a removed entry `missing_import`/`missing-selection`; an entry no import in the dependency tree reaches `invalid_package`/`invalid-value`. An edit removing an export the proved package calls instead refuses in the recompile, `missing_declaration`/`missing-name`. None yields a result. | Test (TC-277) |
| FR-323-AC-8 | A replay request's `stage_limits` accepts exactly the names listed in Field sources (the three certificate-check names only in a request whose `ModelGraph` evidence carries a zone certificate; any other replay refuses them as any other recognized setting), applies each value only to its corresponding recompile-stage, package-emission, accounting or replay-checker bound; an omitted `accounting.*` entry retains its explicit `accounting_limits` member, and any other omitted bound retains its published default; `replay.input_bytes` is supplied to the replay reader and is not a `stage_limits` entry. Any other recognized setting, unknown setting or depth name refuses `invalid_runtime_input`/`unknown-member` naming the exact entry before replay work. | Test (TC-426) |
| FR-323-AC-9 | Withdrawn: the replay comparison of the recompiled checked package with a supplied one is removed; replay recompiles the supplied inputs and uses the result. | Withdrawn |
| FR-323-AC-10 | Applicable replay/non-replay requests carry complete effective u64 `limits.supplied` A/H ceilings and B (AC-15), independent of unchanged ScalarLimits, PopulationAdmissionLimits and per-argument C/occ. Zero permits no event; either changed ceiling changes request identity. Supplied fields in `stage_limits` refuse before stages run. No absent ceiling borrows evaluator/population/stage work; a ceiling omitted at the caller API resolves to its own published default 16777216, while a wire `limits.supplied` object that is incomplete or malformed refuses before consumption. | Test (TC-278) |
| FR-323-AC-11 | A supported fixture's independently enumerated A/H event sequence denies at zero/one-less and completes at exact ceiling when other bounds fit. Its actual pre-call limit result preserves supplied phase, parameter/locus, actual event, configured ceiling, successful prefix, denied amount and checked attempted count/overflow, with zero evaluation consumption and no fabricated kernel event stop. Its evaluated counterpart retains the full closed accounting stop descriptor and paid snapshot without supplied context. | Test (TC-278) |
| FR-323-AC-12 | Actual supplied invalid input, original caller cancellation, fallible storage denial and checked representation capacity failure preserve their distinct reviewed native typed cause/provenance; storage reports the real request in native bytes/additional-elements, not a work limit. Paired identical input/environment/nonzero-budget cold/warm runs preserve count and first denial; nested/multiple arguments neither reset nor double debit. After removal of storage denial, retry retains the successful prefix/original Cancel and matches a fresh attempt with identical input/environment and the same initial nonzero spend: independently expected cumulative spend/result at exact and first-denial record at one-less, without reset/refund or partial state. Malformed/unknown/mixed-origin context refuses interpretation, never a successful or guessed native cause. | Test (TC-278) |
| FR-323-AC-13 | Qualification of each supplied helper/cause arm identifies actual input/work/peak-storage/Cancel/fallible-route premises and reviewed typed mapping. Omitting any premise blocks qualification without creating a runtime unsupported/error result. Decimal remains a mandatory positive path once IR-718/IR-719 capability and typed integration enable it; its tiny allocation falsifier and future union baseline remain explicit prerequisites, not proof from numerical hypotheses. | Analysis (TC-278 RE-21) |
| FR-323-AC-14 | An existing typed replay conversion InternalFault supplied at its owning seam retains Failed/internal-failure classification, actual replay stage/invariant/provenance and unavailable basis, with supplied context absent, no ordinary InputRefusal/Inconclusive coercion, no synthetic kernel payload and zero semantic consumption/no added mapping charge. Compare with an ordinary input refusal and a genuine evaluated fault retaining its earlier charges. A five-arm-only serializer that drops/coerces the pre-call fault fails the control; original successful helper prefix is not reset/refunded. | Test (TC-278) |
| FR-323-AC-15 | A request's `limits.supplied.numeric_magnitude_bits` B (published default 4096; omitted resolves to it, so omitted and stated 4096 have the same request identity and 4095 or 4097 differ) admits a supplied Integer and Rational whose value and every value-in-domain operand (3 Integer, 6 Rational) have bit length at most B, with zero counted as one bit, so B = 0 admits nothing; at the default a 4096-bit operand admits and a 4097-bit operand refuses. An operand at B+1 bits refuses by the `limit` cause with field `supplied.numeric_magnitude_bits`, `limit` B, `consumed` 0, `next_charge` and `counter` its bit length, the named `operand` and `event: value-visit`, stopping on the charged initiating event (the A or H spend includes that one event) before any comparison, with no further unit charged and zero evaluation consumption. A malformed B, a B missing from the wire object, a B above the u64 range or a B in `stage_limits` is a typed input refusal before consumption. | Test (TC-278) |
| FR-323-AC-16 | NORM: for a nested retained type link comparison, the `type-comparison` event is charged first and then every numeric endpoint (4 Integer, 8 Rational, 4 Decimal) is checked against B by the AC-15 bit-length rule; the first endpoint over B refuses by the same `limit` cause with `event: type-comparison` and a `type-link-` `operand`, before the endpoint equality runs, and an endpoint at exactly B admits. | Test (TC-278) |
| FR-323-AC-55 | A request using the `filament.native-runtime/v2` accounting boundary is admitted only with all eleven explicit scalar limits and the checked-package/v3 fixed root binding `accounting_identity: filament.value.accounting/v2`. The former `/v1` string and an extra `accounting_policy` request member are refused by the closed schema; no default or inference selects accounting. This schema test establishes wire shape only. | Test (TC-278-RE-47; tests/native_runtime_accounting_format.rs) |
| FR-323-AC-56 | A malformed v2 request refuses before consumption. A logical denial returns `incomplete` with the closed event stop record and paid snapshot; cancellation after grant k uses the closed stop's `event` descriptor for pending event k+1, retains the paid snapshot through k, and has no next charge or separate pending-event member. A physical allocation/backend failure retains its original typed error and exposes no stop or snapshot field; a subsequent owning-account `snapshot()` read returns all eleven consumed-counter fields with the previously committed paid prefix unchanged. No case resets prior grants or publishes a partial value. | Test (TC-278-RE-48..49; TC-431-AC-103) |
| FR-323-AC-57 | Each v2 accounting stop has exactly the closed identity, cause, event descriptor, consumed amount and complete paid snapshot; the event has `kind`, global `ordinal`, `kind_ordinal`, optional paired bulk `phase`/`phase_ordinal`, and exactly one of `location` or `route_position`. A budget denial has its counter, configured bound, setting, next charge and attempted amount; cancellation has `limit` equal to consumed and no next charge; injected denial has no budget fields. Physical failures have no stop record. The snapshot contains consumed amounts, not caps, and excludes FSL route ledgers. | Test (TC-278-RE-49; TC-431-AC-102) |
| FR-323-AC-58 | Before plan selection or host-body factory invocation, every interpreted task and registered host body declares and demonstrates its worst-case saved continuation footprint per live frame, including out-of-line backing. Missing, unverified and over-envelope declarations refuse preflight. The FSL reference envelope is 32 bytes per admitted live occurrence plus 256 bytes per live frame, with 128 frame bytes reserved for continuation metadata. Variable payloads use existing occurrence/span/bulk capacity; this adds no debit or public byte-limit stop. | Test (TC-2131; NFR-130) |
| FR-323-AC-17 | A replay request for a proved package whose lock carries `refinement_internals`, with the member copied onto `package.lock` (and a dependency's own onto its `dependencies` entry), recompiles each refinement with its list; a spelling that resolves to no class refuses `missing_declaration`/`missing-name` in the recompile, located at `/package/lock/refinement_internals/<pointer>` for the proved package's value and at `/dependencies/<n>/refinement_internals/<pointer>` for the `n`th dependency entry's. None yields a result. | Test (TC-277) |
| FR-323-AC-18 | A function counterexample's replay request carries `function` and no `frame_operation` or `state_clause`; a frame counterexample's carries `frame_operation` (`object` and `operation`) and no `function` or `state_clause`; and a state-clause counterexample's, an operation's postcondition included, carries `state_clause` and no `function` or `frame_operation`. A frame or a state-clause request carries no `arguments` and no occurrence key (one that carries either is refused by AC-19). | Test (TC-278) |
| FR-323-AC-19 | A replay request with none of `function`, `frame_operation` and `state_clause` refuses `invalid_runtime_input`/`missing-member` at `/replay`; one with `function` and `frame_operation` refuses `invalid_runtime_input`/`invalid-value` at `/replay/frame_operation`, and one with `state_clause` and either other member, or with all three members, at `/replay/state_clause`; and a frame or a state-clause request carrying `arguments` or an occurrence key refuses `invalid_runtime_input`/`unknown-member` at `/replay/arguments` or `/replay/occurrence_key`; each at decode before the byte-provision rule and any recompile, so a request with two members and a missing provision entry reports the member refusal. | Test (TC-278) |
| FR-323-AC-20 | A `frame_operation` is resolved against the recompiled package: an undeclared operation or an operation with no frame node refuses `missing_declaration`/`missing-name`, an `object` naming a record value type and an operation that `object` only inherits refuse `invalid_model_binding`/`malformed-declaration`, and a name two supertypes expose refuses `ambiguous_declaration`/`ambiguous-name`, each naming the target. | Test (TC-278) |
| FR-323-AC-21 | A `state_clause` is resolved against the recompiled package: a `state_clause` naming a declared invariant, precondition or postcondition resolves to that clause, and one naming no declaration or naming a function refuses `missing_declaration`/`missing-name` naming the target. | Test (TC-278) |
| FR-323-AC-22 | A `function` replay request with no `occurrence_key` refuses `invalid_runtime_input`/`missing-member` at `/replay/occurrence_key` at decode, before the byte-provision rule and any recompile, so the same request with a byte-provision entry removed reports the same refusal. The occurrence key selects the claim the replay decides (FSL FR-098). | Test (TC-278) |
| FR-323-AC-23 | A replay whose recompiled sources select a domain package that `byte_provision` carries no entry for refuses `missing_import`/`missing-selection` naming the requested domain-package identity when the recompile reaches that selection, after the source and definition inputs of FR-323-AC-5 are present and before any result is produced. | Test (TC-277) |
| FR-323-AC-24 | Withdrawn: a changed domain-package document is not detected by intake or replay. | Withdrawn |
| FR-323-AC-25 | A `byte_provision` carrying two domain-package entries that declare one identity refuses `invalid_package`/`conflicting-definition` naming both entries at decode, before any recompile, whichever `package.version` members the two documents state (a document's own member; no version is compared); `duplicate_selection`/`duplicate-identity` applies only to a source that selects one identity twice (FR-321-AC-5). | Test (TC-277) |
| FR-323-AC-26 | A domain-package entry of `byte_provision` that no recompiled source selects is not read: no refusal. | Test (TC-277) |
| FR-323-AC-27 | The executor reads no recompilation input by path, environment variable or search location: every source, definition and domain-package input comes from `byte_provision`. | Test (TC-277) |
| FR-323-AC-28 | Withdrawn: the raw-byte digest and digest-domain refusals are removed with the source byte digests. | Withdrawn |
| FR-323-AC-29 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `sources` entry is `{authority, identity}` and no entry's bytes are digested. | Test (TC-277), retired |
| FR-323-AC-30 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `sources` entry is `{authority, identity}` and no entry's bytes are digested. | Test (TC-277), retired |
| FR-323-AC-31 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `sources` entry is `{authority, identity}` and no entry's bytes are digested. | Test (TC-277), retired |
| FR-323-AC-32 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `sources` entry is `{authority, identity}` and no entry's bytes are digested. | Test (TC-277), retired |
| FR-323-AC-33 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `sources` entry is `{authority, identity}` and no entry's bytes are digested. | Test (TC-277), retired |
| FR-323-AC-34 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `sources` entry is `{authority, identity}` and no entry's bytes are digested. | Test (TC-277), retired |
| FR-323-AC-35 | **RETIRED (source-byte integrity removed).** Withdrawn with no replacement: a `sources` entry is `{authority, identity}` and no entry's bytes are digested. | Test (TC-277), retired |
| FR-323-AC-36 | A `function` replay request for a unit `q` that imports the library `test/units`, with `replay` `{"function": "big", "function_owner": "test/units", ...}` and `test/units` as its one `dependencies` entry, executes `big` of `test/units` against that library's recompiled package, joining the arguments by that package's parameter node ids; with the unit also declaring a function `big`, the owner-carrying request still executes the library's `big`, and the same request without `function_owner` executes the unit's. The corpus schema's `$defs.ReplayTargetMembers` admits `function_owner` only in the `function` arm, as a non-empty string, and the request round-trips with its owner. | Test (TC-1484) |
| FR-323-AC-37 | A request carrying `function_owner` beside `frame_operation` or `state_clause` refuses `invalid_runtime_input`/`unknown-member` at `/replay/function_owner` at decode, before the byte-provision rule and any recompile, and fails the corpus schema; a `function_owner` of `test/absent`, which the unit does not import, or of a library present in `dependencies` only as the import of another dependency, refuses `missing_import`/`missing-selection` at `/replay/function_owner`; an owner-carrying request for a name `test/units` does not declare refuses `missing_declaration`/`missing-name`; one for a function whose signature names a record type of `test/units` refuses `ill_typed`/`operator-ineligible`; each refuses before any argument join or call, with no charge and no result. | Test (TC-1484) |
| FR-323-AC-38 | A replay request for a proved package that imports a library whose timestamped-event clause is on clock `lib-ms`, a clock no declaration of the proved package uses, and whose lock carries `dependency_clock_selections` for `lib-ms`, recompiles the library under that configuration and replays to the result the proved run gave, with no clock member in the request. The same request whose package has the member removed refuses `missing-clock-selection` naming `lib-ms` and the library at `/package/lock/dependency_clock_selections`, and so does that request when the proved package's own clause is also on `lib-ms` and its `temporal_bindings` row for `lib-ms` remains (a library is never served from a program row); one whose member adds an entry `spare` no library declaration reads refuses `unused-clock-selection` at that entry; one whose `lib-ms` entry is a `fixed_sample` configuration refuses `clock-kind-mismatch` at that entry's `clock/kind`. None yields a result. | Test (TC-1662) |
| FR-323-AC-39 | The `results` row of an `input`-arm function replay that agrees is `{"arm": "input", "settlement": "reproduced-without-witness", "category": ..., "value": true, "charges": {...}, "resolved_regions": [...], "record": null}` with no `disagreement`, `limit` or `supplied`; a `witness`-arm row that disagrees carries `settlement` `inconclusive` and `disagreement` with `kind` `verdicts`; a reader refuses a row with `arm` `other`, a row missing `settlement` and a row with an extra member. | Test (TC-2010) |
| FR-323-AC-40 | The row of an observed-temporal replay that reproduces a `violated` packet at position 2 is `arm` `observed-temporal`, `settlement` `reproduced-with-evaluated-witness`, `category` `violation`, `position` `"2"`, `outcome` `{"kind": "violated", "position": 2}` with no `counterexample` member, `undefined_locus` `null`, no `parity`; the same replay of a packet claiming position 1 settles `inconclusive` with `parity` `{"expected": {"kind": "formula"}, "expected_position": "1", ...}`. | Test (TC-2010) |
| FR-323-AC-41 | The row of a state-graph evidence replay that reproduces a trap is `arm` `model-graph`, `settlement` `reproduced-with-evaluated-witness`, `category` `success`, with its `evaluated_predicates`, `closure_nodes` and `first_target`; a replay whose closure stops at `max_states` 1 is `settlement` `incomplete`, `category` `incomplete`, `limit` naming `max_states` with value `"1"`. | Test (TC-2010) |
| FR-323-AC-42 | The row of a protocol-analysis counterexample replay that reproduces its divergence is `{"arm": "protocol-analysis", "settlement": "reproduced-with-evaluated-witness", "category": "success"}`; one whose walk leaves its case is `settlement` `inconclusive`, `category` `inconclusive`, `disagreement` `{"kind": "walk", "reason": "wrong-branch"}`. | Test (TC-2010) |
| FR-323-AC-43 | A protocol-analysis replay whose walk takes a step that is not a successor of the `enter` port of checked node N is `settlement` `inconclusive` with `disagreement` `{"kind": "walk", "reason": "step-not-successor", "port": {"node": <N as its CheckedNodeId JSON>, "port": "enter"}}`, and at N's `exit` port the same with `"port": "exit"`; a reader refuses a `step-not-successor` disagreement without `port`, a `port` whose `port` is `inside`, and a `wrong-branch` disagreement carrying `port`. | Test (TC-2010) |
| FR-323-AC-44 | The row of an observed-temporal replay that reproduces an `undefined` packet at position 3, whose atom with formula node 7 divides by zero, carries `outcome` `{"kind": "undefined", "position": 3, "reason": R}`, R the same string as the packet's undefined-evaluation `cause`, with no `counterexample` member, and `undefined_locus` `7` (a JSON number); a reader refuses that row with `reason` removed and with `undefined_locus` `"7"`. | Test (TC-2010) |
| FR-323-AC-45 | The row of an observed-temporal replay stopped by a window holding more than `max_window_values` 2 carries `outcome` `{"kind": "window-limit-reached", "limit": "max_window_values", "value": "2", "setting": "monitor.max_window_values"}`; the `model-graph` row of FR-323-AC-41 stopped at `max_states` 1 carries `limit` `{"limit": "max_states", "value": "1", "setting": "model_check.max_states"}`; a reader refuses either with `value` the number 1 or 2, or with `setting` removed. | Test (TC-2010) |
| FR-323-AC-46 | An observed-temporal row that settles `inconclusive` because the replay observed formula node 4 undefined where the packet expected a formula verdict carries `parity.actual_locus` `4` and `undefined_locus` `4`, both JSON numbers, and `outcome.position` a JSON number; a reader refuses `actual_locus` `"4"` and `outcome.position` `"3"`. | Test (TC-2010) |
| FR-323-AC-47 | A refuted hybrid claim `TooSlow`'s replay request carries `{"state_clause": "TooSlow"}` and no `function` or `frame_operation`, resolves to the hybrid claim in the recompiled package, and replays its `HybridCounterexample`: the reproducing trace's row is `{"arm": "hybrid", "settlement": "reproduced-with-evaluated-witness", "category": "success"}` with `replay` and `counterexample`; the same request with a trace that does not reproduce is `inconclusive` with `disagreement` `hybrid-trace` `not-reproduced` carrying the request's counterexample; one stopped by `work_units` is `incomplete` with `limit` `{"limit": "work_units", "value": "100", "setting": "accounting.work_units"}`; a `state_clause` naming no declared claim or state clause refuses `missing_declaration`/`missing-name`. | Test (TC-2049) |
| FR-323-AC-48 | Over FR-652-AC-3's `Grow`, the replay request of its hybrid claim `Below` (`always [0, 40] holds(h.v < 30)`), refuted through FR-652-AC-3's accepted nine-step `validated-witness`, carries `{"state_clause": "Below"}`, the `HybridCounterexample` and that witness at `/replay/certificate`, and its row is `{"arm": "hybrid", "settlement": "reproduced-with-validated-witness", "category": "success"}` with `replay` and `counterexample`; the same request with the witness cut after its step at `[28, 32]` is `inconclusive` with `disagreement` `hybrid-trace` `not-exact` carrying the request's counterexample, and the same request with no `certificate` is `inconclusive` the same way; the witness on a request whose target is a `function` refuses `invalid_runtime_input`/`unknown-member` at `/replay/certificate`, and a `flowpipe` certificate on the `Below` request refuses `invalid_runtime_input`/`invalid-value` at `/replay/certificate/type`. | Test (TC-2049) |
| FR-323-AC-49 | A request selecting `{"file": "handoff/checked-package.json", "equality": "handoff/equality.json"}` over FSL FR-754-AC-3's `Pick` package (whose `checked_term_data.equality_decisions` is non-empty) is admitted with the equality rows of that file and runs; `{"file": "handoff/checked-package.json"}` alone refuses `invalid_package`/`missing-file` at `/request/package/equality`, exit 20, with no member run; `{"directory": "handoff", "equality": "handoff/equality.json"}` and `{"file": "handoff/checked-package.json", "equality": 7}` each refuse `invalid-request` naming `package.equality` before any selected file is opened; a package with no equality decision (FSL FR-1039-AC-1's `half`) runs from `{file}` alone, its `call` `half` giving `-4`, exit 0; `Pick` from `{file, equality}` gives `candidate` 7, exit 0. | Test (TC-278) |
| FR-323-AC-50 | A function replay request's selected `Witness` or `Input` source arm carries its independently selected invocation `DocumentRef`; the request also carries `replay.invocation`, each with exactly `authority`, `identity`, `revision_namespace` and `revision`, and both references are equal. Parameter-binding value paths use that exact four-label reference as the FR-207 invocation root. A missing source reference is refused at decode with `invalid_runtime_input`/`missing-member` at `/replay/source/invocation`; a missing product reference is refused at `/replay/invocation`. `null`, incomplete or extra-label references are refused at their respective pointer with `invalid_runtime_input`/`invalid-value`. Two well-shaped but unequal references are refused at `/replay/invocation` with `invalid_runtime_input`/`invalid-value` before evaluation. A `frame_operation` or `state_clause` request omits both references; the decoder refuses either member on those target arms, and no invocation-rooted parameter path is synthesized for them. | Test |
| FR-323-AC-51 | A function replay request carries `observation`, exactly the FR-207 `ObservationIdentity` `{authority, identity}` of the observation independently selected by the caller as the replay source's observation; the decoder compares it with the selected observation identity resolved from source metadata, not with a request echo. The identity is distinct from `invocation` and is carried unchanged to FR-207 path roots. A missing `observation` is refused with `invalid_runtime_input`/`missing-member` at `/replay/observation`; a `null`, malformed, extra-member or source-mismatched `observation` is refused with `invalid_runtime_input`/`invalid-value` at `/replay/observation`, each before evaluation. A frame-operation or state-clause replay request omits `observation`; the decoder refuses that member on those target arms. | Test |
| FR-323-AC-52 | A function replay with an admitted FR-145 semantic-incomplete result for either `witness` or `input` writes a closed row with `settlement` and `category` `incomplete`, `value` `null`, and `semantic_incomplete` containing exactly the original typed `code`, `cause`, `fields`, `location` and FR-207 `value_path`; the FR-145 cause and actual value path retain their existing semantics. It carries no kernel `limit` or `disagreement`. A kernel accounting stop on a `witness` or `input` replay instead settles `inconclusive` with `limit` and no `semantic_incomplete`. Readers refuse a row missing any semantic-incomplete member, with an extra member, or with both `limit` and `semantic_incomplete`; they preserve the supplied cause and path without relabeling it as a kernel limit. | Test |
| FR-323-AC-53 | A refinement replay whose recomputed failure differs from the recorded one settles `inconclusive` and its row is `{"arm": "refinement", "settlement": "inconclusive", "category": "inconclusive", "target": {"refinement": "HandoverRefinesLock"}, "disagreement": {"kind": "failure", "expected": {"kind": "stutter-changed", "position": "2"}, "recomputed": {"kind": "no-abstract-match", "position": "2"}}}`; an `undefined` pair of equal row and position whose `reason`, `state_key` or `time` alone differs, and an `undefined-contract` pair of the same clause whose guarded `transition` alone differs (two distinct valid transitions), is a legal pair that reads back with both sides; a reader refuses a `failure` disagreement whose two members are equal, with a member missing or extra, with a member of another variant, with a `where` missing or carrying an extra member, with a `where.position` that differs from the member's `position` (refused at that side's `where/position` pointer), with a numeric or overflowing `position` or `initial`, and a `failure` disagreement on a `witness`, `input`, `model-graph`, `hybrid` or `protocol-analysis` row; a `refinement` row with `disagreement.kind` `witness` or `hybrid-trace` is refused; a refinement row stopped at a limit is `incomplete` with `limit`. | Test (TC-2010) |
| FR-323-AC-54 | A retained frame Witness or Input uses FR-336's separate closed native-frame-replay/2 document with fixed `accounting_identity` `filament.value.accounting/v2` and the existing frame target/payload. At retained-reader intake, the Driver refuses `native-frame-replay/1` as `invalid-request`/`unknown-format` (exit 20), before package resolution or backend selection. Request `accounting_limits` and envelope `run_limits` remain separate lossless fields; an admitted pair requires raw equality, with mismatch refused as a collision before use, and neither field is copied over the other. The generic native-replay/1 function entry retains its non-function refusal. The retained reader selects the operation and full frame obligation from the request's admitted source/proved package before comparing the envelope; it refuses a missing, ambiguous or mismatched association without a fabricated Playback, producer request position, extra selector file or backend run. Evidence for the Driver response is the IR-1736 Driver retained-frame reader test; this FSpec test covers schema admission only. | Test (IR-1736 Driver retained-frame reader test) |

## Dependencies

- Refusal loci are RFC 6901 pointers into the replay request document, which
  is the corpus schema's `$defs.ReplayRequest`: `/dependencies`,
  `/dependencies/<n>/sources`, `/dependencies/<n>/refinement_internals/<pointer>`,
  `/package/lock/sources` and `/package/lock/refinement_internals/<pointer>`.
  The FSL replay executor still emits the earlier `/package/dependencies...`
  spelling; its change follows as its own ticket.
- [interface_005](./interface_005-native-runtime.md) owns the operation boundary.
- FR-180 owns the behavior that produces or consumes this value.
- [FR-340](FR-340-checked-package-frame-location.md) and
  [FR-342](FR-342-checked-package-operation-anchor-body.md) own the frame node
  and the operation resolution a frame replay target uses; FSL
  [FR-116](ix://agent-ix/filament-spec-language/FR-116) and ADR-017 PF-4 own the
  frame packet and its payload.
- [FR-341](FR-341-checked-package-state-clause-body.md) owns the state clause
  node a `state_clause` replay target names; FSL
  [FR-122](ix://agent-ix/filament-spec-language/FR-122) owns the state-clause
  packet, its payload and its envelope's clause identities.
- [FSL FR-098](ix://agent-ix/filament-spec-language/FR-098) and
  [FR-277](ix://agent-ix/filament-spec-language/FR-277) own QSL-681 conversion
  nodes/occurrences, A/H units/defaults and consumer settlement.
- [FSV FR-109](ix://agent-ix/filament-semantic-value/FR-109) owns shared supplied
  logical events, initiating owner, cumulative Cancel and helper proof gates.
- QSL-675 [FR-090](ix://agent-ix/filament-spec-language/FR-090) /
  [FR-096](ix://agent-ix/filament-spec-language/FR-096) own native fault/context
  mapping. Their reviewed serialized native payload is an integration gate.
- FSL [FR-277](ix://agent-ix/filament-spec-language/FR-277) AC-6 and FSV
  FR-109 AC-7 own the operand-bound qualification premise that B discharges
  for Integer and Rational membership.
- [Accounting definition](../../../proposals/filament-v1/definitions/value-accounting.md)
  owns the unchanged scalar/population objects and closed evaluated incomplete.
- IR-718 /
  IR-719
  own Decimal capability qualification; QSL-503 owns full-fixture integration.
- FSL FR-255 / ADR-014 owners retain setting-registry, default and B-2
  phase-projection amendments; this envelope does not approve those gates.

## Status

Accepted complete-V1 boundary value contract.
The supplied-phase amendment and the `filament.native-runtime/v2` format
requirements remain subject to implementation qualification. No typed native
mapping, helper proof or acceptance execution is claimed here.
