# filament-specification

[![Discord](https://img.shields.io/badge/Discord-Join%20us-5865F2?logo=discord&logoColor=white)](https://discord.gg/k8DVhuYBR2)
[![Filament](https://img.shields.io/badge/Filament-Specification%20Language-1F6FEB)](https://github.com/agent-ix/filament-spec-language)

filament-specification is the written standard for the Filament Specification Language (FSL). It holds
the semantics of the language, the profiles that select parts of it, the
interchange formats programs use to hand each other checked results, and the
test cases an implementation has to pass.

The compiler ([filament-spec-language](https://github.com/agent-ix/filament-spec-language)),
the proof and code-generation backends and the verification tools read the same
requirements, JSON schemas and vectors from this repository. Implementers and
tool authors use it as the shared reference.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.svg">
  <img alt="The standard is authored as requirements, test cases, schemas with vectors, and definition bytes. The qualification tests in this repository check the schemas, vectors and definition bytes and report each vector admitted or refused. filament-spec-language reads the same vectors and the conformance corpus and reports, for each capability, whether it qualifies." src="docs/images/hero-light.svg">
</picture>

## Getting started

Clone the repository to read the standard:

```sh
git clone https://github.com/agent-ix/filament-specification
cd filament-specification
```

To use the authored definition documents from Rust, add the library as a git
dependency. Its package name is `filament-specification-qualification` and its
library name is `filament_specification`:

```toml
[dependencies]
filament-specification-qualification = { git = "https://github.com/agent-ix/filament-specification" }
```

## Contents

| Path | What it holds |
| --- | --- |
| `spec/` | The requirements and everything that hangs off them, as Markdown artifacts. See the chart below. |
| `proposals/` | Draft grammar, profiles, JSON schemas and the vector and fixture files that specify them. One folder per proposal. |
| `docs/` | [The atomic V1 capability inventory](docs/v1-capability-inventory.md), which is the binding statement of scope, and [the complete architecture](docs/v1-complete-architecture.md). |
| `src/lib.rs` | A dependency-free Rust library that exposes proposal and test-case file bytes by path, authored documents as constants, and the qualification vector rows as a typed table (`QUALIFICATION_VECTORS`), generated at build time from the authored test cases. |

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/corpus-dark.svg">
  <img alt="The spec/ tree holds 1146 authored artifacts in 9 kinds: assurance 16, decisions 6, functional 292, integration 19, non-functional 17, objects 180, stakeholder 2, test-cases 603, usecase 11." src="docs/images/corpus-light.svg">
</picture>

Every chart number is counted from the tree, by `docs/images/figures.json` for the hero figure and the corpus chart.

The proposals are:

| Proposal | What it defines |
| --- | --- |
| [`filament-v1`](proposals/filament-v1/README.md) | The V1 language research, capability assessment and the versioned definition documents (edition, value and model packages, diagnostics, state, temporal, protocol and observation profiles). |
| [`state-core`](proposals/state-core/README.md) | The finite-state profile: grammar, snapshots, identity-preserving references and the fixture cases. |
| [`native-source-1-draft`](proposals/native-source-1-draft/README.md) | The native source ruling, with the superseded state-finite candidate kept as history. |
| [`shared-reference-2-draft`](proposals/shared-reference-2-draft/README.md) | The current shared-reference structural schema and historical refusal inputs. |
| [`checked-package-v2`](proposals/checked-package-v2/README.md) | The checked-package schema and its identity, model and operation vectors. |
| [`backend-provider-v1`](proposals/backend-provider-v1/README.md) | The schema and vectors for how a backend advertises what it can check. |
| [`exact-probability-corpus-v1`](proposals/exact-probability-corpus-v1/README.md) | The exact rational field-comparison inputs and tool result records. |
| [`conformance-corpus-v1`](proposals/conformance-corpus-v1/README.md) | The closed schema and fixture for the qualification corpus. |

## Historical state-core proposal example

The state-core proposal uses the unadopted `state-finite/0-draft` profile. Its
source and snapshot files preserve that identity and authored expectations.
`ix:native`/`1-draft` is the selected language edition.

The proposal's `ParentPrecedes` source is [the parent-order fixture](proposals/state-core/fixtures/parent-order.native):

```
language "ix:native" edition "0-draft";
profile "state-finite/0-draft";
model M = "example/config";
invariant ParentPrecedes on M::ConfigVersion at current {
  present(self.parent) implies deref(value(self.parent)).versionNumber < self.versionNumber
}
```

`proposals/state-core/fixtures/state-cases.json` lists authored expectations for
the proposed profile:

| Case | Authored expectation |
| --- | --- |
| `healthy-parent-order` | completed, true |
| `violating-parent-order` | completed, false |
| `absent-parent-guard` | completed, true |
| `equal-valued-distinct-identities` | completed, false |
| `cycle-reachability`, `self-loop` | completed, true |
| `dangling-parent` | refused, `dangling_reference` |
| `duplicate-object` | refused, `duplicate_object` |
| `incomplete-population` | incomplete, `incomplete_population` |

The expectations in that file are authored by hand. The fixture's model is
named by identity alone, so linking it refuses `missing_import` until a resolver
supplies the domain package.

## Usage

The library crate is named `filament_specification`. A consumer reads the
documents by reference:

```rust
use filament_specification::NATIVE_DIAGNOSTICS;
```

Each constant holds exactly the bytes of the file under
`proposals/filament-v1/definitions/`. Use `published_file(path)` or
`published_files(prefix)` for other files under `proposals/` and the authored
test cases under `spec/test-cases/`, and the authoritative inventory at
`docs/v1-capability-inventory.md`.

`V1_CAPABILITIES` exposes each inventory ID and its typed Required/Integrity
class, generated from that Markdown. `V1_CONFORMANCE_POLICY_BINDINGS` exposes
the typed ticket bindings generated from the published
`proposals/conformance-policy-v1/policy.json`. Its initial empty list grants
no exception. Published bindings are metadata, not execution-ready exemptions.
Before execution, consumers call `preflight` with their operation owner's
typed expected-outcome classifier. An ordinary refusal or unknown classification
fails closed. Only the returned `PreflightedPolicyBinding` offers
`for_matched_unsupported`, which also checks full oracle agreement and the
actual typed unsupported classification. A Required exception remains a known gap;
an intentional negative establishes no positive coverage.

## The Filament ecosystem

This repository is the language standard. It starts the main chain, ahead of
the compiler and the backends that implement and consume it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/ecosystem-dark.svg">
  <img alt="The Filament repositories. The main chain runs from the standard, filament-specification, to the compiler, filament-spec-language, then filament-contract-ir, filament-contract-codegen and filament-contract-runtime. filament-spec-language also feeds filament-protocol, and filament-contract-ir feeds filament-analyze. filament-observation feeds filament-protocol and filament-mltl. Above the chain, filament-driver runs it, filament-integration tests it and filament-verification plans verification. Below it, shared libraries used throughout: filament-eval, filament-exact, filament-semantic-value, filament-walk, quire-canonical and filament-verification-contracts." src="docs/images/ecosystem-light.svg">
</picture>

The library has no runtime dependencies. The trace marker is a compile-time
procedural macro; JSON decoding for the generated policy runs at build time.
The tests use the
[filament-verification-contracts](https://github.com/agent-ix/filament-verification-contracts)
crate (canonical JSON identity and the operation catalog) and ix-trace-rs, which
ties each test to the criterion it verifies. The compiler that implements the standard is
[filament-spec-language](https://github.com/agent-ix/filament-spec-language).

## Building and testing

```sh
cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
quire validate --scope . 'spec/**/*.md' --summary
```

The first Cargo run fetches the git dependencies; later runs can add
`--offline`. `quire validate` is the [quire-cli](https://github.com/agent-ix/quire-cli) command.

`make figures` regenerates the figures defined in `docs/images/figures.json` and `make figures-check`
reports stale or missing files without writing, both through `ixd build` from
[ix-diagrams](https://github.com/agent-ix/ix-diagrams). The corpus chart draws one bar per kind
in the `spec/` tree.

## Contributing and license

Every contribution needs a signed contributor agreement: read
[CONTRIBUTING.md](CONTRIBUTING.md) and [CLA.md](CLA.md) first. This repository
is licensed under `AGPL-3.0-or-later`; see [LICENSE](LICENSE).
