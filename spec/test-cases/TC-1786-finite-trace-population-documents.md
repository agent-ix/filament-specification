---
id: TC-1786
title: "A finite trace population is read, bounded and aligned in lockstep"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-739
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-191
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
---

# TC-1786: A finite trace population is read, bounded and aligned in lockstep

## Description

Catches a past-end read compared as a value, or an open population that proves.

Scope: FR-739-AC-1, FR-739-AC-2, FR-739-AC-3, FR-739-AC-4,
FR-191-AC-7, FR-331-AC-86.

## Test Procedure

1. Read a closed population of three traces, each malformed variant, and four traces under `bounded 3`; evaluate a read past a trace's end; evaluate an open population with and without a violating tuple.
2. Decline an admitted native item whose selected population repeats its first trace identity in its second trace. Give the selected document the provision identity and caller path of FR-520's worked population refusal; repeat without a caller path. Compare the item's native diagnostic with the admission owner's original code, cause, message and Document locus, including `/traces/1/identity`.
3. Evaluate FR-739's worked closed three-trace determinism claim over all nine ordered tuples and both aligned positions. Repeat with an open population; with `c` lacking its second record while the body reads both positions; and with `c.res` at position 1 changed to 2. Compare the complete typed result, not just the Boolean body.
4. Repeat the unchanged closed proof with effective `require_certified` false and true, then with no explicit selection under each existing lock-profile default. Check the basis/certification placement. Retain the separate existing closed explored-graph-without-certificate control; do not replace its settlement with this supplied-data result.

## Expected Results

- Step 1: The population reads and each defect refuses at its pointer; `requires-bound` naming 3; the past-end tuple is incomplete; the open population is inconclusive, then refuted.
- Step 2: The native entry is in that item's `diagnostics`, with the selected identity, retained path and population-relative pointer; without a path only `locus.path` becomes null. The terminal diagnostic remains closed, the payload gains no labels and root diagnostics receives no copy.
- Step 3: The unchanged closed case is `proved`, basis `exhaustive`, certification `uncertified`. Open or needed past-end cases do not prove; the changed-result case refutes even with open closure. No trace/tuple/position count is reported as Kani checks or positive certification.
- Step 4: Effective false permits the proof. Effective true gives `inconclusive` with `proof-not-certified`, the `exhaustive` basis and `uncertified` certification in the cause, and no certification member on the terminal record. Absence retains the lock-profile default. An unchecked closed explored model graph retains its existing `certificate-unchecked` settlement.
