---
id: TC-426
title: "Limit outcomes name the limit, its value and its setting"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-460
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-461
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-323
    type: verifies
---

# TC-426: Limit outcomes name the limit, its value and its setting

## Description

For each stage, drives an input past a default limit, checks what the outcome
names, and reruns it with that limit raised through each entry point.
Planned.

## Test Procedure

| Row | Input | Expected | AC |
| --- | --- | --- | --- |
| LS-01 | For each stage limit, an input one unit over its published default | `stage_limit_exceeded` naming the stage, the counter, the configured bound, the count the denied charge would have reached, the locus where known and the setting name; the rendered diagnostic states each of them | FR-460-AC-5, FR-461-AC-1 |
| LS-02 | LS-01's input rerun with that limit raised to fit it through the library setter and through `--limit <name>=<value>` where the operation exposes it; for a replay, use `stage_limits` only for a setting replay consumes | Each accepted rerun succeeds with the same result or verdict; a replay does not have to accept a setting for an operation it does not perform | FR-461-AC-2 |
| LS-03 | A replay request whose `stage_limits` raises `s1.tokens` and `s3.nodes` above their defaults, over a source that needs both raised | The replay recompiles under the raised values and reproduces the proving run's verdict | FR-461-AC-3, FR-323-AC-8 |
| LS-04 | A replay request naming no `stage_limits` entry for `s3.nodes` | The recompile runs S3 at the published default of `s3.nodes` | FR-323-AC-8 |
| LS-05 | `--limit s9.widgets=5`, `--limit s3.depth=5` and a replay `stage_limits` entry `s3.depth` | Each refuses before any stage runs, naming the argument | FR-461-AC-4, FR-323-AC-8 |
| LS-06 | A function call that exhausts its `ScalarLimits` `work_units` budget; and a request carrying `ScalarLimits` and `PopulationAdmissionLimits` whose population admission exhausts its own `work_units` | The call settles `incomplete` naming the `work_units` counter and the setting `accounting.work_units`, and rerun with `accounting.work_units` raised through each entry point it completes; the admission stop names `admission.work_units`, and raising only `accounting.work_units` leaves it stopped | FR-461-AC-5 |
| LS-07 | A model-check item over a state graph one state larger than its `model_check.max_states` limit | The item settles `incomplete` naming the state-count limit, its value and the setting `model_check.max_states`; rerun with `model_check.max_states` raised through the library setter and the analysis operation's `--limit`, the item finishes with the same verdict each time | FR-461-AC-6 |
| LS-07a | A fixed-work task item with `temporal.limits.max_check_work` omitted, explicitly 100000, explicitly a positive admitted value above 100000, and zero; apply the corresponding library limit and analysis `--limit zone_check.max_check_work=<n>` values | Omission selects 100000 and matches the explicit-100000 outcome. Each positive explicit bound is used as supplied; zero refuses before proof work. Exhaustion names `max_check_work`, its effective value and `zone_check.max_check_work`; the task-product expansion and plan-search checker bounds retain their own effective values | FR-461-AC-15 |
| LS-08 | Backend-provider positive vector `limit-reached-accounting-setting` (an exact probabilistic item stopped by its evaluation meter: a `LimitReached` cause with `limit` `work_units` and `setting` `accounting.work_units`) and its adverse vector `limit-reached-bare-accounting-counter` (`setting` the bare `work_units`) | The positive validates; the adverse fails the provider schema at `/results/0/cause/setting` | FR-461-AC-8 |
| LS-09 | The closed event-kind table in `value-accounting.md` and the independent `value-accounting-stop-vectors.json` schedule, including a mutated unknown event and former-format stop | Every positive vector event is declared by the table; the unknown event and former format are refused before execution | FR-461-AC-9, FR-461-AC-10 |
| LS-10 | The `ScalarLimits` counter vocabulary in `filament.value.accounting/v2` and `value-accounting-limit-kind-vectors.json`, then a misspelled counter and one-sided list change | Counter spellings and field order match the published list; a misspelling is not admitted as a counter | FR-461-AC-11 |
| LS-11 | `--limit statistical.workers=4` on a statistical item; then `--limit statistical.workers=0` | The request carries `workers` 4 and no limit row or `limit-reached` outcome names `statistical.workers`; the 0 value refuses with `invalid_runtime_input`/`invalid-value` | FR-461-AC-12, FR-408-AC-16 |
| LS-12 | For every exact setting in FR-323-AC-8's accepted `stage_limits` inventory, make a separate replay request with that one entry set to a sentinel bound; also make separate requests for every registered setting absent from that inventory, `replay.input_bytes`, an unknown name and a depth name. | Every accepted entry (the three certificate-check names only for a replay with a zone certificate, LS-13) decodes, changes only its corresponding recompile-stage, package-emission, accounting or replay-checker bound to the sentinel, and leaves all other accounting members at their explicit `accounting_limits` values and all other bounds at their published defaults; `replay.input_bytes` is not a wire entry. Every absent, unknown or depth entry refuses before replay work as `invalid_runtime_input`/`unknown-member` and names the exact entry. No registered setting is silently ignored. | FR-461-AC-3, FR-461-AC-13, FR-461-AC-14, FR-323-AC-8 |
| LS-13 | A `ModelGraph` replay request whose evidence carries a valid zone certificate, with `certificate_check.max_certificate_bytes` 1; then with the bound at the bytes the check charges; then with `certificate_check.max_working_bytes`; then a function replay with `certificate_check.max_certificate_bytes` | At 1 the replay settles `Stopped` naming `max_certificate_bytes`, 1 and `certificate_check.max_certificate_bytes`, as the direct check does; at the charged bytes it reproduces; `max_working_bytes` and the function replay's entry refuse before replay work naming the entry | FR-461-AC-16, FR-461-AC-14, FR-323-AC-8 |
| LS-14 | A funded runtime snapshot needing two retained reservations of B1 and B2 bytes, with `projection_bytes` set to B1 + B2; repeat with the limit set to B1 + B2 - 1 and with zero. Separately, run an FSL native call with `call.accounting.projection_bytes` omitted; run a replay with `accounting_limits.projection_bytes=A` and no stage override; then repeat with `stage_limits.accounting.projection_bytes=B` | At the exact cumulative bound both field and snapshot maps retain all requested fields; below the bound, `projection-retention` returns a `limit-denied` stop with `counter: projection_bytes`, `setting: accounting.projection_bytes`, consumed B1, next charge B2 and the complete paid snapshot before the second reservation. The first projection remains complete, no partial second map is exposed, and the meter is unchanged by the denied charge; zero admits no positive-byte reservation. The omitted native-call member resolves to `u64::MAX`; replay uses A without an override and B with the override before meter construction | FR-461-AC-17 |
| LS-15 | Independently replay each v2 accounting case in `value-accounting-stop-vectors.json`, including zero, exact fit, budget denial, simultaneous counter denial and cancellation after a committed grant | The observed paid prefix, first denied event, pending cancellation event/location and counter equal the vector. Simultaneous denial follows the eleven-counter field order. Unknown-format behavior is asserted separately by the NativeRuntime v2 format test. | FR-461-AC-18 |
| LS-16 | The ratified `integer_power` worked vectors in `value-accounting-stop-vectors.json`, including ordinary/bulk boundaries, the 64×64 phase totals, the S denial before work/allocation, exponent-width SizeOverflow and cancellation at kernel entry after the bulk grant prefix | The vector file identifies the normative schedule as ratified in STD-794; each supplied boundary/total matches the power formula, only existing event kinds are used, the denied initial S grant is an `evaluation.span` at the body root and starts no work or allocation, SizeOverflow starts neither, and cancellation retains paid grants with no synthetic debit. | FR-461-AC-19 |
| LS-17 | For the provisional composite preparation schedule, exercise record inputs at `C=n+m` 256/257, `B=32*n+64` 512/513, identity envelope `U` 256/257, nested `ValueType` census, and map task stacks at the 512-byte capacity boundary | The `value-accounting.md` formulas and ordered gates hold: census size gates precede inspection; `CompositeCapacity` precedes corresponding `CompositePrepare` blocks; identity/text-byte comparisons and callbacks begin only after their pregrant; constructor slots and nested `ValueType` nodes each have their preceding `evaluation.collection-visit`; nested order is census gate, optional census grants, scalar-bit gate, visit, then `U` pregrant; map task workspace is `32*task_count` and capacity is granted before allocation. The descriptor uses the existing event kinds and the document remains explicitly provisional pending STD-794 review. | FR-461-AC-20 |

## Expected Results

Every limit outcome tells the caller which setting to raise and by how much,
the same name raises the same limit at every entry point, and an unknown or
depth setting name never reaches a stage.
