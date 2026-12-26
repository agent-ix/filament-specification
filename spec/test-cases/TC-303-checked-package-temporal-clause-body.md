---
id: TC-303
title: "Checked-package temporal clause body and operation identities"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-370
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-322
    type: verifies
---

# TC-303: Checked-package temporal clause body and operation identities

## Description

Schema and reader vectors for the `temporal`/`temporal_clause` node body and
the `filament.op.temporal.*` operation identities.

## Test Procedure

Encode as V2 packages:

1. TC-293's step 1 clause (infinite-trace, `fair weak each`) and the TC-290
   bounded claim (event-position false-extension, `on origin`).
2. A formula using each of the eight interval-capable operators with and
   without an interval, `holds`, `true`, `false`, `not`, `and`, `or`,
   `implies`, and `once[1,1]`.
3. Mutations: the clause's arguments reordered; the fairness argument missing;
   an unbounded `eventually` under the event-position profile; a fairness
   member under the event-position profile; an interval `{lower: "3", upper:
   "1"}`; a fairness member naming `attemptUpdat`; a `filament.op.temporal.always`
   application, a `filament.op.temporal.fair` application and a
   `filament.op.temporal.clause` application each at the body root of a
   `function` node; each of a `filament.op.temporal.always`,
   `filament.op.temporal.fair` and `filament.op.temporal.clause` application
   nested in a node body's arguments;
   a `holds` whose operand is an integer term.
4. Encode `fair Op` and `fair weak whole Op` versions of one clause.
5. Feed a package with a state-step defect and a temporal placement defect,
   and one with a temporal placement defect and a temporal clause defect.
6. Interval admission by profile: `null`, integer `[2,*]`, integer `[0,3]`
   and timed `[0,3]` under each of the five FR-250 profiles. Under
   `filament.temporal.timed/v1`, also check timed `[q,*]` and `(q,*)` for the
   lower-bounded operators in step 19, the same forms with `upper_end: closed`,
   and timed `[0,3]`, `[0,3)`, `(0,3]`, `(0,3)`, `[1/2,3]`, `(3,3]`, `[3,1]`
   and `[2/4,3]`. Check both lower-end variants of timed `[q,*]` under
   `filament.temporal.infinite-trace/v1`,
   `filament.temporal.event-position.false-extension/v1`,
   `filament.temporal.fixed-sample.false-extension/v1` and
   `filament.temporal.timestamped-event.finite-window/v1`; an interval-capable
   operator whose `member` is `null`.
7. Negative bounds: `{lower: "-1", upper: null}` and `{lower: "0", upper:
   "-1"}` under each profile, and a timed bound with numerator `"-1"`.
8. Profile check: the clause law naming `filament.temporal.timed/v1`; naming
   the package's own `protocol_profile` selection; naming
   `filament.temporal.unknown/v1`, which no lock selection names; each of the
   last two also with an `over` reference to a non-parameter node.
9. Fairness: a member naming an operation the declaring `object_type` node
   only inherits and that a subtype redefines; a name matching two effective
   operations; a declaring node keyed under an unselected domain package; a
   `declaration` naming a `systems_interface` model node and one naming a
   `value` node; a non-empty fairness argument under each profile.
10. Placement: a reference to a `temporal`/`formula` node from a state
    clause's condition; a reference to a `temporal`/`fairness` node from a
    formula argument; a diagnostic whose `details` reference each of a
    `temporal`/`formula`, `temporal`/`fairness`, `expression`/`case`,
    `composite_type`/`union` and `value`/`union_value` node; a diagnostic
    whose `details` term is an application of each of the
    `temporal_formula`, `temporal_fairness` and `case` operator classes; a
    `details` term that is a `temporal_formula` application with a nested
    `case` argument; a `details` aggregate of a `temporal_formula`
    application and then a `case` application.

11. A `filament.op.temporal.clause` body whose argument 1 is removed, one whose argument 1 is replaced by a `null` literal, and one whose argument 1 is replaced by the clause's clock text literal.
12. `temporal-fairness-target-vectors.json`: each positive fairness member and each closed-shape mutation.
13. The vector file's schema-valid reader cases for absent, foreign and wrong-kind parallel identities, an absent branch label, wrong-kind protocol-root, attempt and compensation targets, and same-package targets owned by a different protocol clause: root, attempt, parallel branch and compensation template.

