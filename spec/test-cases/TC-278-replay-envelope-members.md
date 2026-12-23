---
id: TC-278
title: "Replay envelope members"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-323
    type: verifies
---

# TC-278: Replay envelope members

## Description

Show that an FR-323 replay request's `replay` property carries the
`ReplaySource`, the replay target (a function's `QualifiedName`, a frame operation or a state clause's `QualifiedName`), for a function request arguments keyed by
parameter node id, the semantic profile selections, for a function request the failing node's
occurrence key, the proof bounds and declared domains, the trace position
and the `backend` member, and that a non-replay request carries no `replay`
property, per FSL ADR-013 O-25, O-26 and QC-8.
Extend the same owning envelope case for the proposed supplied-phase
request/result amendment, binding FR-323-AC-10..16 without a new TC id.

## Preconditions

- FR-197's `ReplaySource` structural separation (`Witness`/`Input`) exists.
- FR-322 owns the `source_map` occurrence key (`node_id`, `role`, `ordinal`).
- FSL ADR-011 E9: the `replay` facade resolves the selected function by
  `QualifiedName`, the selected frame operation by `object` and `operation`,
  or the selected state clause by its declared name, against the recompiled
  package's declarations.
- Supplied vectors require the reviewed real FSV FR-109 / FSL FR-277
  bounded path and actual QSL-675 typed native mapping before execution is
  qualified. Default vectors use the published `numeric_magnitude_bits`
  default 4096. Decimal waits for IR-718/IR-719 and typed
  integration, while its positive requirement remains mandatory once enabled.

## Test Procedure

Build an FR-323 replay request whose `replay` property carries every named
member, and the mutations that omit one member or supply a non-replay
request. Execute each vector through the real local Rust boundary and read
back the admitted request or refusal.

For the extension below, use the same real typed envelope reader and
runtime result producer, not a schema-only producer or generated-oracle
shortcut. Independently enumerate a qualified supplied fixture's logical
events; do not read the counter under test for the expected sequence. Hold unrelated pre-call and evaluator limits sufficient when
isolating a boundary. Preserve existing RE-01..11 and byte/dependency
precedence from TC-277; no change to original replay member custody.

For RE-19, after removing the injected real reservation denial, start the
retry and its fresh comparison with identical input, admitted environment and
original Cancel. Compare the stop record (the denied attempt carries the
measured request; neither retry nor fresh attempt carries one) and the result
of each; equal Booleans alone do not pass.

## Vectors

