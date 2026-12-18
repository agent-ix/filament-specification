---
id: TC-185
title: "Exact decimal semantics"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-140
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-149
    type: verifies
---

# TC-185: Exact decimal semantics

## Description

Evaluate exact, rounded and unrepresentable decimal vectors without binary-float intermediates.

## Test Procedure

Select language `ix:native`, edition `1-draft`, and the
`filament.value.complete/v1` definition through
[`value-complete.md`](../../proposals/filament-v1/definitions/value-complete.md).
Represent each decimal as `(coefficient, scale)` and
run the following vectors through the real local Rust boundary without a binary
floating-point conversion:

| Vector | Operation and domain | Expected value/disposition |
| --- | --- | --- |
| D01 | Compare `(10,1)` with `(100,2)` | equal normalized values `(1,0)`; provenance retains both source pairs |
| D02 | `(125,2) + (75,2)` | exact `(2,0)` with no loss |
| D03 | Round `(25,1)` and `(-25,1)` to scale zero | `exact`: `refused { code: inexact_decimal, cause: nonzero-discarded-digit }`; `toward-zero`: `2,-2`; `toward-positive`: `3,-2`; `toward-negative`: `2,-3`; `nearest-even`: `2,-2`; `nearest-away`: `3,-3`; each success carries `{ exact_numerator: 5|-5, exact_denominator: 2, rounded_coefficient: <tabled>, rounded_scale: 0, mode: <selected> }` |
| D04 | Divide `(1,0)` by `(8,0)` into scale three | exact `(125,3)` |
| D05 | Divide `(1,0)` by `(3,0)` into scale two | `exact`: `refused { code: inexact_decimal, cause: nonzero-discarded-digit }`; `nearest-even`: `(33,2)` plus `{ exact_numerator: 1, exact_denominator: 3, rounded_coefficient: 33, rounded_scale: 2, mode: nearest-even }`; the loss carries the mathematical value `1/3`, not the coefficient-space intermediate `100/3` |
| D06 | Divide by normalized zero | undefined with no decimal value or loss record |
| D07 | Round `(25,1)` using `nearest-away` into coefficient domain `[-2,2]`, scale zero | `refused { code: decimal_out_of_domain, cause: outside-domain }` after rounding because coefficient `3` is outside the domain; no value |
| D08 | Admit normalized coefficients `-2` and `2`, then attempt `-3` and `3` in domain `[-2,2]` | endpoints succeed; one-below/one-over each return `refused { code: decimal_out_of_domain, cause: outside-domain }` |
| D09 | Run D05 with `ScalarLimits { integer_bits: 8, decimal_digits: 3, scale_expansion: 2, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 2, work_units: 1, result_units: 1, projection_bytes: 1 }`; then set `result_units: 0` | the first run returns `(33,2)` with loss `1/3`; decimal scaling, arithmetic and rounding use the enclosing `evaluation.span`, with the stated integer-bit, decimal-digit and scale-expansion checks. With no result capacity, `result-retention` is denied and the result is incomplete without a decimal or loss record. |
| D10 | Type-check `Decimal[3,2;0,0;exact]`, `Decimal[0,9;2,1;exact]` and `Decimal[0,9;0,4294967296;exact]`; then `Decimal[2,2;1,1;exact]` and `Decimal[0,9;0,4294967295;exact]` | the first three each return `refused { code: ill_typed }`; the last two are well formed |
| D11 | Admit `(1,0)`, `(11,1)`, `(1000,3)` and `(9999,2)` into `Decimal[0,10000;2,2;exact]`; `(100,0)` and `(9999,2)` into `Decimal[0,9999;2,2;exact]`; `(1,3)` into `Decimal[-9,9;0,2;exact]` | `1` (`c* = 100`), `1.1` (`c* = 110`), pre-normalized `(1000,3)` (value `1`, `c* = 100`) and `99.99` (`c* = 9999`) are members; `100` refuses in `[0,9999]` because `c* = 10000` exceeds `hi` only after lifting to scale 2, while `99.99` is a member; `0.001` refuses because `s* = 3 > 2`; equal values always have equal membership |
| D12 | Divide `(1,0)` by `(3,0)` into `Decimal[-1000,1000;0,2;nearest-even]`, then into `Decimal[-10,10;0,2;nearest-even]` | first: `(33,2)` with loss `1/3`; second: rounded `(33,2)` refuses on coefficient and is never re-rounded to `(3,1)` |
| D13 | Evaluator-boundary vector (retained operand `(150,2)` is not a member of the scale-0 result type; the corresponding FSL source expression `decimal(150,2) * decimal(2,0)` in a function returning either result type is not expressible: type checking refuses `ill_typed`/`type-mismatch` before evaluation; D26 is its source-admitted counterpart): multiply `(150,2)` by `(2,0)` into `Decimal[-9,9;0,0;toward-zero]` and into `Decimal[-9,9;0,0;exact]` with `integer_bits: 10`, `decimal_digits: 4`, `value_occurrences: 2`, `work_units: 1` and one result unit; then use `work_units: 0`; then restore work and set `integer_bits: 9` | both evaluator-boundary modes return `(3,0)` with no loss; discarded `00` digits require no rounding. At W=0 the enclosing span is denied. With `integer_bits: 9`, the existing S check denies the multiplication before a value is exposed. Both incomplete outcomes carry the v2 stop descriptor. |
| D14 | Run D05 `exact` into `Decimal[-1000,1000;0,2;exact]` with the size limits of D09, first with `work_units: 1`, then `work_units: 0` | at W=1, exact conversion refuses for nonzero discarded digits without a rounded value; at W=0, the enclosing span is denied and the outcome is incomplete with the v2 stop descriptor |
| D15 | Divide `(1,0)` by `(0,3)` into `Decimal[-1000,1000;0,2;nearest-even]` with the size limits of D09; first `work_units: 1`, then `work_units: 0` | at W=1, division by zero is undefined after the scalar span; at W=0, the span is denied and the outcome is incomplete with the v2 stop descriptor |
| D16 | Run D07 with `ScalarLimits { integer_bits: 5, decimal_digits: 2, scale_expansion: 0, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 1, work_units: 1, result_units: 0, projection_bytes: 0 }`; then `work_units: 0` | the first run refuses because rounded coefficient `3` is outside the target domain; no result retention is attempted, so zero result capacity does not change the refusal. At W=0 the enclosing span is denied with the v2 stop descriptor |
| D17 | Divide `(100,2)` by `(1,0)` into `Decimal[-1000,1000;0,2;exact]` with `ScalarLimits { integer_bits: 7, decimal_digits: 3, scale_expansion: 1, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 2, work_units: 4, result_units: 1, projection_bytes: 1 }` | exact value `1` retained as `(100,2)`; the retained shift `abs(2 + 0 - 2)` is zero, so `scale_expansion: 1` suffices (normalized operands would need shift 2) |
| D18 | Evaluator-boundary vector (retained operand `(1234,3)` is not a member of the max-scale-1 result type; the corresponding FSL source expression `decimal(1234,3) / decimal(2,0)` in a function returning that type is not expressible: type checking refuses `ill_typed`/`type-mismatch` before evaluation or any charge; D27 is its source-admitted counterpart): divide `(1234,3)` by `(2,0)` into `Decimal[-1000,1000;0,1;nearest-even]` with `ScalarLimits { integer_bits: 11, decimal_digits: 4, scale_expansion: 2, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 2, work_units: 5, result_units: 1, projection_bytes: 1 }`; then `scale_expansion: 1` | divisor side expands: `D = 2 × 10^2 = 200`, `N = 1234`, reduced intermediate `617/100`; result `(6,1)` with `{ exact_numerator: 617, exact_denominator: 1000, rounded_coefficient: 6, rounded_scale: 1, mode: nearest-even }`; with `scale_expansion: 1`: `incomplete` with the v2 stop descriptor; event-specific values follow [value-accounting.md](../../proposals/filament-v1/definitions/value-accounting.md), and its shape is illustrated by [`V2-OVERFLOW`](../../proposals/filament-v1/definitions/value-accounting-stop-vectors.json) |
| D19 | Admit `(0,0)` and `(1,0)` into `Decimal[0,10;4294967295,4294967295;exact]` under `ScalarLimits` with every limit zero | `0` is a member (`c* = 0`); `1` is refused because `c* = 10^4294967295` has 4294967296 digits and exceeds `hi`; neither decision materializes `c*`, charges a counter or returns incomplete |
| D20 | Order `(15,1) < (2,0)` for operands of `Decimal[0,100;0,1;exact]` with `ScalarLimits { integer_bits: 6, decimal_digits: 2, scale_expansion: 1, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 2, work_units: 3, result_units: 1, projection_bytes: 1 }`; then with `integer_bits: 5` | true; retaining the written operands requires high-water `integer_bits: 6`, `decimal_digits: 2`, and `scale_expansion: 1` for the aligned comparison; the scalar comparison is covered by its evaluation span and Boolean retention by result-retention. With `integer_bits: 5`, the S check denies and the v2 stop descriptor reports that boundary |
| D21 | Order `(100,2) < (2,0)` for operands of `Decimal[0,100;0,2;exact]` retained as written, with `ScalarLimits { integer_bits: 9, decimal_digits: 3, scale_expansion: 2, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 2, work_units: 3, result_units: 1, projection_bytes: 1 }`; then with `integer_bits: 8` | true; preserving the written operands requires high-water `integer_bits: 9`, `decimal_digits: 3`, and `scale_expansion: 2` for the aligned comparison. The scalar comparison is covered by its evaluation span and Boolean retention by result-retention. Normalizing `(100,2)` to `(1,0)` would incorrectly lower the S bounds. With `integer_bits: 8`, the S check denies and the v2 stop descriptor identifies that boundary |
| D22 | Multiply `(1,0)` by `(1,0)` into `Decimal[0,1;0,1000;exact]` with `integer_bits: 3323`, `decimal_digits: 1001`, `scale_expansion: 1000`, `value_occurrences: 2`, `work_units: 1` and one result unit; then with `integer_bits: 3322`; then with `scale_expansion: 999` | exact value `1` is retained as `(10^1000, 1000)` when all S bounds admit it. The retained scaled coefficient requires `scale_expansion: 1000`, `integer_bits: 3323` and `decimal_digits: 1001`; either smaller size bound returns incomplete before exposing the value. Scalar arithmetic uses the enclosing span, and retention uses `result-retention`. |
| D23 | Multiply `(1,0)` by `(1,0)` into `Decimal[0,1;0,4294967295;exact]` with `ScalarLimits { integer_bits: 18446744073709551615, decimal_digits: 64, scale_expansion: 4294967295, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 2, work_units: 4, result_units: 1, projection_bytes: 1 }` | `incomplete` with the v2 stop descriptor at the pre-work S check: `sdigits(1,4294967295) = 4294967296` and `sbits(1,4294967295) = 1 + bits(10^4294967295) = 14267572525`, derived without materializing retained coefficient `10^4294967295` |
| D24 | FSL source `convert<Decimal[0,100;2,2;nearest-even]>(q)` (and `convert<Decimal[0,100;2,2;exact]>(q)` for the last case) with the parameter `q: Rational[0,2;1,3]` bound to `2/3`; there is no `decimal(2,0) / decimal(3,0)` source form into this type because `3` is not a member (`c* = 300 > 100`); the conversion is by FR-140's definition the division of `(2,0)` by `(3,0)` at the target scale. The conversion of `q` goes into the nearest-even target with the S bounds of D09; then lower `scale_expansion` to 1; then repeat with the `exact` target | the nearest-even result is `(67,2)` with exact numerator `2`, denominator `3`, rounded coefficient `67`, rounded scale `2` and mode `nearest-even`. A scale-expansion bound of 1 denies at the existing S check; the exact target refuses `inexact_conversion` before publication. Arithmetic and rounding use the enclosing `evaluation.span`, with no operation-specific W event. |
| D25 | Type-check, with `type P = Decimal[0,1000;2,2;exact];`, `type R = Decimal[0,1000;1,1;exact];` and parameters `p: P`, `r: R`: `let v = decimal(15,1) + decimal(225,2) in v`; `decimal(15,1) = decimal(150,2)`; `p + decimal(15,1)`; `p + r`; `p + convert<P>(r)`; a `P` result body `decimal(15,1) + decimal(225,2)`; then repeat `p + convert<P>(r)` with only `r`'s declared type changed to `Decimal[0,100;1,1;exact]` | `refused { code: ill_typed, cause: ambiguous-literal }` before any charge; the same; admitted with the literal typed `P` (target scale 2); `refused { code: ill_typed, cause: type-mismatch }`; `refused { code: undefined_expression, cause: unproved-range }` at `convert<P>(r)`; admitted, both literals typed `P` by the declared result; admitted, with the conversion's membership obligation proved from `r`'s declared domain |
| D26 | FSL source `decimal(100,2) * decimal(3,0)` as the body of a function returning either `Decimal[-9,9;0,0;toward-zero]` or `Decimal[-9,9;0,0;exact]` (both literals take the declared result type); run with `integer_bits: 9`, `decimal_digits: 4`, `value_occurrences: 2`, `work_units: 1` and one result unit; then W=0; then restore W and set `integer_bits: 8` | both modes return `(3,0)` with no loss; discarded `00` digits require no rounding. At W=0 the enclosing span is denied. With `integer_bits: 8`, the existing S check denies evaluation before a value is exposed. |
| D27 | FSL source `decimal(1200,3) / decimal(7,0)` as the body of a function whose result is `Decimal[-1000,1000;0,1;nearest-even]` (both literals take the declared result type; `decimal(1200,3)`, value `1.2`, is a member retained as `(1200,3)`) under `ScalarLimits { integer_bits: 11, decimal_digits: 4, scale_expansion: 2, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 2, work_units: 5, result_units: 1, projection_bytes: 1 }`; then `scale_expansion: 1` | the D18 behavior with member operands: the divisor side expands (shift `3 - 0 - 1 = 2`, `D = 7 x 10^2 = 700`, `N = 1200`, reduced intermediate `12/7`); result `(2,1)` with `{ exact_numerator: 6, exact_denominator: 35, rounded_coefficient: 2, rounded_scale: 1, mode: nearest-even }`; with `scale_expansion: 1`: `incomplete` with the v2 stop descriptor; event-specific values follow [value-accounting.md](../../proposals/filament-v1/definitions/value-accounting.md), and its shape is illustrated by [`V2-OVERFLOW`](../../proposals/filament-v1/definitions/value-accounting-stop-vectors.json) |
| D28 | Type-check, as bodies of functions whose result is `Decimal[-9,9;0,0;toward-zero]`, `decimal(150,2) * decimal(2,0)`; as the body of a function whose result is `Decimal[-1000,1000;0,1;nearest-even]`, `decimal(1234,3) / decimal(2,0)`; and as the body of the first kind, `decimal(100,2) * decimal(3,0)` | the first two are each `refused { code: ill_typed, cause: type-mismatch }` at type checking, before any charge and with no value, because `1.50` has membership scale `2 > smax = 0` and `1.234` has scale `3 > smax = 1`; the third is admitted (D26) |
| D29 | FSL source `type P = Decimal[0,10;0,0];`; `convert<Decimal[0,100;2,2]>(q)` with `q: Rational[0,2;1,3]`; `Quantity<m, Decimal[-100, 100; 2, 2]>`; then each with `; exact` appended | the first three are each a syntax refusal at parse, before any type check and with no value; the `exact` forms are admitted (FR-140-AC-9) |

