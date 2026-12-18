# Captured frame replay vectors

These directories preserve raw CLI artifacts captured by Driver revision
`1ca3cf20fa6645baf6fc7cdcb7f22ce6b9551ac9`, before the
`native-frame-replay/2` request format. The current request documents have not
been run by a /2-capable Driver. The stored CLI outputs are historical
provenance only and do not qualify V1-BACK-006; that row remains a recorded
gap pending retained-frame reader evidence and a current-format capture.

The reproduced directory retains the source capture's producer result and
output files. They are not evidence that the current request documents produce
those outcomes.

The refusal directory changes the envelope operation from `deposit` to
`withdraw` at `/envelope/replay_target/frame_operation/operation`. Reversing
that one replacement at byte offset 57071 reconstructs
`reproduced/request.json`; it does not reconstruct the original /1 capture.
All five provision files are byte-identical to the reproduced case.

The permitted-sibling directory retains the corresponding historical output
files for provenance. They do not establish a /2 Driver outcome.

The [capture evidence](provenance/README.md) identifies the producer, tool
versions, backend launches, and original output files.

The three request documents use FR-336's current
`native-frame-replay/2` format and fixed
`accounting_identity: filament.value.accounting/v2`; request
`accounting_limits` and envelope `run_limits` are separate and equal in these
documents. Each nested `ReplayRequest` also carries its fixed
`accounting_policy: filament.value.accounting/v2`. The checked packages include the required
`clause_population_bounds` and `clause_population_domains` members. The
historical CLI files remain provenance artifacts, not current-format results.

The official corpus adapter accepts the generic `ReplayRequest` for
`runtime/replay`. These standalone public CLI vectors sit outside the
generic adapter's qualification coverage.
