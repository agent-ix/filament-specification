---
id: FR-737
title: "Protocol execution recording document"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-059
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-035
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-287
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-247
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-288
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-236
    type: depends_on
---
# FR-737: Protocol execution recording document

## Description

A recorded execution of a deployed system, assessed for global conformance
(FR-059), SHALL be supplied as one `filament.protocol-recording/1` document.
A conformance evaluator SHALL read the document as below and SHALL refuse a
document that breaks a rule with `invalid_runtime_input`, naming the JSON
Pointer of the first offending member.

## Members

| Member | Value |
| --- | --- |
| `format` | the text `filament.protocol-recording/1` |
| `protocol` | the FR-288 qualified definition key of the protocol |
| `execution_instance` | required for an origin-activated protocol: the selected FR-287 workflow key `{authority, kind: "workflow-instance", identity: [byte, ...]}`; equal to the native recording item's selected binding |
| `observations` | an array, each entry one observation (below) |
| `local_order` | per role, the array of observation indices in the order that role performed or observed them |
| `correlations` | an array of `{send, receive}` pairs of observation indices, each pairing a receive with the send of the message it received |
| `closure` | an FR-247 complete-global-conformance closure record, with its state and premise identities |
| `identity` | optional: the recording's own document identity `{authority, identity}`, the spelling a state snapshot uses; an analyze request may state it instead (FR-821). It is not part of any closure-premise identity |

An observation is a closed object:

| Member | Value |
| --- | --- |
| `kind` | one of `send`, `receive`, `attempt`, `effect`, `event`, `commit`, `compensation-attempt`, `recovery`, `activate`, `spawn`, `retire`, `finish` |
| `node` | the qualified name of the protocol node it occurs at |
| `role` | the role name |
| `instance` | the optional typed FR-287 workflow-instance carrier, never a string; when omitted on origin it binds to the admitted `execution_instance` |
| `role_instance` | for an observation by a replicated role, the member reference `{authority, identity}`; absent for a static role |
| `keys` | the FR-287 runtime references the kind requires: a message key and a delivery key for a send or a receive, an attempt key, a business-effect key, a compensation-attempt key and its registration |
| `record` | the bound record, in the canonical value form of the node's record type |
| `outcome` | for an attempt or compensation attempt, the FR-236 per-attempt label; for recovery, an offered aggregate label that must equal owner evaluation |
| `evidence` | required on `activate` and `recovery`, forbidden on other kinds; the closed evidence objects below |
| `occurrence` | for an effect, its exact occurrence `{path, ordinal}` in the selected protocol instance |
| `clocks` | an optional object mapping clock names to exact rational readings |

## Rules

### Execution binding

The original native recording item supplies its selected `execution_instance`
under [FR-520](../../functional/tooling/FR-520-carry-analyze-requests-and-results-as-documents.md).
The evaluator SHALL admit the recording header against that selection and the
selected checked protocol/package relationship before constructing results.
For origin activation, an annotated observation's instance must equal it.
On-each observations retain their own admitted workflow keys in the same
carrier. Document identity, closure premises and array positions supply no
workflow key. Origin closure premises continue to omit `instance`.

A missing selected binding or required header refuses
`invalid_runtime_input`/`missing-member` at `/execution_instance` in its own
input. A missing/empty identity, wrong authority or wrong kind refuses
`invalid-value` at the child member. Two admitted keys that differ refuse at
`/execution_instance/identity`. Direct library assessment requires the same
original selected binding; a convenience entry without it refuses rather than
generating a key. Empty origin recordings obey these same rules.

### Activation and recovery evidence

`activate.evidence` is exactly `{definition, trigger}`. `definition` resolves
the checked structural compensation-declaration node identity in the selected
package; `trigger` is an index of the actual admitted trigger observation in
this recording. The observation's `keys.registration` identifies the exact
registration derived from that definition and established forward effect.
Its instance must match the admitted workflow binding. The trigger's record,
source type, role/node, visibility, valuation and selected subject must pass
observation binding. The evaluator SHALL evaluate the checked guard and capture
nodes at their original evaluation anchor through the source or package
evaluator, retaining immutable captured values. An index alone supplies no
activation authority; no caller activation Boolean is admitted.

`recovery.evidence` is exactly `{definition, target, achieved, population}`.
`definition` resolves the checked compensation/recovery expression. `target`
and `achieved` are existing `{authority, identity}` references to full original
provisioned state snapshots. `population` uses the existing native
SubjectSelection `{initial_states, universes, proof_bounds}` binding for the
declared scope, membership and completeness premises; it introduces no new
population encoding. Original DocumentProvision, relation types, profiles,
clock binding and completeness authorities must admit these inputs.
The evaluator SHALL evaluate the selected recovery relation over those states
and require the offered `outcome` to equal its FR-236 aggregate fact. Full and
partial recovery remain distinct authored relations. A successful attempt
supplies neither a snapshot nor an aggregate result. A timeout requires
declared admitted progress/clock evidence, never observation-array order.

