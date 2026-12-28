---
id: IT-020
title: "Native compiler hands off an exact linked protocol"
type: IT
relationships:
  - target: ix://agent-ix/filament-specification/FR-050
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-052
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-053
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-054
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-092
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-095
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-838
    type: references
  - target: ix://agent-ix/filament-specification/FR-350
    type: references
---
## Objective

Verify that Agent A's native compiler and the PT01 protocol consumer agree on one
typed representation without reparsing source text or changing source,
model, profile, role, message, channel or control identities.

## Target Integration

The producer is the native Filament linker under L6. The consumer is the future
Rust PT01 protocol implementation. The boundary is the reviewed linked-package
protocol representation selected by the composed native profile.

Where the same linked package carries a checked temporal formula, the
representation remains FSL Formula-v2 and the checked occurrence remains the
source authority. TL owns ordinary discrete evaluation, including an FSL
request that does not ask for a TL artifact. The placement of property-monitor
construction remains open between the TL libraries and a separate AGPL FSL
integration layer; this test verifies their typed handoff without assigning
the automaton implementation to either side. The target is selected by the
profile-specific correspondence in
[FR-095](../functional/temporal/FR-095-preserve-native-tl-correspondence.md).
The design's finite future-v1 and bounded-past v2 TL families remain distinct;
FSL Formula-v2 is the checked source representation, not either TL family
version. FR-095's exact finite targets include `mltl.closed-trace/v1` or `mltl.online-prefix/v1`
for future-only requests according to closure, and
`tl-syntax.past-operators/v1` with
`mltl.origin-complete-history/v1` for bounded-past requests with complete
history. Formula-v2 input does not collapse these profiles or authorize a
mixed future/past formula.

For `infinite-trace/v1`, the supported TL handoff is limited to a past-only
formula whose reachable operators all have closed intervals, paired with the
exact lasso prefix and loop and mapped to
`tl-syntax.formula-unbounded/v1`, `tl-syntax.lasso-trace/v1`, and
`mltl.infinite-trace/v1`. A future operator, open or unbounded past interval,
or a formula with no temporal operator keeps FR-095's typed unsupported
result. This model-level closed-past lasso mapping does not turn an infinite
trace property into an FR-350 Verus code obligation: FR-350 applies to
supported named implementation state contracts and does not provide an
infinite temporal code-proof route.

## Preconditions

The composed native profile, protocol representation and strict consumer are
selected by exact identity. The order/payment/split-shipment fixture declares
all required finite bounds and source/model identities. Any temporal formula
in the fixture is admitted under its exact FSL Formula-v2 profile; the target
TL interface, observation/activation bindings, and closure or lasso identity
are retained as separate fields. FSL's `TemporalTrace` reference reading and
result certification remain independent of TL producer state.

## Inputs

One valid linked branching/compensation package plus independent mutants for
role identity, source span, message/effect type, channel premise, choice owner,
join edge and iteration maximum.

## Test Procedure

1. Produce and consume the valid linked protocol without source-text reparsing.
   - IT-020-SC-01: the strict consumer retains every exact producer identity and admits the representation.
2. Apply each one-axis mutant at the boundary.
   - IT-020-SC-02: the strict consumer refuses each mutant with its typed field/path and no conformance execution.
3. Repeat with presentation-only permutations of map-like members.
   - IT-020-SC-03: semantic identity and linked meaning remain unchanged.
4. When the package includes a temporal formula, verify the exact profile-to-TL
   target and retain the original FSL Formula-v2 occurrence and observations.
   - IT-020-SC-04: finite future-only and bounded-past formulas select their
     respective FR-095 target families (`mltl.closed-trace/v1` or
     `mltl.online-prefix/v1` by closure; `tl-syntax.past-operators/v1` with
     `mltl.origin-complete-history/v1` for complete past history); an unsupported
     mixed-direction formula refuses without substitute output.
   - IT-020-SC-05: an infinite-trace, past-only formula with closed intervals
     retains the exact lasso prefix and loop and maps to the closed-past lasso
     interface. A future operator, open or unbounded past interval, or no
     temporal operator returns the FR-095 unsupported mapping. No temporal
     lasso result is represented as an FR-350 Verus code proof.

## Expected Results

The valid representation is consumed exactly once as typed data. Every semantic
mutation refuses before evaluation. Presentation-only permutations do not change
meaning. Temporal mapping preserves the FSL Formula-v2 occurrence while
selecting the corresponding future, bounded-past, or closed-past lasso target;
unsupported temporal shapes remain typed refusals. The independent FSL
`TemporalTrace` reading is compared without being replaced by TL producer
state. No second parser, model vocabulary or source authority appears at the
boundary.

## Metadata

- Priority: High
- Target Integration: native linked package to PT01 protocol consumer
- Automation: Planned Rust integration test

## Dependencies

Agent A's composed grammar/linker and [FR-050](../functional/protocol/FR-050-bind-protocol-instances.md)
through [FR-054](../functional/protocol/FR-054-bind-channel-premises.md).

## Notes

This artifact defines a planned integration contract. It does not claim the
compiler or protocol repository already implements it.

## Traceability

The test verifies the protocol representation handoff required by PT01 and L6.