| Vector | Mutation | Expected result | Criteria |
| --- | --- | --- | --- |
| RE-01 | A replay request whose `replay` property carries the `ReplaySource`, `function`, parameter-node-id-keyed arguments, semantic profile selections, occurrence key, proof bounds and declared domains, trace position and `backend` member | Admitted; every named member is present | FR-323-AC-6 |
| RE-02 | The same request with its `function` member removed | Refused before consumption | FR-323-AC-6 |
| RE-03 | The same request with an argument keyed by ordinal position instead of parameter node id | Refused before consumption | FR-323-AC-6 |
| RE-04 | The same request with its occurrence key replaced by a bare node id | Refused before consumption | FR-323-AC-6 |
| RE-05 | The same request with its `backend` member removed | Refused before consumption | FR-323-AC-6 |
| RE-06 | The same request with its `ReplaySource` member removed | Refused before consumption | FR-323-AC-6 |
| RE-07 | The same request with its semantic profile selections member removed | Refused before consumption | FR-323-AC-6 |
| RE-08 | The same request with its proof bounds member removed | Refused before consumption | FR-323-AC-6 |
| RE-09 | The same request with its declared domains member removed | Refused before consumption | FR-323-AC-6 |
| RE-10 | The same request with its trace position member removed | Refused before consumption | FR-323-AC-6 |
| RE-11 | A non-replay `NativeRuntimeEnvelope` request | Carries no `replay` property | FR-323-AC-6 |
| RE-12 | Equivalent applicable replay/non-replay requests with explicit complete `limits.supplied` `{numeric_magnitude_bits}`; hold package/input/selection/options fixed and vary B; also hold B fixed | A changed effective B changes request identity, not package identity; B fixed with other inputs fixed retains request identity; existing scalar/population fields and per-argument C/occ units unchanged | FR-323-AC-10 |
| RE-13 | Move `numeric_magnitude_bits` into replay `stage_limits`; omit it from the wire object (incomplete wire object; caller-API omission is RE-14), add `admission_work_units`, `conversion_work_units` or any other unknown member, or use an out-of-u64 value | Misplaced stage setting refuses before stages; incomplete/malformed typed supplied object and every unknown member refuse before consumption; no evaluator/stage/population/default-borrowing fallback | FR-323-AC-10 |
| RE-14 | Request with no supplied phase, and caller-API request omitting B, and a request stating `supplied.numeric_magnitude_bits` 4096 explicitly | No-phase existing request shape remains usable without supplied object; both supplied requests normalize B to 4096 and have the SAME request identity, so an implementation whose identity changes when a value was defaulted fails | FR-323-AC-10 |
| RE-15 | Withdrawn: supplied work-unit accounting was removed. | Withdrawn | - |
| RE-16 | Withdrawn: supplied work-unit accounting was removed. | Withdrawn | - |
| RE-17 | Identical supplied inputs/environment, multiple arguments/nested helper, paired cold/warm caches | Same stop record (B limit, input, storage or capacity); original caller Cancel persists, one initiating owner | FR-323-AC-12 |
| RE-18 | Actual wrong-kind/domain input and original Requested/Deadline cancellation at a deterministic supported helper boundary | Original native typed cause/provenance and actual phase/parameter/locus retained; neither becomes limit/failed predicate; no further event or partial admitted value | FR-323-AC-12 |
| RE-19 | Deny actual fallible worklist reservation; separately trigger checked representation-size overflow; remove allocation denial and compare retry/fresh attempts with identical input/environment/original Cancel | Storage preserves actual measured bytes/additional-elements; capacity distinct from allocation/counter overflow; original native operation/cause retained. The denied attempt carries the measured request and no partial state; the retry yields the same result as the fresh attempt, with no stop record on either | FR-323-AC-12 |
| RE-20 | Mutate supplied context with unexpected value-stop fields or FunctionCall, wrong phase/event/consumed metadata, unknown cause, fabricated native selection or mixed evaluated/pre-call origins | Strict interpretation refuses malformed context; no omission or reinterpretation produces successful admission or a guessed native cause | FR-323-AC-12 |
| RE-21 | Analyze each helper/cause qualification record, omitting one input/work/peak-storage/Cancel/fallible-route/typed-mapping premise at a time; include tiny Decimal [0,100], 1@0, min/max scale 2 and unpublished union negative controls | Missing premise blocks implementation qualification, not a runtime unsupported/invalid/limit/storage error; IR-718/IR-719 plus reviewed typed integration enable mandatory Decimal positive replay, future union needs its owning public baseline | FR-323-AC-13 |
| RE-22 | Supply the existing typed ReplayRefusal::Fault/InternalFault at the conversion stop seam for replay stage and each existing converted-payload/converted-slots/converted-elements/one-converted-argument invariant; pair with ordinary input refusal and genuine evaluated fault | Native Failed/internal-failure result with original stage/invariant/provenance and unavailable replay basis, supplied absent, no fake kernel payload/FunctionCall; pre-call semantic evaluation is absent and no mapping/helper work is reset; evaluated control retains its original typed stop; ordinary input control retains refusal/Inconclusive and its supplied input context. Five-arm-only drop/coercion or evaluated-fault relabelling fails | FR-323-AC-14 |
| RE-23 | Integer-typed supplied fixture, request states `limits.supplied.numeric_magnitude_bits` B, value and interval endpoints at bit length exactly B (B = 64 with value 2^64-1; B = 1 with value 0, since zero has bit length ONE); hold all other bounds sufficient. Run the SAME fixture (same types and values) with B = 4096 stated | Admitted; membership result is the independently expected one and is identical for B = 64, B = 1 and B = 4096 | FR-323-AC-15 |
| RE-24 | Same fixture with the supplied value at B+1 bits, then separately the lower endpoint, then the upper endpoint at B+1 bits with the value within B; and B = 0 with value 0 | Each above-bound operand stops with `value-limit`, `setting: supplied.numeric_magnitude_bits`, `bound: B`, its bit length as `needed`, `unit: bits`, and the named `operand` (`value`, `lower`, or `upper`), in that checking order when several exceed; B = 0 with zero stops with `needed: 1`; the numeric comparison is unperformed and replay is `inconclusive`/`NoValue` | FR-323-AC-15 |
| RE-25 | Rational fixture, B stated: each of the six operands (`value-numerator`, `value-denominator`, `numerator-lower`, `numerator-upper`, `denominator-lower`, `denominator-upper`) in turn at exactly B bits, then in turn at B+1 bits with the other five within B | At exactly B all six admit; at B+1 each stops with the portable `value-limit` record naming `supplied.numeric_magnitude_bits`, `bound: B`, the operand bit length as `needed`, `unit: bits`, and that `operand`, before comparison; a negative numerator is measured by absolute value and zero has bit length one | FR-323-AC-15 |
| RE-26 | Equivalent requests with the same package/input/selection/options: B omitted at the caller API; B stated 4096; B stated 4096 again; B stated 4095; B stated 4097 | Omitted, stated 4096 and restated 4096 have the SAME request identity and the effective wire object carries 4096 (an implementation whose identity changes when the default was applied fails); 4095 and 4097 each differ from it and from each other; package identity is the same in every case | FR-323-AC-15 |
| RE-27 | B omitted at the caller API with an Integer interval type, a Rational domain type, and a type needing neither; compare with B stated 4096 | Omitted B behaves exactly as B = 4096 for all three types: a 4096-bit value admits and a 4097-bit value stops with the AC-15 portable `value-limit` record and `bound` 4096; the type needing no numeric comparison is unaffected. No unsupported outcome exists in the envelope | FR-323-AC-15 |
| RE-28 | Malformed B: -1, 1.5, 18446744073709551616 (above the u64 range), `null`, "64", true, and a missing `numeric_magnitude_bits` in an otherwise complete wire object; and B moved into replay `stage_limits` | Each is a typed input refusal before consumption (the misplaced B under the unknown-stage-setting rule before stages run); no fallback to a default or `integer_bits`; `integer_bits` is unchanged by a stated B | FR-323-AC-15 |
| RE-29 | NORM. Nested type links `Option<Int[0,9]>` and `Sequence<Int[0,9]>`: widen the expected and actual endpoint sets in turn and test each Integer, Rational and Decimal endpoint at B and B+1 bits | At exactly B all admit; at B+1 the first endpoint stops with the portable `value-limit` record naming `supplied.numeric_magnitude_bits`, `bound: B`, the operand bit length as `needed`, `unit: bits`, and that `type-link-` `operand`, before endpoint equality; the type-link helper and its FSV caller make the vector runnable | FR-323-AC-16 |
| RE-30 | A frame counterexample's replay request carrying `frame_operation` `{object, operation}`, no `function`, no `arguments` and no occurrence key | Admitted; the replay target resolves by `object` and `operation` | FR-323-AC-18 |
| RE-31 | RE-30's request with `frame_operation` removed | `invalid_runtime_input`/`missing-member` at `/replay` | FR-323-AC-19 |
| RE-32 | RE-30's request with a `function` member added | `invalid_runtime_input`/`invalid-value` at `/replay/frame_operation` | FR-323-AC-19 |
| RE-33 | RE-32's request with a byte-provision entry removed | `invalid_runtime_input`/`invalid-value` at `/replay/frame_operation`, not the provision refusal | FR-323-AC-19 |
| RE-34 | Withdrawn: the proved-package staleness refusal this vector tested is removed. | Withdrawn | - |
| RE-35 | RE-30's request with: `operation` undeclared; `operation` naming an operation no clause or attempt names (no frame node is emitted for it, FSL FR-105, ADR-017); `object` naming a record value type; `object` naming a subtype that only inherits `operation`; `operation` exposed by two supertypes | `missing_declaration`/`missing-name`; `missing_declaration`/`missing-name`; `invalid_model_binding`/`malformed-declaration`; `invalid_model_binding`/`malformed-declaration`; `ambiguous_declaration`/`ambiguous-name`, each naming the target | FR-323-AC-20 |
| RE-36 | RE-30's request with `arguments` added; then with an occurrence key added | `invalid_runtime_input`/`unknown-member` at `/replay/arguments`; at `/replay/occurrence_key` | FR-323-AC-19 |
| RE-37 | A state-clause counterexample's replay request (an operation's postcondition) carrying `state_clause` naming the clause, no `function`, no `frame_operation`, no `arguments` and no occurrence key | Admitted; the replay target resolves to that postcondition | FR-323-AC-18, FR-323-AC-21 |
| RE-38 | RE-37's request with `state_clause` removed | `invalid_runtime_input`/`missing-member` at `/replay` | FR-323-AC-19 |
| RE-39 | RE-37's request with a `function` member added; then with a `frame_operation` member added instead; then with both `function` and `frame_operation` added (all three members); then the second with a byte-provision entry removed | `invalid_runtime_input`/`invalid-value` at `/replay/state_clause` for each, the fourth not the provision refusal | FR-323-AC-19 |
| RE-40 | RE-37's request with `arguments` added; then with an occurrence key added | `invalid_runtime_input`/`unknown-member` at `/replay/arguments`; at `/replay/occurrence_key` | FR-323-AC-19 |
| RE-41 | RE-37's request with `state_clause` naming an undeclared clause; then naming a function of the package; then naming an invariant and, separately, a precondition | `missing_declaration`/`missing-name`; `missing_declaration`/`missing-name`; admitted, resolving to that invariant and that precondition | FR-323-AC-21 |
| RE-42 | RE-01's request with its occurrence key removed; then also with a byte-provision entry removed | `invalid_runtime_input`/`missing-member` at `/replay/occurrence_key` for each, the second not the provision refusal | FR-323-AC-22 |
| RE-43 | A request selecting `{file, equality}` over the `Pick` package and its `equality.json` | Admitted with that file's equality rows; the `synthesis` member `{"declaration": "Pick"}` gives `candidate` 7, exit 0 | FR-323-AC-49 |
| RE-44 | RE-43's request with `equality` removed | `invalid_package`/`missing-file` at `/request/package/equality`, exit 20, no member run | FR-323-AC-49 |
| RE-45 | `{directory, equality}`; then `equality` the number 7 on the file form | `invalid-request` naming `package.equality`, before any selected file is opened | FR-323-AC-49 |
| RE-46 | `{file}` alone over FSL FR-1039-AC-1's `half` package (`-7 div 2` under `floor`), which holds no equality decision, with the `call` `half` | Admitted; `-4`, exit 0 | FR-323-AC-49 |

