---
id: FR-834
title: "Carry a generate request and its per-item artifacts as documents"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-520
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-833
    type: references
  - target: ix://agent-ix/filament-specification/FR-300
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-301
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-290
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-331
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-114
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-561
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-777
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-484
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-280
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-286
    type: depends_on
  - target: ix://agent-ix/filament-driver/FR-001
    type: references
  - target: ix://agent-ix/filament-driver/FR-005
    type: depends_on
---
# FR-834: Carry a generate request and its per-item artifacts as documents

## Description

When a caller invokes `fsl generate <request-file>` in a build that routes
generation, the tool SHALL read one `native-generate/1` request, admit its
selected checked subject, and generate the requested artifacts for its items
through the route for each target. The tool SHALL write one `filament-outcome/1`
document with operation
`generate` to standard output and return the exit status defined by
[FR-301](FR-301-expose-complete-cli.md). When `--output` is supplied, the
language implementation SHALL also write the generated artifact set to that
directory, as FR-817 assigns target-file writes to the language and not the
CLI. The outcome document retains every FR-331 artifact's exact bytes and
source map; the directory is a second destination for those bytes.

This contract reuses the shared source/package selections, provider registry,
result items and limits. It defines generation-specific item selection,
target handling, artifact output and refusal behavior. It does not define a
new provider protocol or generator implementation. This FR defines the
semantic `generate` result branch; FSL FR-286 and the published
`filament-outcome/1` schema SHALL add that branch before an implementation
claims conformance. FR-286 remains the owner of the outcome document's
serialization. The request and shared result-member reuse follow the
[FR-833](FR-833-carry-prove-requests-and-results-as-documents.md) pattern:
FR-834 references the shared native-analyze/1 members in FR-520 instead of
restating them.

## Inputs

One JSON document `{"format":"native-generate/1","request":{...}}`.
The outer object admits exactly `format` and `request`; `format` is exactly
`native-generate/1` and `request` is an object. An absent or non-object
`request`, an unknown outer member, or another format refuses
`invalid-request`, exit `20`, before any source or package is read. Another
format is named by its exact received value.

## Request members

The tool SHALL admit exactly the request members in
[FR-520](FR-520-carry-analyze-requests-and-results-as-documents.md)'s
"Document members" request table, with that table's multiplicities, types,
defaults, path resolution, identity rules and refusals, plus the generate-only
`kani` member defined below, subject to these generate-specific restrictions:

- FR-520's execution-only independent evidence selection is outside the
  generate request.
- Exactly one of `program` and `package` is required. Both or neither
  refuses the whole request `invalid-request`, exit `20`, naming both
  members. `program` selects source to check and package in this invocation;
  `package` selects an existing checked-package handoff, admitted under
  FR-520 without compiling source.
- `items` is required and is a nonempty ordered array. An absent, non-array
  or empty `items` refuses the whole request `invalid-request`, exit `20`,
  naming `items`. No implicit selection of all declarations is performed.
- Each item admits only FR-520's shared `claim`, `kind`, `backend` and
  `required` members, with their shared meanings and defaults, and the
  generation-specific `target` below. A generation item requires explicit
  `claim` and `kind`; a missing `claim` or `kind` refuses the whole request
  `invalid-request`, exit `20`, naming the item and member. For
  `proof-harness` and `aot-crate`, `backend` keeps FR-290's optional
  unique-candidate behavior. For `runtime-monitor`, a syntactically valid
  `backend` settles only that item `invalid-request` at its `backend` member.
  `required` keeps FR-520's default. The item does not admit `simulation` or
  the other analysis-item members. An unknown or disallowed item member refuses
  the whole request `invalid-request`, exit `20`, naming the item and member.

`clocks` and `extensions` are admitted as FR-520 defines them. Both are
request-wide and neither is an item member. `clocks` applies to the source
route only and gives every item the same compile, as an analyze request over
the same source; `extensions` is admitted on the source and the package routes,
as FR-520 states.

A `program` selects source to check and package in this invocation. A
`package` selects an existing checked-package handoff. In either case, the
driver obtains the emitted package from that check or handoff. For
`proof-harness` it passes the package through the FSL `lower` operation.
For `aot-crate` it uses FSL typed-plan lowering over the checked entry.
For `runtime-monitor` it uses the checked clause and its occurrence directly.
Item selection preserves the selected package and
source identity on both routes. The request accepts neither caller-supplied IR
bytes nor node ids.

The generation-specific `target` member is:

| Member | Multiplicity | Meaning |
| --- | --- | --- |
| `target` | 1..1 | One of `proof-harness`, `aot-crate` or `runtime-monitor`. There is no default. |

For each proof harness the generator SHALL consume the identical [FR-840](../ir-proof/FR-840-lower-checked-proof-programs.md) program, binding and ordered members as verification. The published harness carries no proof verdict. The request-level `kani` member supplies the one Kani generation context shared
by every `proof-harness` item in this request:

