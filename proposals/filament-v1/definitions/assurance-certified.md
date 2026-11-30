# Certified-proof assurance profile

Profile identity: `filament.assurance.certified/v1`. Selection role:
`assurance_profile`. Language: `ix:native` / `1-draft`.

This profile selects no semantic layer and admits no additional source forms.
Its only effect is to supply the default certification policy for a
package-backed analysis or run request. The exact selection is retained in the
checked-package lock's `profile_selections` under role `assurance_profile`.

When a request uses a checked package whose lock selects this profile, an
absent `require_certified` member defaults to `true` and the request applies
`RequireCertified`: a proof whose certification is `uncertified` or `trusted`
settles `inconclusive`. An explicit `require_certified: true` has the same
effect. An explicit `require_certified: false` overrides the profile default
and selects `AdmitAny`. Without this profile, an absent or false member selects
`AdmitAny`; an explicit true member selects `RequireCertified`.

The profile changes neither the available proof routes nor the proof checks
they perform. It also does not certify a result itself: certification remains
the result property defined by FR-331, and policy settlement remains the rule
defined by FSL FR-1052.

This runtime profile is distinct from Quoin's review-policy
`AssuranceProfile` (Quoin [FR-095](ix://agent-ix/quoin/FR-095)) and the change
assurance verification receipt (Quoin
[FR-065](ix://agent-ix/quoin/FR-065)). Those artifacts govern specification
review and change-evidence verification; this profile selects only the default
proof-certification policy of a package-backed analysis request.
