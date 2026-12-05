---
id: TC-2121
title: "Native generation resolves a function claim as analyze does"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-834
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-484
    type: references
---

# TC-2121: Native generation resolves a function claim as analyze does

## Description

Verify [FR-834-AC-23](../functional/tooling/FR-834-carry-generate-requests-and-results-as-documents.md#acceptance-criteria),
FR-834-AC-24 and FR-834-AC-25. A function named as a `value-validity` claim
resolves by the rule in FR-484 "Claim" and the FR-290 claim-form table, the
same rule analyze uses.

## Test Procedure

1. PLANNED/UNRUN (QSL-4266: until the clause harness lands `Small` settles
   `unsupported` by FR-834-AC-6 and the generator is not called; the
   unresolved-name repeat is active). Over `function Small using v(n: Int[0, 9]): Boolean pure { n <= 9 }`,
   submit the item `{claim: "Small", kind: "value-validity", target:
   "proof-harness"}` with a valid `kani` context and a registry advertising
   Kani `value-validity` `bounded`. Verify the Kani generator is called once
   with the claim (Small's body root, its least `claim`/`declaration`
   occurrence) and that every artifact source map names that node and
   occurrence. Verify an analyze item over the same name echoes the same
   occurrence. Repeat with a claim name no declaration carries and verify that
   item settles `invalid-request` with its request index.
2. PLANNED/UNRUN for the `Small` clause only (QSL-4266: `Small` generates once
   the clause harness lands; the `negate` and `ambiguous-backend` checks are
   active). Add a non-`Boolean` function `negate` and submit
   `{claim: "negate", kind: "value-validity", backend: "kani", target:
   "proof-harness"}` beside the supported `Small` item. Verify `negate` is not
   `invalid-request` and settles `unsupported` with
   `unsupported_projection`/`unsupported-requested-capability`, its diagnostic
   naming kind `value-validity`, backend `kani`, target `proof-harness` and
   `negate`'s declaration locus, that the Kani generator is not called for it, with no artifact or target file, and that
   `Small` still generates. Repeat without `backend` over a registry with two
   `value-validity` candidates and verify `ambiguous-backend`.
3. Submit the same item shape for a `Boolean` function whose body is a literal
   (`{ true }`) and for one whose body is a parameter. Verify each settles
   `unsupported` with the same four named fields, naming the function's
   declaration locus, and that the generator is never called.

## Expected Results

- A `Boolean` function with a clause body resolves to its body-root occurrence,
  as analyze resolves it.
- A non-`Boolean` function, and a `Boolean` function with no clause occurrence,
  resolve and settle `unsupported` with the full diagnostic; FR-290 backend
  selection keeps precedence.