| Member | Multiplicity | Meaning |
| --- | --- | --- |
| `kani` | 0..1 | `{memory_bytes, wall_clock_ms, subject_path, crate, unwind}`. Required when any item requests `proof-harness`; forbidden when no item requests that target. |

The `kani` object's members are:

| Member | Multiplicity | Meaning |
| --- | --- | --- |
| `memory_bytes` | 1..1 | A positive JSON safe integer in `1..=9007199254740991`; the explicit CG `ProofCeilings.memory_bytes`. |
| `wall_clock_ms` | 1..1 | A JSON safe integer in `0..=9007199254740991`; the explicit wall-clock ceiling in milliseconds, converted to `ProofCeilings.wall_clock`. Zero is preserved as an immediate execution ceiling. |
| `subject_path` | 1..1 | A nonempty Rust path naming the customer subject. The driver parses it during executor preparation, before candidate selection or any item generator call. |
| `crate` | 0..1 | A nonempty path to the selected package's `Cargo.toml`; the package must have exactly one library target. FSL resolves the path once at request admission against the request document's directory under FR-520's native-request-directory rule, preserves the authored path string in the request echo, and passes the resolved selection in `GenerateKaniContext`. |
| `unwind` | 0..1 | A JSON integer in `1..=1024`, the CG Kani loop-unwind bound. When absent, the selected Kani toolchain's default applies. |

The `kani` object admits exactly those five members. It is request-wide, so all
`proof-harness` items use the same ceilings, subject path, crate selection and
unwind policy; a caller requiring different contexts makes separate requests.
The authored crate path is echoed unchanged and its resolved path is passed to
the driver's Kani generation context. An item whose proof calls user code
requires `crate`; without it, only that item settles `invalid-request` with
`missing-member` naming `/request/kani/crate`, and sibling items continue. A
value rule, precondition or plain invariant that does not call a linked
operation needs no crate. These values are not `generate.output_bytes`,
`generate.work_units` or provider transport limits.
An absent `kani` object when a `proof-harness` item is present, a `kani` object
when none is present, or a missing, duplicate, unknown or malformed member
refuses the whole request `invalid-request`, exit `20`, before any generator is
invoked. FSL validates the object's shape, integer types and numeric ranges
before source or package admission. After successful source or package
admission, the driver's executor preparation parses `subject_path` as a Rust
path before candidate selection and before any item generator call; an invalid
path refuses the whole request `invalid-request`, exit `20`. A zero
`memory_bytes`, negative, fractional, string, boolean, null or
greater-than-9007199254740991 ceiling, an empty `crate` path, or an `unwind`
outside `1..=1024` is malformed. A supplied `crate` path selects the
`Cargo.toml` of a package with exactly one library target, as in FR-833; FSL
resolves it once at request admission under FR-520's native-request-directory
rule and retains the authored string in the request echo. When `unwind` is absent, FSL passes
no explicit unwind bound so the selected Kani toolchain's default applies.

Items retain their request order and the same declaration may appear more than
once when its target or selected backend differs. A missing or empty item
list, absent required item member, unknown member, duplicate member, malformed
member, unknown `kind` or unknown `target` refuses the whole request
`invalid-request`, exit `20`, naming the first offending member in request
order. For `proof-harness`, a `claim` resolves as FR-520 states for analyze: a
clause or claim name or, for a `value-validity` item, a `Boolean`-result function's body root
([FR-484](../ir-proof/FR-484-check-value-validity-items.md) "Claim"; the
FR-290 claim-form table). A function that is not `Boolean`-result is not a
form, and a `Boolean` function with no clause occurrence (a literal or local
body) has none to claim: each resolves, and after FR-290 backend selection
settles `unsupported` as "Capability and target selection" states for a claim
the generator cannot emit, naming the kind, selected backend, target and the
function's declaration locus. A `claim` that does not resolve in the checked
package (unknown, or a bare name shared by two declarations) refuses only that
item as `invalid-request` with its request index and request-member locus; no
source locus is fabricated. For `aot-crate`, a `value-validity` item names
a checked pure value function of any checked result type, and an
`operation-contract` item names an executable state clause. The name
resolves in the same admitted package. The driver retains the actual
checked entry and occurrence, using the function declaration occurrence
where the body has no claim occurrence. These kind values select advertised
provider capability pairs for generation. A function entry does not thereby
assert a proof claim or acquire a proof-harness projection.

## Outputs

For each admitted request item, the tool writes one result item in request
order. The item echoes its zero-based `request_index`, requested `target` and
`required` value, and carries its FR-331 terminal accounting record. A
successful item also carries the full FR-331 artifact records belonging to
that request index, including `kind`, `identity`, exact `bytes` and
`source_map`. Each source-map entry maps a generated byte region to the
corresponding checked node occurrence and its source locus. The generated
bytes are the artifacts of the selected target; the item does not replace them
with a path or digest. The outcome document's root `artifacts` member remains
empty (`[]`) under FR-286; it does not replace the per-item artifact payloads.

