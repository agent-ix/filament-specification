---
id: FR-817
title: "Request a TLA+ or Lean export and write its outcome and file"
type: FR
relationships:
  - target: ix://agent-ix/filament-specification/FR-651
    type: specifies
  - target: ix://agent-ix/filament-specification/FR-120
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-301
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-461
    type: depends_on
  - target: ix://agent-ix/filament-specification/FR-299
    type: depends_on
---

# FR-817: Request a TLA+ or Lean export and write its outcome and file

## Description

When a caller asks for a TLA+ or Lean export, through the lifecycle API, a
`native-run/1` request's `export` member or the CLI verb `export`, the
coordinator SHALL read one export request strictly, write one export outcome
document, and, when an output file is named, write the target file only when
a package was assembled, never over an existing file, with the exit code of
FR-301's catalog.

### Decision: the export request is a run request member

The CLI verb's operand is the same `native-run/1` request file that names
the program, its models and its sources for every other run, with the export
request as its `export` member. A separate export document would repeat the
program, model and source selection that the run request already owns, and
would need its own reader for them. One request file then serves the library
call, the CLI verb and repeated runs.

### Decision: the language writes the file

The language implementation writes the target file, as it writes a compiled
package for a compile request's `output` member. The CLI passes the path it
was given and writes no target bytes of its own. One writer owns the
never-overwrite rule and the no-partial-file rule, so the request member and
the CLI option produce byte-identical files.

### Decision: the outcome reports no exploration of its own

An export maps the checked package to target text; it explores no states.
The outcome therefore carries no native state count or verdict. When an
observer model checker runs, its `reachable_states` and `verdict` are the
tool's report. The qualification of FR-818 compares them with the language's
own explicit-state exploration of the same model, which is a separate
analysis run, so an export never runs an exploration as a side effect and its
cost is bounded by the export limits alone.

## Inputs

A `native-run/1` request whose `export` member is the export request below,
and the checked package that request's program compiles to.

## Outputs

An export outcome document and, when an output file is named and a package
was assembled, the target file.

## Behavior

### Request

The export request is the `export` member of a `native-run/1` request:

```json
{
  "format": "native-run/1",
  "request": {
    "models": [{"format": "semantic-ir/2.0.0", "source": {"file": "counter.json", "authority": "agent-ix", "identity": "example/counter", "document": "Counter", "formal_revision": 1}}],
    "program": {"source": {"file": "counter.native", "authority": "agent-ix", "identity": "example/counter-unit", "document": "Counter", "formal_revision": 1}},
    "export": {
      "profile": "filament.output.tla2/v1",
      "target_family": "tla",
      "obligations": ["Bounded"],
      "minimum_fidelity": "conditional",
      "observer": null,
      "initial": "counter-0.json",
      "limits": {"export.output_bytes": 16777216},
      "output": {"file": "counter.tla"}
    }
  }
}
```

- `profile` selects the FR-297 profile; `target_family` (optional) must
  match it (FR-297-AC-5); `obligations` names the requested obligations in
  order, each once; `minimum_fidelity` (optional, default `conditional`) is
  FR-811's floor; `observer` (optional) selects a structural observer
  (`sany`, `tlc`, `apalache`, `lean`) run on the assembled package. A
  well-formed `observer` that the implementation cannot run SHALL settle the
  request `refused` with `unsupported_projection`/
  `unsupported-requested-capability` naming the observer (no backend for it
  is built) or `unsupported_projection`/`tool-unavailable` naming the
  observer and its tool (the backend is built and the host lacks the tool),
  at `/request/export/observer`, exit `21`, with no package, no target text
  and no file. The member is valid, so this is never an admission refusal;
  and the export never assembles without the observer it was asked for, so a
  caller who asked for an observer gets its result or a refusal naming it.
- `obligations` SHALL hold at least one name, because FR-120's obligation
  set is nonempty. An absent member refuses `invalid_runtime_input`/
  `missing-member`, and an empty array refuses `invalid-value`, at
  `/request/export/obligations`, exit `20`. No value of the member means
  "every obligation". A caller who wants every clause names each one, so
  the record set is always the one the request states and nothing else can
  supply an omitted selection (FR-120-AC-3).
