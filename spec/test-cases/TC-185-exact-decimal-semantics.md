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
| D09 | Run D05 with `value_limits { integer_bits: 8, decimal_digits: 3, scale_expansion: 2 }` | `(33,2)` with loss `1/3`; the aligned dividend is expanded by two decimal places and the result is rounded at target scale 2 |
| D10 | Type-check `Decimal[3,2;0,0;exact]`, `Decimal[0,9;2,1;exact]` and `Decimal[0,9;0,4294967296;exact]`; then `Decimal[2,2;1,1;exact]` and `Decimal[0,9;0,4294967295;exact]` | the first three each return `refused { code: ill_typed }`; the last two are well formed |
| D11 | Admit `(1,0)`, `(11,1)`, `(1000,3)` and `(9999,2)` into `Decimal[0,10000;2,2;exact]`; `(100,0)` and `(9999,2)` into `Decimal[0,9999;2,2;exact]`; `(1,3)` into `Decimal[-9,9;0,2;exact]` | `1` (`c* = 100`), `1.1` (`c* = 110`), pre-normalized `(1000,3)` (value `1`, `c* = 100`) and `99.99` (`c* = 9999`) are members; `100` refuses in `[0,9999]` because `c* = 10000` exceeds `hi` only after lifting to scale 2, while `99.99` is a member; `0.001` refuses because `s* = 3 > 2`; equal values always have equal membership |
| D12 | Divide `(1,0)` by `(3,0)` into `Decimal[-1000,1000;0,2;nearest-even]`, then into `Decimal[-10,10;0,2;nearest-even]` | first: `(33,2)` with loss `1/3`; second: rounded `(33,2)` refuses on coefficient and is never re-rounded to `(3,1)` |
| D13 | Evaluator-boundary vector: multiply retained operand `(150,2)` by `(2,0)` into `Decimal[-9,9;0,0;toward-zero]` and `Decimal[-9,9;0,0;exact]`; under `value_limits { integer_bits: 8, decimal_digits: 3, scale_expansion: 2 }`; then set `integer_bits: 7`. The corresponding source expression is rejected during type checking because `(150,2)` is not a member of the scale-0 result type; D26 is its source-admitted counterpart | the retained operand `(150,2)` measures `bits(150) = 8`, 3 digits and a shift of 2 places to the target scale 0 (`scale_expansion: 2`); the product coefficient `300` is workspace (V2), not a measured value. Both evaluator-boundary modes return `(3,0)` with no loss because discarded digits `00` require no rounding, and the result measures 2 bits. Under the smaller bound, a portable stop `{ setting: integer_bits, bound: 7, needed: {kind: exact, size: 8}, unit: bits }` on operand `(150,2)` exposes no result |
| D14 | Run D05 `exact` into `Decimal[-1000,1000;0,2;exact]` | `refused { code: inexact_decimal, cause: nonzero-discarded-digit }`; no rounded value is exposed |
| D15 | Divide `(1,0)` by `(0,3)` into `Decimal[-1000,1000;0,2;nearest-even]` | undefined; no decimal value or loss record is exposed |
| D16 | Run D07 under `value_limits { integer_bits: 5, decimal_digits: 2, value_occurrences: 1 }` | refused on coefficient `3` because it is outside the target decimal domain; no result is exposed |
| D17 | Divide `(100,2)` by `(1,0)` into `Decimal[-1000,1000;0,2;exact]` under `value_limits { integer_bits: 7, decimal_digits: 3, scale_expansion: 1 }` | exact value `1` retained as `(100,2)`; the retained shift `abs(2 + 0 - 2)` is zero, so `scale_expansion: 1` suffices |
| D18 | Evaluator-boundary vector: divide retained operand `(1234,3)` by `(2,0)` into `Decimal[-1000,1000;0,1;nearest-even]` under `value_limits { integer_bits: 11, decimal_digits: 4, scale_expansion: 2 }`; then set `scale_expansion: 1`. The corresponding source expression is rejected during type checking because `(1234,3)` is not a member of the max-scale-1 result type; D27 is its source-admitted counterpart | with bound 2, the divisor expands to `200` and the result is `(6,1)` with exact ratio `617/1000`; bound 1 returns a portable stop `{ setting: scale_expansion, bound: 1, needed: {kind: exact, size: 2}, unit: decimal-places }` and exposes no result |
| D19 | Admit `(0,0)` and `(1,0)` into `Decimal[0,10;4294967295,4294967295;exact]` | `0` is a member; `1` is refused because its coefficient at the target scale exceeds `hi`; neither decision materializes `10^4294967295` |
| D20 | Order `(15,1) < (2,0)` for operands of `Decimal[0,100;0,1;exact]` under `value_limits { integer_bits: 4, decimal_digits: 2, scale_expansion: 1 }`; then set `integer_bits: 3`; then restore `integer_bits: 4` and set `scale_expansion: 0` | the retained left operand `(15,1)` measures `bits(15) = 4`, 2 digits and a shift of 1 place to align with scale 0 (`scale_expansion: 1`); the right operand `(2,0)` measures 2 bits; the aligned `20` is workspace (V2), not a measured value. The comparison is true; with `integer_bits: 3` a portable `value-limit` stop `{ setting: integer_bits, bound: 3, needed: {kind: exact, size: 4}, unit: bits }`; with `scale_expansion: 0` a stop `{ setting: scale_expansion, bound: 0, needed: {kind: exact, size: 1}, unit: decimal-places }` |
| D21 | Order `(100,2) < (2,0)` for operands of `Decimal[0,100;0,2;exact]` retained as written, under `value_limits { integer_bits: 7, decimal_digits: 3, scale_expansion: 2 }`; then set `integer_bits: 6`; then restore it and set `decimal_digits: 2`; then restore it and set `scale_expansion: 1` | the retained operand `(100,2)` measures `bits(100) = 7`, 3 digits and a shift of 2 places; `(2,0)` measures 2 bits. The comparison is true; the three smaller bounds return portable `value-limit` stops `{ setting: integer_bits, bound: 6, needed: {kind: exact, size: 7}, unit: bits }`, `{ setting: decimal_digits, bound: 2, needed: {kind: exact, size: 3}, unit: digits }` and `{ setting: scale_expansion, bound: 1, needed: {kind: exact, size: 2}, unit: decimal-places }`. Normalizing `(100,2)` to `(1,0)` would incorrectly lower the required bits, digits and scale expansion to 1, 1 and 0 |
| D22 | Multiply `(1,0)` by `(1,0)` into `Decimal[0,1;0,1000;exact]` under `value_limits { integer_bits: 3322, decimal_digits: 1001, scale_expansion: 1000 }`; then set `integer_bits: 3321`; then restore it and set `scale_expansion: 999` | the value `1` is retained as `(10^1000, 1000)`; the result measures its own `bits(10^1000) = floor(1000 * log2 10) + 1 = 3322` bits (`3321.93`), 1001 digits and a shift of 1000 places, with no extra bit. The smaller integer-bit and scale-expansion bounds each produce a portable value-limit stop, `{ setting: integer_bits, bound: 3321, needed: {kind: exact, size: 3322}, unit: bits }` and `{ setting: scale_expansion, bound: 999, needed: {kind: exact, size: 1000}, unit: decimal-places }`. Neither stop materializes the coefficient or exposes a value |
| D23 | Multiply `(1,0)` by `(1,0)` into `Decimal[0,1;0,4294967295;exact]` under `value_limits { integer_bits: 18446744073709551615, decimal_digits: 64, scale_expansion: 4294967295 }` | portable `value-limit` stop `{ setting: decimal_digits, bound: 64, needed: {kind: exact, size: 4294967296}, unit: digits }`; derive the required size without materializing `10^4294967295` |
| D24 | Convert the `Rational[0,2;1,3]` value `2/3` into `Decimal[0,100;2,2;nearest-even]` under `value_limits { integer_bits: 9, decimal_digits: 3, scale_expansion: 2 }`; then set `scale_expansion: 1`; also convert into `Decimal[0,100;2,2;exact]` under the first limits | nearest-even returns `(67,2)` with exact ratio `2/3`; scale bound 1 returns `{ setting: scale_expansion, bound: 1, needed: {kind: exact, size: 2}, unit: decimal-places }`; exact mode refuses after arithmetic because the result is inexact |
| D25 | Type-check, with `type P = Decimal[0,1000;2,2;exact];`, `type R = Decimal[0,1000;1,1;exact];` and parameters `p: P`, `r: R`: `let v = decimal(15,1) + decimal(225,2) in v`; `decimal(15,1) = decimal(150,2)`; `p + decimal(15,1)`; `p + r`; `p + convert<P>(r)`; a `P` result body `decimal(15,1) + decimal(225,2)`; then repeat `p + convert<P>(r)` with only `r`'s declared type changed to `Decimal[0,100;1,1;exact]` | `refused { code: ill_typed, cause: ambiguous-literal }` during type checking; the same; admitted with the literal typed `P` (target scale 2); `refused { code: ill_typed, cause: type-mismatch }`; `refused { code: undefined_expression, cause: unproved-range }` at `convert<P>(r)`; admitted, both literals typed `P` by the declared result; admitted, with the conversion's membership obligation proved from `r`'s declared domain |
| D26 | FSL source `decimal(100,2) * decimal(3,0)` as a function body returning `Decimal[-9,9;0,0;toward-zero]` and `Decimal[-9,9;0,0;exact]` under `value_limits { integer_bits: 9, decimal_digits: 4 }`; then set `integer_bits: 8`, then 6 | both modes return `(3,0)` with no loss because discarded digits `00` require no rounding; bound 8 also completes when workspace fits because the retained coefficient's exact seven bits fit; bound 6 stops before multiplication on operand `(100,2)` with `{ setting: integer_bits, bound: 6, needed: {kind: exact, size: 7}, unit: bits }` |
| D27 | FSL source `decimal(1200,3) / decimal(7,0)` as a function body returning `Decimal[-1000,1000;0,1;nearest-even]` under `value_limits { integer_bits: 11, decimal_digits: 4, scale_expansion: 2 }`; then set `scale_expansion: 1` | divisor-side expansion gives result `(2,1)` with exact ratio `6/35`; bound 1 returns `{ setting: scale_expansion, bound: 1, needed: {kind: exact, size: 2}, unit: decimal-places }` |
| D28 | Type-check, as bodies of functions whose result is `Decimal[-9,9;0,0;toward-zero]`, `decimal(150,2) * decimal(2,0)`; as the body of a function whose result is `Decimal[-1000,1000;0,1;nearest-even]`, `decimal(1234,3) / decimal(2,0)`; and as the body of the first kind, `decimal(100,2) * decimal(3,0)` | the first two are each `refused { code: ill_typed, cause: type-mismatch }` during type checking with no value, because `1.50` has membership scale `2 > smax = 0` and `1.234` has scale `3 > smax = 1`; the third is admitted (D26) |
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
lossy, out of domain or zero-divisor. For each generated operation, vary its
value limits independently and require a portable value-limit stop with no
value when the bound is exceeded.

## Expected Results

A vector that names a FSL source form is run through that source; an evaluator-boundary vector supplies retained operands directly to the evaluator and is not claimed as a source form. Every vector returns the value or distinct undefined/refused/incomplete
disposition in the table. All successes retain pre-normalized representation
provenance. Refusal, undefined division and exhaustion contain no decimal value;
an exhausted vector does not alter independently evaluated siblings.
