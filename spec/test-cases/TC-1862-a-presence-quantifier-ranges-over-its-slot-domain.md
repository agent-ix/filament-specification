---
id: TC-1862
title: "A presence quantifier ranges over its collection's slot domain"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-772
    type: verifies
---

# TC-1862: A presence quantifier ranges over its collection's slot domain

## Description

The first operand of a presence-only quantifier is the slot-domain
application, with a derived path that names the clock place by an operand
segment. Scope: FR-772-AC-1, FR-772-AC-2.

## Test Procedure

Read FR-772-AC-1's package and its `exists` variant with a second quantifier
over `self.q`; then the variants with an extra slot term, no owner, a
`scalar_type` operand 0, a `Boolean` binder, the application used as a
`count` operand, and a path embedding the `clock_place` `node_id`. For the
`field q` plus terminal `slot` place, keep `collection_kind: sequence`,
`minimum: "0"` and `maximum: "2"` on the resolved `field q` row and spell
`collection_kind: none`, `minimum: ""` and `maximum: ""` on the terminal slot
row; also change the result `collection_bounds` maximum from 2 to 3.

## Expected Results

- The package and the variant are admitted, sharing one slot-domain node.
- Each negative variant refuses as FR-772-AC-2 states.
- The `field q` plus `slot` package with result bound `[0, 2]` is admitted;
  with the same rows and result bound `[0, 3]`, it refuses
  `ill_typed`/`operator-ineligible` at `/body/result_type`.

Tests: filament-contract-ir `tests/conformance_fspec/clock_payload_tuple.rs`
`slot_domain_over_a_field_and_slot_place_admits_its_declared_maximum_only`
(the `[0,2]` admission and `[0,3]` refusal); and
`crates/filament-contract-model/src/checked_package/v2/operations.rs`
`tests::fr772_option_slots_checks_place_owner_and_bounded_domain`. Compiler
support: filament-spec-language `fsl-package/src/emit/tests/timed_clauses.rs`
`a_presence_quantifier_is_emitted_over_its_slot_domain` and
`a_malformed_slot_domain_is_refused_at_its_locus`. All traces identify
`FSpec-TC-1862`.
