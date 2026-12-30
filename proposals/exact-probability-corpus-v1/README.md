# Exact probability corpus v1

`manifest.json` is the row authority. The schema is `schema.json`. Every row
names its model, property, distribution, scheduler, horizon, reward definition,
exact oracle, and one run record for Storm and PRISM. A missing tool is a
censored run with a tool-specific reason; a censored row is not a result.

The Deliver rows preserve the two-send MDP and its scheduler extrema. The
DeliverEven row is the fixed equal-weight workload. NoFault-1000 is the fixed
1,000-tick workload with an exact product oracle. All model and property files
are retained beside the manifest.

## Source workload references

The Deliver minimum and maximum rows correspond to
`agent-ix/fsl:fsl-command/tests/it/cli_contract/analyze.rs`, test
`exact_probability_deliver_scheduler_extrema_match_the_field`, fixture
`deliver_scheduler_bounds_case` with the respective scheduler choice. The
DeliverEven row corresponds to test
`exact_probability_observer_reports_subphases_without_changing_the_outcome`,
fixture `finite_probability_case`. The NoFault-1000 row corresponds to test
`exact_probability_observer_profiles_nofault_size_ladder`, fixture
`no_fault_probability_case(1000)`. The seeded sparse control is authored by
this corpus and is checked by `generate_sparse.rs` test
`seeded_permutation_and_model_are_stable`.

## Seeded sparse control

Compile `generate_sparse.rs` with Rust and retain its stdout as
`models/seeded-sparse-1000.prism`. The generator initializes xorshift64* with
`0x4d595df4d0f33173`, applies the xorshift sequence and wrapping multiplier
specified in FR-840, and uses Fisher-Yates modulo selection from index 999 down
to 1. It prints ASCII with LF endings and no trailing spaces. The permutation
is the transient state-label order; target is 1000 and failure is 1001. The
generated model has 1,002 states, 2,000 probabilistic edges, and exact target
reachability `(9/10)^1000`. Its canonical SHA-256 is
`057a87ad166ec7e0908912a06aa81d5cdd8c810bdd83a8a8388f53e7c54e9017`.

For a checker that cannot run in an environment, mark only that tool's row
censored and give its specific unavailability reason. Do not infer a result
from another run or tool.

## Recorded tool runs

The current rows were run with PRISM 4.12 in exact mode and epsilon `1e-6`,
and Storm 2.0.0 in exact rational mode with precision `1e-6` and model
tolerance `1e-9`. Each raw output is retained under `results/` and referenced
from the manifest. The exact result checker verifies both outputs against the
row oracle without converting them to floating point. `SHA256SUMS` covers the
manifest, schema, generator, checker, model/property inputs and retained tool
outputs.

To verify the seeded model and output records from the FSpec repository root:

```text
rustc --edition=2021 --test proposals/exact-probability-corpus-v1/generate_sparse.rs -o /tmp/exact-probability-sparse-test
/tmp/exact-probability-sparse-test
rustc --edition=2021 --test proposals/exact-probability-corpus-v1/verify_results.rs -o /tmp/exact-probability-results-test
/tmp/exact-probability-results-test
```