- Each name SHALL be the declared name of one obligation of the program:
  an `invariant` state clause, or a `temporal`, state-graph, `hyper` or
  `relation` clause, whatever its subject (a state model, a timed model, a
  hybrid or a protocol). For example, `"SlowEnough"` names
  `temporal SlowEnough ... over (h: Braking)`, and its record carries
  FR-651's hybrid fidelity. A `pre`, `post` or `constraint` clause is read
  into its operation (FR-812) or its search (FR-382) and is not an
  obligation. A name that names no obligation of the program, one of those
  clauses included, gets a `refused` record at its request position with
  the cause `not-an-obligation{name}` (FR-651 "Fidelity", FR-651-AC-4).
- `initial` (optional) names a `filament.state.snapshot/v1` document,
  resolved against the request file's directory, whose state the target's
  `Init` states (FR-812). Without it, `Init` states the model's declared
  initial constraints, as FR-812 defines them: a hybrid's `hybrid-initial`
  entries, and for a state model, which declares none, its well-typedness
  `TypeOK`.
- `limits` (optional) holds export limits by their FR-461 setting names.
  The export limits SHALL be FR-461 limits with the stage name `export`:
  `export.output_bytes` (FR-461 Behavior 2, the bytes of the target text),
  `export.nodes` (nodes of the dependency closures read) and
  `export.steps` (one per distinct node classified and per export definition
  written). Each is an unsigned integer used as given. An absent limit takes its published
  default: `export.output_bytes` 16777216 bytes, `export.nodes` 100000 nodes
  and `export.steps` 16777216 steps. A denied charge stops the export
  `incomplete` naming the limit, with no package.
- The export SHALL count `export.nodes` and `export.steps` over the
  union of the requested obligations' dependency closures (FR-811): one
  `export.nodes` unit and one `export.steps` unit per distinct node,
  charged when classification first reads it, so a node that several
  closures share is charged once; the `export.nodes` charge of a node comes
  before its `export.steps` charge. A node is read and mapped once
  however many obligations read it.
- Writing target text SHALL charge one `export.steps` unit before each
  top-level export definition it writes, alongside `export.output_bytes`
  for the output bytes. The count includes generated helpers, structural
  definitions, and a separately emitted TLA+ `VARIABLES` statement as one
  definition. When a TLA+ export emits the conditional prelude for an
  uninitialized object, its `CONSTANTS` declaration is one export definition,
  each `ASSUME` declaration is one export definition, and its `VARIABLES`
  declaration is one export definition. These statements are charged
  separately even when the prelude is contiguous. A recursive group written
  as one block counts once. The module or namespace header and footer,
  imports, comments and individual lines inside a definition are outside this
  definition count.
- **Protocol subject inputs.** `protocols` (optional) is an array of
  protocol bindings, each exactly the protocol binding `{protocol, over,
  roles, capacities}` that FR-520's `subject.protocol` member carries, with
  FR-520's schema and validation (closed, `over` required, `roles` binding
  each static role on a model type, `capacities` FR-785's capacity binding),
  at most one per protocol; and `universes` (optional) is FR-520's `subject`
  `universes` member, the universe of each replicated role's population.
  They are the inputs an analyze request carries for a protocol subject and
  FR-813 "Protocol subjects" binds the exported subject by them; nothing in
  them is export-specific. A static role on a model type with no binding
  refuses `invalid_runtime_input`/`wrong-role-mapping` naming the role, and
  a supplied binding for a role on a whole model refuses the same way, as
  FR-425 states; a replicated role whose population has no universe refuses
  `invalid_runtime_input`/`invalid-value` naming the role, exactly as the
  analyze request refuses it. Each refusal is at its member's
  pointer under `/request/export`, before classification.
- `output` (optional) is a closed record `{"file": P}`, `P` a non-empty path
  of the target file to create, resolved against the request file's
  directory.
- A malformed member refuses `invalid_runtime_input` at its pointer with
  FR-805's causes; an unknown `limits` name refuses at its pointer naming
  the setting; a family mismatch, an unknown profile or a duplicate
  obligation refuses as FR-120-AC-2 states.

### Outcome document

