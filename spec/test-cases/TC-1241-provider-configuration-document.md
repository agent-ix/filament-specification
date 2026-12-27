---
id: TC-1241
title: "Provider-configuration document"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-561
    type: verifies
---

# TC-1241: Provider-configuration document

## Description

Verify the provider-configuration document and its refusals. Scope: FR-561-AC-1 to FR-561-AC-5.

## Test Procedure

1. Run `prove --provider-config` naming a fixture plugin by a relative path; then with `providers` `[]`.
2. On `analyze --format json`, try each malformed document separately. Include a non-object root, absent and non-array `providers`, a non-object provider entry, an entry with member `env`, an entry with no `path`, null and non-string plugin `path`, a nonexistent plugin path, an unknown top-level member, `format` `filament.provider-config/v2`, and a nonexistent document path. Include `linked_smt` as null and as an array, an unknown `linked_smt` member, missing `cvc5_path`, and null, numeric and blank values for each solver path. Name a fixture plugin in the malformed linked-SMT documents to check startup ordering. Repeat one malformed linked-SMT case with text output. Run routed `prove` and `generate` with an unknown configuration member and a fixture plugin, once in JSON mode and once in text mode for each verb.
3. Run `parse --provider-config`.
4. Run `analyze --provider-config` with linked solver paths relative to the document, with and without `z3_path`; run once with a configured cvc5 path that is absent.
5. Run each of `prove`, `monitor`, `run`, `replay` and `generate` with a fixture process plugin, first with `linked_smt` present and then with it omitted.

## Expected Results

- Step 1: the plugin starts, registers and receives only negotiated items; `[]` runs with linked providers only.
- Step 2: each refuses with exit `20` before any plugin starts. `analyze` writes the refusal to stdout in JSON or text as selected and leaves stderr empty. Member errors name the file and offending member, including `linked_smt`, `linked_smt.cvc5_path` or `linked_smt.z3_path` for the linked selection errors. A different config format string gives `unknown_wire`/`unsupported-wire`. Routed `prove` and `generate` leave stdout empty in both modes and write a diagnostic naming the file and unknown member to stderr.
- Step 3: unknown option, exit `20`.
- Step 4: both paths resolve against the document directory; the linked descriptor and checked request use the ordinary FR-331 route. Without Z3, cvc5 is not held and the FR-349 warning is retained. An absent configured cvc5 path reaches the supported item probe outcome rather than failing config parsing.
- Step 5: each refuses before the plugin starts and preserves existing behavior when `linked_smt` is absent.
