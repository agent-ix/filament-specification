---
id: TC-970
title: "The corpus replay adapter maps closed requests and byte provisions"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-336
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-323
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-197
    type: verifies
---

# TC-970: The corpus replay adapter maps closed requests and byte provisions

## Description

Verify the corpus-owned replay adapter fixture against the published schema,
including FR-323 source and target forms, structural nested types, and the
relative byte-provision reference rule.

Scope: FR-197-AC-23, FR-207-AC-14, FR-323-AC-50, FR-323-AC-51, FR-323-AC-52, FR-336-AC-7,
FR-336-AC-8,
FR-336-AC-12.

## Test Procedure

Validate `proposals/conformance-corpus-v1/schema.json` as Draft 2020-12 and
validate `fixtures/replay-request.json` against `$defs.ReplayRequest`. Confirm
that this function-target request has the 17 `ReplayRequestWire` members,
including `invocation`, `observation`, `package`, and required fixed
`accounting_policy: filament.value.accounting/v2`, and that each nested object
and tagged variant is closed. Remove `accounting_policy`, then replace it with
`filament.value.accounting/v1`; each is refused. Remove `package`, and replace it
with an object that is not a checked package; each is refused. Confirm that every
node id the request names (`replay_target`, `obligation_identity`,
`declared_domains`, `source`) is the id of a node in the embedded package's
graph and that `dependencies` has one entry per dependency the package's lock
selects. Mutate one request at a time to
add an unknown member to a structural object, replace a `WitnessValue` or
`DomainKey` tag with an unknown `kind`, replace an integer decimal with a JSON
number or a noncanonical decimal string, and use a stage-limit name outside
FR-255; each mutation is refused by the schema or the FR-255 consumer decoder
as specified. Confirm the `source` accepts the FR-323 Witness and Input arms,
the `replay_target.members` accepts exactly one FR-323 target member, and the
expected result retains the FR-323 `results` envelope with one FR-072 replay
result.

Confirm the fixture carries equal four-label references at top-level
`invocation` and `source.invocation`. The source reference maps unchanged to
the selected invocation identity on FR-323's `replay.source`; the top-level
reference maps unchanged to `ReplayRequestWire.invocation` and product
`replay.invocation`. The source reference identifies the invocation represented
by its witness transcript or input assignments; it does not supply or replace
those arguments. Independently remove either reference, set either to `null`,
remove each required label, add an extra label, and substitute a different
well-shaped reference. A missing source reference is refused at
`/source/invocation`; a missing top-level reference is refused at `/invocation`;
each with `invalid_runtime_input`/`missing-member`. Null, incomplete or extra
references are refused at their respective pointers with
`invalid_runtime_input`/`invalid-value`. Two individually well-shaped but
unequal references are refused with `invalid_runtime_input`/`invalid-value` at
`/invocation` in the corpus adapter and `/replay/invocation` in the product
request, before evaluation. The adapter derives neither reference from
`request_id`, `object_environment`, the function target or the other reference.

Confirm the fixture's two-member `observation` identity maps unchanged to
`ReplayRequestWire.observation` and FR-323 product `replay.observation`, and
matches the observation independently selected from the replay source. Remove
`observation`, set it to `null`, remove each required label, add an extra label,
and substitute a different but well-shaped identity; removal is refused with
`invalid_runtime_input`/`missing-member` and every other case with
`invalid_runtime_input`/`invalid-value`, at `/observation` in the adapter and
`/replay/observation` in the product request, each before evaluation. Change
only `observation`, then only `invocation`, and confirm each changes the FR-207
path root. The adapter does not derive or copy it from `invocation` or any
other request member. For `frame_operation` and `state_clause`, independently
remove `observation` and confirm acceptance without an observation-rooted path;
add the fixture member and confirm closed decoding refusal.

Starting from the fixture, independently select a valid `frame_operation` and
`state_clause` target and remove `invocation`, `source.invocation` and `observation`;
each 15-common-member request is accepted, maps the target unchanged, and retains
all three absent without synthesizing a parameter path. Add each of the three
members alone, then all three, to each request; the closed schema/decoder refuses
each before evaluation. The schema therefore requires all three on the function
arm and forbids all three on the frame-operation and state-clause arms.

For the direct function replay result, provide a semantic incomplete outcome
with a typed cause and FR-207 value path. Confirm the closed Witness/Input row
retains `code`, `cause`, `fields`, `location` and `value_path` under
`semantic_incomplete`, with `settlement` and `category` `incomplete`, and
`value` null. Confirm an accounting-limit outcome instead carries `limit` and
no `semantic_incomplete`; reject rows that combine the two or drop a required
semantic-incomplete member. The original semantic path and cause must not be
replaced with a kernel limit record.

For `obligation_identity.model`, confirm that the function replay fixture
carries `null`, matching the absence of an owning model. Validate that request
and a separate request with a non-empty owning-model string. Map the two
member values to `Option<String>` and confirm `None` and `Some` of the exact
original string, respectively; neither invents a package or function name as
the model. Independently remove `model`, replace it with an empty string,
Boolean, number, array or object, and add an unknown obligation-identity
member; each mutated request is refused by the closed schema. These checks
exercise the corpus adapter encoding and do not change FR-071's request wire.

For `byte_provision`, construct a replay vector with one listed `bytes` file
and a matching relative `bytes_path`; verify that the adapter reads the file's
raw bytes and maps them to that provision entry. Then separately use an absent,
unlisted, absolute and parent-traversing path and verify refusal before
`ReplayRequestWire` construction.

Tag the request-shape and provision tests with the applicable
`#[trace("TC-970", "FR-336-AC-7", "FR-336-AC-8")]` criteria, and the
owning-model checks with `#[trace("TC-970", "FR-336-AC-12")]`.

## Expected Results

The published function replay fixture validates with its fixed
`accounting_policy`, equal source and top-level invocation references, and its
observation identity; frame-operation
and state-clause requests validate only with all three absent. All documented
source and target forms map to their named FR-323 members, structural values
reject unknown fields and tags, and byte paths admit only listed sibling `bytes`
files whose raw bytes supply the located provision.
For function replay, the source-selected `DocumentRef` remains byte-for-byte
equal across `source.invocation`, `ReplayRequestWire.invocation` and product
`replay.invocation`; malformed or unequal references never reach evaluation, and
`observation` stays distinct from them, byte-equal to product
`replay.observation`. Non-function target arms preserve absence and never
produce a synthesized invocation or observation path root.
The owning-model member preserves absence as `None` and a non-empty model
identity as `Some` of the exact supplied string; missing or malformed members
are refused rather than defaulted.
