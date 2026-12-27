---
id: FR-485
title: "Check an operation-contract item: clauses, frames, step relations and simulation"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/US-011
    type: implements
  - target: ix://agent-ix/filament-specification/FR-483
    type: references
  - target: ix://agent-ix/filament-specification/FR-272
    type: references
  - target: ix://agent-ix/filament-specification/FR-290
    type: references
  - target: ix://agent-ix/filament-specification/FR-353
    type: references
  - target: ix://agent-ix/filament-specification/FR-397
    type: references
  - target: ix://agent-ix/filament-specification/FR-468
    type: references
  - target: ix://agent-ix/filament-specification/FR-196
    type: references
  - target: ix://agent-ix/filament-specification/FR-377
    type: references
  - target: ix://agent-ix/filament-specification/FR-341
    type: references
  - target: ix://agent-ix/filament-specification/FR-342
    type: references
  - target: ix://agent-ix/filament-specification/FR-340
    type: references
  - target: ix://agent-ix/filament-specification/FR-331
    type: references
  - target: ix://agent-ix/filament-specification/FR-196
    type: references
  - target: ix://agent-ix/filament-specification/FR-375
    type: references
  - target: ix://agent-ix/filament-specification/FR-013
    type: references
  - target: ix://agent-ix/filament-specification/FR-322
    type: references
  - target: ix://agent-ix/filament-specification/FR-197
    type: references
  - target: ix://agent-ix/filament-specification/FR-181
    type: references
  - target: ix://agent-ix/filament-specification/FR-154
    type: references
  - target: ix://agent-ix/filament-specification/FR-153
    type: references
  - target: ix://agent-ix/filament-specification/FR-376
    type: references
---

# FR-485: Check an operation-contract item: clauses, frames, step relations and simulation

## Description

When an `operation-contract` item reaches a check arm, the arm SHALL decide the form's obligation, from the check input it derives from the claim form that [FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) assigns to the claim and from the pre-state premises, frame clauses and invariant clauses of the checked package, for every admitted pre-state and argument vector, settling it by [FR-483](FR-483-settle-backend-items-at-the-check-arm.md).

