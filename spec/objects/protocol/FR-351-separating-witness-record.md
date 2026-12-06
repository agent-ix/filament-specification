---
id: FR-351
title: "Separating witness record"
type: FR
object: value_object
relationships:
  - target: ix://agent-ix/filament-specification/FR-061
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-094
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-243
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-041
    type: references
  - target: ix://agent-ix/filament-specification/FR-197
    type: references
  - target: ix://agent-ix/filament-specification/FR-200
    type: references
  - target: ix://agent-ix/filament-specification/FR-207
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-204
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
---
# FR-351: Separating witness record

## Description

When a truth result settles on a `decisive-witness` or `decisive-counterexample` basis, the result producer SHALL retain exactly one separating witness record with the deciding quantifier, deciding comparison, operands, decision path, deciding element, index, value path and trace position below. A strict reader accepts a witness only as this exact record or as its absence.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| deciding_quantifier | JsonObject | 0..1 |  |
| deciding_element | String | 1..1 |  |
| index | Integer | 0..1 |  |
| value_path | RuntimeValuePath | 1..1 |  |
| trace_position | String | 0..1 |  |
| deciding_comparison | JsonObject | 0..1 |  |
| operands | String | 0..* |  |
| decision_path | JsonObject | 0..* |  |

## Field sources

Type and Multiplicity above were derived from the retained text below. Where that text does not state a value, or states a form the table cannot hold, the row is listed here.

| Field | Derivation note |
|---|---|
| deciding_quantifier | JSON object, occurrence key (node_id, role, ordinal) of the quantifier node; absent for a family with no quantifier occurrence |
| deciding_element | type not stated in source; see Field sources |
| index | where the family assigns a positional index |
| trace_position | type not stated in source; see Field sources |


| Property | Description |
| --- | --- |
| deciding quantifier | The occurrence key (`node_id`, `role`, `ordinal`, the [FR-322](../interfaces/FR-322-checked-package-artifact.md) `source_map` key) of the quantifier node whose decisive occurrence decided the result, where the decision is a collection quantifier's decisive occurrence (collection `forall`/`exists`, FR-041-AC-4). It holds the quantifier node's identity and tells two occurrences of one node apart. Absent for a family whose decision has no quantifier occurrence. |
| deciding element | The exact value that decided the result: the witness or counterexample value at the point evaluation stopped (FR-041-AC-4; FR-061; FR-094; FR-243). |
| index | The exact position of the deciding element within its enclosing bounded collection, where the family assigns a positional index (collection `forall`/`exists`, FR-041-AC-4). Absent for a family that assigns no positional index. |
| value path | The exact [FR-207](../foundation/FR-207-runtime-value-path.md) runtime value path from the assessed subject's root to the deciding element's location, including into a nested record, collection or model reference. For a collection quantifier it ends at the quantifier's domain collection, and the index names the element. For a computed domain it names the stored source collection, and for a collection built inside the claim it is rooted at the building expression's occurrence key (FR-207 "Computed collections"). |
| trace position | The exact position within the retained execution or observation trace at which the deciding element was produced or observed, where the family retains a trace (temporal, FR-094; protocol, FR-243). Absent for a family that retains no trace and for exactly the closed-recording absence decision below, which has no deciding observation position. |
| deciding comparison | The occurrence key (`node_id`, `role`, `ordinal`, the FR-322 `source_map` key) of the authored comparison (`=`, `!=`, `<`, `<=`, `>`, `>=`) whose result decided a state clause, where the decision path ends at that comparison. Absent otherwise. Present exactly when `operands` and `decision_path` are present, and never together with a deciding quantifier. |
| operands | The comparison's two operand values, exactly two, left then right, each an exact runtime value in the deciding element's encoding. Present exactly when the deciding comparison is. |
| decision path | The occurrence keys of the claim nodes the decision walk visited, from the claim root to the deciding comparison, root first and the comparison's own key last; non-empty. Present exactly when the deciding comparison is. |

## Family neutrality

This one record shape backs every family's decisive settlement, and no family defines a distinct shape:

