---
id: TC-196
title: "Conformance redefinition and dispatch"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-151
    type: verifies
---

# TC-196: Conformance redefinition and dispatch

## Description

Resolve valid specialization/dispatch and reject cycles, weakening and ambiguity.

## Test Procedure

Use the subject and inputs named by FR-151. Execute its positive case, each declared boundary, and each explicit refusal/non-conclusive mutation through the real local Rust boundary; compare the complete typed result and artifact accounting with the criterion.

Select `filament.model.complete/v1` through
[`model-complete.md`](../../proposals/filament-v1/definitions/model-complete.md).
Node names, declaration keys, package identity and default limits follow
TC-195. Every multiplicity is written `{lower,upper}` with `ordered: false` and
`unique: true` unless stated, and every field has presence `optional` unless
stated. Value types `Count` and `Small` are declared in the package by
artifacts `Count` and `Small`, bound as `Int[0,9]` and `Int[0,5]`, and each
names a construct whose meaning is `filament.meaning.model.value-type/v1`; every
object type's construct meaning is `filament.meaning.model.object-type/v1`. Effective type identities are TC-195 N02's:
`A` < `B` < `C` < `D` in ascending identity order.

The per-axis work totals below belong to the conformance-axis meter in
`ModelNormalizationLimits`. They describe normalization work and do not add
per-operation event kinds to the scalar accounting schedule.

Fixtures:

- **G** (domain package `test/orders`, ModelSelection `{identity: test/orders}`): F2's types and supertypes; `Count`;
  operation `A/size` with receiver `A`, `params: []`, `returns: {type: Count,
  multiplicity: {1,1}}` and `frame: {modifies: [], creates: [], deletes: []}`;
  and operation `B/size` with the same signature, receiver `B` and
  `redefines: A/size`.
- **S2**: TC-195 S1 (profile alias `V`, model alias `M`) importing G, plus `body sizeA using V on
  M::A::size() { 1 }`, `body sizeB using V on M::B::size() { 2 }` and
  `invariant I using V on M::A at current { self.size() >= 1 }`.
- **H**: F1's types `A` and `B` with `B.supertypes = [A]`; field `A/x` typed
  `A` `{0,1}`; field `B/y` typed `A` `{0,1}`; operation `A/op` with
  `params: [{name: p1, type: A, multiplicity: {0,1}}]`, `returns: {B, {1,1}}`
  and `frame: {modifies: [A/x], creates: [A], deletes: []}`; operation `B/op`
  with `redefines: A/op` and the signature each row states, or R02's signature
  when a row states none.