```json
{
  "format": "filament.export-outcome/v1",
  "mapping_profile_id": "filament.output.tla2/v1",
  "target_family": "tla",
  "module": "M_Counter",
  "status": "assembled",
  "records": [ {"obligation": "Bounded", "disposition": "preserved", "conditions": [], "causes": [], "regions": [[120, 188]]} ],
  "package": {
    "source_package": {"identity": "example/counter-unit", "version": "1"},
    "target_profile": "filament.output.tla2/v1",
    "generator": {"identity": "<generator>", "version": "<semantic version>"},
    "limits": {"export.output_bytes": 16777216, "export.nodes": 100000, "export.steps": 16777216}
  },
  "target_text": "---- MODULE M_Counter ----\n...",
  "name_map": [ {"name": "op_inc", "node": "<NodeId>", "region": [10, 40]},
                {"name": "p_n", "node": "<NodeId>", "region": [17, 27], "binding": "<NodeId>"} ],
  "observer": null,
  "output": {"path": "counter.tla", "bytes_written": 1234}
}
```

- `status` is `assembled`, `refused` (with an observer the implementation
  cannot run, a construct this build does not lower, or FR-811's
  `below-fidelity-floor`) or `incomplete` (with the limit).
- `records` are FR-298 records in request order; `target_text` and
  `name_map` are present only when `assembled`.
- A `name_map` entry is `{name, node, region}`, `region` the FR-203 half-open
  byte region of the named node, and the entry of a bound name or of a field
  (`fld_`) or enum member (`e_`) name (FR-814) also carries `binding`, the
  node id of the construct that introduces the binder or of the owner that
  declares the member: one entry per binding site or declaring owner, in FR-814's order (by `name`, then
  `binding`). An entry of any other name carries no `binding`. A consumer keys a
  bound name by `(name, binding)` and every other name by `name`.
- `cause` is present exactly when `status` is `incomplete`. It is FR-331's
  `limit-reached{limit, value, setting}`, as every limit stop of FR-801 and
  FR-805 spells it: `limit` the counter (`output_bytes`, `nodes` or
  `steps`), `value` its effective bound and `setting` its FR-461 name
  (`export.output_bytes`, `export.nodes` or `export.steps`). An
  `incomplete` outcome's `records` is `[]` at every limit stop. A stop
  during classification leaves the record set incomplete; a stop while the
  text is written leaves no package and no text, and FR-298 records are the
  per-obligation part of FR-299's package key and claim regions of that
  text, so they describe nothing that exists. Either way the caller raises
  the named limit and reruns. A caller reads from `cause` alone
  which setting to raise and from what value.
- `refusal` is present exactly when `status` is `refused`, and absent on
  every other status, so a caller reads why the export refused from one
  member. It is a closed object in one of three shapes:
  - a construct this build does not lower (below): `{"code":
    "unimplemented_capability", "cause": "unimplemented-meaning",
    "capability": C, "target": F, "construct": K, "node": N, "locus": L}`,
    `F` the family (`tla` or `lean`), `K` the construct's
    `node_tag`/`semantic_form`, `N` its node id, `L` its FR-203 source
    region or `null`, and `C` the text `export:` + `F` + `:` + `K`;
  - an observer the implementation cannot run: `{"code":
    "unsupported_projection", "cause": "unsupported-requested-capability",
    "capability": "observer", "observer": O, "reason": R, "details":
    {"path": "/request/export/observer"}}`, `O` the requested observer as
    given and `R` a non-empty display string. `capability` names the kind of
    capability missing, so a caller tells a missing observer backend from
    any other missing capability by that member and never by `reason`. A
    host whose observer backend is built but whose tool is absent writes
    the same shape with `cause` `tool-unavailable` and the member `tool`
    naming the tool after `observer`;
  - a request below its floor: `{"code": "unsupported_projection", "cause":
    "below-fidelity-floor", "failing": [F...]}`, `failing` every FR-298
    record that fails the floor, in record order, each exactly as `records`
    carries it (obligation, disposition and causes), as FR-811 lists them.

  An admission refusal writes no export outcome; it is the FR-301 outcome
  document's diagnostic at the member's pointer. The outcome document's
  diagnostic of a `refused` export carries the same `code`, `cause` and,
  when present, `details` as `refusal`; for the first shape its FR-272
  `capability` payload is `C`.
