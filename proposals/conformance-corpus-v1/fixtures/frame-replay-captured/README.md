# Captured frame replay vectors

These vectors exercise `fsl replay` with a retained Kani counterexample and
the Twin model. Each case includes the request, its complete input closure,
and the captured JSON and text outcomes.

## Replay the cases

Put `fsl` built from Driver `811135c716090ce2f631eaf53b34e1342c2163bb` on
your path. From the directory containing this README, run:

```sh
(cd reproduced && fsl replay request.json --format json)
(cd reproduced && fsl replay request.json --format text)
(cd refused && fsl replay request.json --format json)
(cd refused && fsl replay request.json --format text)
(cd permitted-sibling && fsl replay request.json --format json)
(cd permitted-sibling && fsl replay request.json --format text)
```

Compare stdout, stderr and the exit code with the corresponding
`cli-json.*` and `cli-text.*` files in each case. The empty stderr files
are part of the capture.

| Case | Exit | Expected outcome |
| --- | --- | --- |
| [Reproduced](reproduced/cli-json.stdout) | 10 | Witness violation, reproduced-with-evaluated-witness, false |
| [Refused](refused/cli-json.stdout) | 20 | Invalid request, envelope target collision, null result |
| [Permitted sibling](permitted-sibling/cli-json.stdout) | 0 | Witness Inconclusive, Verdicts disagreement, true |

The passing replay reproduces the original forbidden write to
`account.audit`. Its [complete native result](reproduced/typed-producer-result.txt)
retains the claimed write and the found `unauthorized-change` witness.
The CLI projects the native row and outcome with the original violation exit.

The refusal changes the envelope operation from `deposit` to `withdraw` at
`/envelope/replay_target/frame_operation/operation`. Reversing that one
replacement at byte offset 56906 recovers the original request bytes.
All five provision files are byte-identical to the reproduced case.

The permitted sibling runs the permitted implementation on the same
retained playback. It preserves the original claim and records no found
change. Outer Success and exit 0 accompany an Inconclusive result with
proved Violation and replayed Success. Both native outcomes use the Witness
arm and preserve the original source, package, and occurrence identities.

The [capture evidence](provenance/README.md) identifies the producer, tool
versions, backend launches, and original output files.

The three requests use the `FrameReplayRequest` schema from standard revision
`1ca3cf20fa6645baf6fc7cdcb7f22ce6b9551ac9`, which the captured Driver uses.
Later checked-package schemas require `clause_population_bounds` and
`clause_population_domains` in `checked_term_data`. These fixtures preserve
the original proved package. Use the pinned Driver to replay them.

The official corpus adapter accepts the generic `ReplayRequest` for
`runtime/replay`. These standalone public CLI vectors sit outside the
generic adapter's qualification coverage.
