---
id: TC-186
title: "Text and enum identity semantics"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-141
    type: verifies
---

# TC-186: Text and enum identity semantics

## Description

Compare normalized text and declaration-qualified enum members at valid and invalid boundaries.

## Test Procedure

Select language `ix:native`, edition `1-draft`, and the
`filament.value.complete/v1` definition and the
`filament.value.text.unicode-17.0.0/v1` definition through
[`value-complete.md`](../../proposals/filament-v1/definitions/value-complete.md).
Execute these vectors through the real
local Rust boundary:

Every `ill-typed` expectation below means type-checking
`refused { code: ill_typed }`; it is not a peer evaluator outcome.

| Vector | Inputs/profile | Expected value/disposition |
| --- | --- | --- |
| T01 | U+00E9 and `U+0065 U+0301`; `unicode-scalars` | unequal |
| T02 | the T01 strings under `nfc`, then under `nfd` | equal under each profile; retained normalized sequences are respectively U+00E9 and `U+0065 U+0301` |
| T03 | U+FB00 and `ff` under `nfkc`, `nfkd`, then `nfc` | equal under compatibility profiles; unequal under `nfc` |
| T04 | U+00E9 in `Text[1,1;nfc]` and `Text[1,1;binary-utf8]` | scalar-profile value succeeds at length one; binary value returns `refused { code: text_length_out_of_domain, cause: outside-domain }` because UTF-8 length is two bytes |
| T05 | empty text in `Text[0,0;nfc]`, U+0061 in `Text[0,0;nfc]`, and U+0061 in `Text[1,1;nfc]` | empty and exact-bound inputs succeed; one-over input returns `refused { code: text_length_out_of_domain, cause: outside-domain }` |
| T05b | source type `Text` with its required bounds omitted | `refused { code: invalid_syntax }` at source recognition; no unbounded text type |
| T06 | bytes `c3 28` presented at the UTF-8 reader boundary | refused as invalid UTF-8 before profile comparison |
| T06b | source strings `"é"` and `"\u00e9"`, then runtime payload bytes `c3 a9`, under `binary-utf8` | all three values contain bytes `c3 a9` and compare equal; source spellings remain distinct provenance |
| T07 | member spelling `READY` under declaration node `enum-A` versus node `enum-B` | ill-typed without an explicit common type; never equal from spelling/display text |
| T08 | ordered declaration `enum-A = [READY, DONE]`; compare its members | `READY < DONE`; the same ordering request for an unordered declaration refuses |
| T09 | Change enum owner/case/order; compare old/new values | the changed enum is a new enum identity and comparison is `refused { code: ill_typed }` without an explicit mapping |
| T10 | equal payload bytes typed once as `nfc` and once as `binary-utf8` | ill-typed without an explicit common-profile conversion; not false |
| T11 | Run T02's NFC comparison with `ScalarLimits { integer_bits: 0, decimal_digits: 0, scale_expansion: 0, text_input_bytes: 5, text_scalars: 3, normalized_scalars: 2, unit_edges: 0, value_occurrences: 2, work_units: 1, result_units: 1, projection_bytes: 1 }`; then set `normalized_scalars: 1` and, separately, `result_units: 0` | the exact tuple succeeds; the smaller normalized-scalar bound is denied by the existing S check before text publication, and zero result capacity is denied by `result-retention`; each incomplete outcome exposes no truncated text |
| T12 | Compare `a` with `b` under a scalar profile; compare valid UTF-8 payload bytes `7f` (U+007F) with `c2 80` (U+0080) under `binary-utf8` | `a < b`; `7f` is less than `c2 80` by unsigned-byte lexicographic order |
| T13 | Admit `U+0065 U+0301` into `Text[1,1;nfc]`, `Text[1,1;nfd]` and `Text[1,1;unicode-scalars]`; admit U+00E9 into `Text[2,2;nfd]` | `nfc` admits at normalized length one; `nfd` and `unicode-scalars` refuse at length two; U+00E9 is admitted under `nfd` at normalized length two |
| T14 | Compare the T01 strings under `unicode-scalars`, then under `binary-utf8`, each with the same text-size limits and `work_units: 1`; then set `work_units: 0` | both are unequal after the enclosing `evaluation.span` and ordinary `result-retention`; no normalization is used for either profile. At W=0 the first span is denied with the v2 stop descriptor. |
| T15 | Run T08's unordered ordering request and T07's cross-declaration comparison with every `ScalarLimits` limit zero | each returns `refused { code: ill_typed }`, not incomplete; refusal precedes evaluation and emits no v2 event |
| T16 | Admit `U+0065 U+0301` into `Text[1,1;nfd]` under `ScalarLimits { integer_bits: 0, decimal_digits: 0, scale_expansion: 0, text_input_bytes: 3, text_scalars: 2, normalized_scalars: 2, unit_edges: 0, value_occurrences: 1, work_units: 1, result_units: 1, projection_bytes: 1 }`, then with `normalized_scalars: 1`; admit it into `Text[1,1;unicode-scalars]` under the same tuple with `normalized_scalars: 0`, then with `text_scalars: 1`; admit U+00E9 into `Text[1,1;binary-utf8]` with `text_input_bytes: 2, text_scalars: 0, normalized_scalars: 0`, then with `text_input_bytes: 1` | `nfd` refuses the length bound when the normalized scalar count exceeds its bound; the smaller normalized-scalar and text-scalar limits return incomplete at their existing S checks; the binary UTF-8 case is admitted and the smaller byte limit returns incomplete before decoding. Scalar work uses the enclosing `evaluation.span`; result publication uses `result-retention`; no text-specific W event is added. |

`enum-A`, `enum-B` and `member-A` are distinct opaque I04 semantic-graph node
keys supplied by the fixture, not hashes manufactured by the evaluator. Repeat
lexicographic comparisons on normalized scalar values and unsigned bytes to
prove the profile selects the ordering domain.

Generate bounded valid scalar sequences and their NFC/NFD/NFKC/NFKD forms,
valid UTF-8 payloads, and ordered/unordered enums with stable I04 keys. The
oracle is Unicode 17 normalization plus scalar or unsigned-byte lexicographic
comparison, or declaration/member identity for enums. Shrink by scalar count,
code point, byte count and member count while preserving normalization/profile
and identity preconditions. Mutate bounds, UTF-8 validity, owner, declaration,
case and order; then exhaust the applicable `evaluation.span`,
`evaluation.member-test`, `evaluation.collection-visit`, S, and retention
boundaries independently. Text and enum leaves add no per-operation W event.

## Expected Results

Every vector returns the exact equality/order result or typed
ill-typed/refused/incomplete disposition in the table. Profile, Unicode table
identity, declaration/member identity and original input provenance remain
available. Invalid UTF-8, enum key/content substitution and exhaustion produce no replacement
text or enum value and do not affect independent siblings.