On the FR-290 routes, an item whose candidate set is empty settles `unsupported`
with the FR-331 diagnostic naming its requested kind, target and resolved claim's
checked-node source locus. When the request named a backend, the diagnostic
also names that requested backend; otherwise it names no backend because none
was selected. A named unknown backend settles FR-290's `unknown-backend`
refusal naming that requested backend and the resolved claim's source locus.
If FR-290 selects one backend but its generator cannot emit the requested
target, it normally settles `unsupported` with the FR-331 diagnostic naming its
requested kind, selected backend, target and resolved claim's source locus.
Linked Kani preparation that discovers a missing finite bound settles
`requires-bound` in both `generate` and `prove`. Carry the same FR-331
`bound_site` under the native `record` as FR-520 specifies. The item carries
no diagnostic or artifact and creates no artifact file.
Either unsupported item emits no artifact and has no artifact file. A refusal
or incomplete result remains the typed outcome and cause owned by FR-331 and
the stage limits; the tool does not substitute an empty artifact or a
successful result.

The result is one RFC 8785 canonical `filament-outcome/1` document conforming
to the `generate` branch that FSL FR-286 and its published schema must add. It
carries the registry and aggregate members and one item result/accounting
entry for each request item, using the FR-331 terminal-record spellings and
request ordering, plus the echoed `target`, `required` and per-item FR-331
artifact payloads defined above. The root `artifacts` member remains empty
(`[]`) as FR-286 requires. No separate document format is introduced. The
same admitted request through the library and the CLI produces byte-equal
outcome documents under FR-300.

## Behavior

