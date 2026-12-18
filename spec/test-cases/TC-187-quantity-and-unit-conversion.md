---
id: TC-187
title: "Quantity and unit conversion"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-142
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
---

# TC-187: Quantity and unit conversion

## Description

Evaluate compatible exact/lossy conversions and incompatible or affine-unit operations.

## Test Procedure

Select language `ix:native`, edition `1-draft`, and the
`filament.value.complete/v1` definition through
[`value-complete.md`](../../proposals/filament-v1/definitions/value-complete.md),
including `filament.value.compound-unit/v1`. Use distinct I04 semantic-node keys for length `L`, time `T`
and temperature `Theta`. Define canonical roots metre `m`, second `s` and kelvin `K`; centimetre `cm`
targeting `m` with scale `1/100`; millisecond `ms` targeting `s` with scale `1/1000`; inch `in` targeting `m` with scale `127/5000`;
degree Celsius `degC` targeting `K` with scale `1` and canonical offset `5463/20`; and
degree Fahrenheit `degF` targeting `K` with scale `5/9` and offset
`45967/180`. Also define mass `M` with root `kg`; distinct derived dimension
nodes `Torque` and `Energy`, both with terms `{ L: 2, M: 1, T: -2 }` and roots
`N_m` and `J`; derived dimension `Area` with terms `{ L: 2 }` and root `m2`;
`u1` targeting `K` with scale `1` and offset `10`; `u2` targeting `u1` with
scale `1` and offset `-10`; `u3` targeting `degC` with scale `1` and offset
`0`; `rev` targeting `m` with scale `-1` and offset `0`; and `cm2` targeting `m2` with scale `1/10000` and offset `0`. In the vectors
below, `L(i,d,e,o,w,r)` abbreviates `ScalarLimits { integer_bits: i,
decimal_digits: d, scale_expansion: 0, text_input_bytes: 0, text_scalars: 0,
normalized_scalars: 0, unit_edges: e, value_occurrences: o, work_units: w,
result_units: r }`.

For U25's source target (FR-142-AC-39 and AC-40), parse and check a function
from `Quantity<N_m>` whose first conversion is
`convert<Quantity<kg*m^2*s^-2>>(q)` and whose second converts that result to
`Quantity<J>`. Inspect the retained qualified factors, signed exponents and
source locations, and the actual checked compound identity; compare the
reordered spelling `s^-2*kg*m*m`. Also inspect bare `Quantity<kg>`, the
one-term compound spellings `kg^1` and `kg*m^0`, and the cancelling compound
`m*m^-1`. Test every malformed or unresolved factor of AC-40 in its own
source unit and exercise the existing integer/frontend ceilings. These
source/check observations are separate from executing U25's two conversion
steps; neither substitutes a synthetic declared unit for the compound.

Execute:

