---
id: FR-312
title: "Preserve canonical counterexample lineage"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-197
    type: references
  - target: ix://agent-ix/filament-specification/AD-011
    type: references
---

# FR-312: Preserve canonical counterexample lineage

## Description

When a method emits or reduces a counterexample, the evidence boundary SHALL retain its typed canonical inputs, semantic/run identity, derivation, reduction and native replay lineage.

## Inputs

Original and minimized counterexamples, method/provider run, package/domain and
replay results.

## Outputs

Immutable lineage graph and canonical artifacts, or typed validation/refusal.

## Behavior

Each revision links to its predecessor and transformation. A minimized example
must remain domain-valid and reproduce the same scoped failure. Different
methods may relate equivalent examples without merging identities. Redaction or
loss is explicit and prevents claims requiring removed replay material.

## Revision and equivalence contract

Each counterexample revision has a revision identity, a parent revision identity,
transformation identity/options and replay result. A transformation may shrink,
normalize, translate or redact; it cannot overwrite its input. Two examples are
equivalent only relative to a named claim when both are domain-valid and replay
to the same scoped failure under an explicit value/execution correspondence.
Redaction lists removed fields and affected claims; if replay-required material
is removed, the revision is retained as non-replayable evidence rather than a
counterexample substitute.


## Lineage wire

The evidence boundary reads one JCS-encoded `counterexample-lineage/1` document and returns one `counterexample-lineage-result/1` document or a refusal. This section is the representational contract of the Revision and equivalence contract above; it adds one transformation kind, `replay`, which records a native replay of the parent's values as a revision (the "replayed" counterexample of FR-312-AC-1), and one revision member, `run`, which names the method/provider run identity the Inputs require.

The document has `format` (exactly `counterexample-lineage/1`), `claim` (a nonempty string naming the claim the failure is scoped to) and `revisions`, an ordered array. A revision has:

- `id`, a nonempty string unique in the document;
- `parent`, the `id` of an earlier revision, or `null` for the single original revision, which is first;
- `run`, a nonempty string naming the method/provider run that produced the revision;
- `transformation`, `null` for the original, otherwise `{"identity": T, "options": O}` with `T` one of `shrink`, `normalize`, `translate`, `redact` or `replay` and `O` an object;
- `assignments`, an array of `{"name": N, "value": V}` in the parameter order of the replayed function, where `V` is the canonical decimal text of an integer value or the text of a text value, and absent when a `redact` removed it;
- `domain_valid`, a boolean;
- `failure`, the nonempty string naming the scoped failure the revision replays to;
- `redacted`, an array of the field names a `redact` removed, empty when nothing was removed.

The result has `format` `counterexample-lineage-result/1`, `claim`, `revisions` (the `id` values in document order), `limitations` (one `{"claims": [...], "fields": [...], "revision": id}` entry per revision with a nonempty `redacted`, in document order; `claims` is the single document `claim`, the only claim a document scopes) and `replay_qualified`, which is `true` exactly when `limitations` is empty.

A refusal has code `invalid_counterexample_lineage`, `details.member` (the JSON Pointer of the offending member) and one cause: `unknown-parent` when a `parent` is not an earlier revision `id` (or a revision other than the first has a null parent), `domain-invalid` when a revision with a transformation other than `redact` has `domain_valid` false, or `verdict-changed` when a revision's `failure` differs from its parent's. The first violation in document order is reported. A `redact` revision keeps its parent's `failure`; it is retained with its limitation, never refused for the removed fields.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-312-AC-1 | Original, shrunk and replayed counterexamples retain ordered immutable lineage and exact typed values. | Test (TC-232) |
| FR-312-AC-2 | A minimization that changes domain validity or verdict is rejected as lineage failure. | Test (TC-232) |
| FR-312-AC-3 | Redacted/lost replay fields remain visible limitations and cannot satisfy replay qualification. | Test (TC-232) |
| FR-312-AC-4 | A `counterexample-lineage/1` document is admitted only with a first original revision (null parent, null transformation) and later revisions each naming an earlier parent and a transformation of the closed set; its result lists the revision ids in order with `replay_qualified` and `limitations`. | Test (TC-232) |
| FR-312-AC-5 | A non-redact revision with `domain_valid` false is refused `invalid_counterexample_lineage` / `domain-invalid`, a revision whose `failure` differs from its parent's `verdict-changed`, and an unresolved parent `unknown-parent`, each with `details.member` the offending member pointer. | Test (TC-232) |
| FR-312-AC-6 | A `redact` revision is retained: the result lists its removed fields as a limitation and `replay_qualified` is `false`; the revision is not refused. | Test (TC-232) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
