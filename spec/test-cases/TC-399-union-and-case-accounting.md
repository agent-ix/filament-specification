---
id: TC-399
title: "Union construction and case accounting"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-143
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-146
    type: verifies
---

# TC-399: Union construction and case accounting

## Description

Record the v2 events at semantic boundaries during union construction and
`case` evaluation. Scalar expression work uses `evaluation.span`, reached calls
use `evaluation.call`, and completed values use the `result-retention` R gate;
construction and arm selection add no event of their own.

## Test Procedure

Declare `union Shape { Circle(Integer), Rect(Integer, Integer), Empty }` and
`function area using V (s: Shape): Integer pure { case s { Circle(r): r; Rect(w, h): w * h; Empty: 0 } }`.
Record each v2 event descriptor, its counter amounts and its order. Do not add
per-constructor, per-arm or per-arithmetic W events.

| Vector | Input | Expected result/disposition |
| --- | --- | --- |
| A01 | evaluate `Shape::Rect(2, 3)` | the constructor's scalar work is covered by its enclosing `evaluation.span`; one `result-retention` applies `value_occurrences = 3` and `result_units += 3`; no constructor-specific event |
| A02 | evaluate `Shape::Empty` | the enclosing `evaluation.span` covers construction; one `result-retention` applies `value_occurrences = 1` and `result_units += 1`; no argument is evaluated |
| A03 | `Shape::Rect(e, 3)` where `e` is a first payload argument whose outcome is undefined | `e`'s undefined outcome is the construction's; `3` is neither evaluated nor charged, and no `result-retention` event occurs |
| A04 | `area(Shape::Rect(2, 3))` | A01's scalar span and retention, then `evaluation.call` before argument binding, then a scalar span for the selected body and result retention; no charge for arm selection or payload binding, and none for the `Circle` or `Empty` arm |
| A05 | A04 under a `work_units` limit equal to its total | completed `6` |
| A06 | A04 under a `work_units` limit one below its total | `incomplete` with the complete v2 `limit-denied` event stop descriptor at the first denied event, including identity, event ordinals, counter/bound/setting, consumed and attempted amounts, next charge, and paid snapshot |
| A07 | `area` with a scrutinee whose evaluation is undefined | the undefined outcome is the `case`'s, and no arm is evaluated or charged |

## Expected Results

Union construction has no constructor-specific event; its scalar work and
retention use the enclosing span and R gate. A `case` uses the scrutinee's
existing events and evaluates only the selected arm. A denied event returns
incomplete with no partial value.
