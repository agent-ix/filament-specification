---
id: FR-197
title: "Replay proof counterexamples through native execution"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-196
    type: references
  - target: ix://agent-ix/filament-specification/FR-114
    type: references
  - target: ix://agent-ix/filament-contract-ir/FR-037
    type: references
  - target: ix://agent-ix/filament-contract-ir/FR-031
    type: references
  - target: ix://agent-ix/filament-specification/AD-016
    type: references
  - target: ix://agent-ix/filament-specification/FR-323
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-483
    type: references
  - target: ix://agent-ix/filament-specification/FR-485
    type: references
  - target: ix://agent-ix/filament-specification/FR-352
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-004
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-106
    type: references
---

# FR-197: Replay proof counterexamples through native execution

## Description

When a counterexample reaches the verification boundary, whether a proof
backend reported it or it did not come from a backend transcript (a corpus
counterexample), the verification boundary SHALL serialize its typed inputs
canonically. For a backend counterexample, Codegen SHALL decode the evidence
and construct the request. The Driver SHALL dispatch that request through the
FSL replay facade to the complete-V1 executor
([AD-016](../../assurance/AD-016-semantic-family-extension-path.md) arrow 7)
under the same semantic package and domain.

## Inputs

Counterexample with its `ReplaySource` arm (a backend transcript, or canonical
assignments for a counterexample that did not come from a backend transcript),
package identity, backend run identity for the `Witness` arm, expected
disposition, model domain, claim and native runtime selection.

## Outputs

Canonical counterexample with minimization lineage, backend/native verdict pair
and agreement/parity-failure result.

## Behavior

Serialization preserves exact value kinds, object/trace identities, state
anchors, bounds and source correspondence. Minimization creates linked revisions
and must preserve domain validity and failure. Agreement requires the same clause
verdict. Decode, domain or verdict mismatch is an explicit backend parity failure.
A Kani or Verus counterexample SHALL count as a refutation only when native
replay reproduces the failure at the original selection on the user's source.

## Replay envelope

The canonical envelope contains schema/profile versions, package
identity, claim node id, typed input values, pre-state, selected transition or trace
occurrences, expected disposition and complete source maps. A `Witness`-arm
envelope also contains the backend run identity, and its typed input values are
the decode of its transcript; it stores no input beside the transcript. An
`Input`-arm envelope's expected disposition is the one recorded with its
counterexample.
Integers and exact numbers serialize losslessly; IEEE values use width and bits;
sets/bags use canonical semantic ordering without erasing occurrence identity.
Native replay first validates every value against the original domain, then
executes the same claim without backend shortcuts. A minimized envelope is a
new revision linked to its parent. A minimized `Witness`-arm envelope is
accepted only after native and backend replay preserve the failure, and it
carries the `Witness` arm of the backend re-run that preserved the failure; it
never inherits its parent's transcript. Minimizing an `Input`-arm
counterexample preserves the native verdict only and yields `Input`-arm
revisions.

## Failing-node identity and stage limits

A node id is the structural `{package, path, ordinal}` (FR-322), whose
ordinal the producer assigns so that nodes sharing a package and path differ by
it, and a second node with an equal node id is refused, so one node id names
one node. One node may
occur at several source positions, and a bare node id does not tell apart the
occurrences of one failing node; the occurrence key is FR-322's `source_map` key,
(`node_id`, `role`, `ordinal`) (QC-8; FSL ADR-013 O-07, O-09).

- The replay boundary SHALL carry the failing node's occurrence key in the
  counterexample packet and in the obligation identity.
- The replay boundary SHALL resolve the replayed span by that occurrence
  key.
- When recompiling for replay, the replay boundary SHALL run under the
  S1–S4 stage limits recorded for the package's proving run (QC-8; FSL
  ADR-013 O-26).

## Replay source

A counterexample's replay source is exactly one `ReplaySource` arm:
`Witness(Witness)`, whose replay input is `Witness::decode` of the transcript
admitted by `Witness::parse`, or `Input(values)`, canonical assignments keyed by
parameter `WireNodeId` for a counterexample that did not come from a backend
transcript (AD-016 Replay source). For a function replay, the selected arm also
carries `invocation`, a four-label `DocumentRef` (`authority`, `identity`,
`revision_namespace`, `revision`) that identifies the function invocation this
source represents. It is source metadata, not another witness-backed field: it
does not supply, replace or alter the transcript or assignments, and it does
not make an `Input` replay backend evidence. The replay request repeats that
reference at its top-level `invocation`; the two values SHALL be equal before
evaluation (FR-323). For frame-operation and state-clause replay, neither the
source arm nor the request carries `invocation`. A minimized function-source
revision carries the identity of the invocation represented by that candidate;
the replay boundary derives no identity from the changed assignments or
transcript. The replay boundary comprises Codegen request construction, Driver
dispatch and the FSL layer-6 `replay` facade. A replay agrees when
the native verdict equals the envelope's expected
disposition, mapped to a verdict by the outcome-to-verdict map of the FSL #231
replay envelope. A witness-backed field is any stored value, under any name,
that states whether a backend witness exists; `ReplaySource` is the only
carrier of that fact.

