# Historical shared-reference fixtures

These authored synthetic files retain their original bytes. The current
schema refuses the five-member values in `roles.json` and `semantic.json`.
`adverse.json` records expectations for that historical shape.

`trace.json`, `fault-model.json`, `review-procedure.json`, `oracle.json`,
`observation.json`, `review-disposition.json` and `profile.json` are the
payloads or profile associated with the historical references.
`raw-duplicate.json` supplies a current strict raw-intake control.

The producer tests exercise structural admission and refusal. The current
positive production cases use actual producer output, and Verification
independently checks role matching, feature support, semantic projection,
artifact binding and report correspondence under
[IT-003](../../../spec/integration/IT-003-verification-reference-amendment.md).
