---
id: TC-2090
title: "Function body location rows in checked term data"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
---

# TC-2090: Function body location rows in checked term data

## Description

Verify that `checked_term_data.body_locations` carries the checker's
location of every term of a function's body walk, that the strict reader
admits a complete set of rows and keeps each captured path, and that it
refuses each defect at its own locus, and that a source-model clause
function's rows carry no check-time package in their `name`, and that a
source-route effective precondition is its own clause function. Scope:
FR-322-AC-490, FR-322-AC-494, FR-322-AC-510, FR-322-AC-513, FR-322-AC-544.

The sibling `use_locations` cases verify the generic claim/slot/visit association
without changing the function-body carrier. Their scope is FR-322-AC-557 through
FR-322-AC-562 and FR-322-AC-564 through FR-322-AC-566. Schema qualification is
separate from strict-reader and producer qualification: passing the former does
not establish the latter.

The authored interval-member cases below cover FR-322-AC-662 through
FR-322-AC-666. They extend this same consuming-use fixture family and its
existing source-map owner; no second package representation is used.

## Test Procedure

1. Validate the BL-01 vector of `checked-term-data-vectors.json`
   (`function f(p: Float64[nearest-even], q: Float64[nearest-even], r: Float64[nearest-even]): Boolean pure { sqrt(p) <= sqrt(q) }`)
   against the schema, admit it with the strict reader, and read the rows of
   the two `sqrt` applications through the typed read.
2. Admit BL-02 (BL-01 with the second `sqrt`'s path `[0]`, written `{up: 0, down: []}`) and
   compare its node ids, `name` and that row's typed path with BL-01's.
3. Admit each reader-refusal vector BL-R1 to BL-R6.
4. Admit BL-03, then BL-03 with its occurrence-1 `+` row removed.
5. Validate a `checked_term_data` object with the four other arrays and no
   `body_locations`, and admit BL-01 with the whole carrier removed.
6. Emit FSL FR-531-AC-40's unit (a precondition clause function of an
   operation of a source object type, `SourceOwner` identity `I`) and read
   every `body_locations` row of that clause function.
7. Read BL-01's and BL-03's row locations as `{origin, up, down}`; admit BL-R9 and BL-R10; validate BL-S5 and BL-S6 against `BodyLocation`; build BL-D1 and BL-D2 by the vector's `deep_body` rules, count their location entries, admit them and read the typed paths.
8. Admit BL-04 and BL-05, read the paired occurrence and term ordinals and application paths under both record fields and tuple positions, check the compact delta across components, and admit BL-R11.
9. Admit BL-06 and inspect its single subtraction node, its two distinct record-value parents and their tuple/function reachability. Read both rows of occurrence 2 in rank order and their compact locations.
10. Emit a source unit whose operation has exactly one authored precondition
    clause and a source-route dispatch candidate with that effective
    precondition, and read the candidate's `effective_precondition` handle and
    the declarations of the operation's clause functions.

11. Validate the `use_locations.row` shape and UL-S01..S29 in
    `checked-term-data-vectors.json` against their indicated V2 `$defs` and the
    containing `CheckedTermData` definition. Preserve the existing five required
    arrays and existing function-body/clock-predicate schema cases.
12. Build genuine checked packages by UL-P01..P06's fixture construction rules,
    retaining all existing carrier obligations. Read each exact claim/slot root
    through the typed lending reader. Compare repeated visits, explicit occurrence
    and selected-region associations, term ordinals and reconstructed paths with
    the published expectations. Run the producer over the matching source
    constructs and compare its emitted associations with the checker's captures.
13. Apply UL-R01..R18 individually to their stated base packages and run the strict
    reader. Run UL-W01..W03's deep, work-boundary, repeated-edge and cursor-drop
    constructions under caller-supplied finite work limits.

