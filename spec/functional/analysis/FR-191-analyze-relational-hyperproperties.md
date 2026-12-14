---
id: FR-191
title: "Analyze relational and finite-trace-set hyperproperties"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/AD-009
    type: references
  - target: ix://agent-ix/filament-specification/FR-395
    type: references
  - target: ix://agent-ix/filament-specification/FR-397
    type: references
  - target: ix://agent-ix/filament-specification/FR-398
    type: references
  - target: ix://agent-ix/filament-specification/FR-090
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-739
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
---

# FR-191: Analyze relational and finite-trace-set hyperproperties

## Description

When a relational or hyperproperty request is checked, the analyzer SHALL bind
each quantified execution/trace variable, correspondence and observation scope
explicitly.

## Inputs

Checked relational syntax, paired/multiple execution subjects, trace domains
(declared finite trace populations or model-subject behaviours),
quantifier prefix, alignment relation and finite analysis bounds.

## Outputs

Proved, refuted with paired/trace-set counterexample, inconclusive, unsupported
or failed result.

## Behavior

Relational expressions compare typed values across named executions only.
Finite-trace-set hyperproperties quantify over the declared finite trace domain
and preserve quantifier order. Trace alignment, declassification/assumptions and
population completeness are explicit. No execution is duplicated or correlated
by local name alone.

## Relational semantics

A trace variable ranges over one declared closed trace population. Quantifiers
are evaluated left to right over that population, preserving repetitions only
when distinct trace identities are selected. Expressions may compare values at
explicit aligned positions or correlated event identities. Alignment is a
total relation for every value the formula reads; an absent or ambiguous match
is incomplete. Declassification and environment assumptions restrict the
population before quantification and are part of result identity.

A clause over a declared population selects a finite-trace profile
(event-position false-extension, fixed-sample or timestamped-event) from
[FR-090](../temporal/FR-090-select-temporal-profile-and-clock.md).
The event-position profile is `filament.temporal.event-position.false-extension/v1`.
The body is read at each joint position of the aligned traces. Its traces are
trace subjects, so
it reads a clock role (FR-090 "Clock names"), and the role is the domain
binder `t` of `t in Q bounded N`: the clause writes no `clock` member, and
the binder is the one name it declares for its traces' positions. The role's
spelling follows FR-090's trace-subject rules, and the caller binds it to one
configuration of the profile's kind, which every trace of the clause reads
(FR-322 "Hyper clause rows").

### Proof over a supplied finite population

When direct first-party native evaluation decides that the quantifier prefix
holds over a closed supplied population, with every tuple needed for that
decision decided, the result SHALL use the existing `exhaustive` proof basis
and `uncertified` certification
([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md#supplied-finite-population-proof)).
This is a proof over the supplied population only. It does not assert closure
of a model's explored graph, a Kani SUCCESS check or acceptance by a positive
core certificate checker.

The basis SHALL NOT change the prefix's left-to-right quantifier semantics.
Evaluation MAY stop an existential search at a deciding true completion and
a universal search at a deciding false completion; it SHALL NOT skip a tuple
needed to decide the prefix. In particular, `exhaustive` does not require
visiting existential alternatives that cannot change an already decided
result, or turn an undecided tuple into a Boolean value. Open population,
absent alignment, evaluation refusal and resource-stop rules remain binding.
The request's certified-proof requirement SHALL still be applied as FR-331
"Certification" specifies; this basis grants no certification.

## Model subjects

A `hyper` clause over `behaviours` binds each trace variable to a model
alias. Under infinite-trace the variable ranges over its subject's behaviours
that satisfy its own fairness set. Under event-position false-extension it
ranges over the subject's closed finite executions
([FR-395](FR-395-analyze-hyperproperties-over-behaviours.md)). In both cases
the model subject closes the domain. Lockstep
alignment, which pairs positions by their index in each model's step
sequence, and projection alignment on the steps of unlisted operations
([FR-398](FR-398-align-hyperproperty-traces-on-a-projection.md)) are explicit
total alignments over behaviours. A `match` block restricts the universal and
existential domains before quantification, as declassification and
environment assumptions restrict a population. An execution variable may
range over the reachable transitions of a model operation
([FR-397](FR-397-check-step-relations-over-model-operations.md)). Objects are
correlated across traces by universe key, never by local name.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-191-AC-1 | A two-execution relational property uses explicit input/output correspondences and returns a paired witness/counterexample. | Test (TC-213) |
| FR-191-AC-2 | Reversing a mixed quantifier prefix can change the finite trace-set result and is preserved. | Test (TC-213) |
| FR-191-AC-3 | Missing trace closure/alignment or exceeded domain bounds returns incomplete/requires-bound. | Test (TC-213) |
| FR-191-AC-4 | Universal/existential quantifier order is preserved and ranges over exact trace identities from the closed population. | Test (TC-213) |
| FR-191-AC-5 | An absent or ambiguous alignment returns incomplete without comparing unrelated positions by index or name. | Test (TC-213) |
| FR-191-AC-6 | Each variable of a hyper clause over `behaviours` ranges over the fair behaviours of its subject under infinite-trace or the closed finite executions of its subject under event-position false-extension. The clause compares traces only at lockstep or projected positions and only on matched steps, and preserves quantifier order in its result and identity. | Test |
| FR-191-AC-7 | Direct native evaluation of FR-739's worked closed population settles its universal determinism claim `proved`, `exhaustive`, `uncertified` when certification is not required. Its mixed `forall x exists y` equality claim may stop each existential search at a true completion and has the same basis/certification, while reversing that prefix to `exists y forall x` refutes. No unvisited, incomplete or refused evaluation is reported as a Kani check or positive certificate. Requiring certified proof applies FR-331's `proof-not-certified` gate. | Test |

## Dependencies

- [Complete-V1 grammar](../../../proposals/filament-v1/shared-grammar.md) owns every
  source form used by this requirement.
- [Subsystem and interface index](../../subsystems/index.md) identifies the
  typed producer/consumer boundary and dependency direction.
- Every requirement linked in frontmatter is a normative prerequisite.
  Implementation ordering may add enablement edges but cannot change these
  semantics or infer implementation availability from specification acceptance.
