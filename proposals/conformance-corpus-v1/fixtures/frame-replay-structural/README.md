# Retained-frame structural examples

These are schema-only examples for FR-336-AC-24. They are not replayable
producer output, backend receipts, semantic admission results or capability
primary vectors. The enclosing request in the Rust controls reuses the
published replay-request's checked-package shape and node identity space;
that function package does not establish a checked frame. The transcript is
synthetic and the zero budgets are structural values only.

`packet.json` spells all eleven retained packet members and all five payload
members, with two distinct ordered profiles and declared domains.
`changes.json` spells every change variant and both link differences.
`input-source.json` carries two ordered canonical parameter-keyed assignments;
their NodeId shapes do not establish semantic parameter binding.
The tests mutate one valid shape at a time for structural refusals, preserve
every output member and canonicalize through the existing JCS owner.

`model.semantic-ir.json` is the unchanged ConfigVersion model from FSL's
`examples/config-version` (the adjacent original license is retained). Its
`package.identity` has no authority and is distinct from transport row labels.
`invocation.json`, `pre.json` and `post.json` illustrate the separate two-label
state document identity domain and reference chain. They establish identity
transport shape only, not model/state admission or frame replay validity.

The raw duplicate-member fixture is a consumer-reader adverse: JSON Schema
over an already parsed object cannot detect that duplicate. Driver/Codegen
must run the published raw bytes through their original strict intake.
Similarly, pair collisions, independent selection, row/document binding,
duplicate package identities, caller denial, cancellation, differing claimed
changes and Verdicts/NoValue require the owning semantic intake/executor.
The [captured frame replay vectors](../frame-replay-captured/README.md) retain
historical `/1` CLI artifacts as provenance only. They do not establish a
`/2` CLI outcome or backend replay validity. These structural examples do not
use that capture or exercise the public CLI.
