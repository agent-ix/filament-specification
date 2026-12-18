# Captured frame replay vectors

These vectors preserve historical `fsl replay` outcomes for a retained Kani
counterexample and the Twin model. Each case includes the current FrameReplayRequest
shape, its complete input closure, and the original captured JSON and text
outcomes. The request format was advanced after capture; these outcomes are
reference records, not rerun results for the current request documents.

| Case | Exit | Expected outcome |
| --- | --- | --- |
| [Reproduced](reproduced/cli-json.stdout) | 10 | Witness violation, reproduced-with-evaluated-witness, false |
| [Refused](refused/cli-json.stdout) | 20 | Invalid request, envelope target collision, null result |
| [Permitted sibling](permitted-sibling/cli-json.stdout) | 0 | Witness Inconclusive, Verdicts disagreement, true |

The reproduced capture records the original forbidden write to
`account.audit`. Its [complete native result](reproduced/typed-producer-result.txt)
retains the claimed write and the found `unauthorized-change` witness.
The CLI projects the native row and outcome with the original violation exit.

The refusal capture changes the envelope operation from `deposit` to `withdraw` at
`/envelope/replay_target/frame_operation/operation`. Reversing that one
replacement at byte offset 56906 recovers the original request bytes.
All five provision files are byte-identical to the reproduced case.

The permitted-sibling capture runs the permitted implementation on the same
retained playback. It preserves the original claim and records no found
change. Outer Success and exit 0 accompany an Inconclusive result with
proved Violation and replayed Success. Both native outcomes use the Witness
arm and preserve the original source, package, and occurrence identities.

The [capture evidence](provenance/README.md) identifies the producer, tool
versions, backend launches, and original output files.

The three request documents use FR-336's current
`native-frame-replay/2` format and fixed
`accounting_identity: filament.value.accounting/v2`; request
`accounting_limits` and envelope `run_limits` remain separate. The captured
CLI outcomes are historical captures from Driver revision
`1ca3cf20fa6645baf6fc7cdcb7f22ce6b9551ac9`, before this transport amendment;
they are not evidence that that older Driver accepts the v2 request format.
The fixtures preserve the original proved package. Later checked-package
schemas require `clause_population_bounds` and `clause_population_domains` in
`checked_term_data`.

The official corpus adapter accepts the generic `ReplayRequest` for
`runtime/replay`. These standalone public CLI vectors sit outside the
generic adapter's qualification coverage.