| Vector | Input | Expected result/disposition |
| --- | --- | --- |
| R01 | Types `A` with `supertypes = [B]` and `B` with `supertypes = [A]` | two refusals, one per declaration on the cycle in key order, `refused { code: invalid_model_binding, cause: specialization-cycle }` at `A` and at `B`, each listing `[A, B]`, rotated to start at the least key `A`; phase 3 charges `normalize.cycle-check` for `A`'s extensions `[B]` (`L = 1`, then its fact) and `[B, A]` (`L = 2`, closing at `A`: reported, no fact), then for `B`'s extensions `[A]` (`L = 1`, then its fact) and `[A, B]` (`L = 2`, closing at `B` with the same edge set: charged, not reported), six cycle-check work units; no effective view |
| R02 | H with `B/op` params `[{p1, A, {0,2}}]`, returns `{B, {1,1}}`, frame `{modifies: [], creates: [B], deletes: []}` | admitted: parameter type equal, redefined `{0,1}` conforms to `{0,2}`, result equal, and the `B` create is covered by the `A` grant; eight `conformance.axis` charges (arity, parameter type 1, parameter multiplicity 1, result type, result multiplicity, effect, precondition, postcondition) and one effective `(B, B/op)` with its redefine fact; per-axis work units: arity 1, parameter type 1 1 (`f(A) = 1`), parameter multiplicity 1 1, result type 2 (`f(B) = 2`), result multiplicity 1, effect 2 (the one create `B` tested against the one grant `A` scans `B`'s two type derivation facts), precondition 1, postcondition 1: ten work units over the eight axis charges |
| R03 | H with `B/op` params `[{p1, B, {1,1}}]`, returns `{A, {0,1}}`, frame `{modifies: [B/y], creates: [], deletes: []}` | five refusals in axis order, after all eight axis charges: `ill_typed`/`variance-parameter` (p1 is explicit position 0; its receiver-relative cause index is 1; expected `A` conforms to actual `B`: false); `ill_typed`/`multiplicity-narrowing` (parameter at explicit position 0, `{0,1}` to `{1,1}`); `ill_typed`/`variance-result` (`A` to `B`); `ill_typed`/`multiplicity-narrowing` (result, `{0,1}` to `{1,1}`); `ill_typed`/`effect-escape` (`B/y`); per-axis work units: arity 1, parameter type 1 1 (`f(A) = 1`), parameter multiplicity 1 1, result type 1 (`f(A) = 1`), result multiplicity 1, effect 1 (the modify entry `B/y` compared against the one redefined entry `A/x`, with no `redefines` link walked), precondition 1, postcondition 1: eight work units |
| R04 | H with `B/op` params `[]` and R02's returns and frame | `refused { code: ill_typed, cause: type-mismatch }` on the arity axis (expected 1, actual 0); no parameter axis is charged, so six `conformance.axis` charges: arity 1, result type 2, result multiplicity 1, effect 2, precondition 1, postcondition 1: eight work units |
| R05 | Types `A`, `B ≤ A`; field `A/n` typed `A` `{1,3}` and `B/n` typed `A` `{0,5}` with `redefines: A/n`; then with the multiplicities swapped; then `A/n` `{0,unbounded}` and `B/n` `{0,5}`; then `A/n` `{0,5}` and `B/n` `{0,unbounded}`; then equal bounds with `B/n` `ordered: true` | `refused { code: ill_typed, cause: multiplicity-narrowing }` with expected `{1,3}` and actual `{0,5}`; admitted; admitted; `multiplicity-narrowing`; `multiplicity-narrowing` |
| R06 | Types `A`, `B ≤ A`, unrelated `C`; field `A/all` typed `A` `{0,5}`; field `A/some` with `subsets: [A/all]` typed `A` `{0,9}`; then typed `C` `{0,5}`; then typed `B` `{0,3}`; then that admitted model with population `P` (member types `[A]`, extent `closed`) where object `a1` has `all = [a2]` and `some = [a3]`; then the same population with extent `open` | `refused { code: ill_typed, cause: multiplicity-narrowing }`; `refused { code: ill_typed, cause: subsetting-type }`; admitted; binding admission (runtime members `a1`, `a2` and `a3`, all of type `A`) `refused { code: invalid_runtime_input, cause: subsetting-violation }` naming `A/some`, `a1` and `a3`, after three `binding.member` charges and one `binding.subset-value` charge for `a1`'s one `some` value (`n = 1`): four admission work units and no evaluation charge; `incomplete_population` with cause `incomplete-scope` |
| R07 | H, with `B/op` carrying R02's signature, plus unrelated object type `C` with field `C/w` typed `A` `{0,1}`, and field `B/z` typed `A` `{0,1}` with `redefines: C/w`; then, instead, fields `B/z` and `B/z2`, both typed `A` `{0,1}` and both with `redefines: A/x` | `refused { code: invalid_model_binding, cause: redefinition-target }` for `B/z` with zero inherited targets; the same refusal listing `B/z`, `B/z2` and the one target `A/x` |
| R08 | Types `A`, `B ≤ A`, `Count`, `Small`; field `A/x` typed `A` `{0,1}`; operation `A/set` with no params, no returns and frame `{modifies: [A/x, A/c], creates: [], deletes: []}`; field `A/c` typed `Count` `{1,1}`, presence `required`. Mutations: (a) `B/xb` typed `A` `{1,1}`, presence `required`, with `redefines: A/x`; (b) (a) plus `B/set` with `redefines: A/set`, the same signature and `post QB using V on M::B::set { present(self.xb) }`; (c) `B/xr` typed `B` `{0,1}` with `redefines: A/x`; (d) `B/cs` typed `Small` `{1,1}`, presence `required`, with `redefines: A/c`; (e) (d) plus `B/set` with `post QC using V on M::B::set { self.cs <= 5 }`; (f) (d) plus `B/set` with `post QD using V on M::B::set { self.cs <= 6 }` | (a) `refused { code: undefined_expression, cause: unproved-refinement }` for `B/xb`, operation `A/set`, obligation `field-presence`; (b) admitted, because `B`'s exposed `set` has effective postcondition `QB` conjoined with `A/set`'s absent (true) postcondition, and `present(self.xb)` over the FR-146 stable path `self.xb`, read at the redefined parent member `A/x` (`A` `{0,1}`), yields the presence fact; (c) the same refusal with obligation `no-proof-form`; (d) the same refusal with obligation `field-domain`, because the exposed `A/set` has no establishing fact; (e) admitted: `self.cs` is read at the redefined parent member `A/c` (`Count`, interval `[0,9]`), and `self.cs <= 5` gives the interval fact `[0,5]`, contained in `Small`'s `[0,5]`; (f) `refused { code: undefined_expression, cause: unproved-refinement }` for `B/cs`, operation `B/set`, obligation `field-domain`, because the fact `[0,6]` is not contained in `[0,5]` |
| R09 | H plus field `B/w` typed `A` `{0,1}` with `redefines: A/x`, and `B/op` with R02's params and returns and frame `{modifies: [B/w], creates: [], deletes: []}` | admitted: the modify entry `B/w` reaches the redefined entry `A/x` through one `redefines` link, so the effect is included; `B/op`'s per-axis work units: arity 1, parameter type 1 1 (`f(A) = 1`), parameter multiplicity 1 1, result type 2 (`f(B) = 2`), result multiplicity 1, effect 2 (`B/w` compared against the one redefined entry `A/x`, `n = 1`, walking `r = 1` link: `1 × (1 + 1)`), precondition 1, postcondition 1: ten work units over its eight axis charges |
| D01 | G and S2; link; then under `ModelNormalizationLimits` with `dispatch_candidates: 8`, then `7`; evaluate `I` with `self` = object `d1` of type `D` under `ScalarLimits` with every counter unlimited except `work_units: 6`, then `5`, then `1`; evaluate `I` for `c1` of type `C` | for `(A, A/size)`, per subtype `A`, `D`, `C`, `B` in that order: one `dispatch.subtype`, then one `dispatch.candidate` for each of `A/size` and `B/size` (work `f` = 1 for `A`, 3 for `D`, 2 for `C`, 2 for `B`: each type's retained facts, one qualify fact and one inherit fact per direct supertype), then for `D` and `B`, which each have two applicable candidates, one `dispatch.dominance` of three work units (`f(A) + f(B) = 1 + 2`, one per retained derivation fact scanned by the two proper-descendant tests): eight `dispatch.candidate` charges and 26 dispatch work units; linked table `A -> A/size`, `D -> B/size`, `C -> A/size`, `B -> B/size`; the `8` run links identically; with `dispatch_candidates: 7` linking returns `stage_limit_exceeded` at stage `model-normalization`, setting `model.dispatch_candidates`, configured bound 7 and attempted count 8; `true` after `dispatch.select` (`value_occurrences` 2, two work units), `function.call`, body `2` and the three-charge `2 >= 1` ordering: six work units and one result unit; at `work_units: 5` the incomplete result carries the complete v2 `limit-denied` stop descriptor with `work_units` bound 5, consumed 5, next charge 1, attempted 6, the denied event and its ordinals, and the full paid snapshot; at `work_units: 1` it carries the complete v2 stop descriptor for the first denied dispatch event (bound 1, consumed 0, next charge 2, attempted 2), with no method selected; `true` through `A/size` (`1 >= 1`), six work units |
| D02 | G plus operations `C/size` and `D/size`, each with `redefines: A/size`, S2 plus `body sizeC using V on M::C::size() { 3 }`, and no body for `D/size`; then additionally `body sizeD using V on M::D::size() { 4 }` | normalization admits, because `D` dominates the `B` and `C` redefinitions; linking is exhaustive: all four subtypes are tested, with twelve `dispatch.candidate` charges and `dispatch.dominance` charges for `D` (`c = 3`, `2 × (f(A) + f(B) + f(C)) = 2 × (1 + 2 + 2) = 10` work units), `C` (`c = 2`, `f(A) + f(C) = 3`) and `B` (`c = 2`, `f(A) + f(B) = 3`); then, at the end of the stage, exactly one `refused { code: ambiguous_dispatch, cause: multiple-undominated }` for operation `(A, A/size)` and subtype `D`, candidates `A/size`, `B/size`, `C/size`, dominance pairs `B/size over A/size` and `C/size over A/size`, and no dispatch table; with `sizeD`, sixteen `dispatch.candidate` charges, a `D` dominance of `3 × (1 + 2 + 2 + 3) = 24` work units and `D -> D/size` |
| D03 | G and S2 without `sizeA` and `sizeB` | four `dispatch.subtype` charges and no `dispatch.candidate` charge, then four `refused { code: ambiguous_dispatch, cause: no-applicable }` for `(A, A/size)`, one each for subtypes `A`, `D`, `C`, `B` in that order |
| D04 | D01 with G's IR nodes supplied in reverse order and `sizeB` declared before `sizeA` | the same eight charges in the same order and the same linked table as D01 |
| D05 | D01 with `A.abstract = true` | the same links for `C`, `D` and `B`; `A` is not a dispatch subtype, so three `dispatch.subtype` charges, six `dispatch.candidate` charges and no `A` entry in the linked table; binding a population member of most-specific type `A` is `refused { code: invalid_runtime_input, cause: abstract-instance }` |
| D06 | D01 plus `pre PA using V on M::A::size { false }` and `pre PB using V on M::B::size { false }`, evaluating `I` for `d1`; then without `PB` | the call is `undefined` with the catalogued reason `precondition-false` after `dispatch.select`, with no `function.call` and without selecting `A/size`; `true` through `B/size`, whose effective precondition is its absent (true) clause disjoined with `PA` |
| D07 | `function f using V(r: Reference<M::A>): Integer pure { if r.size() >= 1 then 1 else 0 }` over G and S2 | `refused { code: ill_typed, cause: operator-ineligible }` at `r.size()`: dispatched calls are admitted only in invariant, state constraint, precondition and postcondition blocks |
| D08 | D01 plus `pre PS using V on M::A::size { self.size() >= 0 }`; link | `refused { code: invalid_package, cause: definition-cycle }` at link time for the strongly connected component `{PS}`, listing the dispatch edge `PS -> PS`: the call `self.size()` in `PS` has candidates `A/size` and `B/size`, and both effective preconditions contain `PS` (`B/size`'s absent clause disjoined with `PS`); no dispatch table |
| D09 | D01 plus `pre PB1 using V on M::B::size { true }`, `pre PB2 using V on M::B::size { false }` and `pre PA using V on M::A::size { true }`, evaluating `I` for `d1`; then with `PA` `{ false }` | the first call is `true` through `B/size` (`(PB1 and PB2) or PA` is true; body `2`, `2 >= 1`), with `dispatch.select`, the evaluation charges of `PB1`, `PB2` and `PA` in that order and `function.call`; the second is `undefined` with the catalogued reason `precondition-false` after `dispatch.select` and the same three clause evaluations, with no `function.call` and without selecting `A/size` (FR-151-AC-17) |
| D10 | D01 plus a closed population `PX` of G's domain package (member types `[A]`, no runtime members), `pre PA using V on M::A::size { false }`, `pre PB1 using V on M::B::size { (lookup<M::A>(M::PX, self) absent undefined) = self }` and `pre PB2 using V on M::B::size { false }`, evaluating `I` for `d1` (`PB1` type-checks: `self` upcasts to `Reference<M::A>`; the lookup is statically admitted and, `d1` being no member of `PX`, undefined at run time); then the two bodies with their names swapped (the lookup body under `PB2`, the false body under `PB1`); then each of the two variants again with the two `B/size` clauses declared in two linked source units, in both link orders | the first (`PB1` sorts before `PB2`) is `undefined` with reason `absent-key` after `dispatch.select` and the evaluation charges of `PB1`, with no `function.call`, `PB2` and `PA` not being evaluated; the second (the false clause sorts first) is `undefined` with reason `precondition-false` after `dispatch.select` and the evaluation charges of the false clause, then of `PA` (the left of the `or` being false), the lookup clause being neither evaluated nor charged, with no `function.call`; the split variants give the same results in both link orders, the declaration order of the clauses in source having no effect (FR-151-AC-19) |
| D11 | D01 plus `pre PA using V on M::A::size { false }` and no clause on `B/size`, evaluating `I` for `d1` | `true` through `B/size`, whose `own` is `true`, with no evaluation charge for a clause of `B/size`; `PA` is neither evaluated nor charged, so the charge sequence is D01's (FR-151-AC-18) |
| D12 | S2 with `invariant I` written `constraint I using V on M::A at current { self.size() >= 1 }`; link | linking admits with D01's linked table, since a dispatched call is admitted in a state constraint as in an invariant; the call graph has an edge from `I` to every candidate's `operation-body` and to every precondition clause of every candidate's effective precondition, as D01's invariant has |

### Checked-fact, meter and ancestor controls

For R08(b), (e) and (f), `B/set` explicitly redefines `A/set`, has params=[],
no return and frame `{modifies: [A/x, A/c], creates: [], deletes: []}`.
Its six operation axes cost nine work units: arity1, absent-result type1,
result multiplicity1, effect4 (two writes compared with two parent grants,
zero redefines links), precondition1 and postcondition1. R08's field axes cost
three work units in (a), (b), (d), (e), (f), and four in (c) because f(B)=2.
Thus conformance-only totals are a3, b12, c4, d3, e12, f12. These exclude
normalization and independent clause-checking budgets. Preserve R02/R03/R04/R09
totals 10/8/8/10 and R01's cycle reporting (detected and reported at the first closing extension only; later closings charged, not reported). Run all these through actual source
clause checking; caller-stated `PostconditionClause` guards do not qualify.

Let N be actual model work consumed before conformance for the chosen fixture.
At work_units=N+the row total, collect its complete semantic result; at one
less, the final axis is denied with exactly
`stage_limit_exceeded` at the final conformance axis with the stage-owned
`work_units` bound `N+total-1` and actual attempted work `N+total`; this is a
stage stop, not a ScalarLimits accounting stop. No unfinished-stage refusal or
validated package is exposed.
No unfinished-stage refusal or validated package is exposed.

| Vector | Input | Expected result/disposition |
| --- | --- | --- |
| C01 | Combine R03's operation and R08(a)'s narrowing in one otherwise valid package; then reverse IR node order | All five R03 failures and the field-presence unproved-refinement, ordered by member then axis, with identical accounting; no first-static-failure shortcut |
| C02 | C01 plus a post clause with an unresolved name; separately a malformed typed clause | Actual earlier source/checked-fact refusal with its source location before any conformance.axis, not a fabricated missing-fact error |
| C03 | R05 incompatible multiplicity; R08(c) narrowed object type | Original FR-151 multiplicity-narrowing / unproved-refinement no-proof-form, respectively; generic assembly/reference-field-equality does not preempt them |
| C04 | R08(b) required B/xb over optional A/x; remove the present guard; then provide the guard only on sibling C/set or descendant D/set | Actual clause accepts with parent optional typing and proves B's obligation; removing guard refuses; sibling/descendant-only clauses cannot discharge B |
| C05 | The concrete immediate-parent chain and writer variants below | C05(a) admits; C05(b) reports exactly C/xc value-type ill_typed/variance-result against B/xb; C05(c) reports exactly B/xb undefined_expression/unproved-refinement, obligation field-domain, writer B/set; a root-only comparison or descendant-only discharge fails these oracles |
| C06 | Two selected models with distinct identities and conformance failures; reverse source declarations/aliases | Both failure lists in canonical ModelSelection order and identical total counters; all selections finish the same stage before any advances |
| C07 | C06 with denial during the second selection after the first selection's failure was found | Exactly the selected five-field incomplete record, no failures from that unfinished stage, no reset/refund, no validated view |
| C08 | A conformance walk following n supertypes edges, limits n and n-1; then zero on a nonempty walk | At n a substantive verdict; at n-1 exactly incomplete(ancestor_steps,n-1,n-1,1,model.ancestor-edge); at zero consumed0/next_charge1 and no followed edge; branching counts edges, never depth |
| C09 | Owning axis work charge unavailable and first ancestor edge also unavailable | Existing ordered work-unit denial wins before model.ancestor-edge; no edge or counter changes. If the axis succeeds instead, ancestor denial preserves that admitted axis consumption |
| C10 | A dispatch link whose redefinition-family walk and effective-precondition walks together follow n distinct `redefines` edges (a linear chain of n edges, every edge followed once by the family walk and again by the precondition walk), `family_steps` n and n-1; then zero on a nonempty family | At n a linked table; at n-1 exactly incomplete(family_steps,n-1,n-1,1,model.family-edge) and no table or ambiguity result; at zero consumed0/next_charge1 and no followed edge; each distinct edge is charged once, so the chain's n edges count n, not 2n, and a re-followed edge is neither charged nor denied; never a depth; stage `model-normalization` |

For **C05**, use a separate closed domain package `test/parent-chain`,
selected by identity, with object types A, B, C;
B.supertypes=[A] and C.supertypes=[B]. Declare value-type scalars DA=Int[0,9],
DB=Int[0,5] and DC=Int[0,3] (exact bounds encoded as decimal strings), each
with the same value-type construct meaning as R08's Count and Small.
A/x:DA, B/xb:DB redefines A/x, and C/xc:DC redefines B/xb all have presence
required and multiplicity {1,1}, ordered=false, unique=true. Declare A/set,
B/set redefines A/set, and C/set redefines B/set, each with params=[], no
return, creates=[], deletes=[]; their modifies entries are respectively
[A/x], [B/xb] and [C/xc]. Each redefining write reaches its immediate parent's
grant by one declared redefines edge, so the frames pass effect inclusion.
No other declaration or clause is present. Use the same admitted V profile
and M model alias as R08, with actual source clauses:

```text
post QB using V on M::B::set { self.xb <= 5 }
post QC using V on M::C::set { self.xc <= 3 }
```

**C05(a), positive:** use that package and those clauses. B's projection is
typed from parent DA [0,9] and QB establishes [0,5]; C's projection is typed
from immediate parent DB [0,5] and QC establishes [0,3]. All conformance axes
pass, including both field-domain obligations and the two operation frames.

**C05(b), immediate-parent discriminator:** change only DC's domain to
Int[0,7], keeping QC <=3 and every signature/frame/edge unchanged. The C/xc
value-type axis reports `ill_typed`/`variance-result`, expected parent DB
[0,5], actual DC [0,7]. B's obligation passes and QC remains a valid checked
clause; widening DC does not introduce an additional narrowing-domain
obligation on C. There are no other failures. Comparing C only with root DA [0,9] would
incorrectly admit this variant and fails the oracle.

**C05(c), owning-writer discriminator:** restore DC=Int[0,3] and change only
QB's literal from 5 to 6, keeping QC <=3. QB derives [0,6] from DA [0,9],
which is not contained in B/xb's DB [0,5]. Report
`undefined_expression`/`unproved-refinement` for B/xb against A/x, writer
B/set, obligation `field-domain`. C/set's own QC and inherited QB establish
the conjunction [0,3], so C's obligation passes. QC belongs only to C/set
and cannot be imported into B/set's postcondition: descendant-only discharge
would incorrectly erase the one required B refusal. Every independent axis
still runs and no other failure is expected. Use admitted limits sufficient
for all stages; these cases test semantic collection, not an exhaustion.

## Expected Results

Every positive and boundary result matches FR-151; each invalid, unsupported or exhausted mutation returns its exact typed disposition with source/provenance, emits no approximation, and preserves independent sibling results.
