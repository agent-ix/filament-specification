---
id: AD-006
title: "Domain model declared in spec artifacts"
type: ArchitectureDescription
status: accepted
owner: quire-agent-a
system: native Filament V1 model and state semantics
relationships:
  - target: ix://agent-ix/filament-specification/AD-001
    type: references
  - target: ix://agent-ix/filament-specification/AD-005
    type: references
  - target: ix://agent-ix/filament-core-data/FR-097
    type: references
  - target: ix://agent-ix/filament-core-data/FR-016
    type: references
---

# Domain model declared in spec artifacts

## System Boundary

Filament is a typed formal specification language. A spec's domain model, such as
`Order`, `Customer` and their relationships and operations, is declared in the
spec's own artifacts. Filament reads those declarations, types them and checks
them. S3 owns that model view and the runtime state environments bound to it.

### Object types and instances

| Layer | Example | Defined where | Defined how often |
| --- | --- | --- | --- |
| Object type | `entity`, `domain`, `aggregate_root`, `value_object` | An FCD-based module (TypeSpec, manifest, skeleton) | Once, for every spec |
| Domain object | `Order`, `Customer` | One artifact in the spec, `object: entity` | Once per domain object |

- An object type fixes the shape of a document: its frontmatter, sections,
  table columns and fences.
- A domain object is an instance of an object type. Declaring `Customer` means
  authoring one `entity` artifact. No type, schema, TypeSpec or other record is
  written for it.
- FCD types documents and generates native Rust, TypeScript and Python types
  for both layers: artifact types and object types from their module, and
  domain objects from the domain package. Filament owns the meaning of the
  domain model the artifacts declare.

```markdown
---
id: Customer
title: "Customer account"
type: entity
object: entity
---
# [Customer] Customer account

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| customer_id | UUID | 1..1 | identity |
| email | String | 1..1 | minLength: 3 |
```

## Views

```mermaid
flowchart TD
  A[Spec artifacts: object entity, domain, ...] --> X[quire-rs semantic extraction]
  X --> L[FCD extraction-frontend lift]
  L --> D[Domain package: semantic IR]
  D --> I[FSL model intake]
  I --> M[Internal structural model view and original inventory]
  M --> CF[Source resolution and checked-fact admission]
  CF --> CV[Exhaustive conformance and dispatch]
  CV --> V[Validated checked-package authority]
  S[Typed runtime state and anchors] --> B[State binder]
  V --> B
  B --> E[State and graph evaluator]
  E --> R[Value, violation, incomplete or refusal]
  D --> G[Generated Rust, TypeScript and Python types]
```

1. **Extraction.** `quire_rs::semantic::extract_semantic` reads each artifact
   under the module manifest's `semantic:` and `body_extraction` blocks. It
   yields field, relationship, operation and clause declarations with source
   spans. quire-rs is the only parser of spec artifacts.
2. **Lift.** FCD `extraction-frontend` lowers the extracted declarations of one
   spec package into a semantic IR 2.0.0 document: the **domain package**.
   Each type definition names its module-qualified kind, and the document
   embeds each kind's construct with its Filament meaning id. The
   lowering is deterministic and serialized with RFC 8785.
3. **Intake.** FSL admits the domain package supplied under a selected identity, records its identity in the package lock,
   and builds Filament model declarations from its IR nodes. It checks every model rule in
   this document. A domain package that fails a rule refuses with a located
   diagnostic that retains the node's IR identity and `origin`.
4. **Consumers.** FCD code generation reads the same domain package and emits
   Rust, TypeScript and Python types. Those types and Filament's formal model
   therefore describe the same `Order`, which is what lets a proof over
   generated code cite a Filament clause.

## Model features

Each feature is declared in an artifact. It is carried by one extraction rule
in quire-rs, one member of the semantic IR and one manifest section in the
object type's module. Filament gives it meaning.

