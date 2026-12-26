---
id: AD-012
title: "Unbounded temporal operator grammar edition"
type: ArchitectureDescription
status: accepted
owner: quire-agent-a
system: native Filament interval-less temporal operator grammar and profile admission
relationships:
  - target: ix://agent-ix/filament-specification/AD-003
    type: references
  - target: ix://agent-ix/filament-specification/AD-002
    type: references
  - target: ix://agent-ix/filament-specification/AD-009
    type: references
  - target: ix://agent-ix/filament-specification/FR-048
    type: realizes
  - target: ix://agent-ix/filament-specification/FR-090
    type: realizes
  - target: ix://agent-ix/filament-specification/FR-161
    type: realizes
---

# Unbounded temporal operator grammar edition

## System Boundary

AD-003 requires that new grammar be added "only under a new exact edition
definition" and never by reinterpreting a historical identifier or bytes. This
architecture is that edition definition for the interval-less temporal operator
forms ([FR-161](../functional/temporal/FR-161-analyze-infinite-trace-properties.md))
named by the `filament.temporal.infinite-trace/v1` facet in AD-003's Accepted
profile hierarchy and by [FR-250](../objects/temporal/FR-250-temporal-semantic-profile.md),
plus FR-090's exact event-position Record root exception.
It owns the grammar edition, not the infinite-trace soundness contract, which
AD-002 and AD-009 continue to own.

Before this edition, `always p`, `eventually p` and every other bare temporal
operator spelling with no bracketed interval was a syntax error under every
selected profile: the shared grammar's `temporal-unary`/`temporal-relation`
productions require an `interval` token between the operator and its operand.
This edition adds a sibling pair of productions,
`temporal-unary-unbounded`/`temporal-relation-unbounded`, whose `interval` token
is optional under the existing `ix:native` / `1-draft` edition. Profile
admission admits these forms under `filament.temporal.infinite-trace/v1` and
admits only the exact capture-free on-origin Record root `always holds(p)`
under event-position false-extension, with a configured event-position
authority. Timed admission follows FR-766. Fixed-sample and timestamped-event refuse every
interval-less form.
It reuses the eight existing reserved keywords (`eventually`, `always`, `once`,
`historically`, `until`, `release`, `since`, `triggered`); no keyword is added,
removed or reassigned, and no `0-draft` or bracketed-`1-draft` byte sequence
changes meaning.

## Views

The following views define the admission path for the new grammar edition and
the reasoning that keeps it a sibling production rather than a widened
historical one.

### Admission path

| Stage | Owner | Required selection | Failure behavior |
| --- | --- | --- | --- |
| Source recognition | A | `1-draft` edition; the exact interval-less production named in [the shared grammar](../../proposals/filament-v1/shared-grammar.md#unbounded-temporal-operator-grammar-edition-infinite-trace) | Ungrammatical outside the new production: located syntax refusal |
| Profile admission | A | Infinite-trace forms, timed forms under FR-766, or the exact FR-090 event-position Record root with its configured authority ([FR-090](../functional/temporal/FR-090-select-temporal-profile-and-clock.md), [FR-250](../objects/temporal/FR-250-temporal-semantic-profile.md)) | A form prohibited by its profile receives `unsupported_construct`, per FR-048-AC-9. A missing or invalid clock retains its binding refusal. |
| Frontend binding | A | [FR-048](../functional/foundation/FR-048-bind-native-temporal-syntax.md) typed leaf/scope/capture rules, unchanged | Same typed refusals FR-048 already defines |
| TL lowering | Contract IR | none; there is no TL target | Absent target, per [FR-251](../objects/temporal/FR-251-tl-target-profile.md) and [FR-095](../functional/temporal/FR-095-preserve-native-tl-correspondence.md) |
| Analysis | E | selected sound infinite-trace provider | `proved`/`refuted`/`inconclusive`/`unsupported`/`failed` per [FR-161](../functional/temporal/FR-161-analyze-infinite-trace-properties.md) and [FR-360](../objects/temporal/FR-360-infinite-trace-result-disposition.md); an item with no candidate settles `unsupported` with a warning under the FR-290 candidate and advertised-mode tables ([FR-368](../functional/temporal/FR-368-negotiate-temporal-model-check-items.md)) |

### Interval operators under the same profile

Under the infinite-trace profile the interval is optional on every
interval-capable operator: with an interval the operator is an interval
operator, without one an unbounded operator, and the two nest in any order
([FR-367](../functional/temporal/FR-367-evaluate-interval-operators-under-infinite-trace.md)).
An interval always has two integer bounds; the `interval` production carries
no open upper end under any profile. Every bounded profile keeps its required
interval and its refusal of the interval-less spelling, with the sole
event-position exception owned by FR-090. That exception is a separate,
capture-free `on origin` Record root `always holds(p)` selected under the
event-position false-extension profile and bound to its configured
event-position authority. Source recognition alone never establishes the
clock binding. It is admitted as the existing `always` application with the
existing temporal-interval member wire form; for this one root the interval is
`null`, and every other application and interval form keeps its current
profile rules. No nested operator or capture is admitted by the exception.

FR-090 defines the fold over admitted positions, including the first decisive
result, absolute online breaches, typed refusals and authenticated complete
closure. The existing interval operators use their own profile rules.

## Decisions

| Decision | Alternatives rejected | Consequence |
| --- | --- | --- |
| Keep the interval-less grammar production separate from profile admission | Make the interval optional under every profile | Infinite-trace formulas can nest interval and unbounded operators. Timed admission follows FR-766. Event-position admits the exact FR-090 root. |
| Gate admission on the selected profile and checked shape | Make the bare spelling valid under every `1-draft` package | A recognized form prohibited by the profile receives FR-048's located profile refusal. |
| Reuse existing reserved keywords | Mint new interval-less keyword spellings (e.g. `always-forever`) | No lexical surface grows; the same eight operators keep one spelling across both grammar forms |
| No TL lowering target for this form | Approximate with a bounded TL window | FR-095/FR-251 keep the absence explicit instead of emitting a semantically wrong finite formula |

## Risks

| Risk | Control | Owner |
| --- | --- | --- |
| A bare temporal spelling silently parses under a profile that did not intend infinite-trace meaning | Profile-gated admission (FR-048-AC-9) plus TC-238 mutation coverage across all four v1 profiles and the exact event-position root predicates | A |
| The new production is read as widening the historical bounded grammar | Explicit non-reinterpretation clause above and in the shared grammar; disjoint non-terminal names | A |
| An item with no candidate is read as a hold or blocking error | FR-161's explicit `unsupported`-with-warning settlement (FR-161-AC-7); no hold state exists in the result vocabulary | E |

## Acceptance and handoff

Accepted as the grammar-edition record AD-003's Extension points table
requires for this addition. TC-200 and TC-238 are the evidence inventory; no
implementation milestone may claim unbounded temporal operator support before
those test cases pass under the real local Rust boundary.
