---
id: FR-837
title: "Qualify SMT translations by type family"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-349
    type: references
  - target: ix://agent-ix/filament-specification/FR-354
    type: references
  - target: ix://agent-ix/filament-specification/FR-355
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-314
    type: references
---

# FR-837: Qualify SMT translations by type family

## Description

The SMT backend SHALL require an explicit admitted fragment, a native-runtime
parity corpus and a proof-certification disposition for each translation of a
type family beyond Boolean, mathematical integer, enum and optional values of
those types before it relies on that translation to settle a claim.

The initial family set is exact fractions and decimals, records, collections,
and text equality. Each family is qualified independently; support for one
family does not imply support for another or for an unlisted operation within
that family.

## Inputs

- A proposed family translation and its admitted type and operation fragment.
- Native runtime evaluations and SMT outcomes for the same corpus members.
- The FR-314 certificate-check result for proofs emitted by the translation.

## Outputs

- A per-family qualification record naming its admitted fragment, parity
  result and certification disposition.
- An explicit parity failure for each member whose translation or verdict
  disagrees with native evaluation.
- A refusal for a type or operation outside the qualified fragment.

## Behavior

Each family SHALL have one independently reviewable specification block. A
block SHALL name its exact type and operation fragment, its SMT semantic
encoding, any representation or domain bounds, its refused cases, and the
corresponding native-runtime comparison corpus. A block SHALL not advertise
behavior whose translation or corpus evidence it does not define.

The parity corpus SHALL include at least one positive member for every
admitted operation and members that exercise every declared boundary. Each
member SHALL use the same package, type, values, domain and claim identity for
SMT and native evaluation. Agreement and parity
failure follow FR-355; a translation, decode, domain or verdict mismatch is
recorded as a parity failure with both results and is never resolved toward
either evaluator. A family is not qualified while any corpus member lacks a
result or has a parity failure.

For each family, the qualification record SHALL decide whether proofs from
its admitted fragment can be certified by the FR-314 checker. A proof SHALL
settle `certified` only when the checker accepts the certificate and every
proof rule emitted for that fragment is within the checked rule set. If this
is not established, the family remains usable only with an `uncertified`
proof result where the surrounding requirement permits it; it SHALL never
report `certified` by solver agreement alone. The qualification record SHALL
name any rule or fragment that prevents certification.

Until a family is qualified, an SMT request that needs its translation SHALL
settle `unsupported` with a typed cause naming the family or the unsupported
operation. It SHALL not produce `proved` or `refuted` from a partial encoding.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-837-AC-1 | The initial family set is fractions and decimals, records, collections, and text equality; each family has a separate block naming its admitted types and operations, SMT encoding, representation and domain bounds, refusal boundary, at least one positive parity member per admitted operation, members for every declared boundary, and a certification disposition. | Test (TC-2130) |
| FR-837-AC-2 | Every member of each family corpus evaluates the same package, type, values, domain and claim identity through the SMT translation and native runtime; matching verdicts record agreement under FR-355, while a translation, decode, domain or verdict mismatch records both results as a parity failure and never becomes a proof or refutation. | Test (TC-2130) |
| FR-837-AC-3 | A family is not qualified while a corpus member is missing, undecided without an explicit matching native outcome, or parity-failed; a corpus report accounts for every declared member exactly once. | Test (TC-2130) |
| FR-837-AC-4 | For each family, the qualification record states whether the FR-314 checker can certify its emitted proof fragment and names any unchecked rule; only a certificate accepted by the checker using its checked rule set settles `certified`. | Test (TC-2130) |
| FR-837-AC-5 | A request using an unqualified family or an operation outside that family's admitted fragment settles `unsupported` with a typed cause naming the family or operation, never `proved` or `refuted` from a partial translation. | Test (TC-2130) |

## Dependencies

- [FR-349](FR-349-register-smt-backend.md) defines SMT backend admission and
  settlement.
- [FR-354](FR-354-record-proof-trust-basis.md) defines proof trust evidence.
- [FR-355](FR-355-check-smt-runtime-differential-parity.md) defines the
  SMT/native parity correspondence and failure record.
- FSL FR-314 defines independent certificate checking and its checked proof
  rule set.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification
  acceptance.
