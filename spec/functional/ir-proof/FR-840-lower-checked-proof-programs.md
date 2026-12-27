---
id: FR-840
title: "Lower checked obligations through one typed proof program"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-838
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-839
    type: references
---
# FR-840: Lower checked obligations through one typed proof program

## Description

For each selected obligation the producer SHALL derive one typed proof program from the original checked occurrence and the complete admitted package closure.

## Behavior

The input consists of the producer identity, occurrence, checked type witnesses, profiles, ordered member and dependency census and requested extent. Generated obligations without a requirement row retain their checked origin and ordinal. The output is the immutable program described in [ADR-005](../../decisions/ADR-005-kani-generation-ownership.md) §§2–8.

The producer SHALL derive each recursive shape once from the declaration and its checked positional constraints. Each access retains the declaration, phase, path and execution lane. Slot-dependent operations borrow the owning observation layout. Identity comparison requires no live target. A finite provider SHALL demonstrate coverage of every admitted input and concrete representation or report the missing bound or binding at its original locus.

The lowering SHALL preserve the operator identity, laws, modes, checked operand order, active branch, binder scope and first reached non-value outcome. Each required term and member SHALL have exactly one lowering. The renderer SHALL consume the resulting program without repeating admission or changing its domain. A specialized representation requires a current agreement record covering the entire operation, dependencies, refusals and intermediate domains.

Generation and checking SHALL use the same resolved program and source snapshot. Publishing an artifact confers no verification result. The rule and subject determine whether a production invocation is owed under [FR-838](FR-838-define-proof-meaning-for-every-shape-and-rule-kind.md).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-840-AC-1 | The checked catalog and executable dispatch have identical identity sets. Every admitted signature has a positive control and a discriminating mutation. A changed law or missing constraint invalidates the corresponding specialization. | Test |
| FR-840-AC-2 | At small finite bounds, decoding after encoding preserves every admitted value and its observable identity. Invalid tags, duplicate keys, invalid presence, impossible recursive bases and first excessive depth are distinguished. | Test |
| FR-840-AC-3 | An inactive zero divisor produces no diagnostic. The same divisor in a demanded branch identifies the inner expression. A shadowed binder reads its own slot. | Test |
| FR-840-AC-4 | Two concrete inputs with equal views and different hidden effects both reach verification. Omitting one without proven equivalence fails the coverage check. | Test |
| FR-840-AC-5 | Every shape and rule intersection in the route matrix retains its original domains and invocation census across source, package, generation and checking. No input-only result is attributed to a Rust function. | Test |
| FR-840-AC-6 | A missing, duplicate, reordered or substituted occurrence, dependency, call or result prevents positive settlement. A stale agreement record cannot authorize machine arithmetic. | Test |

## Dependencies

[FR-838](FR-838-define-proof-meaning-for-every-shape-and-rule-kind.md) defines the subjects and result limits. [FR-839](FR-839-check-bounded-transition-products.md) defines the transition product.