- **Collection** — `forall`/`exists` stop at their specified decisive occurrence and retain its source binding (FR-041-AC-4); that quantifier, occurrence and binding are the deciding quantifier, deciding element, index and value path above.
- **Temporal** — a decisive temporal witness or counterexample preserves the truth under every admitted continuation only with completed assessment execution, exact complete decision support and this record (FR-094, FR-061-AC-8).
- **Comparison** — a state clause whose decision path ends at an authored comparison is decided by that comparison's operand values over the closed admitted observation, so the comparison separates the clause's truth from its negation as a stopped quantifier does. Its record names the comparison, its two operand values and the decision path to it; the deciding element is the comparison's Boolean result, the value path is rooted at the clause's subject binding with an empty `steps` array, and the deciding quantifier, index and trace position are absent. A comparison inside a quantifier body is never recorded: the walk ends at the quantifier.
- **Protocol** — an open decision scope settles `satisfied` or `violated` because the selected profile proves the retained witness or counterexample preserves that truth under every admitted continuation (FR-243 `decisive-witness`, `decisive-counterexample`).

## Assessed subject's root

The assessed subject's root is the claim's binding of the subject it is
assessed over. It has two parts: the selected observation identity, and the
subject within that observation. The value path's `root` is this binding.
For a protocol claim the subject is the [FR-204](../foundation/FR-204-declared-object-identity.md)
declared object identity that the claim is assessed over, written as an
FR-207 `object` root subject.

The root is not derived from the checked package. A checked protocol
definition names no observation, and no FR-207 subject kind names a protocol
definition, so the analysis cannot compute the root. The caller that binds
the claim to its subject carries the root on the request. For a
`local-projection`, `realizability` or recording-mode `global-conformance`
item the carrier is the item's
`assessed_root` member ([FR-331](../interfaces/FR-331-backend-provider-envelope.md)
"Items"), an FR-207 `root` object with exactly `observation` and an `object`
subject. The producer copies `root.observation` and `root.subject` of the
record's value path verbatim from `assessed_root`, and never invents,
derives or defaults either. A request of these kinds/mode with the root, or
either part of it, absent is refused `invalid_runtime_input`/`missing-member`
naming the absent member. The root is request-scoped settlement data: it is
not a member of the FR-174 or FR-175 derived-artifact key, so two results of
one key under different roots differ only in this record. Recording-mode root
changes likewise leave the checked protocol definition key unchanged while
remaining part of request and canonical operation identity. Every-behaviour
global conformance does not acquire this request member. No workflow-instance
key, recording reference or protocol definition substitutes for a caller root.

For a decisive protocol-analysis counterexample, `value_path` has an empty
`steps` array. FR-207 defines an empty `steps` array as the subject itself,
never as an absent path. No FR-207 step kind selects a node of a checked
protocol graph, so the path introduces no step: `deciding_element` names the
node.

For an observation-decided recording counterexample that retains a compact
causal prefix, `trace_position` SHALL be the deciding observation's exact index
in the retained recording's `observations` array, not its causal rank. The
original assessment's position and its original obligation witness and
compensation-attempt indices remain in the original assessed recording's array
scope. The producer SHALL privately retain the actual ordered kept-original-index
association and explicitly translate the published counterexample position and
all projected observation references, including local-order, correlation,
lifecycle and any supplied existing selection/workflow binding indices, to the
compact array scope. Checked and native transition identities remain unchanged.
Original-context validation SHALL check that association against its actual
admitted assessment/prefix; public raw replay SHALL assess the supplied compact
recording in its own index scope without acquiring original-source authority
from supplied metadata. No new wire index, sparse array, full-recording fallback,
default position or implicit renumbering replaces the private association.

## Closed-recording absence decisions

When the protocol recording's decisive violation is missing evidence with no
deciding observation, the producer SHALL retain the actual violated obligation,
its `missing` cause, empty observation witness and the actual closing evidence
required by that obligation. Missing Finish requires its declared Finish and
complete closure scope. Missing await/compensation window-clock evidence follows
its own closed-recording rule without acquiring that Finish prerequisite; an
actual evaluated reading retains its observation position. Open absence remains
pending and supplies no absence counterexample.

For exactly this closed-absence decision, the separating record SHALL omit
`trace_position`, since no observation produced the missing evidence. The
deciding element SHALL name the actual checked obligated node: the declared
Finish or actual await/compensation subject as applicable, not an assertion that
it was observed. The producer retains the checked decisive-subject association
before publication sorting, including the real declared binding for an aggregate
row. No rendered obligation label, protocol definition, arbitrary node, other
observation, zero or trace-length sentinel supplies an absent component. If the
actual checked binding is unavailable, the producer retains its typed unavailable
boundary rather than inventing a witness. The value path copies the caller's
assessed root with empty `steps`; quantifier, collection index and comparison
components stay absent where inapplicable.

