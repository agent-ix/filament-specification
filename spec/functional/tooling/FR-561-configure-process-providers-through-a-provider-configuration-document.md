---
id: FR-561
title: "Configure providers through a provider-configuration document"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-010
    type: implements
  - target: ix://agent-ix/filament-specification/FR-305
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-462
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-301
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-290
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-331
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-349
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-777
    type: depends_on
---

# FR-561: Configure process providers through a provider-configuration document

## Description

A process plugin runs at the path the caller names, with no discovery and
no search path (FR-305). When a user names process providers to the FSL CLI,
the caller SHALL name them in one provider-configuration document given by
`--provider-config <file>`. The document lists process plugins and may select
the linked SMT provider. Run budgets stay the caller's limits options, so one
configuration serves runs of any size.

## Inputs

`--provider-config <file>` on a verb that routes items to providers
(`analyze`, `prove`, `monitor`, `run`, `replay`, `generate`), naming one document. `run` routes the claim items of its run request to providers like the other verbs, so it takes the same document:

```json
{"format": "filament.provider-config/v1",
 "providers": [
   {"path": "bin/my-prover", "arguments": ["--fast"]}
 ],
 "linked_smt": {"cvc5_path": "tools/cvc5", "z3_path": "tools/z3"}}
```

- `format`: exactly `filament.provider-config/v1`.
- `providers`: required array of closed entries; an empty array names no plugin.
- `path`: required non-blank string in each provider entry, the plugin executable; a relative path resolves against the directory of the configuration document.
- `arguments`: optional array of strings in each provider entry passed to the plugin in order; absent is `[]`.
- `linked_smt`: optional closed object for selecting the linked SMT provider on `analyze`. It carries required non-blank `cvc5_path` and optional non-blank `z3_path` strings. A relative executable path resolves against the directory of the configuration document. `z3_path` selects the optional same-query cross-check.

`linked_smt` is not a process-provider entry and does not change FR-331's
provider envelope. A configured but absent executable proceeds to the linked
backend's FR-290 and FR-331 probe outcome. The document supplies executable
paths only; caller-supplied limits remain under FR-777.

## Outputs

One process plugin per entry, started in entry order and registered through
its `hello` manifest beside the linked providers (FR-305). When `linked_smt`
is present on `analyze`, the linked SMT descriptor is registered through the
same FR-331 manifest and checked-item envelope; or the document is refused
before any stage runs.

## Behavior

The CLI SHALL read the document before any stage runs and before any plugin
starts. A missing or unreadable file refuses naming the path; a document
that is not JSON, a missing `format` or `providers`, an unknown top-level
member other than `linked_smt`, an entry missing `path`, a blank `path`, an
`arguments` member that is not an array of strings, a process-plugin path that
does not exist, an unknown `linked_smt`
member, a missing or blank `cvc5_path`, or a blank `z3_path` refuses
`invalid-request` naming the file and member; a `format` other than
`filament.provider-config/v1` refuses
`unknown_wire`/`unsupported-wire`. Each refusal exits `20` with empty
stdout. A verb that routes no items refuses the option as unknown
(FR-301-AC-3). A plugin that fails after it starts settles its items as
FR-305 states. `linked_smt` is accepted only for `analyze`; another verb
refuses it before any stage or process plugin starts.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-561-AC-1 | `prove --provider-config providers.json` whose one entry names a fixture plugin by a path relative to the document starts it, registers its manifest and routes to it only the items negotiation settles on it; `providers` `[]` runs with the linked providers only. | Test (TC-1241) |
| FR-561-AC-2 | A document with no `providers` member refuses `invalid-request` naming the file and `providers`; an entry with an unknown member `env`, an entry with no `path`, an unknown top-level member, an unknown `linked_smt` member, missing or blank `cvc5_path`, blank `z3_path`, and `format` `filament.provider-config/v2` refuse as Behavior states; a process-plugin path that does not exist refuses naming it; each exits `20` with empty stdout and starts no plugin. | Test (TC-1241) |
| FR-561-AC-3 | `parse --provider-config providers.json` refuses the option as unknown, exit `20`. | Test (TC-1241) |
| FR-561-AC-4 | `analyze --provider-config providers.json` resolves relative `linked_smt.cvc5_path` and `linked_smt.z3_path` against the document directory and passes the checked request to the linked SMT provider through the normal FR-331 envelope. Omitting `linked_smt` preserves prior linked-provider selection; omitting optional `z3_path` lets configured cvc5 settle with FR-349's absent-cross-check warning. Limits continue to come from caller options. A configured but absent executable reaches the supported item's FR-331 probe outcome. | Test (TC-1241) |
| FR-561-AC-5 | `prove`, `monitor`, `run`, `replay` and `generate` preserve their existing `providers[]` behavior and do not use `linked_smt`; `linked_smt` on these verbs refuses before any stage or plugin starts. | Test (TC-1241) |

## Dependencies

- [FR-305](FR-305-load-explicit-rust-plugins.md) and [FR-462](FR-462-speak-the-plugin-wire.md) own the plugin and its wire.
- [FR-301](FR-301-expose-complete-cli.md) owns the CLI options and their refusal.
- [FR-290](../ir-proof/FR-290-protocol-claim-kind.md) and [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md) own linked-backend admission and probe settlement.
- [FR-349](../ir-proof/FR-349-register-smt-backend.md) owns the linked SMT descriptor and optional Z3 cross-check.
- [FR-777](FR-777-carry-one-provider-limit-set-per-provider-routing-run.md) owns caller-supplied provider limits.
