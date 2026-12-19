---
id: TC-193
title: "IEEE exceptional and rounding profiles"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-148
    type: verifies
---

# TC-193: IEEE exceptional and rounding profiles

## Description

Evaluate NaN, infinity, signed zero, width and rounding-mode discriminator vectors.

## Test Procedure

Select language `ix:native`, edition `1-draft`, and the
`filament.value.complete/v1` definition and the
`filament.value.ieee754-2019-default/v1` definition through
[`value-complete.md`](../../proposals/filament-v1/definitions/value-complete.md).
Invoke only the qualified intrinsics fixed
by FR-148 and execute these comparison/propagation vectors through the real
local Rust boundary:

| Vector | Inputs/operation | Expected result |
| --- | --- | --- |
| F01 | binary32 `+0=0x00000000`, `-0=0x80000000` | numeric equal; not bit-identical; `totalOrder(-0,+0)` |
| F02 | qNaNs `0x7fc00001`, `0x7fc00002` | each is not numerically equal to itself; each is bit-identical to itself; payload 1 precedes payload 2 under `totalOrder` |
| F02b | negative qNaNs `0xffc00002`, `0xffc00001` and positive signaling/quiet pair `0x7f800001`, `0x7fc00001` | negative payload 2 precedes negative payload 1; positive signaling precedes positive quiet under `totalOrder` |
| F03 | add qNaN `0xffc00021` to qNaN `0x7fc00012` | left bits `0xffc00021` are retained, no flag |
| F04 | add sNaN `0x7f800021` to qNaN `0x7fc00012` | `0x7fc00021`, flag `{invalid}` |
| F04b | add qNaN `0x7fc00012` to sNaN `0xff800021`; then `fma(0x3f800000, 0x7fc00012, 0xff800021)` | add returns `0x7fc00012, {invalid}`; FMA returns `0x7fc00012, {invalid}` because the leftmost NaN is the second operand and the later third operand is signaling |
| F05 | compare binary32 positive/negative infinity and finite extrema | numeric and `totalOrder` results follow value order; bit identity follows width plus bits |
| F06 | compare binary32 `0x3f800000` with binary64 `0x3ff0000000000000` | ill-typed until an explicit width conversion is selected |

Execute the following arithmetic bit/flag vectors. An omitted flag set means
the empty set:

| Vector | Width, operation and mode | Expected bits and flags |
| --- | --- | --- |
| F07 | binary32 `0x3f800000 + 0x33800000` (`1 + 2^-24`) | nearest-even/toward-zero/toward-negative: `0x3f800000`; nearest-away/toward-positive: `0x3f800001`; every rounded result flags `{inexact}` |
| F08 | binary32 `0xbf800000 + 0xb3800000` (`-1 - 2^-24`) | nearest-even/toward-zero/toward-positive: `0xbf800000`; nearest-away/toward-negative: `0xbf800001`; every rounded result flags `{inexact}` |
| F09 | F07 under strict `exact`, then `0x3f800000 + 0x34000000` (`1 + 2^-23`) under `exact` | first returns `refused { code: ieee_not_exact, cause: rounding-required }` with would-be `{inexact}` (`flags` `inexact`) and no bits; second returns `0x3f800001` with no flags |
| F10 | binary64 `0x3ff0000000000000 + 0x3ca0000000000000` (`1 + 2^-53`) | nearest-even/toward-zero/toward-negative: `0x3ff0000000000000`; nearest-away/toward-positive: `0x3ff0000000000001`; `{inexact}` |
| F11 | binary32 FMA `a=0x3f800001`, `b=0x3f7ffffe`, `c=0xbf800000`, nearest-even | fused result `0xa8800000`; separately rounded multiply then add gives `0x00000000` |
| F12 | `0x00000000 * 0x7f800000`; `sqrt(0xbf800000)`, under each selected direction and strict `exact` | canonical `0x7fc00000`, flag `{invalid}` for each |
| F13 | finite `+1`/`-1` divided by `+0`/`-0`, under each selected direction and strict `exact` | respectively `0x7f800000`, `0xff800000`, `0xff800000`, `0x7f800000`; flag `{divide_by_zero}` |
| F14 | `0x7f7fffff + 0x7f7fffff`, nearest-even then strict `exact` | nearest-even returns `0x7f800000` with `{overflow,inexact}`; `exact` returns `refused { code: ieee_not_exact, cause: rounding-required }` with those would-be flags (`flags` `overflow,inexact`) and no bits |
| F15 | `0x00800000 * 0x3f000000`, nearest-even | exact subnormal `0x00400000`, no flags |
| F16 | `0x00000001 * 0x3f000000`, nearest-even | `0x00000000`, flags `{underflow,inexact}` |
| F17 | Compare binary32 `0x7fc00001` with `0x3f800000` using `numericEqual` | false |
| F18 | Multiply binary32 `0x00000000 * 0x7f800000` | `0x7fc00000`, `{invalid}` |
| F19 | Compute binary32 `sqrt(0x40000000)` (sqrt 2), nearest-even | `0x3fb504f3`, `{inexact}` |

