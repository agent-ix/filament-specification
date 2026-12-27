---
id: TC-2130
title: "Qualify SMT translations by type family"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-837
    type: verifies
---

# TC-2130: Qualify SMT translations by type family

## Description

Check the admitted fragment, native-runtime parity and certificate disposition
for each SMT type-family translation.

## Test Procedure

For each family block named by FR-837, execute the declared positive and
boundary corpus through the SMT backend and native runtime using the same
package, type, values, domain and claim identity. Run each declared refusal
case through admission and each proof case through the FR-314 checker. Compare
the complete per-member outcomes and the family qualification record with the
acceptance criteria.

## Vectors

| Vector | Mutation | Expected disposition |
| --- | --- | --- |
| TF-01 | Run at least one positive member for every admitted operation and the declared boundary members for fractions and decimals, records, collections, and text equality | Every family member has SMT and native outcomes over the identical input identity; matching outcomes record agreement, and each family reports its certification disposition (FR-837-AC-1, FR-837-AC-2, FR-837-AC-4) |
| TF-02 | Mutate one family's translation, decoded value, domain or verdict while retaining the corresponding native result | The member records an explicit parity failure with both results; neither result is rewritten as agreement, proof or refutation (FR-837-AC-2) |
| TF-03 | Remove a declared family corpus member or its result | The family is not qualified and the report identifies the missing member; it does not report a complete parity result (FR-837-AC-3) |
| TF-04 | Emit a proof using a rule outside the FR-314 checked rule set, or request an operation outside a family's admitted fragment | The proof cannot settle `certified`; the unsupported operation settles `unsupported` with a typed family or operation cause and no proof/refutation (FR-837-AC-4, FR-837-AC-5) |

## Expected Results

Each family is evaluated independently. A family becomes qualified only when
its declared corpus is fully accounted for without parity failure, its
admitted fragment and refusal boundary are explicit, and its certification
disposition is recorded. An unchecked proof rule never yields `certified`,
and an unqualified family or operation never settles from a partial
translation.
