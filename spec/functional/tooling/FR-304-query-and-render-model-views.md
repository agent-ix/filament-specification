---
id: FR-304
title: "Query and render deterministic model views"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-150
    type: references
  - target: ix://agent-ix/filament-specification/AD-004
    type: references
---

# FR-304: Query and render deterministic model views

## Description

When a user requests model metadata or a rendered view, the tool SHALL evaluate
the typed query against the exact checked package and report every omitted or
unrepresentable semantic fact.

## Inputs

Checked package, typed view subject/query, renderer profile and limits.

## Outputs

Canonical metadata or deterministic rendered artifact plus source/provenance and
loss records.

## Behavior

View subjects use qualified declaration/runtime identities. Canonical ordering
is defined for set-valued metadata. Rendering cannot become a clause authority,
infer missing model relationships or claim equivalence from visual inclusion.

## View contract

A query declares its source artifact, identity root, traversal relation, filter,
projection and finite result bound. Results preserve qualified identities and
canonical semantic ordering. A renderer consumes only that typed result and a
versioned style profile, producing an artifact plus an identity-to-region map.
Truncation is marked incomplete with the omitted frontier; visual adjacency,
layout or labels never create a semantic relationship.


## View request

Rendering is the `render` operation of `fsl-inspect` (filament-spec-language FR-298), which owns the output forms, the `render.output_bytes` limit and the unsupported-form refusal; this section adds only the request that selects a view. It defines no renderer other than those forms.

A request is a JCS-encoded `view-request/1` document with:

- `format`, exactly `view-request/1`;
- `package`, the checked package the query is evaluated against;
- `view`, one of `package`, `node`, `outcome`, `counterexample`, `trace` or `state-graph`, the closed view kinds of FR-298;
- `subject`, the checked package ID for a `package` view, or the canonical text of a checked `NodeKey` for `node` and the other node-rooted views. A package ID need not occur among the package's exports. A node subject is exposed as `exports[].key`; it is not a wire `NodeId` or a printed display name;
- `traversal`, `filter` and `projection`, each `null` for the view's default in V1;
- `bound`, a positive integer, the finite result bound;
- `renderer`, `{"form": F, "profile": P}` with `F` one of `json`, `text` or `dot` and `P` the `format` identity the view serializes under (its versioned profile).

The result has `format` `view-result/1`, `complete` (boolean), `rendered` (the bytes, as FR-298 returns them), `regions` (the identity-to-region map) and `omitted` (the omitted frontier: the identities not returned, empty when `complete` is true). A query that reaches `bound` returns `complete` false with its frontier; it never returns `complete` true with fewer facts than the traversal reaches.

The supported request surface is the public `query_view` library operation.
An implementation is not required to provide a command-line verb for model
views. In AC-5, “exit 20” identifies the refusal category; when a command
reports that refusal, it uses exit code 20. A library operation reports the
refusal as a typed result and has no process exit status.

For a `package` view, `subject` equals the checked package ID named by
`package`; this subject is not resolved through the package's exports. For
every other view, `subject` resolves to a checked `NodeKey` in the package's
semantic graph, using its canonical text as exposed by `exports[].key`. A
package ID is not a node subject, and a node key is not a package ID.

For V1, the closed selector sets for `traversal`, `filter` and `projection`
are empty, so only `null` is admitted. A non-null selector is refused as
`invalid-request` with the offending member's pointer.

The `outcome`, `counterexample`, `trace` and `state-graph` views require their
corresponding typed result input. A request selecting one of these views
without that typed input is refused as `inspection_refused` /
`incompatible-selection`.

The following form and malformed-request refusals return category refusal and
no rendered bytes. A `form` the known `view` has no rendering in (`dot` for a
view other than `trace` and `state-graph`) is FR-298's `invalid_render_context`
/ `unsupported-render-form` with payload `view` and `form`; that cause never
carries an unknown view kind. A `view` outside the six kinds, a package-view
`subject` that differs from its checked package ID, a node-rooted view's
`subject` that names no checked `NodeKey` of the package, or a `bound` that is
not a positive integer is a malformed request: code `invalid_view_request` with cause
`unknown-view-kind`, `unknown-view-subject` or `invalid-bound` and `member` the
pointer of the offending member (FR-271, FR-272). Each malformed-request
refusal uses category refusal, exit code 20 when reported by a command, and no
rendered bytes.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-304-AC-1 | Equal package/query/renderer inputs produce byte-identical output and loss records. | Test (TC-224) |
| FR-304-AC-2 | Every displayed/omitted fact maps to its exact semantic/source identity. | Test (TC-224) |
| FR-304-AC-3 | Unknown subject, unsupported view meaning or exhausted rendering refuses/incompletes without a misleading partial-equivalence claim. | Test (TC-224) |
| FR-304-AC-4 | A `view-request/1` document is admitted only with `format`, a package, a view kind of the closed set, a positive `bound`, `null` selectors, and a renderer form of `json`, `text` or `dot` with the view's profile; for `package`, a checked package ID is accepted as `subject` even when it differs from every `exports[].key`; for `node` and other node-rooted views, a checked `NodeKey` canonical text exposed in `exports[].key` is accepted. Its `view-result/1` carries `complete`, `rendered`, `regions` and `omitted`. A wire `NodeId` or printed display name is not accepted as a node subject. | Test (TC-224) |
| FR-304-AC-5 | A package subject that differs from the checked package ID is refused as `invalid_view_request` / `unknown-view-subject` at `/subject`; an unknown node subject is refused with the same cause and pointer, while a valid checked node key is admitted. A `form` the known view has no rendering in is refused `invalid_render_context` / `unsupported-render-form`; an unknown view kind or a non-positive `bound` is refused `invalid_view_request` with its listed cause and offending member pointer; a non-null V1 selector is refused `invalid-request` with that member's pointer. Each refusal has category refusal, exit code 20 when reported by a command, and no rendered bytes. | Test (TC-224) |
| FR-304-AC-6 | A query whose traversal reaches more identities than `bound` returns `complete` false with the omitted frontier listing each identity not returned, and never `complete` true. | Test (TC-224) |
| FR-304-AC-7 | A well-formed request selecting `outcome`, `counterexample`, `trace` or `state-graph` without that view's typed result input is refused as `inspection_refused` / `incompatible-selection` and returns no rendered bytes. | Test (TC-224) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
