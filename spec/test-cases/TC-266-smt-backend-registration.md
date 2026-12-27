---
id: TC-266
title: "SMT backend registration and capability advertisement"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-349
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-331
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-346
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-347
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-147
    type: verifies
---

# TC-266: SMT backend registration and capability advertisement

## Description

Register the SMT backend (cvc5, with Z3 cross-check) under the AD-010
provider contract and negotiate quantification, induction, composition and
mathematical-integer obligations against its advertised FR-290 (capability
kind, mode) pairs and its negotiation arm.

## Test Procedure

Use the subject and inputs named by FR-349. Execute its
positive case, each declared boundary, and each explicit refusal/non-conclusive
mutation through the real local Rust boundary; compare the complete typed
result and artifact accounting with the criterion.

## Vectors

| Vector | Mutation | Expected disposition |
| --- | --- | --- |
| SMT-01 | Negotiate an item whose required capability kind (e.g. `temporal-satisfaction`) the registered SMT backend does not advertise, while it advertises others (e.g. `value-validity`) | Not a candidate for it; with no other registrant, settles `unsupported` with a warning naming the required kind, unaffected by the backend's other advertised kinds |
| SMT-02 | Run cvc5 and Z3 on the same query: a certified and an uncertified cvc5 `proved`, a replayed cvc5 counterexample and cvc5's own `inconclusive`, each with Z3 `proved`, `refuted` and `inconclusive` | Each pair settles as its table row states: a certified proof stays `proved`, `certified` with `cross_check` naming Z3's verdict; an agreeing uncertified proof keeps `cross_check` verdict `proved`; every other disagreement settles `inconclusive`, `cross-check-disagreement{tool, primary, cross_check}` naming both verdicts; an agreeing counterexample settles `refuted` with no `cross_check`; two `inconclusive` verdicts keep cvc5's cause; neither verdict is silently preferred |
| SMT-03 | Run a claim within cvc5's advertised subset with the optional Z3 path omitted | cvc5's verdict settles the claim with a warning naming the absent cross-check |
| SMT-04 | Negotiate a `value-validity` item carrying an obligation form (e.g. induction) its negotiation arm does not discharge, outside the descriptor's declared obligation-form set (e.g. quantification only) | Settles `unsupported` at the SMT negotiation arm with a warning naming the obligation form and cause `unsupported_projection`/`unsupported-requested-capability`; no artifact is emitted |
| SMT-05 | Configure an explicit Z3 path and remove the executable at that path before either Z3 probe for an admitted cvc5 claim | The configured path fails probe admission and cvc5's verdict settles the claim with the absent-cross-check warning |
| SMT-06 | Give a cvc5 `proved` whose certificate the core's certificate check rejects, with Z3 `proved`, `refuted` and `inconclusive` (FR-349-AC-7) | Each settles `inconclusive`, `certificate-rejected{rule, at}` with the check's rule and locus, never `cross-check-disagreement`; the result carries no `cross_check`, and neither the result entry nor its accounting record holds Z3's verdict |
| SMT-07 | Give a cvc5 `incomplete`, `failed` (a failed tool run included), `unsupported` and `declined` result, each with Z3 `proved`, `refuted` and `inconclusive` (FR-349-AC-8) | Each keeps cvc5's settlement, with no `cross_check` and no refusal |
| SMT-08 | Inspect registration and candidate selection with linked SMT configured, first with cvc5 absent and then with cvc5 and Z3 both available | Exactly one SMT descriptor registers with backend ID `smt`, `tool.name` `filament-contract-codegen` and `tool.version` from the producer's build. Exact capability and mode pairs and `obligation_forms` remain present with cvc5 absent. A compatible item has `smt` as its SMT candidate. Z3 appears neither in the candidate set nor as a separate descriptor even when configured and available |
| SMT-09 | For an admitted item, start with cvc5 absent at the configured path, independently fail or exhaust each probe, return an unlisted version, or make the final version differ from the admitted selection version. Then pass both probes and remove the executable before launch. Also execute a control with both probes passing | Probe absence or failure settles `unsupported` with `tool-unavailable`, and the re-probe mismatch includes `expected_version` and `observed_version`. An unlisted observation includes `observed_version`. Post-probe loss settles `failed` with `tool-unavailable`. The `supported` disposition remains in each case. The executed control alone records its actual cvc5 version in accounting |
| SMT-10 | Return an unlisted or changed version, an error or probe exhaustion for optional Z3. Separately, pass both Z3 probes and remove the executable before launch after cvc5 has offered an uncertified or a core-certified proof | A probe failure permits cvc5 settlement with the absent-cross-check warning. Post-probe loss counts as an inconclusive Z3 attempt. The uncertified proof settles `inconclusive` with `cross-check-disagreement`, and the certified proof keeps certification with `cross_check.verdict` `inconclusive` |
| SMT-11 | Interrupt each solver during a probe and during a query, first with caller cancellation, then with a caller frontend deadline, and then by enforcing the backend wall-clock limit or request `deadline_ms` without caller cancellation. Also trigger a caller cancellation and a backend timeout together | The terminal result is `incomplete`. The applicable caller source is retained in `cancelled{source}`, including the collision case. Backend expiry by itself gives `timed-out`. These stops are distinct from a per-tool probe failure or an inconclusive Z3 attempt |
| SMT-12 | Admit live linked SMT outcomes after authenticated Z3 start, including disagreement and the SMT-11 caller stop after alternate launch. Test alternate launch independently of primary launch. Repeat with no Z3 configuration, failed probe admission, and successful probes followed by prelaunch loss. In live admission substitute another item's or attempt's identity or offer probe-only evidence. Read a saved FR-621 outcome after fresh first-party linked SMT selection, without a launch receipt or available solver, with the member present and with the member omitted. In both contexts submit the same member from a process provider with backend label `smt` | Live accounting retains the checked Z3 identity independently of verdict and primary launch. It omits the member for the unconfigured, probe-refused and prelaunch controls. Live admission refuses substituted or probe-only evidence. The saved reader admits omission, or preserves the supplied `z3` identity as an observation without giving it proof, verdict or launch authority. Both readers refuse the foreign origin at the accounting member. The FR-349 verdict fields follow their own rules |

## Expected Results

Every positive and boundary result matches FR-349; the SMT backend registers
under the same exact provider contract as Kani; a claim within its advertised
(capability kind, mode) pairs and discharged obligation forms settles `proved`, `refuted` with a replayable witness or
counterexample, or `inconclusive`; an item whose kind it does not advertise is
not a candidate for it; each cvc5/Z3 pair settles as FR-349's cross-check
table states: a disagreement over an uncertified proof, a replayed
counterexample or cvc5's own `inconclusive` settles `inconclusive` with an
explicit parity failure naming both verdicts, a rejected certificate settles
`certificate-rejected` without Z3's verdict, and any other cvc5 result keeps
cvc5's settlement; Z3's absence is a warned outcome, never a hold, on cvc5's
own settlement; a claim no registered backend can discharge settles `unsupported`
with a warning naming the required capability kind; when a registered
quantifier-capable, induction-capable or mathematical-integer SMT backend is
present, this corpus also settles at least one FR-346 `forall`/`exists`
obligation, one FR-347 inductive obligation and one FR-147 mathematical-
integer obligation each `proved` and each `refuted` through that backend;
each mutation returns its exact typed disposition with source/provenance and
preserves independent sibling results.