| Feature | Declared in the artifact | Semantic IR member | Filament meaning |
| --- | --- | --- | --- |
| Fields | `## Properties` rows: `Field`, `Type`, `Multiplicity`, `Constraints` | `TypeDefinition.fields[]` with `typeRef`, `multiplicity`, `presence` | Typed attributes with checked bounds |
| Presence | `Presence` column (`required`, `optional`) | `Field.presence` | Absent versus empty stay distinct |
| Identity and name | Artifact `id`; artifact title | `TypeDefinition.identity` (artifact id); `TypeDefinition.displayName` (title) | A declaration's identity is its artifact id, admitted under FR-154; source-language qualified-name spelling is governed by the language grammar separately. The title is presentation only, so retitling keeps every key |
| Construct meaning | The object type's module declares one construct with a Filament meaning id | `TypeDefinition.kind` `{module, name}` naming an entry of the embedded `constructs` table, whose `meaning` is a Filament meaning id (FR-208) | Filament binds a declaration by its construct's meaning id, never by its kind name |
| Generalization | Frontmatter relationship `specializes` | `TypeDefinition.supertypes[]` | Acyclic conformance; closed subtype sets |
| Abstract types | Frontmatter `abstract: true` | `TypeDefinition.abstract` | No direct instances; dispatch covers concrete subtypes |
| Subsetting | `Subsets` column | `Field.subsets[]` | Values of the field are contained in the named supertype field |
| Redefinition | `Redefines` column | `Field.redefines` | Narrowed type or bounds; the target must exist on a supertype |
| Relationships | `## Relationships` rows with target and multiplicity | `TypeDefinition.relationships[]` with `multiplicity` | Typed reference edges with checked bounds |
| Operations | `## Operations` signature; `Pre:` and `Post:` lines naming clause ids | `Operation.params`, `returns`; `pre[]` and `post[]`, clause ids into the type's `clauses[]` | Typed contracts over pre and post anchors; each named clause is the operation's precondition or postcondition |
| Effect frames | `Modifies:`, `Creates:`, `Deletes:` lines under an operation | `Operation.frame` | Everything outside the frame is unchanged |
| Invariants | `## Invariants`, one `### <clauseId>` with one `filament` fence | `Clause` with `language: filament` | An invariant, checked and evaluated by Filament, unless a transition's guard or an operation's `Pre:` or `Post:` names it: a guard is no invariant, and a clause an operation names is that operation's precondition or postcondition and no invariant (FR-208) |
| Populations | `population` artifact listing member types and extent | Population node | Closed extents for quantification |
| Systems structure | One artifact per interface, part, port, connection and allocation (spec-objects-architecture) | Type definitions whose constructs name a `filament.meaning.systems.*` meaning, each identified by its artifact id, with `owner` and end references | Interfaces, parts, ports, connections and allocations resolved in the model view, interfaces first; ownership places a construct in the view and is never part of its identity |

Clauses in any admitted ClauseLanguage other than `filament` are carried with
their span and are never evaluated or used as proof obligations. Bare `quire`
and other invalid language values are refused under FR-154, not carried unchecked.

## Language surface

- A Filament package imports a domain package by identity alone, as it imports a
  library (FR-307). The package's `model_root` node records the
  identity; the row is
  part of the package and no digest of the document exists.
- Clauses name domain types by qualified name over their IR node identity, for
  example `Orders::Order` for the artifact with id `Order`.
- Native `record`, `enum` and `tuple` declarations remain the way to write value
  types that are not domain objects.

## Model view

The model view keeps original and effective declaration identities,
normalization provenance, conformance edges, subsetting, redefinition, closed
dispatch sets, parts, ports, connections, allocations, operations and
relationships. Ambiguous precedence or dispatch refuses at checking rather than
selecting by source or registration order.

An original declaration is keyed by (domain package identity, IR node identity); it carries no digest. The immutable
selection inventory retains every original and its FCD origin; effective
entries exist only where the selected normalization rules derive them.
An effective declaration has its own `filament.model.effective-declaration/v2`
identity over original keys, derivation facts and the identities of its direct parents. CheckedPackage `model_root` nodes name the domain
package. Runtime subject references in observation and protocol records use
these declaration keys.

Runtime state is an explicit finite environment of typed values, qualified
object identities, reference edges, population membership and named
pre/current/post/result/capture anchors. Frames enumerate permitted updates and
created or deleted identities. Graph traversal declares roots, relationships,
direction, zero or positive length, closure and work bounds.

## Decisions

Structural normalization supplies internal checking data. Source resolution
and structural assembly precede checked-fact admission on the existing checker
graph; the entire exhaustive conformance stage follows actual clause checking,
then dispatch. Assembly does not preempt model-owned refinement axes. One
operation-owned model meter survives all model stages and canonical
multi-model stage barriers. No partial graph or structural view becomes sealed
checked-package authority before every stage succeeds. Checked-fact admission
adds no normalization rule or effective-identity member.

| Decision | Why |
| --- | --- |
| The spec's artifacts declare the domain model | One authority. Reviewers, generators and the checker read the same text. |
| One artifact per domain object, typed by a module object type | Authors add a domain object without touching any type system. |
| quire-rs is the only artifact parser | One reading of the markdown. Extraction spans point at the real source. |
| The semantic IR domain package is the exchange form | Generated code and Filament's model share one shape. |
| Filament owns model semantics | Conformance, redefinition, dispatch, frames and populations are checked by the language that proves over them. |
| Keep original and effective declarations | Diagnostics and evidence trace both meanings. |
| Closed conformance and dispatch sets | The same package resolves deterministically; a missing closure refuses. |
| Explicit state anchors and frames | Pre, post and capture meaning survives lowering and replay. |
| Qualified object identity kept separate from records | Equality and reachability stay typed. |

## Risks

| Risk | Control |
| --- | --- |
| An artifact declares a feature its module manifest cannot extract | Extraction refuses with the artifact, section and span. No feature is inferred. |
| Generated types and the model view drift | Both read one domain package, selected by the identity its `model_root` node records in the CheckedPackage. |
| Dynamic dispatch becomes open-world | Dispatch requires the closed subtype set and reports ambiguity or incompleteness. |
| Graph bounds are mistaken for semantic truncation | Exhaustion is incomplete; no cutoff returns false. |