14. Construct UL-O-P01..P04 in `use-location-root-vectors.json` using the existing
    structural identity and own-declaration rules. Preserve all authored and
    contributing claim-name rows. Admit positives, apply each UL-O-R mutation,
    and request UL-O-F exact roots through the typed factory. Compare exact
    eligible claim occurrences, row associations, codes and member loci; retain
    the original finite work policy and paid-prefix controls. This is strict
    reader/producer qualification, distinct from the schema/vector integrity
    test in this repository.

15. Run UL-I-P01..P04, UL-I-R01..R16 and UL-I-W01 below at their owning native
    producer, strict-reader and lending boundaries. Compare the complete typed
    result, original source reference, code, cause, document pointer and unpaid
    native locus. These are normative construction procedures, not a claim
    that existing schema/vector integrity tests execute the new reader path.

### Authored interval construction procedure

Use TC-368's `Rpc` timed model for the standard-language construction, binding
`c: Rpc::Call`, `p` to `c.inflight` and `q` to `not c.inflight`. For the native
construction use the existing `Config::ConfigVersion` timed subject and its
required `versionNumber: Int[0, 1000]` field from
`fsl-semantics/tests/it/model_operations.rs::config_version_document`: bind
`p` to `c.versionNumber = 0` and `q` to `c.versionNumber = 2`.
`timed_intervals.rs::a_checked_timed_clause_reaches_package_check` already
uses that declared field in a typed timed-clause package check. Keep the real
selected model, source owners, unit declarations and native source check.

The committed native
`timed_intervals.rs::a_punctual_interval_is_unsupported_outside_a_bounded_window`
remains the exact interval-span oracle, `first(&text, "[2 ms, 2 ms]")`.
Its `c.healthy` atoms are untyped text in the family check, not declared model
fields; that text is not a typed package-emission input. P01/P02 below use
the declared-field bindings and compute the same exact interval oracle in
their own original source text.
The following steps specify new package qualification; inspection of that
committed test alone establishes no runtime PASS for them.

| Construction | Procedure and exact expected result |
| --- | --- |
| UL-I-P01 | Check `always (holds(c.versionNumber = 0) implies eventually[2 ms, 2 ms] holds(c.versionNumber = 2))` with the typed native fixture above. Before lowering, record the real consuming declaration/claim occurrence, formula arena ordinal, whole operator capture and `first(&text, "[2 ms, 2 ms]")`. Emit through the existing source-map writer, discard source forms, strict-read only the emitted bytes, and lend the interval slot at that operator's formula visit. Its region equals that recorded span including both brackets and the exact original source reference; the whole operator and declaration regions are different. The formula row keeps the whole operator. The package request's `Unsupported`/`PunctualInterval` names exactly the source request's interval locus. |
| UL-I-P02 | Repeat with `eventually[2 ms, 2 ms] holds(c.versionNumber = 2)` on origin. Strict admission retains the interval fact; classification is `BoundedWindow{horizon: 2}` with no unsupported-punctual disposition. Compare the source and package evaluation of the unbounded form over the same supplied timed trace; existing timed semantics and accounting are equal. Interval provenance does not add an engine arm. |
| UL-I-P03 | In the same real fixture, use two equal punctual operators in different formula positions and two equal authored declaration occurrences, retaining their genuine distinct occurrence captures even if graph nodes share. Add the existing UL-P02 repeated-edge construction to visit one captured site twice. Every declaration/formula visit has its own use row; member pairs retain each original operator/interval association and source arena ordinal. Repeated reaches retain the same captured site and ordinal without collapsing rows. Compare original captures rather than looking up the repeated text. |
| UL-I-P04 | At the source-form owner's crate-local construction boundary, use the existing `TemporalFormulaForm::new(nodes, root)`, `TemporalNodeId::from_index` and `TemporalOperatorForm.operands`. For an unbounded `always` over a conjunction of punctual subtrees A and B, retain source operand order `[A, B]` but store B's subtree before A's, remapping ids and preserving every span. Keep the root first and every operand after its parent, as the arena contract requires. This is a crate-local fixture construction, not a public reindex API or a new source-admission route; the ordinary parser's preorder alone does not exercise this distinction. Record the native checker oracle from that actual arena: B is the first punctual site in arena order although A precedes it in formula traversal and source bytes. Emit, discard the forms and compare the package locus: it is B's original interval region, selected by its least captured `source_ordinal`. Repeat through the native embedded-source mapping with a nonzero wrapper prefix and through two source documents containing identical interval text: each interval uses its original source reference and offsets, not the wrapper's or the other document's. Also check a written `[0 ms, *]` normalized to an unbounded operator: its captured member and interval-use row remain present. |

