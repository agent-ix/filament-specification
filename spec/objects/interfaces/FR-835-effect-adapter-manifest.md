---
id: FR-835
title: "Effect adapter manifest"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/interface_011
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-182
    type: references
  - target: ix://agent-ix/filament-specification/FR-329
    type: references
  - target: ix://agent-ix/filament-specification/FR-822
    type: references
  - target: ix://agent-ix/filament-specification/FR-287
    type: references
---

# FR-835: Effect adapter manifest

## Description

When an effect adapter authorizes a typed recommendation under FR-182, the
adapter SHALL read its permitted operations, their authority bounds and their
observers from one admitted, immutable EffectAdapterManifest document below.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| contract_version | String | 1..1 |  |
| adapter | String | 1..1 |  |
| operations | JsonObject | 1..* |  |

## Field sources

- `contract_version` — exactly `filament.effect-adapter/v1`.
- `adapter` — the nonempty adapter identity.
- `operations` — a nonempty array of closed operation entries (below).

## Operation entries

Each `operations` entry is a closed object:

| Member | Value |
| --- | --- |
| `operation` | the FR-822 recommendation record's `operation`: the qualified name of the protocol operation the entry admits |
| `effect` | the nonempty name of the external effect the adapter requests for that operation |
| `scope` | the exact grant scope text an authority grant must carry |
| `rights` | the nonempty set of rights an authority grant must hold, as an array of distinct texts |
| `approvers` | the nonempty set of trusted approver identities, human or policy, as an array of distinct texts |
| `observer` | the domain observation authority whose recordings may establish this entry's business effect (FR-182, FR-287) |

The manifest carries no transport configuration, no pattern language and no
version other than `contract_version`.

## Identity and validation

The manifest is a canonical JSON document (RFC 8785). Admission refuses with
`ManifestInvalid`, before any authorization, store write or transport call, a
document with:

- a member outside the closed sets above, at the top level or in an entry;
- a missing member;
- a `contract_version` other than `filament.effect-adapter/v1`;
- bytes that are not the canonical encoding of the document;
- an empty `operations`, `rights` or `approvers` array, or an empty text;
- two entries with the same `operation`;
- a repeated text inside one `rights` or `approvers` array.

## Authorization bounds

An admitted manifest bounds every authorization (FR-182). Each refusal below
writes no event and calls no transport:

- a recommendation whose `operation` names no entry: `OperationNotInManifest`;
- an approval whose actor is not in the entry's `approvers`: `UnapprovedActor`;
- a grant whose `scope` differs from the entry's `scope`: `ScopeMismatch`;
- a grant whose rights do not include every right in the entry's `rights`:
  `RightsMissing`.

Extra rights in a grant are admitted. The manifest never grants authority: an
authorization still needs a matching approval and grant (FR-182).

## Transport obligation

A transport bound to an adapter under this manifest SHALL deduplicate
atomically by request identity together with the canonical request
(`effect_request` below). For each request identity it SHALL decide one
outcome, `accepted` or `rejected`, and answer the first call, once that outcome
is decided, with an acknowledgement `{adapter, request, identity, kind, time}`
whose `kind` is that outcome. An `accepted` outcome applies exactly one
effect; a `rejected` outcome applies none.

For a call whose request identity the transport already holds, it compares the
canonical request first, then the state of the outcome:

| Call | Answer |
| --- | --- |
| Different canonical request under the held identity, whether the first outcome is undecided or decided | refused; nothing is applied, and the held request, outcome and acknowledgement are unchanged |
| Byte-identical canonical request, outcome not yet decided (first call in progress, or its application delayed) | `in-flight`; nothing is applied |
| Byte-identical canonical request, outcome decided | the original acknowledgement, byte for byte, `accepted` or `rejected`; nothing further is applied |

The adapter can only resend by the same request identity; only the effect
owner can make one application atomic. A transport that cannot meet this
obligation is not bound to an FR-835 manifest.

## Manifest-scoped receipt spelling

An adapter that produces an FR-329 receipt under this manifest SHALL spell the
nested objects as below. This is an obligation on that producer. It is not an
FR-329 admission rule: FR-329 v1 readers keep its nested objects open, and
receipts of other producers stay valid v1 documents.