## Expected Results

RE-01 finds every QC-8 replay member present on a well-formed replay
request. RE-02 through RE-10 find each of the nine named `replay` members
refused before consumption when it is missing or malformed, in turn. RE-11
finds the `replay` property entirely absent from a non-replay request.

RE-30 is admitted; RE-31, RE-32 and RE-36 refuse the member shape with their stated code and locus, RE-33 shows the member refusal before the byte-provision rule, and RE-35 each resolution outcome of FR-323-AC-20.

RE-37 is admitted; RE-38, RE-39 and RE-40 refuse the state-clause member
shape with their stated code and locus, the last case of RE-39 before the
byte-provision rule, and RE-41 shows each resolution outcome of FR-323-AC-21.

RE-43 and RE-46 are admitted; RE-44 refuses the missing witness with
`invalid_package`/`missing-file` and RE-45 the member shape with
`invalid-request`, as FR-323-AC-49 states.
RE-12..14, RE-17..20 and RE-23..29 require the complete typed request/result forms and distinct
pre-call provenance of FR-323, with unchanged canonical contract_version,
closed evaluated accounting record, byte provision/dependency precedence
and zero semantic consumption for pre-call stops. Actual input/cancel/
storage/capacity causes remain native typed causes, not messages or invented
catalog variants. RE-21 is Analysis evidence bound to FR-323-AC-13, not a
claimed runnable unsupported-result trace. Capability/mapping
prerequisites are not discharged by authored shapes.
The unchanged QSL-503 full Tree and evaluator parity controls remain owned
by FSL TC-830/831/906 and cannot be replaced by this envelope case.
RE-22 verifies the existing native fault route OUTSIDE the five supplied
causes: it is not a new kernel cause, new API or a claim that ordinary inputs
can reach an invariant break. Compare original typed accessors/payloads, not
display strings. Fault transport qualification still needs the actual native
binding; a missing binding blocks qualification, not a fabricated outcome.

## Status

The supplied-phase extension RE-12..14, RE-17..29 is PROPOSED, PLANNED/UNRUN and
independently unreviewed. No new fixture implementation, native helper,
reader qualification or test pass is claimed.
