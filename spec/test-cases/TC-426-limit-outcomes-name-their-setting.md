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
| LS-06 | A value-limit stop at an operand and at a result, plus an independent population-admission bound | Value stops name the configured value setting, bound and needed size in the portable shape; the independent admission stop retains its owner-specific limit and traversal order | FR-461-AC-5 |
| LS-07 | A model-check item over a state graph one state larger than its `model_check.max_states` limit | The item settles `incomplete` naming the state-count limit, its value and the setting `model_check.max_states`; rerun with `model_check.max_states` raised through the library setter and the analysis operation's `--limit`, the item finishes with the same verdict each time | FR-461-AC-6 |
| LS-07a | A fixed-work task item with `temporal.limits.max_check_work` omitted, explicitly 10000000, explicitly a positive admitted value above 10000000, and zero; apply the corresponding library limit and analysis `--limit zone_check.max_check_work=<n>` values | Omission selects 10000000 and matches the explicit-10000000 outcome. Each positive explicit bound is used as supplied; zero refuses before proof work. Exhaustion names `max_check_work`, its effective value and `zone_check.max_check_work`; the task-product expansion and plan-search checker bounds retain their own effective values | FR-461-AC-15 |
| LS-08 | A backend-provider semantic value-limit stop, physical workspace and storage stops, plus adverse records that attach semantic `cause`/`needed` fields to physical stops or use a physical stop as a value-limit cause | The semantic stop validates with setting, bound, semantic `needed` size and unit; workspace/storage stops validate under top-level `Physical` with nested `PhysicalStop` `class`, `setting`, byte `bound` and `requested`; mixed or misclassified records fail the provider schema | FR-331-AC-80 |
| LS-09 | The provider schema and native stop catalog, including all closed stop variants and their portable fields | Schemas and catalog expose no per-operation charge-point list; configured stops include the source location and route position when applicable | FR-461-AC-9, FR-461-AC-10 |
| LS-10 | The complete-value and conformance schemas, plus value-limit vectors | Exactly eight semantic value settings are accepted; no generic work, result or projection counters are accepted | FR-461-AC-11 |
| LS-11 | `--limit statistical.workers=4` on a statistical item; then `--limit statistical.workers=0` | The request carries `workers` 4 and no limit row or `limit-reached` outcome names `statistical.workers`; the 0 value refuses with `invalid_runtime_input`/`invalid-value` | FR-461-AC-12, FR-408-AC-16 |
| LS-12 | For every exact setting in FR-323-AC-8's accepted `stage_limits` inventory, make a separate replay request with that one entry set to a sentinel bound; also make separate requests for every registered setting absent from that inventory, `replay.input_bytes`, an unknown name and a depth name. | Every accepted entry (the three certificate-check names only for a replay with a zone certificate, LS-13) decodes and changes only its corresponding recompile-stage, package-emission or replay-checker bound to the sentinel; all other bounds retain their explicit request values or published defaults. `replay.input_bytes` is not a wire entry. Every absent, unknown or depth entry refuses before replay work as `invalid_runtime_input`/`unknown-member` and names the exact entry. No registered setting is silently ignored. | FR-461-AC-3, FR-461-AC-13, FR-461-AC-14, FR-323-AC-8 |
| LS-13 | A `ModelGraph` replay request whose evidence carries a valid zone certificate, with `certificate_check.max_certificate_bytes` 1; then with an adequate byte bound; then with separate `certificate_check.max_rank` and `certificate_check.max_working_bytes` entries; finally a function replay with `certificate_check.max_certificate_bytes` | At 1 the replay settles `Stopped` naming `max_certificate_bytes`, 1 and `certificate_check.max_certificate_bytes`, and certifies nothing. The adequate byte bound admits the certificate. `max_rank` and `max_working_bytes` refuse before replay work naming the exact entry. The function replay's certificate entry also refuses before replay work | FR-461-AC-16, FR-461-AC-14, FR-323-AC-8 |
| LS-14 | A funded runtime snapshot requiring two retained reservations of B1 and B2 bytes; repeat with a storage cap below their total and with zero | The exact cap permits both reservations; below the cap the second reservation is denied before growth, the first remains complete and no partial second snapshot is exposed; each reservation is released when its owner is dropped | FR-461-AC-17 |
| LS-15 | For each of the eight value settings, omit the caller override and record the selected published default; exercise semantic operands/results at the bound and one above it, raw text input at and above its byte limit, normalized text at and above its scalar limit, and a reader input one byte/node above its intake bound | Every default is finite and identical across entry points; admitted values at the bound complete, the first value above it returns the portable setting/bound/needed stop, and byte/node readers refuse before constructing the oversized input | FR-461-AC-10, FR-461-AC-11 |
| LS-16 | Evaluate `(16 * 16) / 16` under `integer_bits: 8`, then under `integer_bits: 9`; separately admit the exact operands and result while giving the operation the smallest workspace grant that fits | At 8 the language-level multiplication boundary stops with exact `needed.size: 9`, even though division would return 16; at 9 the result is 16. A backend's bounded workspace choice does not change the semantic stop or completed value | FR-461-AC-10 |
| LS-17 | A `native-replay/1` request with each of `stage_limits: {"s1.work_units": 1}`, `stage_limits: {"i2.steps": 1}` and `stage_limits: {"i2.work_units": 1}` separately, against a package/source fixture that records accesses | Each request refuses `invalid_runtime_input`/`unknown-member`, naming the exact supplied entry before any package or source access; none is accepted as a replay limit | FR-323-AC-8, FR-461-AC-4, FR-461-AC-14 |

## Expected Results

Every limit outcome tells the caller which setting to raise and by how much,
the same name raises the same limit at every entry point, and an unknown or
depth setting name never reaches a stage.