- **A construct this build does not lower.** When classification meets a
  construct of an obligation's closure that FR-811's table marks
  `preserved` or `conditional` for the selected target and that the
  implementation's mapper does not lower, the export SHALL stop `refused`
  with the first shape above, naming the first such construct in node
  order, category unsupported, exit `21`, with no package, no
  `target_text` and no file. The source is valid and the target can state
  the construct, so this is neither `target-unrepresentable` (FR-811) nor a
  record: it is FR-272's `unimplemented_capability`/`unimplemented-meaning`,
  the cause of valid complete-V1 meaning the selected producer does not
  implement. It is never a mapper failure (exit `30`), which stays the
  outcome of a mapper that breaks its own invariant, such as one that
  writes no definition for a node it lowered (FR-811).
- **Admission of the program and package.** A refusal that compiling the
  request's program or admitting its checked package returns
  (`invalid_package`, `resource_exhausted`, `missing_import`, or any other
  FR-271 code) SHALL be the export's result with that refusal's own `code`,
  `cause`, payload and locus, under that refusal's own category and exit,
  as the same request's compile would report it; the export never rewrites
  it into a mapper failure or into text that hides the cause.
- `package` is present only when `assembled`. It is a compact descriptor:
  the source package reference (identity and version),
  the exact target profile, the generator identity and semantic version, and
  the admitted export limits, every one of the three named with its
  effective value. FR-299's complete package key is this member together with
  the outcome's `records` in order and the exact UTF-8 bytes of `target_text`.
  The descriptor carries no digest, path or timestamp, so
  equal admitted requests give equal `package` members (FR-299-AC-3), and an
  evidence intake SHALL NOT treat equality of this member alone as equality
  of assembled exports or as authority for a target result (FR-815).
- `observer` is present when an observer ran: `{tool, version, outcome,
  messages}`, and, for a model checker, `reachable_states` (the tool's
  distinct-state count) and `verdict` (`holds` or `violated`); it never
  changes a record.
- `output` is present exactly when an output file was named. `path` is the
  path as the caller gave it; `bytes_written` is the number of target bytes
  written, which equals the length of `target_text` when the file was
  written and is `0` when no file was written.

### The CLI verb

`export <request> [--output <file>]` SHALL run the export of the request's
`export` member and write FR-301's outcome document, with operation
`export`, to standard output; in machine mode that document's result holds
the export outcome document unchanged.

- `--output <file>` names the target file, resolved against the working
  directory. The CLI hands the path to the language implementation as the
  request override of the `output` member and writes no target bytes of its
  own. The option and the request's `output` member write byte-identical
  files.
- The target file SHALL be written only when `status` is `assembled`, only
  after the package is assembled, with no partial file on any failure;
  otherwise no file is written.
- When a file or directory already exists at the path, the export SHALL
  refuse `invalid-request` naming the path, exit `20`, with no stage
  reached, and leave the path untouched.
- A request carrying an `output` member while `--output` is given SHALL
  refuse `invalid-request` naming `output` and `--output`, exit `20`, and
  write no file.
- `--limit <name>=<value>` SHALL set an export limit, and the compile
  settings of the program the request compiles, through the FR-461 settings
  operation; a setting given both there and in the request's `limits`
  refuses `invalid-request` naming `limits` and the setting, exit `20`.
- Exits: `assembled` `0`; admission refusal `20`, or the program or
  package refusal's own exit (above); an observer the
  implementation cannot run `21` (unsupported); a construct this build does
  not lower `21` (unsupported); `below-fidelity-floor`
  `21` (unsupported); `incomplete` `22`; a mapper failure `30`; an output
  failure `30`. An output failure is an admitted, assembled export whose
  named target file cannot be written (a missing parent directory, a denied
  permission, a full device): no file or partial file is left, the FR-301
  outcome document carries one diagnostic with `code` and `cause`
  `output-failure` (FR-271, FR-272), its category is internal-failure and its `last_stage`
  is the greatest stage the export reached, not `null`, because the
  program was checked and only the write failed. A file or directory found
  already at the path stays the admission refusal above, exit `20`, so a
  caller tells a path conflict from a write failure by the code.
