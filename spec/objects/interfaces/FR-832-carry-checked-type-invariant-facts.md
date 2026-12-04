---
id: FR-832
title: "Carry checked type-invariant facts"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-322
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-208
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-207
    type: references
  - target: ix://agent-ix/filament-contract-ir/FR-358
    type: references
  - target: ix://agent-ix/filament-specification/US-002
    type: satisfies
---
# FR-832: Carry checked type-invariant facts

## Description

When a producer publishes the checked type invariants of its selected model
documents, the producer SHALL carry their checked Boolean bodies, receiver
bindings and effective-type applicability in the checked package. A consumer
holding that package and its selected documents needs no compiler source graph
or parser to execute those bodies. The type-level clause keeps its model
declaration identity; it does not become a named unit clause or a requirement
item.

The selected documents already carry the type-level clauses and their roles
under [FR-208](../foundation/FR-208-filament-meaning-vocabulary.md). Their
authored text is not an executable body. The existing
[FR-341](./FR-341-checked-package-state-clause-body.md) state-clause form binds
an object reference, not a record or event value, and is not a replacement for
this table.

## Behavior

### Carrier and availability

`type_invariant_forms` is an optional top-level member of
[FR-322](./FR-322-checked-package-artifact.md)'s checked package. When present,
it is an array, never `null`. Each row is a closed object with these members:

| Member | Value |
| --- | --- |
| `owner` | Full `NodeRef` of the model declaration that declares the clause. |
| `clause` | The clause's exact nonempty model IR node identity in the owner's selected document. |
| `body` | Full `NodeRef` of the checked Boolean body root. |
| `self_parameter` | Full `NodeRef` of the body's `value`/`parameter` binding for `self` at level 0. |
| `applies_to` | Nonempty array of distinct full `NodeRef`s of the model types for which this clause is an effective invariant, in node-id order. |

Rows are ordered by selected-document identity, then clause identity, both
bytewise ascending. One clause has one row. A body's ordinary lexical bindings
and source correspondence retain FR-322's existing term and source-map rules.
This table introduces no term, operation, node form or package version.
The table is outside every structural node identity preimage; the referenced
bodies keep their ordinary identities. A package carrying the table differs
in bytes from one without it.

When the member is absent, the reader SHALL expose these facts as unavailable.
When the member is present and empty, the reader SHALL accept it only if none
of the selected model documents has an effective type invariant. A consumer
SHALL NOT interpret unavailable facts as an empty invariant set or classify
and parse clause text to manufacture missing executable facts. Existing
consumers retain their typed unavailable-capability result until they have
the required admitted facts; absence grants no migration of a runnable source
entry to that result.

### Producer responsibility

When publishing the member, the producer SHALL record every checked invariant
of the selected model documents, including effective inherited invariants,
without recording a guard, operation precondition or postcondition, or a
clause in another language. The role and inheritance rules are FR-208's.

The producer SHALL retain the original owning clause, its checked body and
receiver type. A record-value or event invariant binds `self` to the value of
its declaring type; an object, process or state-machine invariant binds its
original reference receiver. Applicability includes each effective subtype
without changing the original clause or rechecking its body as the subtype.

The producer SHALL retain the body's genuine diagnostic correspondence.
Its clause location is the original `TypeDefinition.clauses[k]` in the
selected document. No fabricated source unit or source span supplies that
location. Publishing the table grants no new event-valued observation,
object-read permission, execution point or invocation context.

### Reader joins

Strict wire validation checks the closed carrier shape first. FR-322's
ordinary selected-document, graph, type, owner, source-map and operation
checks precede this table. Its semantic joins run after `checked_term_data`
and before FR-831's final correlation carrier, in row order, and then check
complete coverage. The reader
SHALL report the first failing check in this order:

1. `owner` names a model declaration of kind record value type, event type,
   object type, process or state machine in this package. Its selected model
   document and model owner are already admitted by FR-322.
2. `clause` names an invariant declared by that owner under FR-208, not a
   guard, contract or unevaluated clause. Row ordering and uniqueness hold.
3. `self_parameter` names a `value`/`parameter` node at level 0 with the
   receiver type stated above. The body uses that binding under the ordinary
   lexical-scope rules.
4. `body` names an admitted expression with Boolean semantic type.
5. `applies_to` names exactly the admitted model declarations to which this
   invariant applies under FR-208, once each in node-id order.
