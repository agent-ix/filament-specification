---
id: TC-213
title: "Relational and hyperproperty analysis"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-191
    type: verifies
---

# TC-213: Relational and hyperproperty analysis

## Description

Evaluate paired executions and mixed trace quantifiers with complete and incomplete domains.

## Test Procedure

Use the subject and inputs named by FR-191. Execute its positive case, each declared boundary, and each explicit refusal/non-conclusive mutation through the real local Rust boundary; compare the complete typed result and artifact accounting with the criterion.

For FR-191-AC-7, use FR-739's worked finite population with the equality
body under `forall x exists y`, then `exists y forall x`. Check the exact
finite result under each prefix, allowing the existential search to stop on
a deciding true completion. Apply the effective certified-proof selection
without changing the population, prefix or evaluator.

## Expected Results

Every positive and boundary result matches FR-191; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results.

The `forall x exists y` case is `proved`, `exhaustive`, `uncertified` when
certification is not required; the reversed prefix refutes. Short-circuiting
does not skip a needed tuple or claim a Kani check/certificate. Requiring
certification changes only the otherwise uncertified proof to the existing
`proof-not-certified` result.