- When several stops could apply, the export SHALL report the first one
  in the order it works. First comes admission (exit `20`). Next comes the
  observer: a selected observer the implementation cannot run refuses
  (exit `21`) before any node is classified or charged, because no package
  the request can accept will be produced. Next comes
  classification, which charges `export.nodes` and `export.steps` for
  each node it classifies. A denied charge there stops `incomplete` (exit
  `22`), because the floor cannot be decided over a partial set of records.
  A construct this build does not lower stops classification at its node
  (exit `21`), after the charges of the nodes classified before it.
  Next is the fidelity floor over the complete records (exit `21`). Last is
  writing the text, which charges `export.output_bytes` and
  `export.steps` for each definition it writes (exit `22`). A request below
  its floor therefore refuses `below-fidelity-floor` whatever its
  `export.output_bytes`: a refused request writes no target bytes (FR-811),
  so it has none to charge. The order also agrees with FR-301's severity
  ordering, which ranks `21` above `22`, so a caller that ran two checks
  separately would see the same code.

`export --evidence <request>` SHALL read a `native-run/1` request carrying
an `export_evidence` member and settle each named obligation as FR-815
states, writing FR-301's outcome document with operation `export` and one
item per settled obligation carrying its FR-331 terminal record. It takes no
other operand, and `--evidence` with `--output` refuses `invalid-request`
naming both, exit `20`, before any stage runs.

### Binding evidence to the assembled export

An `export_evidence` selection SHALL bind a target result to a complete
FR-299 package re-derived from the run request's admitted program and models.
The caller's `package` is the compact descriptor above, used as a staleness
assertion. Caller-supplied target text, records or name maps SHALL NOT replace
the re-derived values.

The selection SHALL admit a nested `export` object containing the original
export request. The ordinary export request reader SHALL read it, including
the complete ordered `obligations`, `initial`, `protocols`, `universes` and
effective `limits`. Referenced documents are resolved and admitted as for an
ordinary export, so changing document contents at an unchanged path changes
the re-derivation when those contents affect the export. A nested request
with `output` or `observer` SHALL refuse `invalid_runtime_input`/`invalid-value`
at that member: re-derivation writes no file and runs no observer. Its profile
SHALL match the evidence tool's profile, and its obligation list SHALL contain
the evidence obligation. Re-derivation uses the fidelity floor `any`; the
selected obligation's record must still be `preserved` or `conditional` for
FR-815 to permit evidence.

When the nested `export` is absent, the selection SHALL re-derive exactly the
default export of the one evidence obligation: the tool's profile
(`filament.output.lean4/v1` for Lean and `filament.output.tla2/v1` for the
TLA+ tools), default export limits, no supplied `initial`, `protocols` or
`universes`, and fidelity floor `any`. It SHALL NOT recover omitted inputs
from the compact descriptor or from caller target text. A caller retaining
a non-default export supplies its original selections in the nested object,
with `output` and `observer` removed.

Before settling any target result, intake SHALL compare the supplied compact
descriptor with the re-derived descriptor and validate the result against
the re-derived target bytes and selected record, using its re-derived name
map for native counterexample replay. A descriptor mismatch makes the
evidence inapplicable. Descriptor equality alone settles nothing: a proof or
tool result checked for another target text SHALL NOT be reused without
checking it against this re-derived text under FR-815. A re-derivation that
refuses or is incomplete yields that outcome and no settled evidence.

## Acceptance Criteria

