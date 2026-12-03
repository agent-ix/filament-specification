---
id: FR-739
title: "Supply and read a declared finite trace population"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-191
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-402
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-520
    type: references
---
# FR-739: Supply and read a declared finite trace population

## Description

In a `hyper` clause over a finite trace domain, `t in Q bounded N`, `Q` SHALL
name the record type of one trace state, and `N` SHALL be a positive bound on
the population's size. The population itself SHALL be supplied with the
request as one `filament.trace-population/1` document, never written in the
clause. An analyzer SHALL read it as follows.

| Member | Value |
| --- | --- |
| `format` | the text `filament.trace-population/1` |
| `record_type` | the qualified name of `Q` |
| `closure` | `closed` or `open` |
| `traces` | an array of `{identity, states}`, `identity` a non-empty text unique in the array, and `states` a non-empty array of records of `Q` in canonical value form |

## Rules

- A record that does not conform to `Q`, two traces sharing an identity, or
  an empty `states` array is refused `invalid_runtime_input`/`invalid-value`
  at its JSON Pointer.
  When that refusal declines an admitted native analysis item, its document
  locus SHALL be retained by
  [FR-520's native item diagnostic composition](../tooling/FR-520-carry-analyze-requests-and-results-as-documents.md#document-admission-refusal-on-a-native-item),
  preserving the selected provision identity and actual caller path beside
  the pointer into this population, without adding labels to the population
  payload or members to FR-331's terminal diagnostic.
- A population with more than `N` traces is not assessed. The result is
  `requires-bound` naming `N` (FR-191-AC-3).
- Each quantified variable ranges over every trace identity, left to right
  in the prefix (FR-191-AC-4). One trace may fill several variables.
- The traces are aligned in lockstep: joint position `j` is position `j` of
  each trace. A read past a trace's last state is an absent alignment. It
  leaves the tuple incomplete and is never compared (FR-191-AC-5).
- An `open` population can refute the claim and can never prove it, so a
  non-refuted result over an open population is inconclusive.
- The population's identity is part of the result's identity: its
  `record_type`, `closure` and the ordered trace identities with their
  states (FR-402).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-739-AC-1 | A well-formed closed population of three traces is read. A record outside `Q`, a repeated identity and an empty trace are each refused at their pointer. Four traces under `bounded 3` give `requires-bound` naming 3. | Test (TC-1786) |
| FR-739-AC-2 | A body that reads a trace past its last state leaves the tuple incomplete. An open population whose tuples all hold gives an inconclusive result, and one with a violating tuple gives a refutation. | Test (TC-1786) |
| FR-739-AC-3 | A repeated identity in the second trace of an admitted item's selected population is reported at `/traces/1/identity` in the native item diagnostic's Document locus under FR-520-AC-15, retaining the selected provision identity and the caller path when supplied. The pointer does not name the outer request or a different population; the terminal diagnostic stays closed and the payload gains no document labels. | Test |

## Dependencies

- [FR-191](FR-191-analyze-relational-hyperproperties.md): finite-trace-set
  hyperproperties.
- [FR-402](../../objects/interfaces/FR-402-hyperproperty-obligation-identity.md):
  hyperproperty identity.
