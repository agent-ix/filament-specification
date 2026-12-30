---
id: IT-079
title: "Qualify the exact probability corpus"
type: IT
relationships:
  - target: "ix://agent-ix/filament-specification/FR-825"
    type: "verifies"
---
# IT-079: Qualify the exact probability corpus

## Objective

Verify that the versioned benchmark inputs preserve their workload contracts,
that the seeded sparse control is reproducible, and that each comparison result
is supported by an exact rational oracle and recorded tool configuration.

## Target Integration

The corpus manifest, its model and property files, its sparse-control generator,
and the external checker invocations used by the QSL-5088 comparison.

## Preconditions

The corpus revision is checked out. The manifest at
`proposals/exact-probability-corpus-v1/manifest.json`, its schema and all referenced files
are available. Each external checker is either installed with a queryable version
or explicitly unavailable in the test environment.

## Inputs

The Deliver, DeliverEven and NoFault-1000 rows; the seed 0x4d595df4d0f33173
sparse-control row; and the declared Storm and PRISM commands, versions and
tolerances.

## Test Procedure

1. Validate the manifest against its versioned schema and resolve every referenced input file.
   - IT-079-SC-01: schema validation succeeds and all referenced paths resolve within the corpus root.
2. Recompute the sparse-control permutation and canonical model bytes from the specified seed, PRNG and output format.
   - IT-079-SC-02: the recomputed bytes match the retained model, the graph has 1,002 states and 2,000 transition edges, and the target reachability probability is exactly (9/10)^1000.
3. Run each available external tool with the row's recorded command, version and tolerance.
   - IT-079-SC-03: every available tool output agrees with the row's exact rational oracle within the configured tolerance.
4. Inspect each unavailable-tool row.
   - IT-079-SC-04: every unavailable tool has a censored status and a non-empty tool-specific reason; no result is recorded for that tool.
5. Compare workload metadata for Deliver, DeliverEven and NoFault-1000 with their source definitions.
   - IT-079-SC-05: distribution, scheduler, horizon and rewards agree with the identified source row.
6. Validate each tool run record against the manifest schema.
   - IT-079-SC-06: a recorded run includes tool version, configured tolerance, command and result; a censored run includes only a tool-specific reason and is not counted as a result.

## Expected Results

The corpus is structurally closed, reproducible, and exact. Available external
results agree with their rational oracle within the tolerance recorded for that
run. Unavailable tools remain explicitly censored, and the workload metadata
matches the cited source definitions.