For refusal constructions, use a genuine P01/P03 package with all other
obligations satisfied. Let `i` be the targeted interval row's actual array
index, `f` its matching formula row, `j` its selected source-map entry and
`k` the selected `temporal_intervals` pair. Recompute canonical encoding and
row order where a mutation changes a key, except in an explicit order case.
Each row below is one independent mutation. Unless named otherwise, the code
and cause are `invalid_package`/`invalid-value`; every refusal returns no
package or partial interval fact and precedes unsupported classification.

| Construction | Mutation | Expected document pointer or outcome |
| --- | --- | --- |
| UL-I-R01 | Remove the required interval row, retaining its formula row and pair. Repeat with the whole `use_locations` and then the whole `checked_term_data` removed. | `/checked_term_data/use_locations`, after all supplied rows pass. |
| UL-I-R02 | Remove `temporal_intervals` from the operator's selected map entry while keeping the nonnull canonical interval and otherwise valid rows. | `/source_map/{j}/temporal_intervals`. |
| UL-I-R03 | Change the root declaration to a foreign, absent, wrapper or known non-own contributing node, with an otherwise well-shaped row. | `/checked_term_data/use_locations/{i}/root/declaration`. An unknown named claim ordinal independently refuses at that row's `root/occurrence`. |
| UL-I-R04 | Replace the other valid declaration occurrence's corresponding interval row with this P03 row, changing only its root to that occurrence, whose declaration region is disjoint. Remove the original targeted row so no duplicate key precedes the region check; missing original coverage is checked later. | `/checked_term_data/use_locations/{i}/region`, the original declaration containment check. |
| UL-I-R05 | Set `formula_ordinal` to a visit beyond the formula or to a non-interval-capable formula node. Separately set `visit` to 1 on the correct interval slot. | Respectively the row's `root/slot` and `visit`. |
| UL-I-R06 | Target another interval-capable formula visit with a different reached application, preserving a valid source-map/member association and clause containment for the supplied application. | The row's `application`. For a shared application with a different valid expression occurrence than `f`, independently mutate just that occurrence and its matching region; it refuses at `occurrence` after the ordinary membership check. |
| UL-I-R07 | Change only the interval row's region source to another locked source document that contains identical text and offsets. | The row's `region`; text equality cannot replace exact selected member/source membership. |
| UL-I-R08 | Change only the interval row's region to a well-shaped nonmember region within its declaration. | The row's `region`. |
| UL-I-R09 | Duplicate an interval row without changing its `(root, visit)`. | `invalid_package`/`conflicting-definition` at the later row, `/checked_term_data/use_locations/{i}`. |
| UL-I-R10 | Replace only the interval row's region with `f.region`, which is a genuine ordinary source-map operator region. | The interval row's `region`: it is not the selected pair's interval member. Separately change the pair's interval region to equal its operator region as well; it refuses at `/source_map/{j}/temporal_intervals/{k}/region`, before row checks. |
| UL-I-R11 | Give a pair a well-shaped `operator_region` absent from its map entry's ordinary `regions`. | `/source_map/{j}/temporal_intervals/{k}/operator_region`. |
| UL-I-R12 | Give a pair an interval region in another source or outside its operator bounds; separately put the association on an ineligible node or non-expression occurrence. | Respectively the pair's `region` and the entry's `temporal_intervals`. |
| UL-I-R13 | Repeat a selected operator-region pair; separately reverse two different pairs relative to their ordinary region order. | Respectively `invalid_package`/`conflicting-definition` at the later pair and `invalid_package`/`invalid-value` at the first descending pair. |
| UL-I-R14 | Reuse one captured `source_ordinal` for a distinct member-map site within the same declaration occurrence. | `/source_map/{j}/temporal_intervals/{k}/source_ordinal` of the later consumed conflicting site. Repeated reaches of the same captured site remain admitted. |
| UL-I-R15 | Remove a pair's `source_ordinal`, supply an extra field, use a negative/unsafe ordinal, or use a temporal interval slot without `formula_ordinal` or with an extra coordinate. | `malformed_wire` at the exact missing or offending member under the existing closed-schema rule. Validate these shapes against `SourceMapEntry`, `TemporalIntervalSource` and `UseLocationSlot` in the existing V2 schema. |
| UL-I-R16 | While original source forms are still available, change a producer capture to another interval's same-text span, a whole operator/clause/default region, wrapper-relative offsets, or the wrong source-arena ordinal. | The existing producer source-provenance verification refuses before publication. These are producer controls, not new byte-reader diagnostic codes. For comparison, coordinated map/use edits that still satisfy all structural rules are not a byte-reader proof of source faithfulness; apply TC-988's original producer/consumer trust boundary. |

