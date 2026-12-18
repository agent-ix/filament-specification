# Deterministic execution accounting definition

Definition identity: `filament.value.accounting/v2`.
This successor schedule follows `filament.value.accounting/v1`. V1 and its
evidence remain unchanged. A consumer SHALL explicitly select a supported
identity and refuse an unknown identity before execution; it SHALL NOT infer
or fall back to a policy from counter values.

## Compatibility and counters

V2 preserves the complete `ScalarLimitsV1` object, its eleven required
counters, units, meanings, high-water or cumulative aggregation, overflow
behavior, defaults and setting names from v1. In field order they are
`integer_bits`, `decimal_digits`, `scale_expansion`, `text_input_bytes`,
`text_scalars`, `normalized_scalars`, `unit_edges`, `value_occurrences`,
`work_units`, `result_units` and `projection_bytes`. V2 adds no counter and
does not reinterpret a v1 counter or v1 evidence. Route-owned counter
vocabulary and route-position encoding remain with the owning FSL route; the
caller supplies route-owned increments with their own counter identity.

## Ordered event kinds

The owner emits logical events in canonical reference-cursor order,
independent of completion order, host timing, allocation behavior or physical
polling. This event-kind set is closed:

| Event kind | Boundary and owner |
| --- | --- |
| `evaluation.span` | Before each next contiguous span of at most 64 checked expression nodes between existing charged boundaries. The first checked occurrence locates denial. Scalar arithmetic, comparison, division, modulus, gcd, rounding and normalization add no routine per-operation work debit; existing semantic-size checks still apply. |
| `evaluation.call` | Before argument binding at each reached checked pure-function call. |
| `evaluation.collection-visit` | Before each reached collection occurrence/input element consumed by a checked traversal. Constructor-element and visit hooks for the same input slot in one traversal charge once. |
| `search.state-discover` | At first canonical admission of a distinct state key. |
| `search.edge-commit` | After successor identity and post-state are checked and before edge publication. Equal transition identity with equal post-state coalesces; a distinct edge to a known target counts. |
| `search.candidate-attempt` | Before candidate evaluation in that route's canonical order, using its prescribed route counters, including rejected candidates where defined. |
| `solver.iteration` | Before each canonical iteration, charged to the owning solver or route counter. |
| `replay.event` | In the selected route's canonical replay order. Nested evaluation, trial and checker events keep their own counters. |
| `bulk.capacity-grant` | Before work when the complete size-derived reference envelope is over 256 primitive updates or additional evaluation-owned canonical capacity is over 512 bytes. These thresholds are inclusive for ordinary treatment. Capacity grants precede allocation and charge one W per started 512 canonical bytes of full additional capacity. |
| `bulk.compute-grant` | Before entering a value-dependent kernel when the complete size-derived reference envelope is over 256 primitive updates. Charge the whole envelope in ordered blocks of 256 updates; unused credits are not skipped or refunded. Multiply includes a separate buffer-initialization phase, a contiguous row-major cross-product sequence, and an `n+m+1` finish/normalization pass. |
| `result-retention` | Before retaining a result, independently gate R after W. This event adds no W. |
| `projection-retention` | Before copying a projection, independently gate P after R. This event adds no W. |

Existing scalar size/high-water counters, storage gates and route-owned
counters remain distinct. The event stream does not turn every route event
into `work_units`. Route counter vocabulary and route-position encoding remain
with the owning FSL route. A shim is not an event. Descriptor bookkeeping and
physical cancellation polls have zero logical cost.

## Grant and atomic denial record

At each event the owner proposes its complete checked delta against the current
paid snapshot. It checks every affected counter using non-wrapping arithmetic,
then atomically commits all increments and advances the paid event prefix, or
commits none. An exact request that fails leaves all its prior spend intact. A
denied event changes no consumed counter and publishes no partial value. For
simultaneous counter failures at one event, report the first field in
`ScalarLimitsV1` order. An unrepresentable next charge denies before
narrowing, allocation or semantic work.

The stop record identifies the selected policy, denied or pending event kind
and ordinal, checked `Location` or owner route position, applicable cause or
counter and attempted increment when defined, and the unchanged paid
snapshot. For caller cancellation after grant k, report the fixed descriptor
for pending event k+1 and the paid snapshot through k, never event k. The
descriptor is fixed at grant k, including a statically known continuation
when the next action depends on k. After the final grant it is the
return/settlement boundary. Cancellation is neither a fabricated budget
denial nor a synthetic debit.

## Stop precedence and physical failure

Qualification-injected denial follows caller cancellation. Simultaneous Exact
size denials use v1 field order. Next apply route gates/local caps in route
order, then W, R, P, storage, and later-ranked physical/runtime failures. An
earlier canonical event wins over any later gate. The route owner defines its
counter vocabulary and position; it does not change the v2 event identity.

Allocation/backend failure is physical and outside logical identity. Return a
typed error carrying the unchanged paid snapshot and no partial value. It does
not invent an accounting stop record or roll back successful earlier grants.

## Public descriptor boundary and open points

Public stop evidence exposes the descriptor for the denied or pending event;
the complete ordered event stream remains a kernel/owner boundary. Exact
event-kind identifiers are defined here. The kernel uses a closed Rust enum
and needs no wire encoding. Remaining encoding details (serialized descriptor
field widths and `Location` representation), route-specific counter
vocabulary, and the bounded typed physical-allocation error representation
remain with their owning standards/implementation boundary. Any additional
event family or altered schedule requires FSpec and Exact agreement and a new
policy identity. V1 is not amended.

## Acceptance vectors

`value-accounting-v2-stop-vectors.json` is the independent, hand-derived
oracle. Each case states the event order and expected paid prefix, denial or
cancellation descriptor, effective limits and snapshot. The implementation
does not generate expected observations from itself.
