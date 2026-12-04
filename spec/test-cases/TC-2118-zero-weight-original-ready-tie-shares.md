---
id: TC-2118
title: "Zero-weight original-Ready tie shares"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-420
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-406
    type: verifies
---

# TC-2118: Zero-weight original-Ready tie shares

## Description

Verify [FR-420-AC-8](../functional/analysis/FR-420-sample-stochastic-timed-models.md#acceptance-criteria)
and the timed scope of
[FR-406-AC-7](../functional/analysis/FR-406-interpret-probabilistic-models.md#acceptance-criteria)
against ADR-024 PM-2's immutable original-Ready shares. Distinguish this law
from repeatedly drawing uniformly among the currently eligible operations.

## Test Procedure

1. Use a timed model whose original Ready set is `A0`, `A1` of operation `A`
   and `B0` of operation `B`. All have deterministic given delay 1 ms and
   operation weights `A = B = 0`. Each fires at most once in this tie and
   leaves the other identities enabled; record their firing order. Compute
   exact probabilities for the first pick, for the next pick conditional on
   `A0` having fired first, and for `B0` being last. Repeat with `A = B = 1`.
2. Add original Ready `C0` with positive operation weight and given delay
   2 ms. Recompute the first 1 ms tie. In a separate variant give `C0` delay
   1 ms; after `C0` fires it is no longer eligible and leaves all three zero
   identities enabled. Compute the remaining tie distribution.
3. In a further 1 ms variant let `C` have two original Ready identities
   `C0`, `C1`, with weight 1, and let `C1` initially be enabled. Firing `C0`
   disables `C1`; the zero identities stay enabled. Firing `A0` re-enables
   the unpicked `C1`, which leaves `A1`, `B0` enabled when it fires.
   Compute each pick conditional on the prefix `C0`, `A0`. Also check a
   variant where `A0` does not re-enable `C1`, and a terminal prefix with no
   unpicked original tied identity enabled.
4. Independently reconstruct the race law and compare both step-1 exact
   discriminators. Submit changed probabilities `A1 = B0 = 1/2` after
   `A0`, and changed `B0`-last probability `1/4`, as negative controls.

## Expected Results

- Step 1: `N_A = 2`, `N_B = 1` stay fixed. Zero fallback shares `1/2`,
  `1/2`, `1` yield first-pick probabilities `1/4`, `1/4`, `1/2`.
  After `A0`, the remaining shares `1/2`, `1` normalize to `A1 = 1/3`,
  `B0 = 2/3`. The two prefixes `A0,A1` and `A1,A0` each have probability
  `(1/4)*(1/3) = 1/12`, so `B0` is last with probability `1/6`.
  Weight one on both operations gives exactly the same probabilities.
- Step 2: positive `C0` outside the minimum does not suppress the 1 ms
  zero tie, whose probabilities remain those of step 1. In the same-minimum
  variant `C0` fires first with probability 1, then the exhausted positive
  operation does not suppress fallback. The zero tie again has step 1's law.
- Step 3: `C0` and `C1` initially each have probability `1/2`; zeros have
  probability 0. After `C0`, disabled `C1` has probability 0 and the zeros
  have step 1's first-pick probabilities. After `C0,A0`, re-enabled `C1`
  fires next with probability 1, retaining share `1/2` (`N_C = 2`), then
  `A1`, `B0` have probabilities `1/3`, `2/3`. Without re-enabling `C1`,
  these two probabilities apply immediately after `C0,A0`. No identity
  fires twice in a tie; no disabled identity is picked. Once no unpicked
  original tied identity is enabled, the tie ends and the next race draws
  afresh, rather than adding a new identity to the old tie.
- Step 4: the independent reconstruction gives `1/3`, `2/3` and `1/6` and
  rejects both negative controls. Authored expected results alone do not
  establish implementation or independent-checker acceptance.