14. `temporal-clause-name-vectors.json`: a clause renamed with the graph unchanged, and two structurally equal clauses declared under two names.
15. `temporal-aggregate-vectors.json`: one positive window aggregate argument per kind under event-position false-extension, a `duration` `quantile` under timestamped-event finite-window with its bounds in the clause's clock unit `ms` (`clock_unit`): the source-owned unit node `[ms]` that the clause's source unit `example` declares (FR-322 "Clause source unit", FR-778), with `s` and `m` likewise that unit's `[s]` and `[m]`, and `min_count 0` on `count` and `sum`; and the reader cases of FR-370-AC-18, each its `base` positive with one member replaced, added, removed or moved, or with only the profile changed.
16. FR-370-AC-19's arguments: the `sum`, `min`, `max` and `quantile` positives under event-position with the `value` term retyped by the `scalar_type`/`carried_quantity` node of `Quantity<m, Int[-5, 5]>` and the `threshold` a literal of `m`'s unit node; the `sum` positive with the `threshold` term retyped by that carried node and the `value` of `m`'s unit node; and the `sum` positive with `value` and `threshold` of the package unit node `ix://acme/rpc/unit/ms`.
17. FR-370-AC-20's clause: a package named `acme/orders` selecting `acme/rpc`, a timestamped-event `count` aggregate under a clock in `ix://acme/rpc/unit/ms` with both `duration` bounds typed by the `acme/rpc` package's own `ms` node; and the same clause with `upper` typed by the `acme/rpc` `s` node.
18. FR-370-AC-22: FSpec FR-640-AC-8's package as emitted; the same with `P95`'s `measure` `from` referencing `Avail`'s formula node; and with `Avail`'s `event` `formula` referencing a `temporal`/`fairness` node.
19. FR-370-AC-24: under `filament.temporal.timed/v1`, each of `eventually`, `always`, `until`, `release`, `once`, `historically`, `since` and `triggered` with timed lower-bounded intervals, using both a closed and an open lower end and `upper: null`, `upper_end: open`; an otherwise matching timed member with `upper_end: closed`; and both lower-end variants of the timed lower-bounded form under each excluded profile: infinite-trace and the three bounded profiles identified in step 6.

20. FR-370-AC-25: emit TC-238's exact capture-free `on origin` Record root
    `always holds(p)` with its selected event-position profile and the
    occurrence-bound event-position authority in `temporal_bindings`. Read
    that strict package with the existing `always` application and
    `{kind: "temporal_interval", interval: null}`. Independently change
    activation to `on each`, add a capture, move the bare operator below the
    root, replace it with bare `eventually`, or select a non-Record subject.
    Keep the exact shape for separate variants with a missing clock binding
    and a wrong-kind configured authority bound to that occurrence and role.
    With conforming bindings, exercise a fixed-sample bare profile mutation
    and separate legal infinite-trace and timed bare positives.

## Expected Results

1. Both are admitted: each body is a `filament.op.temporal.clause` application
   with one `temporal_profile` law, a `null` member and the arguments over,
   clock, activation, captures, fairness and formula; the formula argument and
   each fairness member reference their own `temporal`/`formula` and
   `temporal`/`fairness` nodes, and every body follows FR-322's body grammar
   (FR-370-AC-1).
2. Each operator carries its own identity; bounded operators carry
   `{lower, upper}` and unbounded ones `null`; `once[1,1]` is
   `filament.op.temporal.once` with `{lower: "1", upper: "1"}`; the V2 schema
   enumerate every identity, class, family and member kind used
   (FR-370-AC-2, FR-370-AC-6).
3. Reordered or missing arguments fail the schema (FR-370-AC-1); the unbounded
   operator and the fairness member under the bounded profile refuse
   `operation-member-mismatch`, the reversed interval `invalid-value`
   (FR-370-AC-3, FR-370-AC-4); the unknown operation refuses
   `missing_declaration`/`missing-name` (FR-370-AC-4); the three misplaced
   body-root applications refuse `ill_typed`/`operator-ineligible` at the
   node holding them and the three nested applications fail the schema and
   refuse `malformed_wire` at the nested application (FR-370-AC-5); the
   integer `holds` operand refuses `ill_typed`/`operator-ineligible` at the
   operation step (FR-370-AC-7).
4. The two encodings are byte-identical (FR-370-AC-4).
5. The state-step defect is reported first; then the placement defect before
   the clause defect (FR-370-AC-7).
6. `filament.temporal.infinite-trace/v1` admits `null`, integer `[2,*]` and
   integer `[0,3]`, and refuses both lower-end variants of the timed `[q,*]`
   form as `invalid_package`/`operation-member-mismatch` at the temporal
   operator application. `filament.temporal.timed/v1` admits `null`, timed
   `[0,3]` and timed `[2,*]` or `(q,*)` with `upper: null` and
   `upper_end: open`, and refuses integer `[0,3]` and integer `[2,*]` as
   `invalid_package`/`operation-member-mismatch` there. Each of the three
   bounded profiles admits only integer `[0,3]` in this general interval
   matrix, outside the exact event-position root in step 20, and refuses `null`, integer
   `[2,*]`, and both lower-end variants of the timed `[q,*]` form as
   `invalid_package`/`operation-member-mismatch` at the temporal operator
   application. A timed `[q,*]` or `(q,*)` with `upper_end: closed` refuses
   `invalid_package`/`invalid-value` at
   `/semantic_graph/nodes/{n}/body/operation/member/interval/upper`
   (FR-370-AC-3, AC-24). The timed
   form outside the timed profile and the `null` member refuse
   `invalid_package`/`operation-member-mismatch` at the temporal operator
   application. Under the timed profile the four end variants and
   `[1/2,3]` are distinct and admitted, `(3,3]` and `[3,1]` refuse
   `invalid-value` and `[2/4,3]` `invalid_semantic_graph` (FR-370-AC-8).
