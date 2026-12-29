---
id: FR-833
title: "Carry a prove request and its per-item settlements as documents"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-520
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-300
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-301
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-290
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-331
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-561
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-777
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-350
    type: references
  - target: ix://agent-ix/filament-specification/FR-779
    type: references
---
# FR-833: Carry a prove request and its per-item settlements as documents

## Description

When a caller invokes `fsl prove <request-file>`, the tool SHALL read one
`native-prove/1` request and invoke [FR-300](FR-300-expose-rust-lifecycle-api.md)'s
`prove` operation over its selected claims. After configuration preflight,
the tool SHALL write one
`filament-outcome/1` document with `operation` `prove` in JSON mode and return
[FR-301](FR-301-expose-complete-cli.md)'s exit status.

This requirement owns the document pair. It reuses the analyze document's
subject, item and result members; it adds no provider protocol or proof engine.

## Inputs

One JSON document `{"format":"native-prove/1","request":{...}}`.
The two outer members are required; unknown outer members, an absent `request`
or a non-object `request` refuse `invalid-request`, exit `20`. Another `format`
refuses `invalid-request` at stage `request`, exit `20`, before `request` is
read. Its `details` are `{"path": "/format", "accepted": ["native-prove/1"]}`.
As FSL FR-1047 states for every request entry, a request format never refuses
`unknown_wire`.

## Request members

The tool SHALL admit exactly the request members in
[FR-520](FR-520-carry-analyze-requests-and-results-as-documents.md)'s
"Document members" request table, with that table's multiplicities, types,
defaults, path resolution, identity rules and refusals, subject to these
prove-specific restrictions:

- Exactly one of `program` and `package` is required. Both or neither refuse
  the whole request `invalid-request`, exit `20`, naming those members.
- `items` is required and is a nonempty ordered array. Absent, non-array or
  empty `items` refuses the whole request `invalid-request`, exit `20`, naming
  `items`. No implicit selection of all declarations is performed.
- Each item uses FR-520's analysis-item table, except that `claim` is required
  and `simulation` is not admitted. A missing `claim`, a `simulation` member
  or `kind` `simulation` refuses the whole request `invalid-request`, exit
  `20`, naming the item and member. All other item members retain FR-520's
  rules; this contract adds no `capability` alias for `kind`.
- A prove item MAY carry the optional `state_constraint` member, the closed
  object `{node, occurrence}` of one checked `constraint` occurrence. It is
  admitted only on an `operation-contract` item whose claim is an FR-485
  `invariant` form routed to linked Kani for a bounded proof about bound code;
  FR-196 defines checked-package binding and semantics. It is separate from
  `check.limits` and from a model-check item's `reductions.constraint`.
  A malformed selector shape refuses the whole request as `invalid-request`,
  exit `20`, naming `/items/<i>/state_constraint`, before dispatch. A
  well-formed selector whose route, clause, point, package or context fails
  FR-196 admission declines only that item with `invalid_runtime_input` /
  `invalid-value`, retaining FR-520's native item diagnostic. The selected
  occurrence is retained through request admission and contributes to Kani
  obligation identity under FR-196. It does not create or change a provider
  request identity; the linked Kani in-process provider form has none.

`program` selects source to check in this invocation; `package` selects an
already checked handoff directory, including its strict-reader identity and
equality witnesses. Supplied `documents`, `subject`, and item
`temporal.subject` supply the binding over which the claim is decided, using
FR-520's precedence. Source selection and subject binding are distinct:
neither a source label nor a package identity supplies missing model objects,
initial states, universes or proof bounds. Source-only dependency and
compilation members alongside `package` retain FR-520's admission rules.

The declared qualified `claim` is resolved in the selected checked package.
An unresolved claim refuses that item `invalid-request`, exit `20`, naming
the claim and its request position. `kind` selects an
[FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) capability;
its omission uses FR-520's unique-kind default only. `backend` explicitly
selects a registered `BackendId`. For a linked implementation item the tool
applies FR-290's selection rule before the candidate table. Outside that rule
the candidate table retains its ordinary ambiguity refusal. The tool computes
`request_index`, `extent` and `candidates`; caller-supplied versions refuse
the whole request as FR-520 requires. No backend is selected by registration
order or silently substituted.

