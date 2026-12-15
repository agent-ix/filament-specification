---
id: TC-250
title: "Inductive verification obligation negotiation"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-347
    type: verifies
---

# TC-250: Inductive verification obligation negotiation

## Description

Discharge a base case and inductive step over an unbounded collection and a
recursive value type through a registered induction-capable backend.

## Test Procedure

Use the subject and inputs named by FR-347. Execute its
positive case, each declared boundary, and each explicit refusal/non-conclusive
mutation through the real local Rust boundary; compare the complete typed
result and artifact accounting with the criterion.

For FR-347-AC-3 run each integer case through both `analyze` and `prove`
from source and from the emitted checked package. Select property `P`
after a distinct sibling item. Use a different checked induction for that
sibling with distinct parameter nodes of the same types.

1. Let `B` always hold, `P` and `S` always be false and the rank be zero.
   Assign integer zero to the sole parameter node of `B`.
2. Let `B(n)` and `P(n)` both mean `n ≠ 1`. Let `S(x,y)` hold exactly
   when `x = 0 ∧ y = 1`. Give 1 rank one and every other integer rank zero.
   Assign 0 and 1 to the smaller and next parameter nodes of `S`,
   respectively. Repeat with the same bindings listed in reverse order.
3. Change only the predecessor to 2, keeping the same failing next value 1.
   Separately swap the two values while keeping the node identities fixed.
4. In separate mutations omit a step parameter, mix one base and one step
   parameter, add an extra node, substitute the parameter of `P` for that
   of `B`, supply a Boolean for an integer, and substitute the sibling's
   evidence. Also vary the backend and original request index independently.
5. Keep the valid step bindings `x = 0` and `y = 1` from case 2 and change
   only the rank of 1 to zero. Both arguments now have rank zero.
6. Restore case 2's rank and bindings. Repeat the assignment of 0 to the
   smaller parameter node of `S`, retaining the assignment of 1 to the next
   parameter node.

## Expected Results

Every positive and boundary result matches FR-347; a matching base case and
inductive step over an unbounded or recursive domain proves the obligation; a
failing base case or step refutes with its own counterexample; a claim no
registered induction-capable backend can discharge settles `unsupported` with
a warning naming the required capability; with the FR-349 SMT backend
registered, at least one case settles `proved` and at least one settles
`refuted` through it; each mutation returns its exact typed disposition with
source/provenance and preserves independent sibling results.

The first case refutes the base and the second refutes the step in either
assignment order. Both preserve the locus of `P`, the selected backend and
the original request index. Neither `(2,1)` nor `(1,0)` replays the step.
Each malformed or foreign assignment is rejected without repair. None of
the mutations establishes a refutation or changes the sibling's result.
In case 5, `S(0,1) ∧ P(0) ∧ ¬P(1)` still holds, but replay fails because
the rank does not strictly decrease from 1 to its predecessor. In case 6,
the reader rejects the duplicate binding before replay even though the two
values assigned to the repeated node agree.
