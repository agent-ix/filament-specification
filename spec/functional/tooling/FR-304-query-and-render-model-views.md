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
- `subject`, the qualified identity (a NodeId) the view is rooted at, required for `node` and the identity root of every other query;
- `traversal`, `filter` and `projection`, each a closed name the view kind defines, or `null` for the view's default;
- `bound`, a positive integer, the finite result bound;
- `renderer`, `{"form": F, "profile": P}` with `F` one of `json`, `text` or `dot` and `P` the `format` identity the view serializes under (its versioned profile).

The result has `format` `view-result/1`, `complete` (boolean), `rendered` (the bytes, as FR-298 returns them), `regions` (the identity-to-region map) and `omitted` (the omitted frontier: the identities not returned, empty when `complete` is true). A query that reaches `bound` returns `complete` false with its frontier; it never returns `complete` true with fewer facts than the traversal reaches.

A request is refused, with category refusal and exit 20 and no rendered bytes, in these cases only. A `form` the known `view` has no rendering in (`dot` for a view other than `trace` and `state-graph`) is FR-298's `invalid_render_context` / `unsupported-render-form` with payload `view` and `form`; that cause never carries an unknown view kind. A `view` outside the six kinds, a `subject` that names no node of the package, or a `bound` that is not a positive integer is a malformed request: code `invalid_view_request` with cause `unknown-view-kind`, `unknown-view-subject` or `invalid-bound` and `member` the pointer of the offending member (FR-271, FR-272).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-304-AC-1 | Equal package/query/renderer inputs produce byte-identical output and loss records. | Test (TC-224) |
| FR-304-AC-2 | Every displayed/omitted fact maps to its exact semantic/source identity. | Test (TC-224) |
| FR-304-AC-3 | Unknown subject, unsupported view meaning or exhausted rendering refuses/incompletes without a misleading partial-equivalence claim. | Test (TC-224) |
| FR-304-AC-4 | A `view-request/1` document is admitted only with `format`, a package, a view kind of the closed set, a subject, a positive `bound` and a renderer form of `json`, `text` or `dot` with the view's profile; its `view-result/1` carries `complete`, `rendered`, `regions` and `omitted`. | Test (TC-224) |
| FR-304-AC-5 | A `form` the known view has no rendering in is refused `invalid_render_context` / `unsupported-render-form`; an unknown view kind, a subject that names no node of the package and a non-positive `bound` are refused `invalid_view_request` / `unknown-view-kind`, `unknown-view-subject` and `invalid-bound`; each with category refusal, exit 20 and no rendered bytes. | Test (TC-224) |
| FR-304-AC-6 | A query whose traversal reaches more identities than `bound` returns `complete` false with the omitted frontier listing each identity not returned, and never `complete` true. | Test (TC-224) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
