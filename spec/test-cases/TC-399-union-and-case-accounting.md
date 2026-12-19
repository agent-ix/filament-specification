---
id: TC-399
title: "Union construction and case semantics"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-143
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-146
    type: verifies
---

# TC-399: Union construction and case semantics

## Description

Record union construction order and case evaluation outcomes, including the
applicable value-limit stop behavior.

## Test Procedure

Declare `union Shape { Circle(Integer), Rect(Integer, Integer), Empty }` and
`function area using V (s: Shape): Integer pure { case s { Circle(r): r; Rect(w, h): w * h; Empty: 0 } }`.
Record operand order, selected member, semantic result, and whether a value is
exposed on each outcome.

| Vector | Input | Expected result/disposition |
| --- | --- | --- |
| A01 | evaluate `Shape::Rect(2, 3)` | `2` then `3` evaluated in payload order; completed value has three value occurrences |
| A02 | evaluate `Shape::Empty` | nullary member constructs without evaluating an argument; completed value has one value occurrence |
| A03 | `Shape::Rect(e, 3)` where `e` is a first payload argument whose outcome is undefined | `e`'s undefined outcome is the construction's; `3` is not evaluated and no value is exposed |
| A04 | `area(Shape::Rect(2, 3))` | completed result `6`; only the `Rect` arm is evaluated |
| A05 | A04 with a value limit below the result's required size | portable value-limit stop names the setting, bound, needed size and unit; no result is exposed |
| A06 | A04 with sufficient value and workspace bounds | completed `6` |
| A07 | `area` with a scrutinee whose evaluation is undefined | the undefined outcome is the `case`'s, and no arm is evaluated |

## Expected Results

Union construction exposes a value only after its payload arguments complete;
`case` evaluates only its selected arm body, and a stop exposes no partial
value.