The retained counterexample SHALL contain the closed causal scope that actually
establishes the absence, with its actual closure and premises. A final batch
observation prefix can be that scope; an unexamined full recording wrapper is
not a fallback for an absent position. An observation-decided counterexample
keeps its actual deciding position and causal prefix. Existing recording fields
may be re-encoded from admitted typed values while preserving semantic values,
identities, local-order/correlation relations and original index associations;
input token spelling is not witness identity. Strict original-byte admission
still refuses duplicate members, header and identity defects before retention.
No sparse array, new index wire or fabricated closure observation is introduced.
Replay SHALL verify the exact checked decisive subject, actual closure/absence
prerequisites, causal scope and optional position, not only refutation plus an
absent position. Native coverage of observed history does not require every
declared step to have occurred and does not suppress a missing-Finish finding.

## Witness-free dispositions

A separating witness accompanies only a `decisive-witness` or `decisive-counterexample` settlement basis (FR-243). Resource exhaustion or cancellation retains the incomplete-execution disposition, originating stage, charged work item and effective limit or cancellation source, and carries no witness. A valid checked subject with an unsupported requested backend capability retains the checked subject and emits no substitute witness in the deciding element's place. A strict reader accepts a witness only as the exact record above or as its absence; extending FR-094-AC-7's one-axis-substitution refusal to the witness axis, it refuses a record missing a required component, carrying a foreign shape, or substituting a default for absence on any one component.

## Identity and comparison

- **Identity kind** — *value*. A separating witness record has no identity of its
  own; it is compared componentwise over its key.
- **Key** — the deciding quantifier where the family has one, the deciding
  element identity, the index where the family assigns one, the value path,
  the trace position where the family retains one, and the deciding
  comparison, operands and decision path where the decision ends at a
  comparison.
  Equality is componentwise over the key and nothing else. Display name, source
  path, span, message text, locale and rendering never participate.
- **Key order** — **none is established.** No requirement states a total order
  over separating witness records, and this artifact supplies none.
- **Causal order** — none of its own. The decisive settlement it substantiates
  carries its own supersession lineage under FR-061 and FR-243, which is never
  derived from this record's key order, timestamp or source position.
