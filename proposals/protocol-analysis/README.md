---
type: reference
---
# Protocol-analysis vectors

The protocol-analysis corpus is a set of source programs and complete native
result documents for projection and realizability.

Load the common input context, supply each row's `assessed_root`, and compare
the complete written result with `expected`.

## Input context

The top-level `context` references the complete imported
[model](context/model.json), [native prelude](context/prelude.native), and
[initial snapshot](context/initial.snapshot.json).
Compile the prelude followed by each row's `protocol_source` in the `pkg`
namespace. The snapshot has one `Cell`, `c`, with `v = 0` and `w = 0`;
the `idles` population is empty. Both populations are complete.

The context binds `Flow` over `cells/c` and every role to `test/fill`.
Its explicit universes contain `cells/c` and no `idles`.
Capacity bindings, memory selections and proof bounds are empty.
The model expansion limit is `1000000` candidates.

Take the definition key, profile, role and bounds from the row's expected key.
For realizability, also take `role_knowledge` and `environment` unchanged:
`null` means unstated, while `[]` means explicitly empty.

## Producer context

The top-level `producer` names the analyzer identity and version used by the
realizability expectations. The language runner and protocol reader consume
that producer's records unchanged.
Another producer or version needs its own complete expectations, because the
analyzer is part of a realizability key and may select a different valid witness.

Projection keys omit analyzer identity. Their channel, choice and visibility
premises retain the complete selected source declarations in canonical order.
The role is a canonical checked-node identity.

## Result encoding

The outer result key uses JSON integers for bounds, capacities and delivery
counts. A counterexample body's separate key uses decimal strings for those
quantities. The result schema keeps these encodings distinct.

A refuted witness copies the row's assessed root exactly. Projection identifies
the divergent `PickedUp` action in the `Ship` branch. Its ordered path contains
`PickIt`, then `PickedUp`, so its zero-based position is one.
Realizability identifies the `Done` finish obligation.