UL-I-W01 uses a genuine emitted P03 package and separately exercises the
producer capture/emission, strict read and lending phases on each phase's
original caller ledger. Observe the provider's actual requests and their
native loci, without replacing the ledger or deriving an allowance from
elapsed time. For each phase, record the complete successful work/storage
deltas and replay with those exact remaining allowances on an equal caller
ledger with a nonzero paid prefix. Assert equal package/ordered interval facts,
regions, captured ordinals and total prefix-plus-delta charges.

For each new map join, source-order check and interval-row/path/storage
reservation, set the relevant work or storage limit one below the cumulative
charge through that request, leaving the other resource sufficient. The denied
request is the original provider request, with its attempted amount, bound and
native source/row/root/node/path locus; no request or fact from an unpaid
suffix occurs. Work and read-storage denial preserve the existing native
budget outcome, including diagnostic-denial exhaustion where applicable.
After a lending denial, another step is fused, dropping the cursor preserves
the admitted package, and a retry with an explicitly supplied adequate caller
allowance returns the complete facts. Previously paid setup/work remains
charged to its original owner. Admission/emission denial returns no partial
package. No interval-specific ledger, counter, quota or default allowance is
introduced by any control.


Test: `tests/checked_package_v2.rs` `tc_2090_function_body_location_rows`
(steps 1 to 5 and 7 to 9); FSL `tests/it/dispatch_emission.rs` (step 6). Step
10 in FSL: `fsl-semantics/tests/it/source_objects.rs`
`the_source_and_model_twins_link_equal_tables_and_check_equal_types` checks, on
the checked graph, that the source candidate of `Order::size`, which has one
contributing precondition clause, names an effective-precondition function
whose name differs from that clause function's;
`fsl-package/src/emit/tests/source_objects.rs`
`a_source_operation_declares_its_effective_precondition_function` checks that
an emitted package declares `["Order", "measure", "effective_precondition"]`.
Neither reads the emitted candidate's handle against the emitted declarations.

`tests/use_location_roots.rs` checks the published step-14 examples' closed
wire shapes and construction/oracle table integrity only. It does not replace
the strict-reader construction and factory checks of step 14.


## Expected Results

- Step 1: BL-01 is schema-valid and admitted; every row's origin is
  `{kind: "function_body", function: <f>, name: "f", index: 0}`; the first
  `sqrt` row's path is `[0]` and the second's is `[1]`, not `[1, 0]`.
- Step 2: admitted; equal node ids and `name`; the changed row reads `[0]`.
- Step 3: each refuses `invalid_package`/`invalid-value`: BL-R1 at
  `/checked_term_data/body_locations`; BL-R2 at the row's `application`;
  BL-R3 at the last row's `name`; BL-R4 at the last row's `index`; BL-R5 at
  the row's `function`; BL-R6 at the added row's `application`.
