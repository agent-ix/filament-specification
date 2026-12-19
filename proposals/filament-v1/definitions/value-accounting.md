# Value limits and stops

Every implementation of complete-value semantics SHALL apply the value limits
and stop rules in this definition. Limits describe admitted values and retained
storage; they do not assign a price to computation.

## Value limits

A value limit bounds one semantic value at the language-level boundary where
the value is an operand or a result:

| Setting | Size measured |
| --- | --- |
| `integer_bits` | Magnitude bits of an integer (zero has one bit). |
| `decimal_digits` | Base-ten coefficient digits of a decimal (zero has one digit). |
| `scale_expansion` | Decimal places expanded by one operation. |
| `text_input_bytes` | Raw bytes of one text input. |
| `text_scalars` | Unicode scalar values in one text operand. |
| `normalized_scalars` | Unicode scalar values after normalization. |
| `unit_edges` | Edges in one unit conversion path. |
| `value_occurrences` | Typed value occurrences in one collection, map, or composite. |

### V1 — semantic values

Every semantic operand and result SHALL fit its applicable value limits. An
operation whose mathematical result exceeds a limit SHALL return a
`value-limit` stop naming the setting, bound, needed size, and unit. A fused
expression still checks each language-level operation boundary; for example,
the multiplication in `(a * b) / b` is checked before division.

`needed` SHALL be a closed tagged value: `{"kind":"exact","size":"N"}`
for an exact size, `{"kind":"at-least","size":"N"}` for a numeric lower
bound that proves the limit is exceeded, or `{"kind":"unrepresentable"}`
when neither an exact size nor a useful representable lower bound is
available. Sizes are canonical nonnegative decimal strings in the stop's
unit. A bare `at-least` without a numeric lower bound is invalid. A workspace
denial is distinct from a value-limit refusal. Each operation defines the
order in which simultaneous failures are reported.

### V2 — bounded workspace

Before allocating or looping, an implementation SHALL derive a checked
workspace bound from every admitted dimension of the operation. It SHALL
refuse before work when a proven lower bound exceeds the value limit, and may
proceed when its checked workspace bound fits. Bounds are operation-specific:
integer products use at most `2B` bits; rational sums at most `2B+1`; powers
use the bracket `[e(b−1)+1, e·b]` as a fast bound. The portable
For an integer-valued power with nonnegative integer exponent `e`, the
`power_product_bits(base, e)` rule resolves an ambiguous bracket without
constructing the power: for an integer `base` with `|base| > 1`, refine a certified fixed-
point interval for `log2(|base|)` until multiplying both ends by `e`
gives the same integer floor; that floor plus one is the exact magnitude-bit
size. If `|base|` is a power of two, use `e * log2(|base|) + 1`
directly with checked arithmetic. Handle exponent zero, exponent one and bases
`0`, `1` and `−1` by their exact mathematical results before refinement.
Refinement uses a bounded workspace arena. For a refinement at fractional
precision `p`, let `b` be the magnitude-bit length of `|base|` and
`q = ceil(log2(e + 1))`. The checked byte request is
`64 + 4 * ceil((b + p + q + 2) / 8)`; the four limb buffers hold the interval
endpoints, their products by `e`, and multiplication temporaries. The
implementation SHALL check this request before allocating the next refinement
step and SHALL use no refinement storage outside the admitted arena. Start at
`p = 32` and double `p` after an ambiguous interval, with checked arithmetic.
If the next request exceeds the operation's admitted workspace grant, return
a top-level `Physical` stop with nested `PhysicalStop` class `workspace`,
setting `workspace.bytes`, the grant as `bound`, and the checked request as
`requested`; it SHALL NOT continue refinement or turn this denial into a
semantic value-limit stop. Power-of-two bases and the exact special cases do
not enter refinement. A fitting workspace lets the interval continue until
the exact size is distinguished.
If checked arithmetic cannot represent the exact size, report the greatest
representable numeric lower bound established by the calculation as
`at-least`; otherwise use `exact`. For example, `3^2` has exact size 4 bits,
so under `integer_bits: 3` the stop is
`{"kind":"exact","size":"4"}` rather than a refusal based on the
inconclusive `[3,4]` bracket. Decimal scratch is bounded by input bits, digits and scale;
unit paths are checked per edge; text operands and combined scratch are
bounded separately; set and map builders admit source length and count only
distinct members; equality admits payload bytes and type-graph nodes.