In F20-F31, limits are expressed only through the portable `value_limits` settings when a vector exercises a size or value-occurrence refusal.

| Vector | Width, operation, mode and limits | Expected result |
| --- | --- | --- |
| F20 | Apply `numericEqual`, `totalOrder` and `bitIdentical` to binary32 `0x3f800000` and binary64 `0x3ff0000000000000`; add those operands; add binary32 `0x3f800000` to exact integer `1`; convert binary32 `0x3f800000` to `Decimal[0,10;0,0;exact]` and `Int[0,1]` | `numericEqual` and `totalOrder` are true; `bitIdentical` is false; mixed-width arithmetic and both conversions are `ill_typed` |
| F21 | Compute binary32 `0x00000000 + 0x00000000` and `0x80000000 * 0x3f800000`, nearest-even | `0x00000000` and `0x80000000`, no flags |
| F22 | Run F09's first operation under strict `exact` and nearest-even | `exact` returns the F09 inexact refusal; nearest-even returns its rounded F09 result |
| F23 | binary32 `0x7f7fffff + 0x73000000` (maximum finite plus half its unit in the last place) under nearest-even, toward-zero and strict `exact` | nearest-even returns `0x7f800000` with `{overflow,inexact}`; toward-zero returns `0x7f7fffff` with `{inexact}`; `exact` refuses with would-be flags `{overflow,inexact}`, the `nearest-even` flags, and no would-be bits |
| F24 | Width-convert binary32 `0x3f800000` to binary64 under `value_limits { integer_bits: 64 }`, then bound 32; convert binary64 `0x3ff0000000000000` to binary32 under bound 32; convert exact `1/3` to binary32 under bound 32, then bound 2; convert binary32 `0x3f000000` and `0x7fc00000` to `Rational[0,1;1,2]` | the first width conversion preserves exact value; lowering its bound, and the binary64 input conversion, stop with `{ setting: integer_bits, bound: 32, needed: {kind: exact, size: 64}, unit: bits }`; `1/3` returns `0x3eaaaaab` with `{inexact}` and bound 2 stops with needed `{kind: exact, size: 32}` bits; `1/2` is exact; infinity conversion is undefined |
| F25 | Convert binary64 NaN payloads `0x7ff0000000000001` and `0xfff8000000000003` to binary32; convert binary32 `0x7fc00001` to binary64; convert `0x7ff8000000400000` and signaling `0x7ff0000000400000` to binary32 | `0x7fc00001` with `{invalid}`; `0xffc00003` with no flag; binary32 NaN payload is preserved on widening; payload `2^22` refuses as `ieee_nan_payload_not_representable`; signaling NaN returns the same refusal without `invalid` |
| F26 | Convert binary32 negative zero to binary64; add signed zeros and exact opposites under every selected direction and strict `exact`; subtract negative and positive zero and equal positive values under those modes | conversion yields binary64 negative zero; sums of negative zeros and exact cancellation yield negative zero only under `toward-negative`, otherwise positive zero; subtracting positive zero from negative zero yields negative zero in every mode; other exact-zero differences yield negative zero only under `toward-negative`; no flags |
| F27 | Convert binary64 minimum subnormal to `Rational[0,1;1,D]` for `D=2^1074` under `value_limits { integer_bits: 1075 }`, then bound 1074; convert binary32 negative zero to `Rational[0,0;1,1]`; convert positive infinity to `Rational[0,1;1,2]`; convert binary32 `1/2` to `Rational[0,1;1,1]` | exact `1/2^1074`; bound 1074 stops with `{ setting: integer_bits, bound: 1074, needed: {kind: exact, size: 1075}, unit: bits }`; exact zero; infinity is undefined; `1/2` refuses as outside the rational target domain |
| F28 | Convert decimal `1.00` (coefficient `100`, scale `2`) to binary32 under `value_limits { integer_bits: 7 }`, then under `integer_bits: 6` | first yields `0x3f800000`, no flags; second stops with `{ setting: integer_bits, bound: 6, needed: {kind: exact, size: 7}, unit: bits }`, measuring the retained coefficient representation |
| F29 | binary32 `0x7f7fffff + 0x72800000` (maximum finite plus a quarter of its last-place unit), then `0x007fffff * 0x3f800001` (maximum subnormal times `1 + 2^-23`, exactly `2^-126 - 2^-172`), each under nearest-even and strict `exact` | `0x7f7fffff` with `{inexact}` and no overflow; `exact` refuses with would-be `{inexact}`; `0x00800000` with `{inexact}` and no underflow, because the rounded result is the minimum normal; `exact` refuses with would-be `{inexact}` |
| F30 | Compute binary32 `sqrt(0x80000000)`, nearest-even | `0x80000000`, no flags |
| F31 | Width-convert negative infinity to binary32; convert binary64 `0.1` under nearest-even and strict `exact`; convert the largest exact binary32 finite value and its overflow midpoint under nearest-even and toward-zero; convert the least binary64 subnormal to binary32 | negative infinity remains negative infinity; `0.1` rounds to `0x3dcccccd` with `{inexact}` and strict exact refuses; exact maximum remains finite; midpoint rounds to infinity with `{overflow,inexact}` nearest-even and remains finite toward-zero; least subnormal rounds to zero with `{underflow,inexact}` |
| F32 | Negate binary32 `0x3f800000`, `0x00000000`, `0x80000000`, `0x7f800000`, `0x7f800001` and `0xffc00005`, and binary64 `0x7ff0000000000001`, under `nearest-even`, `toward-zero` and strict `exact`; then negate each result | `0xbf800000`, `0x80000000`, `0x00000000`, `0xff800000`, `0xff800001`, `0x7fc00005` and `0xfff0000000000001`, no flag and no refusal in any mode, and the second negation returns the original bits |
| F33 | Negate binary32 `0x3f800000`, then repeat with `value_limits { value_occurrences: 0 }` | first yields `0xbf800000`; second stops at the value-occurrence bound and exposes no bits |
| F34 | Evaluate binary64 `1.0 + 2^-53` under `nearest-even` with admitted operands and result; repeat with a workspace grant below the exact-rational scratch requirement and then with a fitting grant | With fitting workspace, the result is `1.0` with `{inexact}`; insufficient exact-intermediate workspace produces a physical workspace stop with no bits or flags, never a semantic value-limit stop. The result and flags are identical across implementations whose checked workspace fits |
| F35 | The comparison operators over binary64 `p0` `0x0000000000000000`, `n0` `0x8000000000000000`, `one` `0x3ff0000000000000`, `pinf` `0x7ff0000000000000`, `qnan` `0x7ff8000000000000`, `snan` `0x7ff0000000000001` and the same pattern roles at binary32: `n0 = p0`, `n0 < p0`, `n0 <= p0`, `p0 >= n0`, `p0 > n0`, `one < pinf`, `qnan = qnan`, `qnan != qnan`, `qnan != one`, `qnan < one`, `qnan <= one`, `one > qnan`, `one >= qnan`, `snan < one`, `snan = snan`, `pinf = pinf`, `pinf <= pinf` | true, false, true, true, false, true, false, true, true, false, false, false, false, false, false, true, true at both widths, with no flag |

