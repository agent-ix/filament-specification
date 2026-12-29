---
id: FR-243
title: "Settlement basis vocabulary"
type: FR
object: enumeration
relationships:
  - target: ix://agent-ix/filament-specification/FR-061
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-094
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-115
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-521
    type: specifies
---
# FR-243: Settlement basis vocabulary

## Description

When a truth result is retained, the result producer SHALL carry exactly one settlement basis from this closed vocabulary plus the exact supporting fact and progress identities.

## Values

| Value | Description |
| --- | --- |
| closed_scope | Wire spelling `closed-scope`. The decision scope is complete and closed, authorizing the selected closed-boundary rule (FR-094). Valid with truth `satisfied` or `violated`; closure of the decision scope does not imply closure of the surrounding execution (FR-061, FR-091). |
| decisive_witness | Wire spelling `decisive-witness`. An open decision scope settled `satisfied` because the selected profile proves the retained witness preserves that truth under every admitted continuation (FR-061, FR-091, FR-094). |
| decisive_counterexample | Wire spelling `decisive-counterexample`. An open decision scope settled `violated` because the selected profile proves the retained counterexample preserves that truth under every admitted continuation (FR-061, FR-091, FR-094). A violation decided from a fixed declaration, such as a composition's interface mismatch ([FR-492](../interfaces/FR-492-planner-settlement-request.md) "Interface mismatch"), uses it too: no continuation changes a declaration, so the retained mismatch preserves `violated` under every admitted continuation. |
| engine_finding | Wire spelling `engine-finding`. The ordinary native temporal analysis completed with a concrete violation, returned the engine's original counterexample and did not independently replay it. At the FR-521 result boundary the other axes are `active`, `completed` and `false`, `checking` is `not-checked`, and the result has no independent replay receipt. |
| `unsettled` | Assessment execution is `completed`, decision-scope progress is open and admitted continuations do not yet preserve one Boolean truth; the truth is `pending` (FR-061, FR-094). |
| `unavailable` | The basis is unavailable: assessment execution is `refused`, `unsupported`, `resource-incomplete` or `failed`, or a required decision-support fact is missing (FR-061, FR-094-AC-7, FR-115). |

## Identity and comparison

- **Identity kind** — *value*. A basis label has no identity of its own and is
  compared componentwise as an exact string.
- **Key** — the label itself. Matching is exact. Display name, source path, span,
  message text, locale and rendering never participate; FR-061 states that a
  strict reader "SHALL NOT infer independence from distinct display names or
  implementations".
- **Key order** — lexicographic over the label, for collection comparison only. It
  carries no strength ranking between bases: it does not make `closed-scope`
  stronger evidence than `decisive-witness`, and it carries no causal meaning.
- **Causal order** — none. The basis is not a causal node. The deciding witness or
  counterexample it names has its own supporting fact and progress identities,
  which are never derived from key order, timestamp or source position.
- **Absence** — an absent settlement basis compares only to absence. It is
  distinct from the supplied value `unavailable` and is never defaulted. FR-061
  requires "exactly one settlement basis" with every truth result.

## Boundary correspondence

The five labels other than `engine-finding` remain the closed vocabulary of
FR-061 and FR-115 protocol and observation results. `engine-finding` is
admitted only for an ordinary native analysis result with temporal axes at
the FR-521 output boundary. Its reader requires the `refuted` result, the
concrete counterexample and the axes and checking status in the table. An
external provider entry, a lower temporal evaluator result, a replay
receipt or a proof-transfer premise cannot use it as a basis.

FR-091 and FR-092 emit a settlement basis only with a completed temporal truth.
Their incomplete or refused evaluator outcomes carry no truth or basis fact at
that lower boundary; the FR-061 adapter represents the absent pair as truth
`unavailable` and settlement basis `unavailable`. Absence remains distinct from
the supplied `unavailable` value.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-243-AC-1 | Each member's value equals the exact label string in the table. | Inspection |
| FR-243-AC-2 | Exactly one basis accompanies every truth result, with its exact supporting fact and progress identities. | Analysis |
| FR-243-AC-3 | An absent basis compares only to absence and is never defaulted to `unavailable` or `unsettled`. | Analysis |
| FR-243-AC-4 | `closed-scope` on a decision scope is not read as closure of the surrounding execution. | Analysis |
| FR-243-AC-5 | A native FR-521 `refuted` temporal output admits `engine-finding` only with `active`, `completed`, `false`, `checking: not-checked` and its concrete counterexample, without a replay receipt. The reader refuses that spelling on a provider entry, an FR-061 or FR-115 result, or an output with a missing counterexample or incompatible axes or checking status. | Test |

## Dependencies

- [FR-061](../../functional/protocol/FR-061-report-orthogonal-results.md) establishes the
  five members and the truth/basis combination rules.
- [FR-091](../../functional/temporal/FR-091-evaluate-bounded-future.md) and
  [FR-094](../../functional/temporal/FR-094-interpret-progress-history-and-closure.md)
  establish the decisive-settlement and closed-boundary conditions.
- [FR-115](../../functional/observation/FR-115-report-activation-participation-and-adequacy.md)
  restates the vocabulary at the observation-result boundary.
- [FR-200](../foundation/FR-200-filament-assessment-domain.md) supplies the identity
  discipline.
- [FR-521](../../functional/foundation/FR-521-report-four-independent-outcome-axes.md)
  owns the native output axes and their wire spellings.

## Status

Accepted FS02 vocabulary ruling with the FR-521 native output extension.
Lower evaluator outcome absence is adapted as specified under **Boundary
correspondence** and is never defaulted silently.
