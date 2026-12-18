---
id: TC-2129
title: "Type and bind assumptions introduced by Kani contract abstraction"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-196
    type: verifies
---
# TC-2129: Type and bind assumptions introduced by Kani contract abstraction

## Description

Check that every assumption introduced by a verified function-contract
abstraction is classified and bound to its checked source, while call-site
preconditions remain checked obligations.

## Test Procedure

Generate a function contract with a `requires` clause, an `ensures` result
predicate, and a `modifies` clause on a typed mutable input. Inspect the typed
assumption manifest and its association with the exact contract proof, caller
and call-site identities. Include a caller-reachable symbolic argument that
violates `requires` while remaining inside the caller's declared domain; run
the caller with the candidate stub and observe the generated call-site
assertion fail on that value. Verify that no assumption filters the value out.
Mutate the manifest by omitting the postcondition, omitting the havoc/type-
validity constraints, classifying `requires` as an assumption, or changing a
clause, type, target or write-set binding.

## Expected Results

The manifest classifies `requires` as a call-site assertion and records every
postcondition and havoc/type-validity assumption with its exact checked clause,
type and target/write-set. The in-domain violating argument reaches a failing
assertion and is not filtered. Every omission, wrong-kind classification or
identity mutation withholds proof credit for the caller.