At semantic admission, separately omit the IEEE definition, select two IEEE
definitions, substitute another definition identity, and attempt to bind a user
declaration to one of the reserved qualified intrinsic identities. Each returns
`refused { code: invalid_package }` before evaluation; the reserved-identity
binding returns exactly `refused { code: invalid_package, cause:
conflicting-definition }`. At I13 negotiation, an unavailable
width/intrinsic/policy returns per-item `unsupported`, while a missing required
finite proof returns per-item `requires-bound`; neither changes package
admission or invokes a substitute evaluator.

Run F10 immediately before an exact no-flag operation to prove flags are
operation-local rather than sticky global state. Run F13 immediately before
the same check to cover the infinity path.

Generate the Cartesian class matrix for both widths, all five IEEE directions
plus strict `exact`, and add/subtract/multiply/divide/square-root/FMA: signs,
positive/negative zero, minimum/maximum subnormal, minimum normal, maximum
finite, infinities, and signaling/quiet NaNs in every operand position. The
oracle is FR-148's exact-real operation on dyadic operands followed by its one selected rounding,
NaN and flag rules. Shrink finite operands toward zero, powers of two and format
boundaries; shrink NaNs by payload then sign while preserving signaling class.
Require signed-zero rules, exact-subnormal behavior, directed overflow, invalid
infinity combinations, finite/infinity results and NaN propagation for every
applicable class, rather than extrapolating them from F01-F16.

## Expected Results

Every vector returns the exact width, bits, fresh flag set, comparison or typed
refused type-checking result, evaluator incomplete result or I13 disposition in
the tables. Provenance retains the
selected width, rounding/strictness policy and IEEE definition. NaN selection,
strict `exact`, unsupported profiles and exhaustion never emit an alternative
rounded payload, and independent sibling operations retain their own flags and
results.
