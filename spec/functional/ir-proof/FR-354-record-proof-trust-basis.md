---
id: FR-354
title: "Record a proved settlement's certification"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-010
    type: references
  - target: ix://agent-ix/filament-specification/FR-349
    type: references
  - target: ix://agent-ix/filament-specification/FR-197
    type: references
  - target: ix://agent-ix/filament-specification/FR-305
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-spec-language/FR-314
    type: references
---

# FR-354: Record a proved settlement's certification

## Description

When the registered SMT backend settles a claim `proved`, the result SHALL
carry the FR-331 `certification` `certified` when the qualified core's
Alethe checker (FSL FR-314) verifies the cvc5 Alethe certificate against the
queries the core itself encodes for that item, and `uncertified` when the
proof comes with no certificate or the checker cannot verify it. When a
plugin (FR-305) settles a claim `proved`, the result SHALL carry the
certification `trusted`.

When Kani or Verus settles an item `proved`, the result SHALL carry the
backend's FR-331 proof basis and certification `uncertified` unless an
independent checker has verified that proof. The current Kani and Verus
routes have no such checker. The Kani basis records the positive SUCCESS
count. The Verus basis identifies the deductive run on the named Rust
function.

## Inputs

A `proved` verdict from the registered SMT backend for a bounded-complete or
inductive item and, when cvc5 produced one, its Alethe certificate: each
refuted query and its proof. For a plugin, a `proved` result from that plugin
and its backend identity.

## Outputs

The `proved` result with exactly one certification (`certified`,
`uncertified` or `trusted`), or, for a certificate the checker shows wrong,
an `inconclusive` result with cause `certificate-rejected{rule, at}` (FR-331),
`rule` the check rule that failed and `at` where it failed.

## Behavior

The core's checker rebuilds each query the certificate claims to refute from
the checked package and the item, and requires the carried query to equal it
byte for byte, so a certificate for any other query is shown wrong. It then
checks each proof step against a named set of checked Alethe rules, reading
nothing from the solver but the certificate.

| Checker outcome | Settlement |
| --- | --- |
| Every carried query equals the core's, and every proof refutes it with checked rules | `proved`, `certified` |
| No certificate came with the proof | `proved`, `uncertified` |
| A step uses a rule outside the checked set and no check fails | `proved`, `uncertified` |
| A carried query differs from the core's, a step does not follow from its premises, a proof ends short of the empty clause, or the certificate's shape does not match the proof basis | `inconclusive`, cause `certificate-rejected{rule, at}` |

The checker is part of the qualified core, so every SMT certificate that
arrives is checked. Z3's independent cross-check (FR-349) is a parity signal
recorded alongside the certification, as the result's FR-331 `cross_check`
member; it never changes the certification.

A plugin's `proved` result cannot be replayed and has no in-core certificate
checker (FR-305 "Trusted proofs"). Its settlement stays `proved`, carries the
certification `trusted` and names the plugin's backend identity. A renderer
shows the certification beside the verdict. `trusted` belongs to plugin
results alone, and a plugin's result carries `trusted` alone.

The FR-331 certified-proof guard SHALL withhold an uncertified Kani or Verus proof when the
request requires certification, settling `inconclusive` with
`proof-not-certified` carrying the complete backend basis and its
`uncertified` certification. This is the same guard used for other
uncertified proofs.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-354-AC-1 | Every SMT `proved` result carries exactly one of `certified` or `uncertified`, and every plugin `proved` result carries `trusted`; the certification comes from the checker outcome or the producer, never from the verdict alone. | Test (TC-269) |
| FR-354-AC-2 | A certificate whose every query equals the core's encoding and whose every proof refutes its query with checked rules settles `proved`, `certified`. | Test (TC-269) |
| FR-354-AC-3 | A `proved` result with no certificate, and one whose certificate uses a rule outside the checked set and fails no check, settles `proved`, `uncertified`. | Test (TC-269) |
| FR-354-AC-4 | A certificate whose carried query differs from the core's encoding, including one whose proof is internally valid, settles `inconclusive` with cause `certificate-rejected{rule, at}` naming the query; so does one with an invalid step, a proof that ends short of the empty clause, or a certificate whose shape does not match the proof basis, each naming its rule and where it failed. None settles `proved`. | Test (TC-269) |
| FR-354-AC-5 | The Z3 cross-check result is recorded alongside the certification, as the FR-331 `cross_check` member of the `proved` result, as an independent parity signal and never changes it: TB-01's certified proof with an agreeing and with a disagreeing cross-check settles `proved`, `certified` both times, with `cross_check` verdict `proved` and `refuted`. | Test (TC-269) |
| FR-354-AC-6 | A plugin's `proved` result settles `proved` with the certification `trusted` and the plugin's backend identity, the rendered outcome shows `trusted` beside the verdict, and an SMT backend's `proved` result carries `certified` or `uncertified`. | Test (TC-269) |
| FR-354-AC-7 | A completed first-party Verus proof and a Kani proof with a positive SUCCESS count settle `proved` with their respective bases and certification `uncertified` when no independent checker verifies them. Requiring certification settles each `inconclusive` with `proof-not-certified` carrying the same basis and certification, with no top-level certification. | Test |

## Dependencies

- [AD-010](../../assurance/AD-010-target-neutral-ir-backends.md) supplies the
  provider contract and evidence-accounting architecture the certification
  is recorded under.
- [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)
  owns the `certification` member and its three values.
- [FR-349](FR-349-register-smt-backend.md) supplies the registered SMT
  backend and the Z3 cross-check recorded beside the certification.
- [FR-305](../tooling/FR-305-load-explicit-rust-plugins.md) supplies the
  plugin whose `proved` result carries `trusted`.
- [FR-197](FR-197-replay-backend-counterexamples.md) supplies the parity
  precedent (independent, replayable, never-silently-resolved verdict
  agreement) this requirement follows for the Z3 cross-check.
- FSL FR-314 specifies the core's Alethe checker and its checked rule set;
  FSL FR-315 the one query encoding the backend and the checker share.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification
  acceptance.