6. The rows cover every effective invariant of every selected model
   document, and no other clause.

A missing referenced graph node or model clause refuses
`missing_declaration`/`missing-name` at its table member. A wrong owner kind,
clause role, receiver or applicability refuses
`invalid_model_binding`/`malformed-declaration` at that member; a non-Boolean
body refuses `ill_typed`/`operator-ineligible` at `body`. Duplicate or
out-of-order rows and incomplete coverage refuse `invalid_semantic_graph`
with no cause, at the later row for ordering and at the table for coverage.
These are reader failures with their RFC 6901 pointers, not an admitted
partial table. Prior-stage defects keep their existing precedence.

The reader verifies declared correspondence, types, role and coverage; it
does not parse the model clause's text or prove that the chosen producer
compiled the text correctly. That compilation is producer conformance, as
for the package's other executable bodies.

### Funded access and execution

When joining or projecting the table, the reader SHALL use the caller's
existing cumulative reader and native-join allowances and cancellation.
The native allowance is the strict read's one
[FR-358](ix://agent-ix/filament-contract-ir/FR-358) `NativeJoinBudget`, not a
new limit field or a counter defined by FR-322. Each visited row, selected
model declaration, inheritance edge, compared identity byte, retained
reference and body-projection step is charged through that budget before
the work or retention. The table
grants no new allowance, normalization pass or unmetered coverage scan.
An unpaid operation returns the existing typed incomplete result at that
operation with its admitted prefix and no partial admitted table.

After admission, the typed read SHALL lend the original clause, receiver,
body and applicability facts from their admitted owners. It does not
reconstruct checked-source typestate, copy a second expression graph, or
take a source-graph argument. Evaluation retains the caller's semantic meter,
object environment and cancellation. It selects values and orders results
by [FR-207](../foundation/FR-207-runtime-value-path.md)'s runtime value path,
then clause identity; it evaluates no invariant for a value outside its
applicability and no guard or contract through this entry.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-832-AC-1 | The public V2 wire schema accepts a package with the member absent, with an empty array and with a structurally valid row. It rejects null, a non-array member, each missing or extra row member, an empty clause identity, an empty or duplicate applicability list and malformed full node references. Schema admission alone makes no semantic coverage claim. | Test |
| FR-832-AC-2 | A selected model with Money/NonNegative, subtype TaxedMoney and a Boolean body retains one row with the original Money clause and receiver, applicable to Money and TaxedMoney. A separate Guard, operation Contract and non-filament clause are absent. A model without invariants admits a present empty table; omitting the member yields unavailable facts, observably distinct from that empty table. | Test |
| FR-832-AC-3 | The strict reader refuses a dangling body or owner reference, a clause of another owner, a Guard row, a non-Boolean body, a reference receiver for a record invariant, omitted or additional applicable types, duplicate or reversed rows and an omitted effective invariant at the specified member or coverage pointer. A preceding ordinary package defect still wins, and no case exposes a partial table. | Test |
| FR-832-AC-4 | With compiler source graph and source files unavailable, admitted Money and TaxedMoney values at two different nested runtime paths evaluate their effective invariants once per path and clause, with the original clause identity and diagnostic locus. The original caller work U succeeds, U minus one denies the same first unpaid charge with the same admitted prefix, and cancellation propagates without a fresh grant. Nonselected state-machine contexts and unavailable event observation forms gain no permission. | Test |
| FR-832-AC-5 | Joining and projecting a nonempty table succeeds at its measured exact cumulative reader/native allowance and returns the existing incomplete result one unit below it, without exposing partial facts. A second access advances the same retained owner allowance. The public typed read lends the admitted body and identities without constructing checked-source typestate or a second graph. | Test |

## Dependencies

- [FR-322](./FR-322-checked-package-artifact.md): package, model, term,
  source-map and admission authorities.
- [FR-208](../foundation/FR-208-filament-meaning-vocabulary.md): invariant
  roles, original declarations and effective inheritance.
- [FR-207](../foundation/FR-207-runtime-value-path.md): runtime value loci.

## Status

Provider contract. The carrier's schema qualification is separate from strict
reader joins, producer emission and evaluator qualification; publishing this
requirement alone delivers none of those implementation claims.
