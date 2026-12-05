---
id: TC-969
title: "The conformance corpus v1 schema admits the fixture and refuses out-of-domain shapes"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-336
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-336-AC-10
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-336-AC-11
    type: verifies
---

# TC-969: The conformance corpus v1 schema admits the fixture and refuses out-of-domain shapes

## Description

Verify the published structural schema admits its fixture and rejects missing,
unknown and out-of-domain wire values before consumption.

Scope: FR-336-AC-4, FR-336-AC-5, FR-336-AC-6, FR-336-AC-10, FR-336-AC-11 (AC-9 is retired).

## Test Procedure

Load `proposals/conformance-corpus-v1/schema.json` and
`proposals/conformance-corpus-v1/fixtures/complete-v1.json`. Validate the
schema as Draft 2020-12, compile it, and validate the fixture. Then independently
mutate the fixture by removing a required vector member, adding an unknown
member, and replacing the vector class, subject consumer type and expected
disposition with values outside their vocabularies. Then set
`input.files[0].kind` to each member of FR-336's input-file-kind vocabulary
and validate each document; replace it once with `unknown` and validate again.
Compile the published `$defs.InputValue`, `$defs.CallInput` and
`$defs.ReplayProvisionPath` and validate
each tagged value, a call with all four value tags, and invalid tag, member,
decimal, identity, malformed accounting-decimal and replay path mutations.
Verify that call arguments are a positional array of tagged values and that a
`{parameter, value}` argument object is refused by the schema.

For the replay path, `RP-01` supplies the exact `{authority, identity,
bytes_path}` triple and is admitted. `RP-02` and `RP-03` remove `authority`
and `identity`, respectively; `RP-04` and `RP-05` set each value to the empty
string. Each negative is refused by the schema at the row, with no default or
inference for a missing value.

Tag the tests `#[trace("TC-969", "FR-336-AC-4", "FR-336-AC-5", "FR-336-AC-6", "FR-336-AC-11")]`.

Then compile `$defs.ObjectEnvironmentRef`: an identity of `{authority, identity}` is admitted and one with any other member is refused. Tag that test `#[trace("TC-969", "FR-336-AC-10")]`.

## Expected Results

The schema is valid, the fixture and every listed input-file kind are admitted,
the four tagged input-value forms and positional call-file shape are admitted,
and invalid mutations, including a named `{parameter, value}` call argument,
are refused.

## Protocol model-check comparison

Scope: FR-336-AC-19 and FR-336-AC-20. This is a consumer comparison check,
separate from the structural corpus-schema check above.

1. Use complete, independently authored native analysis outcomes for the
   FR-785 symbolic-capacity subject at capacities 1 and 2 and the FR-171
   loop-invariant and loop-termination cases. Validate each complete outcome
   before applying FR-336's comparison projection. Make copies that change
   only the three exploration counts to other canonical in-range decimals.
2. Independently remove a count, add a fourth exploration member, use a JSON
   number instead of a decimal string, and use `"-1"`, `"01"` and an
   out-of-range count. Also compare an unexecuted item with no exploration
   against a copy that invents exploration.
3. Independently change a full protocol key's control rest point, binder,
   counter and queue; then change one transition, capacity binding, requested
   bound, reached limit, verdict and replay status. Permute two unequal
   result items. Change a loop's anchor to another repeat, and change its
   declaration occurrence from ordinal 0 to ordinal 1.
4. Compare otherwise equal invariant and termination request claims for one
   repeat, and then claims for two distinct repeats. Repeat the count-only
   mutation on a model-only analysis item and a simulation outcome.

Step 1 compares equal after projection. Every mutation in steps 2 and 3 is
a mismatch; malformed counts fail before projection. In step 4 the two
claims of one repeat have equal anchors, while claims of distinct repeats
have different node ids; count differences outside the protocol-model-check
scope remain mismatches. Full keys are independently authored by FR-425 and
FR-181 and encoded by FR-331, not copied from candidate output. These steps
do not claim any unexecuted consumer or missing corpus vector is qualified.