The [FR-483 linked Verus arm](FR-483-settle-backend-items-at-the-check-arm.md#linked-verus-check-arm)
uses the selected form, extent and bound replay below. For an independently selected clause projection [FR-350](FR-350-emit-verus-contracts.md) determines the representation and explicitly selected entry premises. An operation check retains the common premises.

The forms below describe `operation-contract` check items, not
`filament.checked-package/v2` requirement records. Under FR-825, a source
state-clause or operation-frame item has an `operation-contract`
`requirement_items` row and record node. A generated step-relation code claim
or model-refinement simulation item keeps the `operation-contract` kind
assigned by FR-290 but has no FR-825 row or `operation_contract` record node.
The `refinement` capability kind is reserved for refinement between protocol
subjects (FR-290); a model-refinement simulation item does not use that kind.

## Inputs

An `operation-contract` item settled `supported`; the checked package with its `state`/`state_clause`, `state`/`operation_anchor` and `state`/`frame` nodes ([FR-341](../../objects/interfaces/FR-341-checked-package-state-clause-body.md), [FR-342](../../objects/interfaces/FR-342-checked-package-operation-anchor-body.md), [FR-340](../../objects/interfaces/FR-340-checked-package-frame-location.md)); for a relation, the `claim`/`step_relation` node ([FR-397](../analysis/FR-397-check-step-relations-over-model-operations.md)); for a refinement, the refinement node with its step rows ([FR-375](../analysis/FR-375-declare-model-refinement.md)); and each operation's abstraction-relation binding where present ([FR-353](FR-353-declare-abstraction-relation.md)).

## Outputs

A check input, and the settlement FR-483 states, with a `contract-counterexample` for a violation.

## Behavior

### Forms

The claim's node and occurrence select exactly one form:

| Form | Claim node and occurrence | FR-290 row |
| --- | --- | --- |
| `invariant` | a `state`/`state_clause` node whose clause is `invariant`, occurrence role `claim` | Operation invariant |
| `clause` | a `state`/`state_clause` node whose clause is `precondition` or `postcondition`, occurrence role `claim` | Operation precondition or postcondition |
| `frame` | the operation's `state`/`operation_anchor` node, occurrence role `anchor`, whose `frame` node holds a `modifies`, `creates` or `deletes` set | Frame obligation |
| `step-relation` | a `claim`/`step_relation` node, occurrence role `claim`, whose every execution has an implementation binding | Code claim of a `relation` clause |
| `simulation` | a refinement node, occurrence role `generated`, ordinal 0 for the initial-state rule and ordinal `k + 1` for the step row at position `k` of its `steps` (FR-322-AC-88 to FR-322-AC-91, [FR-322](../../objects/interfaces/FR-322-checked-package-artifact.md)) | Per-step simulation obligation, or implication between two operation contracts |

The `step-relation` item is the item whose kind is `operation-contract` on the claim node whose model claim is `temporal-satisfaction`; their obligation identities differ by kind ([FR-397](../analysis/FR-397-check-step-relations-over-model-operations.md)). Any other node or occurrence settles `declined` `invalid-input` (FR-483).

### Common premises

Every form but `simulation` ranges over *pre-states of the declared types*, not over reachable states. The *pre-state premises* of an operation `o` of context `C` at pre-state `s` and argument vector `a` are, in this order:

1. `s` is a state of the declared types of `C`'s model, including every field's declared bounds;
2. `a` is in the parameter domains of `o`;
3. every invariant clause of `C` holds at `s`, so the invariant a `preservation` obligation checks is among them;
4. every effective precondition of `o` holds at `(s, a)`.

The *frame premise* on a post-state `s'` is that `(s, s')` lies within `o`'s frame: every location outside the `modifies`, `creates` and `deletes` sets of the frame node is equal in `s` and `s'`, and no instance outside `creates` appears nor any inside `deletes` remains ([FR-013](../foundation/FR-013-validate-operation-frames.md)). The *post premise* is that the effective postcondition holds over `(s, s', a, r)` for the result `r`.

An empty premise set is not a failure of a clause: a check whose pre-state premises no `(s, a)` satisfies makes zero checks and FR-483 settles it `inconclusive` `kani_vacuous_proof`.

### The oracle

Each form states what relates `s` to `s'` and `r`. When the operation has an implementation binding ([FR-353](FR-353-declare-abstraction-relation.md)), the *oracle* is the bound implementation: the arm runs it once from the pre-state, every outcome of a nondeterministic implementation is covered, and the calls of one item share no state. The FR-353 abstraction relation is a premise of the item and is read as authored, never inferred or repaired: implementation pre-states range over the states whose abstraction image is a state of the declared types, the pre-state premises are evaluated on the image, and a counterexample carries the images, not the implementation states. An operation, object or population the item reads with no binding makes the arm settle `declined` `incomplete-input` with the FR-353 diagnostic `missing_declaration`/`missing-name`, naming the unbound element and its owning model, and the refusal is scoped to the item.

When the operation has no implementation binding, the oracle is its *contract relation*: `(s, s', a, r)` is a behaviour when the frame premise and the post premise hold.

### Invariant

The item's goal is that the invariant clause holds in every initial state and is preserved by every operation of its context. The arm checks two obligations and the item holds only when both do:

- *initial-state*: the clause holds in every initial state of the context's model;
- *preservation*: for every operation `o` of `C` in declaration order, every `(s, a, s', r)` that satisfies the pre-state premises, the frame premise and the post premise satisfies the clause at `s'`.

One item carries both obligations; a violation names the failing one in its counterexample's `obligation`, `initial-state` or `preservation`, and for `preservation` names the operation. A request item is identified by its claim and kind ([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md) request identity) and an invariant clause's occurrence names no operation, so a second item on the clause would repeat the first's identity: an invariant clause is one item and a model refinement's *hypothesis item* ([FR-468](../analysis/FR-468-certify-per-step-refinement-obligations.md)) is that item. An invariant clause that is violated by an unreachable pre-state is still violated: the obligation ranges over declared types.

### Clause

For a `postcondition` or `precondition` clause the arm reads the oracle as follows.

- With an implementation binding, the goal of a `postcondition` is that the post premise holds over every outcome of the implementation run from every `(s, a)` that satisfies the pre-state premises, with the frame premise ignored (it is the `frame` form's goal). The goal of a `precondition` is that the precondition is defined at every `(s, a)` satisfying premises 1 to 3.
- Without an implementation binding, the goal of either is that the clause is *defined*: every subexpression of the condition evaluates to a value at every state and argument vector that satisfies the premises, and for a `postcondition` at every `(s, s', a, r)` that also satisfies the frame premise. An undefined subexpression is a violation, `refuted` with `undefined-evaluation{where, cause}`, `where.locus` that subexpression.

A `postcondition` with an implementation binding whose value the arm cannot run settles `unsupported` with reason `no-implementation-engine`.

### Frame

The goal of a `frame` item is that, from every `(s, a)` that satisfies the pre-state premises, every outcome of the implementation leaves every location outside the frame equal. A frame item with no implementation binding for its operation has no contract-level reading, because the contract relation assumes the frame; the arm settles it `unsupported` with reason `no-contract-level-reading`, and its diagnostic is exactly the FR-272 cause `{"code": "unsupported_projection", "cause": "unsupported-requested-capability", "detail": {"kind": "operation-contract", "form": "frame", "reason": "no-contract-level-reading"}}`. This is the one statement of that diagnostic; FR-190's model-based test record carries it for a `frame` clause with no binding. A provider with no implementation engine settles a bound frame item `unsupported` with reason `no-implementation-engine`.

### Step relation

The check input of a `step-relation` item is the node's body ([FR-397](../analysis/FR-397-check-step-relations-over-model-operations.md) "Code claim"): the executions in order, the lowered relation body, each model's declared invariants, and each operation's effective precondition, frame, postcondition and binding. The variables are, per execution in binding order, a pre-state, an argument vector, a result and a post-state. The premises are, for each execution, the pre-state premises of its operation on its own `s_i` with its own invariants, and each execution runs its bound implementation once from its own `s_i`; the goal is that the relation body holds on the executions' results and post-states. The item states nothing about whether the invariants hold: a premise no state satisfies is vacuity. The relation is a hyperproperty over several executions and is not an induction over reachable states.

### Simulation

The `simulation` item's check input is the refinement's record ([FR-468](../analysis/FR-468-certify-per-step-refinement-obligations.md) "The queries"). For the initial-state rule (ordinal 0), the goal is that `map(c0)` is an abstract initial state for every concrete initial state `c0` satisfying the concrete invariants. For the step row at position `k` (ordinal `k + 1`), the variables are `(s, s')` of the declared types and the row's receiver, arguments and `_` arguments; the premises are the concrete invariants at `s`, the concrete operation's effective precondition at `s`, the frame premise and the post premise over `(s, s')`; and the goal is the row's simulation rule over `(map(s), map(s'))`. A row, receiver or argument that is undefined or undetermined at `s` or `s'` is a violation. The item reads no implementation binding.

A `simulation` item that nonetheless reaches the arm over a refinement declaring a hidden field, a history field or an `any` row has no per-step reading. Such a refinement has no per-step query and is never routed to the per-step engine ([FR-468](../analysis/FR-468-certify-per-step-refinement-obligations.md) FR-468-AC-1, [FR-377](../analysis/FR-377-decide-model-refinement.md) FR-377-AC-7), so this is the defensive path, and it holds for the initial-state rule and for every step row. The arm SHALL derive the condition from the refinement node the claim names and settle the item `unsupported` with reason `no-contract-level-reading`, the reason "Frame" gives to a form with no reading at this level (the diagnostic's `form` tells the two apart), and SHALL run no check and record no counterexample. The explicit-state engine, not this arm, decides such a refinement ([FR-377](../analysis/FR-377-decide-model-refinement.md) "Engines").

The arm reports a violation of a `simulation` item as `refuted` with a counterexample, as for every item. That result is the item's result only; the verdict of the refinement's safety half, which never settles `refuted` for a step violation, is FR-468's and FR-379's to compute from the item results. The arm SHALL NOT report a simulation violation as `inconclusive`.

The other implication between two operation contracts ([FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md), relation-family refinement gate) uses the form `simulation` only when its claim node is a refinement node. An implication whose claim node is another node is not a form and settles `declined` `invalid-input`.

### Counterexample

A `violation` records one `contract-counterexample`, `{type, obligation, violated, bound, executions}`:

- `obligation` is `initial-state`, `preservation`, `definedness`, `postcondition`, `frame`, `relation`, `simulation-initial` or `simulation-step`;
- `violated` is the `{node, occurrence}` locus of the clause, relation body or rule that is false or undefined;
- `bound` is `true` when the item's oracle is a bound implementation and `false` when it is the contract relation;
- `executions` holds one entry per execution, in binding order (one entry for every form but `step-relation`), each `{operation, context_object, pre_state, arguments, result, post_state}` and, when `bound` is `true`, also `concrete`, and, for `simulation-step`, also `abstract_arguments`: `operation` the anchor node or `null` for an initial-state violation; `context_object` the FR-181 `reference` of the *context object* in the maps of `pre_state` (see "State record") or `null`; `pre_state` and `post_state` the *state record* below of the model state the item reads, and for a bound item of the *abstraction images* of the concrete states; `arguments` one `{parameter, value}` per operation parameter in declaration order, where `parameter` is the RFC 8785 text of its declaration key `{"package": <owner package identity>, "node": <parameter declaration identity>}` (FR-154), not an FR-322 `NodeId`; `abstract_arguments` one `{parameter, value}` per parameter of the abstract operation the step row applies, in that operation's declaration order, `parameter` in the same form and `value` the value the row's argument expressions, a `_` argument included, take at the concrete pre-state (it is recorded, never quantified over, and no other obligation carries it); `result` the typed value or `null`; `post_state` `null` when the violated obligation reads none; `concrete` `{receiver, pre_state, arguments, result, post_state}` with `arguments` in the same form, `receiver` the typed value of the *implementation state representation* of the receiver the bound implementation was run on (`null` exactly when the execution has no receiver: no operation, or an operation with none), and the typed values of the *implementation state representations* ([FR-353](FR-353-declare-abstraction-relation.md)) the bound implementation was run on and produced.

A bound item records both the images and the concrete values: the images are what the premises and the obligation read, and the concrete values are what a replay re-executes. A violation that lives only in a concrete location the abstraction does not expose, such as a `frame` write outside `modifies`, is visible in `concrete` alone.

For FR-196's selected-state-constraint `definedness` refutation, `result` and
`post_state` are `null` in both records because failure precedes invocation;
the bound `concrete` values are the inputs to that unmade call. On replay,
map the recorded concrete pre-state to its model image, check the ordinary
pre-state premises, and evaluate the selected constraint for every context
object. Replay reproduces only when evaluation reaches the same
`undefined-evaluation.where.locus` and cause. It does not invoke the operation
or require the bound implementation to run; for a bound item it still checks
the recorded concrete-to-model image. A candidate that reaches the call, has a
defined selected constraint or fails an earlier premise does not reproduce.

### State record

A non-null `pre_state` or `post_state` is an [FR-181](../runtime/FR-181-simulate-finite-executions.md) `record` value, `{"type":"record","name":<name>,"fields":[{"name":<name>,"value":<value>}, ...]}`. It carries the whole state the item reads: the fields of one *context object* and, after them, *the members*: every population the item reads, and one extent for every relationship of the models those populations belong to.

**The context** is one object type per execution:

| Form and ordinal | The context |
| --- | --- |
| `invariant`, `clause` | the clause's context type `C` |
| `frame` | the context of the operation anchor |
| `step-relation` | for each execution, the context of that execution's operation |
| `simulation`, ordinal `k + 1` | the type that declares the concrete operation step row `k` names |
| `simulation`, ordinal 0 | the canonical member type ([FR-153](../type-model/FR-153-query-closed-model-environments.md)) of the first population, in population declaration order, of the concrete model; when the concrete model declares no population, its root object type, named by its declaration-key text |

The **context model** is the model that declares the context: a selected domain package or the unit's source-declared model, and for a `simulation` item the concrete model. **Population declaration order** is, for a source-declared model, the order of its `population` members in the unit's source and, for a domain package, the *ascending declaration key* of its populations, compared by package and then node, each as UTF-8 bytes; the order of the entries of the selected document's `populations` list is not used. A **population name** is the one-segment name `p` of a source-declared population and the segment `P` of a domain-package population `M::P`.

**The context object** of an execution is:

1. for an execution that applies an operation to a receiver, the receiver. This holds for a `preservation` violation too, when the object at which the invariant fails is another one;
2. for an `initial-state` violation, an object at which the invariant clause is false or undefined, the one at which the arm found the violation.

A pre-call `definedness` execution for a selected precondition or state constraint uses the selected operation's receiver as its context object when there is a receiver in a population. This rule applies to both no-link and bound witnesses. Replay binds `self` to the recorded receiver and checks that its population entry agrees with the first part of `pre_state.fields`. Every other execution (an operation with no receiver, `simulation-initial`, or a violation that applies no operation) has no context object: its `context_object` is `null` and the first part of its `fields` is empty. A context model that declares no population has one root object, which no population holds and no reference names: `context_object` is `null` in every execution of the item, the first part of `fields` is that root's fields in every state, including `simulation-initial`, and `self` is the root.

The record's members are:

- `name`: the RFC 8785 text of the context's declaration key `{"package": <owner package identity>, "node": <context declaration identity>}` (FR-154), the spelling `parameter` uses. It is neither a qualified name nor a `NodeId`, and it names the context even when the context object's most-specific type is a subtype of it, and when there is no context object.
- `fields`, first part: one entry per field of the context object, as FR-181 writes that object's record (declaration order, `null` for an absent `?` field). The part is empty when there is no context object, and in a `post_state` when the operation deleted the context object.
- `fields`, the members, in this order, `T` entries in all:
  1. exactly one entry per population declared by the *context model*, in population declaration order, whose `name` is the population name;
  2. exactly one entry per population of every *other model* the item reads (a population its clauses, bound frames or step relation range over by a quantifier, `allInstances` or `reaches`), the models in ascending declaration key (package, node, UTF-8 bytes) and each model's populations in its population declaration order, whose `name` is `M::P`, `M` the model's name and `P` the population name;
  3. exactly one entry per relationship of the models of 1 and 2, the models in the same order and each model's relationships in ascending declaration key, whose `name` is the RFC 8785 text of the relationship's declaration key.

  The value of a population member is an FR-181 `map`. The map has one entry per object the population holds in that state: `key` the object's FR-181 `reference` and `value` that object's record, an FR-181 `record` named by the RFC 8785 text of the declaration key of the object's most-specific type (the text of its key's `object_type.original`), with one entry per field of the object in declared order. A population that holds no object in the state is written with `"entries":[]` and is never left out. The map's key set is the population's value ([FR-376](../analysis/FR-376-evaluate-population-valued-mapping-expressions.md)), and its entries are ordered as FR-181 orders map entries, by the RFC 8785 bytes of the key. The value of a relationship member is an FR-181 `set` of *link records*, one per link the relationship holds in that state: an FR-181 `record` named by the RFC 8785 text of the relationship's declaration key, with the fields `source` and `target`, each the `reference` of an object of a population of the state, and, for an end the relationship declares ordered, the integer field `source_position` or `target_position`. A relationship that holds no link is written with `"elements":[]` and is never left out.

A population name that equals a field name of the context object is written unchanged, and no item is refused or renamed for it: `fields` then holds two entries of that name, and a field and a population member may repeat a name. The two parts are told apart by position, never by name: the reader derives `T`, the number of members, from the item and the checked package, the last `T` entries are the members in the order above, and every entry before them is a field of the context object. In a context model with no population there is no map to hold the root: the first part is the root's fields.

The state record names the item's populations of every model it reads. An arm that cannot carry the populations of a second model the item reads SHALL NOT drop them: it settles the item `unsupported` with exactly one FR-272 cause `{"code": "unsupported_projection", "cause": "unsupported-requested-capability", "detail": {"kind": "operation-contract", "form": <the item's form>, "reason": "cross-model-state", "models": [<the context model's name>, <each other model's name>, …]}}`, written once for the item however many other models it reads (the one cause of an `unsupported` result, [FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md)), and records no counterexample. `models` names the context model first and then every other model the item reads, in ascending declaration key as in 2 above; for an item that reads one other model it is `[<the context model's name>, <the other model's name>]`.

For a bound item every field, population and extent value of the record is an abstraction image.

### Replay

This requirement owns the replay of a `contract-counterexample`; [FR-197](FR-197-replay-backend-counterexamples.md) owns only the replay of `assignments`. For linked Kani user-code replay, the backend supplies inputs. When the obligation requires a call, the native runner SHALL execute the bound operation once on those inputs and Driver SHALL record the observed return and post-state in `concrete`. FSL SHALL check the abstraction images, premises and selected goal against that observation, without a second invocation. The witness contract requires no predicted result. A backend failure alone cannot establish `refuted`. A goal that holds or disagreed image follows `replay-parity`; a declined or nonreturning replay follows FR-331. Linked Verus continues to supply Driver's owner replay for FSL confirmation. Linked model counterexamples use the FSL replay facade. For plugin and FSL-internal SMT routes, the arm SHALL replay a candidate counterexample before it reports `refuted` (FR-483), and a reader replays a received one the same way, with no reachability prefix:

The linked Kani proof and native replay SHALL use one retained capture of the
user source, with the same admitted source identity and exact captured bytes.
A later edit to the user's source path cannot change the source of replay.
If the retained identity or bytes cannot be established, replay SHALL refuse
without invoking the changed implementation or publishing a counterexample.

For a linked Kani precondition witness, use `obligation: definedness` and the
selected precondition as `violated`. Name the exact selected operation
anchor and record an admitted model pre-state and full argument vector, using
FR-196's proved completion where draws were omitted. With no Rust link the
witness has `bound: false` and omits `concrete`. If the proof uses a bound
input layout, the witness has `bound: true` and also records the concrete
inputs and their checked mapping. The model and any concrete record each
have null `result` and `post_state`. The reader uses the admitted claim and
its input binding to select the form and SHALL reject concrete inputs on the
no-link form and a non-null result or post-state on either form.

FSL SHALL check the concrete-to-model input mapping when present and
premises 1 through 3, then evaluate the selected precondition without
invoking the operation. Only reproduced undefinedness establishes a
refutation, with its actual innermost locus and reason. A defined Boolean,
including false, does not reproduce. A reached evaluator stop follows
FR-331 and carries no counterexample. Bound selected-constraint definedness
uses the concrete-input form under its own premises. Ordinary unbound
postcondition definedness still records the post-state it reads.

Replay evaluates from the state records. The state it reads, for `pre_state` and for `post_state`, is the one the members hold: each population holds exactly the objects of its map, each with the fields of its record, and each relationship holds exactly the links of its extent, so every quantifier, `allInstances`, `lookup`, navigation of a relationship and population-valued expression reads the maps' keys and records and the extents' links. An invariant premise, and the obligation of `preservation`, is evaluated at every object of those populations that conforms to the invariant's context, so a `preservation` violation reproduces at an object other than the receiver. For FR-196's pre-call selected-constraint `definedness`, bind `context_object` and the first state-record part to the operation receiver by the context-object rules above, check the ordinary pre-state premises, then evaluate the selected constraint at every context object (or at the root when there is no population). Replay reproduces only when an in-context object yields the same undefined locus and cause. The operation is not invoked, and this branch does not require an implementation engine; for a bound item the recorded concrete pre-state must still map to the recorded model image under FR-353.

The reader is strict. A record is read as a state record only when `pre_state` and, if present, `post_state` each satisfy all of: the name is the context's declaration-key text; there are at least `T` entries after the object fields, and the last `T` are the members, in order, each of the right name; a population member is a `map` and a relationship member a `set` of link records of its name; every map key is a `reference`, the keys are distinct and ordered by their RFC 8785 bytes; every object record is named by the declaration-key text of its key's `object_type.original` and has the fields of that type in declared order, the type being one the reader knows from the checked package, of the declared type of its population or a subtype it covers (a subtype object is written as its own most-specific type); no population holds more objects than its authored maximum; and every `source` and `target` of a link is a key of a population of the state, of the context model or of another model the state carries. A counterexample with a state that does not satisfy them does not reproduce.

The record names the context object by `context_object`. Replay binds `self`, where the execution has a receiver, to the entry of the context model's populations in `pre_state` whose key is `context_object`, and evaluates an `initial-state` obligation at that entry. That entry's record SHALL have fields equal to the first part of `pre_state`'s `fields` and, when `post_state` is not `null`, `post_state` SHALL either hold that key with a record whose fields equal the first part of `post_state`'s `fields`, or not hold it while that first part is empty. A counterexample whose execution has a receiver, or whose obligation is `initial-state`, and whose `context_object` is `null` or names no such entry does not reproduce; one whose `context_object` is `null` and whose first part is not empty does not reproduce. These two rules apply to a context model with a population. In a context model with no population the root object is `self`: `context_object` SHALL be `null`, the first part is the root's fields in `pre_state` and in `post_state`, an operation's receiver and an `initial-state` obligation bind to the root, and a non-null `context_object` does not reproduce. An `initial-state` obligation is evaluated at the context object only (for an invariant that navigates a relationship, over the links whose `source` is that object), so a candidate that names an object where the clause holds does not reproduce; a `preservation` obligation is evaluated at every conforming object, and `simulation-initial` at every object of the population. The violation reproduces when the premises hold and the obligation fails at the bound object. For `initial-state` and `simulation-initial` it is also a premise that the recorded state is an initial state of the context model. For a `simulation-step` execution the abstract operation's arguments are the recorded `abstract_arguments`: a replay that finds them missing, or not the values the row's argument expressions take where those are determined, does not reproduce, and an `_` argument is never quantified over.

- *Unbound* (`bound` `false`): evaluate the pre-state premises, the frame premise where the form uses it, the post premise and the violated obligation on the recorded values with the native evaluator. The replay reproduces the violation when the premises hold and the obligation is false or undefined with the recorded cause.
- *Bound* (`bound` `true`): for each invoked execution, re-execute the bound implementation from the recorded `concrete.pre_state` and `concrete.arguments`; the replay requires the recorded `concrete.result` and `concrete.post_state` to be one of the implementation's outcomes, so every outcome of a nondeterministic implementation is admitted and none is invented; map every concrete state through the FR-353 abstraction relation and require the result to equal the recorded images; then evaluate the premises and obligation on the images, except that the `frame` obligation compares the concrete locations outside the frame. The FR-196 pre-call definedness case above is not an invoked execution and does not enter this branch. A recorded outcome the implementation does not produce, or an image that differs, does not reproduce the violation.

The abstraction relation of [FR-353](FR-353-declare-abstraction-relation.md) binds each model object, population and operation frame to exactly one implementation representation. Replay reads it in the abstraction direction, from the implementation to the model: the *image* of a concrete state is the model value the binding of each model field reads out of the concrete state, and the relation is never inverted to build a concrete state from an image. For the `frame` obligation, a model location is a field or relationship a [FR-340](../../objects/interfaces/FR-340-checked-package-frame-location.md) `modifies` entry names; its concrete locations are those its FR-353 binding reads. A concrete location is inside the frame when it is a concrete location of a `modifies` entry (with the entry's scope), or belongs to an object the operation `creates` or `deletes`; every other concrete location of the bound state representation, including a location no model field binds, SHALL be equal in the recorded `concrete.pre_state` and `concrete.post_state`, and the first location that differs reproduces the violation.

A counterexample that does not reproduce settles the item `inconclusive` with cause `replay-parity` (FR-483) and is recorded nowhere. A reader that holds no implementation engine cannot re-execute an invoked bound implementation, so it cannot replay an invoked `contract-counterexample` whose `bound` is `true`: it SHALL settle the item `inconclusive` with the existing cause `replay-refused` ([FR-331](../../objects/interfaces/FR-331-backend-provider-envelope.md) core-only causes), SHALL record no counterexample, and SHALL NOT report `refuted`. FR-196's pre-call selected-constraint definedness exception above is still replayed without invoking the implementation. A reader that holds the engine, and any reader of an unbound counterexample, replays as above. For linked Kani and Verus user-code items, Driver's owner route performs implementation replay; FSL consumes only the settled result and evaluates the bound rule on returned images.

### Extent

An `operation-contract` item's roots are the receiver (`self`), result and parameter types of its operation; the context population that covers the receiver's type; each population the operation's clauses range over by a quantifier, `allInstances` or `reaches`; and, for `simulation`, the roots [FR-468](../analysis/FR-468-certify-per-step-refinement-obligations.md) "Claim extent" lists. A root with no finite maximum is an unbounded domain of its kind, and an item with no unbounded root is `bounded`.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-485-AC-1 | The claim node and occurrence select one of five forms; a node outside them, and an implication whose claim is not a refinement node, settle `declined` `invalid-input`. | Test (TC-974) |
| FR-485-AC-2 | An invariant `self.l <= self.h` is one item holding `initial-state` and `preservation` for every operation of its context; an operation `step` that can set `l` above `h` from a pre-state satisfying the invariant refutes it with `obligation` `preservation` naming `step`, and an initial state with `l > h` refutes it with `initial-state`. | Provider test (TC-974) |
| FR-485-AC-3 | The preservation obligation ranges over declared types: a violating pre-state that no run reaches still refutes the invariant item. | Provider test (TC-974) |
| FR-485-AC-4 | A postcondition without an implementation binding is checked for definedness at every state satisfying the pre-state and frame premises; `self.h / self.d >= 0` with `d` possibly zero is `refuted` with `undefined-evaluation` and `obligation` `definedness`. | Provider test (TC-974) |
| FR-485-AC-5 | A bound postcondition is checked over every implementation outcome; an implementation that leaves a field unchanged that the postcondition requires incremented is `refuted` with `obligation` `postcondition` and abstraction images in the counterexample; a provider with no implementation engine settles it `unsupported` `no-implementation-engine`. | Provider test (TC-974) |
| FR-485-AC-6 | A frame item with no implementation binding settles `unsupported` `no-contract-level-reading`; a bound frame item whose implementation writes outside `modifies` is `refuted` with `obligation` `frame`. | Provider test (TC-974) |
| FR-485-AC-7 | An operation, object or population an implementation-bound item reads with no abstraction binding settles `declined` `incomplete-input` with `missing_declaration`/`missing-name` naming the element, and a sibling item with its bindings is unaffected. | Test (TC-974) |
| FR-485-AC-8 | A step relation whose every execution is bound is one `operation-contract` item distinct from its `temporal-satisfaction` item; a determinism relation over a nondeterministic implementation is `refuted` with a two-execution `relation` counterexample whose pre-states satisfy the invariants and carry no reachability prefix; a relation whose invariants no state satisfies is `inconclusive` `kani_vacuous_proof`. | Provider test (TC-974) |
| FR-485-AC-9 | A `simulation` item with ordinal 0 is the initial-state rule and with ordinal `k + 1` is step row `k`; a violation of either is `refuted` with `obligation` `simulation-initial` or `simulation-step`, never `inconclusive`, and the refinement's safety half is computed from the item results by FR-468. | Test (TC-974) |
| FR-485-AC-10 | A `contract-counterexample` carries, per execution, `pre_state`, `arguments`, `result` and `post_state`; each non-null state is a record in the form of "State record", and each `arguments[].parameter` is the parameter's RFC 8785 declaration-key text, in declaration order. A bound item has `bound` `true` with `concrete` beside the images. On plugin and FSL-internal SMT routes it replays with no reachability prefix by the rules of "Replay", re-executing the bound implementation on the recorded concrete inputs; for linked Kani and Verus user-code routes Driver performs that replay on its user-code execution route and FSL evaluates the bound rule on the returned images without repeating implementation replay. A counterexample that does not reproduce settles the item `inconclusive` `replay-parity`. | Provider test (TC-974) |
| FR-485-AC-11 | The FR-353 abstraction relation is read as authored: a counterexample of a bound item carries abstraction images and the concrete values, a violation in a concrete location the images do not expose is carried by `concrete` and reproduced by re-execution, and no binding is inferred for an element the relation does not bind. | Provider test (TC-974) |
| FR-485-AC-12 | An `operation-contract` item over an operation whose context population has no maximum is `unbounded` with one `population` domain, and `bounded` with a cardinality bound on that population. | Test (TC-974) |
| FR-485-AC-13 | A reader route that owes implementation replay but has no implementation engine and receives an invoked `contract-counterexample` with `bound` `true` settles the item `inconclusive` `replay-refused`, records no counterexample and never reports `refuted`; when it has the engine it replays by "Replay". FR-196's pre-call selected-constraint `definedness` case is replayed without invocation by the explicit pre-call rule above. On the linked Kani or Verus user-code route, Driver's completed owner replay may instead provide FSL the complete settled entry and returned images without an FSL implementation engine. FSL evaluates the selected bound rule over those images and may settle `refuted` only when that evaluation establishes the violation; it does not replay the implementation again. | Test (TC-974 OC-21, OC-22, OC-33; TC-218) |
| FR-485-AC-14 | A `simulation` item that nonetheless reaches the arm, with ordinal 0 or `k + 1`, over a refinement that declares a hidden field, a history field or an `any` row settles `unsupported` with reason `no-contract-level-reading`, runs no check and records no counterexample; the same item over a refinement with none of the three is checked by FR-485-AC-9. | Test (TC-974) |
| FR-485-AC-15 | A state record is named by the RFC 8785 text of the context's declaration key and holds the context object's fields followed by the members: one `map` per population of the context model, named by the population name, in population declaration order (ascending declaration key for a domain package), each map holding one entry per object of that population from its reference to its record, an empty population written with `"entries":[]`; then one `set` of link records per relationship, named by the relationship's declaration-key text, in ascending declaration key, each link `{source, target}` and an empty relationship written with `"elements":[]`. An invariant that navigates a relationship and is violated in an initial state refutes with the links in the extent. | Provider test (TC-974) |
| FR-485-AC-16 | Each execution records `context_object`, the FR-181 reference of its context object, and for a bound item `concrete.receiver`. The context object is the receiver, or for `initial-state` the violating object even when it is not first in its population; a `preservation` violation at an object other than the receiver keeps the receiver as context object and carries the violating object in the population maps. FR-196's pre-call selected-constraint `definedness` case also keeps the receiver as `context_object` and retains every population object in `pre_state`; a context object outside the receiver is recovered from that map during replay. An execution with no receiver, `simulation-initial` or no operation has `context_object` `null` and an empty first part; a context model with no population has a root object: `context_object` is `null`, the root's fields are the first part in every execution (`simulation-initial` too), `self` is the root, and an operation's receiver and an `initial-state` obligation reproduce with it; the context of `simulation` ordinal 0 with no population is the root object type named by its declaration-key text. | Provider test (TC-974; TC-218) |
| FR-485-AC-17 | A context object field whose name equals a population name or a relationship's text is written as two entries of that name, the field before the members, and a reader takes the last `T` entries as the members, `T` being the number of members it derives from the item: the populations of the context model, of every other model the item reads, and the relationships. | Provider test (TC-974) |
| FR-485-AC-18 | Replay evaluates the premises and the obligation on the state the members hold, binding `self` to the entry of the context model's populations whose key is `context_object`, whose record equals the first part of `pre_state` (and of `post_state` where it holds that object); in a model with no population `self` is the root, `context_object` is `null` and the first part is the root's fields; an `initial-state` obligation is evaluated at that object only; a counterexample whose execution has a receiver, or whose obligation is `initial-state`, and whose `context_object` is `null` (in a model with a population) or names no such entry, or whose first part differs from that record, does not reproduce; in a model with no population `context_object` is `null` and such an execution reproduces. For FR-196's pre-call selected-constraint `definedness`, replay binds the operation receiver by these rules, then evaluates the selected constraint at every object in the population maps, or the root when there is no population; it reproduces only if an in-context object yields the same undefined locus and cause. | Provider test (TC-974; TC-218) |
| FR-485-AC-19 | A reader does not reproduce a counterexample whose state record has fewer than `T` entries after the object fields, a member of the wrong name or form (a population that is not a `map`, an extent that is not a `set`), a key that is not a reference or that repeats or is out of RFC 8785 byte order, an object record not named by the declaration-key text of its key's `object_type.original` or, for any object of any type, with that type's fields out of declared order, an object of a type its population does not cover, a population over its authored maximum, or a link end that is no object of the state. | Provider test (TC-974) |
| FR-485-AC-20 | The state record carries every population the item reads of every model, the context model's first and then the other models in ascending declaration key, named `M::P`; an arm that cannot carry the populations of a second model settles the item `unsupported` with the FR-272 cause `unsupported_projection`/`unsupported-requested-capability`, detail `kind` `operation-contract`, `form` the item's form, `reason` `cross-model-state` and `models` the context model's name followed by the name of every other model the item reads in ascending declaration key, as one cause for the item however many other models it reads, and records no counterexample. | Provider test (TC-974) |
| FR-485-AC-21 | A `simulation-step` execution records `abstract_arguments`, one `{parameter, value}` per parameter of the abstract operation in declaration order, and replay reads the rule's arguments from them: with none recorded, or a value the row's arguments do not take, the counterexample does not reproduce, and no other obligation carries them. | Provider test (TC-974) |
| FR-485-AC-22 | Linked Kani deposit playback supplies only inputs. One native call observes the forgot-deposit violation and FSL confirms it over the checked images. Editing the original source path after proof leaves replay tied to the retained source identity and bytes. An unavailable or substituted capture refuses replay without a call or witness. A held goal or mismatched image publishes no witness. A failed backend check without a completed observation does not refute. A precondition definedness replay makes zero calls, requires null results and post-states and refutes only a reproduced undefined expression. Its no-link form names the exact operation anchor, records model inputs and refuses `concrete`. A form using a bound input layout also checks the concrete mapping. Both forms use the recorded receiver to bind `self` in populated contexts and the root in contexts without a population. | Test |

## Dependencies

- [FR-483](FR-483-settle-backend-items-at-the-check-arm.md) owns the outcome mapping, evidence and refusals.
- [FR-290](../../objects/protocol/FR-290-protocol-claim-kind.md) owns the claim-form table.
- [FR-341](../../objects/interfaces/FR-341-checked-package-state-clause-body.md), [FR-342](../../objects/interfaces/FR-342-checked-package-operation-anchor-body.md) and [FR-340](../../objects/interfaces/FR-340-checked-package-frame-location.md) own the clause, anchor and frame nodes read.
- [FR-353](FR-353-declare-abstraction-relation.md) owns the abstraction relation that is a premise of a bound item.
- [FR-397](../analysis/FR-397-check-step-relations-over-model-operations.md) owns the step relation and its code claim.
- [FR-468](../analysis/FR-468-certify-per-step-refinement-obligations.md) and [FR-377](../analysis/FR-377-decide-model-refinement.md) own the simulation obligations and the half's verdict.
- [FR-197](FR-197-replay-backend-counterexamples.md) owns the replay of `assignments` only.
- [FR-181](../runtime/FR-181-simulate-finite-executions.md) owns the typed `record`, `map` and `reference` forms a state record is written in, and [FR-154](../type-model/FR-154-admit-domain-package-model.md) the declaration keys.
- [FR-196](FR-196-generate-kani-contracts.md) and [FR-350](FR-350-emit-verus-contracts.md) own the Kani and Verus generation of the same clauses.
