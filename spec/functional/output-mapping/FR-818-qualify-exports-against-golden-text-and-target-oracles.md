---
id: FR-818
title: "Qualify TLA+ and Lean exports against reviewed golden text and optional target oracles"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-651
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-815
    type: references
---

# FR-818: Qualify TLA+ and Lean exports against reviewed golden text and optional target oracles

## Description

When the TLA+ and Lean mappers are qualified, the qualification SHALL
compare each export of a fixed conformance corpus byte for byte with
reviewed golden text. Target oracles are optional and run only when selected
with the explicit `--oracle sany`, `--oracle tlc`, or `--oracle lean`
qualification option; a target tool is never linked into an FSL build. Tool
presence alone does not enable an oracle.

## Inputs

The export conformance corpus and its golden files.

## Outputs

Per-model pass or fail for the golden comparison, and per-model oracle
observations for explicitly selected oracles.

## Behavior

### The corpus

The corpus SHALL hold at least: a counter with `inc` and `value <= 5`; a
two-process lock with mutual exclusion and weak fairness; FR-810's O1
rollout model; a two-role `fifo` protocol; a tick-timed model and a
dense-time model; a model exercising decimals, rationals, a floating-point
sum, text, sets, bags, maps and options; a clause with `until` and one with
a past operator; and one obligation per `unrepresented` construct of FR-811.
Each model carries its golden `.tla`, `.lean` and records files.

### Golden comparison

The export of each corpus request SHALL equal its golden target text and
records byte for byte. A golden file changes only by review, together with
the mapping rule or profile change that explains it (FR-816).

### Oracles

- The qualification SHALL run SANY, TLC, or Lean only when selected with its
  matching `--oracle` option. Selecting an oracle whose tool is unavailable records
  that oracle as unavailable; it does not fail the golden comparison or
  enable another oracle. Tool presence alone does not select an oracle.
- Benchmark measurement is a separate `--measure-benchmarks` qualification
  opt-in. When
  selected, each comparable row in the latest target SHALL have median
  FSL/TLC wall-time ratio at most 1.0, so FSL is no slower than TLC. This
  performance measure does not require matching state counts or internal work.
- A TLC counterexample for a seeded violating model SHALL read back through
  the name map and replay natively (FR-815-AC-4): the round trip.
- Each oracle SHALL run as a child process on a copy of the golden file. An
  absent tool skips that oracle with the printed reason `<tool> not found`;
  the golden comparison still runs. An oracle result never edits a golden
  file or a disposition.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-818-AC-1 | Every corpus export equals its golden TLA+ text, Lean text and records byte for byte; changing one mapping rule without updating the golden files fails the comparison. | Test (TC-1977) |
| FR-818-AC-2 | When TLC is explicitly selected and available, the counter and two-process lock return their expected invariant verdicts. With `--measure-benchmarks`, each comparable row in the latest target has median FSL/TLC wall-time ratio at most 1.0. State counts and internal work need not match. When TLC is not selected, its oracle does not run even if installed; when selected but unavailable, it is recorded unavailable. | Test (TC-1977) |
| FR-818-AC-3 | When Lean is explicitly selected and available, each Lean golden file elaborates with no error and no `sorry`. When Lean is not selected, the oracle does not run even if installed; when selected but unavailable, it is recorded unavailable. | Test (TC-1977) |
| FR-818-AC-4 | No FSL crate depends on a TLA+ or Lean library, and the oracles run only as child processes. | Inspection |
| FR-818-AC-5 | `--oracle sany`, `--oracle tlc` and `--oracle lean` independently select only their named oracle; with no `--oracle` option none runs, including when all tools are installed. | Test (TC-1977) |

## Dependencies

- [FR-651](FR-651-generate-tla-and-lean-output.md),
  [FR-815](FR-815-state-what-an-exported-proof-certifies.md),
  [FR-816](FR-816-version-the-tla-and-lean-target-syntax.md).
