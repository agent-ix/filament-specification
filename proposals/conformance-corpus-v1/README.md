# Complete-V1 conformance corpus v1

This proposal defines the wire shape owned by QSpec FR-336. `schema.json` is
the closed Draft 2020-12 structural schema identified by
`filament.conformance-corpus/v1`; `fixtures/complete-v1.json` contains the
formatter example plus positive and refusal source vectors for the 13
section-1 V1-SRC capabilities and the 34 section-2 V1-TYPE capabilities.

The corpus has four top-level members:

- `contract_version` selects this exact contract.
- `vectors` contains each vector's `id`, `capability_id`, `class`,
  `subject`, `applicability`, `input` and `expected` members. `subject`
  names a consumer type and its operation. `input.files` names source,
  model, operation-input, `call`, `object-context`, `population`,
  `replay-request` or `bytes` files by path relative to the corpus root. The
  corpus-owned `$defs.InputValue` and `$defs.CallInput` define test harness
  input values and calls; a subject's requirement maps those values to its
  existing typed API and does not add fields to a product request wire.
  `accounting` limits use canonical unsigned decimal strings so the corpus's
  canonical JSON does not round large `u64` values; the adapter parses and
  range-checks them before constructing the typed call.
  `$defs.InputValue` is a closed tagged union of Boolean, canonical Integer,
  canonical Reference, and named Population values. The `population` file is
  the consuming API's object-context document; FSL binds it to FR-106's
  `filament.state.snapshot/v1` document and resolves Population names only after
  admission. A `replay-request` adapter uses `$defs.ReplayRequest`, a closed
  request adapter whose 14 members map one-to-one to `ReplayRequestWire`.
  FR-323 source, target and result members are reused; other nested types have
  closed structural encodings with `snake_case` Rust fields, tagged variants,
  decimal-string integers and no unknown members.
  `obligation_identity.model` is required and nullable: `null` preserves the
  absence of an owning model (`None`), while a non-empty string preserves that
  exact model identity (`Some`). Missing, empty or differently typed values
  are refused; the adapter never invents a model identity.
  `$defs.ReplayProvisionPath` rows carry the document's `authority` and
  `identity` and a `bytes_path` to a sibling `bytes` file. The consumer reads
  raw file bytes into its typed provision. These are harness adapters, not
  product wires.
  `expected.disposition` is either `value` or `refusal`. `value` carries the
  operation's typed JSON result; `refusal` carries the typed code and cause,
  and may carry operation-defined details. A vector class of `incomplete`
  still expects the operation's typed refusal when that is the expected
  result. A `metamorphic` vector also names its `mutation_of` vector.
- `results` records prior subject/run/vector outcomes and artifact references.
  A consumer executing the corpus leaves this authored member unchanged.
- `coverage` contains `primary` capability entries, `criteria_rollups` and
  `consumer_rollups`. A primary entry's `applicability` declares the consumer
  types and semantic profiles required for that inventory capability.

## Source vector tracking

The following metadata tracks the current source-vector gap. Expected refusal
details contain only fields defined by the compiler outcome.

| Vector | Gap reference |
| --- | --- |
| `V1-SRC-004-positive` | `G-205/QSL-1998` |

The SRC-016 missing-member refusal now passes its expected input-locus check
against FSL 0.3.0: `invalid_package` / `missing-member` returns the
`/typed_node_schema` pointer in the named extension-definition input. The
complete-v1 run in `results` records the passing vector. The overall corpus
remains not qualified because 10 other capabilities still fail.

## Type and model vectors

The type vectors use independently authored typed results and refusals.
Cases select `runtime` / `run` or `language` / `compile` for their public
operation. The source programs, model units, snapshots and calls
are listed in each vector's inputs. The sibling `type-*-request.json` files
also provide public CLI requests for checking the same source cases. Clause
cases compare the complete public outcome envelope, including its item axes.
Legacy function-run file loci use the listed source path. Public CLI requests
resolve source paths relative to their request file.
Corpus model files use the anonymous model-unit source label: authority
`filament`, with identity equal to the authored `domain`. The public CLI
requests retain their explicitly supplied model-source labels. Declaration
keys remain selected by domain identity and declaration identity.

The multiplicity case admits two objects: one omits an optional field whose
lower multiplicity is one, and the other supplies one member. Population
counting requires both objects to survive admission. The reference case uses
two objects with equal `amount` fields and distinct identities. Lookup
uses the supplied closed population, and reachability uses an explicit
two-object cycle.

The inheritance case reads an original owner's field through a supertype
reference while the object stores its differently named redefining field.
This observes the original-to-effective correspondence; it does not compare
the complete retained derivation. The systems case admits Interface, Part,
Port, Connection and Allocation declarations, binds protocol roles to Ports,
and consumes a model object's field through a closed population. Its negative
substitutes an Object for a Port's required Interface. These pairs do not
observe Connection-condition admission or explicit Allocation-binder checks.

Structural validation is not the entire admission rule. Before executing
any vector, a reader also checks that object keys are unique, identifiers are
in-domain and unique where they identify records, each vector names one
primary capability, its subject is included by its vector applicability,
rollups refer to listed capabilities, and the JSON document uses its
canonical encoding. A valid path whose file is absent is reported as that
vector's execution failure, as FR-350 requires; it is not a corpus preflight
refusal. These checks do not rewrite `results` or `coverage`.

The fixture `fixtures/replay-request.json` is a schema-valid example of the
closed replay adapter shape. Its function obligation has `model: null`
because no model owns that obligation. It is not an executable replay vector and
makes no qualification claim. The main corpus fixture covers the formatter and
the source and type sections of the inventory; other sections remain outside its scope.
FR-336-AC-1 still requires owners to cover every inventory capability with
positive and adverse or boundary vectors where applicable. The FSL runner
selects a scope from primary rows, then runs only vectors whose applicability
includes the selected FSL consumer, as specified by FSL FR-350/351.