### Bound code fixtures

A linked code item may select an operation by its qualified name for its generated frame, or a checked model refinement by its qualified name for the complete ordered simulation set, with kind `operation-contract`. Resolve these names before expanding generated members. A temporal clause selected with explicit Kani and `options.steps` identifies the FR-839 monitored code search through its unique implementation guarantee. Use its initial binding and checked finite domains. Missing or ambiguous bindings refuse before dispatch. Preserve caller identity on all expanded members and replay. No implicit initial snapshot or bound is taken from the package.

### Prove item options

Verus and Kani use the same per-item `options` map. The map does not select a
backend and its values do not add or remove a backend candidate. When the item names no backend, apply the [FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) automatic selection rule. The selected backend admits only the option names listed for it
below.

| Option | Kani | Verus | When absent |
| --- | --- | --- | --- |
| `crate` | Required | Required | `missing-member` |
| `toolchain` | Required | Required | `missing-member` |
| `steps` | Positive canonical U64String for FR-839 monitored searches only | Refused | `requires-bound` for a monitored search. Independent of loop unwind. |
| `unwind` | Optional, canonical `U64String` in `1..=1024` | Refused as `unknown-option` | Kani toolchain default behavior; see below |
| `memory_bytes` | Optional canonical `U64String` in `1..=17179869184` | Optional canonical `U64String` in `1..=17179869184` | Product memory ceiling below |
| `wall_clock_ms` | Optional canonical `U64String` in `0..=9007199254740991` | Optional canonical `U64String` in `0..=9007199254740991` | Product wall-clock ceiling below |

`crate` is a nonempty path to the selected package's `Cargo.toml`; the
package must have exactly one library target. `toolchain` is a nonempty path
to the selected backend's executable or installation entry point. For
Verus, the runner uses and records the matching Rust toolchain identified for
that entry point. The producer SHALL resolve both paths once at request
admission under FR-520's native-request-directory rule and carry the resolved
selections to generation and verification. The request echo retains the
authored path strings. The resolver SHALL NOT infer a package or target from
a workspace, choose a binary or alternate feature selection, or select a
compiler or verifier from the ambient environment. For Verus, the authored
relation selects the Rust function inside the selected library target.

For a selected Kani backend, absence of `unwind` means the producer does not
pass an explicit per-item unwind bound; the effective default is the
`--default-unwind` default of the selected Kani toolchain, whose version and
invocation options FR-196 records. Thus loop-free code uses that toolchain's
effective no-loop bound, while code with loops retains Kani's default loop
unwinding behavior. This is not an FR-833 numeric default and is not inferred
from the request, package identity or ambient environment. A supplied bound
overrides that default for the item. A failed unwinding assertion settles
`inconclusive` with FR-331's bare `unwind` cause. Verus has no per-item
solver-limit option; its solver limit is fixed
by the product at `product.verus.solver_rlimit`. Reaching it settles
`incomplete` with FR-331's `limit-reached` cause, naming `solver_rlimit`, the
fixed decimal value and that product setting. A request cannot raise this
limit.

The producer SHALL validate the requested values against the option table
before choosing the effective execution limits. A requested memory value
above `17179869184` bytes is refused as `invalid-option-value`. A valid
request retains its authored values in the request echo.

