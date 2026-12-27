---
id: FR-461
title: "Name the limit, its value and its setting in every limit outcome"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-460
    type: references
  - target: ix://agent-ix/filament-specification/FR-272
    type: references
  - target: ix://agent-ix/filament-specification/FR-408
    type: references
  - target: ix://agent-ix/filament-specification/FR-300
    type: references
  - target: ix://agent-ix/filament-specification/FR-301
    type: references
  - target: ix://agent-ix/filament-specification/FR-323
    type: references
---
# FR-461: Name the limit, its value and its setting in every limit outcome

## Description

When a stage or an analysis engine reaches a configured limit, the
implementation SHALL report the limit, its value and the one setting name that
raises the limit at each entry point that exposes and consumes that bound.

## Inputs

A stage's or an engine's configured limits, given through the library limits
type, a replay request's `stage_limits` when replay consumes that setting, or
the CLI's `--limit <name>=<value>` option when the operation exposes it, and
the input or search position that reached a bound.

## Outputs

A `stage_limit_exceeded` refusal (FR-272), an `incomplete` execution outcome
or an `incomplete` engine item that names the limit, its value and its
setting.

## Behavior

1. **The outcome names three things.**
   - The limit: its stage or engine and its counter, for example the S3 node
     count or the model checker's state count.
   - Its value: the configured bound in force and the measured size or count
     that did not fit.
   - Its setting: the name by which a caller raises it.

   The locus is the one FR-272 retains for the cause. This requirement
   defines the count; an engine's stop record exposes it where the owning
   requirement says so (FR-399 for the model checker's hyper limits), and the
   settled `limit-reached` cause names the limit, its value and its setting.
2. **One setting name per limit.** Every configurable stage limit has one
   stable dotted name: the stage, a dot and the counter, for example
   `s1.tokens`, `s3.nodes`, `s3.work_units` or `intake.input_bytes`. The
   counter names a resource (bytes, logical storage, tokens, nodes, edges, occurrences,
   diagnostics, work units or rational bits), never a depth (FR-460).
   A byte-emitting lifecycle operation names its output-byte budget with the
   operation name and the `output_bytes` counter, for example
   `format.output_bytes`. The budget counts every byte the operation would
   return, including formatting whitespace, comments and a terminating
   newline where the operation emits one.
3. **One name at every entry point that consumes the limit.** The same name
   raises the same limit:
   - in the library, through the limits type's setter for that limit
     (FR-300);
   - in a replay request, as a `stage_limits` entry only when that replay
     consumes the setting, under the admission rule in Behavior 4 (FR-323);
   - on the CLI, as `--limit <name>=<value>` (FR-301).
4. **Entry points accept only the settings they consume.** The library and
   CLI accept a setting only where the operation exposes the corresponding
   bound. A replay request's `stage_limits` carries the FR-460/FR-461 settings
   needed by its recompile, including `emit.output_bytes` for the checked
   package emission, and the replay-consumed checker settings
   `model_check.max_states`, `model_check.max_transitions` and
   `model_check.max_automaton_states`; a `ModelGraph` replay whose evidence
   carries a zone certificate also carries `certificate_check.max_certificate_edges`,
   `certificate_check.max_certificate_bytes` and `zone_check.max_check_work`,
   the bounds of its re-check of that certificate, and a re-check that reaches
   one settles `Stopped` naming the limit, its value and that setting. Each accepted entry sets that bound for
   the recompile or replay checker that consumes it. A setting unavailable to
   replay, including any other engine-only setting, is refused by name before
   replay work; it is not silently ignored or treated as an alias for a
   setting the replay does consume. Unknown names and depth names are refused
   before any stage runs and name the argument (FR-301).
5. **Engine limits use the same rule.** Every member of an analysis engine's
   limits type is a limit under this requirement: the model checker, the
   statistical and exact probabilistic engines, the zone checker, the
   certificate checkers, the scheduler, and the window, sample-step and time
   budgets. Its setting name is the engine's name, a dot and the member, for
   example `model_check.max_states`, `statistical.max_samples` or
   `zone_check.max_symbolic_states`, and the tick monitor's
   `monitor.max_event_rate` and `monitor.max_activations` (FR-487).
   The FR-418 task-product certificate checker and the exhaustive
   refined-region proof pass use `zone_check.max_check_work`, an unsigned
   64-bit integer of at least 1 counting work units, whose published default
   is 10000000 work units. A task item's omitted
   `temporal.limits.max_check_work` selects that default; an explicit positive
   value admitted by the entry point sets the effective bound as supplied,
   including a value above 10000000. A library limits value and the analysis
   operation's `--limit zone_check.max_check_work=<n>` use the same allocation.
   This bound is independent of the task-product expansion bound
   `task_product.max_steps` (FR-415).
   `i2.steps` and `i2.work_units` are not settings. A `--limit` argument using
   either name refuses as an unknown setting before any stage runs and names
   the exact argument. The I2 reader retains its input-byte, node, edge,
   occurrence, diagnostic and native-join storage limits (FR-323).
   The simulator (FR-181 "Simulation bounds and their published defaults") has `simulation.max_steps`, default 16,777,216 (2^24), and `simulation.samples`, default 1, beside `explore.states` (default 10,000,000) and `identity.input_bytes` (default 16,777,216) for its state count and state-key bytes. The list of counters is open: each engine's limits
   type defines its members, and each member has exactly one setting name. An
   engine item that stops at a limit settles `incomplete` and names the limit,
   its value and its setting, and the same name raises it at each entry point
   that executes that engine. Replay accepts only the replay-checker settings
   Behavior 4 names. One outcome is not a configurable limit: FR-487's `atom_projection`
   (an atom with no admitted projection) has no raising setting and no CLI or
   library setter; its `value` is the denied atom's identity and its `setting`
   names the remedy, the plan-declared capture binding, so Behavior 3 and 4 do
   not apply to it.
   The statistical worker count `statistical.workers` (FR-408 "Workers") is a resource choice, not a limit: it takes no limit row and no limit name, and no limit outcome names it. It is a request setting that the library and analysis operation's `--limit statistical.workers=<n>` accept as a positive integer and the analysis request carries as the statistical request's `workers`; the value 0 is refused with `invalid_runtime_input`/`invalid-value` (FR-408-AC-16). Replay does not run a statistical request and does not carry this setting. The other worker counts are not registered here.
6. **Value stops name the bound they reached.** A value stop names its cause,
   setting, configured bound, needed size and unit, together with the
   operation's source location and call stack and the route's search position
   when one exists. Value-limit settings apply independently to semantic
   operands and results. Storage reservations have their owning byte setting;
   stage-owned visit counts and engine search bounds retain their own dotted
   settings under Behaviors 2 and 5. Deadline and cancellation stops preserve
   their source and do not claim a semantic verdict.
7. **Rendering.** A rendered limit diagnostic states the limit, the
   configured value, the count reached, the locus and the setting, for
   example: S3 node limit 100000 reached (100001) at `f`; raise it with
   `--limit s3.nodes=<n>` or the request's `stage_limits` entry `s3.nodes`.
   The typed cause, not the text, carries the classification.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-461-AC-1 | A `stage_limit_exceeded` outcome carries the stage, the counter, the configured bound, the count the denied charge would have reached, the locus where known and the setting name, and its rendering states each of them. | Test (TC-426) |
| FR-461-AC-2 | For each stage limit, an input that exceeds its default is rerun with that limit raised through the library setter and through `--limit <name>=<value>` where those entry points expose it; for each setting replay consumes, the corresponding replay request's `stage_limits` entry raises the recompile or replay bound and the replay succeeds with the same verdict. | Test (TC-426) |
| FR-461-AC-3 | During replay, each `stage_limits` setting permitted by FR-323-AC-8 is applied only to the recompile stage, package emission or replay checker that consumes it; a consumed bound with no entry runs at its published default. This criterion applies only where the selected stage or checker consumes the setting; an entry outside FR-323-AC-8 refuses under FR-461-AC-14. | Test (TC-426) |
| FR-461-AC-4 | An unknown setting name, or a setting name naming a depth, given to `--limit` or to a replay request's `stage_limits` refuses before any stage runs and names the argument. In particular, `--limit i2.steps=1` and `--limit i2.work_units=1` each refuse as unknown settings and identify the supplied setting name. | Test (TC-426, TC-1955) |
| FR-461-AC-5 | A portable value stop names its value-limit setting, bound, needed size and unit; a storage stop names its owning byte setting and bound; neither stop exposes work consumption or a charge record. Raising a configured value or storage bound through an entry point that exposes it admits the same value when it fits. | Test (TC-426) |
| FR-461-AC-6 | An analysis engine item stopped at an engine limit, such as the model checker's state count, settles `incomplete` naming the limit, its value and its dotted setting name, such as `model_check.max_states`; raising that setting through the library setter and the analysis operation's `--limit` entry lets the same item finish. This does not require replay to rerun the analysis engine item. | Test (TC-426) |
| FR-461-AC-7 | A byte-emitting lifecycle operation with an `output_bytes` limit reports the operation's `*.output_bytes` setting when the next emitted byte would exceed the configured bound, returns no partial output, succeeds at the exact output length including its terminating newline, and accepts the same bound through its typed limits field and the CLI settings operation. | Test (TC-930) |
| FR-461-AC-8 | A provider value stop carries the portable cause, setting, bound, needed size and unit; it does not accept a generic work counter, result counter, projection-byte counter or charge-point field. | Test (TC-426) |
| FR-461-AC-9 | The eight published value-limit settings are `integer_bits`, `decimal_digits`, `scale_expansion`, `text_input_bytes`, `text_scalars`, `normalized_scalars`, `unit_edges` and `value_occurrences`; no cumulative value-work or retained-result counter is part of the set. | Test (TC-426) |
| FR-461-AC-10 | For each value limit, the operation checks applicable semantic operands and results at their language-level boundary; a fused expression checks each operation in source order and a stop identifies the first failing operation's setting and unit. | Test (TC-426) |
| FR-461-AC-11 | Value-limit defaults are finite and practical; external input readers check byte and node limits while decoding, before constructing the corresponding values. | Test (TC-426) |
| FR-461-AC-12 | When the CLI is given `--limit statistical.workers=4` for an analysis operation, the statistical request carries `workers` 4 and no limit row or `limit-reached` outcome names `statistical.workers`; given `--limit statistical.workers=0` it refuses with `invalid_runtime_input`/`invalid-value`. | Test (TC-426) |
| FR-461-AC-13 | For every setting listed in FR-323-AC-8, a replay request's `stage_limits` entry changes only the corresponding recompile-stage, package-emission or replay-checker bound and preserves the supplied value; every other bound without an entry retains its published default. `replay.input_bytes` is supplied to the replay reader separately and is not a `stage_limits` entry. | Test (TC-426) |
| FR-461-AC-14 | A replay request whose `stage_limits` contains an engine-only setting replay does not consume, such as `exact_prob.max_states` or, for a replay with no zone certificate to re-check, `certificate_check.max_certificate_bytes`, or a setting unavailable to replay, such as `format.output_bytes`, refuses before replay work and names the exact entry; it does not silently ignore the entry or substitute a different bound. | Test (TC-426) |
| FR-461-AC-15 | A task item omitting `temporal.limits.max_check_work` uses 10000000 work units; explicitly setting 10000000 gives the same effective bound and outcome. An explicit positive bound admitted by the library limits type, the task request or the analysis operation's `--limit zone_check.max_check_work=<n>` is used as supplied, including a value above 10000000, and zero is refused before proof work. A stop at this bound names `max_check_work`, its effective value and `zone_check.max_check_work`; changing it does not change `task_product.max_steps`. | Test (TC-426) |
| FR-461-AC-16 | A `ModelGraph` replay whose evidence carries a valid zone certificate, with `certificate_check.max_certificate_bytes` 1 in its `stage_limits`, settles `Stopped` naming the limit `max_certificate_bytes`, the value 1 and the setting `certificate_check.max_certificate_bytes`, as the direct check under the same bound does, and certifies nothing; with the bound at the bytes the check charges it reproduces, and with `certificate_check.max_working_bytes` or `certificate_check.max_rank` in `stage_limits` it refuses before replay work naming the entry. | Test (TC-426) |
| FR-461-AC-17 | A runtime snapshot owner reserves the required byte capacity before growing a projected value and releases it when the value is dropped. At the exact byte bound the snapshot completes; one byte below it returns a storage stop before the reservation and exposes no partial snapshot. | Test (TC-426 LS-14) |

## Dependencies

- [FR-460](FR-460-bound-every-stage-by-resource-limits.md) owns the rule that
  every limit is a resource limit with a published default.
- [FR-272](../../objects/foundation/FR-272-typed-diagnostic-cause.md) owns the
  `stage_limit_exceeded` causes and payload names, including `setting`.
- [FR-300](../tooling/FR-300-expose-rust-lifecycle-api.md),
  [FR-301](../tooling/FR-301-expose-complete-cli.md) and
  [FR-323](../../objects/interfaces/FR-323-native-runtime-envelope.md) own the
  three entry points.

- QSL-673 specifies the formatter instance of this contract as
  `format.output_bytes` and its typed `FormatLimits.output_bytes` field.

## References

- Linear STD-143; FSL ADR-030 D-3.
