---
id: FR-842
title: "Author an exact probability comparison corpus"
type: FR
relationships:
  - target: "ix://agent-ix/filament-specification/FR-809"
    type: "depends_on"
---
# FR-842: Author an exact probability comparison corpus

## Description

When the exact-probability engine is compared with external model checkers, the
corpus shall identify each model, property, exact rational oracle, tool version,
and configured numeric tolerance needed to reproduce the comparison.

## Inputs

- The Deliver, DeliverEven, and NoFault-1000 workload definitions and properties
- A fixed-seed sparse-control definition
- Exact rational expected values
- External checker identity, version, and configured tolerance

## Outputs

- A versioned corpus manifest and the exact model and property inputs it names
- A row result record, or a censored result with a specific unavailable-tool reason

## Behavior

- The corpus shall preserve each row's distribution, scheduler, horizon, and rewards.
- The corpus manifest shall record each oracle as a reduced exact rational or as an exact rational expression with a fully specified recurrence and bounds.
- The corpus generator shall generate the sparse control from a fixed seed by a fully specified PRNG and graph-construction procedure.
- The corpus shall retain the generated sparse-control model bytes.
- The corpus authority shall be `proposals/exact-probability-corpus-v1/`.
- The manifest and schema shall close over every required row and input.
- Each workload row shall identify its source repository, test, and fixture.
- Rows derived from FSL workloads shall name the matching FSL test and fixture.
- The seeded sparse control shall name its corpus generator and reproducibility test.
- Each external result shall name the exact tool version and configured tolerance used for that row.
- When an external tool is unavailable, the corpus recorder shall mark the row censored with the tool name and reason.
- The corpus recorder shall not infer a result from a different tool or an unrecorded version.

## Constraints

| ID | Constraint | Type | Validation |
|----|------------|------|------------|
| FR-842-CON-1 | The sparse control has 1,000 transient states, one target state and one failure state. Each transient state has exactly two outgoing edges: probability 9/10 to the next state in the seed-derived permutation and probability 1/10 to failure. The final transient state advances to target. The property is target reachability within 1,000 transitions from the first state; its oracle is exactly (9/10)^1000. | Functional | Analysis |
| FR-842-CON-2 | The generator initializes xorshift64* state to 0x4d595df4d0f33173. For each output it applies x ^= x >> 12; x ^= x << 25; x ^= x >> 27, with unsigned 64-bit wraparound, then returns x multiplied modulo 2^64 by 0x2545f4914f6cdd1d. It performs Fisher-Yates swaps for i from 999 down to 1 using the next output modulo i+1. The resulting permutation is used as transient state labels, with target 1000 and failure 1001. | Functional | Test |
| FR-842-CON-3 | The model writer emits ASCII bytes with no trailing spaces. The state declaration and every transition line begin with exactly two ASCII spaces (`0x20`); every other model line starts at column 1. Each model line, including the final label line, ends with LF. It writes `dtmc`, `module SeededSparse`, `state : [0..1001] init <p0>;`, then one transition line per transient state in permutation order. Each line is `[] state = <pi> -> 9/10:(state'=<pnext>) + 1/10:(state'=1001);`, where `pnext` is the next permutation member or target 1000 for the last member. It then writes `endmodule` and `label "target" = state = 1000;`. The property file is exactly `P=? [ F "target" ]` followed by LF. | Functional | Test |

## Acceptance Criteria

| ID | Criteria | Verification |
|----|----------|--------------|
| FR-842-AC-1 | Given the corpus manifest, every required row names its exact input files, property, source repository, source test and fixture, workload dimensions and exact rational oracle. | Inspection |
| FR-842-AC-2 | Given the sparse-control seed and generator definition, independent implementations produce the same permutation and byte-identical model source, and the exact oracle is (9/10)^1000. | Test |
| FR-842-AC-3 | Given an available external tool, its row records the executable version and configured tolerance; given an unavailable tool, its row is censored with the tool and reason. | Inspection |
| FR-842-AC-4 | The corpus records exact tool outputs only when they agree with the rational oracle, subject to the recorded tool tolerance. | Test |
| FR-842-AC-5 | `proposals/exact-probability-corpus-v1/manifest.json` validates against its schema, every model, property and recorded-result path resolves under that directory, and each listed checksum matches its file, including the seeded sparse model's canonical SHA-256. | Test |

## Dependencies

- **Upstream**: [FR-809](./FR-809-plan-over-probabilistic-models.md) defines probabilistic model inputs and exact probabilities.
