---
id: FR-841
title: "Confirm implementation evidence against the original obligation"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-838
    type: constrains
  - target: ix://agent-ix/filament-specification/FR-840
    type: references
---
# FR-841: Confirm implementation evidence against the original obligation

## Description

For each linked proof the settlement owner SHALL accept exactly one terminal result for the original request index after checking the complete ordered evidence inventory.

## Behavior

The runner consumes the sealed [FR-840](FR-840-lower-checked-proof-programs.md) program, selected tool configuration and enclosing limits. It SHALL bind each launch and report to the same immutable production subject, actual invocation options, shape layout and original scope. [ADR-005](../../decisions/ADR-005-kani-generation-ownership.md) §§9–11 defines the lifecycle, experiments and controls.

The runner SHALL enforce the [FR-838](FR-838-define-proof-meaning-for-every-shape-and-rule-kind.md) ceilings from intake through teardown on retained host data and all descendants together. A stop is final. A successful result requires all mandatory checks, feasible premises and applicable covers. A tool failure or unproved obligation supplies no violating input on its own.

For a candidate the runner SHALL decode the complete bounded transcript once, verify the original domain and execute each owed production call once from the retained snapshot. For input-only failures the evaluator reads the original named inputs without calling an implementation. The settlement owner SHALL confirm the selected claim on the resulting observations, including the precise failing position. Search evidence and models cannot replace this observation. The outcome preserves the scope, basis, assumptions and certification of the selected route.

Every settled item SHALL expose trust assumptions in the evidence record and both output renderings. Record the full ADR-005 §4 library policy, version, digest, actually used subset and external receipt identities, including an empty used subset for non-Verus and stopped items. Keep this information outside the closed FR-331 proof basis. Recheck the seal before consumption. Changing the policy invalidates dependent evidence.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-841-AC-1 | A child that outlives its parent, a witness pass and a native replay use the remaining common allowance. A timeout or aggregate memory stop cannot be overwritten by a late successful report. | Test |
| FR-841-AC-2 | A missing mandatory cover, unrealizable premise, failed unwinding assertion or zero goal checks produces no proof. | Test |
| FR-841-AC-3 | An edited transcript, substituted body, wrong source image or nonreproducing observation yields no refutation. Successful confirmation presents the original rule names without a second implementation call. | Test |
| FR-841-AC-4 | An exact two-call contract retains exhaustive settlement under a one-step wrapper. A monitored search without a violation retains its bound and receives no proof credit. | Test |
| FR-841-AC-5 | For each of the five command cases in the decision, source and checked package agree on the healthy result, mutant, invocation count and replay. Tool versions, limits, elapsed time and aggregate peak are present. | Test |
| FR-841-AC-6 | A changed theorem, forbidden axiom or altered finite segment fails checked import. No checked model artifact supplies an implementation observation. | Test |
| FR-841-AC-7 | Reject an unlisted method without a matching receipt, a changed policy digest and an omitted trust list. Preserve both used and unused policy entries in reported assumptions. | Test |

## Dependencies

[FR-838](FR-838-define-proof-meaning-for-every-shape-and-rule-kind.md) defines the subjects and result limits. [FR-839](FR-839-check-bounded-transition-products.md) defines the transition product.