- Step 4: BL-03 is admitted with two rows for its one `+` node, at its `expression` occurrences 0 and 1, each `term_ordinal` 0, paths `[0]` and `[1]`; without the occurrence-1 row it refuses at `/checked_term_data/body_locations`.
- Step 5: the object is `malformed_wire`; the carrier-less package refuses
  `invalid_package`/`invalid-value` at `/checked_term_data/body_locations`.
- Step 6: every row's `name` begins `ix://I/`; none begins `ix://source/`.
- Step 7: the relative locations FR-322-AC-490 and FR-322-AC-510 state, and rebuilt paths equal to the checker's; BL-R9 and BL-R10 refuse `invalid_package`/`invalid-value` at their row's `location/up`; BL-S5 and BL-S6 are `malformed_wire`; BL-D1 and BL-D2 are admitted within the stated entry counts, with the paths stated.
- Step 8: BL-04 and BL-05 are admitted with eighteen rows and the paired occurrence/term ordinals and paths of FR-322-AC-513. The record is walked in stored `z`, `a` order and the tuple in position 0, 1 order: component 0's last composition path `[0]` precedes component 1's first `sqrt` path `[1, 0]`, whose delta is `{up: 1, down: [1, 0]}`. Reversing either component order or resetting the previous path at the boundary fails these assertions. The composite values have no rows. BL-R11 refuses `invalid_package`/`invalid-value` at `/checked_term_data/body_locations/16/location/up`.
- Step 9: BL-06 is admitted. Exactly one `expression`/`binary` node (index 1) applies `filament.op.integer.sub` to `0` and `1`; distinct record-value nodes 3 and 4 both reference it, and tuple node 6 and function `f` node 7 reach both parents. The application has occurrence `{ordinal: 2, role: "expression"}` and its matching source-map entry. Rows for that occurrence pair first with parent 3 (`term_ordinal` 0, path `[0, 0]`, `{up: 0, down: [0, 0]}`), then parent 4 (`term_ordinal` 1, path `[1, 0]`, `{up: 2, down: [1, 0]}`). Composite values have no rows.
- Step 10: the handle names a `function` node declared `[<type>, <operation>, "effective_precondition"]`, and the authored clause function declared `[<type>, <operation>, "precondition", <label>]` is a different node.
- Step 11: exactly UL-S01..S11 and UL-S27/UL-S29 are schema-valid among the
  published cases; every other UL-S case fails. The row is admitted structurally
  as a member of `CheckedTermData.use_locations`; its absence does not relax the
  strict reader's row-coverage obligation.
- Step 12: each positive is admitted with the exact explicit associations. In
  particular, the first shared H use selects occurrence 1 and the second selects
  occurrence 0; two reaches of one expression occurrence retain term ordinals
  0,1. Hyper roots name their own claim, never a shared wrapper occurrence.
  Source-relative paths remain independent from wire visits and byte regions;
  the selected region need not be the occurrence's sole source-map region.
- Step 13: each reader-refusal vector reports its stated code/cause/locus and no
  package. Work exhaustion reports the attempted charge and first uncharged
  locus without a partial view; a sufficient allowance returns the exact ordered
  rows. Deep paths are lent one at a time, every repeated edge is visited, and
  dropping/restarting a cursor preserves the package and complete read.

- Step 14: own-declaration roots alone require consuming rows; every equal
  authored occurrence remains distinct. Contributing rows remain valid name
  metadata but are refused as extra consuming roots. Missing authored rows,
  wrong occurrence/region and earlier name ambiguity retain their exact
  refusals. With a present channel, a non-own factory root is missing_root;
  absent-channel unavailable and eligible empty-root behavior remain distinct.
- Step 15: UL-I positives retain the original whole-operator/member pair,
  consuming declaration and formula visit, source-arena selection and exact
  original-source interval locus. Each UL-I refusal has its specified owner,
  code/cause and pointer. UL-I-W01 preserves original caller accounting and
  retry semantics at exact and one-short work/storage boundaries. Schema
  qualification alone does not establish these producer/strict-reader results.
