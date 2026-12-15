---
id: FR-452
title: "Preserve admission across specification revisions"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-202
    type: references
  - target: ix://agent-ix/filament-specification/FR-301
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-340
    type: references
---

# FR-452: Preserve admission across specification revisions

## Description

When a refinement test gate compares a prior and a superseding revision of
one specification over a corpus of cases, the gate SHALL report a
regression for every case the prior revision admits and the superseding
revision refuses, and SHALL never report an unresolved case as holding.

## Inputs

A corpus of revision pairs. Each pair is two complete-V1 source revisions of
one specification, with equal FR-202 document identity, one named `prior`
and the other `superseding` by the corpus, and a set of cases. A
source-provision label, such as a `RawSourceRef` path, locates a revision but
is not its FR-202 document identity. The gate does not read that metadata or
use it to determine the `prior` and `superseding` roles. A case
is one selected clause, Boolean function or operation frame with its input,
run against each revision in one build, against the same domain packages and
libraries.

## Outputs

One case result per case (holds, regression, unresolved, not applicable or
tool failure) and one typed verdict for the run. A command that reports the
verdict uses FR-301's exit code for it; a library operation returns the
verdict as typed data and has no process exit status.

## Behavior

### Pairs

- The direction of a pair is the corpus's `prior` and `superseding` naming.
  The gate reads no order from, and compares nothing about, the revision
  labels.
- A pair whose two revisions differ in FR-202 document identity is a tool
  failure naming the pair; none of its cases runs.

### Run outcomes

Each run of a case against one revision has exactly one outcome, by the
stage that settles it:

When a compile refusal carries multiple causes, classify them in this
precedence: tool failure, typed refusal, incomplete limit, implementation
gap, then profile prohibition. A `runtime_invariant` cause or another
internal/setup fault makes the run a tool failure even when an
implementation-gap cause is also present. A typed refusal cause takes
precedence over an implementation gap, and a caller limit takes precedence
over an implementation gap. Only after those higher-priority classes are
excluded does an implementation-gap cause classify the refusal
`unsupported`; `prohibited` requires every cause to meet its profile
definition below.

- **admitted**: the revision compiles, the selection resolves, the input is
  admitted and the evaluation settles true (for a frame, no violation);
- **absent**: the revision no longer declares the selected clause, function
  or frame;
- **refused**: a typed compile, selection or admission refusal, unless a
  higher-priority tool failure applies; an
  evaluation that settles false; or an evaluation that settles refuted,
  including an undefined evaluation, which settles refuted with cause
  `UndefinedEvaluation{where, cause}`;
- **prohibited**: a compile refusal for which every cause is
  `unsupported_construct` with a profile-caused `declaration-form` or
  `expression-form` cause naming the selected profile;
- **unsupported**: a compile refusal with an implementation-gap cause
  (`unsupported_construct` with cause `not-yet-implemented`, or
  `unsupported_projection`) after tool failure, typed refusal and incomplete
  limit precedence has been applied. A profile-caused prohibition cause may
  accompany the gap, but the refusal is never `prohibited`;
- **incomplete**: a run that reaches a caller-configurable limit, unless a
  higher-priority tool failure or typed refusal applies;
- **tool failure**: the case's setup is broken (a missing input, an internal
  fault).

### Case results

The first matching rule gives the case result:

1. either run is a tool failure: **tool failure**;
2. the prior run is incomplete, at any stage: **unresolved**;
3. the prior run is unsupported, at any stage: **unresolved**;
4. the prior run is refused, prohibited or absent at the compile or
   selection stage: **tool failure**, because the case is malformed;
5. the prior run is admitted, and the superseding run is admitted, or
   absent for a clause or frame: **holds** (a revision that drops a
   constraint admits more);
6. the prior run is admitted, and the superseding run is refused,
   prohibited, or absent for a function: **regression**;
7. the prior run is admitted, and the superseding run is unsupported or
   incomplete: **unresolved**;
8. otherwise (the prior run is refused at admission or evaluation): **not
   applicable**.

An unresolved case is never reported as holding.

### Verdict

- The verdict is the highest-severity case result under FR-301's order, and
  the exit code is FR-301's code for it: tool failure 30, unsupported 21,
  incomplete 22, regression (violation) 10, otherwise 0. Every regression is
  listed whatever the verdict.
- A case result is test evidence over its corpus. The gate records no
  requirement record, requests no capability kind and settles no claim
  (FR-290). It compares outcomes, never package identities or revision
  labels.

filament-spec-language FR-340 to FR-344 implement this gate, including the
classification of each compile and run result into the outcomes above.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-452-AC-1 | A pair whose superseding revision tightens one clause, with one case the prior admits and the superseding refuses, reports exactly that case as a regression, verdict violation, exit 10; the pair's other cases hold. | Test (TC-413) |
| FR-452-AC-2 | A pair whose superseding revision drops the selected clause reports the case as holding; a pair whose superseding revision drops a selected function reports a regression. | Test (TC-413) |
| FR-452-AC-3 | A case whose superseding result is unsupported, and one whose superseding run reaches its work limit, are reported unresolved, with verdicts unsupported (exit 21) and incomplete (exit 22), and neither is reported as holding. | Test (TC-413) |
| FR-452-AC-4 | Swapping the pair's `RawSourceRef` paths while keeping the same revision contents and its `prior` and `superseding` roles gives the same case results. | Test (TC-413) |
| FR-452-AC-5 | A case whose prior revision fails to compile with a typed refusal, and a pair whose two revisions differ in document identity, are each a tool failure naming the case or pair; verdict tool failure, exit 30. A case whose prior compile is unsupported is unresolved, not a tool failure. | Test (TC-413) |
| FR-452-AC-6 | A case whose prior run is refused at evaluation is not applicable, whatever the superseding run gives. | Test (TC-413) |
| FR-452-AC-7 | A case the prior revision admits and whose superseding evaluation is undefined (settled refuted with cause `UndefinedEvaluation`) is a regression. | Test (TC-413) |

## Dependencies

- [FR-202](../../objects/foundation/FR-202-authored-source-document.md) owns
  the document identity two revisions share.
- [FR-301](FR-301-expose-complete-cli.md) owns the severity order and exit
  codes.
- [FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) owns claim
  kinds; this gate requests none.

## References

- Capability row V1-TOOL-011.
- filament-spec-language ADR-017 §2 RF-1, RF-2, RF-4; FR-340 to FR-344.
- Specification ticket STD-117.

## Status

Proposed complete-V1 requirement for the spec-versioning refinement gate.