Registration state retains the full definition, concrete forward-effect and
workflow key. Aggregate state additionally retains the selected relation and
scope/membership/completeness authorities. Source and package use the same
admitted definitions, captures and documents. Missing required evidence refuses
`invalid_runtime_input`/`missing-member` at
`/observations/<i>/evidence/<member>`. An unequal definition, registration,
instance, relation, snapshot, scope or offered outcome refuses `invalid-value`
at the first differing member. Undefined evidence members refuse
`unknown-member`. Structurally valid but unavailable activation or aggregate
authority follows FR-059's explicit incomplete-input publication rule; it
never manufactures a pending label.

### Observation and closure admission

- **Causal order.** The recording's causal order is the transitive closure
  of `local_order` and `correlations`. No timestamp, clock reading, array
  position or key order supplies causal order (FR-226 "Causal order").
- **Absence.** An absent observation is never defaulted. An absent
  `clocks` reading leaves a window undecided, never satisfied.
- **Identity.** One complete key re-observed with equal facts is replay of
  one subject. The same key with different facts is an identity
  contradiction, and the document is refused (FR-058).
- **Identity contradiction diagnostic.** Reusing an attempt, effect,
  compensation-attempt or other required complete observation key with unequal
  binding facts is refused as `invalid_runtime_input` / `invalid-value`. The
  diagnostic names the JSON Pointer of the first unequal member in the later
  observation, not merely its observation index. Compare members in this fixed
  order: `kind`, `node`, `role`, `instance`, `role_instance`, `keys` (keys by
  UTF-8 member name), `record`, `outcome`, `clocks` (keys by UTF-8 member name),
  then `occurrence` (`path` before `ordinal`), then `evidence` (`definition`,
  `trigger`, `target`, `achieved`, `population` in that order). When an object member is present
  on only one observation, the pointer names that member in the later
  observation, even if it is absent there. Escape each JSON Pointer token by
  replacing `~` with `~0` and `/` with `~1`. The refusal never emits an
  obligation or duplicate-effect fact for the contradictory observation.
- **Closure.** Complete global success needs `closure` in state `closed`
  with every required premise (FR-059-AC-5).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-737-AC-1 | A document with each member well formed is read. A missing `protocol`, an observation `kind` outside the list, a `local_order` index with no observation, and a correlation pairing two sends are each refused at their pointer. | Test (TC-1784) |
| FR-737-AC-2 | Reordering `observations` while renumbering `local_order` and `correlations` consistently yields the same causal order, and changing only clock readings changes no causal edge. | Test (TC-1784) |
| FR-737-AC-3 | One message key with two delivery keys reads as two deliveries of one message; one business-effect key repeated with equal facts reads as one effect; the same key with a different record is refused as an identity contradiction. | Test (TC-1784) |
| FR-737-AC-4 | Reusing a business-effect key with an unequal `record` or `occurrence.ordinal` refuses as `invalid_runtime_input`/`invalid-value` at `/observations/<later>/record` or `/observations/<later>/occurrence/ordinal`, respectively. Equal replay is retained once, while a distinct key for the same occurrence remains a duplicate-effect fact under FR-059. | Test |
| FR-737-AC-5 | Two different FR-236 labels for one exact compensation-attempt/admitted-observation pair refuse as an identity contradiction at the later observation's `/outcome`; a single exact label is published with its attempt observation, never substituted for an aggregate recovery result. | Test |
| FR-737-AC-6 | Origin source and package recordings with zero observations, exact closure and equal selected/header opaque workflow keys admit that key unchanged. Missing selected/header keys, empty identity, wrong authority/kind and key substitution with unchanged document identity refuse at the specified member; textual instance annotations refuse. | Test |
| FR-737-AC-7 | A true checked trigger admits exact registration, captures and original anchor; forged trigger indices, wrong definition/registration/instance and capture/anchor substitution refuse before results. A false guard in an open trigger scope does not establish inactivity. Missing or undefined evidence members refuse with their exact cause and pointer. | Test |
| FR-737-AC-8 | Recovery evaluates the declared relation over the original target/achieved snapshots and population authority on both source and package routes. Snapshot/relation/scope/completeness substitution or an offered label unequal to evaluation refuses at its member. A successful attempt alone supplies no recovery fact; unavailable authority remains incomplete-input, and an explicit evaluated pending relation remains distinct from an absent aggregate. | Test |

## Dependencies

- [FR-059](../../functional/protocol/FR-059-assess-finite-global-conformance.md):
  the assessment that reads the recording.
- [FR-035](../../functional/foundation/FR-035-bind-ecosystem-subjects.md),
  [FR-287](../protocol/FR-287-authority-qualified-runtime-subject-reference.md),
  [FR-247](../protocol/FR-247-complete-global-conformance-closure-state.md)
  and [FR-288](../protocol/FR-288-qualified-protocol-definition-identity.md).
