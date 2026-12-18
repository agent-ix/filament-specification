# Frame replay capture evidence

The [cohort](cohort.txt) records the merged Driver, Codegen and FSL revisions.
The shared IR/Model revision is `16811272e7d04b0434c698dd92d45cb2604c4f0a`.
[Native evidence](evidence.json) reports Kani 0.68.0 and CBMC 6.11.0.
The Driver capture used Rust and Cargo 1.100.0.

The producer ran once from the Driver checkout with:

```sh
cargo test --locked -p fsl-cli --test frame_capture -j 4 -- --test-threads=4 --ignored --exact capture_real_native_frame_pair_for_fresh_cli_replay
```

The [proof](launches/proof-54094/launch.json) and
[witness](launches/witness-54223/launch.json) phases belong to that capture.
Both exited 1. Their directories retain the actual launcher arguments,
streams, and export reports. The paths identify the original observation.
The recorded ceilings are 4 GiB and 120 seconds. The launch records contain
no observed peak or confirmed memory enforcement.

The [generated harness](generated.rs), [proof crate](proof-crate/src/lib.rs),
[record](record.json), and [retained playback](playback.txt) preserve the
producer inputs. The permitted native invocation and envelope mutation use
that playback without a further backend launch. The retained source,
domain model, and invocation documents are in the input closures beside
each request.

[Transport accounting](transport-accounting.json) records 64,546 bytes for
the current request document and its provisions. The capture checked exact
and one-short output limits, cancellation, and I/O failure.
