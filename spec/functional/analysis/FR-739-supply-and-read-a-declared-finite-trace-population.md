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
  - target: ix://agent-ix/filament-specification/FR-331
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
- A closed population whose quantifier prefix holds, with every needed tuple
  decided by direct native evaluation, SHALL use
  [FR-191's supplied-population proof mapping](FR-191-analyze-relational-hyperproperties.md#proof-over-a-supplied-finite-population),
  `exhaustive`, `uncertified`. A trace-count bound or population
  closure declaration is not a Kani check, explored-graph certificate or
  positive core-check acceptance. The certified-request gate remains
  [FR-331's](../../objects/interfaces/FR-331-backend-provider-envelope.md#certification).

### Worked finite proof

Let `Q` be the record `Obs` with fields `inp: Int[0,9]` and
`res: Int[0,9]`, and supply these three distinct trace identities under
`bounded 3`, with `closure` `closed`:

| Identity | Position 0 `(inp,res)` | Position 1 `(inp,res)` |
| --- | --- | --- |
| `a` | `(0,0)` | `(1,1)` |
| `b` | `(0,0)` | `(1,1)` |
| `c` | `(2,0)` | `(1,1)` |

The table abbreviates conforming canonical records of `Q`; it adds no bare
record encoding. Select the finite event-position profile and its clock
configuration, with the body read at both aligned positions. For
`forall trace x forall trace y { (x.inp = y.inp) -> (x.res = y.res) }`,
all nine ordered tuples, including self-pairs, hold. At position 0 the
`a`/`b` pairs have equal inputs and results; pairs of `c` with `a` or `b`
have unequal inputs; the self-pair of `c` agrees with itself. At position 1
all inputs and results are 1. Direct native evaluation therefore settles
`proved`, basis `{"type":"exhaustive"}`, certification `uncertified`,
unless the request requires certified proofs. Neither the nine tuples nor
the eighteen tuple-position evaluations is a Kani SUCCESS count.

For the same population, the body
`(x.inp = y.inp) and (x.res = y.res)` under `forall trace x exists trace y`
holds: each outer trace has an equal completion. The existential search may
stop on that completion without reading its remaining alternatives. Under
`exists trace y forall trace x` no one trace matches both the `a`/`b` group
and `c` at position 0, so that prefix refutes. The basis mapping does not
equate these prefixes or require speculative evaluation of skipped bodies.

If the original universal determinism population is open, its non-refuted
result is inconclusive. If `c` has only its position-0 record and the body
requires both aligned positions, the needed past-end reads remain incomplete
and cannot prove it. If `c.res` at position 1 is changed to 2, a tuple pairing
it with `a` or `b` refutes, even when the population is open. Each mutation
retains the existing finite truth, alignment and closure rules; none gains a
proof merely from an `exhaustive` basis label.

For the unchanged closed, true case, an effective `require_certified: true`
settles `inconclusive`, with the existing `proof-not-certified` cause holding
the `exhaustive` basis and `uncertified` certification, and with no
`certification` member on the terminal record. An effective `false` permits
the uncertified proof. An absent selection keeps FR-520's existing lock
profile default; this example assigns no new default.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-739-AC-1 | A well-formed closed population of three traces is read. A record outside `Q`, a repeated identity and an empty trace are each refused at their pointer. Four traces under `bounded 3` give `requires-bound` naming 3. | Test (TC-1786) |
| FR-739-AC-2 | A body that reads a trace past its last state leaves the tuple incomplete. An open population whose tuples all hold gives an inconclusive result, and one with a violating tuple gives a refutation. | Test (TC-1786) |
| FR-739-AC-3 | A repeated identity in the second trace of an admitted item's selected population is reported at `/traces/1/identity` in the native item diagnostic's Document locus under FR-520-AC-15, retaining the selected provision identity and the caller path when supplied. The pointer does not name the outer request or a different population; the terminal diagnostic stays closed and the payload gains no document labels. | Test |
| FR-739-AC-4 | The worked three-trace/two-position population proves the universal determinism claim with `exhaustive`, `uncertified`, without a Kani check count or positive certificate. Its open and needed past-end variants do not prove; the changed-result variant refutes. Effective `require_certified: true` gives `inconclusive`, `proof-not-certified` retaining basis `exhaustive` and certification `uncertified` in the cause and no certification on the record; effective `false` permits the proof, and absence retains the lock-profile default. | Test |

## Dependencies

- [FR-191](FR-191-analyze-relational-hyperproperties.md): finite-trace-set
  hyperproperties.
- [FR-402](../../objects/interfaces/FR-402-hyperproperty-obligation-identity.md):
  hyperproperty identity.