The transport's acknowledgement is an input with two kinds, `accepted` and
`rejected`. This producer emits a receipt only from an `accepted`
acknowledgement; a `rejected` one yields FR-182's `DeliveryRejected` outcome
and no receipt.

| FR-329 member | Spelling under an FR-835 manifest |
| --- | --- |
| `decision` | exactly the FR-822 recommendation record the approval names |
| `authority_grant` | `{actor, action, subject, scope, rights, issued, expiry, approval}`; `action` equals the entry's `effect`, `subject` the record's `receiver`, and `approval` is `{actor, decided, occurrence}` from the FR-182 approval |
| `idempotency_key` | the FR-182 key: the RFC 8785 text of `[adapter, occurrence, effect]` |
| `effect_request` | `{adapter, operation, arguments, identity}`; `operation` is the entry's `effect`, `arguments` is byte-identical to the record's `arguments`, and `identity` equals `idempotency_key` |
| `transport_receipt` | the admitted `accepted` acknowledgement `{adapter, request, identity, kind, time}`; `request` equals `effect_request.identity`, `adapter` the manifest's `adapter`, `kind` is `accepted`, and `identity` is the nonempty acknowledgement identity |
| `lineage` | `{retries, duplicates, supersessions, refusals}`, each an array built from the adapter's recorded events |
| `effect_observation` | present only when an attributed observation from the entry's `observer` was admitted (FR-182) |

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-835-AC-1 | A canonical manifest with every member well formed is admitted. Each of an unknown member (top level or entry), a missing member, a `contract_version` other than `filament.effect-adapter/v1`, non-canonical bytes, an empty `operations`, `rights` or `approvers` array, a repeated text inside one `rights` or `approvers` array, and two entries with the same `operation` refuses `ManifestInvalid` with no authorization, no store write and no transport call. | Test |
| FR-835-AC-2 | Under an admitted manifest, a recommendation whose operation is not listed refuses `OperationNotInManifest`, an approval actor not in the entry's `approvers` refuses `UnapprovedActor`, a grant scope that differs refuses `ScopeMismatch`, and a grant missing one of the entry's rights refuses `RightsMissing`; each writes no event and calls no transport, and a grant holding every listed right plus extra rights is admitted. | Test |
| FR-835-AC-3 | A transport bound to the manifest that accepts a request identity applies exactly one effect for it however often the byte-identical canonical request is repeated, and answers every repeat after the outcome is decided with the original `accepted` acknowledgement, byte for byte; a transport that rejects a request identity applies zero effects and answers every byte-identical repeat with the original `rejected` acknowledgement, byte for byte, still applying zero. | Test |
| FR-835-AC-4 | While the first call for a request identity is undecided (in progress, or its application delayed), a repeat of the same canonical request is answered `in-flight` and applies nothing; after the outcome is decided as `accepted`, the next repeat returns the original acknowledgement and the applied count stays one. | Test |
| FR-835-AC-5 | A call that carries a different canonical request under a request identity the transport already holds is refused and applies nothing, both while the first call's outcome is undecided (it is not answered `in-flight`) and after that outcome is decided; the held request, its acknowledgement and the applied count are unchanged. | Test |
| FR-835-AC-6 | A receipt produced under the manifest spells `authority_grant`, `effect_request`, `transport_receipt` and `lineage` as in the manifest-scoped receipt spelling, with `effect_request.identity` equal to `idempotency_key`, `transport_receipt.request` equal to it and `transport_receipt.kind` equal to `accepted`; a `rejected` acknowledgement produces no receipt. FR-329 v1 admission of the receipt is unchanged and keeps nested objects open. | Test |

## Dependencies

- [interface_011](./interface_011-effect-decision-receipt.md) owns the
  `authorize` and `reconcile` operations that read this manifest.
- [FR-182](../../functional/workflow/FR-182-drive-authorized-effects.md) owns
  the approval, the key and the authorization behaviour.
- [FR-329](./FR-329-effect-decision-receipt.md) owns the receipt envelope.
- [FR-822](../../functional/protocol/FR-822-declare-observe-only-protocol-boundaries-and-typed-recommendations.md)
  owns the recommendation record.
