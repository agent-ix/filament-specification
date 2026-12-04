---
id: FR-311
title: "Qualify the complete V1 capability corpus"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-011
    type: references
  - target: ix://agent-ix/filament-specification/FR-020
    type: references
  - target: ix://agent-ix/filament-specification/FR-336
    type: references
  - target: ix://agent-ix/filament-specification/FR-660
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-351
    type: references
---

# FR-311: Qualify the complete V1 capability corpus

## Description

When evaluating complete-V1 conformance, the qualification runner SHALL execute
positive, boundary and refusal vectors for every atomic inventory capability.

## Inputs

Independent conformance corpus, qualification profile and selected
producer/runtime/backend/tool subjects.

## Outputs

Per-capability results, a coverage report, a scoped qualification
disposition and an explicit full-inventory completeness assessment.

## Behavior

Qualification profiles distinguish language, runtime, monitor, analyzer/backend,
tool and consuming-system claims. Every inventory ID appears exactly once as a
primary row and may have multiple vectors, separately for grammar, semantic
kernel, runtime/monitor, analysis, backend, tooling and consuming integration
where applicable. Each vector result is `passed`, `failed`, `unsupported` or
`unexecuted`. A missing, unsupported, failed or unexecuted vector remains a gap
in the scope that contains it. A scope claims complete success only when every
required vector in it passed.

### Scope and full-inventory completeness

The published inventory view of
[FR-660](FR-660-version-the-wire-the-published-files-and-the-consumer-facades.md)
contains capability identity and Required/Integrity class only. Consumer and
semantic-profile applicability remain the corpus primary row's declarations
under [FR-336](../../objects/interfaces/FR-336-conformance-corpus.md).

When resolving a consumer's execution scope, the runner SHALL retain that
consumer's declared/profile resolution rules. FSL's owner remains
[FR-351](ix://agent-ix/filament-spec-language/FR-351).
Inventory membership or class does not grant applicability. The
runner SHALL NOT assign default FSL applicability, synthesize a profile, or
change resolved execution scope to conceal absent metadata.

When reporting complete-V1 inventory coverage, the runner SHALL account for
every authoritative inventory ID independently of its resolved execution scope.
An absent primary row is a full-inventory gap naming the ID and missing primary
metadata. A primary row without valid consumer/profile applicability is a
full-inventory gap naming the ID and missing or invalid applicability. Neither
absence means out-of-scope, covered or qualified. Corpus schema violations still
refuse preflight; the accompanying completeness assessment names these gaps
without admitting the malformed corpus or executing its vectors.

When reporting a narrower caller-scoped qualification, the runner SHALL state
that resolved scope separately from the full-inventory assessment and retain
every full-inventory metadata gap. A successful narrow scope cannot establish
complete-V1 inventory qualification. A capability with declared monitor-only
or out-of-profile applicability retains the consumer's existing scope behavior;
its applicability is not missing merely because it excludes that consumer.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-311-AC-1 | The corpus maps every inventory ID exactly once and includes positive, boundary and refusal behavior where applicable. | Test (TC-231) |
| FR-311-AC-2 | A missing/unexecuted/unsupported vector prevents only its containing qualification scope from claiming complete success. | Test (TC-231) |
| FR-311-AC-3 | Given an inventory ID absent from `coverage.primary`, the full-inventory assessment names that ID as a missing-primary gap; deleting a declared row's required applicability instead gives a preflight refusal and names that ID's applicability gap. Neither is inferred out-of-scope or qualified. A passing explicitly selected declared capability does not remove either gap or yield a complete-inventory qualification claim. | Test |
| FR-311-AC-4 | For declared language, monitor-only and out-of-catalog-profile capabilities, FSL retains its FR-351 default and explicit-selection behavior. Adding another inventory ID with no primary row changes the full-inventory gap assessment but does not add FSL applicability, expand resolved execution scope or execute that ID. The scoped claim states its selected scope and the full-inventory gap remains visible. | Test |
| FR-311-AC-5 | Every `coverage.primary` capability requires a `positive` and a `refusal` vector. When a capability has no vector of a required class, qualification settles that class `unexecuted` with gap code `missing-required-vector` naming the class and capability, so the capability does not settle `passed` through its other vectors; no new status or schema member is introduced. Other classes remain required only where applicable. | Test (TC-231) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