- The replay boundary SHALL yield a replay result of one type for the
  `Witness` arm and of a distinct type for the `Input` arm.
- When a replay of the `Witness` arm agrees, the replay boundary SHALL settle
  it `reproduced-with-evaluated-witness` in the `Witness`-arm result type.
- When a replay of the `Input` arm agrees, the replay boundary SHALL settle it
  `reproduced-without-witness` in the `Input`-arm result type.
- When a replay of either arm disagrees, the replay boundary SHALL settle it
  `inconclusive` with a typed cause and SHALL construct no backend-evidence
  verdict.
- The backend-evidence verdict type SHALL have exactly one construction path,
  which takes an agreeing `Witness`-arm result.
- The replay boundary SHALL accept `reproduced-without-witness` in no position
  that accepts a backend-evidence verdict.
- The replay boundary SHALL derive whether a replay is witness-backed by
  matching on `ReplaySource`.
- The replay boundary SHALL store no witness-backed field in any packet or
  replay result.
- Each arm's replay-result type SHALL hold that arm's payload and SHALL hold
  no `ReplaySource`.
- The replay-result reader SHALL decode a `native-run-result/2` record of an
  `Input` replay only into the `Input`-arm result type.
- When a packet holds both arms or neither, the replay boundary SHALL refuse it
  with a typed cause before any replay runs.
- The public `Witness` replay entry SHALL call the FSL `replay` facade and
  SHALL take no caller-supplied executor.
- A `Witness` SHALL be constructed only through `Witness::parse`, including on
  deserialization.
- When the verification boundary minimizes an `Input`-arm counterexample, it
  SHALL yield only `Input`-arm revisions linked to their parent that preserve
  domain validity and the native verdict.
- When an `Input` packet holds a value keyed to no parameter, or a parameter
  has no value, the replay boundary SHALL refuse it with a typed cause before
  execution.

An `Input` replay reproduces an answer supplied with its input, so its
agreement shows that native execution matches the recorded disposition, and a
backend-evidence verdict rests only on a `Witness` replay. Type structure
enforces this.

## Function-source observation selection

