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
2. Give a document with no `providers`, an entry with member `env`, an entry with no `path`, an unknown top-level member, an unknown `linked_smt` member, missing and blank `cvc5_path`, blank `z3_path`, `format` `filament.provider-config/v2`, and a nonexistent document path.
3. Run `parse --provider-config`.
4. Run `analyze --provider-config` with linked solver paths relative to the document, with and without `z3_path`; run once with a configured cvc5 path that is absent.
5. Give the same `linked_smt` selection to each of `prove`, `monitor`, `run`, `replay` and `generate` while also naming a fixture process plugin.

## Expected Results

- Step 1: the plugin starts, registers and receives only negotiated items; `[]` runs with linked providers only.
- Step 2: each refuses as FR-561 Behavior states, exit `20`, empty stdout, no plugin started; the missing `providers` refusal names the file and `providers`.
- Step 3: unknown option, exit `20`.
- Step 4: both paths resolve against the document directory; the linked descriptor and checked request use the ordinary FR-331 route. Without Z3, cvc5 is not held and the FR-349 warning is retained. An absent configured cvc5 path reaches the supported item probe outcome rather than failing config parsing.
- Step 5: each refuses before the plugin starts and preserves existing behavior when `linked_smt` is absent.
