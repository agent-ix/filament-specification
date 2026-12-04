---
id: FR-310
title: "Link every semantic subject to assurance obligations"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-011
    type: references
---

# FR-310: Link every semantic subject to assurance obligations

## Description

When recording verification evidence, the producer SHALL link the exact semantic
subject independently to its requirements, assumptions, methods, provider runs
and evidence artifacts.

## Inputs

Semantic subject identity, requirement/assumption/method identities, result and
artifact references.

## Outputs

Typed traceability graph or identity/kind/cycle refusal.

## Behavior

No source, package, clause, method, run, artifact or evidence identity substitutes
for another. Links name their relation and scope. One item may address multiple
obligations but each discharge is explicit. Circular evidence claims cannot
establish themselves.

## Evidence graph contract

Graph nodes use typed identities for source document, package, model/binding,
clause, semantic subject, implementation, method/provider, run, artifact,
evidence and decision. Edges use the closed relations `derived-from`,
`evaluates`, `implements`, `generated-by`, `replays`, `supports`, `contradicts`
and `decides`, each with scope and provenance. A discharge path must begin at
the exact requirement/claim, reach independently produced evidence and end at
an attributed decision; cycles without an independent evidence node confer no
support.


## Attachment wire

The producer attaches evidence by reading one JCS-encoded `evidence-attachment/1` document and returning one `evidence-attachment-result/1` document or a refusal. This section is the representational contract of the Evidence graph contract above; it adds no relation. It adds two node kinds the Evidence graph contract uses without naming: `claim` (the requirement or claim a discharge path begins at) and `assumption` (the assumptions an obligation is linked to in Inputs).

An identity is the pair `{"kind": K, "name": N}` where `K` is one of `source-document`, `package`, `model-binding`, `clause`, `claim`, `assumption`, `semantic-subject`, `implementation`, `method-provider`, `run`, `artifact`, `evidence` or `decision` and `N` is a nonempty string. Two identities are equal only when both members are equal; the same name under two kinds is two identities.

The document has `format` (exactly `evidence-attachment/1`), `nodes` (identities, each at most once) and `edges`. An edge has `relation` (one of the closed relations), `from` and `to` (identities), `scope` and `provenance` (nonempty strings). A relation admits only these endpoint kinds, and no other pairing is valid:

| Relation | `from` kind | `to` kind |
| --- | --- | --- |
| `derived-from` | `claim`, `evidence`, `package` | `assumption`, `claim`, `clause`, `source-document`, `artifact`, `evidence` |
| `evaluates` | `run` | `semantic-subject` |
| `implements` | `implementation` | `clause`, `claim` |
| `generated-by` | `run` | `method-provider` |
| `generated-by` | `artifact`, `evidence` | `run` |
| `replays` | `run` | `run` |
| `supports`, `contradicts` | `evidence` | `claim` |
| `decides` | `decision` | `claim` |

An evidence node is independent for a claim when it has a `generated-by` edge to a `run` and no path of `derived-from` edges leads from it to that claim. A claim is `discharged` when an independent evidence node `supports` it and a `decision` node `decides` it; otherwise it is `unresolved` with reason `no-independent-evidence` (no independent evidence node supports it) or `no-decision`, checked in that order.

The result has `format` `evidence-attachment-result/1` and `claims`, one entry per `claim` node ordered by name. A discharged entry has `claim`, `decision`, `evidence` (the independent supporting identities ordered by name) and `state` `discharged`. An unresolved entry has `claim`, `reason` and `state` `unresolved`.

A refusal has code `invalid_evidence_attachment`, `details.member` (the JSON Pointer of the offending member) and one cause: `unknown-identity` when an edge endpoint equals no node, `kind-mismatch` when the endpoint kinds are not an admitted pairing of the table, `duplicate-identity` when a node is repeated, or `unsupported-relation` when `relation` is not one of the closed relations. The first violation in document order is reported.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-310-AC-1 | Every subsystem result traces to exact requirement, assumptions, method/provider and semantic subject. | Test (TC-230) |
| FR-310-AC-2 | Cross-kind identity substitution refuses evidence attachment. | Test (TC-230) |
| FR-310-AC-3 | Unsupported circular discharge remains unresolved and visible. | Test (TC-230) |
| FR-310-AC-4 | An `evidence-attachment/1` document is admitted only with `format`, identities of the closed kinds and edges of the closed relations carrying `scope` and `provenance`; its `evidence-attachment-result/1` lists every `claim` node as `discharged` (with its decision and independent evidence) or `unresolved` with reason `no-independent-evidence` or `no-decision`. | Test (TC-230) |
| FR-310-AC-5 | An edge whose endpoint kinds are not an admitted pairing of the relation table (for example an `evaluates` edge whose `to` is a `run`) is refused `invalid_evidence_attachment` / `kind-mismatch` with `details.member` the offending endpoint pointer; an unknown relation is `unsupported-relation`. | Test (TC-230) |
| FR-310-AC-6 | An edge endpoint equal to no node is refused `unknown-identity`, a repeated node `duplicate-identity`, and the first violation in document order is the one reported. | Test (TC-230) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