Raw input bytes, scale distances, and unit-path lengths have their own checks.
An implementation SHALL NOT allocate or loop in proportion to an unchecked
size.

### V3 — finite defaults

Every value limit SHALL have a finite, practical default calibrated against
the examples, conformance corpus and test suites with headroom. `u64::MAX` is
not a default. A caller may explicitly raise a limit.

### V4 — input decoding

Readers of packages, requests, certificates, frames and other external values
SHALL check byte and node limits as they decode, before constructing the
corresponding values.

## Storage limits

Each owner of working or retained data SHALL have a byte limit. It reserves
the required capacity before growing and releases that reservation when the
data is dropped. This applies to collection builders and keys, session storage
for suspended tasks and pending operands, mandatory checker data, and retained
traces. Logical retained size includes spilled keys. Optional caches SHALL
respect a byte cap by skipping entries or evicting them safely. Storage limits
bound memory independently of operation counts.

## Deadlines

Every finite route SHALL inherit one monotonic deadline at intake that applies
through publication of its result. A request may shorten that deadline. The
deadline SHALL NOT be disabled for external replay, independent checking,
servers, or third-party packages. Streaming monitors SHALL bound the open and
resume operations and each record or batch. An explicitly trusted local run
may disable its default deadline for a long offline job.

## Stops

Every route reports a portable stop record. Semantic, search, live-frame,
deadline, cancellation and input stops use `cause` values `value-limit`,
`search-limit`, `live-frames`, `deadline`, `cancelled` and `input-limit`. For a
configured value, search, live-frame or input limit, the record names
`setting`, `bound`, `needed`, and its unit. It also contains the operation's
source `location` and call stack, and the route's search `position` when one
exists (such as a state, step, sample, candidate or replay event).

Workspace and storage denials are physical stops, not additional top-level
causes and not semantic value-limit refusals. Their portable form nests a
`PhysicalStop` under the top-level `Physical` stop as
`physical-stop { class, setting, bound, requested, unit }`; `class` is
`workspace` or `storage`, `bound` is the configured byte limit, and `requested`
is the exact requested byte count. These records do not use semantic `needed`.
This projection preserves QSL-4936 §7 R1's per-owner storage reservations and
§7 R2's per-operation workspace admission within §3.6's physical-stop
taxonomy; §3.4's `cause` values remain for the other portable stop classes.

Value, search, live-frame and input-limit stops are deterministic for the same
package, inputs and limits. Workspace and storage denials are deterministic
for the same owner, request and admission order. Deadline and cancellation
stops may differ by backend or machine. All settle as stops, never as semantic
verdicts; an independent checker that stops establishes nothing about the
checked claim.

The diagnostic evaluator step counter has one `u64` per execution, shared
across nested evaluator loops, calls and resumes, and numbered from one. An
optional stop-at-step `N` is injected before dispatch `N` has effects; a stop
inside a kernel operation therefore replays from that operation's entry. The
counter is diagnostic only: it may support progress display, implementation-
local diagnostics accompanying a stop, and optional stop-at-step reproduction
on the same build. It SHALL NOT be a field of the standard stop record or a
conformance vector, be
compared between backends or builds, be stored in certificates or identities,
have a default limit, or affect any semantic outcome. Tests SHALL NOT assert
its exact value except for stop-at-step reproduction on one build. Parallel
routes keep one counter per worker; stop-at-step reproduction is offered only
for a single-threaded route or one deterministic by construction.