- **Absence** — an absent key component compares only to absence, never to a
  default or empty value. The record itself is either present in full or
  absent; there is no partial record. A witness absent under a `decisive-witness`
  or `decisive-counterexample` basis is a refusal, not an empty substitute
  (see **Witness-free dispositions**).

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-351-AC-1 | Every retained separating witness carries its exact deciding-element identity, plus a deciding quantifier occurrence key where the decision is a collection quantifier's, an index where the family assigns one, an FR-207 value path from the assessed subject's root, and a trace position where the family retains one, except exactly AC-11's closed-absence decision with no deciding observation. | Test (TC-254) |
| FR-351-AC-2 | The identical record shape backs a decisive bounded collection occurrence (FR-041), a decisive temporal witness or counterexample (FR-094, FR-061), and a decisive protocol witness or counterexample (FR-243, FR-061); no family defines a distinct witness shape. | Test (TC-254) |
| FR-351-AC-3 | A result with an exhausted or cancelled assessment execution carries no witness. | Test (TC-254) |
| FR-351-AC-4 | A result settling with an unsupported requested backend capability retains the checked subject and emits no substitute witness. | Test (TC-254) |
| FR-351-AC-5 | A strict reader accepts a witness only as the exact record above or as its absence; a record missing a required component, carrying a foreign shape, or substituting a default for absence on any one component is refused. | Test (TC-254) |
| FR-351-AC-6 | No ordering over separating witness records is asserted by this artifact or inferred from presentation text. | Inspection |
| FR-351-AC-7 | A collection `forall` refuted at its third element records the refuting quantifier's occurrence key, that element, index 2 and the value path to the stored collection; two otherwise-equal records naming different occurrences of one quantifier node compare unequal; a `filter` or `map` domain records the stored source collection and source index; and an element of a collection built inside the claim records a value path rooted at the building expression's occurrence key. | Test (TC-254) |
| FR-351-AC-8 | A decisive local-projection, realizability or recording-mode global-conformance counterexample's record has a `value_path` whose `root.observation` and `root.subject` equal the request item's `assessed_root` exactly, an `object` root subject and an empty `steps` array; a request with `assessed_root`, its `observation`, its `subject` or a required object-subject member absent is refused `invalid_runtime_input`/`missing-member` naming the absent member. Two requests that differ only in `assessed_root` yield the same FR-174/FR-175 derived-artifact key where applicable or the same checked protocol definition key for recordings, and records that differ only in `value_path.root`; request/canonical operation identity retains the differing root. Every-behaviour global conformance does not acquire this carrier. | Test (TC-254) |
| FR-351-AC-9 | A state clause `present(self.parent) implies self.version = value(self.parent).version`, refuted over an observation where `self.version` is 600 and its parent's is 0, retains one record whose `deciding_comparison` is the `=`'s occurrence key, `operands` `[600, 0]`, `decision_path` the `implies`'s key then the `=`'s, `deciding_element` `false`, a `value_path` rooted at `self`'s binding with empty `steps`, and no `deciding_quantifier`, `index` or `trace_position`; two records equal except in one operand compare unequal. | Test (TC-2014) |
| FR-351-AC-10 | A strict reader refuses a record carrying `deciding_comparison` without `operands` or without `decision_path`, `operands` holding one or three values, an empty `decision_path`, a `decision_path` whose last key is not the `deciding_comparison`, or `deciding_comparison` together with `deciding_quantifier`, and admits AC-9's record. | Test (TC-2014) |
| FR-351-AC-11 | Source and admitted-package closed-recording missing-Finish refutations with complete closure scope retain the actual checked Finish node, violated/missing obligation, empty observation witness, exact caller root and no trace position, including when native coverage of the observed live-instance prefix is complete. Closed missing await/compensation clock evidence retains its actual checked subject and absent position under its own window rule without the Finish complete-scope prerequisite; open counterparts remain pending and evaluated readings retain their actual indices. Readers and replay reject invented nodes/positions, other observations' indices, absent actual root components, wrong closed scope and refuted-plus-None substitutions; actual observation-decided counterexamples keep their real causal prefixes. Admitted semantic re-encoding changes no evidence identity and does not bypass original duplicate/header/identity refusal. | Test |
| FR-351-AC-12 | Source and admitted-package observation-decided recording controls with original observations `[A,B,P,D]`, actual causal order `[2,3,0,1]` and D at original index 3 retain kept-original indices `[2,3]` as compact `[P,D]` and publish counterexample/FR-351 position 1 while original assessment/witness/attempt references to D remain 3. Permuting the same facts to `[D,A,P,B]` with remapped causal order `[2,0,1,3]` retains kept `[0,2]` as compact `[D,P]` and local order `[1,0]`, publishing D position 0 rather than its causal rank 1. Public raw replay reproduces at the supplied compact recording's array index and rejects incorrect original-index/causal-rank substitutions. Original-context validation checks the actual private kept association and refuses foreign mappings; every projected observation-indexed relationship and supplied selection/workflow binding shares compact scope, original rows stay original-scoped and checked/native transition identities stay unchanged. | Test |

## Dependencies

- [FR-041](../../functional/foundation/FR-041-evaluate-ordered-queries.md) supplies
  the collection family's decisive occurrence and source binding.
- [FR-061](../../functional/protocol/FR-061-report-orthogonal-results.md) supplies
  the retained-witness/counterexample rule this record substantiates.
- [FR-094](../../functional/temporal/FR-094-interpret-progress-history-and-closure.md)
  supplies the temporal family's decisive-settlement conditions and the
  one-axis-substitution refusal this record extends.
- [FR-197](../../functional/ir-proof/FR-197-replay-backend-counterexamples.md)
  supplies the replay envelope this record's shape now types.
- [FR-200](../foundation/FR-200-filament-assessment-domain.md) supplies the identity
  discipline.
- [FR-243](FR-243-settlement-basis.md) supplies the protocol family's
  `decisive-witness` and `decisive-counterexample` bases this record
  substantiates.
- [AD-003](../../assurance/AD-003-native-filament-language-charter.md) supplies the
  incomplete-execution and unsupported-projection dispositions this record
  stays witness-free under.

## Status

Draft. Gives the separating witness or counterexample that FR-061, FR-094, FR-243
and FR-041 already retain abstractly its exact field-level shape. Implementation
and replay evidence remain planned under
[agent-ix/filament-spec-language#186](https://github.com/agent-ix/filament-spec-language/issues/186),
[agent-ix/filament-contract-codegen#50](https://github.com/agent-ix/filament-contract-codegen/issues/50)
and [agent-ix/filament-verification#38](https://github.com/agent-ix/filament-verification/issues/38).