- **Generation and routing.** The driver SHALL resolve a `proof-harness`
  claim to the selected checked package's lowered IR. The driver SHALL use
  the `lower` then `generate_routed` sequence in
  [filament-driver FR-001](ix://agent-ix/filament-driver/FR-001).
  The driver SHALL resolve an `aot-crate` claim to the selected checked executable
  entry. When FR-290 selects a backend, the AOT generator SHALL emit from the FSL
  typed plan of the selected entry under FSL FR-1059. Both routes supply
  FR-331 artifacts as
  [filament-spec-language FR-280](ix://agent-ix/filament-spec-language/FR-280)
  and ADR-029 EB-6 specify. `proof-harness`, `aot-crate` and
  `runtime-monitor` are distinct generation targets; requesting one never
  silently substitutes another.
- **AOT artifact.** A generated `aot-crate` item SHALL carry one FR-331
  artifact containing the uncompressed crate archive and occurrence map
  defined by FSL FR-1059. The output directory SHALL retain the exact archive
  bytes in the existing indexed location. A consumer materializes that
  archive into a build directory under FSL FR-1059.
  When a selected AOT generator refuses a checked construct, the diagnostic SHALL
  name the construct and its checked source locus in addition to the kind,
  backend and target. The diagnostic uses
  `unsupported_projection`/`unsupported-requested-capability`. The item
  emits no archive or output file.
- **Kani context.** When any item requests `proof-harness`, the caller SHALL
  provide the request-level `kani` object above. The driver SHALL pass its
  explicit proof ceilings, subject path, optional authored and resolved crate
  paths, and optional unwind bound to the Kani generation context for every
  proof-harness item. When `unwind` is absent, the context carries no explicit
  bound and the selected Kani toolchain's default applies. FSL SHALL NOT invent
  proof ceilings or derive them from generation-stage limits. If the context
  is absent or invalid, the whole request refuses `invalid-request` before any
  item generator runs; no item or artifact is settled. A missing `crate` for an
  item whose proof calls user code refuses only that item as `missing-member`
  for `/request/kani/crate`; other items retain their settlements and artifacts.
- **Capability and target selection.** For `proof-harness` and `aot-crate`,
  FR-290 alone determines the candidate
  set, candidate order, named-backend validation and ambiguity, using its
  existing kind and other applicable capability rules. `target` does not
  filter or narrow that set. A named but unknown backend refuses that item
  with FR-290's `unknown-backend` cause. If there are multiple FR-290
  candidates and no backend is named, the item is `invalid-request` with
  `ambiguous-backend`, even if only one candidate can emit the requested
  target. After exactly one backend has been selected by FR-290, its generator
  emits the requested target, returns the linked `requires-bound` disposition
  described in "Outputs", or settles that item `unsupported` with
  `unsupported_projection`/`unsupported-requested-capability`, naming the
  requested kind, selected backend, target and claim source locus. It does not
  retry another candidate or substitute a different target. FR-290 and the
  FR-331 manifest schema gain no target-advertisement member under this
  contract.
- **AOT extent and registration.** The driver SHALL classify checked AOT
  executable entries with FR-290's domain-free unbounded extent. The linked
  AOT generator registration SHALL advertise `(value-validity, unbounded)`
  and `(operation-contract, unbounded)`. A bounded-only candidate settles
  `unsupported_projection`/`unbounded-extent` before generation. An
  AOT item has no `requires-bound` disposition.
- **AOT generator interface.** Native AOT generation SHALL use the linked
  typed-plan generator interface. The driver SHALL retain FR-290 process
  provider candidates in the candidate table. The driver's AOT negotiation
  extent stays in the native generation binding and never enters a FR-331
  proof-provider request. When FR-290 selects a process provider that passes
  extent negotiation, the driver SHALL settle it under the existing
  `unsupported_projection`/`unsupported-requested-capability` rule for an
  unavailable target. Registry startup and manifest acquisition follow
  ADR-029. When a process provider is selected for AOT, the driver SHALL send no AOT request frame, make
  no generator invocation for the process provider, and neither launch
  another process for the item nor retry another candidate.
- **Built-in runtime monitor.** The built-in generator SHALL serve
  `runtime-monitor` items without FR-290 candidate selection or calls to a
  proof or process backend for those items. This route is available with an
  empty proof-backend registry and when several proof providers advertise the
  item's kind. The generator SHALL resolve a monitor claim by checked clause
  name on the source and handoff routes. It uses the selected occurrence and
  source provision. A missing or ambiguous name follows the item-local refusal
  above. The producer name in a generated item's backend record is
  `runtime-monitor`. It names the
  built-in generator and cannot select a provider for that target.
- **Admission and item independence.** Invalid shared members, malformed
  request structure and source/package admission failures refuse or fail
  before dispatch under FR-520 and FR-331. Once the request and checked
  subject are admitted, an item refusal or unsupported target settles that
  item only; supported siblings continue and retain their artifacts. The
  record order and every artifact's `request_index` equal the request item
  order. Every artifact source map resolves through the selected package's
  source provision; an absent source span remains absent rather than being
  fabricated.
- **Required items and aggregate.** `required` keeps FR-520's default of
  `true` and determines only whether an item contributes to aggregate
  completeness. A required item contributes complete success only when its
  requested target generated at least one FR-331 artifact; an unsupported,
  refused or incomplete item is an aggregate gap. An optional item's
  settlement does not change aggregate completeness. `required` never changes
  FR-301's category-based process exit ranking: every item category
  participates in the same exit ranking whether its item is required or
  optional.
- **Provider configuration and limits.** `--provider-config <file>` names
  only FR-561's explicit process-provider list; absent configuration uses
  the linked providers and never ambient discovery. `--provider-limit`
  supplies FR-777's single run-wide provider limit set; provider limits are
  not members of this request or its provider-configuration document.
  Request `limits` retain FR-520's shared members. Generation also accepts
  `generate.output_bytes`, default `16,777,216`, and
  `generate.work_units`, default `16,777,216`; each is caller-settable as a
  direct dotted member of `limits` and through FR-301's
  `--limit <name>=<value>`. The request shape is, for example:

  ```json
  {"format":"native-generate/1","request":{"program":{"source":{"file":"counter.native","authority":"agent-ix","identity":"example/counter","document":"Counter","formal_revision":1}},"items":[{"claim":"Counter::step","kind":"operation-contract","target":"aot-crate"}],"limits":{"generate.output_bytes":8388608,"generate.work_units":2000000}}}
  ```

  The direct `generate.output_bytes` and `generate.work_units` members are
  not nested under a `generate` member. Each is a JSON integer in the
  inclusive range `1..=9007199254740991` (the positive integers exactly
  representable by every JSON reader). Zero, negative, fractional, string,
  boolean, null and larger values are malformed. The setting names and values
  are closed: an unknown name, a nested `generate` member, or a malformed
  value refuses the whole request `invalid-request`, exit `20`, naming the
  setting and its request pointer before source or package admission and
  before generation. An omitted setting uses its published default. A setting
  supplied both in request `limits` and through `--limit` refuses
  `invalid-request`, exit `20`, naming `limits` and that setting before
  source or package admission; neither value takes precedence and no
  generation work starts. This follows FR-817's shared CLI setting rule. A
  different `--limit` setting remains independently applicable under FR-301
  and FR-461. The output-byte limit counts the exact generated artifact
  payload bytes across all items, once per FR-331 artifact. A denied charge
  stops the affected open item as `incomplete` with FR-461's
  `limit-reached{limit, value, setting}` and no partial artifact. The
  provider deadline is separate from the request deadline and generator
  stage limits.
- **Artifact directory.** `--output <directory>` resolves the path against
  the request document's directory and asks the language implementation to materialize
  the complete generated artifact set there; the CLI itself writes no
  artifact bytes. The outcome document remains on stdout and still carries
  every artifact's FR-331 bytes and source map. Each artifact is written
  exactly once as raw bytes to
  `item-<request_index>/artifact-<artifact_index>`, where both indices are
  zero-based decimal positions padded to at least six digits. For an item,
  `artifact_index` is the zero-based position, in array order, among entries
  of FR-331's top-level `artifacts` array whose `request_index` equals that
  item's `request_index`.
  Artifact identity and kind are not used as path components. With no
  `--output`, no artifact files are written. The target directory and every
  path at it SHALL be absent before generation; an existing file, directory
  or symlink at the target refuses `invalid-request`, exit `20`, naming the
  target, and is left untouched. The language SHALL expose no partial target
  directory: it writes the complete admitted artifact set only after all
  generation results and bytes are ready, and removes any private staging
  output on a refusal, incomplete result or write failure. A write failure
  settles the run as internal-failure, exit `30`, with an `output-failure`
  diagnostic; no target directory remains. When a successful request emits
  no artifacts because every item is unsupported, `--output` creates an
  empty target directory and the outcome retains those item settlements.
- **Cancellation and exits.** Cancellation is polled at each charged
  generation work unit under FR-300/FR-460. The current item settles
  `incomplete` with the typed cancellation cause and no partial artifact;
  already settled items and artifacts remain in the outcome, but an
  `--output` directory is not committed. FR-301's category ranking applies
  to the result items. Request admission refusal exits `20`, unsupported
  items exit `21`, incomplete limits or cancellation exit `22`, output
  failure exits `30`, and a request whose items all generate successfully
  exits `0`.

### Runtime monitor artifact

The built-in generator SHALL emit one self-contained, `no_std`-compatible Rust
module of FR-331 artifact kind `runtime-monitor`. The module uses neither
allocation nor external dependencies. Its source map names the checked clause
and occurrence. Its interface is:

```rust,ignore
pub struct Reading { /* one public field per checked record field */ }
pub enum Verdict { Ok, Breach { position: u64 }, Refused }
pub struct Monitor { position: u64 }
impl Monitor {
    pub const fn new() -> Self { /* implementation */ }
    pub fn observe(&mut self, reading: &Reading) -> Verdict { /* implementation */ }
}
pub const CLAUSE: &str = /* checked clause name */;
pub const PACKAGE_DIGEST: &str = /* integrity digest */;
```

`CLAUSE` SHALL hold the resolved checked clause's name. `PACKAGE_DIGEST` SHALL
hold the lowercase hexadecimal SHA-256 integrity digest of the exact canonical
checked-package bytes from the selected source emission or handoff. It occurs in
the module payload, including the artifact's exact `bytes`, and confers no package
identity, version, selection authority or sameness test under
[FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md).

The supported clause kind is `temporal-satisfaction`, activated `on origin`,
with formula `always holds(p)` over a record under the infinite-trace or
event-position profile. Each record field has Boolean, bounded integer or enum
type. The checked Boolean predicate `p` may read those fields and literals
through `and`, `or`, `not`, `implies`, comparisons, equality, addition,
subtraction and multiplication. `Reading` SHALL use `bool`, the smallest
unsigned Rust integer type for nonnegative bounds or the
smallest signed Rust integer type for bounds including negative values, and a
Rust enum with one variant per checked case for each enum field. Integer
arithmetic SHALL preserve the checked semantics in `i128`. When checked bounds
cannot fit an integer operand or intermediate operation in `i128`, generation
SHALL refuse the construct as unsupported before emitting a module.

`Monitor::new` SHALL initialize the next position to zero. `observe` SHALL
validate the reading's bounded fields before any position advances. An
out-of-bound value SHALL give `Verdict::Refused` without advancing the counter.
For each accepted reading, `observe` SHALL evaluate `p` with its checked
operand order, return `Ok` for true or `Breach { position }` for false using
the current position, and advance the position exactly once. The position
counter SHALL refuse a reading if advancing it would overflow `u64`. Every
accepted false reading is a breach under
[FR-114](../observation/FR-114-assess-replay-and-incremental-consistently.md).

A resolved item outside this fragment SHALL settle `unsupported` with
`unsupported_projection`/`unsupported-requested-capability`, naming the requested
kind, target and unsupported construct at its checked source locus. Examples
include nested temporal operators, past operators, explicit windows, timed
profiles, `on each`, captures, helper calls and model-object subjects. The item
SHALL emit no artifact. The existing tick-monitor plan of
[FR-487](../../objects/interfaces/FR-487-checked-package-monitor-plan-body.md)
remains a separate target contract for timed monitoring.

## Acceptance Criteria

All CLI cases use `fsl generate <request-file> --format json` in a build that
routes `generate`. Unless an AC names `--output`, the command writes no
artifact files; all result artifacts are present in the stdout outcome.

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-834-AC-1 | A valid `native-generate/1` source request with one item whose `claim`, explicit FR-290 `kind`, selected backend and target are supported writes one operation-`generate` outcome item echoing `request_index` 0, the requested `target` and effective `required`; the item carries the full FR-331 artifact bytes and source map, and root `artifacts` is `[]`. The source map resolves to the selected claim's lowered occurrence and the command exits `0`. | Test |
| FR-834-AC-2 | The same request using a valid FR-520 checked-package handoff instead of `program` generates byte-identical item artifacts and source maps; no source compilation occurs. | Test |
| FR-834-AC-3 | A request with both or neither `program` and `package` refuses `invalid-request`, exit `20`, naming both members before dispatch. | Test |
| FR-834-AC-4 | An absent or empty `items` array, absent `claim`, `kind` or `target`, unknown item member, unknown target, unknown kind, absent/non-object `request`, unknown outer member or non-`native-generate/1` format refuses the request before dispatch, exit `20`, naming the first invalid member in input order. | Test |
| FR-834-AC-5 | A request naming a claim absent from the selected checked package settles only that item `invalid-request` with its request index and request-member locus; an unsupported sibling still settles and no source locus is invented for the missing claim. | Test |
| FR-834-AC-6 | For `proof-harness` and `aot-crate`, where `claim` resolves, an empty FR-290 candidate set settles the item `unsupported` with `unsupported_projection`/`unsupported-requested-capability`, naming the kind, target and checked-node source locus, plus the requested backend if one was named and no backend otherwise; a named unknown backend settles only its item with FR-290's `unknown-backend` refusal naming that backend and the checked-node source locus; after FR-290 selects one backend, if its generator cannot emit the target the item settles `unsupported` with `unsupported_projection`/`unsupported-requested-capability`, naming the kind, selected backend, target and checked-node source locus, and emits no artifact or target file. | Test |
| FR-834-AC-7 | For `proof-harness` and `aot-crate`, two FR-290 candidates for the requested kind and no `backend` settle `ambiguous-backend`, even when only one can emit the requested target; reversing backend registration order leaves the outcome byte-identical. | Test |
| FR-834-AC-8 | A request with one supported item and one unsupported item keeps the supported item's artifacts, emits none for the unsupported item, retains request order and exits `21`. | Test |
| FR-834-AC-9 | A source or checked-package admission failure writes no generated artifacts and retains FR-520/FR-331's typed failure and exit category; an absent handoff member is named by the strict package reader. | Test |
| FR-834-AC-10 | A generator stop at `generate.output_bytes` or `generate.work_units` carries the exact limit, effective value and setting, emits no partial artifact for the stopped item, and exits `22`; increasing only that bound to fit the same request completes without changing the generated bytes. | Test |
| FR-834-AC-11 | `--provider-config` registers only its named providers, absent configuration uses only linked providers, and one `--provider-limit` set is passed to every process provider; provider configuration and transport limits inside the request refuse `invalid-request`, exit `20`, before dispatch. | Test |
| FR-834-AC-12 | `--output out` writes each FR-331 artifact's exact bytes once to `out/item-000000/artifact-000000` and subsequent zero-based item/artifact paths, while stdout still carries the full per-item artifact records, including identical `bytes` and `source_map`, and root `artifacts` remains `[]`; the item echoes its requested target. The same request without `--output` writes no artifact files. | Test |
| FR-834-AC-13 | A target directory that already exists as a file, directory or symlink refuses `invalid-request`, exit `20`, leaves it byte-identical and does not start generation; a refusal, incomplete result or output-write failure leaves no partial target directory. | Test |
| FR-834-AC-14 | A successful request whose items all settle unsupported with no FR-331 artifacts writes an empty directory when `--output` is supplied, has no artifact entries, preserves all item diagnostics and exits `21`. | Test |
| FR-834-AC-15 | For a `proof-harness` or `aot-crate` item whose FR-290 candidate set has two backends but only one can emit the requested target, omitting `backend` still settles `ambiguous-backend`; naming either backend selects only that backend, after which the selected generator emits that target or settles the item `unsupported` without trying the other candidate. | Test |
| FR-834-AC-16 | A `required` item contributes aggregate completeness only when its requested target generated at least one artifact; its unsupported, refused or incomplete settlement is a gap. An optional item does not affect aggregate completeness. Changing `required` never changes FR-301's CLI exit code for otherwise identical item categories. | Test |
| FR-834-AC-17 | For the same admitted request, the library and CLI produce byte-equal RFC 8785 outcome documents; every artifact byte string in the document equals the bytes at its `--output` path. | Test |
| FR-834-AC-18 | `native-generate/1` admits direct `limits` members `generate.output_bytes` and `generate.work_units` as positive JSON safe integers, uses each published default when absent, and uses a supplied value unchanged; zero, negative, fractional, string, boolean, null and greater-than-9007199254740991 values, unknown names and a nested `generate` object refuse `invalid-request` naming the setting and pointer before source/package admission. Supplying the same setting in request `limits` and `--limit` refuses `invalid-request` naming `limits` and the setting; a different `--limit` setting remains applicable. | Test |
| FR-834-AC-19 | A request with one `proof-harness` item and a valid `kani` object passes its explicit memory-byte and wall-clock ceilings and subject path to the Kani generation context; when `crate` is supplied, it names the selected package's `Cargo.toml`, the package has exactly one library target, its authored path is echoed unchanged, and its request-directory-resolved path reaches that context. `unwind` is optional, and when absent the context has no explicit bound so the selected Kani toolchain default applies. Every proof-harness item in one request receives the same context. | Test (TC-2119) |
| FR-834-AC-20 | A `proof-harness` request with absent or malformed required `kani` context, or a request with no proof-harness item and a supplied `kani` object, refuses the whole request `invalid-request`, exit `20`, before any generator call and produces no item settlements or artifacts. An absent `unwind` is valid; an empty supplied `crate` path is malformed. Omitting the optional `crate` member follows AC-26. | Test (TC-2119) |
| FR-834-AC-21 | With a test registry whose provider advertises `temporal-satisfaction` `bounded` with `fairness_kinds: []` and records the claim it is given, a source request with `clocks` `{"events":{"kind":"event_position","sequence_authority":"events"}}` and one `temporal-satisfaction` item over `temporal Unused using ep over (s: Sample) clock "events" on origin {...}` calls the provider once, for that clause, over a package whose `temporal_bindings` row for the clause holds the `event_position` clock `events`. The same request without `clocks` refuses `invalid-request`, exit `20`, `details.cause` `missing-clock-selection`, and the provider is not called. | Test (TC-2120) |
| FR-834-AC-22 | PLANNED/UNRUN (QSL-4266; only the clause "that item generates against the package": until the value-validity clause harness lands the AC-23 item settles `unsupported` by AC-6; every other clause is active). `clocks` beside `package` refuses the whole request `invalid-request`, exit `20`, naming `clocks`, before any generator runs; a `clocks` entry FSL FR-640 refuses (unknown `kind`, empty `sequence_authority`) refuses at its pointer. A valid `extensions` member is admitted beside `program`; beside `package` over the checked package of FSL FR-660-AC-1's `retention` unit extended with `function Small using v(n: Int[0, 9]): Boolean pure { n <= 9 }`, with FR-467-AC-1's `retention` entry, a valid `kani` context and the item of AC-23, it is admitted and that item generates against the package, while the same request without the entry refuses at the catalog link. An entry missing `file` refuses `invalid-request` at stage `request` naming `file`, as FR-520-AC-17 states. | Test (TC-2120) |
| FR-834-AC-23 | PLANNED/UNRUN (QSL-4266; until the value-validity clause harness lands the item settles `unsupported` by AC-6 and the generator is not called, except for the unresolved-name sentence, which is active). Over `function Small using v(n: Int[0, 9]): Boolean pure { n <= 9 }`, the item `{claim: "Small", kind: "value-validity", target: "proof-harness"}` with a valid `kani` context and a registry advertising Kani `value-validity` `bounded` calls the Kani generator once with the claim `(Small's body root, its least claim/declaration occurrence)`, and every artifact source map names that node and occurrence. A claim spelled as a name no declaration carries settles `invalid-request` with its request index (AC-5). | Test (TC-2121) |
| FR-834-AC-24 | PLANNED/UNRUN (QSL-4266; only the clause "a supported sibling still generates", which TC-2121 step 2 exercises with `Small`; every other clause is active). With a valid `kani` context and a registry advertising Kani `value-validity` `bounded`, the item `{claim: "negate", kind: "value-validity", backend: "kani", target: "proof-harness"}` over a non-`Boolean` function `negate` resolves (it is not `invalid-request`) and settles `unsupported` with `unsupported_projection`/`unsupported-requested-capability`, its diagnostic naming kind `value-validity`, selected backend `kani`, target `proof-harness` and `negate`'s declaration source locus, the Kani generator is not called for it, with no artifact and no target file; a supported sibling still generates. With no `backend` and two candidates it settles `ambiguous-backend` instead (FR-290 keeps precedence). | Test (TC-2121) |
| FR-834-AC-25 | A `Boolean` function whose body is a literal or a parameter (so it has no `claim`/`declaration` clause occurrence) requested as in AC-24 with a valid `kani` context settles the same `unsupported` outcome and the same four named fields, naming the function's declaration locus; it never reaches the generator. | Test (TC-2121) |
| FR-834-AC-26 | A `proof-harness` item for a linked postcondition, frame or invariant-preservation proof whose `kani` object omits `crate` settles only that item with `invalid-request`/`missing-member` naming `/request/kani/crate`, while a supported sibling still generates; a value-validity item, precondition, or plain invariant that does not call a linked operation needs no `crate`. | Test (TC-2119) |
| FR-834-AC-27 | A linked Kani generator that discovers a missing finite bound after backend selection produces the same `requires-bound` disposition and checked `bound_site` on native generate and prove. Neither emits a diagnostic or artifact for the item, and generate creates no artifact file for it. | Test |
| FR-834-AC-28 | In an empty proof-backend registry and in one with two providers for `temporal-satisfaction`, a supported `runtime-monitor` item produces one artifact through the built-in generator with no FR-290 selection for that item. In a mixed request, the two providers still give an unnamed proof or AOT sibling `ambiguous-backend`. An explicit `backend` refuses only its monitor item at that member. Missing and ambiguous monitor claim names follow AC-5. | Test |
| FR-834-AC-29 | Over the checked brake rule, two runs and the equivalent checked-package handoff produce the same single Rust module bytes and source map. The FR-331 artifact maps back to the checked clause occurrence. `--output` writes exactly those bytes. The module exposes `Reading`, `Verdict`, `Monitor`, `CLAUSE` and `PACKAGE_DIGEST` as specified, with the digest matching the exact admitted package bytes. The module compiles with warnings denied on the host and for `thumbv7em-none-eabi` in a `no_std` crate without dependencies or allocation. | Test |
| FR-834-AC-30 | For the brake record cases and generated cases covering bounded integer endpoints, both Boolean values and enum cases where present, the module reports the same breach positions as incremental `monitor`. Consecutive false readings give distinct positions starting from the zero-based accepted count. An out-of-bound reading returns `Refused` and the next accepted reading keeps the position it would have had without the refusal. | Test |
| FR-834-AC-31 | Individually select a clause with nested temporal operators, a past operator, a window, a timed profile, `on each`, a capture, a helper call, a model-object subject, or arithmetic whose bounds can overflow `i128`. Each item settles `unsupported`, naming the reason and checked locus, and writes no artifact. A supported sibling still emits its module. | Test |
| FR-834-AC-32 | Source and checked-package handoff requests for the same admitted package with a `value-validity` item for a non-Boolean pure value function and an `operation-contract` item for an executable state clause emit one byte-identical crate archive per supported item and identical checked occurrence mappings. With `--output`, each indexed file equals its artifact bytes and materializes as the crate from FSL FR-1059. An unsupported checked construct names its cause and locus and writes no archive. Swapping the two kinds settles each `inapplicable-kind`, and an unnamed ambiguous selection settles `ambiguous-backend`, before any generator runs for that item. The same function on the proof-harness route preserves AC-24. | Test |
| FR-834-AC-33 | A named linked AOT candidate advertising both required unbounded pairs reaches generation on each valid entry of AC-32. A selected bounded-only candidate returns `unsupported_projection`/`unbounded-extent` without invoking a generator or returning `requires-bound`, including for a function with finite parameter bounds. Naming an unknown backend preserves FR-290's `unknown-backend` with the same checked entry. A named proof-harness request still uses its proof extent and keeps AC-24 and AC-27's respective unsupported and requires-bound behavior. | Test |
| FR-834-AC-34 | With one linked and one process provider advertising the item's kind and unbounded mode, an unnamed AOT item settles `ambiguous-backend`. The same item naming the process provider settles `unsupported_projection`/`unsupported-requested-capability` with the selected backend, target and checked locus. The process fixture supplies its manifest through ordinary ADR-029 startup and hello. After registry startup neither item causes an AOT request frame, process generator invocation, additional process launch, artifact or retry of the linked candidate. A proof-provider frame still rejects this empty-domain extent under FR-331-AC-89. | Test |

## Dependencies

- [FR-520](FR-520-carry-analyze-requests-and-results-as-documents.md) owns
  shared source/package selection and shared request-member rules.
- [FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) owns
  capability kinds and backend negotiation; [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)
  owns artifact, diagnostic and terminal-record spellings.
- [FR-300](FR-300-expose-rust-lifecycle-api.md) owns the typed `lower` and
  `generate` operations; [FR-301](FR-301-expose-complete-cli.md) owns CLI
  options, output routing and exit ranking.
- [FR-561](FR-561-configure-process-providers-through-a-provider-configuration-document.md)
  owns provider configuration; [FR-777](FR-777-carry-one-provider-limit-set-per-provider-routing-run.md)
  owns provider transport limits; FR-460/FR-461 own stage limits.
- FSL [FR-280](ix://agent-ix/filament-spec-language/FR-280) owns the FSL
  boundary and its FR-331 artifact contract; driver
  [FR-001](ix://agent-ix/filament-driver/FR-001) owns `lower` followed by
  `generate_routed`.
- FSL [FR-286](ix://agent-ix/filament-spec-language/FR-286) and the
  published `filament-outcome/1` schema must add the generate branch before
  implementation; this FR defines that branch's generate-specific semantics.
- Driver [FR-005](ix://agent-ix/filament-driver/FR-005) owns the caller-supplied
  Kani `ProofCeilings` and requires the driver to pass them unchanged.
