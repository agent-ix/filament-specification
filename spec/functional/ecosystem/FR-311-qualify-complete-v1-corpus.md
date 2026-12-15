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

Every capability with a primary row SHALL have at least one authored corpus vector
of class `positive` and one of class `refusal`; the other classes are required
only where applicable. A required class counts as present when the corpus
authors a vector of that class for the capability, whether or not the selected
subjects execute it; an authored vector that is not executed is an `unexecuted`
gap under the rule above, not a missing class. When the corpus authors no vector
of a required class for a capability with a primary row, the capability reports
a gap with code `missing-required-vector` naming the class and the capability,
separately from vector results, and does not settle `passed`. A capability with a
primary row and no vectors reports this gap for both classes. A capability with
no primary row is outside this rule.

### Incremental monitor vectors

For a selected `runtime`/`monitor` vector the runner SHALL use exactly three
listed files, one of each kind below.

| Kind | Contents |
| --- | --- |
| `source` | The program named by the request. |
| `input` | A `native-monitor/1` request without `request.records`. |
| `bytes` | The monitor's exact JSONL input stream, never an expected-output file. |

The runner SHALL reject a batch records member or a dependency outside this
list before execution. It SHALL execute the selected monitor with the listed
data under the caller's limits and cancellation. This operation leaves
monitor-only applicability and `runtime`/`run` batch handling unchanged.

The expected disposition SHALL be `value`. Its value SHALL contain exactly
`exit_code`, the integer exit code for this vector (0 through 255), and
`jsonl`, the UTF-8 output string. The stream consists of zero or more canonical
`filament.monitor-event/1` documents in emission order followed by one canonical
`filament.monitor-summary/1` document. Each document occupies one line terminated
by LF, including the summary. The runner SHALL compare the exit code and every
UTF-8 byte of this string. A record-local refusal can occur with exit code 0.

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
| FR-311-AC-5 | When the corpus authors no `positive` or no `refusal` vector for a capability with a primary row, that capability reports a gap with code `missing-required-vector` naming the class and the capability; a capability with a primary row and no vectors reports the gap for both classes. An authored vector that no selected subject executes is not a missing class. | Test (TC-231) |
| FR-311-AC-6 | A capability reporting a `missing-required-vector` gap does not settle `passed`: it settles `incomplete`, or keeps a worse outcome or `uncovered`. No new result status or schema member is introduced, the gap is reported apart from the per-class `selected`, `executed` and `unexecuted` counts, and the other vector classes remain required only where applicable. | Test (TC-231) |
| FR-311-AC-7 | The schema admits both V1-RUN-004 stream vectors and rejects a missing, duplicate or extra file role, a non-value disposition, a missing or extra result member, an exit outside the integer range 0 through 255, or a non-string, empty, CR-containing or unterminated stream. The runner rejects a batch records member or an unlisted dependency before execution. | Test (TC-231) |
| FR-311-AC-8 | The positive stream settles Reaches true and Never false at step 3 and exits 10. The refusal stream exits 0 with record index 4 refused, five records, one refusal and two covered positions. A changed exit, missing, additional, reordered or mutated output line, or lost final LF prevents a match. | Test (TC-231) |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
