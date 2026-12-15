---
id: TC-337
title: "Hyperproperty and step-relation syntax, binding and refusals"
type: TC
relationships:
  - target: ix://agent-ix/filament-specification/FR-191
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-393
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-394
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-395
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-396
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-399
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-400
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-401
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-397
    type: verifies
  - target: ix://agent-ix/filament-specification/FR-398
    type: verifies
---

# TC-337: Hyperproperty and step-relation syntax, binding and refusals

## Description

Parse and admit hyper clauses over `behaviours` and relation clauses over model operations, and refuse each construct the binding rules exclude.

## Test Procedure

Compile each source vector through the real local Rust boundary under the complete facets and record its parse tree, its instances, or its located refusal. The vault subject: model `V` with object type `Vault`, fields `h: Int[0, 1]` (secret) and `l: Int[0, 1]` (public output), population `vaults` with universe `{v}`, one operation `step(i: Int[0, 1])` with frame `modifies [l]` and no precondition, and initial snapshots `(h, l) = (0, 0)` and `(1, 0)`. The leaky model's post clause is `self.l = (i + self.h) mod 2`; the secure model's is `self.l = i`.

For HB-08, submit the checked item to negotiation and record the disposition
before engine selection. For HB-14 through HB-18, bind `ep` to
`filament.temporal.event-position.false-extension/v1`, use the secure vault
with the sole initial state `(1, 0)` unless specified, and run the negotiated
item to completion. Record its form, extent and verdict. Replay each witness,
trap and refutation under the same profile. Round-trip the native evidence
through the canonical reader and compare the bytes. Check each mutation
below against a fresh copy.

## Vectors

| Vector | Input | Expected result |
| --- | --- | --- |
| HB-01 | `hyper NonInterference using inf over behaviours (v: V::Vault) forall trace a of V forall trace b of V match { a.step.op = b.step.op and a.step.Vault::step.i = b.step.Vault::step.i } { always holds(v.l @ a = v.l @ b) }` | admitted; two variables over alias `V`; one instance, key `v` |
| HB-02 | a clause over aliases `S` and `N` with parameters `(d: S::Device, e: N::Device)` and universes of 2 and 3 keys, each key admitted by a member record of an initial state | admitted; 6 instances over the product of the admitted keys |
| HB-03 | HB-01 with `forall trace a` (no `of`) | `unsupported_construct`/`expression-form` at the quantifier |
| HB-04 | `hyper H using inf over t in Q bounded 4 forall trace a of V { true }` | `unsupported_construct`/`expression-form` at the quantifier |
| HB-05 | a body read `v.l` with no `@` | `ill_typed` at the read |
| HB-06 | a body read `d.used @ n` where `n` ranges over a model that does not declare `Device::used` of `d`'s model | `ill_typed` at the read |
| HB-07 | a match conjunct `v.l @ a = 0` | `unsupported_construct`/`expression-form` at the read |
| HB-08 | HB-01 under `filament.temporal.fixed-sample.false-extension/v1` with `always[0,3]` in place of `always` | `unsupported`, `unsupported_projection`/`unsupported-requested-capability` |
| HB-09 | `align skip { V::Vault::mix, V::Vault::mix }`; `align skip { W::T::op }` with `W` unbound; `align skip { }` | each refused `unsupported_construct`/`expression-form` at the entry or list |
| HB-10 | an `align skip` clause whose variable carries `fair weak V::Vault::step;` | `unsupported_construct`/`expression-form` at the constraint |
| HB-11 | `relation Det using v over (x: V::Vault::step, y: V::Vault::step) { (pre(x.self.l) = pre(y.self.l) and x.i = y.i) implies x.self.l = y.self.l }` | admitted; two executions of `V::Vault::step` |
| HB-12 | a relation whose execution bindings name a declared trace population | FR-191's finite reading |
| HB-13 | HB-02 with one key of the 3-key universe (parameter `e`) admitted by no member record of any initial state, every key of the 2-key universe (parameter `d`) admitted | admitted; 2 × 2 = 4 instances over the product of the admitted keys; the excluded keys, taken per parameter as FR-361 defines them, are none for `d` and the one unadmitted key for `e` |
| HB-14 | HB-01 using `ep` with `always[0,2]` in place of `always` | bounded HP-2, `proved`, `closed-scope`. Each trace covers positions 0 to 2. Matched inputs give equal outputs at both steps. |
| HB-15 | HB-14 with `step` enabled only when `self.l = 0` | `refuted`, `decisive-counterexample`. Both traces taking `step(1)` end at 1. At 2 the equality atom is false. Repeating the equal terminal states would incorrectly prove the clause. Replacing the atom with `true` gives `proved`. |
| HB-16 | HB-14 with both initial snapshots and `step` enabled only when `self.h = 1 or self.l = 0`. Inspect `a` from `(0, 0)` taking `step(1)` and `b` from `(1, 0)` taking `step(1)` twice. | `refuted`. The pair matches at 1. At 2 both match conjuncts reading `a` are skipped and the equality atom is false. Add `forall trace c of V` and the conjunct `b.step.Vault::step.i = c.step.Vault::step.i`. With `c` from `(1, 0)` taking `step(1)` then `step(0)`, that conjunct excludes this triple at 2. |
| HB-17 | `hyper Saves using ep over behaviours (v: V::Vault) forall trace a of V exists trace b of V { always[0,2] holds(v.l @ a = v.l @ b) }` | bounded HP-3, `proved`, `closed-scope`. Each universal path has a completion with identical inputs. Replacing `=` with `!=` makes every completion fail at position 0 and settles `refuted`, `decisive-counterexample`. |
| HB-18 | `hyper Possible using ep over behaviours (v: V::Vault) exists trace b of V { eventually[0,2] holds(v.l @ b = 1) }` | bounded HP-5, `proved`, `decisive-witness`. A closed witness has three positions with inputs 0 then 1. With `v.h @ b = 0` as the predicate, no path satisfies it and a trap at the sole initial state settles `refuted`, `closed-scope`. |

## Expected Results

Every admitted vector binds exactly its aliases, variables, instances and
fairness sets. HB-08 settles unsupported at negotiation without an engine run.
The closed cases reproduce their verdicts without a loop or terminal stutter.
Every source refusal reports its specified location.

### Native event-position evidence

- HB-15's refutation carries `type` `hyper-counterexample`, `kind` `closed`,
  `instance` `[{"parameter":"v","key":{"type":"string","value":"v"}}]`
  and `traces` for `a` then `b`, both with alias `V` and initial index
  `"0"`. The traces ending after `step(1)` replay without a terminal stutter.
- HB-17's refutation carries the same instance, only the `a` trace with
  two steps and `trace_position` `"0"`. The reader accepts `a` alone and
  replay exhausts the completions. Adding a trace for `b` or replacing `a`
  with `b` refuses `invalid_runtime_input`/`invalid-value` before replay.
  Removing the last step of `a` leaves an enabled state and replay refuses the
  shortened trace. Changing only `trace_position` to `"1"` gives
  `replay-parity`. Adding `position` or `loop_entry` fails the shape check.
- HB-18's proof carries an array of one `graph-evidence` witness with
  `instance` `{"type":"instance","parameter":"v","key":<typed reference to v>}`.
  Its sole `paths` entry has `source` `{"type":"explored"}` and a
  `model-path` with `initial` `"0"` and two steps. The refutation instead
  carries one `graph-evidence` trap with that instance and
  `stem` `{"type":"model-path","initial":"0","steps":[]}`. Both reproduce.
  Adding `loop_entry` to the witness entry fails the shape check, as does
  removing it from an infinite-trace single-existential witness.
