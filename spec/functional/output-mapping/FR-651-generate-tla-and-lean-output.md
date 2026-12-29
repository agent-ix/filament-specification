---
id: FR-651
title: "Generate TLA+ and Lean 4 output with per-obligation fidelity"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-120
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-121
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-297
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-269
    type: references
---
## Description

When `filament.output.tla2/v1` or `filament.output.lean4/v1` is selected,
the mapper SHALL translate the requested state models, operations and clauses
of a checked package into TLA+ or Lean 4 text under the common output-mapping
contract, and SHALL classify every requested obligation's fidelity with an
FR-269 disposition, never claiming more than the translation preserves.

## Inputs

An admitted common request (FR-120) selecting one of the two profiles; the
checked package; the requested obligation identities; and the common
resource limits.

## Outputs

Deterministic text regions of one TLA+ module or one Lean 4 file, and one
FR-298 record per requested obligation, in one FR-299 generated package.

## Behavior

### Target languages

- `filament.output.tla2/v1` SHALL emit the TLA+2 language as the SANY
  parser accepts it, using only the standard
  modules `Naturals`, `Integers`, `Sequences`, `FiniteSets` and `TLC`, and,
  for a fairness obligation, the TLA+ `WF_vars` and `SF_vars` operators,
  and, for a dense-time obligation, the standard module `Reals` (FR-813
  "Dense time").
- `filament.output.lean4/v1` SHALL emit the Lean 4 language, using only
  the Lean core library; no Mathlib dependency is required.

### What is exported

| Source declaration | TLA+ | Lean 4 |
| --- | --- | --- |
| State model object type and population | `VARIABLES` with a type invariant over finite sets of keys and record values | a `structure State` and its well-typedness predicate |
| Initial-state snapshot or initial constraint | `Init` | `def Init : State → Prop` |
| Operation with precondition and postcondition | one action per operation, `Next` their disjunction with existential argument choice | `def Step : State → State → Prop` as the disjunction of operation relations |
| State clause and invariant | a state predicate and `THEOREM Spec => []Inv` | `def Inv : State → Prop` and the obligation proposition `def Ob_Inv : Prop := ∀ s, Reachable s → Inv s` |
| Temporal clause, future operators with no interval | the LTL formula over `Spec`, fairness as `WF`/`SF` | a predicate over `Nat → State` behaviours |
| Temporal clause with intervals under a step-counting profile | the formula with an auxiliary step counter | a predicate over indexed behaviours |
| Dense-time clock, timed model | an explicit real-time encoding with a `now` variable | a predicate over timed behaviours |
| Hyperproperty over behaviours | self-composition of `Spec` | a predicate over pairs of behaviours |
| Hybrid model and claim | the mode and discrete-jump skeleton with flows as uninterpreted relations | a predicate over hybrid behaviours with flows as `Prop` relations |
| Probabilistic model and claim | the nondeterministic support abstraction | the support relation |

- Every exported definition SHALL carry, as a comment, the source
  declaration's identity and span, so each text region maps back to its
  source obligation.
- Lean obligations are exported as propositions (`def Ob_<clause> : Prop`,
  FR-813); the file holds no `theorem`, no proof and no `sorry`. A proof a user writes against the export
  is external evidence and enters Filament only as `trusted` evidence.

### Fidelity

Each requested obligation SHALL receive exactly one FR-269 disposition:

- `preserved`: the target text has the source meaning: finite-domain state
  models, operations, state clauses, invariants, unbounded future temporal
  clauses with their fairness, and step-counting intervals through the
  auxiliary counter;
- `conditional`: the target text has the source meaning only under the
  retained condition the record names: the real-time encoding of a timed
  clause in TLA+ (condition `real-valued-time`, FR-813, which states the
  non-Zeno premise and the checker limit on real-valued delays; the Lean
  encoding over rational time stamps is `preserved`), self-composition of a
  hyperproperty with two trace quantifiers of one kind (condition: the
  composition's fairness), and a safety claim over a probabilistic support
  abstraction (condition: the claim holds with probability 1 exactly when it
  holds on the support);
- `unrepresented`: the target cannot state the fact and the record retains
  it: flow equations of a hybrid model (exported as uninterpreted
  relations), probabilistic thresholds other than probability 1, and
  hyperproperties with quantifier alternation;
- `refused`: a request member that is not an obligation of the package.

The mapper SHALL NOT classify an obligation as `preserved` because an external
tool accepted the text. An external parser or checker (SANY, TLC, Apalache,
Lean) run as an observer is recorded in the package's observer section;
it never changes a disposition and never settles a claim. A target result a
caller submits as evidence (a TLC or Apalache run, a TLAPS proof, a Lean
proof of an exported proposition) is a separate intake, FR-815's: it settles
an obligation only as `trusted` evidence, never `certified`, only for a
`preserved` or `conditional` record, and a target counterexample counts only
after native replay.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-651-AC-1 | A counter state model with operation `inc` and a state clause `value <= 5` exports under `filament.output.tla2/v1` as a module with `VARIABLES`, `Init`, an `inc` action, `Next` and an invariant theorem, each region carrying its source identity and span, every obligation `preserved`; when `--oracle sany` is selected, the module parses under SANY as an observer. | Test (TC-1604) |
| FR-651-AC-2 | The same package under `filament.output.lean4/v1` exports `structure State`, `Init`, `Step`, `Inv` and the obligation proposition `Ob_Inv` with no `theorem` and no proof, every obligation `preserved`; when `--oracle lean` is selected, the file elaborates under Lean 4 as an observer. | Test (TC-1604) |
| FR-651-AC-3 | A timed clause exports to TLA+ `conditional` naming `real-valued-time`, whose meaning states the non-Zeno premise, and to Lean `preserved`; a hybrid claim's flows export `unrepresented`; a probabilistic threshold 0.9 exports `unrepresented` and a probability-1 safety claim `conditional`; no record is `preserved` for these. | Test (TC-1604) |
| FR-651-AC-4 | A request for an identity that is no obligation of the package refuses that member; an observer that rejects the text changes no disposition; exporting the same request twice gives byte-equal packages. | Test (TC-1604) |
| FR-651-AC-5 | When benchmark measurement is explicitly selected for qualification, each comparable row in the latest target records median FSL/TLC wall-time ratio at most 1.0, so FSL is no slower than TLC. This measure is qualification-only; matching state counts or internal work are not required. Oracle checks are separately opt-in. | Test (TC-1604) |

## Dependencies

- [Common output-mapping contract](../../../proposals/filament-v1/output-mappings/common.md).
- [FR-120](FR-120-select-output-mapping-profile.md), [FR-121](FR-121-account-for-every-output-obligation.md), FR-297, FR-298, FR-299 and FR-269.
- [FR-811](FR-811-classify-every-construct-an-export-reads.md) to
  [FR-818](FR-818-qualify-exports-against-golden-text-and-target-oracles.md)
  specify construct coverage and the fidelity floor, the value, state,
  temporal and protocol encodings, canonical text and naming, what a target
  result certifies, target syntax versioning, the request, outcome and CLI
  verb, and qualification.