Each proof has product ceilings of `16000000000` bytes and `300000` ms.
The producer SHALL use the lowest applicable ceiling for each resource among
the product ceiling, the supplied item limit and the remaining allowance
of the enclosing request or provider. An omitted item option contributes no
lower limit. The producer sets one monotonic deadline before proof preparation
and carries it through tool probes, build, all proof members, witness search,
replay, checking and teardown. The effective memory ceiling covers retained
proof data and the aggregate memory of the process group and its descendants.
If the host cannot enforce that ceiling, the runner SHALL refuse before
launch with its typed outcome.
Applicable item resource ceilings and request/provider deadlines are enforced
concurrently; the first applicable stop ends the affected item or run. The
producer maps each stop to FR-331's closed settlement for its actual cause:
Kani `ResourceExhausted` uses `incomplete` with
`limit-reached{limit, value, setting}` and setting `kani.<limit>`; Kani
`TimedOut` uses `incomplete`/`timed-out` for the backend's own time limit;
Verus's fixed solver limit uses
`limit-reached{limit: solver_rlimit, value, setting}` and setting
`product.verus.solver_rlimit`, while its memory and wall-clock settings are
`verus.memory_bytes` and `verus.wall_clock_ms`;
caller deadlines use FR-331's `incomplete`/`cancelled{source}`. A ceiling or
deadline does not change the result schema, terminal vocabulary or cause
variants owned by FR-331. A Kani unwind bound is proof scope, not a resource
ceiling or deadline, and an insufficient bound follows the separate
inconclusive unwinding-failure rule above. `wall_clock_ms` limits one item.
FR-520 request limits and FR-777 provider deadlines cover the whole run and
may stop it earlier.

The backend descriptor publishes the allowed names for its selected tool;
`crate` and `toolchain` are required for either backend, while `unwind` is
Kani-only and the two limits are admitted by both. The tool SHALL validate
options for the selected backend in this order: FR-779's unknown-option check
(least unpublished name in byte order), missing required option check (first
missing name in table order), then supplied-value and path validation (first
malformed option in table order). Defaults apply only after these checks. A
missing required option settles only that item as FR-779
`invalid_runtime_input`/`missing-member`, at
`/request/items/<index>/options/<member>`. An explicitly empty path,
malformed or out-of-range value, or an invalid crate selection settles FR-779
`invalid_capability`/`invalid-option-value`. Numeric option values are
canonical unsigned 64-bit decimal strings (`U64String`), not JSON numbers.
An unavailable selected toolchain follows FR-290's tool probe and FR-350's
warning rules. Unknown options for the selected tool remain refused as
FR-779 `invalid_capability`/`unknown-option`. These item failures preserve
sibling results; an omitted options map is treated as missing `crate`.

## Outputs

