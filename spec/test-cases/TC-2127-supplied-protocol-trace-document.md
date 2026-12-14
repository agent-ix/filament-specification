---
id: TC-2127
title: "Supplied finite protocol trace document admission and replay"
type: TC
org: agent-ix
relationships:
  - target: ix://agent-ix/filament-specification/FR-836
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-520
    type: references
---
# TC-2127: Supplied finite protocol trace document admission and replay

## Description

Check the supplied finite carrier of
[FR-836](../objects/interfaces/FR-836-supplied-protocol-trace-document.md)
separately from a generated counterexample. Distinguish request provision,
structural trace admission and native semantic replay, preserving the actual
member pointer, prefix position and typed outcome of each boundary.

## Test Procedure

Use a checked protocol subject with admitted initial states and a finite
execution containing a send and its matching native send record. Supply its
`filament.protocol-trace/v1` document by declared identity to a finite-replay
analyze item. Repeat through source and admitted checked-package routes over
the same subject. Apply each mutation independently unless the row explicitly
combines defects; do not assert an ordering among unrelated structural faults.

These rows prescribe checks and expected results; they are not execution
records. PT-03 separates the successful forms of FR-836-AC-2 from further
numeric-domain and unavailable-index procedures over FR-836's Properties and
Behavior; those further procedures do not expand the acceptance criterion.

| Case | Input or mutation | Criterion | Expected result |
| --- | --- | --- | --- |
| PT-01 | Complete valid prefix; then valid nonterminal and empty prefixes of a bare claim | FR-836-AC-1, FR-836-AC-5 | The declared request-local trace is selected; valid bare prefixes succeed with FR-520's finite-replay disposition and no invented temporal reading. |
| PT-02 | Two separate requests reuse one trace identity with different supplied files | FR-836-AC-1 | Each request reads its own file and retains its own result or defect. |
| PT-03 | Replay a valid trace with omitted initial index; separately replay a valid explicit-0 trace through source and package routes. Further procedures: compare omitted and explicit 0, then supply negative, fractional, overflowing, nonrepresentable and unavailable admitted indices | FR-836-AC-2 for the successful forms; Properties and Behavior for the further procedures | Omitted-index replay succeeds; explicit-0 source/package results retain matching identity and step count. Further procedures expect the normative default, structural refusal for malformed indices and decline for unavailable admitted indices. |
| PT-04 | Remove a send's send_record, add it to a non-send or remove a post_state; independently remove a finish wrapper's recovery_summary, move it inside transition, supply it on a non-finish or use a non-summary value | FR-836-AC-3 | Structural refusal retains the affected pointer and zero-based position. A valid finish carries its instance's pre-state summary beside transition/post_state, outside the identity. |
| PT-05 | Give a noncanonical post-state key; separately use a canonical but unreached key or stale native transition. Control: replay a genuine enabled finish on an instance with no activated registrations and wrapper summary untriggered; then change only that label to unrecovered, preserving transition and post_state | FR-836-AC-4 | Encoding defect identifies the key; semantic mismatches decline at the reached replay position. The genuine finish control agrees with its pre-state summary; the isolated other-legal-label mutation declines at the finish position and cannot reach bare success. |
| PT-06 | Evaluate a required clause, then an execution with an undefined protocol expression | FR-836-AC-5 | Existing required-clause or undefined decisions/evidence survive identically on source and package routes. |
| PT-07 | Earlier stale step plus later malformed wrapper; then missing, extra or mistyped nested transition/send-record members | FR-836-AC-6 | Structural admission refuses before semantic replay; nested shape defects do not become stale-step reports. |
| PT-08 | Repeat a JSON member name at root, step, transition or send-record level; separately duplicate one provision identity | FR-836-AC-7 | Duplicate names refuse before replay; duplicate provisions retain the distinct request refusal. |
| PT-09 | Missing/empty/mistyped/extra identity label; stated/declaration mismatch; unprovisioned trace reference | FR-836-AC-8 | Identity defects refuse, and provision failures occur before item execution under the existing request rules. |
| PT-10 | Unknown root or step member containing `/` and `~`; compare known-member defects | FR-836-AC-9 | RFC 6901 token escaping and actual zero-based positions are preserved, with no unrelated first-defect ordering assertion. |
| PT-11 | Run admitted read/replay under a resource boundary and caller cancellation | FR-836-AC-10 | Preserve actual typed limit/cancellation outcomes; neither becomes success or a fabricated malformed-trace refusal. |
| PT-12 | Add root steps beside an intact prefix; independently add one counterexample-only root member to an otherwise valid document | FR-836-AC-1 | Refuse the isolated unadmitted member rather than interpreting an alternative carrier or lasso. |

## Expected Results

The cases retain the distinction between a valid finite supplied execution,
a malformed carrier, an unavailable initial state, a stale step and an
unevaluated claim. The enclosing request supplies the subject and execution
controls; the trace does not replace them. Structural faults, including
nested faults and duplicate names, precede replay. Every result uses the
existing request or finite-replay disposition at its actual boundary.
