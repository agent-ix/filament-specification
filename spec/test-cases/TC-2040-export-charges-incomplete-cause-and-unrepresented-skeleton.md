---
id: TC-2040
title: "Export charges, the incomplete cause and the skeleton of an unrepresented obligation"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-817
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-811
    type: verifies
---

# TC-2040: Export charges, the incomplete cause and the skeleton of an unrepresented obligation

## Description

Verify the `limit-reached` cause of an incomplete export, that shared closure nodes are charged once, that an unrepresented obligation's representable nodes are still written, and the `null` locus of an unlocated node. Scope: FR-817-AC-11 to FR-817-AC-13, FR-811-AC-7 and FR-811-AC-8.

## Test Procedure

1. Export the counter's `Bounded` under `export.steps` 1, then under
   `export.nodes` 1 and `export.steps` 1. For each target, find the least
   `export.nodes` bound C that assembles and count N export definitions in
   that target's text, including a separately written TLA+ `VARIABLES`
   statement as one. Repeat with the step bounds C + N and C + N - 1,
   giving each run a different output path that does not yet exist.
2. For two invariants over one state model, find the least `export.nodes` under which each alone and both together export without stopping `incomplete`.
3. Export `SlowEnough` over `Braking` under `minimum_fidelity` `any`; read its record, text and `name_map`.
4. Read every `target-unrepresentable` cause's `locus` from step 3.
5. Export `SlowEnough` under `any` with `observer` `tlc` and an `output` file in an implementation with no TLC backend, then with `export.nodes` 1 added, then without `observer`.
6. Export the counter's no-initial temporal clause to TLA+, so the conditional prelude is emitted. Count N export definitions in the target text, counting the `CONSTANTS` declaration, each `ASSUME` declaration and the `VARIABLES` declaration separately. Find the least `export.nodes` bound C that assembles, then repeat with `export.steps` C + N and C + N - 1, using different output paths that do not yet exist.

## Expected Results

- Step 1: `incomplete`, `records` `[]`, `cause`
  `limit-reached{limit: steps, value: 1, setting: export.steps}`, exit 22;
  then `limit-reached{limit: nodes, value: 1, setting: export.nodes}`.
  For each target, C + N steps assembles, exit 0, and the written file
  matches the exact UTF-8 bytes of `target_text`. C + N - 1 steps stops
  `incomplete` with `records` `[]` and a step-limit cause carrying
  C + N - 1, exit 22, with no package or target text. The output path
  remains absent and, if reported, `output.bytes_written` is zero.
- Step 2: the value for both is less than the sum of the two single values and at least the greater of them.
- Step 3: the record claims no region; the text holds an `Init` naming `Moving` and the jump to `Stopped`, each with a `name_map` entry; each closure node is named by a cause or a `name_map` entry.
- Step 4: each `locus` is `null` or a region with `start < end`, and `null` exactly for a node with no source-map region.
- Step 5: `refused`, `unsupported_projection`/`unsupported-requested-capability` naming `tlc`, exit 21, no text, package or file; the same with `export.nodes` 1, not `incomplete`; then `assembled`, exit 0.
- Step 6: C + N steps assembles, exit 0, and the written file matches the
  exact UTF-8 bytes of `target_text`. C + N - 1 steps stops `incomplete`
  with `records` `[]` and a step-limit cause carrying C + N - 1, exit 22,
  with no package or target text. Each statement in the contiguous
  conditional prelude is counted as its own export definition. The failed
  run's output path remains absent and, if reported, its
  `output.bytes_written` is zero.