For an admitted item list, the tool SHALL write each result item in request
order using FR-520's "Result items" member contract, with exactly one
[FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)
terminal accounting record per item. `settled_by` distinguishes a disposition
from a provider result; a disposition-settled item has no invented result
entry. For either settlement the terminal record SHALL satisfy
[FR-331’s proof trust report](../../objects/interfaces/FR-331-backend-provider-envelope.md#proof-trust-report)
contract. Preserve `accounting[i].trust_report` in JSON and render all six
members in text for the same request index, including empty arrays.
The document carries FR-520's root `aggregate` and `registry` members.
The `prove` operation changes neither the FR-331 terminal vocabulary nor the
meaning of `measured`, `tested`, bounded evidence, proof basis or certification.

The tool SHALL encode the document in RFC 8785 canonical JSON and use the
`prove` branch of FSL FR-286's single published `urn:filament:outcome:1`
schema. A second prove-only outcome schema or envelope is not published.
Library and CLI invocations of the same request produce byte-equal JSON
outcomes under FR-300.

## Behavior

- **Admission and preflight.** Invalid document structure and shared-member
  admission failures refuse the whole request before provider dispatch.
  Source checking or handoff admission that fails before claims can be
  resolved produces the stage's typed failure with operation `prove` and no
  fabricated item settlements. Once items are admitted, an item refusal
  settles only that item; supported siblings continue. FR-331's required
  derived items retain its ordering and terminal-record rules.
- **Negotiation and location.** The tool SHALL use FR-290's applicability,
  candidate and negotiation rules without changing their outcome category.
  An unknown named backend settles `invalid-request` with
  `invalid_capability`/`unknown-backend` (exit `20`); an empty candidate set,
  including a known backend that does not advertise the requested kind,
  settles `unsupported` with
  `unsupported_projection`/`unsupported-requested-capability` (exit `21`).
  Capability refusals and unavailability retain the requested capability
  kind, the named backend when present, and the claim's checked node and
  occurrence locus, resolved through the package source map. An invalid
  selection with no resolvable claim carries its request position instead
  of an invented source locus. Tool-probe and post-dispatch failures retain
  FR-290/FR-331's distinct typed causes and categories.
- **Provider transport.** FR-300's `prove` row owns the stage sequence.
  An in-process provider receives the checked package, even when emission
  is unavailable. A process provider requires emitted package bytes;
  FR-300-AC-6's no-emission case settles that item `unsupported`, naming its
  kind, backend and unavailable emission, with no request frame written.
  Generation alone never establishes a proof. FR-520's independent evidence
  selection governs native checking and cross-check replay. Validation
  needed to establish a provider's exact result remains part of settlement.
- **Induction counterexamples.** For source and checked-package requests,
  `prove` SHALL preserve the selected property claim locus, backend and
  original request index through the same FR-347 replay as `analyze`.
  [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)
  "Artifacts, counterexamples and accounting" determines the failed part
  from the exact base or step parameter nodes. A counterexample from a
  different selection or one that fails that replay SHALL NOT settle the
  item `refuted`.
- **Limits and configuration.** Request `limits`, item limits, diagnostic
  grants and `deadline_ms` retain FR-520's ownership and defaults.
  `--provider-config` names only
  [FR-561](FR-561-configure-process-providers-through-a-provider-configuration-document.md)'s
  explicit provider list; absence uses linked registrations, never ambient
  discovery. `--provider-limit` supplies
  [FR-777](FR-777-carry-one-provider-limit-set-per-provider-routing-run.md)'s
  single run-wide provider limit set under FR-462's names, ranges and defaults.
  The request deadline does not replace the provider deadline or transport
  bounds. A configuration-admission failure retains FR-561's preflight
  exception: exit `20`, empty stdout and no provider started; it is not an
  item outcome.
  Configuration and transport limits are not new request members.
- **Certification.** `require_certified` uses FR-520's boolean, lock-derived
  default and proof guard unchanged. `--require-certified` sets it `true`;
  absence preserves the document. An explicit FR-520 opt-in sends proof
  evidence to the existing core checker. A provider's label cannot
  establish certification. An
  uncertified or trusted proof under the requirement settles `inconclusive`
  with `proof-not-certified{basis, certification}`, exit `22`.
- **Aggregation.** `required` and the root aggregate keep FR-520's meaning.
  The process exit still ranks all item categories under FR-301:
  `30`, `20`, `21`, `22`, `10`, `11`, `0`. Marking an item optional cannot
  hide its failure from this process ranking. A preflight failure returns
  that failure's category directly. No `operation-not-routed` refusal is
  substituted for a routed request's admission or item outcome.

The prove branch of the shared FR-520 native outcome schema SHALL project
FR-331's linked outcome, accounting and artifact rules. An insufficient Kani
unwind settles `inconclusive/unwind`. A reached evaluation stop settles
`inconclusive/evaluation-stopped`, including its locus and typed stop. An
actual process limit follows the existing `incomplete` rules. Before proof
launch the record has no executed version, even when a probe ran. A linked
operation-contract refutation carries the independently confirmed
FR-485 counterexample and replay target. An observed normal return that
does not reproduce the violation settles `inconclusive/replay-parity`
with the runner's trust assumption and no counterexample.

## Conformance-vector applicability

The [section 7 inventory](../../../docs/v1-capability-inventory.md#7-ir-proof-backends-and-output-mappings)
currently has 25 BACK rows; the earlier count of 24 does not select items.
Applicability depends on a vector's actual subject operation and inputs,
not its section label.

| Vector or capability | Applicability to this request |
| --- | --- |
| `V1-BACK-005` (the former `-positive` and `-refusal` vectors are removed from the conformance corpus proposal) | Those tool/`prove` vectors expected FR-522's pre-read `operation-not-routed` refusal. They were snapshots for an unrouted build, not valid `native-prove/1` requests or proof evidence, and no longer match a build that routes `prove`. A routed bounded-Kani version needs a request selecting `BoundedCounter`, its model/subject binding and `operation-contract` for this state-invariant clause (FR-290's state-clause family and [FR-485](../ir-proof/FR-485-check-operation-contract-items.md)'s `invariant` form); generation and bounded outcomes retain FR-331's restrictions. The malformed-source case remains a preflight failure when actually read. |
| `V1-BACK-025-positive`, `V1-BACK-025-refusal` | These language/`export` vectors select TLA+ output; they remain export vectors and are not executable through `prove`. |
| `V1-BACK-001`, `V1-BACK-002`, `V1-BACK-006`, `V1-BACK-014`, `V1-BACK-019`, `V1-BACK-023` | Future vectors can exercise selection, independent settlement, replay, exact refusal and SMT certification through this boundary when they supply checked claims, the exact FR-290 kind and subject binding. Applicable kinds include `value-validity`, `operation-contract` and `temporal-satisfaction`; SMT techniques are not additional kinds. This contract does not supply missing engines, certificates or replay inputs, or claim these absent vectors are runnable. |
| `V1-BACK-020`, `V1-BACK-021`, `V1-BACK-022` | A prove vector for the initial Verus route uses the selected `operation-contract` postcondition, these Verus item options, and the FR-353 relation as a required premise. It needs an implementation of the FR-331 Verus proof basis and cause. Declaration checking alone remains a check-stage vector. |
| `V1-BACK-024` | A prove request may supply the SMT verdict; the independent native-runtime verdict and differential comparison under [FR-355](../ir-proof/FR-355-check-smt-runtime-differential-parity.md) are still required. One prove result does not establish this capability. |
| `V1-BACK-017`, `V1-BACK-018` | A generic decomposition implication has no new kind assigned by this contract; it needs its owning declaration-to-kind rule. The backend catalog/descriptor is negotiation input, not itself a selectable claim. |
| `V1-BACK-003`, `V1-BACK-004`, `V1-BACK-007` through `V1-BACK-013`, `V1-BACK-015`, `V1-BACK-016` | Lowering, IR execution, output mappings, source-authority/runtime-containment checks and `native-run-result/2` producer/reader admission keep their owning operation's vectors. This request does not make them prove-eligible merely by grouping them under BACK. |

The corpus owner updates executable requests and expected outcomes when the
route exists; this document changes no authored corpus bytes or qualification
status. Existing provider-envelope vectors still test FR-331 directly.

## Acceptance Criteria

All CLI cases below use `fsl prove <request-file> --format json` in a build
that routes `prove`; except FR-561 configuration preflight, each writes one
outcome with operation `prove`.

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-833-AC-1 | A source request selecting one holding temporal clause, its binding and a registered deciding backend returns one item at index 0, its admitted FR-331 request and one `proved` terminal accounting record, exit `0`. | Test |
| FR-833-AC-2 | The same claim and binding selected through a valid checked-package handoff are decided without compiling source, preserving the handoff's checked claim identity and source locus. | Test |
| FR-833-AC-3 | Requests with both or neither `program` and `package` refuse `invalid-request`, exit `20`, before dispatch. | Test |
| FR-833-AC-4 | Requests with absent, empty or non-array `items` refuse `invalid-request`, exit `20`, naming `items`, with no item records. | Test |
| FR-833-AC-5 | A request with a missing item `claim`, a `simulation` item or caller-supplied `candidates`, `extent` or `request_index` refuses the whole request `invalid-request`, exit `20`, naming the offending item/member. | Test |
| FR-833-AC-6 | An item naming an unknown backend settles `invalid_capability`/`unknown-backend`, exit `20`, with its requested kind, backend and checked claim locus. | Test |
| FR-833-AC-7 | An item naming a registered backend that advertises no matching capability settles `unsupported_projection`/`unsupported-requested-capability`, exit `21`, with its kind, backend and checked claim locus, and sends no work to that backend. | Test |
| FR-833-AC-8 | Two matching candidates and no named backend settle the item `invalid_capability`/`ambiguous-backend`, exit `20`, identically under reversed registration order. | Test |
| FR-833-AC-9 | A request with a supported item and an unknown-backend sibling preserves the supported item's standalone terminal, has one accounting record per item in request order and exits `20`. | Test |
| FR-833-AC-10 | A process-backend item over FR-300-AC-6's non-emittable statistical package settles `unsupported`, exit `21`, and writes no frame; the corresponding in-process statistical item returns `measured`, never `proved`. | Test |
| FR-833-AC-11 | A replay-confirmed counterexample retains its FR-331 typed counterexample, replay target and claim locus and settles `refuted`, exit `10`. | Test |
| FR-833-AC-12 | A request stopped by its deadline or a charged limit leaves each open admitted item `incomplete` with the actual typed cause, exit `22`. | Test |
| FR-833-AC-13 | A request over a lock selecting `filament.assurance.certified/v1`, with `require_certified` absent, turns an uncertified proof into `inconclusive`/`proof-not-certified`, exit `22`. | Test |
| FR-833-AC-14 | Explicit `require_certified: false` admits that uncertified proof; `--require-certified` changes that request's outcome to the same bytes as explicit `true`, exit `22`. | Test |
| FR-833-AC-15 | A non-boolean `require_certified` refuses the whole request `invalid-request`, exit `20`, before dispatch. | Test |
| FR-833-AC-16 | `--provider-config` registers only the named plugins and `--provider-limit deadline_ms=250` gives every dispatched provider request that deadline under the one run-wide limit set. | Test |
| FR-833-AC-17 | A malformed provider configuration starts no provider and refuses exit `20` with empty stdout under FR-561. | Test |
| FR-833-AC-18 | A result with item exits `{10,22}` exits `22`; one with `{20,21}` exits `20`, including when the higher-severity item is `required: false`. | Test |
| FR-833-AC-19 | A source checking failure returns its typed preflight failure and no item settlements; a missing handoff identity file returns FR-520's `invalid_package`/`missing-file`, exit `20`, naming that file. | Test |
| FR-833-AC-20 | Each successful or refused output validates against the published `filament-outcome/1` schema's `prove` branch and equals its RFC 8785 re-encoding. | Test |
| FR-833-AC-21 | An unknown outer/request member, absent or non-object `request`, or non-`native-prove/1` format refuses before dispatch with the input-admission code and exit `20` specified above. | Test |
| FR-833-AC-22 | Placing provider configuration or transport-limit members inside the prove request refuses `invalid-request`, exit `20`, without dispatch. | Test |
| FR-833-AC-23 | With a request stored outside the current working directory, both Verus paths resolve relative to that request and select its library target and verifier. The original strings remain in the request echo. A workspace-only manifest or selected package without a unique library target refuses `invalid-option-value` for `crate` before launch. | Test |
| FR-833-AC-24 | An unknown option for the selected Verus or Kani backend, absent `crate`, absent `toolchain` and explicitly empty `toolchain` each settle the item with the specified code, cause and option or input-path payload, exit `20`, and preserve sibling results. An omitted options map names `crate`. | Test |
| FR-833-AC-25 | An unnamed linked implementation item follows FR-290's selection order. When both methods qualify for the same finite obligation within Kani's measured envelope, including finite induction, the item selects Kani. A Verus-only inductive item selects eligible Verus. Options alone never select Verus. Explicit Kani on a Verus-only obligation yields the required-backend diagnostic before dispatch. | Test |
| FR-833-AC-26 | Kani and Verus admit one item `options` map with required `crate` and `toolchain`; Kani alone admits `steps` for monitored searches and optional `unwind`, and both admit optional `memory_bytes` and `wall_clock_ms`. Numeric values use canonical `U64String`; request-relative path resolution and authored path echo are preserved. Unknown, missing and malformed options settle only the affected item with the specified member path, preserving siblings. | Test |
| FR-833-AC-27 | Given a Kani or Verus item with both limits omitted, or with valid requested limits above `16000000000` bytes and `300000` ms, and no lower enclosing limit, the runner applies those product ceilings to the whole proof, including retained proof data and all descendants. Given a lower item limit or remaining enclosing allowance, the runner applies the lower value. A requested memory value above `17179869184` bytes still refuses as `invalid-option-value`. If the host cannot enforce the effective memory ceiling, the runner returns its typed refusal before any proof tool starts. | Test |
| FR-833-AC-28 | Applicable item resource ceilings and request/provider deadlines are enforced concurrently; the first reached stop ends the affected item or run and is mapped to FR-331's existing closed settlement: Kani `ResourceExhausted` is `incomplete`/`limit-reached{limit, value, setting}` with `kani.<limit>`; Verus reaching the product-fixed solver resource limit is `incomplete`/`limit-reached{limit: solver_rlimit, value: <fixed decimal string>, setting: product.verus.solver_rlimit}`; Verus memory exhaustion uses `verus.memory_bytes`; Verus's own wall-clock stop is `incomplete`/`timed-out` governed by `verus.wall_clock_ms`; and caller deadlines are `incomplete`/`cancelled{source: deadline}`. A backend's own `TimedOut` is `incomplete`/`timed-out`, distinct from the caller deadline. A request cannot raise a `product.*` setting. An earlier request or provider deadline stops the run before the item wall-clock default can lengthen it. The FR-833 behavior adds no result-wire variant. | Test |
| FR-833-AC-29 | Kani `unwind` accepts canonical `U64String` values from 1 through 1024; Verus refuses that option. When absent, no explicit bound is passed and the selected Kani toolchain's `--default-unwind` default is authoritative: loop-free code uses its effective no-loop bound, while looping code retains Kani's default loop-unwinding behavior. Supplying a bound too small for the proof settles `inconclusive` with an unwinding-failure cause naming `unwind`, never `proved` or `refuted`. | Test |
| FR-833-AC-30 | An unavailable explicitly selected Kani or Verus toolchain follows FR-290's tool-probe and FR-350's warning rules; supplying options does not add either backend to the candidate set unless the item selects that backend under FR-290. | Test |
| FR-833-AC-31 | For an item naming a selected backend whose manifest publishes `crate`, `toolchain` and `memory_bytes`, options `{"crate":"","memory_bytes":"0"}` with no `toolchain` settle only the item as `missing-member` for `toolchain`; with all required members present, the same malformed values settle `invalid-option-value` for `crate` (the first malformed option in table order). An unpublished option still takes FR-779's earlier `unknown-option` precedence. | Test |
| FR-833-AC-32 | Given two separate requests with otherwise identical linked Kani or Verus work, the producer never settles the second request by reusing a result from the first. Each request is admitted and settled independently; a stop before execution keeps its existing typed outcome and has no execution result. No result cache key or digest participates. | Test |
| FR-833-AC-33 | `native-prove/1` admits `state_constraint` only as the exact `{node, occurrence}` selector on a linked-Kani `operation-contract` invariant item for a bounded proof about bound code. A malformed selector shape refuses the whole request `invalid-request`, exit `20`, naming its member path; a well-formed but ineligible selection declines only that item with `invalid_runtime_input`/`invalid-value` and FR-520's native diagnostic. The selected constraint affects preservation, not the independent initial-state obligation. Absence adds no constraint, and distinct selections affect Kani obligation identity only; the provider request remains identity-free on the linked in-process route. | Test (TC-218; TC-431) |
| FR-833-AC-34 | The public linked Kani deposit request produces the two original indexed items. Correct code proves both with bounded-proof and uncertified. Forgot-deposit proves the precondition and refutes the postcondition with an actual replay, exit 10. A missing Rust method retains the precondition proof and settles only the postcondition by the `invalid-request` disposition with a located missing name, no postcondition generation or launch, and exit 20. An unsupported operand refuses before generation, exit 21. | Test |
| FR-833-AC-35 | Admit the five ADR-005 §11 requests, retaining both deposit indices, explicit Verus, distinct relation lanes, three monitored steps and the complete simulation set. Reject a zero step count or its use on an exact frame. Missing required depth gives requires-bound. | Test |

## Dependencies

FR-520 owns the reused document members, result items and aggregate; FR-290
and FR-331 own negotiation, terminal settlement, source loci, replay and
certification. FR-300 owns the prove stages, FR-301 the CLI and exit ranking,
and FR-561/FR-777 provider configuration and limits. Schema and producer
implementation remain obligations of their owning repositories.
