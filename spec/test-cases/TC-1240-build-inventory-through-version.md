---
id: TC-1240
title: "Build inventory through version"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-560
    type: verifies
---

# TC-1240: Build inventory through version

## Description

Verify the build inventory document `version` writes. Scope: FR-560-AC-1 to FR-560-AC-3.

## Test Procedure

1. Run `version --format json` twice for the ordinary build and compare with its exact known capability vocabulary and linked descriptors.
2. Run the same command for a configured fixture whose known vocabulary includes an unadmitted feature and whose linked descriptors include a provider unavailable to serve requests.
3. Check a unit selecting each listed profile with its `requires` profiles.
4. Run `version --kind profiles` and `version --kind widgets`.

## Expected Results

- Step 1: one `filament.build-inventory/v1` document with the five lists, `features` equal to the complete known vocabulary, `consumers` equal to the linked descriptor set, equal bytes, exit `0`; all linked providers may be available and all known features may be admitted.
- Step 2: the fixture lists the unadmitted known feature and linked-but-unavailable descriptor without omitting or filtering either one; it does not report availability as part of the descriptor.
- Step 3: every listed profile is accepted; none begins with `quire.`.
- Step 4: only `profiles` is listed; `widgets` exits `20` naming it and the five list names, empty stdout.