| ID | Criteria | Verification |
| --- | --- | --- |
| FR-817-AC-1 | `export <request> --output m.tla` over the counter request (operation `inc`, state clause `value <= 5`) writes `M_<package>.tla` text to `m.tla`, an outcome with `status` `assembled`, one `preserved` record with its regions, a name map and `output` `{"path": "m.tla", "bytes_written": N}` with `N` the length of `target_text`, and exits `0`; the same request carrying `output` `{"file": "m.tla"}` and no option writes a byte-identical file. | Test (TC-1976) |
| FR-817-AC-2 | The same command with `m.tla` already present refuses `invalid-request` naming the path, exits `20` and leaves the file byte-identical; the request carrying an `output` member with `--output` given refuses naming `output` and `--output`, exits `20` and writes neither file. | Test (TC-1976) |
| FR-817-AC-3 | A request below its fidelity floor exits `21`, writes no file, and its outcome lists the failing records' causes. | Test (TC-1976) |
| FR-817-AC-4 | `limits` `{"export.output_bytes": 1}` stops the export `incomplete` naming `export.output_bytes`, exits `22` and writes no file; the request without that entry and with `--limit export.output_bytes=1` stops the same way; with `--limit export.output_bytes=16777216` it assembles; the entry and the option together refuse naming `limits` and `export.output_bytes`, exit `20`. | Test (TC-1976) |
| FR-817-AC-5 | A request whose `target_family` is `tla` and whose profile is `filament.output.lean4/v1` refuses with no `target_text`, exit `20`. | Test (TC-1976) |
| FR-817-AC-6 | The `package` member of the counter export holds exactly `source_package` (identity and version), `target_profile`, `generator` (identity and version) and `limits` with the three export settings at their defaults; two exports of the same request give equal `package` members, and an export under a different `export.nodes` gives a different one. | Test (TC-2020) |
| FR-817-AC-7 | `export --evidence <request>` over an evidence request naming the counter export's `package` and `Bounded`, with the original export request nested as `export` without `observer` or `output`, writes an outcome document with operation `export` and one item for `Bounded`; `export --evidence <request> --output m.tla` refuses naming `--evidence` and `--output`, exit `20`, and writes no file. | Test (TC-2020) |
| FR-817-AC-8 | The counter request with `obligations` `[]` refuses `invalid_runtime_input`/`invalid-value` at `/request/export/obligations`, exit `20`. Without the member, it refuses `missing-member` at the same pointer. Neither writes `target_text`. | Test (TC-2032) |
| FR-817-AC-9 | `obligations` `["SlowEnough"]` over the `Braking` unit gives one record whose obligation is `SlowEnough`. `["CanInc", "Bounded", "Nope"]` over the counter gives three records in that order: `CanInc` and `Nope` are `refused` with `not-an-obligation{name}`, `Bounded` is `preserved`, and the request exits `21` under the default floor. | Test (TC-2032) |
| FR-817-AC-10 | `SlowEnough` over `Braking` under the default floor with `limits` `{"export.output_bytes": 1}` refuses `below-fidelity-floor`, exit `21`. The counter's `Bounded` under the same limit stops `incomplete` naming `export.output_bytes`, exit `22`. `SlowEnough` with `{"export.nodes": 1}` stops `incomplete` naming `export.nodes`, exit `22`. | Test (TC-2032) |
| FR-817-AC-11 | The counter export under `{"export.steps": 1}` stops `incomplete` with `records` `[]` and `cause` `limit-reached{limit: steps, value: 1, setting: export.steps}`, exit `22`. Under `{"export.nodes": 1, "export.steps": 1}` its `cause` is `limit-reached{limit: nodes, value: 1, setting: export.nodes}`. If the counter export classifies C distinct nodes and writes N export definitions, the step bound C + N assembles and C + N - 1 stops with the same typed step-limit cause naming the effective bound and with no package or target text. For the TLA+ export of the counter's no-initial temporal clause, N counts the conditional prelude's `CONSTANTS` declaration, each `ASSUME` declaration and `VARIABLES` declaration separately, even though those statements are contiguous. | Test (TC-2040) |
| FR-817-AC-12 | For two invariants over one state model, the least `export.nodes` under which the export of both is not `incomplete` is less than the sum of the least values for each alone, and at least the greater of them. | Test (TC-2040) |
| FR-817-AC-13 | `SlowEnough` over `Braking` under `minimum_fidelity` `any` with `observer` `tlc` and `output` `{"file": "m.tla"}`, in an implementation with no TLC backend, settles `refused` with `unsupported_projection`/`unsupported-requested-capability` naming `tlc`, exit `21`, with no `target_text`, no `package` and no `m.tla`; the same request with `observer` `tlc` and `limits` `{"export.nodes": 1}` refuses the same way, exit `21`, not `incomplete`; without `observer` it assembles, exit `0`. | Test (TC-2040) |
| FR-817-AC-14 | `SlowEnough` over `Braking` under `minimum_fidelity` `any` with `observer` `tlc`, where the implementation has no TLC backend, writes `status` `refused` and `refusal` with exactly `code` `unsupported_projection`, `cause` `unsupported-requested-capability`, `capability` `observer`, `observer` `tlc`, a non-empty `reason` and `details` `{"path": "/request/export/observer"}`, exit `21`; `SlowEnough` under the default floor writes `refusal` with exactly `code` `unsupported_projection`, `cause` `below-fidelity-floor` and `failing` the one failing record as `records` carries it, exit `21`; an `assembled` and an `incomplete` outcome have no `refusal` member. | Test (TC-2047) |
| FR-817-AC-15 | The same export under `any` with `output` `{"file": "missing-directory/m.tla"}`, whose parent directory does not exist, exits `30` with category internal-failure, one diagnostic with `code` and `cause` `output-failure`, `last_stage` the stage the export reached (S4 for an export of a checked package), and no file or directory created; with `m.tla` already present at the path it refuses `invalid-request`, exit `20`. | Test (TC-2047) |
| FR-817-AC-16 | In an implementation whose mapper does not lower clauses over protocol subjects, exporting a temporal clause that a protocol requires on an `origin` row settles `status` `refused` with `refusal` exactly `{"code": "unimplemented_capability", "cause": "unimplemented-meaning", "capability": C, "target": "tla", "construct": K, "node": N, "locus": L}`, `K` the protocol clause node's `node_tag`/`semantic_form`, `C` the text `export:tla:` followed by `K`, `N` its node id and `L` its region or `null`, exit `21`, with no `target_text`, no `package` and no file; the outcome diagnostic carries the same `code`, `cause` and `capability`. Under `minimum_fidelity` `any` the result is the same, and under `export.nodes` `N - 1`, with `N` the number of nodes classification charges up to and including the protocol clause node, the export stops `incomplete`, exit `22`. No such export exits `30`. | Test (TC-2047) |
| FR-817-AC-17 | An export whose program compiles to a checked package that admission refuses `invalid_package`, and one whose import is missing (`missing_import`), each write the outcome diagnostic with that code, its own cause, payload and locus, and exit with the exit the same request's compile gives, not `30`; no diagnostic text of either is a generic mapper message in place of the cause. | Test (TC-2047) |
| FR-817-AC-18 | An export of a clause required by `Hand` (FR-813-AC-12) whose `protocols` member holds `{"protocol": "Hand", "over": O, "roles": {}}` assembles with `pr_Hand_over` fixed to `O`'s key; the same binding with an unknown member, or without `over`, refuses `invalid_runtime_input` at its pointer under `/request/export/protocols`, exit `20`, as FR-520 refuses it; a binding that supplies `a` (a role on a whole model) refuses `wrong-role-mapping` naming `a`; a protocol with a static role on a model type and no binding refuses `wrong-role-mapping` naming that role; a protocol with a replicated role and no `universes` entry for its population refuses `invalid_runtime_input`/`invalid-value` naming the role, as the analyze request refuses it. | Test (TC-2047) |
| FR-817-AC-19 | An `assembled` export of FR-814-AC-11's model writes a `name_map` whose entries are in ascending `(name, binding)` order, an entry with no `binding` first among equal names; every `p_`, `a_`, `x_`, `o_`, `w_`, `fld_` and `e_` entry carries `binding`, the two `p_a` entries differing in `binding` and `node`, as do the two `fld_total` entries; no entry of a name of any other class carries `binding`; and no two entries share both `name` and `binding`. The two exports of one request give byte-equal `name_map` members. | Test (TC-1976) |
| FR-817-AC-20 | Evidence with a nested original export re-derives byte-identical target text, ordered records and name map to that ordinary export, including its initial snapshot, protocol bindings, universes and ordered obligations; no output file is written and no observer runs. Changing one of those inputs while retaining an equal compact `package` causes the result checker to check the newly re-derived text, never reuse the previous target verdict from descriptor equality. | Test |
| FR-817-AC-21 | Evidence without a nested `export` re-derives the tool-profile default export of its one named obligation with default limits and no supplied initial snapshot, protocols or universes, even when its compact `package` also equals a non-default export's descriptor. Evidence with a nested `output` or `observer` refuses `invalid_runtime_input`/`invalid-value` at that member, with no file or observer run. | Test |

## Dependencies

- [FR-120](FR-120-select-output-mapping-profile.md),
  [FR-301](../tooling/FR-301-expose-complete-cli.md),
  [FR-461](../foundation/FR-461-name-the-limit-value-and-setting.md),
  [FR-811](FR-811-classify-every-construct-an-export-reads.md),
  [FR-299](../../objects/output-mapping/FR-299-generated-output-package.md)
  (the package key the `package` member carries),
  [FR-815](FR-815-state-what-an-exported-proof-certifies.md) (evidence over an
  export).
