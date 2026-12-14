---
id: interface_011
title: "I11 effect decision and receipt"
type: interface
relationships:
  - target: ix://agent-ix/filament-specification/FR-329
    type: references
  - target: ix://agent-ix/filament-specification/FR-835
    type: references
  - target: ix://agent-ix/filament-specification/FR-182
    type: references
---

# [interface_011] I11 effect decision and receipt

## Features

| Feature | Kind |
| --- | --- |
| authorize | operation |
| reconcile | operation |

## Contract

```yaml
name: EffectDecisionReceipt
associated_types: [DecisionId, Approval, AuthorityGrant, EffectAdapterManifest, IdempotencyKey, EffectRequest, Receipt]
operations:
  - { name: authorize, inputs: [typed decision, approval (FR-182), authority grant, adapter manifest (FR-835), now], output: authorized request or refusal, semantics: binds the approval and validates actor subject action scope rights and expiry against the manifest }
  - { name: reconcile, inputs: [request, idempotency key, receipt], output: one attributed outcome, semantics: duplicate delivery cannot create another effect request }
invariants:
  - evaluators emit decisions but perform no effects
  - transport receipt is not business effect evidence
```