7. Each fails the published schema and refuses `invalid_package`/
   `invalid-value` at the bound under every profile (FR-370-AC-9).
8. The timed law is known; the protocol selection refuses
   `unknown_profile`/`wrong-selection-role` and the unknown label
   `unknown_profile`/`unsupported-selection` at
   `/semantic_graph/nodes/{n}/body/operation/laws/0/definition`, ahead of the
   `over` defect (FR-370-AC-10).
9. The inherited operation is admitted and resolves to the redefinition;
   the ambiguous name refuses `ambiguous_declaration`/`ambiguous-name`, the
   unselected owner `missing_declaration`/`missing-selection`, and both
   wrong declaring nodes `invalid_model_binding`/`malformed-declaration` at
   the target (FR-370-AC-11); the non-empty fairness argument is admitted
   under the timed and infinite-trace profiles and refuses
   `operation-member-mismatch` under the three bounded ones (FR-370-AC-4).
10. Both misplaced references refuse `ill_typed`/`operator-ineligible` at
    the referencing node; each `details` reference to a formula, fairness or
    `case` node refuses `ill_typed`/`operator-ineligible` at
    `/diagnostics/entries/{e}/details/{d}`, each `details` application at
    `/diagnostics/entries/{e}/details/{d}/operator`, the application with a
    nested `case` at `/diagnostics/entries/{e}/details/{d}/operator`, the
    aggregate at `/diagnostics/entries/{e}/details/{d}/members/0/operator`,
    and the union and union-value references are admitted (FR-370-AC-12).
11. All three fail the schema (FR-370-AC-13).
12. Every positive member satisfies the `OperationMember` schema, including each protocol target and the preserved hybrid-transition target; all missing/unknown discriminants, missing or extra identity fields and invalid structural node ids fail the schema (FR-322-AC-293, FR-370-AC-14).
13. Each reader case's target identity and target context are admitted by the schema. Expected refusals point exactly to `/target/node`, `/target/parallel` or `/target/branch` as applicable; wrong-kind root, attempt, parallel and compensation targets and same-package nodes in another protocol clause are refused with the FR-370-AC-15 code and cause.
14. The rename changes no node and no `node_id`; the two clauses are one node with two `claim` occurrences and two `temporal_clause_names` rows, one name each (FR-370-AC-16, FR-322-AC-343, FR-322-AC-344).
15. The catalog and the schema enumerate `filament.op.temporal.aggregate` with one `aggregate` operand; each argument satisfies the schema's application argument shape; each reader case differs from its `base` positive by exactly one member, or by its profile alone; every positive is admitted and every reader case refuses with its listed code, cause and pointer (FR-370-AC-17, FR-370-AC-18).
16. Each carried-value and carried-threshold argument refuses `ill_typed`/`type-mismatch` at the retyped member's value; the package-unit argument is admitted (FR-370-AC-19).
17. The clause whose bounds name the domain package's `ms` node is admitted, its clause node's `node_id.package` being `acme/orders`, and the package holds one node with path `["scalar_type", "unit", "ix://acme/rpc/unit/ms"]`; the clause with `upper` in `s` refuses `ill_typed`/`unit-mismatch` at `upper`'s value (FR-370-AC-20).
18. The emitted package is admitted by the temporal step; each of the two other packages refuses `ill_typed`/`operator-ineligible` at the claim node (FR-370-AC-22).
19. Every operator in the timed-profile open-ended set is admitted with both lower-end variants and `upper: null`, `upper_end: open`; the corresponding closed `upper_end` form refuses `invalid_package`/`invalid-value` at `/semantic_graph/nodes/{n}/body/operation/member/interval/upper`; both lower-end variants of the timed open-ended form refuse `invalid_package`/`operation-member-mismatch` at the temporal operator application under infinite-trace and each of the three bounded profiles listed in step 6 (FR-370-AC-24).
20. The strict package admits the exact event-position root and preserves
    its operator identity and null interval. With valid event-position
    bindings, each independent activation, capture, nesting, operator and
    subject mutation refuses at the applicable contextual package check.
    Missing and wrong-kind configured authority variants retain their
    existing typed binding refusals before contextual admission. The
    fixed-sample bare mutation refuses, and the independently well-bound
    infinite-trace and timed bare positives admit (FR-370-AC-25).