| Vector | Operation | Expected value/disposition |
| --- | --- | --- |
| U01 | Convert `250 cm` to `m`; add to `1 m` | `5/2 m`; sum `7/2 m`, exact and dimension `L` |
| U02 | Normalize `(L*T)/T` and `L^0` | respectively `L` and the empty dimension; zero exponents are absent from each retained sorted map |
| U03 | Add `1 m` to `1 s` where `s` has time dimension `T` | `refused { code: ill_typed }` for incompatible dimensions before arithmetic |
| U04 | Convert `0 degC` and `32 degF` to `K` | both equal exact `5463/20 K` |
| U05 | Add, subtract, multiply, divide or raise a `degC`/`degF` value to a power | `refused { code: ill_typed }` because nonzero-offset points have no implicit difference-unit arithmetic |
| U06 | Add to the `L` graph `unit zero : L = 0 * m;` | `invalid_package`/`invalid-value` naming `zero` and its scale, before any conversion value is exposed (FR-142-AC-15) |
| U07 | Convert `1 in` to decimal metres at scale two | `exact`: refused; `nearest-even`: `(3,2) m` plus `{ exact_numerator: 127, exact_denominator: 5000, rounded_coefficient: 3, rounded_scale: 2, mode: nearest-even }` |
| U08 | Convert `-2 m`, `2 m`, `-3 m`, `3 m` into target Decimal coefficient domain `[-2,2]`, scale zero | `-2` and `2` succeed; one-below/one-over refuse atomically |
| U09 | Use a base-dimension name/shape equal to `L` but a different I04 semantic-node key | `refused { code: ill_typed }` as incompatible despite structural resemblance |
| U09b | Declare a distinct unit key under `L` with scale one and convert it to `m` | conversion succeeds exactly while source and target unit identities remain distinct |
| U10 | Convert `100 cm` to `m` with `ScalarLimits { integer_bits: 8, decimal_digits: 0, scale_expansion: 0, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 1, value_occurrences: 1, work_units: 6, result_units: 1, projection_bytes: 1 }`; then with `result_units: 0` | The exact conversion returns `1 m`; its size high-water is `integer_bits: 8`. The second run is incomplete at result-retention and exposes no quantity. |
| U11a | Add `unit m_alt : L = 1;` beside `unit m : L = 1;` | `invalid_package`/`conflicting-definition` naming `L`, `m` and `m_alt` (FR-142-AC-15) |
| U11b | Declare `unit m : L = 1 * cm;` and `unit cm : L = 1/100 * m;` (no unit is targetless) | `invalid_package`/`definition-cycle` retaining the edges `m -> cm`, `cm -> m`, starting at `m`, the least unit by source position (name order would start at `cm`); there is no missing-root cause for a nonempty dimension (FR-142-AC-15) |
| U11c | Add `unit x : L = 1 * nothing;` | `missing_declaration`/`missing-name` naming `x` and `nothing` (FR-142-AC-15) |
| U11d | Declare `unit cm : L = 1/100 * s;` with `s` a unit of `T` | `invalid_package`/`incompatible-definition` naming `cm`, `s` and the two dimension nodes (FR-142-AC-15) |
| U11e | Declare `unit m : L = 2;`; then `unit m : L = 1 + 1;` | each `invalid_package`/`invalid-value` naming `m` with its scale and offset (FR-142-AC-15) |
| U11f | Add `unit u_self : L = 1 * u_self;` | `invalid_package`/`definition-cycle` retaining the edge `u_self -> u_self` (FR-142-AC-15) |
| U11h | `unit z : L = 0 * nothing;` | `invalid_package`/`invalid-value` (row 1 before row 2 within one unit) (FR-142-AC-15) |
| U11i | In dimension `L`, `unit a : L = 1 * nothing;` declared before `unit b : L = 0 * m;` | `missing_declaration`/`missing-name` naming `a` (the earliest unit is processed first) (FR-142-AC-15) |
| U11j | In dimension `L`, `unit m_alt : L = 1;` and `unit u_self : L = 1 * u_self;` beside `unit m : L = 1;` | `invalid_package`/`conflicting-definition` (row 4 before row 6) (FR-142-AC-15) |
| U11k | Dimension `L` declared before `T`: in `L`, `unit u_self : L = 1 * u_self;` with no other unit; in `T`, `unit z : T = 0;` | `invalid_package`/`definition-cycle` for `L`; `T` is not examined (FR-142-AC-15) |
| U11g1 | `dimension L;` `dimension Area = L ^ 2;` `unit m2 : Area = 1;` | `missing_declaration`/`missing-name` at `L`'s turn, retaining `L` and the unit `m2` (Area's map has `L^2`) (FR-142-AC-16) |
| U11g2 | `dimension L;` `dimension Area = L ^ 2;` `dimension Vol = Area * L;` `unit m3 : Vol = 1;` | `missing_declaration`/`missing-name` retaining `L` and `m3` (Vol's map is `L^3`); `Area`, a derived dimension without a unit, is not refused (FR-142-AC-16) |
| U11g3 | `dimension L;` `dimension N = L / L;` `unit one : N = 1;` | admitted: `N` is the dimensionless dimension with the empty map, `L` is carried by no unit-bearing dimension (FR-142-AC-16) |
| U11g4 | `dimension L;` `dimension Area = L ^ 2;` `dimension Vol = Area * Area;` `unit m4 : Vol = 1;` | `missing_declaration`/`missing-name` retaining `L` and `m4` (Vol's map is `L^4`) (FR-142-AC-16) |
| U11l | The U11b cycle with `unit cm : L = 1/100 * m;` declared before `unit m : L = 1 * cm;` | `invalid_package`/`definition-cycle` retaining `cm -> m`, `m -> cm` from the least unit by source position, `cm` (FR-142-AC-15) |
| U11m | `dimension Area = L ^ 2;` `dimension L;` `unit a : Area = 1 * b;` `unit b : Area = 1 * a;`; then `dimension L;` `dimension Area = L ^ 2;` and the same units | `invalid_package`/`definition-cycle` at `Area` retaining `a -> b`, `b -> a` (`Area` is processed first, `L` is not examined); then `missing_declaration`/`missing-name` at `L` (`L` is processed first) (FR-142-AC-16) |
| U11n | `dimension A = B;` `dimension B = A ^ 2;` `unit a : A = 1;` | `invalid_package`/`definition-cycle` at `A`'s turn, retaining the term edges `A -> B`, `B -> A` from `A`, declared first; `a` is not examined (FR-142-AC-17) |
| U11o | `dimension L;` `dimension D = D * L;` `unit m : L = 1;` | `invalid_package`/`definition-cycle` at `D`, retaining `D -> D`; `L` has a unit, so it is not refused (it is processed first and admitted) (FR-142-AC-17) |
| U11p | `dimension L;` `dimension D = L * K;` `unit m : L = 1;` | `L` is admitted at its turn; `D` then refuses `missing_declaration`/`missing-name` retaining `D` and the term `K` (FR-142-AC-17) |
| U11q | Document 1 declares `dimension T;` and `unit z : T = 0;`; document 2 declares `dimension L;` and `unit u_self : L = 1 * u_self;`; the request lists document 1 before document 2; then the request lists document 2 before document 1 | the first run: `invalid_package`/`invalid-value` at `z` (`T` is processed first); the second run: `invalid_package`/`definition-cycle` retaining `u_self -> u_self` (`L` is processed first) (FR-142-AC-17) |
| U11r | `dimension L;` imported from package P (with `unit m : L = 1;` there) and local `unit cm : L = 1/100 * m;` | admitted: the imported `m` is a terminal root in the same node; the imported dimension `L` takes its turn before `cm` (rule of the turn list), where `cm` is the only local unit and passes rows 1 to 6 (FR-142-AC-18) |
| U11s | Imported `dimension L;` with `unit m : L = 1;` in P; local `unit a : L = 1 * b;` and `unit b : L = 1 * a;` | `invalid_package`/`definition-cycle` at node `L`, retaining `a -> b`, `b -> a`; P's `m` is not re-checked (FR-142-AC-18) |
| U11t | The U11r imports; local `unit m2 : L = 1;` | `invalid_package`/`conflicting-definition` retaining the imported root `m` and `m2` (FR-142-AC-18) |
| U11u | The U11r imports; local `unit z : L = 0 * m;` | `invalid_package`/`invalid-value` at `z` (FR-142-AC-18) |
| U11w | `dimension A = B * K;` `dimension B = A;` | `missing_declaration`/`missing-name` retaining `A` and `K` (the unknown term is checked before the cycle) (FR-142-AC-17) |
| U11x | `dimension L;` `unit m : L = 1;` `dimension E = D;` `dimension D = L * K;`; then the same with `unit e : E = 0;` added | `missing_declaration`/`missing-name` retaining `D` and `K` at `D`'s turn (`E`'s turn does not look through `D`); then `invalid_package`/`invalid-value` at `e` (`E`'s turn comes first and its unit rows run) (FR-142-AC-17) |
| U11y | Imported `dimension L;` with no unit in P; local `dimension Area = L ^ 2;` and `unit m2 : Area = 1;` | `missing_declaration`/`missing-name` retaining `L` and `m2`, at `L`'s turn placed before `Area`'s declaration (FR-142-AC-16) |
| U11z1 | Imported package P declares `dimension L;` and `dimension Area = L ^ 2;` with no unit; local `unit m2 : P.Area = 1;` | `P.Area` takes its turn (reached by the unit's type) and passes; `P.L` takes its turn next (reached through `Area`'s terms): `missing_declaration`/`missing-name` retaining `P.L` and `m2` (FR-142-AC-16) |
| U11z2 | `dimension X = P.L * Q.T;` `unit x : X = 1;` and, declared later, `unit t : Q.T = 0 * Q.s;`, with `P.L` unitless in P, `Q.T` a dimension of Q with unit `Q.s` | the walk reaches `P.L` then `Q.T` at `X`'s declaration, before the later unit: `P.L`'s turn comes first, `missing_declaration`/`missing-name` retaining `P.L` and `x`; the zero scale of `t` is not reported (FR-142-AC-18) |
| U11z3 | `dimension E = A;` `unit e : E = 0;` `dimension A = B;` `dimension B = A;` | `invalid_package`/`invalid-value` at `e` (`E`'s turn is first; `E` is not a member of the cycle, so it is not refused for it, has no map, and its unit rows run); with `unit e` removed, `invalid_package`/`definition-cycle` at `A`, retaining `A -> B`, `B -> A` (FR-142-AC-17) |
| U12 | Multiply `2 m * 3 s`, divide `6 m / 2 s`, square `2 m`, and divide `5 m / 5 m` | exact values `6`, `3`, `4`, `1` under canonical compound units `m*s`, `m*s^-1`, `m^2`, and the empty dimensionless unit respectively |
| U13 | Raise `2 m` to integer power `18446744073709551616` with `ScalarLimits { integer_bits: 64, decimal_digits: 0, scale_expansion: 0, text_input_bytes: 0, text_scalars: 0, normalized_scalars: 0, unit_edges: 0, value_occurrences: 1, work_units: 5, result_units: 1, projection_bytes: 1 }` | `SizeOverflow` before work or allocation because the exponent is wider than u64, as specified by the normative integer-power schedule ratified in STD-794 in [value-accounting.md](../../proposals/filament-v1/definitions/value-accounting.md) |
| U14 | Under `L(0,0,0,0,0,0)`, add `1 m + 1 s`, add `1 degC + 1 s`, add `1 degC + 1 degC`, divide `1 degC / 0 degC`, and add `1 cm + 1 m` | each returns `refused { code: ill_typed }` with no charge; the static order among incompatible dimensions, affine arithmetic and distinct units is informative only, while `1 degC / 0 degC` is refused statically as affine arithmetic rather than reaching the runtime zero divisor |
| U15 | Convert `1 in` to `cm` under `L(15,0,2,1,9,1)`, then under `L(7,0,1,1,9,1)` | exact `127/50 cm` after the source and target unit paths and target admission; the lower size bounds deny before a value is exposed and use the canonical v2 stop descriptor. Work follows the evaluation-span and reference.unit-edge boundaries; rational arithmetic adds no per-operation debit. |
| U16 | Evaluate U07 under `L(15,5,1,1,6,1)`; repeat `exact` and then `nearest-even` under `L(15,5,1,1,4,1)` | `exact` refuses for inexact conversion before target-domain admission. `nearest-even` returns U07's value when its size bounds admit it; the lower tuple denies the rounded result with the canonical v2 stop descriptor. The conversion's span, unit-edge reference and retention boundaries follow [value-accounting.md](../../proposals/filament-v1/definitions/value-accounting.md). |
| U17 | Convert `3 m` into U08's target under `L(2,1,0,1,2,0)`, then under `L(2,1,0,1,1,0)` | The first conversion refuses because `3 m` is outside the target member domain. The second is incomplete under the reduced result-retention budget and uses the canonical v2 stop descriptor. |
| U18 | Convert `1 m` into target `Decimal[0,1;0,4294967295;exact]` under `L(18446744073709551615,64,0,1,2,1)` | `incomplete` with the v2 stop descriptor; event-specific values follow [value-accounting.md](../../proposals/filament-v1/definitions/value-accounting.md), and its shape is illustrated by [`V2-OVERFLOW`](../../proposals/filament-v1/definitions/value-accounting-stop-vectors.json); the amount is `sdigits(1,4294967295) = 4294967296`, and the retained coefficient `10^4294967295` is never materialized |
| U19 | Add `2 m + 3 m` under `L(4,0,0,2,5,1)`, then under `L(3,0,0,2,5,1)` | `5 m` is admitted under the first tuple. The second tuple has an insufficient integer-bits bound for the sum and returns incomplete with the canonical v2 stop descriptor. |
| U20 | Under `L(0,0,0,0,0,0)`, add `1 u1 + 2 u1` and multiply `1 u3 * 1 m`; add `1 u2 + 2 u2` under `L(4,0,0,2,5,1)` | `u1` and `u3` are affine by composed offset and return `refused { code: ill_typed }` with no charge; `u2`'s offsets compose to zero, so it is not affine and the sum is exact `3 u2` with no edge |
| U21 | Raise `0 m` to integer power `0` under `L(1,0,0,1,4,1)`; raise `0 m` to `-1` under `L(1,0,0,1,1,0)`, then under `L(1,0,0,1,0,0)` | Power zero returns exact dimensionless `1`; zero to a negative power is undefined; the zero-W run is incomplete with the canonical v2 stop descriptor. |
| U22 | Convert `1 N_m` to `J` under `L(0,0,0,0,0,0)`; convert compound `4 m^2` to `m2` under `L(3,0,0,1,3,1)`; convert compound `4 m^2` to `cm2` under `L(17,0,1,1,6,1)`, then under `L(16,0,1,1,6,1)` | `refused { code: ill_typed }` because the dimension nodes differ despite equal base-dimension maps; exact `4 m2` is retained with no unit edge; exact `40000 cm2` is retained after the reverse unit edge. The reduced `integer_bits` bound denies before publication using the canonical v2 stop descriptor; rational arithmetic is covered by the evaluation span and S checks. |
| U23 | Order `1 degC < 2 degC` under `L(15,0,2,2,9,1)`, then under `L(15,0,2,2,0,1)`; order `1 rev < 2 rev` and test `1 degC == 1 degC`; under `L(0,0,0,0,0,0)`, order `0 degC < 32 degF` and test `0 degC == 32 degF` | The first comparison is true; the zero-W run is incomplete with the canonical v2 stop descriptor. The remaining same-unit comparisons return false and true as stated by their values; comparisons of distinct units refuse as ill-typed without evaluation. |
| U24 | Add `1 cm + 2 cm` under `L(4,0,0,2,5,1)` | exact `3 cm` with no `reference.unit-edge`: two reads, one addition event in `cm`, target admission and retention |
| U25 | Convert `1 N_m` to compound `kg*m^2*s^-2` under `L(1,0,0,1,3,1)`, then convert that result to `J` under the same tuple | both explicit steps are admitted by equal base-dimension maps and each makes one read, target admission and retention with no edge; the result is exact `1 J` |
| U26 | Convert `1 u2` to `u1` under `L(6,0,3,1,12,1)`, then under `L(6,0,2,1,12,1)` | exact `-9 u1` after traversing the three reference unit edges (`u2` to `u1`, `u1` to `K`, `K` to `u1`); the lower scale-expansion bound denies before publication using the canonical v2 stop descriptor. No common-ancestor shortcut applies. |
| U27 | Divide `1 cm / 0 cm` under `L(1,0,0,2,2,0)`, then under `L(1,0,0,2,0,0)` | Division by zero is undefined after the operands are admitted and before result-retention. The zero-W run is incomplete with the canonical v2 stop descriptor. |
| U28 | Multiply `1 cm * 1 in` under `L(20,0,2,2,11,1)`, then under `L(13,0,2,2,11,1)`, then under `L(19,0,2,2,11,1)` | exact `127/500000 m^2` after two reads, the `cm` edge then the `in` edge, the `cm` events then the `in` events, the multiplication event (amounts 8, 9, 14, 15 and `max(bits(1) + bits(127), bits(100) + bits(5000)) = 20`), target admission and retention; then `incomplete` with the v2 stop descriptor; event-specific values follow [value-accounting.md](../../proposals/filament-v1/definitions/value-accounting.md), and its shape is illustrated by [`V2-OVERFLOW`](../../proposals/filament-v1/definitions/value-accounting-stop-vectors.json) at the right operand's first event; then `incomplete` with the v2 stop descriptor; event-specific values follow [value-accounting.md](../../proposals/filament-v1/definitions/value-accounting.md), and its shape is illustrated by [`V2-OVERFLOW`](../../proposals/filament-v1/definitions/value-accounting-stop-vectors.json) at the multiplication event |
| U29 | Convert `1 in` into an integer target with domain `[-2,2]` under `exact` and then `nearest-even`, each under `L(15,0,1,1,4,1)`; convert `3 m` into that integer target under `L(2,0,0,1,2,0)`, then under `L(2,0,0,1,1,0)` | The exact conversion refuses as inexact; nearest-even returns `0` when the target bounds admit it. The out-of-domain `3 m` case refuses before retention; its lower S bound is incomplete with the canonical v2 stop descriptor. |
| U30 | Check `f(d: Quantity<ms>)` called as `f(3 ms)` and as `f(3 s)`, then `d: Quantity<T>`, `d: Quantity<nothing>` and a bare `d: ms` (FR-142-AC-11) | `f(3 ms)` admitted; `f(3 s)` refused `ill_typed`/`type-mismatch` at the argument; each of the three unit-namespace misses refused `missing_declaration`/`missing-name` at the name; no charge on any check |
| U31 | Check `f(d: Quantity<ms>): Quantity<ms>` returning `d`, then returning `convert<Quantity<s>>(d)` (FR-142-AC-12) | the first checks and names the node of `ms` as the type of `d` and the result; the second refused `ill_typed`/`type-mismatch` at the returned expression |
| U32 | Declare a unit `ms` and a record `ms` and use `ms` in a type position and as `Quantity<ms>`; declare two units named `ms` in one linked package and use `Quantity<ms>`; declare `record Quantity` (FR-142-AC-13) | the first checks, the type position meaning the record and `Quantity<ms>` the unit; the second refused `ambiguous_declaration`/`ambiguous-name` at `Quantity<ms>`; the third refused `invalid_syntax` at the name |
| U33 | Lower `f(3 ms)` and a domain-package operation parameter `typeRef` naming `ms` (FR-142-AC-14) | a `literal` of `value_kind` `quantity` typed by the node of `ms`, and a member type that is that node; the exact wire vectors are TC-233 QL-01 to QL-04 and TC-280 MU-01 to MU-06 |
| U34 | A unit of compilation declaring `dimension Time; unit s : Time = 1; unit ms : Time = 1/1000 * s;` and `model M = "acme/rpc";`, whose admitted domain package declares base dimension `Rate`, root unit `us` of `Rate` and a unit `ms` of `Rate` (`target` `us`, `scale` `1000`); check `f(d: Quantity<ms>)`, `g(d: Quantity<M::ms>)` and `unit tick : M::Rate = 1/2 * M::us;`; then `unit tick : Rate = 1/2 * M::us;`; then the package also declaring a base dimension `Length` with no unit added, beside a source `dimension Area = M::Length ^ 2; unit m2 : Area = 1;` (FR-142-AC-19) | the first check admits all three: `d` of `f` is typed by the source `ms` node, `d` of `g` by the package unit node `ix://acme/rpc/unit/ms`, which carries no declaration and whose node has `node_id.path` `["scalar_type", "unit", "ix://acme/rpc/unit/ms"]` under the `acme/rpc` `ModelOwner`, a key distinct from the source `ms` node's, and `tick` by the package dimension `Rate`, with no `ambiguous_declaration`; the second refuses `missing_declaration`/`missing-name` at `Rate`; the third refuses `missing_declaration`/`missing-name` by the base-dimension rule at `/semantic_graph/nodes/0/owner`, naming `ix://acme/rpc/dimension/Length` and `m2` |
| U35 | A unit of compilation declaring `dimension Time; unit s : Time = 1;`, `model R = "acme/rpc"` and `model F = "acme/flow"`, each package declaring base dimension `Time` and root unit `s`; check `unit tenth : R::Time = 1/10 * R::s;` and `dimension Speed = R::Time ^ -1 * F::Time;`; then `unit x : Time = 1;` with the source `Time` removed; then `Z::Time` with no alias `Z`; then `R::Speed`; then a second source `dimension Time;`; then a package document with two dimensions of identity `ix://acme/rpc/dimension/Time` (FR-142-AC-20) | the first check admits all with no refusal, `Time`, `R::Time` and `F::Time` three distinct dimensions; the next three each refuse `missing_declaration`/`missing-name` at the name; the fourth refuses `ambiguous_declaration`/`ambiguous-name`; the fifth refuses `invalid_model_binding`/`conflicting-binding` at intake at the later `Dimension.identity` |
| U36 | Over the dimensions of U35 with no dimension equivalence declared: `f(d: Quantity<R::s>)` called as `f(3 R::s)`, `f(3 F::s)` and `f(3 s)`; `3 R::s + 3 F::s`; `3 R::s < 3 F::s`; `convert<Quantity<F::s>>(3 R::s)`; `3 R::s / 3 F::s`; `3 R::s / 3 R::s`; `(3 R::s) * (2 F::s)` beside `(3 R::s) * (2 R::s)`; with `dimension Dur = R::Time; unit dsec : Dur = 1;`, `convert<Quantity<dsec>>(3 R::s)`, then `let c = ((3 R::s) * (1 R::s)) / (1 R::s) in convert<Quantity<dsec>>(c)` (FR-142-AC-21) | the first call is admitted, the second and third refuse `ill_typed`/`type-mismatch` at the argument; the sum, the comparison and the conversion refuse `ill_typed` by incompatible dimensions with no charge; the first quotient has map `R::Time` 1, `F::Time` -1 and is not dimensionless, the second is dimensionless; the two products have unequal compound units; the direct conversion to `dsec` refuses `ill_typed`; the `let` expression is admitted: its binding `c` is `3` of the compound unit with the one term `R::s` at exponent 1 and its body, meeting the map `R::Time` 1 of `Dur`, is `3 dsec` |
| U37 | Over U35, each declaration alone, in this order: `dimension R::Time ~ F::Time by 1 R::s = 1 F::s;`; `dimension R::Time ~ Time by 1 R::s = 1 s;`; `dimension R::Time ~ Z::Time by 1 R::s = 1 Z::s;` with no alias `Z`; `dimension R::Time ~ Nothing by 1 R::s = 1 s;`; `dimension R::Time ~ F::Time by 1 R::s = 1 F::second;` with no `second` in `acme/flow`; `dimension R::Time ~ R::Time by 1 R::s = 1 R::s;`; `dimension R::Time ~ F::Time by 1 R::s = 1 F::s;` then `dimension F::Time ~ R::Time by 1 F::s = 1 R::s;`, then `dimension F::Time ~ R::Time by 1 F::s = 2 R::s;`; `dimension R::Time ~ F::Time by 1 R::m = 1 F::s;` with `R::m` a unit of `Length`; `dimension R::Time ~ F::Time by 1 F::s = 1 R::s;`; `dimension R::Time ~ F::Time by 0 R::s = 1 F::s;` and with `rational(-1, 1)`; `dimension R::Time ~ F::Time by 1 R::s = 1 F::local;` with `unit local : Time = 1 * s + 5;` in `acme/flow`; `dimension R::Time ~ R::Area by 1 R::s = 1 R::m2;` where `acme/rpc` declares `Area = Length ^ 2`; with `dimension Dur = R::Time; unit dsec : Dur = 1;`, `dimension Dur ~ F::Time by 1 dsec = 1 F::s;` without and then after `dimension R::Time ~ F::Time by 1 R::s = 1 F::s;`; `dimension R::Speed ~ F::Speed by 1 R::mps = 1 F::mps;` and then `by 1 R::mps = 2 F::mps` with both speeds `Length / Time` of their package, each `mps` the root of its speed, without and then after `R::Length ~ F::Length by 1 R::m = 1 F::m;` and `R::Time ~ F::Time by 1 R::s = 1 F::s;`; three base dimensions `A`, `B`, `C` with roots `ua`, `ub`, `uc`: `A ~ B by 1 ua = 1 ub;`, `B ~ C by 1 ub = 1000 uc;`, `C ~ A by 1000 uc = 1 ua;` and then the third as `C ~ A by 1 uc = 1 ua;`; the pairs of the previous row in reverse source order (FR-142-AC-22) | the first two are admitted; the third, fourth and fifth refuse `missing_declaration`/`missing-name` at the unresolved name; the sixth refuses `invalid_package`/`definition-cycle` retaining the edge `R::Time -> R::Time`; the seventh admits the first and refuses the second and the third `invalid_package`/`conflicting-definition` retaining both; the next two refuse `invalid_package`/`incompatible-definition` retaining the unit and the dimension node; the zero and the negative number refuse `invalid_package`/`invalid-value`, and so does `F::local`, retaining it and its composed offset `5`; `R::Time ~ R::Area` refuses `incompatible-definition` retaining both nodes; `Dur ~ F::Time` refuses `incompatible-definition` without the base pair and is admitted with it; the speeds are refused `incompatible-definition` without the base pairs, admitted with them, and `by 1 R::mps = 2 F::mps` is refused `incompatible-definition` even with them; the three-cycle is admitted together and, with the third as `by 1 uc = 1 ua`, refused `invalid_package`/`conflicting-definition` at the third retaining all three in source order; reversing the source order of the declarations within a phase changes no decision |
| U38 | Over U35 with `dimension R::Time ~ F::Time by 1 R::s = 1000 F::ms;` and `acme/flow` declaring `unit ms : Time = 1/1000 * s;`: `convert<Quantity<F::s>>(3 R::s)`, `convert<Quantity<F::ms>>(3 R::s)`, `convert<Quantity<R::s>>(1500 F::ms)`, `convert<Quantity<R::s>>(3 F::s) = 3 R::s`, `3 R::s + 3 F::s`, `3 R::s = 3 F::s`, `convert<Quantity<R::s>>(3 F::s) + 3 R::s`, `f(convert<Quantity<R::s>>(3 F::s))`, `f(3 F::s)`, `3 R::s / 3 F::s`, `(3 R::s) * (2 F::s)` beside `(3 R::s) * (2 R::s)`, `convert<Quantity<R::m>>(3 F::s)` with an unrelated `acme/rpc` base dimension `Length` and root `m`; then also `dimension Time ~ F::Time by 1 s = 1 F::s;` and conversions between each pair of the three roots; then `acme/rpc` base `Mass` with root `kg` beside `acme/flow` base `Mass` with no unit, `dimension R::Mass ~ F::Mass by 1 R::kg = 1 F::kg;` and `dimension Force = F::Mass; unit n : Force = 1;`; then `dimension Torque ~ Energy by 1 N_m = 1 J;` over the derived dimensions of the test procedure and `N_m` converted to `J`, then `by 1 N_m = 2 J` (FR-142-AC-23, FR-142-AC-24) | `3 F::s` charging one identification edge; `3000 F::ms` charging two; `3/2 R::s`; `true`; the sum and the comparison refuse `ill_typed` as distinct units, not as incompatible dimensions; `6 R::s`; admitted; `ill_typed`/`type-mismatch` at the argument; the dimensionless `1`; `6` of one compound unit for both products; `ill_typed` for unrelated dimensions; with three roots, a conversion between the two roots that are not the class root charges two edges and one involving the class root charges one; the equivalence refuses `missing_declaration`/`missing-name` at `F::kg`, and the `Force` check refuses `missing_declaration`/`missing-name` by the base-dimension rule naming `ix://acme/flow/dimension/Mass` and `n`; `N_m` to `J` refuses `ill_typed` without the declaration and converts exactly with it, and `by 1 N_m = 2 J` refuses `incompatible-definition` |
| U39 | Negate quantities: `-(2 m)` and then `-(2 m) + 1 m`; `-(3 ms)`; `-(0 m)`; `-(3 m / 1 s)`; and `-(5 degC)` where `degC` is the affine unit of this table (FR-142-AC-25) | `-2 m`, then `-1 m` (dimension `L`); `-3 ms`, still in `ms`; `0 m`; `-3 m/s` in the `m/s` compound unit, the quantity division of `3 m` by `1 s` being negated; and `refused { code: ill_typed }` for the affine unit before any charge, with no value; every non-affine row lowers to `filament.op.quantity.negate` and traverses no edge (FR-322-AC-119) |
| U40 | A unit of compilation with `dimension Time; unit s : Time = 1;`, `model R = "acme/rpc"` (base `Time`, root `s`) and `model G = "acme/clock"` (base `Time`, root `ms`, `unit s : Time = 1000 * ms;`) and, from U38, `acme/flow` (root `s`): `dimension R::Time ~ G::Time by 1 R::s = 1000 G::ms;` beside `dimension R::Time ~ G::Time by 1 R::s = 1 G::s;` (each alone) and `dimension G::Time ~ R::Time by 1000 G::ms = 1 R::s;`; then with the first: `convert<Quantity<G::ms>>(3 R::s)`, `convert<Quantity<R::s>>(1500 G::ms)`, `convert<Quantity<G::s>>(3 R::s)`, `3 R::s / 3 G::ms`, `(3 R::s) * (2 G::ms)`, `3 R::s + 3 G::ms`; then, with `dimension R::Time ~ F::Time by 1 R::s = 1000 F::ms;` also declared, `dimension F::Time ~ G::Time by 1 F::s = 1000 G::ms;` and then `by 1 F::s = 1001 G::ms` in its place (FR-142-AC-26) | the three spellings are admitted and state one root ratio, 1000, the last as the same pair in the other order; `3000 G::ms` charging one edge; `3/2 R::s`; `3 G::s` charging two edges; the dimensionless `1000`; `3/500` of the compound unit with the one term `R::s` at exponent 2; `ill_typed` as distinct units; the `F`-`G` declaration is admitted, the second refused `invalid_package`/`conflicting-definition` at itself retaining the three declarations in source order |

Carried quantity cases. The following rows execute the exact-or-refuse
conversion into a `Quantity<u, C>` carrier (FR-142-AC-27 to FR-142-AC-30) over
the unit graph above. They are outside the `Vector` table so that the typed
public API over the U-vectors keeps its row set; their wire and evaluation
inputs are the cases of
[`quantity-carrier-vectors.json`](../../proposals/checked-package-v2/quantity-carrier-vectors.json).

| Case | Operation | Expected value/disposition |
| --- | --- | --- |
| U41 | Over the unit graph of this table, with `Quantity<m, Int[-2, 2]>` and `Quantity<m, Decimal[-100, 100; 2, 2; exact]>`: pass a `Quantity<m, Int[-2, 2]>` where `Quantity<m>` is required and the reverse; add and negate a carried quantity; compare two; `convert<Quantity<cm>>` of a carried `m` quantity; `convert<Quantity<s>>` of it; and write `Quantity<m, Integer>`, `Quantity<m, Decimal>`, `Quantity<m, Rational>`, `Quantity<m, Text[0, 3; nfc]>` and `Quantity<m, Int[2, -2]>` (FR-142-AC-27) | each of the first five refuses `ill_typed`/`type-mismatch` at the expression before any charge; the `cm` conversion is admitted exactly; the `s` conversion refuses `ill_typed` by incompatible dimensions; each of the five carriers refuses `ill_typed`/`type-mismatch` at the carrier |
| U42 | Execute the exact halves of U07, U16 and U29 as `convert<Quantity<m, Decimal[-100, 100; 2, 2; exact]>>(1 in)`, `convert<Quantity<m, Decimal[-100, 100; 2, 2; exact]>>(25 cm)` and `convert<Quantity<m, Int[-2, 2]>>` of `1 in` and of `2 m`, with the limits of U16 and U29, from [`quantity-carrier-vectors.json`](../../proposals/checked-package-v2/quantity-carrier-vectors.json) `CQ-E01`, `CQ-E02`, `CQ-E07`, `CQ-E08`, `CQ-E12` and `CQ-E13`, and `CQ-E20` for a carrier with `smin < smax`, whose grid is `10^-smax` (FR-142-AC-28) | The exact carried conversion refuses inexact conversion before target-domain admission; the exact `25 cm` and `2 m` cases retain their stated values. Accounting follows the canonical span, reference-edge, S-check and retention schedule; see the cited quantity-carrier vectors. |
| U43 | Execute `CQ-E03` to `CQ-E06`, `CQ-E09` to `CQ-E11`, `CQ-E14` to `CQ-E16`: U08's members and the one-below and one-over values, U17, U18, U29's `3 m` and `250 cm` (`5/2 m`) into `Decimal[-2, 2; 0, 0; exact]` (FR-142-AC-29) | The in-range endpoints succeed; out-of-range endpoints refuse atomically after target-domain checking. The reduced bounds in U17/U29 and the large digit target in U18 are incomplete before a value is exposed; `250 cm` refuses inexact conversion first. |
| U44 | Execute `CQ-E17` to `CQ-E19`: convert `1 in` into `Quantity<m, Decimal[-100, 100; 2, 2; nearest-even]>`, `25 cm` into `Quantity<m, Int[-2, 2; nearest-even]>` and `13/5 m` into the same integer carrier, and `1 in` into `Quantity<m, Decimal[-100, 100; 2, 2; exact]>` naming mode `exact` (FR-142-AC-30) | `(3, 2) m` with U07's `DecimalLoss`; `25 cm` is `0 m` with its loss; `13/5 m` rounds to `3` and then refuses `integer_out_of_domain`; the conversion into the `exact`-moded carrier is the `exact` one of U42 and never rounds; the nearest-even outcomes of U07, U16 and U29 are unchanged, and `CQ-E17` to `CQ-E19` fix the carried forms |

Carried quantity sum cases. The following rows execute `sum<N>` over carried
quantities (FR-142 "Carried quantity sum", FR-142-AC-33 to FR-142-AC-38) over
the unit graph above, outside the `Vector` table as the carried quantity cases
are. They declare `type Li = Quantity<m, Int[-5, 5]>;`,
`type Lp = Quantity<m, Int[1, 5]>;`,
`type Ld = Quantity<m, Decimal[-500, 500; 2, 2; nearest-even]>;`,
`type Lx = Quantity<m, Decimal[-500, 500; 2, 2; exact]>;`,
`type Lr = Quantity<m, Rational[-3, 7; 1, 12]>;` and `type Lm = Quantity<m>;`.
A value row is direct kernel evaluation of `sum<N>(x in q: x)` for a parameter
`q` of `Sequence<N>[0,3]` holding the values shown, under limits large enough
that no charge is denied unless the row states limits, and `x` and `q` make no
charge.

| Case | Operation | Expected value/disposition |
| --- | --- | --- |
| U45 | Check `sum<Li>(x in q: x)` for `q` of `Sequence<Li>[0,3]`; then for `q` of `Sequence<Quantity<m, Int[-5, 5; nearest-even]>>[0,3]`, `Sequence<Quantity<m, Int[-4, 4]>>[0,3]`, `Sequence<Quantity<cm, Int[-5, 5]>>[0,3]`, `Sequence<Lm>[0,3]` and `Sequence<Int[-5, 5]>[0,3]`; then `sum<Lm>(x in q: x)` and `sum<Lm>(x in q: convert<Quantity<m>>(x))` for `q` of `Sequence<Li>[0,3]`; then `sum<Li>(x in p: convert<Quantity<m, Int[-5, 5]>>(x))` for `p` of `Sequence<Quantity<m, Int[-2, 2]>>[0,3]` (FR-142-AC-33) | the first admitted with result type `Li`, lowered to `filament.op.collection.sum.carried_quantity`; each of the next five refuses `ill_typed`/`type-mismatch` at the summand `x` before any charge; `sum<Lm>(x in q: x)` refuses the same; the converted `Lm` sum is admitted as `filament.op.collection.sum.quantity`; the converted `Li` sum is admitted |
| U46 | Over `Li`, `q` holding `2 m, -1 m, 3 m`: first under `L(4,0,0,2,14,3)`; then with `work_units: 13`; then with `integer_bits: 3`, the other counters as in the first (FR-142-AC-34) | `4 m` of type `Li`, with each reached input charged as an `evaluation.collection-visit`; the quantity values are added in the scalar evaluation span, checked against the carried target domain, and the result retained. The reduced W bound yields `incomplete` with the canonical v2 stop descriptor; the reduced integer-bits bound likewise denies before exposing a value. No loss record is produced |
| U47 | Over `Li`, `q` holding `3 m, 3 m, -2 m`; then `5 m, 0 m`; then `-3 m, -2 m`; then link `function s using V(q: Sequence<Li>[0,3]): Li pure { sum<Li>(x in q: x) }` and the same with `q: Sequence<Li>[0,1]` (FR-142-AC-35) | a located undefined outcome at the second summand because the intermediate `6 m` is outside `Int[-5, 5]`, although the final `4 m` would be inside; evaluation stops before visiting the third input or retaining a result and does not produce `integer_out_of_domain`; the next sums return `5 m` and `-5 m`; the linked function is refused with `unproved-range` because its prefix `5 m + 5 m` is not proved inside `Li`; the nonempty-minimum variant is admitted |
| U48 | Over `Li`, `q` empty; over `Lp`, `q` of `Sequence<Lp>[0,3]` empty; then link `function z using V(q: Sequence<Lp>[0,1]): Lp pure { sum<Lp>(x in q: x) }` and the same with `q: Sequence<Lp>[1,1]` (FR-142-AC-36) | `0 m` of type `Li` after result-retention and no addition; a located undefined outcome at the `sum` because `0` is not a member of `Int[1, 5]`; the function over a possibly empty source is refused with `unproved-range`; the version with a proven nonempty source is admitted |
| U49 | Over `Ld`, `q` holding `(125, 2) m, (250, 2) m`; the same over `Lx`; over `Ld`, `q` holding `(400, 2) m, (200, 2) m`; over `Ld`, `q` empty (FR-142-AC-37) | `(375, 2) m` of type `Ld` with no `DecimalLoss`; scalar arithmetic follows the evaluation-span schedule and the result follows result-retention. `(375, 2) m` of type `Lx`, the same value; a located undefined outcome at the addition, the coefficient `600` being above `500`, never `decimal_out_of_domain`; `(0, 2) m` after result-retention |
| U50 | Over `Lr`, `q` holding `1/4 m, 1/3 m`; then `1/2 m, 1/2 m`; then `1/4 m, 1/5 m`; then `6 m, 2 m`; then empty (FR-142-AC-38) | `7/12 m`; `1 m` (reduced `1/1`); a located undefined outcome at the addition, `9/20 m` having a denominator above `12`, never rounded and never `rational_out_of_domain`; the same for `8 m`, its numerator above `7`; `0 m` (`0/1`) after one scalar retain |

Carried quantity sum wire cases. The following rows read the checked-package
wire of `filament.op.collection.sum.carried_quantity` (FR-322 "Carried-quantity
sum", FR-322-AC-389 to FR-322-AC-391). `Q` is the `scalar_type`/`carried_quantity` node of
`Li` (unit `m`, carrier `Int[-5, 5]`, `rounding` `exact`), `Qd` that of `Ld`,
`Qn` that of `Quantity<m, Int[-5, 5; nearest-even]>`, `Q4` that of
`Quantity<m, Int[-4, 4]>`, `Qc` that of `Quantity<cm, Int[-5, 5]>`, `Qr` that
of `Lr`, `Qk` that of `Quantity<m, Decimal[-5, 5; 0, 0; exact]>` (another
carrier kind, mode `exact`), `Um` the unit node of `m`, `Cm` the
`scalar_type`/`compound_unit` node of `m` to the power 1 and `Bm` the
`scalar_type`/`bounded_quantity` node of `Quantity<m>[-5, 5]`. A row not stated otherwise is the application of operator
`collection` with arguments `[reference(q), binder x bounded by Q whose value is reference(x)]`,
`q` a parameter of `Sequence<Li>[0,3]`, `type_argument` member `Q`,
`result_type` `Q`, `mode` `{kind: rounding, value: exact}`, no laws and no
leaves. Every refusal is located at the application.

| Case | Wire | Expected disposition |
| --- | --- | --- |
| CS-01 | The row as stated; the same with `Qd` for `Q` throughout, `q` of `Sequence<Ld>[0,3]` and `mode` `{kind: rounding, value: nearest-even}`; the same with `Qr` for `Q` throughout, `q` of `Sequence<Lr>[0,3]` and `mode` `exact` | each admitted |
| CS-02 | CS-01 with `mode` `{kind: rounding, value: nearest-even}`; the `Qd` row of CS-01 with `mode` `{kind: rounding, value: exact}`; CS-01 with the binder bounded by `Qn`; CS-01 with `result_type` `Qn`; the `Qd` row of CS-01 with the binder bounded by `Um` | each `invalid_package`/`operation-mode-type-mismatch` |
| CS-03 | CS-01 with `mode` `null`; CS-01 with a `laws` entry | `invalid_package`/`operation-mode-mismatch`; `invalid_package`/`operation-law-mismatch` |
| CS-04 | CS-01 with the binder bounded by `Q4`, by `Qc`, by `Qk` and by `Um`; CS-01 with the binder bounded by `Qn`, `result_type` `Qn` and `mode` `{kind: rounding, value: nearest-even}`, the `type_argument` still `Q` | each `ill_typed`/`operator-ineligible` |
| CS-05 | CS-01 with `result_type` `Q4`; with `result_type` `Um` | each `ill_typed`/`operator-ineligible` |
| CS-06 | CS-01 with `type_argument`, binder bound and `result_type` each `Um`, then each `Cm`, then each `Bm`; CS-01 with identity `filament.op.collection.sum.quantity` | each `ill_typed`/`operator-ineligible` |

Quantity power wire cases. The following rows read the checked-package wire of
`filament.op.quantity.pow` (FR-322 "Quantity integer power", FR-322-AC-383) over
the unit graph above, with `d: Quantity<ms>` and `x: Quantity<m2>` parameters.
Each names the application's arguments, its `result_type` and its laws, mode,
member and leaves. A row not stated otherwise has operator `binary`, no laws,
`mode` `null`, no member and no leaves. `N(k)` is the `value`/`literal` node of
`value_kind` `integer` and value `"k"` typed by the builtin Integer node, and
`C[U e, ...]` is the `scalar_type`/`compound_unit` node with those root-unit
terms. Evaluation of the admitted rows is U12, U13 and U21. They are outside
the `Vector` table, as the carried quantity cases are.

| Case | Wire | Expected disposition |
| --- | --- | --- |
| QP-01 | `2 m ^ 2`: `[reference(2 m), reference(N(2))]`, `result_type` `C[m 2]` | admitted; `2 m * 2 m` has the same `result_type` node |
| QP-02 | `d ^ 0`: `[reference(d), reference(N(0))]`, `result_type` `C[]` (`["scalar_type", "compound_unit"]`) | admitted |
| QP-03 | `d ^ 1`: `result_type` `C[s 1]`; then the same with `result_type` the unit node of `ms` | admitted; then `ill_typed`/`operator-ineligible` |
| QP-04 | `x ^ -1`: `[reference(x), reference(N(-1))]`, `result_type` `C[m -2]` | admitted (the base-dimension map of `Area` is `L^2`) |
| QP-05 | `2 m ^ 18446744073709551616`: `result_type` `C[m 18446744073709551616]` | admitted; no machine width bounds the exponent |
| QP-06 | QP-01 with a third argument `reference(N(1))`; QP-01 with the exponent argument removed | each `ill_typed`/`operator-ineligible` |
| QP-07 | QP-01 with the exponent as the inline `literal` `2` typed Integer; as a reference to a `value`/`parameter` node `k: Integer`; as a reference to a `value`/`literal` node of `value_kind` `decimal` | each `ill_typed`/`operator-ineligible` |
| QP-08 | QP-01 with the base a reference to an `integer` literal node; to a parameter of type `Quantity<m, Int[-2, 2]>`; to a `degC` literal node with `result_type` `C[K 2]` | each `ill_typed`/`operator-ineligible` |
| QP-09 | QP-01 with `mode` `{kind: "rounding", value: "exact"}`; QP-01 with a `laws` entry | `invalid_package`/`operation-mode-mismatch`; `invalid_package`/`operation-law-mismatch` |
| QP-10 | QP-01 with `result_type` `C[m 3]` | `ill_typed`/`operator-ineligible` |

For U01, U04 and U07, compare the complete exact affine composition through
the canonical unit, result unit identity, normalized dimension map, original
unit/value provenance and any FR-140 `DecimalLoss`.

Generate finite acyclic same-dimension unit graphs with one canonical root,
nonzero reduced rational scales, rational offsets and bounded quantity values.
The oracle composes exact affine maps through the root, applies FR-140 only at
an explicit decimal target, and normalizes compound dimensions/units. Shrink
edge count, rational magnitude, exponent count and value magnitude while
preserving the selected valid or invalid topology. Mutate every topology rule,
dimension key, zero scale and affine-operation restriction. Exhaust each
`reference.unit-edge`, enclosing `evaluation.span`, required S gate and
retention boundary independently; quantity arithmetic adds no per-operation W.

## Expected Results

Every vector returns the exact quantity or typed refused/incomplete disposition
in the table. No conversion is inferred from equal names or scales. A failure
publishes neither canonical nor target partial values, and exhaustion leaves
independent sibling conversions unchanged.