D25's `R` admits values through `100.0`, while `P` admits values only through
`10.00`. FR-149 classifies `convert<P>(r)` as range narrowing: its exact row
does not admit these declared domains, and raising the scale from 1 to 2 is
not scale reduction. The unguarded conversion has no proof of membership in
`P` and refuses at the conversion, without rounding, clamping or a value.
In its final case, `r`'s coefficient range `[0,100]` at scale 1 denotes values
`[0,10.0]`, all members of `P`'s `[0,10.00]` at scale 2. That conversion is
still range narrowing under FR-149's first-match classification, but its
membership obligation is proved by the declared domain; it is admitted
without rounding or loss. This positive case adds no Decimal comparison
guard proof form.

For every successful rounded result, compare all typed loss fields:
`exact_numerator`, `exact_denominator`, `rounded_coefficient`, `rounded_scale`
and `mode`. Repeat D03 with each sign so directed rounding cannot be implemented
as an unsigned magnitude shortcut.

Generate bounded coefficient/scale pairs, target domains and all six rounding
spellings, including zeros, signs, ties, finite-decimal quotients and recurring
quotients. The oracle is exact rational arithmetic followed by FR-140's one
selected rounding and target admission. Shrink coefficient magnitude, scale
delta and target width while preserving whether the case is exact, a tie,
lossy, out of domain or zero-divisor. For each generated operation, deny its
applicable v2 boundaries independently: the enclosing `evaluation.span`, each
required S gate and `result-retention` or any bulk grant that the normative
schedule requires. Every denial returns the closed v2 stop descriptor and no
value; decimal arithmetic introduces no per-operation W event.

## Expected Results

A vector that names a FSL source form is run through that source; an evaluator-boundary vector supplies retained operands directly to the evaluator and is not claimed as a source form. Every vector returns the value or distinct undefined/refused/incomplete
disposition in the table. All successes retain pre-normalized representation
provenance. Refusal, undefined division and exhaustion contain no decimal value;
an exhausted vector does not alter independently evaluated siblings.
