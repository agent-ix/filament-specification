---
id: TC-1080
title: "Analyze request and result document pair"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-520
    type: verifies
---

# TC-1080: Analyze request and result document pair

## Description

Reads `native-analyze/1` requests and checks the result items against the
FR-331 and FR-352 wire. Planned.

## Test Procedure

| Row | Input | Expected | AC |
| --- | --- | --- | --- |
| AN-01 | One item naming a holding temporal clause | One result item: valid FR-331 request item with `request_index` 0 and explicit limits, record `proved`, valid FR-331 accounting record | FR-520-AC-1 |
| AN-02 | Items carrying `request_index`, `extent`, `candidates` | Whole request refused `invalid-request`, exit `20` | FR-520-AC-2 |
| AN-03 | One item naming a violated clause | FR-331 counterexample entry and replay target; every category and label registered by FR-352 | FR-520-AC-3 |
| AN-04 | Partial-order reduction on a bounded MLTL claim beside a second item | First item `inconclusive` `reduction-not-preserving`; second settles as alone | FR-520-AC-4 |
| AN-05 | Source and checked-package requests with the exact FR-331 `diagnostics.load_buffering` grant; repeat with zero and u64::MAX canonical strings | Both routes admit the grant unchanged; zero permits complete only if no diagnostic charge is owed | FR-520-AC-11, FR-520-AC-13 |
| AN-06 | AN-05 with one missing or extra member at each closed grant level, or one counter as a JSON number, negative string, leading-zero string or overflowing string | Whole request refuses `invalid-request`, exit `20`, naming `diagnostics` and the offending member before applicable dispatch | FR-520-AC-11 |
| AN-07 | A route requiring the pre-check with no grant, beside a legacy request without required diagnostic work and no grant | Required route refuses `invalid-request`, exit `20`, before applicable dispatch; legacy request is admitted, has no stream and establishes no completion fact | FR-520-AC-11, FR-520-AC-12 |
| AN-08 | Two applicable result-settled items whose diagnostic invocations and contexts together exhaust the shared work or retention allowance; repeat with separate expansions | One request-wide owner, cumulative admitted usage without resets or refunds; denied charges leave usage unchanged; snapshots are not summed; only expansion candidates reset per expansion; unexhausted work reports incomplete with the actual cause and retains validated pairs | FR-520-AC-12, FR-520-AC-13 |
| AN-09 | An applicable item with unavailable required context, a nonapplicable item and a disposition-settled item | Applicable item has an incomplete stream with its actual structured context cause even with no warnings; other two items have no stream and establish no completion fact | FR-520-AC-12 |
| AN-10 | AN-05 with varied grants, a diagnostic-only cancellation and an exhausted empty frontier; compare with genuine verdict-phase cancellation | Diagnostic changes preserve native verdict, obligation and request semantic identities, verdict usage, proof basis, counterexample, evidence and warning endpoints; exhausted frontier is complete; diagnostic-only cancellation is incomplete with its actual source; verdict-phase cancellation keeps its existing authority | FR-520-AC-13 |
| AN-11 | FR-520's worked population refusal, with the admission owner's stated original message; repeat with no caller path | Exactly one canonical native diagnostic at `items[0].diagnostics[0]` retains code/cause/message and Document identity/path/pointer; all Document-locus members are present. The no-path variant has `path:null`, not a fabricated path. No root copy or added terminal diagnostic member; settlement, admitted request and accounting are unchanged | FR-520-AC-15 |
| AN-12 | Independently change AN-11's document identity, pointer to the outer request, known path or message; omit each required Document-locus member; duplicate the entry or move it to root diagnostics | Each mutation violates the native composition contract even if the terminal result remains declined; adding a locus to the terminal diagnostic violates its closed provider cause | FR-520-AC-15 |
| AN-13 | A well-formed population and an existing FSL FR-290 unusable-provider-counterexample item | The population adds no admission diagnostic; the provider case retains its existing `{code,cause,reason}` entry and is not recast as a population admission refusal | FR-520-AC-15 |

## Expected Results

For FR-520-AC-20, compare source and admitted-package runs of an empty bare
trace, a valid nonterminal prefix, a complete bare trace, a malformed trace,
a stale first step and a protocol expression that evaluates undefined.
The first three carry the generic `evaluate`/`success` disposition with
completed Boolean `true` and `closed-scope`; the malformed and stale cases
carry `admit`/`refusal` with the original code, cause and present step/path
fields and `unavailable`; the undefined case carries `evaluate`/`violation`,
Boolean truth `false`, its actual undefined reason and
`decisive-counterexample`. None has `temporal`. A required formula's actual
reading retains its existing complete temporal disposition instead.
Assert the exact disposition objects and retain the terminal record, step
count, trace, counterexample and replay-status assertions. A missing
disposition, invented temporal row or changed payload is a failure.

The request round-trips through the FR-331 item vocabulary and the result
carries only registered kinds.