For a function-target `Witness` or `Input` replay, the replay boundary SHALL
resolve the source's observation through its existing `source.invocation`
reference, independently of the request's `observation`. The authoritative
observation-bearing artifact is the `filament.state.snapshot/v1` document
named by the `pre.identity` reference of the selected
`filament.state.invocation/v1` document. These are the existing document
forms of [FSL FR-106](ix://agent-ix/filament-spec-language/FR-106); this rule
adds no document or replay-source member.

The boundary SHALL select the invocation document using its artifact kind
and the exact `authority` and `identity` labels of `source.invocation`.
The immutable artifact binding is
[FR-004](../foundation/FR-004-separate-artifact-identities.md)'s
`(kind, authority, identity)` key. Its bytes come from the existing replay
document provision or from the existing identity-keyed `byte_provision`.
For the latter, the provision key SHALL equal the document's own declared
identity pair. A filename, provision order, request observation, package,
function target, transcript or assignments SHALL NOT select or relabel the
invocation or snapshot.

The boundary SHALL resolve the invocation's existing `pre.identity` pair
to a snapshot of exactly that declared identity. It SHALL require the
snapshot's existing `observation` member to equal `pre`. If that snapshot
carries its optional `invocation` member, the pair SHALL equal the selected
invocation's declared pair; absence keeps the snapshot unbound as FR-106
specifies. The invocation's explicit `pre.identity` reference remains the
source-to-snapshot binding in either case. The resolved snapshot's own
`identity` pair is the FR-207 `ObservationIdentity` that SHALL be compared
with the separately supplied request `observation` before recompilation or
evaluation. Both labels SHALL match exactly.

Resolution SHALL inspect both provision sources with no precedence between
them. Repeated occurrences of one artifact key with identical raw bytes
denote one binding. Different bytes under one key SHALL refuse as an
`identity_content_conflict` under FR-004; the boundary SHALL NOT retain an
arbitrary first or last occurrence. An unavailable binding, wrong artifact
kind, malformed document or reference, declared-identity mismatch,
wrong observation role, conflicting snapshot invocation binding or
request-observation mismatch SHALL refuse with
`invalid_runtime_input`/`invalid-value` at `/replay/observation` before
recompilation or evaluation. A conflict likewise refuses before either
step and retains its identity-content-conflict diagnosis. Neither refusal
constructs an observation identity or a value path from the request echo.
Existing missing or malformed request-member refusals in FR-323 still
apply before source resolution. Existing resource and cancellation limits
bound these document reads and retain their typed stops; a stop is never an
accepted binding.

The state-v1 documents declare only the two identity labels, and this
resolution SHALL NOT claim that they authenticate revision labels. The
four-label `source.invocation` and request `invocation` SHALL still compare
exactly under FR-197-AC-23; their unchanged revision labels remain part of
the FR-207 invocation path root. The boundary SHALL NOT synthesize revision
labels, infer a revision from bytes, or replace either invocation reference
with the snapshot identity.

This document resolution selects provenance. It SHALL NOT supply function
arguments, replace the source transcript or assignments, or change the
Witness/Input result distinction. It admits the existing document forms,
identity bindings and observation role; it does not run the invocation's
operation, its frame or its pre/postconditions as part of function replay.
The same rule applies to source-recompiled and strict checked-package
routes, including functions that read no state or return no value path.

For example, take source invocation `{authority: "calls", identity:
"call-7", revision_namespace: "commits", revision: "r1"}` and the equal
request invocation. The invocation artifact declares the pair
`{authority: "calls", identity: "call-7"}` and its `pre.identity` is
`{authority: "captures", identity: "before-7"}`. The snapshot declares
that exact second pair and role `pre`. The request observation must be
`{authority: "captures", identity: "before-7"}`, not `calls/call-7`.
Replacing only the invocation's pre selection with `captures/before-8`
while retaining the old request observation refuses; supplying a second,
different invocation document under `calls/call-7` is a content conflict,
not another revision selected by provision order. The labels `commits/r1`
remain opaque invocation-root metadata and are not read from either
state-v1 document.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-197-AC-1 | Canonical serialize/deserialize round-trips every backend-supported typed counterexample exactly. | Test (TC-219) |
| FR-197-AC-2 | Kani counterexamples replay through native execution with the same verdict on the bounded corpus. | Test (TC-219) |
| FR-197-AC-3 | Invalid-domain, decode or verdict mismatch is retained as parity failure and never rewritten as clause success/failure. | Test (TC-219) |
| FR-197-AC-4 | Every complete-V1 value and execution identity round-trips through the canonical counterexample envelope without narrowing. | Test (TC-219) |
| FR-197-AC-5 | Minimization of a `Witness`-arm counterexample creates linked revisions and retains only candidates that preserve domain validity and both replay verdicts. | Test (TC-219) |
| FR-197-AC-6 | An agreeing `Input`-arm replay returns a `reproduced-without-witness` result. | Test (TC-272) |
| FR-197-AC-7 | An agreeing `Witness`-arm replay returns a `reproduced-with-evaluated-witness` result. | Test (TC-272) |
| FR-197-AC-8 | A `reproduced-without-witness` result fails to compile in every parameter, field and return position that accepts a backend-evidence verdict. | Test (TC-272) |
| FR-197-AC-9 | The only construction path of a backend-evidence verdict takes an agreeing `Witness`-arm result. | Test (TC-272) |
| FR-197-AC-10 | The backend-evidence verdict type has no public field and implements none of `Deserialize`, `Default`, `From` or `TryFrom`. | Test (TC-272) |
| FR-197-AC-11 | No packet or replay-result type has a witness-backed field. | Test (TC-272) |
| FR-197-AC-12 | The witness-backed answer, derived by a match on `ReplaySource`, is `true` for every `Witness` packet and `false` for every `Input` packet. | Test (TC-272) |
| FR-197-AC-13 | A disagreeing replay of either arm settles `inconclusive` with a typed cause and yields no backend-evidence verdict. | Test (TC-272) |
| FR-197-AC-14 | A packet that holds both arms or neither is refused with a typed cause before any replay runs. | Test (TC-272) |
| FR-197-AC-15 | A `Witness` is constructed only through `Witness::parse`, including on deserialization. | Test (TC-272) |
| FR-197-AC-16 | The public `Witness` replay entry calls the FSL `replay` facade and takes no caller-supplied executor. | Test (TC-272) |
| FR-197-AC-17 | No replay-result type holds a `ReplaySource`, so a `Witness`-arm result holding an `Input` source cannot be built. | Test (TC-272) |
| FR-197-AC-18 | A `native-run-result/2` record of an `Input` replay decodes only into the `Input`-arm result type and yields no backend-evidence verdict. | Test (TC-272) |
| FR-197-AC-19 | Minimization of an `Input`-arm counterexample creates linked `Input`-arm revisions and retains only candidates that preserve domain validity and the native verdict. | Test (TC-219) |
| FR-197-AC-20 | An `Input` packet with a value keyed to no parameter, or with a parameter that has no value, is refused with a typed cause before execution. | Test (TC-272) |
| FR-197-AC-21 | The counterexample packet and the obligation identity carry the failing node's occurrence key, `(node_id, role, ordinal)`, and arrow 7 resolves the replayed span by that key rather than by node id alone. | Test (TC-272) |
| FR-197-AC-22 | The FSL #231 replay request carries the S1–S4 stage limits recorded for the package's proving run, and the replay recompile runs under exactly those limits. | Test (TC-272) |
| FR-197-AC-23 | For a function replay, each `Witness` or `Input` source carries the four-label invocation identity represented by that source, independently of its transcript or assignments; the request's product invocation identity equals it before evaluation. The reference does not supply or replace arguments or change whether the replay is witness-backed. Frame-operation and state-clause sources carry no invocation identity. | Test (TC-970) |
| FR-197-AC-24 | Given either a Witness or Input function source whose invocation pair resolves to one invocation document and whose pre reference resolves to a snapshot with role pre, the resolved snapshot's declared identity is compared with the separate request observation before recompilation or evaluation. Equal labels admit this provenance on both the source-recompiled and strict checked-package routes; original source values and the arm's result type are preserved. | Test |
| FR-197-AC-25 | Removing the invocation document or the referenced pre snapshot refuses invalid_runtime_input/invalid-value at /replay/observation before recompilation or evaluation, even if the request observation and invocation are present and well-shaped. No request echo constructs an observation identity or path. | Test |
| FR-197-AC-26 | Supplying different bytes under the selected invocation or snapshot key, within one provision or across document and byte provisions, refuses with identity_content_conflict before recompilation or evaluation regardless of order. Repeating identical raw bytes under that key has the same selection as one occurrence. | Test |
| FR-197-AC-27 | A selected artifact of the wrong kind, a malformed selected document or pre reference, a provision/header authority or identity mismatch, a snapshot with role current or post, or a snapshot whose present invocation pair differs from the selected invocation refuses invalid_runtime_input/invalid-value at /replay/observation before recompilation or evaluation. An absent optional snapshot invocation member is accepted when the invocation's explicit pre reference resolves correctly. | Test |
| FR-197-AC-28 | Changing only the request observation's authority or identity to differ from the resolved pre snapshot refuses invalid_runtime_input/invalid-value at /replay/observation before recompilation or evaluation. Changing only the invocation's pre reference to a different admitted snapshot makes the original request observation mismatch; neither the request observation, function target, package nor source assignments selects the old snapshot instead. | Test |
| FR-197-AC-29 | The function-source provenance selection reads only existing replay/document members. State-v1 document identity checks compare their two declared labels; request/source invocation equality still compares all four labels, and changing one request revision label refuses under AC-23. The selected snapshot identity never replaces the invocation path root or its revision labels. All controls in AC-24 through AC-28 give the same admission or refusal on source-recompiled and strict checked-package routes, including a function reading no state. | Test |
| FR-197-AC-30 | For a linked Kani or Verus model counterexample, Driver submits Codegen's request to the FSL replay facade; for a bound user-code counterexample, Driver performs replay on its user-code execution route. Driver gives FSL the complete settled entry, and FSL evaluates the selected bound rule on the returned images without replaying the implementation again. Refutation requires both a matching owner replay on the original source selection and FSL evaluation establishing the selected rule's violation. A different selection, a nonreproducing owner verdict or a rule evaluation that does not establish the violation does not admit refutation. External plugin and FSL-internal SMT replay retain this requirement's ordinary FSL replay route. | Test (TC-974 OC-33) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- The serialized one-arm `counterexamples` entry and the replay members of
  [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md) and
  [FR-323](../../objects/interfaces/FR-323-native-runtime-envelope.md) are
  FSL ADR-013 QC-6 and QC-8 (TK-06); the replay-result record is
  [FR-352](../foundation/FR-352-mint-native-run-result-witness-wire.md)
  `native-run-result/2` (FSL ADR-013 OQ-2).
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
