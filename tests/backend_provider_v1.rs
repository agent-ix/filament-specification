// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! FR-331 `filament.backend-provider/v1` schema and vector qualification.
//!
//! The schema fixes the wire's structure; readers convert from it into their
//! own types (FSL ADR-013 T-7). This test checks that every positive vector is
//! admitted, that every adverse vector is refused, and that the request's
//! `package` member carries the canonical v2 bytes of a checked package.
//! Reader behaviour beyond the schema (FR-290 negotiation, replay,
//! certificate checks) is not claimed here.

use std::collections::BTreeSet;

use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::{implements, trace};
use serde_json::{Value, json};

#[path = "support/base64url.rs"]
mod base64url;

use base64url::{ALPHABET, decode};

#[path = "support/operand_slots.rs"]
mod operand_slots;

#[path = "support/delay_long_run.rs"]
mod delay_long_run;

#[path = "support/region_corner.rs"]
mod region_corner;

#[path = "support/diagnostic_stream.rs"]
mod diagnostic_stream;

#[path = "support/model_transition.rs"]
mod model_transition;

#[path = "support/state_search.rs"]
mod state_search;

const SCHEMA: &str = include_str!("../proposals/backend-provider-v1/schema.json");
const VECTORS: &str = include_str!("../proposals/backend-provider-v1/vectors.json");
const LOOP_VECTORS: &str = include_str!("../proposals/backend-provider-v1/loop-proof-vectors.json");
const CLOCK_PREDICATE_PROVIDER_VECTOR: &str =
    include_str!("../proposals/backend-provider-v1/clock-predicate-request-vector.json");
const CLOCK_PREDICATE_VECTORS: &str =
    include_str!("../proposals/checked-package-v2/clock-predicate-vectors.json");
const LOOP_PACKAGE: &str =
    include_str!("../proposals/checked-package-v2/fixtures/protocol-node-base.json");
const FR331: &str = include_str!("../spec/objects/interfaces/FR-331-backend-provider-envelope.md");
const CHECKED_PACKAGE_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const PACKAGE_FIXTURE: &str =
    include_str!("../proposals/checked-package-v2/fixtures/positive-all-families.json");

const DEPENDENCY_FIXTURE: &str =
    include_str!("../proposals/checked-package-v2/fixtures/positive-dependency-library.json");

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).expect("authored JSON is valid")
}

/// A model state as its State locus `{key}`: the base64url spelling of the
/// canonical octets of the state's typed value.
fn state(n: u32) -> Value {
    let typed = serde_json::json!({
        "fields": [{"name": "n", "value": {"type": "integer", "value": n.to_string()}}],
        "name": "State",
        "type": "record"
    });
    serde_json::json!({"key": encode(&jcs_canonicalize(&typed).expect("canonical state"))})
}

/// RFC 4648 section 5 base64url with no padding.
fn encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        let symbols = chunk.len() + 1;
        for i in 0..symbols {
            let index = (n >> (18 - 6 * i)) & 0x3f;
            out.push(char::from(ALPHABET[index as usize]));
        }
    }
    out
}

fn package_bytes() -> Vec<u8> {
    jcs_canonicalize(&parsed(PACKAGE_FIXTURE)).expect("fixture canonicalizes")
}

fn loop_package() -> Value {
    let mut package = parsed(LOOP_PACKAGE);
    for patch in parsed(LOOP_VECTORS)["package_patch"]
        .as_array()
        .expect("package patches")
    {
        apply(&mut package, patch).expect("authored loop package patch applies");
    }
    package
}

/// One exact fixture occurrence resolves one mapping with nonempty regions
/// under the fixture's locked source identity, independently of schema shape.
fn occurrence_source_regions<'a>(
    package: &'a Value,
    node_id: &Value,
    occurrence: &Value,
) -> Option<&'a Value> {
    let mut rows = package.get("source_map")?.as_array()?.iter().filter(|row| {
        row["node_id"] == *node_id
            && row["role"] == occurrence["role"]
            && row["ordinal"] == occurrence["ordinal"]
    });
    let row = rows.next()?;
    if rows.next().is_some() {
        return None;
    }
    let regions = row.get("regions")?;
    let region_rows = regions.as_array()?;
    if region_rows.is_empty() {
        return None;
    }
    let sources = package.get("lock")?.get("sources")?.as_array()?;
    for region in region_rows {
        if !sources.contains(region.get("source")?)
            || region.get("start")?.as_u64()? >= region.get("end")?.as_u64()?
        {
            return None;
        }
    }
    Some(regions)
}

fn registry() -> jsonschema::Registry<'static> {
    jsonschema::Registry::new()
        .add(
            "urn:filament:checked-package:v2",
            parsed(CHECKED_PACKAGE_SCHEMA),
        )
        .expect("checked-package schema registers")
        .add("urn:filament:backend-provider:v1", parsed(SCHEMA))
        .expect("backend-provider schema registers")
        .prepare()
        .expect("registry prepares")
}

fn validator() -> jsonschema::Validator {
    let schema = parsed(SCHEMA);
    jsonschema::meta::validate(&schema).expect("valid Draft 2020-12 schema");
    let registry = registry();
    jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("backend-provider schema compiles")
}

/// A validator for one definition of the backend-provider schema.
fn definition(name: &str) -> jsonschema::Validator {
    let registry = registry();
    jsonschema::options()
        .with_registry(&registry)
        .build(
            &serde_json::json!({"$ref": format!("urn:filament:backend-provider:v1#/$defs/{name}")}),
        )
        .expect("definition compiles")
}

fn stage_definition(stage: &str) -> &'static str {
    match stage {
        "manifest" => "ManifestStage",
        "request" => "RequestStage",
        "outcome" => "OutcomeStage",
        other => panic!("unknown stage {other}"),
    }
}

/// The ids of every FR artifact under `spec/`, read from the file names.
fn spec_fr_ids() -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let mut pending = vec![std::path::PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/spec"
    ))];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).expect("spec directory reads") {
            let path = entry.expect("spec entry reads").path();
            if path.is_dir() {
                pending.push(path);
            } else if let Some(name) = path.file_name().and_then(|name| name.to_str())
                && let Some(rest) = name.strip_prefix("FR-")
            {
                let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                if !digits.is_empty() && rest[digits.len()..].starts_with('-') {
                    ids.insert(format!("FR-{digits}"));
                }
            }
        }
    }
    ids
}

/// A positive vector's document; a request-stage vector receives the
/// package fixture's v2 bytes (README "Package bytes").
fn composed(vector: &Value) -> Value {
    let mut document = vector["document"].clone();
    if vector["stage"] == "request" {
        let request = document["request"]
            .as_object_mut()
            .expect("request stage carries request");
        let bytes = if vector["name"] == "loop-proof-items-request" {
            jcs_canonicalize(&loop_package()).expect("loop package canonicalizes")
        } else {
            package_bytes()
        };
        request.insert("package".into(), Value::String(encode(&bytes)));
        if vector["name"] == "derived-items-request" {
            // The refinement item's abstract package is a dependency, with its own identity and v2 bytes.
            let dependency = parsed(DEPENDENCY_FIXTURE);
            request.insert(
                "dependencies".into(),
                serde_json::json!([{
                    "identity": dependency["name"].clone(),
                    "package": encode(&jcs_canonicalize(&dependency).expect("dependency canonicalizes")),
                }]),
            );
        }
    }
    document
}

fn positives() -> Vec<Value> {
    let mut vectors = parsed(VECTORS)["positive"]
        .as_array()
        .expect("positive vectors")
        .clone();
    vectors.extend(
        parsed(LOOP_VECTORS)["positive"]
            .as_array()
            .expect("loop positive vectors")
            .iter()
            .cloned(),
    );
    vectors
}

fn positive(name: &str) -> Value {
    positives()
        .into_iter()
        .find(|vector| vector["name"] == name)
        .unwrap_or_else(|| panic!("positive vector {name} exists"))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum PatchError {
    InvalidOperation,
    InvalidPath,
    MissingValue,
    MissingParent,
    InvalidParent,
    InvalidArrayIndex,
    IndexOutOfBounds,
    MissingTarget,
    ExistingTarget,
}

fn patch_token(token: &str) -> Result<String, PatchError> {
    let mut decoded = String::new();
    let mut chars = token.chars();
    while let Some(character) = chars.next() {
        decoded.push(match character {
            '~' => match chars.next() {
                Some('0') => '~',
                Some('1') => '/',
                _ => return Err(PatchError::InvalidPath),
            },
            other => other,
        });
    }
    Ok(decoded)
}

fn patch_index(member: &str) -> Result<usize, PatchError> {
    if member.is_empty()
        || (member.len() > 1 && member.starts_with('0'))
        || !member.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(PatchError::InvalidArrayIndex);
    }
    member.parse().map_err(|_| PatchError::InvalidArrayIndex)
}

/// The fixture protocol supports non-root add/remove/replace JSON pointers;
/// object adds retain the existing new-member-only invariant. Array adds
/// insert at a checked index or append at '-'.
/// Errors are fixture defects, never evidence of schema refusal. No missing
/// value becomes null; invalid operations leave the document unchanged.
fn apply(document: &mut Value, patch: &Value) -> Result<(), PatchError> {
    let op = patch
        .get("op")
        .and_then(Value::as_str)
        .ok_or(PatchError::InvalidOperation)?;
    if !matches!(op, "add" | "remove" | "replace") {
        return Err(PatchError::InvalidOperation);
    }
    let path = patch
        .get("path")
        .and_then(Value::as_str)
        .ok_or(PatchError::InvalidPath)?;
    let tokens = path.strip_prefix('/').ok_or(PatchError::InvalidPath)?;
    for token in tokens.split('/') {
        patch_token(token)?;
    }
    let (parent, member) = path.rsplit_once('/').ok_or(PatchError::InvalidPath)?;
    let member = patch_token(member)?;
    let value = if op == "remove" {
        None
    } else {
        Some(patch.get("value").ok_or(PatchError::MissingValue)?.clone())
    };
    match document
        .pointer_mut(parent)
        .ok_or(PatchError::MissingParent)?
    {
        Value::Object(object) => match op {
            "remove" => {
                object.remove(&member).ok_or(PatchError::MissingTarget)?;
            }
            "add" => {
                if object.contains_key(&member) {
                    return Err(PatchError::ExistingTarget);
                }
                object.insert(member, value.ok_or(PatchError::MissingValue)?);
            }
            "replace" => {
                *object.get_mut(&member).ok_or(PatchError::MissingTarget)? =
                    value.ok_or(PatchError::MissingValue)?;
            }
            _ => return Err(PatchError::InvalidOperation),
        },
        Value::Array(array) => {
            let index = if op == "add" && member == "-" {
                array.len()
            } else {
                patch_index(&member)?
            };
            match op {
                "remove" => {
                    if index >= array.len() {
                        return Err(PatchError::IndexOutOfBounds);
                    }
                    array.remove(index);
                }
                "add" => {
                    if index > array.len() {
                        return Err(PatchError::IndexOutOfBounds);
                    }
                    array.insert(index, value.ok_or(PatchError::MissingValue)?);
                }
                "replace" => {
                    *array.get_mut(index).ok_or(PatchError::IndexOutOfBounds)? =
                        value.ok_or(PatchError::MissingValue)?;
                }
                _ => return Err(PatchError::InvalidOperation),
            }
        }
        _ => return Err(PatchError::InvalidParent),
    }
    Ok(())
}

fn errors(validator: &jsonschema::Validator, document: &Value) -> Vec<String> {
    validator
        .iter_errors(document)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect()
}

/// Literal outputs are independent of the patch runner and its branches.
#[test]
fn patch_operations_preserve_literal_results() {
    for (document, patch, expected) in [
        (
            serde_json::json!([10, 20, 30]),
            serde_json::json!({"op": "remove", "path": "/1"}),
            serde_json::json!([10, 30]),
        ),
        (
            serde_json::json!([10, 20, 30]),
            serde_json::json!({"op": "remove", "path": "/0"}),
            serde_json::json!([20, 30]),
        ),
        (
            serde_json::json!([10, 20, 30]),
            serde_json::json!({"op": "remove", "path": "/2"}),
            serde_json::json!([10, 20]),
        ),
        (
            serde_json::json!([10, 30]),
            serde_json::json!({"op": "add", "path": "/1", "value": 20}),
            serde_json::json!([10, 20, 30]),
        ),
        (
            serde_json::json!([20]),
            serde_json::json!({"op": "add", "path": "/0", "value": 10}),
            serde_json::json!([10, 20]),
        ),
        (
            serde_json::json!([10]),
            serde_json::json!({"op": "add", "path": "/1", "value": 20}),
            serde_json::json!([10, 20]),
        ),
        (
            serde_json::json!([]),
            serde_json::json!({"op": "add", "path": "/-", "value": null}),
            serde_json::json!([null]),
        ),
        (
            serde_json::json!([10, 20]),
            serde_json::json!({"op": "replace", "path": "/1", "value": null}),
            serde_json::json!([10, null]),
        ),
        (
            serde_json::json!({"keep": 1, "remove": null}),
            serde_json::json!({"op": "remove", "path": "/remove"}),
            serde_json::json!({"keep": 1}),
        ),
        (
            serde_json::json!({"keep": 1}),
            serde_json::json!({"op": "add", "path": "/new", "value": null}),
            serde_json::json!({"keep": 1, "new": null}),
        ),
        (
            serde_json::json!({"keep": 1}),
            serde_json::json!({"op": "replace", "path": "/keep", "value": 2}),
            serde_json::json!({"keep": 2}),
        ),
        (
            serde_json::json!({"a/b": {"~key": [10, 20]}}),
            serde_json::json!({"op": "remove", "path": "/a~1b/~0key/0"}),
            serde_json::json!({"a/b": {"~key": [20]}}),
        ),
        (
            serde_json::json!({"a/b": 1, "~key": 2}),
            serde_json::json!({"op": "remove", "path": "/a~1b"}),
            serde_json::json!({"~key": 2}),
        ),
    ] {
        let mut actual = document;
        assert_eq!(apply(&mut actual, &patch), Ok(()), "literal patch applies");
        assert_eq!(actual, expected, "literal patch result for {patch}");
    }
}

/// Malformed fixture patches fail explicitly, without partial mutation or
/// laundering a runner error into an adverse schema-refusal success.
#[test]
fn invalid_patches_are_errors_and_leave_the_document_unchanged() {
    let original = serde_json::json!({"array": [10, 20], "empty": [],
        "object": {"existing": 1}, "scalar": 7});
    for (patch, expected) in [
        (
            serde_json::json!({"op": "remove", "path": "/object/missing"}),
            PatchError::MissingTarget,
        ),
        (
            serde_json::json!({"op": "replace", "path": "/object/missing", "value": 3}),
            PatchError::MissingTarget,
        ),
        (
            serde_json::json!({"op": "add", "path": "/object/existing", "value": 2}),
            PatchError::ExistingTarget,
        ),
        (
            serde_json::json!({"op": "remove", "path": "/array/2"}),
            PatchError::IndexOutOfBounds,
        ),
        (
            serde_json::json!({"op": "replace", "path": "/array/2", "value": 3}),
            PatchError::IndexOutOfBounds,
        ),
        (
            serde_json::json!({"op": "add", "path": "/array/3", "value": 3}),
            PatchError::IndexOutOfBounds,
        ),
        (
            serde_json::json!({"op": "remove", "path": "/empty/0"}),
            PatchError::IndexOutOfBounds,
        ),
        (
            serde_json::json!({"op": "replace", "path": "/empty/0", "value": 3}),
            PatchError::IndexOutOfBounds,
        ),
        (
            serde_json::json!({"op": "add", "path": "/empty/1", "value": 3}),
            PatchError::IndexOutOfBounds,
        ),
        (
            serde_json::json!({"op": "move", "path": "/array/0"}),
            PatchError::InvalidOperation,
        ),
        (
            serde_json::json!({"path": "/array/0"}),
            PatchError::InvalidOperation,
        ),
        (
            serde_json::json!({"op": 1, "path": "/array/0"}),
            PatchError::InvalidOperation,
        ),
        (serde_json::json!({"op": "remove"}), PatchError::InvalidPath),
        (
            serde_json::json!({"op": "remove", "path": 1}),
            PatchError::InvalidPath,
        ),
        (
            serde_json::json!({"op": "remove", "path": "array/0"}),
            PatchError::InvalidPath,
        ),
        (
            serde_json::json!({"op": "remove", "path": ""}),
            PatchError::InvalidPath,
        ),
        (
            serde_json::json!({"op": "remove", "path": "/object/~"}),
            PatchError::InvalidPath,
        ),
        (
            serde_json::json!({"op": "remove", "path": "/object/~2"}),
            PatchError::InvalidPath,
        ),
        (
            serde_json::json!({"op": "remove", "path": "/bad~2/child"}),
            PatchError::InvalidPath,
        ),
    ] {
        let mut actual = original.clone();
        assert_eq!(
            apply(&mut actual, &patch),
            Err(expected),
            "fixture error for {patch}"
        );
        assert_eq!(actual, original, "failed patch cannot mutate {patch}");
    }
    for op in ["add", "remove", "replace"] {
        for member in ["", "01", "+1", "-1", "one", "184467440737095516160"] {
            let patch =
                serde_json::json!({"op": op, "path": format!("/array/{member}"), "value": 3});
            let mut actual = original.clone();
            assert_eq!(
                apply(&mut actual, &patch),
                Err(PatchError::InvalidArrayIndex)
            );
            assert_eq!(actual, original);
        }
        for (path, expected) in [
            ("/missing/child", PatchError::MissingParent),
            ("/scalar/child", PatchError::InvalidParent),
        ] {
            let patch = serde_json::json!({"op": op, "path": path, "value": 3});
            let mut actual = original.clone();
            assert_eq!(apply(&mut actual, &patch), Err(expected));
            assert_eq!(actual, original);
        }
    }
    for op in ["remove", "replace"] {
        let mut actual = original.clone();
        assert_eq!(
            apply(
                &mut actual,
                &serde_json::json!({"op": op,
            "path": "/array/-", "value": 3})
            ),
            Err(PatchError::InvalidArrayIndex)
        );
        assert_eq!(actual, original);
    }
    for op in ["add", "replace"] {
        let mut actual = original.clone();
        assert_eq!(
            apply(
                &mut actual,
                &serde_json::json!({"op": op,
            "path": "/array/0"})
            ),
            Err(PatchError::MissingValue)
        );
        assert_eq!(actual, original);
    }
}

/// The real adverse vector retains n=0 and changes m=2 to m=1 only.
#[trace("TC-431", "FR-331-AC-27")]
#[test]
fn hp3_array_removal_is_refused_and_restoration_is_admitted() {
    let base = composed(&positive("certificate-rejected-hyper-identities"));
    let whole = validator();
    assert!(whole.is_valid(&base), "original positive is admitted");
    let adverse = parsed(VECTORS);
    let vector = adverse["adverse"]
        .as_array()
        .expect("adverse vectors")
        .iter()
        .find(|vector| vector["name"] == "hp3-empty-universal-single-existential")
        .expect("original adverse vector retained");
    assert_eq!(vector["base"], "certificate-rejected-hyper-identities");
    assert_eq!(
        vector["patch"],
        serde_json::json!([
            {"op": "remove", "path": "/results/4/cause/at/witness_set/0/states/1"}
        ])
    );
    let mut actual = base.clone();
    assert_eq!(
        apply(&mut actual, &vector["patch"][0]),
        Ok(()),
        "real removal applies"
    );
    assert_eq!(
        actual["results"][4]["cause"]["at"],
        serde_json::json!({
            "states": [], "automaton_state": "AQ", "witness_set": [{
                "states": [state(1)],
                "automaton_state": "Ag"
            }]
        })
    );
    assert!(!whole.is_valid(&actual), "n=0, m=1 is a real negative");
    let stage = definition("OutcomeStage");
    assert!(
        stage.iter_errors(&actual).any(|error| located_at_patch(
            &error.instance_path().to_string(),
            "/results/4/cause/at/witness_set/0/states/1"
        )),
        "refusal belongs to the changed witness tuple"
    );
    assert_eq!(
        apply(
            &mut actual,
            &serde_json::json!({"op": "add",
        "path": "/results/4/cause/at/witness_set/0/states/1",
        "value": state(2)})
        ),
        Ok(()),
        "restoring insertion applies"
    );
    assert_eq!(actual, base, "restoration changes no other component");
    assert!(
        whole.is_valid(&actual),
        "restored n=0, m=2 positive is admitted"
    );
}

/// Every positive vector of every stage is admitted by the schema, and every
/// member it names an owner for exists and names an FR of this specification.
#[trace("TC-431", "FR-331-AC-19")]
#[trace("TC-431", "FR-331-AC-23")]
#[trace("TC-431", "FR-331-AC-24")]
#[trace("TC-431", "FR-331-AC-25")]
#[trace("TC-431", "FR-331-AC-28")]
#[trace("TC-431", "FR-193-AC-10")]
#[trace("TC-431", "FR-193-AC-16")]
#[trace("TC-431", "FR-193-AC-17")]
#[trace("TC-431", "FR-364-AC-10")]
#[trace("TC-431", "FR-364-AC-26")]
#[trace("TC-431", "FR-364-AC-14")]
#[trace("TC-431", "FR-439-AC-11")]
#[trace("TC-431", "FR-331-AC-39")]
#[trace("TC-431", "FR-331-AC-40")]
#[trace("TC-431", "FR-331-AC-41")]
#[trace("TC-431", "FR-415-AC-26")]
#[trace("TC-431", "FR-331-AC-66")]
#[trace("FR-413-AC-12")]
#[trace(
    "TC-431",
    "FR-331-AC-80",
    "FR-331-AC-82"
)]
#[trace("TC-431", "FR-331-AC-87")]
#[trace("TC-431", "FR-331-AC-95")]
#[trace("TC-431", "FR-331-AC-104")]
#[test]
fn tc_431_positive_vectors_are_admitted_with_owned_members() {
    let validator = validator();
    let frs = spec_fr_ids();
    for vector in positives() {
        let name = vector["name"].as_str().expect("vector name");
        let document = composed(&vector);
        assert_eq!(
            errors(&validator, &document),
            Vec::<String>::new(),
            "{name} is admitted"
        );
        // FR-331: exactly one disposition and one accounting record per item.
        if let (Some(dispositions), Some(accounting)) = (
            document["dispositions"].as_array(),
            document["accounting"].as_array(),
        ) && !dispositions.is_empty()
            && !accounting.is_empty()
        {
            let indices = |records: &[Value]| -> Vec<u64> {
                let mut found: Vec<u64> = records
                    .iter()
                    .map(|record| record["request_index"].as_u64().expect("request index"))
                    .collect();
                found.sort_unstable();
                found
            };
            let (dispositions, accounting) = (indices(dispositions), indices(accounting));
            let mut unique = accounting.clone();
            unique.dedup();
            assert_eq!(unique, accounting, "{name}: one accounting record per item");
            assert_eq!(
                accounting, dispositions,
                "{name}: accounting covers exactly the dispositions' items"
            );
        }
        let owners = vector["owners"].as_object().expect("owners map");
        assert!(!owners.is_empty(), "{name} names member owners");
        for (pointer, fr) in owners {
            assert!(
                document.pointer(pointer).is_some(),
                "{name}: owned member {pointer} exists"
            );
            let fr = fr.as_str().expect("owner is text");
            assert!(
                frs.contains(fr),
                "{name}: {pointer} names {fr}, an FR of spec/"
            );
        }
    }

    let withheld = positive("certified-guard-proof-scope");
    for (index, name) in ["verus-proof-scope", "kani-outcome-proved"]
        .into_iter()
        .enumerate()
    {
        let proof = positive(name);
        let proof = &proof["document"]["results"][0];
        let withheld = &withheld["document"]["results"][index];
        assert_eq!(withheld["backend"], proof["backend"], "{name}: backend");
        assert_eq!(withheld["kind"], proof["kind"], "{name}: kind");
        assert_eq!(
            withheld["scope"], proof["scope"],
            "{name}: original proof scope"
        );
        assert_eq!(
            withheld["cause"]["basis"], proof["basis"],
            "{name}: original basis"
        );
        assert_eq!(
            withheld["cause"]["certification"], proof["certification"],
            "{name}: original certification"
        );
    }
}

/// FR-418's finite exact-mode gate has a closed, typed wire shape. This
/// validates schema structure only; the requirement assigns exhaustive product
/// closure and successor recomputation to the independent reader.
#[trace("TC-431", "FR-418-AC-11")]
#[trace("TC-371", "FR-418-AC-12")]
#[test]
fn tc_431_task_product_finite_gate_schema_is_typed() {
    let task_product = definition("TaskProductCertificate");
    let valid = serde_json::json!({
        "abstraction": "bounded-subtraction-diagonal/v1",
        "time_progress": {
            "method": "closed-finite-product/v1",
            "live_job_cap": 1,
            "closure": "recompute-all-reachable-successors/v1"
        },
        "queue_bounds": [{
            "taskset": "TS", "task": "T", "arrival": "periodic",
            "interarrival": {"numerator": "1", "denominator": "1"},
            "relative_deadline": {"numerator": "1", "denominator": "1"},
            "max_jitter": {"numerator": "0", "denominator": "1"},
            "work_lower": {"numerator": "1", "denominator": "1"},
            "work_upper": {"numerator": "1", "denominator": "1"},
            "max_jobs": 1
        }],
        "clock_ceilings": [{"clock": "T.slot0.service", "maximum": "1"}],
        "diagonal_constraints": [],
        "subtractions": []
    });
    assert!(
        task_product.is_valid(&valid),
        "typed finite-product gate validates"
    );
    let mut policy_override = valid.clone();
    policy_override["policy"] = serde_json::json!("edf");
    assert!(
        !task_product.is_valid(&policy_override),
        "policy is derived from the bound checked claim, not a task_product member"
    );
    for bad in [
        serde_json::json!({"method": "product-no-time-stops/v1", "live_job_cap": 1, "closure": "recompute-all-reachable-successors/v1"}),
        serde_json::json!({"method": "closed-finite-product/v1", "live_job_cap": 0, "closure": "recompute-all-reachable-successors/v1"}),
        serde_json::json!({"method": "closed-finite-product/v1", "live_job_cap": 1, "closure": "producer-asserted/v1"}),
    ] {
        let mut candidate = valid.clone();
        candidate["time_progress"] = bad;
        assert!(
            !task_product.is_valid(&candidate),
            "malformed finite gate is refused"
        );
    }
}

/// The task queue-growth vector is a real schema fixture. This test checks
/// its exact finite wire arithmetic and the affine word recurrence; it does
/// not stand in for the downstream FSL product/replay implementation.
#[trace("TC-431", "FR-364-AC-14")]
#[trace("TC-431", "FR-419-AC-6")]
#[test]
fn tc_431_task_queue_growth_vector_has_consistent_affine_cycle() {
    let whole = validator();
    let vector = positive("task-queue-growth-overload");
    let document = composed(&vector);
    assert!(
        whole.is_valid(&document),
        "queue-growth positive wire vector"
    );
    let miss = &document["counterexamples"][0]["counterexample"]["prefix"][0];
    assert_eq!(miss["transition"]["type"], "task-transition");
    assert!(
        miss.get("delay").is_some(),
        "typed task witness steps carry exact delay"
    );
    let witness = &document["counterexamples"][0]["counterexample"]["queue_growth"];
    let shift = witness["iteration_shift"]
        .as_u64()
        .expect("iteration shift");
    let before = &witness["before"];
    let after = &witness["after"];
    assert_eq!(before["cycle_offset"], 0);
    assert_eq!(after["cycle_offset"], shift);
    assert_eq!(
        after["block_offset"].as_u64().unwrap(),
        before["block_offset"].as_u64().unwrap() + shift
    );
    let block_len = before["growth_block"].as_array().unwrap().len() as u64;
    assert_eq!(
        witness["backlog_growth"].as_u64().unwrap(),
        shift * block_len
    );

    let rational_sum = |steps: &[Value], member: &str| -> i128 {
        steps
            .iter()
            .filter_map(|step| step.get(member))
            .map(|value| {
                value["numerator"]
                    .as_str()
                    .unwrap()
                    .parse::<i128>()
                    .unwrap()
                    / value["denominator"]
                        .as_str()
                        .unwrap()
                        .parse::<i128>()
                        .unwrap()
            })
            .sum()
    };
    assert_eq!(
        rational_sum(witness["cycle"].as_array().unwrap(), "delay"),
        2,
        "two unit delays make the exact two-unit cycle"
    );
    assert_eq!(
        rational_sum(witness["cycle"].as_array().unwrap(), "service"),
        2,
        "the head receives exactly its two units of work"
    );
    assert_eq!(witness["elapsed"]["numerator"], "2");

    for cycle in 0..64 {
        let left = expand_queue_word(after, cycle);
        let right = expand_queue_word(before, cycle + shift);
        assert_eq!(
            left,
            right,
            "after({cycle}) equals before({})",
            cycle + shift
        );
    }

    let vector_set = parsed(VECTORS);
    for name in [
        "task-queue-growth-missing-shift",
        "task-queue-growth-zero-elapsed",
        "task-queue-growth-loop-conflict",
        "task-counterexample-task-transition-missing-delay",
    ] {
        let adverse = vector_set["adverse"]
            .as_array()
            .unwrap()
            .iter()
            .find(|candidate| candidate["name"] == name)
            .expect("queue-growth adverse vector");
        let mut mutated = document.clone();
        assert_eq!(
            apply(&mut mutated, &adverse["patch"][0]),
            Ok(()),
            "{name} patch applies"
        );
        assert!(!whole.is_valid(&mutated), "{name} is refused by schema");
    }
}

fn expand_queue_word(word: &Value, cycle: u64) -> Vec<Value> {
    let cycle_index = cycle + word["cycle_offset"].as_u64().unwrap();
    let copies = cycle + word["block_offset"].as_u64().unwrap();
    let mut expanded = Vec::new();
    for template in word["prefix"].as_array().unwrap() {
        expanded.push(expand_queue_job(template, cycle_index, 0));
    }
    for copy in 0..copies {
        for template in word["growth_block"].as_array().unwrap() {
            expanded.push(expand_queue_job(template, cycle_index, copy));
        }
    }
    for template in word["suffix"].as_array().unwrap() {
        expanded.push(expand_queue_job(template, cycle_index, copies));
    }
    expanded
}

fn expand_queue_job(job: &Value, cycle: u64, cohort: u64) -> Value {
    let count = |name: &str| -> u64 {
        let form = &job[name];
        form["base"].as_u64().unwrap()
            + cycle * form["cycle_stride"].as_u64().unwrap()
            + cohort * form["cohort_stride"].as_u64().unwrap()
    };
    let rational = |name: &str| -> Value {
        let form = &job[name];
        let value = |part: &str| -> (i128, i128) {
            let rational = &form[part];
            (
                rational["numerator"].as_str().unwrap().parse().unwrap(),
                rational["denominator"].as_str().unwrap().parse().unwrap(),
            )
        };
        let (b_n, b_d) = value("base");
        let (c_n, c_d) = value("cycle_stride");
        let (i_n, i_d) = value("cohort_stride");
        let den = b_d * c_d * i_d;
        let num = b_n * c_d * i_d
            + i128::from(cycle) * c_n * b_d * i_d
            + i128::from(cohort) * i_n * b_d * c_d;
        serde_json::json!({"numerator": num.to_string(), "denominator": den.to_string()})
    };
    serde_json::json!({
        "taskset": job["taskset"], "task": job["task"],
        "occurrence": count("occurrence"), "generation": count("generation"),
        "queue_position": count("queue_position"), "demand": job["demand"],
        "remaining": job["remaining"], "activation_offset": rational("activation_offset"),
        "deadline_offset": rational("deadline_offset"), "jitter": job["jitter"],
        "priority": job["priority"], "allowance": job["allowance"], "status": job["status"]
    })
}

/// Whether a schema error at `error` lies at the patched member: the member
/// itself, a member under it, or an ancestor other than the document root
/// (the root only for a patch of a top-level member).
fn located_at_patch(error: &str, patched: &str) -> bool {
    let top_level = patched.matches('/').count() == 1;
    error == patched
        || error.starts_with(&format!("{patched}/"))
        || ((!error.is_empty() || top_level) && patched.starts_with(&format!("{error}/")))
}

/// Every adverse vector is one patch of one positive vector and is refused
/// by its stage's schema at the patched member, including each Kani row whose
/// cause leaves its result's closed set.
#[trace("TC-431", "FR-331-AC-66")]
#[trace("TC-431", "FR-331-AC-19")]
#[trace("TC-431", "FR-331-AC-20")]
#[trace("TC-431", "FR-331-AC-23")]
#[trace("TC-431", "FR-331-AC-24")]
#[trace("TC-431", "FR-331-AC-25")]
#[trace("TC-431", "FR-331-AC-28")]
#[trace("TC-431", "FR-368-AC-10")]
#[trace("TC-431", "FR-193-AC-10")]
#[trace("TC-431", "FR-193-AC-16")]
#[trace("TC-431", "FR-193-AC-17")]
#[trace("TC-431", "FR-364-AC-10")]
#[trace("TC-431", "FR-364-AC-26")]
#[trace("TC-431", "FR-439-AC-11")]
#[trace("TC-431", "FR-331-AC-39")]
#[trace("TC-431", "FR-331-AC-40")]
#[trace("TC-431", "FR-331-AC-41")]
#[trace("TC-431", "FR-193-AC-19")]
#[trace("TC-431", "FR-193-AC-20")]
#[trace("TC-431", "FR-415-AC-26")]
#[trace("FR-413-AC-13")]
#[trace("TC-431", "FR-331-AC-71")]
#[trace("TC-431", "FR-393-AC-7")]
#[trace(
    "TC-431",
    "FR-331-AC-80",
    "FR-331-AC-82"
)]
#[trace("TC-431", "FR-331-AC-87")]
#[trace("TC-431", "FR-331-AC-95")]
#[trace("TC-431", "FR-331-AC-104")]
#[test]
fn tc_431_adverse_vectors_are_refused() {
    let whole = validator();
    let frs = spec_fr_ids();
    let vectors = parsed(VECTORS);
    let adverse = vectors["adverse"]
        .as_array()
        .expect("adverse vectors")
        .clone();
    let mut names = BTreeSet::new();
    for vector in adverse {
        let name = vector["name"].as_str().expect("vector name");
        assert!(names.insert(name.to_owned()), "{name} is named once");
        let owner = vector["owner"].as_str().expect("owner");
        assert!(frs.contains(owner), "{name} names {owner}, an FR of spec/");
        let base = positive(vector["base"].as_str().expect("adverse base name"));
        let patch = vector["patch"].as_array().expect("patch list");
        assert_eq!(patch.len(), 1, "{name} changes one member");
        let mut document = composed(&base);
        assert_eq!(
            apply(&mut document, &patch[0]),
            Ok(()),
            "{name}: authored patch applies"
        );
        if name == "ordinary-exact-value-with-counterpart" {
            assert!(
                definition("ProbabilityCertificate")
                    .is_valid(&document["results"][0]["counterpart"]),
                "{name}: counterpart is otherwise a valid probability certificate"
            );
        }
        if name == "value-bounds-certified-without-document-or-accepted-receipt" {
            assert_eq!(document["results"][1]["basis"]["type"], "value-bounds");
            assert_eq!(document["results"][1]["certification"], "certified");
            assert!(document["results"][1].get("certificate_check").is_none());
        }
        if name == "value-bounds-with-zone-certificate" {
            assert!(
                definition("ZoneCertificate").is_valid(&document["results"][1]["certificate"]),
                "{name}: replacement is a valid ZoneCertificate alternative"
            );
        }
        assert!(
            !whole.is_valid(&document),
            "{name} is refused by the schema"
        );
        let path = patch[0]["path"].as_str().expect("patch path");
        let patched = path.strip_suffix("/-").unwrap_or(path);
        let stage = definition(stage_definition(base["stage"].as_str().expect("stage")));
        let locations: Vec<String> = stage
            .iter_errors(&document)
            .map(|error| error.instance_path().to_string())
            .collect();
        assert!(
            locations
                .iter()
                .any(|location| located_at_patch(location, patched)),
            "{name} is refused at {patched}, not elsewhere: {locations:?}"
        );
    }
}

/// BP-106 binds exact-probability outcomes to native route selection and
/// provider options for evidence writing and checking. It validates that the
/// route is consumed before provider request construction, then checks the
/// reader result and certificate's full-key/ranking wire joins.
#[trace("TC-431", "FR-331-AC-15")]
#[test]
fn tc_431_probability_reader_bindings_are_request_aware() {
    let whole = validator();
    let vectors = parsed(VECTORS);
    let mut ids = BTreeSet::new();
    for section in ["reader_admissions", "reader_refusals"] {
        for vector in vectors[section].as_array().expect("reader vector table") {
            let Some(request_item) = vector["context"].get("request_item") else {
                continue;
            };
            let id = vector["id"].as_str().expect("reader vector id");
            assert!(ids.insert(id.to_owned()), "{id} is unique");
            assert_eq!(request_item["kind"], "probabilistic-satisfaction");
            assert_eq!(
                request_item["probabilistic"]["evidence"], "exact",
                "{id}: evidence kind is present and exact"
            );
            let options = &request_item["options"];
            assert!(
                options.get("exact_probability_route").is_none(),
                "{id}: native route selector is absent from provider options"
            );
            let route = vector["context"]
                .get("native_request")
                .and_then(|request| request["options"].get("exact_probability_route"))
                .and_then(Value::as_str)
                .unwrap_or("product/v1");
            assert!(
                matches!(route, "product/v1" | "stationary-survival/v1"),
                "{id}: native route selector is admitted"
            );
            for selector in ["exact_probability_evidence", "exact_probability_check"] {
                if options.get(selector).and_then(Value::as_str)
                    == Some("stationary-survival/v1")
                {
                    assert_eq!(
                        route, "stationary-survival/v1",
                        "{id}: stationary certificate form requires the native stationary route"
                    );
                }
            }

            if vector["expected"]["stage"] == "request" {
                let expected_pointer = vector["expected"]["pointer"]
                    .as_str()
                    .expect("request refusal pointer");
                if id == "FR331-R36-selected-check-without-supplied-certificate" {
                    assert!(definition("Probabilistic").is_valid(&request_item["probabilistic"]));
                    assert!(options.get("exact_probability_check").is_some());
                    assert!(request_item["probabilistic"].get("certificate").is_none());
                    assert_eq!(expected_pointer, "/probabilistic/certificate", "{id}");
                    assert_eq!(vector["expected"]["cause"], "missing-member", "{id}");
                } else {
                    assert!(
                        !definition("Probabilistic").is_valid(&request_item["probabilistic"]),
                        "{id}: malformed supplied certificate is refused at request admission"
                    );
                    assert_eq!(
                        expected_pointer, "/probabilistic/certificate/unexpected",
                        "{id}"
                    );
                }
                assert_eq!(vector["expected"]["code"], "invalid_request", "{id}");
                continue;
            }

            let base = positive(vector["base"].as_str().expect("reader base"));
            let mut document = composed(&base);
            for patch in vector["mutation"].as_array().expect("reader mutations") {
                assert_eq!(apply(&mut document, patch), Ok(()), "{id}: patch applies");
            }
            assert!(
                whole.is_valid(&document),
                "{id}: reader case is schema-valid"
            );
            let request_index = vector["context"]["request_index"]
                .as_u64()
                .expect("request index");
            let result = document["results"]
                .as_array()
                .expect("result entries")
                .iter()
                .find(|result| result["request_index"] == request_index)
                .expect("result joins to request index");
            assert_eq!(vector["expected"]["stage"], "reader", "{id}");
            let writes = options.get("exact_probability_evidence").is_some();
            let checks = options.get("exact_probability_check").is_some();
            if id == "FR331-A8-check-only-value-bounds-without-output-documents" {
                assert!(!writes, "{id}: evidence kind does not select output writing");
                assert_eq!(options["exact_probability_check"], "expanded");
                assert_eq!(
                    request_item["probabilistic"]["certificate"]["kind"],
                    "lower"
                );
            }
            let selectors_match = |candidate: &Value| {
                candidate.get("certificate").is_some() == writes
                    && candidate.get("certificate_check").is_some() == checks
                    && (candidate["result"] != "proved"
                        || candidate["certification"]
                            == if checks { "certified" } else { "uncertified" })
            };
            assert_eq!(
                request_item["probabilistic"].get("certificate").is_some(),
                checks,
                "{id}: selected check consumes its separately supplied request certificate"
            );
            if let Some(check_input) = request_item["probabilistic"].get("certificate") {
                let valid_certificate = definition("ProbabilityCertificate").is_valid(check_input);
                assert!(
                    valid_certificate,
                    "{id}: supplied checker input has a valid wire shape"
                );
                let key = check_input["values"][0]["state"]
                    .as_str()
                    .expect("supplied certificate product key");
                assert!(
                    key.len() > 32,
                    "{id}: supplied certificate uses a complete product key"
                );
                let key_bytes = decode(key).expect("product key is base64url");
                let key_value: Value = serde_json::from_slice(&key_bytes)
                    .expect("product key contains canonical JSON");
                assert_eq!(
                    key_value[4][0], "filament.simulation.state-key/v1",
                    "{id}: state has the owner state-key envelope"
                );
                assert_eq!(
                    key_value[4][1]["type"], "simulation-state",
                    "{id}: model body has the native model_form tag"
                );
                if check_input.get("ranking").is_some() {
                    assert_eq!(key, check_input["ranking"][0]["state"]);
                } else {
                    assert_eq!(
                        check_input["objective"]["profile"],
                        "filament.probability-objective/stationary-survival/v1",
                        "{id}: profile without ranking is the closed compact form"
                    );
                }
            }

            if section == "reader_admissions" {
                let expected_basis = vector["expected"]["basis"]
                    .as_str()
                    .expect("expected proof basis");
                if expected_basis == "computed" {
                    assert!(
                        selectors_match(result),
                        "{id}: admitted computed result matches selectors"
                    );
                    assert_eq!(
                        result.get("certificate").is_some(),
                        writes,
                        "{id}: output presence follows explicit write selector"
                    );
                    assert_eq!(
                        result.get("certificate_check").is_some(),
                        checks,
                        "{id}: receipt presence follows explicit check selector"
                    );
                    assert_eq!(result["result"], "refuted", "{id}");
                    assert_eq!(result["computed"]["verdict"], "refuted", "{id}");
                    assert_eq!(
                        result["computed"]["value"],
                        json!({"denominator": "1", "numerator": "0"}),
                        "{id}: computed zero is canonical"
                    );
                    assert!(
                        result.get("basis").is_none(),
                        "{id}: computed result has no proof basis"
                    );
                    assert!(
                        result.get("certification").is_none(),
                        "{id}: accepted receipt does not certify a refutation"
                    );
                    let receipt = &result["certificate_check"];
                    assert_eq!(receipt["result"], "accepted", "{id}");
                    assert_eq!(
                        receipt["identity"],
                        request_item["probabilistic"]["certificate"]["identity"],
                        "{id}: receipt joins to supplied input"
                    );
                    assert_eq!(
                        receipt["checker"], options["exact_probability_check"],
                        "{id}: receipt names selected checker"
                    );
                    assert_eq!(vector["expected"]["certificate_check"], "accepted", "{id}");
                    let mut wrong_write = result.clone();
                    if writes {
                        wrong_write.as_object_mut().unwrap().remove("certificate");
                    } else {
                        wrong_write["certificate"] = json!({});
                    }
                    assert!(
                        !selectors_match(&wrong_write),
                        "{id}: write-selector mutation fails the binding check"
                    );
                    let mut wrong_check = result.clone();
                    if checks {
                        wrong_check
                            .as_object_mut()
                            .unwrap()
                            .remove("certificate_check");
                    } else {
                        wrong_check["certificate_check"] = json!({"result": "accepted"});
                    }
                    assert!(
                        !selectors_match(&wrong_check),
                        "{id}: check-selector mutation fails the binding check"
                    );
                    continue;
                }

                assert!(
                    selectors_match(result),
                    "{id}: admitted proof result matches selectors"
                );
                assert_eq!(result["basis"]["type"], expected_basis, "{id}");
                if id == "FR331-A8-check-only-value-bounds-without-output-documents" {
                    assert_eq!(result["basis"]["exploration"], "partial");
                }
                assert_eq!(
                    result.get("certificate").is_some(),
                    writes,
                    "{id}: output presence follows explicit write selector"
                );
                assert_eq!(
                    result.get("certificate_check").is_some(),
                    checks,
                    "{id}: receipt presence follows explicit check selector"
                );
                assert_eq!(
                    result["certification"],
                    if checks { "certified" } else { "uncertified" },
                    "{id}: proof certification follows explicit check selector"
                );
                assert_eq!(
                    result["certification"], vector["expected"]["certification"],
                    "{id}: fixture expects this certification"
                );
                assert_eq!(
                    result.get("certificate").is_some(),
                    vector["expected"]["certificate"] != "absent",
                    "{id}: authored certificate expectation agrees with selector"
                );
                assert_eq!(
                    result.get("certificate_check").is_some(),
                    checks,
                    "{id}: only check selection emits a certificate_check record"
                );
                if checks {
                    assert_eq!(
                        result["certificate_check"]["checker"],
                        options["exact_probability_check"]
                    );
                    assert_eq!(result["certificate_check"]["result"], "accepted");
                    assert_eq!(
                        result["certificate_check"]["identity"],
                        request_item["probabilistic"]["certificate"]["identity"],
                        "{id}: receipt joins to supplied input"
                    );
                    assert_eq!(vector["expected"]["certificate_check"], "accepted");
                }
                if let Some(certificate) = result.get("certificate") {
                    let key = certificate["values"][0]["state"]
                        .as_str()
                        .expect("complete encoded product key");
                    assert!(key.len() > 32, "{id}: state is a complete product key");
                    assert_eq!(
                        certificate["ranking"][0]["state"], key,
                        "{id}: ranking uses the same complete product key"
                    );
                    if id == "FR331-A5-different-evidence-and-check-profiles" {
                        assert_eq!(certificate["objective"]["optimisation"], "workload");
                        assert!(
                            certificate["objective"].get("profile").is_none(),
                            "{id}: emitted expanded document is independent from selected check profile"
                        );
                        assert_eq!(
                            request_item["probabilistic"]["certificate"]["objective"]["profile"],
                            "filament.probability-objective/stationary-survival/v1"
                        );
                        assert_eq!(
                            vector["expected"]["certificate"], "present-unchecked",
                            "{id}: check receipt does not claim the different output document was checked"
                        );
                    }
                }
                let mut write_mismatch = result.clone();
                if writes {
                    write_mismatch
                        .as_object_mut()
                        .unwrap()
                        .remove("certificate");
                } else {
                    write_mismatch["certificate"] = json!({});
                }
                assert!(
                    !selectors_match(&write_mismatch),
                    "{id}: selector/output mutation fails the binding check"
                );
                let mut check_mismatch = result.clone();
                if checks {
                    check_mismatch
                        .as_object_mut()
                        .unwrap()
                        .remove("certificate_check");
                } else {
                    check_mismatch["certificate_check"] = json!({"result": "accepted"});
                }
                assert!(
                    !selectors_match(&check_mismatch),
                    "{id}: selector/receipt mutation fails the binding check"
                );
                let mut certification_mismatch = result.clone();
                certification_mismatch["certification"] =
                    json!(if checks { "uncertified" } else { "certified" });
                assert!(
                    !selectors_match(&certification_mismatch),
                    "{id}: selector/certification mutation fails the binding check"
                );
            } else {
                if id == "FR331-R37-plugin-value-bounds-core-only-basis" {
                    assert_eq!(result["backend"], "plugin", "{id}");
                    assert_eq!(result["basis"]["type"], "value-bounds", "{id}");
                    assert_eq!(vector["expected"]["cause"], "unknown-cause", "{id}");
                    assert_eq!(
                        vector["expected"]["pointer"], "/results/1/basis/type",
                        "{id}"
                    );
                } else {
                    assert!(
                        (writes && result.get("certificate").is_none())
                            || (!writes && result.get("certificate").is_some()),
                        "{id}: reader refusal is a request/result mismatch"
                    );
                }
                assert_eq!(vector["expected"]["code"], "invalid_result", "{id}");
                assert!(
                    vector["expected"].get("pointer").is_some(),
                    "{id}: refusal pointer is specific"
                );
            }
        }
    }
    assert!(ids.contains("FR331-A1-default-exact-value-without-evidence"));
    assert!(ids.contains("FR331-A3-check-only-exact-value"));
    assert!(ids.contains("FR331-A4-write-only-exact-value"));
    assert!(ids.contains("FR331-A5-different-evidence-and-check-profiles"));
    assert!(ids.contains("FR331-A6-accepted-check-with-computed-refutation"));
    assert!(ids.contains("FR331-A7-uncertified-value-bounds-without-output-documents"));
    assert!(ids.contains("FR331-A8-check-only-value-bounds-without-output-documents"));
    assert!(ids.contains("FR331-A2-selected-expanded-exact-value"));
    assert!(ids.contains("FR331-R33-selected-evidence-without-certificate"));
    assert!(ids.contains("FR331-R34-unrequested-exact-evidence"));
    assert!(ids.contains("FR331-R35-selected-check-malformed-certificate"));
    assert!(ids.contains("FR331-R36-selected-check-without-supplied-certificate"));
    assert!(ids.contains("FR331-R37-plugin-value-bounds-core-only-basis"));
}

/// Physical admission failures keep the top-level Physical class and a
/// nested workspace/storage payload, separate from semantic value stops.
#[trace("TC-431", "FR-331-AC-80", "FR-272-AC-16")]
#[test]
fn tc_431_workspace_and_storage_stops_use_physical_shape() {
    let stream = definition("LoadBufferingDiagnosticCause");
    let linked = definition("LinkedEvaluationStop");
    for class in ["workspace", "storage"] {
        let setting = if class == "workspace" {
            "evaluation.workspace_bytes"
        } else {
            "analysis.retained_bytes"
        };
        let stop = json!({
            "type": "physical-stop",
            "physical": {
                "class": class,
                "setting": setting,
                "bound": "64",
                "requested": "65",
                "unit": "bytes"
            },
            "where": {"locus": {"node": {"ordinal": 0, "package": "example", "path": ["Example", "read"]}, "occurrence": {"role": "expression", "ordinal": 0}}},
            "call_stack": [],
            "position": 2
        });
        assert!(stream.is_valid(&stop), "{class} stop is admitted");
        assert!(linked.is_valid(&stop), "{class} linked stop is admitted");

        let mut with_cause = stop.clone();
        with_cause["cause"] = json!("workspace-limit");
        assert!(
            !stream.is_valid(&with_cause),
            "physical stop has no top-level cause"
        );
        let mut with_needed = stop.clone();
        with_needed["physical"]["needed"] = json!(65);
        assert!(
            !stream.is_valid(&with_needed),
            "physical stop has requested, not semantic needed"
        );
        assert!(
            !linked.is_valid(&with_needed),
            "linked physical stop has no semantic needed"
        );

        let mut missing_requested = stop.clone();
        missing_requested["physical"]
            .as_object_mut()
            .unwrap()
            .remove("requested");
        assert!(
            !stream.is_valid(&missing_requested),
            "physical stop requires requested bytes"
        );
        assert!(
            !linked.is_valid(&missing_requested),
            "linked physical stop requires requested bytes"
        );

        let mut unknown_class = stop.clone();
        unknown_class["physical"]["class"] = json!("value");
        assert!(
            !stream.is_valid(&unknown_class),
            "physical stop class is closed"
        );
        assert!(
            !linked.is_valid(&unknown_class),
            "linked physical stop class is closed"
        );

        let mut extra_member = stop.clone();
        extra_member["physical"]["diagnostic_work"] = json!(65);
        assert!(
            !stream.is_valid(&extra_member),
            "physical stop has a closed shape"
        );
        assert!(
            !linked.is_valid(&extra_member),
            "linked physical stop has a closed shape"
        );
    }
    let value_stop = json!({
        "type": "limit-stop", "cause": "value-limit", "setting": "value.integer_bits",
        "bound": "8", "needed": {"kind": "exact", "size": "9"}, "unit": "bits",
        "where": {"locus": {"node": {"ordinal": 0, "package": "example", "path": ["Example", "read"]}, "occurrence": {"role": "expression", "ordinal": 0}}},
        "call_stack": []
    });
    assert!(stream.is_valid(&value_stop));
    assert!(!stream.is_valid(&json!({
        "type": "limit-stop", "cause": "workspace-limit", "setting": "evaluation.workspace_bytes",
        "bound": "64", "needed": {"kind": "exact", "size": "65"}, "unit": "bytes",
        "where": {"locus": {"node": {"ordinal": 0, "package": "example", "path": ["Example", "read"]}, "occurrence": {"role": "expression", "ordinal": 0}}},
        "call_stack": []
    })));
}

/// TC-431 value-stop records retain complete portable context; removing a
/// required location or call stack is rejected at the nested stop.
#[trace("TC-431", "FR-331-AC-80")]
#[test]
fn tc_431_value_limit_stop_vectors_keep_portable_context() {
    let whole = validator();
    let document = composed(&positive("linked-kani-evaluation-value-limit-stop"));
    let stop = &document["results"][0]["cause"]["stop"];
    assert_eq!(stop["type"], "limit-stop");
    assert_eq!(stop["setting"], "value.integer_bits");
    assert_eq!(stop["needed"], json!({"kind":"exact","size":"9"}));
    assert!(stop.get("where").is_some());
    assert_eq!(stop["call_stack"], json!([]));
    assert!(
        whole.is_valid(&document),
        "the published positive is admitted"
    );

    let vectors = parsed(VECTORS);
    let adverse = vectors["adverse"].as_array().expect("adverse vectors");
    for (name, missing_field) in [
        ("linked-evaluation-stop-without-locus", "where"),
        ("linked-evaluation-stop-without-call-stack", "call_stack"),
    ] {
        let vector = adverse
            .iter()
            .find(|vector| vector["name"] == name)
            .unwrap_or_else(|| panic!("{name} is published"));
        let mut candidate = document.clone();
        assert_eq!(apply(&mut candidate, &vector["patch"][0]), Ok(()), "{name}");
        assert_eq!(
            candidate["results"][0]["cause"]["stop"].get(missing_field),
            None,
            "{name} omits only the required {missing_field} field"
        );
        assert!(!whole.is_valid(&candidate), "{name} is refused");
    }
}

/// BP-68: a fixed-N `limit-reached` carries its exact arbitrary-precision
/// `required` count as a positive decimal string, an ordinary reached limit
/// carries no `required`, and every other spelling is refused at that member.
#[trace("TC-431", "FR-331-AC-67")]
#[test]
fn tc_431_fixed_sample_preflight_required_is_an_exact_positive_string() {
    let whole = validator();
    let base = positive("limit-reached-fixed-sample-preflight");
    let preflight = composed(&base);
    assert_eq!(preflight["results"][0]["cause"]["type"], "limit-reached");
    assert_eq!(
        preflight["results"][0]["cause"]["required"],
        json!("921034100000000000000000000000000000000")
    );
    assert!(whole.is_valid(&preflight), "the exact count is admitted");
    let ordinary = composed(&positive("limit-reached-model-check-states"));
    assert_eq!(ordinary["results"][0]["cause"]["type"], "limit-reached");
    assert_eq!(ordinary["results"][0]["cause"].get("required"), None);
    assert!(
        whole.is_valid(&ordinary),
        "an ordinary reached limit needs no count"
    );
    let adverse = parsed(VECTORS)["adverse"].clone();
    for (name, spelling) in [
        ("limit-reached-required-zero-string", json!("0")),
        ("limit-reached-required-numeric", json!(9210341)),
        ("limit-reached-required-leading-zero", json!("09210341")),
        ("limit-reached-required-signed", json!("+9210341")),
    ] {
        let vector = adverse
            .as_array()
            .expect("adverse vectors")
            .iter()
            .find(|vector| vector["name"] == name)
            .unwrap_or_else(|| panic!("adverse vector {name} exists"));
        assert_eq!(
            vector["base"], "limit-reached-fixed-sample-preflight",
            "{name}"
        );
        assert_eq!(
            vector["patch"],
            json!([{"op": "replace", "path": "/results/0/cause/required", "value": spelling}]),
            "{name}"
        );
        let mut document = preflight.clone();
        assert_eq!(apply(&mut document, &vector["patch"][0]), Ok(()), "{name}");
        assert!(
            !whole.is_valid(&document),
            "{name} is refused by the schema"
        );
        let stage = definition(stage_definition(base["stage"].as_str().expect("stage")));
        let locations: Vec<String> = stage
            .iter_errors(&document)
            .map(|error| error.instance_path().to_string())
            .collect();
        assert!(
            locations
                .iter()
                .any(|location| located_at_patch(location, "/results/0/cause/required")),
            "{name} is refused at the count: {locations:?}"
        );
    }
}

/// The exhaustive exception admits only a value-free vacuous certificate.
#[trace("TC-431", "FR-331-AC-60")]
#[test]
fn tc_431_exhaustive_certificate_is_only_conditional_vacuous() {
    let result_schema = definition("Result");
    let document = composed(&positive("exhaustive-vacuous-conditional-outcome"));
    let whole = validator();
    assert!(
        whole.is_valid(&document),
        "published vacuous outcome is admitted"
    );
    let adverse = parsed(VECTORS)["adverse"]
        .as_array()
        .expect("adverse vectors")
        .iter()
        .find(|vector| vector["name"] == "exhaustive-with-nonvacuous-certificate")
        .expect("published non-vacuous certificate adverse vector")
        .clone();
    let mut refused = document.clone();
    assert_eq!(apply(&mut refused, &adverse["patch"][0]), Ok(()));
    assert!(
        !whole.is_valid(&refused),
        "published non-vacuous certificate is refused"
    );
    let original = document["results"][0].clone();
    assert!(
        result_schema.is_valid(&original),
        "vacuous certificate is admitted"
    );
    let certificate = original["certificate"].clone();
    let certificate_schema = definition("ProbabilityCertificate");
    for (member, payload) in [
        ("ranking", json!([{"state": "AQ", "rank": 1}])),
        (
            "policy",
            json!([{"state": "AQ", "choice": {"type": "reset"}}]),
        ),
        (
            "components",
            json!([{"value": {"numerator": "1", "denominator": "2"}, "gain": {"numerator": "1", "denominator": "3"}, "bias": []}]),
        ),
    ] {
        for payload in [payload, json!([])] {
            let mut result = original.clone();
            result["certificate"][member] = payload;
            assert!(
                certificate_schema.is_valid(&result["certificate"]),
                "{member} is well shaped before the exhaustive restriction"
            );
            assert!(
                !result_schema.is_valid(&result),
                "vacuous exhaustive certificate forbids {member}, even empty"
            );
        }
    }
    let mut other_kind = original.clone();
    other_kind["kind"] = json!("refinement");
    assert!(
        !result_schema.is_valid(&other_kind),
        "vacuous certificate is confined to probabilistic results"
    );
    other_kind
        .as_object_mut()
        .expect("result object")
        .remove("certificate");
    assert!(
        result_schema.is_valid(&other_kind),
        "ordinary exhaustive results of another kind remain admitted"
    );
    let mut valued = original.clone();
    valued["certificate"]["values"] =
        json!([{"state": "AQ", "value": {"numerator": "0", "denominator": "1"}}]);
    assert!(
        !result_schema.is_valid(&valued),
        "vacuous certificate carries no values"
    );
    let mut without_certificate = original.clone();
    without_certificate
        .as_object_mut()
        .expect("result object")
        .remove("certificate");
    assert!(
        result_schema.is_valid(&without_certificate),
        "ordinary exhaustive result needs no certificate"
    );
    for mut result in [original.clone(), without_certificate] {
        result["evidence"] = json!({});
        assert!(
            !result_schema.is_valid(&result),
            "exhaustive evidence is always refused"
        );
    }
    let mut exact = certificate.clone();
    exact
        .as_object_mut()
        .expect("certificate object")
        .remove("conditional");
    exact["kind"] = json!("exact");
    for conditional in [
        json!({"mode": "ratio", "numerator": exact, "denominator": exact}),
        json!({"mode": "optimum", "post": exact, "reset": exact}),
        json!({}),
        json!({"mode": "unknown"}),
        json!({"mode": "vacuous", "denominator": exact}),
    ] {
        let mut result = original.clone();
        result["certificate"]["conditional"] = conditional;
        assert!(
            !result_schema.is_valid(&result),
            "non-vacuous or malformed conditional is refused: {result}"
        );
    }
    let mut missing = original.clone();
    missing["certificate"]
        .as_object_mut()
        .expect("certificate object")
        .remove("conditional");
    assert!(
        !result_schema.is_valid(&missing),
        "conditional member is required"
    );
    for basis in [
        json!({"type": "bounded-complete", "depth": 0}),
        json!({"type": "inductive", "depth": 0}),
        json!({"type": "reduced", "reductions": [{"reduction": "copy-swap", "parameters": {"classes": [["t1", "t2"]]}, "row": "HP-2 with swappable variables"}]}),
        json!({"type": "witnessed", "sources": [{"type": "explored"}]}),
        json!({"type": "bounded-proof", "checks": 1}),
    ] {
        let mut result = original.clone();
        if basis["type"] == "bounded-proof" {
            result["certification"] = json!("uncertified");
            result["scope"] = json!([]);
        }
        result["basis"] = basis;
        let mut bare = result.clone();
        bare.as_object_mut()
            .expect("result object")
            .remove("certificate");
        assert!(
            result_schema.is_valid(&bare),
            "other basis is well shaped: {bare}"
        );
        assert!(
            !result_schema.is_valid(&result),
            "other basis still forbids certificates: {result}"
        );
        bare["evidence"] = json!({});
        assert!(
            !result_schema.is_valid(&bare),
            "other basis still forbids evidence: {bare}"
        );
    }
    let mut result = original;
    result["certificate"] = exact;
    result["basis"] = json!({"type": "exact-value", "value": {"numerator": "0", "denominator": "1"}, "reductions": []});
    result["certificate_check"] = json!({
        "identity": result["certificate"]["identity"].clone(),
        "checker": "expanded",
        "result": "accepted"
    });
    assert!(
        result_schema.is_valid(&result),
        "ordinary exact value remains admitted"
    );
    for value in [
        json!(null),
        json!(0),
        json!({"numerator": "0", "denominator": "0"}),
    ] {
        result["basis"]["value"] = value;
        assert!(
            !result_schema.is_valid(&result),
            "exact value requires a Rational: {result}"
        );
    }
    result["basis"]
        .as_object_mut()
        .expect("basis object")
        .remove("value");
    assert!(!result_schema.is_valid(&result), "exact value is required");
}

/// The request's `package` is the unpadded base64url of the checked package's
/// RFC 8785 bytes.
#[trace("TC-431", "FR-331-AC-18")]
#[test]
fn tc_431_package_member_carries_the_v2_bytes_of_its_package() {
    let request = composed(&positive("kani-request"));
    let text = request["request"]["package"]
        .as_str()
        .expect("package is a string");
    assert!(!text.contains('='), "no padding");
    let bytes = decode(text).expect("package decodes under the strict rule");
    assert_eq!(bytes, package_bytes(), "package is the v2 RFC 8785 bytes");
    assert_eq!(encode(&bytes), text, "one spelling per byte string");
    let package: Value = serde_json::from_slice(&bytes).expect("v2 bytes parse");
    assert_eq!(
        jcs_canonicalize(&package).expect("canonicalizes"),
        bytes,
        "the bytes are already canonical"
    );
    assert_eq!(package["contract_version"], "filament.checked-package/v2");
}

/// Provider V1 admits the opaque request envelope; the embedded V2 package
/// schema independently qualifies the appended clock-predicate node.
#[trace("TC-431", "FR-331-AC-18", "FR-322-AC-554")]
#[test]
fn clock_predicate_request_carries_package_bytes_through_provider_v1() {
    let vector = parsed(CLOCK_PREDICATE_PROVIDER_VECTOR);
    assert_eq!(vector["name"], "clock-predicate-request");

    let mut package = parsed(PACKAGE_FIXTURE);
    let clock_vectors = parsed(CLOCK_PREDICATE_VECTORS);
    package["semantic_graph"]["nodes"]
        .as_array_mut()
        .expect("package graph nodes")
        .push(clock_vectors["positive_node"].clone());
    let bytes = jcs_canonicalize(&package).expect("clock-predicate package canonicalizes");

    let base = positive(
        vector["base_positive_vector"]
            .as_str()
            .expect("provider base vector name"),
    );
    let mut document = composed(&base);
    document["request"]["package"] = json!(encode(&bytes));
    assert_eq!(
        errors(&validator(), &document),
        Vec::<String>::new(),
        "provider V1 admits the opaque package byte string"
    );

    let embedded = decode(
        document["request"]["package"]
            .as_str()
            .expect("request package bytes"),
    )
    .expect("provider package uses canonical base64url");
    assert_eq!(
        embedded, bytes,
        "provider request carries the authored V2 package"
    );
    let package_validator = jsonschema::options()
        .build(&parsed(CHECKED_PACKAGE_SCHEMA))
        .expect("checked-package V2 schema compiles");
    assert_eq!(
        errors(&package_validator, &package),
        Vec::<String>::new(),
        "the embedded V2 package admits its clock_predicate node"
    );
}

/// The strict decoder and the schema's `Base64Url` pattern agree: both refuse
/// each non-canonical spelling and both admit every encoding.
#[trace("TC-431", "FR-331-AC-18")]
#[test]
fn tc_431_noncanonical_package_spellings_refuse() {
    let pattern = definition("Base64Url");
    for spelling in ["eyJhIjoxfQ==", "+/+/", "eyJhIjoxfR", "eyJhI", "eyJhIjoxfQ="] {
        assert_eq!(decode(spelling), None, "the decoder refuses {spelling}");
        assert!(
            !pattern.is_valid(&Value::String(spelling.into())),
            "the schema refuses {spelling}"
        );
    }
    let mut samples: Vec<Vec<u8>> = (0..=255_u8).map(|byte| vec![byte]).collect();
    samples.extend((0..=255_u8).map(|byte| vec![0xff, byte]));
    samples.extend((0..=255_u8).map(|byte| vec![byte, 0x00, 0xff]));
    samples.push(Vec::new());
    samples.push(b"#[kani::proof]".to_vec());
    for bytes in samples {
        let text = encode(&bytes);
        assert_eq!(decode(&text), Some(bytes.clone()), "{text} round-trips");
        assert!(
            pattern.is_valid(&Value::String(text.clone())),
            "the schema admits {text}"
        );
    }
}

/// Every base64url member of every positive vector decodes, including each
/// byte-provision entry's bytes.
#[trace("TC-431", "FR-331-AC-18")]
#[test]
fn tc_431_vector_byte_members_decode() {
    for vector in positives() {
        let document = composed(&vector);
        for artifact in document["artifacts"].as_array().into_iter().flatten() {
            decode(artifact["bytes"].as_str().expect("artifact bytes"))
                .expect("artifact bytes decode");
        }
        for entry in document["request"]["provision"]
            .as_array()
            .into_iter()
            .flatten()
        {
            decode(entry["bytes"].as_str().expect("provision bytes"))
                .expect("provision bytes decode");
        }
    }
}

/// The row of FR-331's Kani results table a Kani result entry stands for.
fn kani_row(result: &Value, counterexamples: &[Value]) -> String {
    let value = result["result"].as_str().expect("result value");
    if let Some(spelling) = result["basis"]["type"].as_str() {
        return format!("{value}:{spelling}");
    }
    if let Some(position) = result["counterexample"].as_u64() {
        let entry = &counterexamples[usize::try_from(position).expect("position fits")];
        let arm = if entry.get("transcript").is_some() {
            "transcript"
        } else {
            "counterexample"
        };
        return format!("{value}:{arm}");
    }
    let cause = result["cause"]["type"].as_str();
    let diagnostic = result["diagnostic"]["code"].as_str().map(|code| {
        let detail = &result["diagnostic"]["detail"];
        let absent = if detail.get("absent").is_some() {
            "+absent"
        } else {
            ""
        };
        format!(
            "{code}/{}{absent}",
            result["diagnostic"]["cause"]
                .as_str()
                .expect("diagnostic cause")
        )
    });
    match (cause, diagnostic) {
        (Some("limit-reached"), _) => {
            let setting = result["cause"]["setting"].as_str().expect("setting");
            assert!(setting.starts_with("kani."), "Kani setting {setting}");
            format!("{value}:limit-reached")
        }
        (Some(cause), _) => format!("{value}:{cause}"),
        (None, Some(diagnostic)) => format!("{value}:{diagnostic}"),
        (None, None) => value.to_owned(),
    }
}

/// The Kani vectors carry one result for each row of FR-331's Kani results
/// table, each `declined` cause separately.
#[trace("TC-431", "FR-331-AC-20")]
#[test]
fn tc_431_kani_vectors_cover_every_table_row() {
    let mut rows = BTreeSet::new();
    for vector in positives()
        .iter()
        .filter(|vector| vector["stage"] == "outcome")
    {
        let document = &vector["document"];
        let counterexamples = document["counterexamples"]
            .as_array()
            .expect("counterexamples");
        for result in document["results"].as_array().expect("results") {
            if result["backend"] == "kani" && result["cause"]["type"] != "proof-not-certified" {
                rows.insert(kani_row(result, counterexamples));
            }
        }
    }
    let table: BTreeSet<String> = [
        "proved:bounded-proof",
        "inconclusive:kani_vacuous_proof",
        "refuted:counterexample",
        "refuted:transcript",
        "inconclusive:unwind",
        "inconclusive:evaluation-stopped",
        "declined:refused",
        "declined:invalid-input",
        "declined:incomplete-input",
        "unsupported:unsupported_projection/tool-unavailable+absent",
        "incomplete:timed-out",
        "incomplete:limit-reached",
        "incomplete:cancelled",
        "inconclusive:replay-parity",
        "inconclusive:replay-refused",
        "tested",
        "failed:tool-failure",
        "failed:unsupported_projection/tool-unavailable",
        "failed:runtime_invariant/established-invariant-broken",
    ]
    .iter()
    .map(|row| (*row).to_owned())
    .collect();
    assert_eq!(rows, table, "one Kani vector result per table row");
}

/// The item-level defects FR-290 settles per item (absent kind, unknown
/// backend, unknown evidence kind) are admitted on the wire, while an item
/// without `candidates` is refused before consumption.
#[trace("TC-431", "FR-331-AC-4")]
#[test]
fn tc_431_item_level_causes_reach_negotiation() {
    let validator = validator();
    let document = composed(&positive("request-item-level-defects"));
    assert!(validator.is_valid(&document));
    let mut missing = document.clone();
    assert_eq!(
        apply(
            &mut missing,
            &serde_json::json!({"op": "remove", "path": "/request/items/0/candidates"}),
        ),
        Ok(()),
        "candidate removal applies"
    );
    assert!(!validator.is_valid(&missing));
}

/// The bound kind FSL's `DomainKind::finite_kind` pairs with each ADR-014
/// domain kind, or `None` for a kind no finite bound stands for.
fn finite_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "collection" | "population" => Some("cardinality"),
        "integer" => Some("integer-range"),
        "recursive" => Some("depth"),
        "quantity" | "loop" | "infinite-trace" => None,
        other => panic!("unknown domain kind {other}"),
    }
}

/// Each of the seven ADR-014 domain kinds paired with each of the three
/// bound types: a `ProofBound` is admitted exactly when the bound is the one
/// its kind takes, and a missing or unknown kind is refused.
#[trace("TC-431", "FR-331-AC-21")]
#[test]
fn tc_431_proof_bound_kind_and_bound_pair_as_adr_014_pairs_them() {
    let proof_bound = definition("ProofBound");
    let domain = serde_json::json!({"type": "node", "node": {"package": "example", "path": ["Example", "Account"], "ordinal": 0}, "path": []});
    let bounds = [
        (
            "cardinality",
            serde_json::json!({"type": "cardinality", "maximum": 4}),
        ),
        (
            "integer-range",
            serde_json::json!({"type": "integer-range", "lower": "0", "upper": "9"}),
        ),
        ("depth", serde_json::json!({"type": "depth", "maximum": 3})),
    ];
    let kinds = [
        "collection",
        "population",
        "integer",
        "recursive",
        "quantity",
        "loop",
        "infinite-trace",
    ];
    let mut admitted = 0;
    for kind in kinds {
        for (bound_type, bound) in &bounds {
            let candidate = serde_json::json!({"domain": domain, "kind": kind, "bound": bound});
            let expected = finite_kind(kind) == Some(*bound_type);
            assert_eq!(
                proof_bound.is_valid(&candidate),
                expected,
                "{kind} with {bound_type}"
            );
            admitted += usize::from(expected);
        }
    }
    assert_eq!(admitted, 4, "exactly four of the 21 pairs are admitted");
    let (_, bound) = &bounds[1];
    assert!(!proof_bound.is_valid(&serde_json::json!({"domain": domain, "bound": bound})));
    assert!(
        !proof_bound
            .is_valid(&serde_json::json!({"domain": domain, "kind": "string", "bound": bound}))
    );
}

/// A descriptor that advertises a `bounded` mode carries a nonempty
/// `domains`; one without it is refused (the FR-290 `invalid-domains`
/// registration refusal), and an unbounded-only descriptor may omit it.
/// A present `domains` that is empty, holds a non-boundable or unknown kind
/// or repeats a kind is refused on every descriptor, unbounded-only included.
#[trace("TC-431", "FR-331-AC-22")]
#[test]
fn tc_431_bounded_descriptors_carry_domains() {
    let descriptor = definition("BackendDescriptor");
    let mut bounded = 0;
    for vector in positives() {
        for entry in vector["document"]["manifest"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let advertises = entry["advertises"].as_array().expect("advertises");
            if advertises.iter().any(|pair| pair["mode"] == "bounded") {
                let domains = entry["domains"]
                    .as_array()
                    .expect("bounded descriptor has domains");
                assert!(!domains.is_empty(), "domains is nonempty");
                bounded += 1;
            }
        }
    }
    assert!(bounded > 0, "a bounded descriptor is exercised");
    let unbounded_only = serde_json::json!({
        "backend": "fsl-model-check",
        "tool": {"name": "fsl-analyze", "version": "0.1.0"},
        "advertises": [{"kind": "temporal-satisfaction", "mode": "unbounded"}],
        "fairness_kinds": ["weak"]
    });
    assert!(
        descriptor.is_valid(&unbounded_only),
        "unbounded-only may omit domains"
    );
    let mut bounded_without = unbounded_only.clone();
    bounded_without["advertises"] = serde_json::json!([
        {"kind": "temporal-satisfaction", "mode": "unbounded"},
        {"kind": "temporal-satisfaction", "mode": "bounded"}
    ]);
    assert!(
        !descriptor.is_valid(&bounded_without),
        "a bounded mode requires domains"
    );
    for malformed in [
        serde_json::json!([]),
        serde_json::json!(["quantity"]),
        serde_json::json!(["size"]),
        serde_json::json!(["integer", "integer"]),
    ] {
        bounded_without["domains"] = malformed.clone();
        assert!(
            !descriptor.is_valid(&bounded_without),
            "bounded descriptor with domains {malformed} is refused"
        );
        let mut unbounded_malformed = unbounded_only.clone();
        unbounded_malformed["domains"] = malformed.clone();
        assert!(
            !descriptor.is_valid(&unbounded_malformed),
            "unbounded-only descriptor with domains {malformed} is refused"
        );
    }
}

/// Owner-derived canonical transport bindings, not a substitute for native
/// key-body admission or checker qualification. Expected references and
/// rule pairs are independent of the schema/vector inventories.
#[trace("TC-431", "FR-331-AC-25", "FR-331-AC-27", "FR-412-AC-8")]
#[test]
fn tc_431_canonical_key_bindings_are_complete() {
    let schema = parsed(SCHEMA);
    let certificate = &schema["$defs"]["LegacyProbabilityCertificate"]["properties"];
    for field in ["values", "ranking", "policy"] {
        assert_eq!(
            certificate[field]["items"]["properties"]["state"]["$ref"],
            "#/$defs/ProbabilityProductKey",
            "complete key for {field}"
        );
    }
    assert_eq!(
        certificate["components"]["items"]["properties"]["bias"]["items"]["properties"]["state"]["$ref"],
        "#/$defs/ProbabilityProductKey"
    );
    assert_eq!(
        certificate["policy"]["items"]["properties"]["choice"]["$ref"],
        "#/$defs/ProbabilityPolicyChoice"
    );
    assert_eq!(
        schema["$defs"]["ProbabilityPolicyChoice"]["oneOf"][0]["$ref"],
        "#/$defs/TransitionIdentity"
    );
    for shape in ["ProductStateLocus", "HyperProductStateLocus"] {
        assert_eq!(
            schema["$defs"][shape]["properties"]["automaton_state"]["$ref"],
            "#/$defs/AutomatonStateKey"
        );
    }
    assert_eq!(
        schema["$defs"]["HyperProductStateLocus"]["properties"]["witness_set"]["items"]["properties"]
            ["automaton_state"]["$ref"],
        "#/$defs/AutomatonStateKey"
    );

    let rejection = definition("CertificateRejected");
    let mut admitted = 0;
    for rule in CERTIFICATE_RULES {
        let expected = matches!(
            rule,
            "inequality-fails" | "rank-missing" | "rank-broken" | "threshold-missed"
        );
        let candidate = serde_json::json!({"type": "certificate-rejected", "rule": rule,
            "at": {"product_key": "AQ"}});
        assert_eq!(
            rejection.is_valid(&candidate),
            expected,
            "probability locus / {rule}"
        );
        admitted += usize::from(expected);
    }
    assert_eq!(admitted, 4);
    for rule in ["inequality-fails", "threshold-missed"] {
        assert!(
            !rejection.is_valid(&serde_json::json!({"type": "certificate-rejected",
            "rule": rule, "at": state(1)}))
        );
    }
    let locus = definition("ProbabilityProductStateLocus");
    for invalid in [
        serde_json::json!({}),
        serde_json::json!({"product_key": "AQ=="}),
        serde_json::json!({"product_key": "AQ", "state": "AQ"}),
    ] {
        assert!(!locus.is_valid(&invalid));
    }

    // Independent exact octet oracle: FSL TC-525's parameter-free Counter
    // deadlock-freedom safety key. Codec/JCS checks only, not translation.
    let octets = br#"["filament.automaton-state-key/v1",[["deadlock-freedom"],"filament.temporal.infinite-trace/v1","infinite",[]],["safety",[[[[[],"positive"]],[],[],[]]]]]"#;
    assert_eq!(
        jcs_canonicalize(&serde_json::from_slice::<Value>(octets).expect("literal canonical key"))
            .expect("JCS"),
        octets.to_vec()
    );
    let spelling = encode(octets);
    assert_eq!(decode(&spelling), Some(octets.to_vec()));
    assert!(definition("AutomatonStateKey").is_valid(&serde_json::json!(spelling)));
}

// Normative rule inventory, independent of both schema and vector contents.
const CERTIFICATE_RULES: [&str; 38] = [
    "initial-missing",
    "successor-missing",
    "bad-state",
    "not-partition",
    "backward-edge",
    "witness-fails",
    "query-mismatch",
    "shape-mismatch",
    "proof-step-invalid",
    "not-refutation",
    "initial-mismatch",
    "successors-differ",
    "step-fails",
    "post-differs",
    "malformed",
    "undefined-member",
    "violating-member",
    "predicate-undefined",
    "rank-missing",
    "rank-broken",
    "order-broken",
    "count-broken",
    "inequality-fails",
    "threshold-missed",
    "non-zeno-mismatch",
    "unreached-node",
    "extra-edge",
    "box-shape",
    "a",
    "b",
    "c",
    "d",
    "initial",
    "picard",
    "successor",
    "jump",
    "coverage",
    "claim",
];

/// The closed rule inventory is authored independently of the schema and
/// fixture data. Removing a rule from both cannot make this check pass.
/// This covers every rule at least once, not every rule/locus pair or an
/// actual checker's context-dependent applicability.
#[trace("TC-431", "FR-331-AC-25")]
#[test]
fn tc_431_certificate_rules_have_positive_coverage() {
    let expected: BTreeSet<&str> = CERTIFICATE_RULES.into_iter().collect();
    let vectors = positives();
    let mut covered = BTreeSet::new();
    for vector in &vectors {
        if let Some(results) = vector["document"]["results"].as_array() {
            for result in results {
                let cause = &result["cause"];
                if cause["type"] == "certificate-rejected" {
                    covered.insert(cause["rule"].as_str().expect("rejection rule"));
                }
            }
        }
    }
    assert_eq!(covered, expected, "every owned rule has a positive vector");

    let schema = parsed(SCHEMA);
    let branches = schema["$defs"]["CertificateRejected"]["oneOf"]
        .as_array()
        .expect("rejection branches");
    let mut admitted = BTreeSet::new();
    for branch in branches {
        let rule = &branch["properties"]["rule"];
        if let Some(values) = rule["enum"].as_array() {
            for value in values {
                admitted.insert(value.as_str().expect("closed rule spelling"));
            }
        } else {
            admitted.insert(rule["const"].as_str().expect("single rule spelling"));
        }
    }
    assert_eq!(
        admitted, expected,
        "schema retains the entire owned rule set"
    );
}

/// Independent finite rule/shape and required-field controls. These are
/// schema-only transport samples, not canonical automaton identity evidence
/// or production-reader/checker qualification.
#[trace("TC-431", "FR-331-AC-25", "FR-331-AC-27")]
#[test]
fn tc_431_hyper_loci_have_closed_shapes_and_rule_pairs() {
    let rejection = definition("CertificateRejected");
    let tuple_shape = definition("HyperTransitionTupleLocus");
    let state_shape = definition("HyperProductStateLocus");
    let first = state(1);
    let second = state(2);
    let tuple = serde_json::json!({"transitions": [
        {"pre_state": first, "transition": {"type": "transition", "operation": "set", "receiver": null, "arguments": [{"type": "integer", "value": "0"}]}, "post_state": first, "result": null},
        {"pre_state": first, "transition": {"type": "transition", "operation": "set", "receiver": null, "arguments": [{"type": "integer", "value": "1"}]}, "post_state": second, "result": null}
    ]});
    let empty_witnesses =
        serde_json::json!({"states": [], "automaton_state": "AQ", "witness_set": []});
    let nonempty_witnesses = serde_json::json!({"states": [], "automaton_state": "AQ", "witness_set": [
        {"states": [first, second], "automaton_state": "Ag"}
    ]});
    let member = serde_json::json!({"member": "components"});
    for rule in CERTIFICATE_RULES {
        let hyper_state_rule = matches!(
            rule,
            "initial-missing"
                | "successor-missing"
                | "not-partition"
                | "backward-edge"
                | "witness-fails"
                | "malformed"
                | "undefined-member"
                | "violating-member"
        );
        for (at, expected) in [
            (
                &tuple,
                matches!(rule, "undefined-member" | "violating-member"),
            ),
            (&empty_witnesses, hyper_state_rule),
            (&nonempty_witnesses, hyper_state_rule),
            (&member, rule == "malformed"),
        ] {
            let cause = serde_json::json!({"type": "certificate-rejected", "rule": rule, "at": at});
            assert_eq!(rejection.is_valid(&cause), expected, "rule {rule} at {at}");
        }
    }
    assert!(tuple_shape.is_valid(&tuple));
    assert!(!state_shape.is_valid(&tuple), "tuple is not a state locus");
    for at in [&empty_witnesses, &nonempty_witnesses] {
        assert!(state_shape.is_valid(at));
        assert!(!tuple_shape.is_valid(at), "state locus is not a tuple");
        for field in ["states", "automaton_state", "witness_set"] {
            let mut missing = at.clone();
            missing.as_object_mut().expect("state object").remove(field);
            assert!(
                !state_shape.is_valid(&missing),
                "empty universal key requires {field}"
            );
        }
    }
    for edge in 0..2 {
        for field in ["pre_state", "transition", "post_state", "result"] {
            let mut missing = tuple.clone();
            missing["transitions"][edge]
                .as_object_mut()
                .expect("edge object")
                .remove(field);
            assert!(
                !tuple_shape.is_valid(&missing),
                "edge {edge} requires {field}"
            );
        }
        for field in ["type", "operation", "receiver", "arguments"] {
            let mut missing = tuple.clone();
            missing["transitions"][edge]["transition"]
                .as_object_mut()
                .expect("transition object")
                .remove(field);
            assert!(
                !tuple_shape.is_valid(&missing),
                "transition {edge} requires {field}"
            );
        }
    }
    for result in [
        serde_json::json!(null),
        serde_json::json!({"type": "null"}),
        serde_json::json!({"type": "boolean", "value": true}),
    ] {
        let mut with_result = tuple.clone();
        with_result["transitions"][0]["result"] = result;
        assert!(
            tuple_shape.is_valid(&with_result),
            "none and typed results are distinct admitted shapes"
        );
    }
    for result in [
        serde_json::json!(false),
        serde_json::json!(0),
        serde_json::json!({}),
    ] {
        let mut untyped = tuple.clone();
        untyped["transitions"][0]["result"] = result;
        assert!(!tuple_shape.is_valid(&untyped), "untyped result is refused");
    }
    for existential_count in 0..=2 {
        let mut candidate = nonempty_witnesses.clone();
        candidate["witness_set"][0]["states"]
            .as_array_mut()
            .expect("existential tuple")
            .truncate(existential_count);
        assert_eq!(
            state_shape.is_valid(&candidate),
            existential_count == 2,
            "n=0 requires m>=2"
        );
    }
    let mut protocol = tuple.clone();
    protocol["transitions"][0]["transition"] = serde_json::json!({"type": "protocol-transition"});
    assert!(!tuple_shape.is_valid(&protocol));
    let mut extra_edge = tuple.clone();
    extra_edge["transitions"][0]["extra"] = serde_json::json!(true);
    assert!(!tuple_shape.is_valid(&extra_edge));
    let mut extra_locus = tuple.clone();
    extra_locus["automaton_state"] = serde_json::json!("AQ");
    assert!(!tuple_shape.is_valid(&extra_locus));
    let empty_tuple = serde_json::json!({"transitions": []});
    assert!(!tuple_shape.is_valid(&empty_tuple));
    assert!(!tuple_shape.is_valid(&serde_json::json!({})));
    // A state-only projection can match the global state union, but must
    // still be refused for an HP-1 body failure by the context-aware reader.
    // That semantic obligation remains BP-13/14, not asserted by this test.
    let projection = serde_json::json!({"states": [first, first]});
    assert!(state_shape.is_valid(&projection));
    assert!(!tuple_shape.is_valid(&projection));
}

/// The `at` forms FR-331 catalogues, spelled here independently of the schema
/// and the vectors: a query part is `unrolling`, `base`, `step` or
/// `step/<row>` (FSL FR-338's specified spelling); a proof step is `{part,
/// index}`; a product state is `{model_state, automaton_state}`; a model
/// state is `{key}`; a state-graph entry is `{entry}`;
/// a simulation step always carries `position`, `edge` and `verdict`, null
/// when absent. Each rule is admitted exactly at the forms listed with it.
#[trace("TC-431", "FR-331-AC-24", "FR-331-AC-25")]
#[test]
fn tc_431_certificate_loci_are_the_catalogued_spellings() {
    let rejection = definition("CertificateRejected");
    let part = definition("QueryPart");
    let model_state = state(1);
    let verdict = serde_json::json!({"kind": "NoAbstractMatch", "position": "1",
        "transition": {"type": "transition", "operation": "inc", "receiver": null, "arguments": []}});
    let loci: [(Value, &[&str]); 9] = [
        (
            serde_json::json!("step/3"),
            &[
                "query-mismatch",
                "shape-mismatch",
                "malformed",
                "not-refutation",
            ],
        ),
        (
            serde_json::json!({"part": "step/3", "index": "7"}),
            &["proof-step-invalid", "not-refutation"],
        ),
        (
            serde_json::json!({"model_state": model_state, "automaton_state": "AQ"}),
            &[
                "initial-missing",
                "successor-missing",
                "bad-state",
                "not-partition",
                "backward-edge",
                "witness-fails",
                "shape-mismatch",
            ],
        ),
        (
            model_state.clone(),
            &[
                "initial-missing",
                "successor-missing",
                "bad-state",
                "predicate-undefined",
                "rank-missing",
                "rank-broken",
                "order-broken",
                "count-broken",
                "malformed",
            ],
        ),
        (serde_json::json!({"entry": "2"}), &["malformed"]),
        (
            serde_json::json!({"position": "0", "edge": null, "verdict": null}),
            &[
                "initial-mismatch",
                "successors-differ",
                "bad-state",
                "malformed",
            ],
        ),
        (
            serde_json::json!({"position": "0", "edge": "1", "verdict": null}),
            &["post-differs"],
        ),
        (
            serde_json::json!({"position": "0", "edge": "1", "verdict": verdict}),
            &["step-fails"],
        ),
        (
            serde_json::json!("base"),
            &[
                "query-mismatch",
                "shape-mismatch",
                "malformed",
                "not-refutation",
            ],
        ),
    ];
    for (at, rules) in &loci {
        for rule in CERTIFICATE_RULES {
            let cause = serde_json::json!({"type": "certificate-rejected", "rule": rule, "at": at});
            assert_eq!(
                rejection.is_valid(&cause),
                rules.contains(&rule),
                "rule {rule} at {at}"
            );
        }
    }
    for spelling in [
        "unrolling",
        "base",
        "step",
        "step/0",
        "step/7",
        "step/18446744073709551615",
    ] {
        assert!(
            part.is_valid(&serde_json::json!(spelling)),
            "{spelling} is a query part"
        );
    }
    for spelling in [
        "Step",
        "loop",
        "step/",
        "step/01",
        "step/-1",
        "step/+1",
        "step/1.0",
        "step/ 1",
        "step/1/2",
        "step/18446744073709551616",
        "base/0",
        "unrolling/0",
        "step3",
    ] {
        assert!(
            !part.is_valid(&serde_json::json!(spelling)),
            "{spelling} is not a query part"
        );
    }
    let maximum = u64::MAX.to_string();
    for length in 1..=maximum.len() + 1 {
        for row in [format!("1{}", "0".repeat(length - 1)), "9".repeat(length)] {
            let canonical = row
                .parse::<u64>()
                .is_ok_and(|value| value.to_string() == row);
            assert_eq!(
                part.is_valid(&serde_json::json!(format!("step/{row}"))),
                canonical,
                "step/{row} is admitted exactly when {row} is a canonical u64"
            );
        }
    }
    // The member names and nesting of other spellings are refused at every rule.
    for at in [
        serde_json::json!({"state": model_state, "automaton_state": "AQ"}),
        serde_json::json!({"state": model_state}),
        serde_json::json!({"position": "0"}),
        serde_json::json!({"position": "0", "edge": "1"}),
        serde_json::json!({"entry": 2}),
    ] {
        for rule in CERTIFICATE_RULES {
            let cause = serde_json::json!({"type": "certificate-rejected", "rule": rule, "at": at});
            assert!(
                !rejection.is_valid(&cause),
                "rule {rule} at {at} is refused"
            );
        }
    }
    // FR-149's verdict is tagged by `kind`, with decimal-string integers.
    let step_verdict = definition("StepVerdict");
    for admitted in [
        serde_json::json!({"kind": "InitialNotAbstract", "initial": "0"}),
        serde_json::json!({"kind": "StutterChanged", "position": "2"}),
        serde_json::json!({"kind": "AbstractStepRejected", "position": "2",
            "transition": {"type": "transition", "operation": "inc", "receiver": null, "arguments": []},
            "cause": {"kind": "Postcondition"}}),
        serde_json::json!({"kind": "UndefinedEvaluation",
            "where": {"position": "1", "state_key": model_state, "locus": "contract"}, "cause": "family"}),
        serde_json::json!({"kind": "Undetermined", "cause": "UndecidedSuccessor",
            "evaluation": {"outcome": "incomplete", "limit": "integer_bits"}}),
    ] {
        assert!(
            step_verdict.is_valid(&admitted),
            "{admitted} is a step verdict"
        );
    }
    for refused in [
        serde_json::json!({"kind": "StutterChanged", "position": 2}),
        serde_json::json!({"kind": "Divergence", "constraint": {
            "kind": "weak", "operation": "eventually", "granularity": "whole"}}),
        serde_json::json!({"kind": "AbstractStepRejected", "position": "2",
            "transition": {"type": "transition", "operation": "inc", "receiver": null, "arguments": []},
            "cause": {"type": "Postcondition"}}),
        serde_json::json!({"type": "replay-parity"}),
        serde_json::json!({"kind": "Undetermined", "cause": "UndecidedSuccessor",
            "evaluation": {"outcome": "incomplete"}}),
    ] {
        assert!(
            !step_verdict.is_valid(&refused),
            "{refused} is not a step verdict"
        );
    }
}

/// FR-331-AC-24 (TC-431): `StepVerdict` admits each FSL FR-149 wire arm and
/// refuses missing members, unknown causes and kinds outside step checking.
#[trace("TC-431", "FR-331-AC-24", "FR-181-AC-21")]
#[test]
fn tc_431_step_verdicts_admit_the_closed_fsl_wire_forms() {
    let step_verdict = definition("StepVerdict");
    let state_key = state(1);
    let transition = serde_json::json!({
        "type": "transition",
        "operation": "inc",
        "receiver": {
            "type": "reference",
            "universe": {"package": "example/counter-cas", "path": ["model", "object_type", "ix://example/counter-cas/Counter"], "ordinal": 0},
            "object_type": {"owner_effective_type": null, "original": {"package": "example/counter-cas", "node": "ix://example/counter-cas/Counter"}},
            "identity": "63"
        },
        "arguments": []
    });
    for verdict in [
        serde_json::json!({"kind": "InitialNotAbstract", "initial": "0"}),
        serde_json::json!({"kind": "StutterChanged", "position": "2"}),
        serde_json::json!({"kind": "NoAbstractMatch", "position": "2", "transition": transition}),
        serde_json::json!({"kind": "AbstractStepRejected", "position": "2",
            "transition": {"type": "transition", "operation": "inc", "receiver": null, "arguments": []},
            "cause": {"kind": "Postcondition"}}),
        serde_json::json!({"kind": "AbstractClockGuard", "position": "2", "operation": "inc"}),
        serde_json::json!({"kind": "AbstractTimeInvariant", "position": "2", "model": "Spec"}),
        serde_json::json!({"kind": "Undefined", "position": "2"}),
        serde_json::json!({"kind": "UndefinedContract", "position": "2"}),
    ] {
        assert!(
            step_verdict.is_valid(&verdict),
            "{verdict} is a step verdict"
        );
    }

    for path in ["universe", "object_type", "identity"] {
        let mut incomplete = transition.clone();
        incomplete["receiver"]
            .as_object_mut()
            .expect("receiver object")
            .remove(path);
        let verdict = serde_json::json!({"kind": "NoAbstractMatch", "position": "2",
            "transition": incomplete});
        assert!(!step_verdict.is_valid(&verdict), "{verdict} omits {path}");
    }
    for identity in ["6", "6A"] {
        let mut malformed = transition.clone();
        malformed["receiver"]["identity"] = serde_json::json!(identity);
        let verdict = serde_json::json!({"kind": "NoAbstractMatch", "position": "2",
            "transition": malformed});
        assert!(
            !step_verdict.is_valid(&verdict),
            "{verdict} has invalid identity hex"
        );
    }

    for locus in [
        "atom",
        "activation",
        "capture",
        "contract",
        "terminal",
        "constraint",
        "invariant",
        "protocol",
        "mapping",
        "claim-predicate",
    ] {
        for cause in ["kernel", "family", "insufficient-data"] {
            let verdict = serde_json::json!({"kind": "UndefinedEvaluation",
                "where": {"position": "2", "state_key": state_key, "locus": locus},
                "cause": cause});
            assert!(
                step_verdict.is_valid(&verdict),
                "{verdict} is a step verdict"
            );
        }
    }
    for cause in [
        "MappingUndetermined",
        "UndecidedSuccessor",
        "ProtocolAssumptionNotEstablished",
    ] {
        let verdict = serde_json::json!({"kind": "Undetermined", "cause": cause,
            "evaluation": {"outcome": "incomplete", "limit": "integer_bits"}});
        assert!(
            step_verdict.is_valid(&verdict),
            "{verdict} is a step verdict"
        );
    }

    for verdict in [
        serde_json::json!({"kind": "NoAbstractMatch", "position": "2"}),
        serde_json::json!({"kind": "NoAbstractMatch", "position": "2", "transition": {
            "type": "protocol-transition", "operation": "inc", "receiver": null, "arguments": []}}),
        serde_json::json!({"kind": "NoAbstractMatch", "position": "2", "transition": {
            "type": "transition", "operation": "inc", "receiver": {
                "type": "reference",
                "universe": {"package": "example/counter-cas", "path": ["model", "object_type", "ix://example/counter-cas/Counter"], "ordinal": 0},
                "object_type": {"package": "example/counter-cas", "path": ["model", "object_type", "ix://example/counter-cas/Counter"], "ordinal": 0},
                "identity": "63"
            }, "arguments": []}}),
        serde_json::json!({"kind": "AbstractClockGuard", "position": "2", "operation": ""}),
        serde_json::json!({"kind": "AbstractTimeInvariant", "position": "2"}),
        serde_json::json!({"kind": "UndefinedEvaluation",
            "where": {"position": "2", "state_key": state_key, "locus": "fraction-value"},
            "cause": "family"}),
        serde_json::json!({"kind": "Undetermined", "cause": "Other",
            "evaluation": {"outcome": "refused"}}),
        serde_json::json!({"kind": "Undetermined", "cause": "UndecidedSuccessor",
            "evaluation": {"outcome": "incomplete"}}),
        serde_json::json!({"kind": "Divergence", "constraint": {
            "kind": "weak", "operation": "eventually", "granularity": "whole"}}),
        serde_json::json!({"kind": "StutterChanged", "position": "2", "extra": true}),
        serde_json::json!({"kind": "StutterChanged", "position": 2}),
    ] {
        assert!(
            !step_verdict.is_valid(&verdict),
            "{verdict} is not a step verdict"
        );
    }
}

/// A proof-step locus's `index` admits exactly the canonical decimal
/// spellings of `u64`: the schema's `U64String` agrees with Rust's `u64`
/// parse at every digit of `u64::MAX`, at every length up to one past it,
/// and on each non-canonical spelling.
#[trace("TC-431", "FR-331-AC-24")]
#[test]
fn tc_431_proof_step_index_admits_exactly_the_u64_range() {
    let pattern = definition("U64String");
    let maximum = u64::MAX.to_string();
    let mut samples: Vec<String> = ["", "00", "01", "-0", "-1", "+1", " 1", "1 ", "1.0", "1e3"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    for length in 1..=maximum.len() + 1 {
        samples.push(format!("1{}", "0".repeat(length - 1)));
        samples.push("9".repeat(length));
    }
    for prefix in 0..maximum.len() {
        for digit in '0'..='9' {
            for fill in ['0', '9'] {
                let tail = maximum.len() - prefix - 1;
                samples.push(format!(
                    "{}{digit}{}",
                    &maximum[..prefix],
                    fill.to_string().repeat(tail)
                ));
            }
        }
    }
    let mut admitted = 0;
    for sample in samples {
        let canonical = sample
            .parse::<u64>()
            .is_ok_and(|value| value.to_string() == sample);
        assert_eq!(
            pattern.is_valid(&Value::String(sample.clone())),
            canonical,
            "U64String admits {sample:?} exactly when it is a canonical u64"
        );
        admitted += usize::from(canonical);
    }
    assert!(admitted > 0, "some u64 spellings are exercised");
    assert!(pattern.is_valid(&Value::String(maximum)), "u64::MAX");
    assert!(
        !pattern.is_valid(&Value::String("18446744073709551616".into())),
        "u64::MAX + 1"
    );
}

/// FR-331-AC-30: `memory_models` is a nonempty, duplicate-free subset of
/// `sc`, `tso` and `ra`, carried only by a `temporal-satisfaction` descriptor.
#[trace("TC-431", "FR-331-AC-30")]
#[test]
fn tc_431_memory_models_is_a_nonempty_unique_subset_on_temporal_descriptors() {
    let descriptor = definition("BackendDescriptor");
    let base = serde_json::json!({
        "backend": "fsl-model-check",
        "tool": {"name": "fsl-analyze", "version": "0.1.0"},
        "advertises": [{"kind": "temporal-satisfaction", "mode": "unbounded"}],
        "fairness_kinds": ["weak"]
    });
    let with = |models: Value| {
        let mut entry = base.clone();
        entry["memory_models"] = models;
        entry
    };
    assert!(descriptor.is_valid(&base), "memory_models may be omitted");
    assert!(descriptor.is_valid(&with(serde_json::json!(["sc", "tso", "ra"]))));
    assert!(descriptor.is_valid(&with(serde_json::json!(["ra"]))));
    assert!(!descriptor.is_valid(&with(serde_json::json!([]))), "empty");
    assert!(
        !descriptor.is_valid(&with(serde_json::json!(["sc", "sc"]))),
        "repeated"
    );
    assert!(
        !descriptor.is_valid(&with(serde_json::json!(["arm"]))),
        "unknown"
    );
    let mut other = serde_json::json!({
        "backend": "smt",
        "tool": {"name": "z3", "version": "4.13.4"},
        "advertises": [{"kind": "operation-contract", "mode": "unbounded"}],
        "bounds": {"max_cases": 10000}
    });
    assert!(
        descriptor.is_valid(&other),
        "an operation-contract descriptor is valid without memory_models"
    );
    other["memory_models"] = serde_json::json!(["sc"]);
    assert!(
        !descriptor.is_valid(&other),
        "not a temporal-satisfaction descriptor"
    );
    let mut mixed = other.clone();
    mixed["advertises"] = serde_json::json!([
        {"kind": "operation-contract", "mode": "unbounded"},
        {"kind": "temporal-satisfaction", "mode": "unbounded"}
    ]);
    mixed["fairness_kinds"] = serde_json::json!(["weak"]);
    assert!(
        descriptor.is_valid(&mixed),
        "a descriptor that also advertises temporal-satisfaction may carry it"
    );
}

/// FR-331-AC-37: every descriptor carries `tool` `{name, version}`: the
/// executable a backend that fronts an external tool invokes, or the crate
/// that implements a pure in-process engine; the member is outside the
/// `BackendId`.
#[trace("TC-431", "FR-331-AC-37")]
#[test]
fn tc_431_tool_version_is_manifest_content_outside_the_backend_id() {
    let whole = validator();
    let hello = positive("kani-hello")["document"].clone();
    assert!(
        whole.is_valid(&hello),
        "the hello with its tool is admitted"
    );
    let entry = hello["manifest"][0].clone();
    assert_eq!(entry["tool"]["name"], "kani");
    assert_eq!(entry["tool"]["version"], "0.56.0");

    // A linked Kani snapshot names the adapter build. Actual Kani versions
    // belong to execution accounting and the process hello remains distinct.
    let request = composed(&positive("kani-request"));
    let linked = &request["manifest"][0];
    assert_eq!(linked["backend"], entry["backend"]);
    assert_eq!(
        linked["tool"],
        json!({"name": "filament-contract-codegen", "version": "0.1.2"})
    );
    assert!(
        whole.is_valid(&request),
        "the snapshot with its tool is admitted"
    );

    let mut upgraded = hello.clone();
    upgraded["manifest"][0]["tool"]["version"] = Value::String("0.57.0".into());
    assert!(whole.is_valid(&upgraded), "the upgraded hello is admitted");
    assert_eq!(
        upgraded["manifest"][0]["backend"], entry["backend"],
        "a tool-only change leaves the BackendId"
    );

    // A linked Kani descriptor in a request-stage snapshot without `tool`.
    let mut linked_without = request.clone();
    linked_without["manifest"][0]
        .as_object_mut()
        .expect("descriptor")
        .remove("tool");
    assert!(
        !whole.is_valid(&linked_without),
        "a snapshot descriptor requires tool"
    );

    // A pure in-process engine names its implementing crate and version.
    let engine = composed(&positive("temporal-request"));
    let engine_entry = engine["manifest"][0].clone();
    assert_eq!(engine_entry["tool"]["name"], "fsl-analyze");
    assert_eq!(engine_entry["tool"]["version"], "0.1.0");
    assert!(
        whole.is_valid(&engine),
        "a pure engine's snapshot descriptor is admitted"
    );

    for malformed in [
        serde_json::json!({"name": "kani"}),
        serde_json::json!({"version": "0.56.0"}),
        serde_json::json!({"name": "kani", "version": ""}),
        serde_json::json!({"name": "", "version": "0.56.0"}),
        serde_json::json!({"name": "kani", "version": "0.56.0", "target": "x"}),
        serde_json::json!("kani 0.56.0"),
        serde_json::json!(null),
    ] {
        let mut bad = request.clone();
        bad["manifest"][0]["tool"] = malformed.clone();
        assert!(!whole.is_valid(&bad), "tool {malformed} is refused");
    }
}

/// FR-331-AC-32: a temporal item's subject may carry a population bound while
/// its extent stays unbounded; the bound moves nothing into the extent.
#[trace("TC-431", "FR-331-AC-32")]
#[test]
fn tc_431_a_subject_bound_leaves_the_extent_unbounded() {
    let validator = validator();
    let vector = positive("temporal-request");
    let document = composed(&vector);
    let item = &document["request"]["items"][0];
    assert_eq!(item["extent"]["classification"], "unbounded");
    assert_eq!(item["extent"]["domains"][0]["kind"], "infinite-trace");
    assert_eq!(item["extent"]["finite_bound_available"], false);
    assert!(item["extent"].get("bounds").is_none());
    let bounds = item["temporal"]["subject"]["proof_bounds"]
        .as_array()
        .expect("subject proof bounds");
    assert!(
        bounds
            .iter()
            .any(|bound| bound["kind"] == "population" && bound["bound"]["type"] == "cardinality")
    );
    assert_eq!(errors(&validator, &document), Vec::<String>::new());
    let mut emptied = document.clone();
    emptied["request"]["items"][0]["temporal"]["subject"]["proof_bounds"] = serde_json::json!([]);
    assert_eq!(errors(&validator, &emptied), Vec::<String>::new());
}

/// FR-331-AC-31: the `memory.load-buffering-shape` warning carries a `load`
/// and a `store` transition identity and nothing else.
#[trace("TC-431", "FR-331-AC-31")]
#[test]
fn tc_431_load_buffering_warning_carries_two_transition_identities() {
    let warning = definition("Warning");
    let identity = |operation: &str| {
        serde_json::json!({
            "type": "transition",
            "operation": operation,
            "receiver": null,
            "arguments": []
        })
    };
    let good = serde_json::json!({
        "code": "memory.load-buffering-shape",
        "load": identity("Reader::read"),
        "store": identity("Writer::write")
    });
    assert!(warning.is_valid(&good), "a well-formed warning is admitted");
    let mut missing = good.clone();
    missing.as_object_mut().unwrap().remove("store");
    assert!(!warning.is_valid(&missing), "store is required");
    let mut extra = good.clone();
    extra["site"] = serde_json::json!("x");
    assert!(!warning.is_valid(&extra), "no extra member");
    let mut bad = good.clone();
    bad["load"] = serde_json::json!("Reader::read");
    assert!(!warning.is_valid(&bad), "load is a transition identity");
}

/// FR-364-AC-10: the observed-arm positive and the coupling adverse vectors
/// exist, by name, so deleting any of them fails this test; their admission
/// and refusal are checked by the positive and adverse vector tests.
#[trace("TC-431", "FR-364-AC-10")]
#[test]
fn tc_431_the_arm_coupling_vectors_are_present() {
    let vectors = parsed(VECTORS);
    let names = |section: &str| -> BTreeSet<String> {
        vectors[section]
            .as_array()
            .expect(section)
            .iter()
            .map(|vector| vector["name"].as_str().expect("name").to_owned())
            .collect()
    };
    let positive = names("positive");
    let adverse = names("adverse");
    for name in [
        "observed-counterexample-outcome",
        "observed-undefined-evaluation-outcome",
    ] {
        assert!(positive.contains(name), "positive vector {name}");
    }
    for name in [
        "observed-counterexample-names-an-initial-state",
        "observed-counterexample-with-a-model-step-in-the-prefix",
        "observed-counterexample-with-a-model-step-in-the-loop",
        "observed-counterexample-deadlock-kind",
        "observed-counterexample-time-lock-with-final-delay",
        "observed-counterexample-over-binding",
        "observed-undefined-evaluation-with-a-state-key",
        "model-counterexample-with-a-document-step-in-the-prefix",
        "model-counterexample-with-a-document-step-in-the-loop",
        "model-counterexample-without-an-initial-state",
        "model-undefined-evaluation-with-a-document",
        "observed-undefined-evaluation-with-state-keys",
    ] {
        assert!(adverse.contains(name), "adverse vector {name}");
    }
}

/// FR-331-AC-26: the global shape union cannot tell which checker a
/// rejection belongs to, so a pairing that is well formed for one checker is
/// admitted by the schema for a claim it does not fit. The reader's context
/// binding is therefore not discharged by the schema: each pair below is
/// schema-admitted, and the reader refuses it for a claim of the wrong form.
#[trace("TC-431", "FR-331-AC-26")]
#[test]
fn tc_431_context_pairs_are_admitted_by_shape_alone() {
    let rejection = definition("CertificateRejected");
    for (rule, at) in [
        ("inequality-fails", serde_json::json!({"product_key": "AQ"})),
        ("successor-missing", state(1)),
    ] {
        let cause = serde_json::json!({"type": "certificate-rejected", "rule": rule, "at": at});
        assert!(
            rejection.is_valid(&cause),
            "{rule} at {at} is a well-formed pair"
        );
    }
}

/// FR-368 "Claim and anchor", "Extent and domains" and "Position": the
/// producer obligations the schema cannot state, checked against the package
/// the request carries. Anchors are found in the fixture, the occurrence is
/// derived from the anchor's own occurrences, and the order is recomputed from
/// the items' subjects.
#[trace("TC-431", "FR-368-AC-14")]
#[trace("TC-431", "FR-368-AC-16")]
#[trace("TC-431", "FR-368-AC-17")]
#[test]
fn tc_431_derived_items_name_their_anchor_and_follow_the_structural_order() {
    const DERIVED: [&str; 3] = ["deadlock-freedom", "time-lock-freedom", "race-freedom"];
    // Claim nodes are document-held ids; compare them with the index view.
    let package = operand_slots::index_view(&parsed(PACKAGE_FIXTURE));
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes");
    let document = composed(&positive("derived-items-request"));
    assert_eq!(errors(&validator(), &document), Vec::<String>::new());
    let items = document["request"]["items"].as_array().expect("items");
    let kind = |item: &Value| {
        item["temporal"]["item_kind"]
            .as_str()
            .expect("kind")
            .to_owned()
    };
    let derived_from = items
        .iter()
        .position(|item| DERIVED.contains(&kind(item).as_str()))
        .expect("a derived item");
    for (index, item) in items.iter().enumerate() {
        assert_eq!(
            item["request_index"], index,
            "request_index is the position"
        );
        assert_eq!(
            DERIVED.contains(&kind(item).as_str()),
            index >= derived_from,
            "the caller's items precede every derived item"
        );
        if kind(item) == "formula" {
            continue;
        }
        let claim = &item["claim"];
        let domain = item["extent"]["domains"]
            .as_array()
            .and_then(|domains| {
                domains
                    .iter()
                    .find(|domain| domain["kind"] == "infinite-trace")
            })
            .expect("an infinite-trace domain");
        assert_eq!(
            domain["domain"]["node"], claim["node"],
            "the domain is keyed by the claim node"
        );
        assert_eq!(domain["domain"]["path"], serde_json::json!([]));
        assert_eq!(item["extent"]["finite_bound_available"], false);
        assert!(item["extent"].get("bounds").is_none(), "no extent bounds");
        if kind(item) == "refinement" {
            // The fixture holds no refinement node; the rule is a constant.
            assert_eq!(
                claim["occurrence"],
                serde_json::json!({"role": "declaration", "ordinal": 0})
            );
            continue;
        }
        let anchor = nodes
            .iter()
            .find(|node| node["node_id"] == claim["node"])
            .expect("anchor node in the package");
        let protocol =
            item["temporal"]["subject"] == document["request"]["items"][1]["temporal"]["subject"];
        let (tag, form, role) = if protocol {
            ("protocol", "protocol_clause", "declaration")
        } else {
            ("model", "model_root", "generated")
        };
        assert_eq!(anchor["node_tag"], tag, "anchor of item {index}");
        assert_eq!(anchor["semantic_form"], form, "anchor of item {index}");
        // The occurrence is declaration ordinal 0, else expression ordinal 0, else generated ordinal 0.
        let has = |role: &str| {
            anchor["occurrences"]
                .as_array()
                .expect("occurrences")
                .iter()
                .any(|occurrence| occurrence["role"] == role && occurrence["ordinal"] == 0)
        };
        let picked = ["declaration", "expression", "generated"]
            .into_iter()
            .find(|role| has(role))
            .expect("an occurrence");
        assert_eq!(picked, role);
        assert_eq!(
            claim["occurrence"],
            serde_json::json!({"role": picked, "ordinal": 0})
        );
    }
    // Position: subjects by first occurrence among the caller's items, then the kind order.
    let subject_rank = |item: &Value| {
        items[..derived_from]
            .iter()
            .position(|first| first["temporal"]["subject"] == item["temporal"]["subject"])
            .expect("a derived item's subject occurs among the caller's items")
    };
    let kind_rank = |item: &Value| {
        DERIVED
            .iter()
            .position(|name| *name == kind(item))
            .expect("derived kind")
    };
    let keys: Vec<(usize, usize)> = items[derived_from..]
        .iter()
        .map(|item| (subject_rank(item), kind_rank(item)))
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(
        keys, sorted,
        "derived items are in subject then kind order, once each"
    );
    // Deadlock-freedom and time-lock-freedom of one model subject share their claim.
    let claim_of =
        |name: &str| items.iter().find(|item| kind(item) == name).expect(name)["claim"].clone();
    assert_eq!(claim_of("deadlock-freedom"), claim_of("time-lock-freedom"));
}

/// FR-331 zone loci for FSL FR-245's refinement-form rules, and the
/// certificate members FR-418 adds, as an independent matrix.
#[trace("TC-431", "FR-331-AC-45")]
#[trace("TC-431", "FR-331-AC-46")]
#[test]
fn tc_431_zone_loci_admit_the_refinement_form_rules_and_the_added_members() {
    let rejection = definition("CertificateRejected");
    let verdict = serde_json::json!({"kind": "NoAbstractMatch", "position": "1",
        "transition": {"type": "transition", "operation": "inc", "receiver": null, "arguments": []}});
    let loci: [(Value, &[&str]); 5] = [
        (
            serde_json::json!({"node": 2}),
            &[
                "successor-missing",
                "bad-state",
                "witness-fails",
                "initial-mismatch",
                "unreached-node",
            ],
        ),
        (
            serde_json::json!({"edge": 2}),
            &["backward-edge", "post-differs", "extra-edge"],
        ),
        (
            serde_json::json!({"edge": 2, "verdict": verdict}),
            &["step-fails"],
        ),
        (serde_json::json!({"edge": 2, "verdict": null}), &[]),
        (serde_json::json!({"component": 2}), &["witness-fails"]),
    ];
    for (at, rules) in &loci {
        for rule in CERTIFICATE_RULES {
            let cause = serde_json::json!({"type": "certificate-rejected", "rule": rule, "at": at});
            assert_eq!(
                rejection.is_valid(&cause),
                rules.contains(&rule),
                "rule {rule} at {at}"
            );
        }
    }
    // The names are exactly the property names, at any depth, of the two certificates and
    // the certificate-owned definitions they reference (FR-331 "Certificate member").
    let walked = certificate_member_names();
    let specified = certificate_member_names_from_fr331();
    let enumerated: std::collections::BTreeSet<String> =
        parsed(SCHEMA)["$defs"]["CertificateRejected"]["oneOf"]
            .as_array()
            .expect("causes")
            .iter()
            .filter_map(|cause| {
                cause["properties"]["at"]["properties"]["member"]["enum"].as_array()
            })
            .flatten()
            .map(|name| name.as_str().expect("name").to_owned())
            .collect();
    assert_eq!(
        specified, enumerated,
        "FR-331's certificate member row matches the schema enum"
    );
    assert_eq!(
        specified, walked,
        "FR-331's certificate member row matches the walked property names"
    );
    assert_eq!(
        enumerated, walked,
        "the {{member}} enum is the walked member set"
    );
    assert_eq!(
        walked.len(),
        enumerated.len(),
        "the reconciled certificate member count"
    );
    for member in &walked {
        let cause = serde_json::json!({"type": "certificate-rejected", "rule": "malformed", "at": {"member": member}});
        assert!(rejection.is_valid(&cause), "{member} is a member");
    }
    for member in [
        "initial",
        "initials[0]",
        "position",
        "refinement_name",
        "refinement.node",
        "",
        "Initial",
    ] {
        let cause = serde_json::json!({"type": "certificate-rejected", "rule": "malformed", "at": {"member": member}});
        assert!(!rejection.is_valid(&cause), "{member} is not a member");
    }
}

fn abstract_subject() -> Value {
    composed(&positive("derived-items-request"))["request"]["items"][2]["temporal"]["abstract_subject"].clone()
}

/// FR-368-AC-13 and AC-15: the seven spellings, and an empty fairness set on a
/// derived item, stated independently of the vectors.
#[trace("TC-431", "FR-368-AC-13")]
#[trace("TC-431", "FR-368-AC-15")]
#[trace("TC-431", "FR-368-AC-21")]
#[test]
fn tc_431_item_kinds_are_the_seven_spellings_and_derived_items_carry_no_fairness() {
    let temporal = definition("Temporal");
    let base =
        composed(&positive("derived-items-request"))["request"]["items"][3]["temporal"].clone();
    let fair = serde_json::json!([{"kind": "weak", "operation": "Example::Session::step", "granularity": "whole"}]);
    for (kind, derived) in [
        ("formula", false),
        ("deadlock-freedom", true),
        ("time-lock-freedom", true),
        ("race-freedom", true),
        ("loop-invariant", true),
        ("loop-termination", true),
        ("refinement", false),
    ] {
        let mut item = base.clone();
        item["item_kind"] = kind.into();
        if kind == "refinement" {
            item["abstract_subject"] = abstract_subject();
        }
        assert!(temporal.is_valid(&item), "{kind} with no fairness");
        item["fairness"] = fair.clone();
        assert_eq!(
            temporal.is_valid(&item),
            !derived,
            "{kind} with a fairness constraint"
        );
    }
    for kind in [
        "time-lock",
        "race",
        "deadlock",
        "refine",
        "Formula",
        "",
        "deadlock_freedom",
        "transfer",
        "loop",
        "loop-variant",
        "loop_invariant",
    ] {
        let mut item = base.clone();
        item["item_kind"] = kind.into();
        assert!(!temporal.is_valid(&item), "{kind} is no kind");
    }
}

/// Authored wire/package qualification of the three repeat cases in AC-26.
/// Native producer evaluation remains the compiler's qualification obligation.
#[trace("TC-431", "FR-368-AC-26")]
#[trace("TC-431", "FR-368-AC-17")]
#[trace("TC-431", "FR-322-AC-13")]
#[test]
fn tc_431_loop_items_follow_their_proof_bearing_repeat_anchors() {
    let package = loop_package();
    let package_validator = jsonschema::options()
        .build(&parsed(CHECKED_PACKAGE_SCHEMA))
        .expect("package schema compiles");
    assert_eq!(errors(&package_validator, &package), Vec::<String>::new());
    let document = composed(&positive("loop-proof-items-request"));
    assert_eq!(errors(&validator(), &document), Vec::<String>::new());
    let bytes = decode(
        document["request"]["package"]
            .as_str()
            .expect("package bytes"),
    )
    .expect("canonical base64url");
    assert_eq!(
        bytes,
        jcs_canonicalize(&package).expect("package canonicalizes")
    );
    let package = operand_slots::index_view(&package);
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes");
    let mut occurrence_count = 0;
    for node in nodes {
        for occurrence in node["occurrences"].as_array().expect("occurrences") {
            occurrence_count += 1;
            assert!(
                occurrence_source_regions(&package, &node["node_id"], occurrence).is_some(),
                "fixture occurrence has one mapped source region: {} {occurrence}",
                node["node_id"]
            );
        }
    }
    assert_eq!(
        package["source_map"].as_array().expect("source map").len(),
        occurrence_count,
        "the fixture source map covers every occurrence exactly once"
    );
    let sequence = nodes
        .iter()
        .find(|node| {
            node["declaration"]["qualified_name"]
                == serde_json::json!(["Example", "OrderFlow", "run", "Main"])
        })
        .expect("root sequence");
    let children = sequence["body"]["arguments"][0]["value"]["members"]
        .as_array()
        .expect("sequence children in execution order");
    let repeats: Vec<&Value> = children
        .iter()
        .filter_map(|child| nodes.iter().find(|node| node["node_id"] == child["target"]))
        .filter(|node| node["body"]["operation"]["member"]["operator"] == "repeat")
        .collect();
    assert_eq!(repeats.len(), 3, "the package has the three AC-26 repeats");
    let proof = |node: &Value| {
        node["body"]["arguments"][3]["value"]["members"]
            .as_array()
            .expect("proof members")
            .len()
    };
    let maximum = |node: &Value| {
        node["body"]["arguments"][2]["value"]["members"]
            .as_array()
            .expect("maximum members")
            .len()
    };
    assert_eq!((proof(repeats[0]), maximum(repeats[0])), (2, 0));
    assert_eq!((proof(repeats[1]), maximum(repeats[1])), (2, 1));
    assert_eq!(
        repeats[1]["body"]["arguments"][2]["value"]["members"][0]["value"],
        "3"
    );
    assert_eq!(proof(repeats[2]), 0);
    let expected = serde_json::json!([
        {"node": repeats[0]["node_id"], "kind": "loop-invariant"},
        {"node": repeats[0]["node_id"], "kind": "loop-termination"},
        {"node": repeats[1]["node_id"], "kind": "loop-invariant"}
    ]);
    let items = document["request"]["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        5,
        "caller, deadlock freedom and three loop items only"
    );
    assert_eq!(items[0]["temporal"]["item_kind"], "formula");
    assert_eq!(items[1]["temporal"]["item_kind"], "deadlock-freedom");
    let actual: Vec<Value> = items[2..]
        .iter()
        .map(|item| {
            serde_json::json!({
                "node": item["claim"]["node"], "kind": item["temporal"]["item_kind"]
            })
        })
        .collect();
    assert_eq!(
        Value::Array(actual.clone()),
        expected,
        "repeat tree order, invariant before termination"
    );
    let mut exchanged = actual;
    exchanged.swap(0, 1);
    assert_ne!(
        Value::Array(exchanged),
        expected,
        "exchanging the first repeat's two items breaks order"
    );
    for (index, item) in items.iter().enumerate() {
        assert_eq!(item["request_index"], index);
        if index < 2 {
            continue;
        }
        assert_eq!(
            item["claim"]["occurrence"],
            serde_json::json!({"role": "declaration", "ordinal": 0})
        );
        assert!(
            occurrence_source_regions(
                &package,
                &item["claim"]["node"],
                &item["claim"]["occurrence"]
            )
            .is_some(),
            "loop claim {index} resolves its exact occurrence and source region"
        );
        assert_eq!(item["temporal"]["fairness"], serde_json::json!([]));
        assert!(item["temporal"].get("max_depth").is_none());
        assert_eq!(
            item["extent"]["domains"][0]["domain"]["node"],
            item["claim"]["node"]
        );
        for name in ["max_depth", "fairness"] {
            let mut bad = document.clone();
            bad["request"]["items"][index]["temporal"][name] = if name == "max_depth" {
                serde_json::json!(40)
            } else {
                serde_json::json!([{"kind": "weak", "operation": "Example::Session::step", "granularity": "whole"}])
            };
            assert!(
                !validator().is_valid(&bad),
                "loop item {index} refuses {name}"
            );
        }
    }
    let bounded = &items[4]["claim"];
    let mut missing = package.clone();
    let rows = missing["source_map"].as_array_mut().expect("source map");
    let row_index = rows
        .iter()
        .position(|row| {
            row["node_id"] == bounded["node"]
                && row["role"] == bounded["occurrence"]["role"]
                && row["ordinal"] == bounded["occurrence"]["ordinal"]
        })
        .expect("bounded repeat's mapped occurrence");
    rows.remove(row_index);
    assert!(
        occurrence_source_regions(&missing, &bounded["node"], &bounded["occurrence"]).is_none(),
        "removing the bounded loop's mapping breaks claim resolution"
    );
}

/// Producer-side settlement expectations have no provider request to encode.
/// This checks the published AC-27 oracle and anchor absence, not a native compiler.
#[trace("TC-431", "FR-368-AC-27")]
#[test]
fn tc_431_loop_items_without_a_protocol_profile_have_no_wire_request() {
    let package = parsed(DEPENDENCY_FIXTURE);
    assert!(
        package["lock"]["profile_selections"]
            .as_array()
            .expect("profiles")
            .is_empty()
    );
    assert!(
        !package["semantic_graph"]["nodes"]
            .as_array()
            .expect("nodes")
            .iter()
            .any(|node| node["node_tag"] == "protocol")
    );
    let cases = parsed(LOOP_VECTORS);
    let absent = &cases["without_profile"];
    assert!(
        !absent["source"]
            .as_str()
            .expect("authored source")
            .contains("profile ")
    );
    assert_eq!(absent["request_items"], serde_json::json!([]));
    let settlements = absent["settlements"].as_array().expect("settlements");
    assert_eq!(settlements.len(), 2);
    for (settlement, kind) in settlements
        .iter()
        .zip(["loop-invariant", "loop-termination"])
    {
        assert_eq!(settlement["item_kind"], kind);
        assert_eq!(settlement["status"], "unsupported");
        assert_eq!(settlement["cause"]["type"], "unsupported_projection");
        assert_eq!(
            settlement["cause"]["category"],
            "unsupported-requested-capability"
        );
        assert_eq!(
            settlement["cause"]["detail"],
            format!("{kind}: the unit selects no protocol profile")
        );
    }
}

/// FR-368-AC-19, FR-377-AC-17 and FR-331-AC-47: `abstract_subject` is present
/// exactly on a refinement item, with its original members and optional
/// protocol selection.
#[trace("TC-431", "FR-368-AC-19")]
#[trace("TC-431", "FR-377-AC-17")]
#[trace("TC-431", "FR-331-AC-47")]
#[test]
fn tc_431_abstract_subject_is_present_exactly_on_a_refinement_item() {
    let temporal = definition("Temporal");
    let document = composed(&positive("derived-items-request"));
    let items = document["request"]["items"].as_array().expect("items");
    for item in items {
        let t = &item["temporal"];
        let refinement = t["item_kind"] == "refinement";
        assert_eq!(
            t.get("abstract_subject").is_some(),
            refinement,
            "request_index {}",
            item["request_index"]
        );
        assert!(temporal.is_valid(t));
        let mut flipped = t.clone();
        if refinement {
            flipped.as_object_mut().unwrap().remove("abstract_subject");
        } else {
            flipped["abstract_subject"] = abstract_subject();
        }
        assert!(
            !temporal.is_valid(&flipped),
            "request_index {} with the member flipped",
            item["request_index"]
        );
    }
    for (member, value) in [
        ("universes", serde_json::json!([])),
        ("proof_bounds", serde_json::json!([])),
    ] {
        let mut extra = abstract_subject();
        extra[member] = value;
        let mut t = items[2]["temporal"].clone();
        t["abstract_subject"] = extra;
        assert!(
            !temporal.is_valid(&t),
            "{member} is not a member of abstract_subject"
        );
    }
    let mut bare = items[2]["temporal"].clone();
    bare["abstract_subject"]["identity"] = serde_json::json!(5);
    assert!(!temporal.is_valid(&bare));
    assert_ne!(
        abstract_subject()["initial_states"],
        items[2]["temporal"]["subject"]["initial_states"],
        "the abstract subject's states are its own, not the concrete subject's"
    );
}

/// Document references preserve both labels; domain packages keep their
/// separate existing namespace and byte codec. Content ownership is reader work.
#[trace("FR-331-AC-90")]
#[test]
fn provision_document_pairs_are_closed_and_domain_packages_remain_distinct() {
    let reference = definition("ProvisionRef");
    let document_entry = definition("DocumentProvisionEntry");
    let entry = definition("ProvisionEntry");
    let first = json!({"authority": "example", "identity": "start"});
    let second = json!({"authority": "other", "identity": "start"});
    for named in [first.clone(), second] {
        assert!(
            reference.is_valid(&named),
            "explicit authority is preserved"
        );
        let mut supplied = named.clone();
        supplied["bytes"] = json!("e30");
        assert!(document_entry.is_valid(&supplied));
        assert!(entry.is_valid(&supplied));
        for member in ["authority", "identity"] {
            let mut missing = named.clone();
            missing.as_object_mut().expect("reference").remove(member);
            assert!(!reference.is_valid(&missing), "missing {member}");
            let mut missing = supplied.clone();
            missing.as_object_mut().expect("entry").remove(member);
            assert!(
                !document_entry.is_valid(&missing),
                "document missing {member}"
            );
            for bad in [json!(""), json!(null), json!(7)] {
                let mut malformed = supplied.clone();
                malformed[member] = bad.clone();
                assert!(!entry.is_valid(&malformed), "bad entry {member}");
                let mut malformed = named.clone();
                malformed[member] = bad;
                assert!(!reference.is_valid(&malformed), "bad reference {member}");
            }
        }
    }
    let package = parsed(include_str!(
        "../proposals/checked-package-v2/domain-package-acme-colors.json"
    ));
    let bytes = jcs_canonicalize(&package).expect("authored domain package");
    let domain = json!({"identity": package["package"]["identity"], "bytes": encode(&bytes)});
    assert!(
        entry.is_valid(&domain),
        "existing separate domain package arm"
    );
    assert!(
        !document_entry.is_valid(&domain),
        "no implicit document authority"
    );
    assert_eq!(
        decode(domain["bytes"].as_str().expect("bytes")).expect("codec"),
        bytes
    );
    for mut supplied in [
        json!({"authority":"example","identity":"start","bytes":"e30"}),
        domain,
    ] {
        for member in ["identity", "bytes"] {
            let mut missing = supplied.clone();
            missing.as_object_mut().expect("entry").remove(member);
            assert!(!entry.is_valid(&missing), "missing entry {member}");
        }
        for bad in [json!("e30="), json!("a"), json!({})] {
            let mut malformed = supplied.clone();
            malformed["bytes"] = bad;
            assert!(
                !entry.is_valid(&malformed),
                "existing byte codec remains closed"
            );
        }
        supplied["type"] = json!("document");
        assert!(!entry.is_valid(&supplied), "no invented discriminator");
    }
    let mut extra = first;
    extra["extra"] = json!(false);
    assert!(!reference.is_valid(&extra));
}

/// Only the composition root adds an exact empty-domain extent arm; ordinary
/// extents and the existing domainful composition fixture retain their rules.
#[trace("FR-331-AC-89")]
#[test]
fn composition_root_extent_is_additive_and_kind_scoped() {
    let item_schema = definition("RequestItem");
    let extent_schema = definition("Extent");
    let existing = composed(&positive("composition-premises-assumptions-request"));
    let domainful = &existing["request"]["items"][0];
    assert!(item_schema.is_valid(domainful), "existing domainful shape");
    assert!(extent_schema.is_valid(&domainful["extent"]));

    let mut root = domainful.clone();
    root["extent"] =
        json!({"classification": "unbounded", "domains": [], "finite_bound_available": false});
    assert!(item_schema.is_valid(&root), "exact domain-free root");
    assert!(
        !extent_schema.is_valid(&root["extent"]),
        "generic extent remains nonempty"
    );

    for kind in [
        "value-validity",
        "operation-contract",
        "finite-replay",
        "temporal-satisfaction",
        "global-conformance",
        "monitorability",
        "local-projection",
        "refinement",
        "realizability",
        "probabilistic-satisfaction",
        "schedulability",
        "unknown-kind",
    ] {
        let mut other = root.clone();
        other.as_object_mut().expect("item").remove("premises");
        other.as_object_mut().expect("item").remove("assumptions");
        other["kind"] = json!(kind);
        assert!(
            !item_schema.is_valid(&other),
            "empty domains forbidden for {kind}"
        );
        if matches!(
            kind,
            "value-validity" | "operation-contract" | "temporal-satisfaction"
        ) {
            other["extent"] = domainful["extent"].clone();
            assert!(
                item_schema.is_valid(&other),
                "ordinary domainful {kind} remains admitted"
            );
        }
    }
    let mut absent = root.clone();
    absent.as_object_mut().expect("item").remove("premises");
    absent.as_object_mut().expect("item").remove("assumptions");
    absent.as_object_mut().expect("item").remove("kind");
    assert!(
        !item_schema.is_valid(&absent),
        "absent kind cannot select root arm"
    );
    absent["kind"] = Value::Null;
    assert!(
        !item_schema.is_valid(&absent),
        "null kind cannot select root arm"
    );

    for member in ["classification", "domains", "finite_bound_available"] {
        let mut missing = root.clone();
        missing["extent"]
            .as_object_mut()
            .expect("extent")
            .remove(member);
        assert!(
            !item_schema.is_valid(&missing),
            "required root member {member}"
        );
    }
    for (member, value) in [
        ("classification", json!("bounded")),
        ("domains", json!({})),
        ("finite_bound_available", json!(true)),
        ("finite_bound_available", json!(0)),
        ("bounds", json!([])),
        ("extra", json!(false)),
    ] {
        let mut malformed = root.clone();
        malformed["extent"][member] = value;
        assert!(
            !item_schema.is_valid(&malformed),
            "malformed root member {member}"
        );
    }
    root.as_object_mut().expect("item").remove("extent");
    assert!(
        item_schema.is_valid(&root),
        "absent extent remains a negotiation obligation"
    );
}

/// The optional abstract protocol reuses the existing strict native carrier;
/// schema shape is separate from declaration ownership and instance admission.
#[trace("FR-331-AC-88")]
#[test]
fn abstract_protocol_selection_is_optional_and_closed() {
    let temporal = definition("Temporal");
    let document = composed(&positive("derived-items-request"));
    let model = &document["request"]["items"][2]["temporal"];
    assert!(
        temporal.is_valid(model),
        "model-only refinement remains admitted"
    );
    let mut protocol = model.clone();
    protocol["abstract_subject"]["protocol"] = json!({
        "protocol": "Twice",
        "over": {"reference": {"population": "ix://example/counter-spec/counters", "key": "c"}},
        "roles": {"w": {"type": "model-binding", "selection": "example/counter-spec"}},
        "capacities": {"mailbox": "2"},
    });
    assert!(
        temporal.is_valid(&protocol),
        "protocol binding follows the existing carrier"
    );

    for pointer in [
        "/abstract_subject/protocol/extra",
        "/abstract_subject/protocol/over/extra",
        "/abstract_subject/protocol/over/reference/extra",
        "/abstract_subject/protocol/roles/w/extra",
    ] {
        let mut extra = protocol.clone();
        let (parent, member) = pointer.rsplit_once('/').expect("member pointer");
        extra.pointer_mut(parent).expect("existing parent")[member] = json!(true);
        assert!(!temporal.is_valid(&extra), "unknown member {pointer}");
    }
    for (pointer, value) in [
        ("/abstract_subject/protocol/protocol", json!(false)),
        ("/abstract_subject/protocol/over/reference/key", json!(5)),
        ("/abstract_subject/protocol/capacities/mailbox", json!(2)),
        ("/abstract_subject/protocol/capacities/mailbox", json!("02")),
        ("/abstract_subject/protocol/roles/w/type", json!("port")),
    ] {
        let mut malformed = protocol.clone();
        *malformed.pointer_mut(pointer).expect("existing member") = value;
        assert!(!temporal.is_valid(&malformed), "malformed member {pointer}");
    }
    let mut no_name = protocol.clone();
    no_name["abstract_subject"]["protocol"]
        .as_object_mut()
        .expect("selection")
        .remove("protocol");
    assert!(
        !temporal.is_valid(&no_name),
        "a selection names its protocol"
    );

    let identity = json!({"authority": "test", "identity": "role"});
    protocol["abstract_subject"]["protocol"]["roles"]["w"]["expected_role_spec"] = identity.clone();
    protocol["abstract_subject"]["protocol"]["roles"]["w"]["selected_scope"] = identity.clone();
    protocol["abstract_subject"]["protocol"]["roles"]["w"]["quire_assignment"] = json!({
        "declaration": identity, "principal": identity, "role_spec": identity,
        "assigned_principal": identity, "assigned_role": identity, "assignment": identity,
        "applies_to_scope": [identity], "classification": "effective",
    });
    assert!(
        temporal.is_valid(&protocol),
        "existing role provenance remains representable"
    );
    protocol["abstract_subject"]["protocol"]["roles"]["w"]["quire_assignment"]["extra"] =
        json!(true);
    assert!(
        !temporal.is_valid(&protocol),
        "role provenance is closed too"
    );
}
/// FR-368-AC-19 and FR-331-AC-47: the abstract subject's `identity` names a
/// package of `request.dependencies`. The schema cannot say so (it relates two
/// members), so this is the reader obligation, checked against the positive
/// vector and refused for an identity the request does not carry.
#[trace("TC-431", "FR-368-AC-19")]
#[trace("TC-431", "FR-331-AC-47")]
#[test]
fn tc_431_abstract_subject_package_is_one_of_the_request_dependencies() {
    let in_dependencies = |document: &Value| {
        let wanted = &document["request"]["items"][2]["temporal"]["abstract_subject"]["identity"];
        document["request"]["dependencies"]
            .as_array()
            .is_some_and(|all| all.iter().any(|d| &d["identity"] == wanted))
    };
    let document = composed(&positive("derived-items-request"));
    assert_eq!(errors(&validator(), &document), Vec::<String>::new());
    assert!(
        in_dependencies(&document),
        "the positive vector's abstract package is a dependency"
    );
    let mut other = document.clone();
    other["request"]["items"][2]["temporal"]["abstract_subject"]["identity"] =
        serde_json::json!("test/other");
    assert_eq!(
        errors(&validator(), &other),
        Vec::<String>::new(),
        "the schema admits it: the reader refuses"
    );
    assert!(
        !in_dependencies(&other),
        "an identity outside request.dependencies is refused by the reader"
    );
    let mut none = document.clone();
    none["request"]
        .as_object_mut()
        .unwrap()
        .remove("dependencies");
    assert!(
        !in_dependencies(&none),
        "a request with no dependencies has no abstract package"
    );
}

/// FR-322 "Derived request items": a derived freedom item has no node of its
/// own and is keyed by (subject, anchor `node_id`, `item_kind`). The reader
/// resolves the claim node by exact `node_id` in the package the request
/// carries and checks its tag, form and occurrence for the item's subject. The
/// schema admits a retargeted claim, so the refusal is the reader's. No node
/// other than the anchor has a `semantic_form` naming the item's kind, and the
/// checked-package schema refuses a node of such a form.
#[trace("TC-431", "FR-322-AC-276")]
#[trace("TC-431", "FR-322-AC-277")]
#[trace("TC-431", "FR-366-AC-11")]
#[trace("TC-431", "FR-429-AC-17")]
#[trace("TC-431", "FR-417-AC-7")]
#[trace("TC-431", "FR-438-AC-9")]
#[test]
fn tc_431_a_derived_item_is_keyed_by_its_anchor_node_and_kind() {
    const DERIVED: [&str; 3] = ["deadlock-freedom", "time-lock-freedom", "race-freedom"];
    // Claim nodes are document-held ids; compare them with the index view.
    let package = operand_slots::index_view(&parsed(PACKAGE_FIXTURE));
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes");
    // The reader's anchor check: Some((tag, form)) of the resolved anchor, or None when refused.
    let anchor_of = |document: &Value, index: usize| -> Option<(String, String)> {
        let item = &document["request"]["items"][index];
        let kind = item["temporal"]["item_kind"].as_str().expect("kind");
        let protocol =
            item["temporal"]["subject"] == document["request"]["items"][1]["temporal"]["subject"];
        let (tag, form, role) = match (protocol, kind) {
            (false, "deadlock-freedom" | "time-lock-freedom") => {
                ("model", "model_root", "generated")
            }
            (true, "deadlock-freedom" | "race-freedom") => {
                ("protocol", "protocol_clause", "declaration")
            }
            _ => return None,
        };
        let node = nodes
            .iter()
            .find(|node| node["node_id"] == item["claim"]["node"])?;
        (node["node_tag"] == tag
            && node["semantic_form"] == form
            && item["claim"]["occurrence"] == serde_json::json!({"role": role, "ordinal": 0}))
        .then(|| (tag.to_owned(), form.to_owned()))
    };
    // FR-322: the nodes, other than the anchor, whose `semantic_form` names the item's kind.
    let item_nodes = |graph: &[Value], kind: &str, anchor: &Value| -> Vec<Value> {
        let underscored = kind.replace('-', "_");
        graph
            .iter()
            .filter(|node| node["node_id"] != *anchor)
            .filter(|node| {
                node["semantic_form"] == kind || node["semantic_form"] == underscored.as_str()
            })
            .map(|node| node["node_id"].clone())
            .collect()
    };
    let document = composed(&positive("derived-items-request"));
    assert_eq!(errors(&validator(), &document), Vec::<String>::new());
    let items = document["request"]["items"].as_array().expect("items");
    let kind = |index: usize| {
        items[index]["temporal"]["item_kind"]
            .as_str()
            .expect("kind")
            .to_owned()
    };
    for (index, item) in items.iter().enumerate().take(7).skip(3) {
        assert!(
            DERIVED.contains(&kind(index).as_str()),
            "item {index} is derived"
        );
        assert!(
            anchor_of(&document, index).is_some(),
            "item {index} resolves through its anchor"
        );
        assert_eq!(
            item_nodes(nodes, &kind(index), &item["claim"]["node"]),
            Vec::<Value>::new(),
            "item {index}: the package holds no node of its own for it"
        );
    }
    let model_root = serde_json::json!({"package": "acme/orders", "path": ["model", "model_root"], "ordinal": 0});
    let handshake = serde_json::json!({"package": "example", "path": ["Example", "Handshake", {"node": 44}], "ordinal": 0});
    assert_eq!(items[3]["claim"]["node"], model_root);
    assert_eq!(items[5]["claim"]["node"], handshake);
    assert_eq!(
        anchor_of(&document, 3),
        Some(("model".into(), "model_root".into()))
    );
    assert_eq!(
        anchor_of(&document, 5),
        Some(("protocol".into(), "protocol_clause".into()))
    );
    // Items sharing an anchor and a subject differ only in item_kind: the key is (subject, node_id, item_kind).
    for (a, b) in [(3, 4), (5, 6)] {
        assert_eq!(
            items[a]["claim"], items[b]["claim"],
            "items {a} and {b} share their anchor"
        );
        assert_eq!(
            items[a]["temporal"]["subject"], items[b]["temporal"]["subject"],
            "items {a} and {b} share their subject"
        );
        assert_ne!(
            kind(a),
            kind(b),
            "items {a} and {b} are told apart by item_kind"
        );
    }
    // A package that mints a node for the model subject's deadlock-freedom item: the no-node check
    // finds it and the checked-package schema refuses it.
    let registry = registry();
    let package_validator = jsonschema::options()
        .with_registry(&registry)
        .build(&parsed(CHECKED_PACKAGE_SCHEMA))
        .expect("checked-package schema compiles");
    assert!(
        package_validator.is_valid(&package),
        "the fixture package is admitted"
    );
    let mut minted = package.clone();
    let mut node = nodes
        .iter()
        .find(|node| node["node_id"] == model_root)
        .expect("model_root node")
        .clone();
    node["semantic_form"] = serde_json::json!("deadlock_freedom");
    node["node_id"] = serde_json::json!({"package": "acme/orders", "path": ["model", "deadlock_freedom", model_root], "ordinal": 0});
    minted["semantic_graph"]["nodes"]
        .as_array_mut()
        .expect("nodes")
        .push(node.clone());
    let minted_nodes = minted["semantic_graph"]["nodes"].as_array().expect("nodes");
    assert_eq!(
        item_nodes(minted_nodes, &kind(3), &model_root),
        vec![node["node_id"].clone()],
        "the no-node check finds the minted node"
    );
    assert!(
        !package_validator.is_valid(&minted),
        "the checked-package schema refuses a node for a derived item"
    );
    // Retarget item 3 (claim node with its infinite-trace domain, or the occurrence alone):
    // the schema admits each, the reader refuses.
    let absent = serde_json::json!({"package": "acme/orders", "path": ["model", "model_root"], "ordinal": 1});
    assert!(
        nodes.iter().all(|node| node["node_id"] != absent),
        "the retarget is absent from the graph"
    );
    let retarget_node = |target: Value| {
        move |item: &mut Value| {
            item["claim"]["node"] = target.clone();
            for domain in item["extent"]["domains"].as_array_mut().expect("domains") {
                if domain["kind"] == "infinite-trace" {
                    domain["domain"]["node"] = target.clone();
                }
            }
        }
    };
    type Retarget = (&'static str, Box<dyn Fn(&mut Value)>);
    let retargets: Vec<Retarget> = vec![
        (
            "the protocol clause node",
            Box::new(retarget_node(items[5]["claim"]["node"].clone())),
        ),
        (
            "item 0's temporal formula node",
            Box::new(retarget_node(items[0]["claim"]["node"].clone())),
        ),
        ("an absent node id", Box::new(retarget_node(absent))),
        (
            "the declaration occurrence",
            Box::new(|item: &mut Value| {
                item["claim"]["occurrence"] =
                    serde_json::json!({"role": "declaration", "ordinal": 0});
            }),
        ),
    ];
    for (name, retarget) in retargets {
        let mut retargeted = document.clone();
        retarget(&mut retargeted["request"]["items"][3]);
        assert_eq!(
            errors(&validator(), &retargeted),
            Vec::<String>::new(),
            "{name}: the schema admits it"
        );
        assert_eq!(
            anchor_of(&retargeted, 3),
            None,
            "{name}: the reader refuses it"
        );
    }
}

/// FR-368-AC-20: a derived item takes the provider defaults for `max_depth`
/// and the limits; FR-331 has no request-level limits, so none is inherited.
#[trace("TC-431", "FR-368-AC-20")]
#[test]
fn tc_431_a_derived_item_takes_provider_defaults_and_inherits_no_limits() {
    let document = composed(&positive("derived-items-request"));
    let items = document["request"]["items"].as_array().expect("items");
    let temporal = definition("Temporal");
    let mut derived = 0;
    for item in items {
        let t = &item["temporal"];
        let kind = t["item_kind"].as_str().expect("kind");
        if ["deadlock-freedom", "time-lock-freedom", "race-freedom"].contains(&kind) {
            derived += 1;
            assert!(
                t.get("max_depth").is_none() && t.get("smt_encoding").is_none(),
                "{kind}"
            );
            let mut set = t.clone();
            set["limits"] = serde_json::json!({"max_states": 250000});
            assert!(temporal.is_valid(&set), "{kind} with a caller setting");
            // The limits meaningful for an exhaustive check are admitted, one at a time.
            for name in [
                "max_states",
                "max_transitions",
                "max_clocks",
                "max_store_buffer",
                "max_messages",
                "max_live_instances",
                "max_solver_steps",
                "max_solver_time",
            ] {
                set["limits"] = serde_json::json!({ name: 7 });
                assert!(temporal.is_valid(&set), "{kind} with {name}");
            }
            // The automaton, sampling and hyper limits are unknown members of a derived item's limits.
            for name in [
                "max_automaton_states",
                "max_walk_steps",
                "max_witness_set",
                "max_relation_tuples",
                "max_samples",
            ] {
                set["limits"] = serde_json::json!({ name: 7 });
                assert!(!temporal.is_valid(&set), "{kind} with {name}");
            }
            set["limits"] = serde_json::json!({"max_states": 250000});
            set["max_depth"] = 40.into();
            assert!(!temporal.is_valid(&set), "{kind} with a max_depth");
        } else {
            assert!(
                t.get("max_depth").is_some() && t.get("limits").is_some(),
                "{kind} carries the caller's settings"
            );
            // An authored or refinement item is not restricted to the exhaustive-check names.
            let mut set = t.clone();
            set["limits"] = serde_json::json!({"max_automaton_states": 7});
            assert!(temporal.is_valid(&set), "{kind} with max_automaton_states");
        }
    }
    assert_eq!(derived, 4);
}

/// The property names, at any depth, of the FR-412 and FR-418 certificates and
/// of the certificate-owned definitions they reference. The shared value types
/// (`StateKey`, `TransitionIdentity`, `Rational`, `NodeId`,
/// `Count`) are named by their type and contribute none.
#[implements("FR-331-AC-46")]
fn certificate_member_names() -> std::collections::BTreeSet<String> {
    certificate_member_names_for(&["ProbabilityCertificate", "ZoneCertificate"])
}

/// Compute only certificate-owned properties; shared values are a boundary.
#[implements("FR-331-AC-46")]
fn certificate_member_names_for(roots: &[&str]) -> BTreeSet<String> {
    const OWNED: [&str; 26] = [
        "CertificateIdentity",
        "DbmBound",
        "ComponentReason",
        "RefinementPart",
        "ProbabilityProductKey",
        "LegacyProbabilityCertificate",
        "DelayLongRunCertificate",
        "DelayLongRunObjective",
        "DelayLongRunRealization",
        "DelayLongRunAnchor",
        "DelayLongRunValueRow",
        "DelayLongRunPolicyRow",
        "DelayLongRunAction",
        "DelayLongRunPostState",
        "DelayLongRunRawKey",
        "ProbabilityConditional",
        "RegionCornerCertificate",
        "RegionCornerObjective",
        "RegionCornerRealization",
        "RegionCornerPolicyRow",
        "RegionCornerAction",
        "RegionCornerPostState",
        "RegionCornerRawKey",
        "RegionCornerControl",
        "RegionCornerGiven",
        "RegionCornerDue",
    ];
    fn walk(
        node: &Value,
        defs: &Value,
        names: &mut std::collections::BTreeSet<String>,
        seen: &mut Vec<String>,
    ) {
        match node {
            Value::Object(map) => {
                if let Some(target) = map
                    .get("$ref")
                    .and_then(Value::as_str)
                    .and_then(|r| r.strip_prefix("#/$defs/"))
                    && OWNED.contains(&target)
                    && !seen.iter().any(|s| s == target)
                {
                    seen.push(target.to_owned());
                    walk(&defs[target], defs, names, seen);
                }
                for (key, value) in map {
                    if key == "properties" {
                        for (name, property) in value.as_object().expect("properties") {
                            names.insert(name.clone());
                            walk(property, defs, names, seen);
                        }
                    } else {
                        walk(value, defs, names, seen);
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|item| walk(item, defs, names, seen)),
            _ => {}
        }
    }
    let schema = parsed(SCHEMA);
    let defs = &schema["$defs"];
    let mut names = std::collections::BTreeSet::new();
    for &root in roots {
        walk(&defs[root], defs, &mut names, &mut vec![root.to_owned()]);
    }
    names
}

fn certificate_member_names_from_fr331() -> BTreeSet<String> {
    let row = FR331
        .lines()
        .find(|line| line.starts_with("| Certificate member |"))
        .expect("FR-331 has a Certificate member row");
    let listed_names = row
        .split_once(" set is `")
        .expect("FR-331 certificate member row names a closed set")
        .1
        .split_once(": exactly the distinct property names")
        .expect("FR-331 certificate member row describes the schema-derived names")
        .0;
    let quoted_names: Vec<&str> = listed_names.split('`').collect();
    assert_eq!(
        quoted_names.len() % 2,
        0,
        "FR-331 member names are backtick-delimited"
    );
    let mut names = BTreeSet::new();
    for name in quoted_names.iter().step_by(2) {
        assert!(
            !name.is_empty(),
            "FR-331 certificate member names are non-empty"
        );
        assert!(
            names.insert((*name).to_owned()),
            "FR-331 lists {name} only once"
        );
    }
    names
}

/// FR-368-AC-22: a derived item over a model subject that reads more than one
/// `model_root` node has no stated anchor and is settled `unsupported` by
/// the producer, which writes no request item for it. The anchor is the one
/// `model_root` of the package; two roots are refused with the FR-331
/// producer-side settlement cause.
#[trace("TC-431", "FR-368-AC-22")]
#[test]
fn tc_431_a_model_subject_over_several_selections_has_no_derived_item() {
    fn anchor(package: &Value) -> Result<Value, (&'static str, &'static str)> {
        let roots: Vec<&Value> = package["semantic_graph"]["nodes"]
            .as_array()
            .expect("nodes")
            .iter()
            .filter(|node| node["semantic_form"] == "model_root")
            .collect();
        match roots.as_slice() {
            [root] => Ok(root["node_id"].clone()),
            _ => Err(("unsupported_projection", "unsupported-requested-capability")),
        }
    }
    // Claim nodes are document-held ids; compare them with the index view.
    let package = operand_slots::index_view(&parsed(PACKAGE_FIXTURE));
    let document = composed(&positive("derived-items-request"));
    let item = &document["request"]["items"][3];
    assert_eq!(
        anchor(&package),
        Ok(item["claim"]["node"].clone()),
        "one selection: the anchor is the model_root"
    );
    let mut two = package.clone();
    let nodes = two["semantic_graph"]["nodes"]
        .as_array_mut()
        .expect("nodes");
    let root = nodes
        .iter()
        .find(|node| node["semantic_form"] == "model_root")
        .expect("root")
        .clone();
    nodes.push(root);
    assert_eq!(
        anchor(&two),
        Err(("unsupported_projection", "unsupported-requested-capability"))
    );
}

/// FR-368-AC-16, AC-20, AC-21 and FR-331-AC-44: the adverse vectors that pin
/// each derived kind's extent rule, the derived `max_depth` rule and the
/// refusal of `transfer` are present by name, so deleting one is a failure and
/// not a silent loss of coverage.
#[trace("TC-431", "FR-368-AC-16")]
#[trace("TC-431", "FR-368-AC-20")]
#[trace("TC-431", "FR-331-AC-44")]
#[test]
fn tc_431_the_derived_item_adverse_vectors_cover_every_kind() {
    let adverse: Vec<String> = parsed(VECTORS)["adverse"]
        .as_array()
        .expect("adverse")
        .iter()
        .map(|vector| vector["name"].as_str().expect("name").to_owned())
        .collect();
    for kind in [
        "deadlock-freedom",
        "time-lock-freedom",
        "race-freedom",
        "refinement",
    ] {
        let stem = kind
            .strip_suffix("-freedom")
            .map_or_else(|| "refinement-item".to_owned(), |_| kind.to_owned());
        for name in [
            format!("{stem}-bounded-extent"),
            format!("{stem}-without-infinite-trace-domain"),
        ] {
            // The deadlock-freedom pair predates the per-kind names.
            let name = match name.as_str() {
                "deadlock-freedom-bounded-extent" => "derived-item-bounded-extent".to_owned(),
                "deadlock-freedom-without-infinite-trace-domain" => {
                    "derived-item-without-infinite-trace-domain".to_owned()
                }
                _ => name,
            };
            assert!(adverse.contains(&name), "adverse vector {name}");
        }
    }
    for name in [
        "deadlock-freedom-with-max-depth",
        "time-lock-freedom-with-max-depth",
        "race-freedom-with-max-depth",
        "item-kind-transfer",
        "deadlock-freedom-with-max-automaton-states",
        "time-lock-freedom-with-max-walk-steps",
        "deadlock-freedom-protocol-with-max-witness-set",
        "race-freedom-with-max-relation-tuples",
    ] {
        assert!(adverse.contains(&name.to_owned()), "adverse vector {name}");
    }
}

/// FR-331-AC-48: `memory` is a member of the request, and the identity
/// paragraph of the requirement names it; the request writer's identity is the
/// requirement's list.
#[trace("TC-431", "FR-331-AC-48")]
#[test]
fn tc_431_the_request_has_a_memory_member_and_its_identity_includes_it() {
    let mut document = composed(&positive("derived-items-request"));
    document["request"]["memory"] =
        serde_json::json!([{"parallel": "Example::Session::par", "model": "tso"}]);
    assert_eq!(
        errors(&validator(), &document),
        Vec::<String>::new(),
        "a memory selection is a request member"
    );
    document["request"]["memory"][0]["model"] = "weak".into();
    assert_ne!(
        errors(&validator(), &document),
        Vec::<String>::new(),
        "only sc, tso and ra are models"
    );
}

const REFINEMENT_FAILURE_VECTORS: &str =
    include_str!("../proposals/backend-provider-v1/refinement-failure-vectors.json");

/// FR-379-AC-14: the `RefinementFailure` definition admits exactly twelve
/// kinds, the seven base kinds, the two protocol relation kinds, the two timed
/// kinds and the hidden-candidate kind, each with exactly its members.
#[trace("TC-431", "FR-379-AC-14")]
#[test]
fn tc_431_refinement_failure_wire_kinds_are_closed() {
    let twelve = BTreeSet::from([
        "InitialNotAbstract",
        "StutterChanged",
        "AbstractStepRejected",
        "NoAbstractMatch",
        "Divergence",
        "Undefined",
        "AbstractUnfair",
        "RefusalNotPermitted",
        "TerminalSuccessMismatch",
        "AbstractClockGuard",
        "AbstractTimeInvariant",
        "HiddenUnfair",
    ]);
    let schema = parsed(SCHEMA);
    let admitted: Vec<&str> = schema["$defs"]["RefinementFailure"]["oneOf"]
        .as_array()
        .expect("kind branches")
        .iter()
        .flat_map(|branch| {
            let kind = &branch["properties"]["kind"];
            match kind["enum"].as_array() {
                Some(values) => values.iter().collect(),
                None => vec![&kind["const"]],
            }
        })
        .map(|kind| kind.as_str().expect("closed kind spelling"))
        .collect();
    assert_eq!(
        admitted.len(),
        twelve.len(),
        "each kind has one branch: {admitted:?}"
    );
    assert_eq!(
        admitted.into_iter().collect::<BTreeSet<_>>(),
        twelve,
        "the schema admits the twelve kinds"
    );
    let vectors = parsed(REFINEMENT_FAILURE_VECTORS);
    let validator = definition("RefinementFailure");
    let positive = vectors["wire"]["positive"]
        .as_array()
        .expect("positive wire cases");
    let kinds: BTreeSet<&str> = positive
        .iter()
        .map(|case| case["failure"]["kind"].as_str().expect("kind"))
        .collect();
    assert_eq!(
        kinds, twelve,
        "each of the twelve kinds has a positive case"
    );
    for case in positive {
        assert_eq!(
            errors(&validator, &case["failure"]),
            Vec::<String>::new(),
            "{}",
            case["name"]
        );
    }
    for case in vectors["wire"]["adverse"]
        .as_array()
        .expect("adverse wire cases")
    {
        assert_ne!(
            errors(&validator, &case["failure"]),
            Vec::<String>::new(),
            "{} is refused",
            case["name"]
        );
    }
}

fn labels(value: &Value) -> Vec<Value> {
    value.as_array().expect("label list").clone()
}

fn has(list: &[Value], label: &Value) -> bool {
    list.contains(label)
}

/// A product state's prefix step count in its wire spelling, a decimal string.
fn wire_position(product: &Value) -> Value {
    Value::String(
        product["position"]
            .as_u64()
            .expect("prefix step count")
            .to_string(),
    )
}

/// A member is stable when it enables no internal step.
fn stable(member: &Value) -> bool {
    !member["internal_enabled"]
        .as_bool()
        .expect("internal_enabled")
}

fn terminal(member: &Value) -> bool {
    stable(member) && labels(&member["enabled"]).is_empty()
}

/// The reference evaluator of FR-379 "Protocol relation failures" at one
/// product state: the failure reported, or none.
fn relation_failure(product: &Value) -> Option<Value> {
    if product.get("incoming_step_failure").is_some() {
        return None;
    }
    let position = wire_position(product);
    let concrete = &product["concrete"];
    let visible = labels(&concrete["visible"]);
    let concrete_stable = !concrete["stutter_enabled"]
        .as_bool()
        .expect("stutter_enabled");
    let members = product["abstract"].as_array().expect("abstract members");
    let stable_members: Vec<&Value> = members.iter().filter(|member| stable(member)).collect();
    if concrete_stable && !stable_members.is_empty() {
        let mut qualifying: Vec<Value> = labels(&stable_members[0]["enabled"])
            .into_iter()
            .filter(|label| {
                stable_members
                    .iter()
                    .all(|member| has(&labels(&member["enabled"]), label))
                    && !has(&visible, label)
            })
            .collect();
        qualifying.sort_by_key(|label| jcs_canonicalize(label).expect("canonical label"));
        if let Some(label) = qualifying.first() {
            return Some(
                serde_json::json!({"kind": "RefusalNotPermitted", "position": position, "label": label}),
            );
        }
    }
    let intended = concrete["intended"].as_bool().expect("intended");
    let concrete_terminal = !concrete["stutter_enabled"]
        .as_bool()
        .expect("stutter_enabled")
        && visible.is_empty();
    let success =
        |member: &&Value| terminal(member) && member["intended"].as_bool().expect("intended");
    let direction = if concrete_terminal && intended && !members.iter().any(|m| success(&m)) {
        "concrete-only"
    } else if concrete_terminal
        && !intended
        && !members.is_empty()
        && members.iter().all(|m| success(&m))
    {
        "abstract-only"
    } else {
        return None;
    };
    Some(
        serde_json::json!({"kind": "TerminalSuccessMismatch", "position": position, "direction": direction}),
    )
}

/// Replay of a recorded failure over a product state: the result label.
/// Holding is checked per recorded kind, as FR-379 states.
fn replay_relation_failure(product: &Value, recorded: &Value, loop_steps: u64) -> &'static str {
    if loop_steps > 0 {
        return "invalid_runtime_input/invalid-value";
    }
    if product.get("incoming_step_failure").is_some()
        || recorded["position"] != wire_position(product)
    {
        return "replay-parity";
    }
    let concrete = &product["concrete"];
    let visible = labels(&concrete["visible"]);
    let members = product["abstract"].as_array().expect("abstract members");
    let success =
        |member: &&Value| terminal(member) && member["intended"].as_bool().expect("intended");
    let concrete_terminal = !concrete["stutter_enabled"]
        .as_bool()
        .expect("stutter_enabled")
        && visible.is_empty();
    let intended = concrete["intended"].as_bool().expect("intended");
    let holds = match recorded["kind"].as_str().expect("kind") {
        "RefusalNotPermitted" => {
            let label = &recorded["label"];
            let stable_members: Vec<&Value> = members.iter().filter(|m| stable(m)).collect();
            !concrete["stutter_enabled"]
                .as_bool()
                .expect("stutter_enabled")
                && !stable_members.is_empty()
                && stable_members
                    .iter()
                    .all(|m| has(&labels(&m["enabled"]), label))
                && !has(&visible, label)
        }
        "TerminalSuccessMismatch" => match recorded["direction"].as_str().expect("direction") {
            "concrete-only" => {
                concrete_terminal && intended && !members.iter().any(|m| success(&m))
            }
            _ => {
                concrete_terminal
                    && !intended
                    && !members.is_empty()
                    && members.iter().all(|m| success(&m))
            }
        },
        _ => false,
    };
    if holds {
        "reproduced-with-evaluated-witness"
    } else {
        "replay-parity"
    }
}

/// FR-379-AC-8 to AC-13: the product and replay vectors of the two protocol
/// relation failures.
#[trace("TC-318", "FR-379-AC-8")]
#[trace("TC-318", "FR-379-AC-9")]
#[trace("TC-318", "FR-379-AC-10")]
#[trace("TC-318", "FR-379-AC-11")]
#[trace("TC-318", "FR-379-AC-12")]
#[trace("TC-318", "FR-379-AC-13")]
#[trace("TC-318", "FR-177-AC-7")]
#[test]
fn tc_318_protocol_relation_failure_vectors() {
    let vectors = parsed(REFINEMENT_FAILURE_VECTORS);
    let products = vectors["products"].as_array().expect("products");
    let validator = definition("RefinementFailure");
    for product in products {
        let computed = relation_failure(product);
        let expected = product["expected"].clone();
        assert_eq!(
            computed.clone().unwrap_or(Value::Null),
            expected,
            "{}",
            product["name"]
        );
        if let Some(failure) = computed {
            assert_eq!(
                errors(&validator, &failure),
                Vec::<String>::new(),
                "{} is a wire failure",
                product["name"]
            );
        }
    }
    for replay in vectors["replays"].as_array().expect("replays") {
        let product = products
            .iter()
            .find(|p| p["name"] == replay["product"])
            .expect("replay product");
        assert_eq!(
            errors(&validator, &replay["recorded"]),
            Vec::<String>::new(),
            "{} records a wire failure",
            replay["name"]
        );
        let result = replay_relation_failure(
            product,
            &replay["recorded"],
            replay["loop_steps"].as_u64().expect("loop_steps"),
        );
        assert_eq!(
            result,
            replay["expected"].as_str().expect("expected"),
            "{}",
            replay["name"]
        );
    }
}

/// FR-331-AC-58: `bounded-search-incomplete` with reason
/// `certificate-unchecked` is a closed search whose certificate no checker
/// accepted, so it is admitted without `task_search`; reason
/// `unresolved-dynamics` still requires the frontier evidence.
#[trace("TC-431", "FR-331-AC-58")]
#[test]
fn certificate_unchecked_incomplete_needs_no_task_search() {
    let base = positive("task-search-unresolved-dynamics");
    let stage = definition(stage_definition(base["stage"].as_str().expect("stage")));
    assert!(
        stage.is_valid(&base["document"]),
        "the base vector is admitted"
    );

    let mut unchecked = base["document"].clone();
    unchecked["results"][0]["cause"]["reason"] = Value::from("certificate-unchecked");
    let with_search = unchecked.clone();
    unchecked["results"][0]
        .as_object_mut()
        .expect("result entry")
        .remove("task_search");
    assert!(
        stage.is_valid(&unchecked),
        "certificate-unchecked is admitted without task_search"
    );
    assert!(
        !stage.is_valid(&with_search),
        "certificate-unchecked carries no task_search"
    );

    let mut unresolved = unchecked.clone();
    unresolved["results"][0]["cause"]["reason"] = Value::from("unresolved-dynamics");
    assert!(
        !stage.is_valid(&unresolved),
        "unresolved-dynamics still requires task_search"
    );

    let mut unknown = unchecked;
    unknown["results"][0]["cause"]["reason"] = Value::from("closed");
    assert!(
        !stage.is_valid(&unknown),
        "an unregistered reason is refused"
    );
}

/// FR-331-AC-74: the required region route has one typed incomplete cause.
#[trace("TC-431", "FR-331-AC-74")]
#[test]
fn tc_431_route_unavailable_for_region_mdp_is_a_closed_incomplete_cause() {
    let base = positive("task-search-unresolved-dynamics");
    let stage = definition(stage_definition(base["stage"].as_str().expect("stage")));
    let mut outcome = base["document"].clone();
    let result = outcome["results"][0]
        .as_object_mut()
        .expect("incomplete result entry");
    result.remove("task_search");
    result.insert(
        "cause".into(),
        json!({"type": "route-unavailable", "reason": "region-mdp"}),
    );
    assert!(
        stage.is_valid(&outcome),
        "the required region route has a typed incomplete cause"
    );

    for (name, cause) in [
        ("missing reason", json!({"type": "route-unavailable"})),
        (
            "unknown reason",
            json!({"type": "route-unavailable", "reason": "digital-mdp"}),
        ),
        (
            "extra member",
            json!({"type": "route-unavailable", "reason": "region-mdp", "extra": true}),
        ),
    ] {
        let mut invalid = outcome.clone();
        invalid["results"][0]["cause"] = cause;
        assert!(!stage.is_valid(&invalid), "{name} is refused");
    }
}

/// FR-413-AC-19: the `expected-total` claim bound is admitted under both
/// comparisons with exactly its three members, and a `StatisticalVerdict`
/// does not carry it.
#[trace("TC-431", "FR-413-AC-19")]
#[test]
fn expected_total_claim_bound_wire_forms() {
    let bound = definition("ProbabilisticBound");
    let half = serde_json::json!({"numerator": "1", "denominator": "2"});
    let at_most = serde_json::json!({"type": "expected-total", "comparison": "less-or-equal", "threshold": half});
    let at_least = serde_json::json!({"type": "expected-total", "comparison": "greater-or-equal", "threshold": half});
    assert!(bound.is_valid(&at_most), "less-or-equal is admitted");
    assert!(bound.is_valid(&at_least), "greater-or-equal is admitted");

    let with_level = serde_json::json!({"type": "expected-total", "comparison": "less-or-equal", "threshold": half, "level": half});
    let extra = serde_json::json!({"type": "expected-total", "comparison": "less-or-equal", "threshold": half, "reward": "energy"});
    let strict_less =
        serde_json::json!({"type": "expected-total", "comparison": "less", "threshold": half});
    let strict_greater =
        serde_json::json!({"type": "expected-total", "comparison": "greater", "threshold": half});
    assert!(!bound.is_valid(&with_level), "a level is refused");
    assert!(!bound.is_valid(&extra), "an extra member is refused");
    assert!(!bound.is_valid(&strict_less), "`less` is refused");
    assert!(!bound.is_valid(&strict_greater), "`greater` is refused");

    let verdict = definition("StatisticalVerdict");
    let mut judged = published_statistical_verdict();
    judged["bound"] = serde_json::json!({"type": "probability", "comparison": "less-or-equal", "threshold": half});
    assert!(
        verdict.is_valid(&judged),
        "a verdict with a probability bound is admitted"
    );
    for refused in [at_most, at_least] {
        judged["bound"] = refused;
        assert!(
            !verdict.is_valid(&judged),
            "a verdict does not carry expected-total"
        );
    }
}

/// The exact-only elapsed bound keeps its own comparison and has no quantile level.
#[trace("TC-431", "FR-413-AC-20")]
#[test]
fn expected_elapsed_claim_bound_wire_forms() {
    let bound = definition("ProbabilisticBound");
    let verdict = definition("StatisticalVerdict");
    let threshold = json!({"numerator": "3", "denominator": "1"});
    let mut statistical = published_statistical_verdict();
    assert!(
        verdict.is_valid(&statistical),
        "the published statistical verdict is admitted"
    );

    for comparison in ["less-or-equal", "greater-or-equal"] {
        let valid =
            json!({"type": "expected-elapsed", "comparison": comparison, "threshold": threshold});
        assert_eq!(
            errors(&bound, &valid),
            Vec::<String>::new(),
            "elapsed {comparison}"
        );
        statistical["bound"] = valid.clone();
        assert!(
            !verdict.is_valid(&statistical),
            "elapsed is exact-only under {comparison}"
        );

        for member in ["type", "comparison", "threshold"] {
            let mut missing = valid.clone();
            missing
                .as_object_mut()
                .expect("bound object")
                .remove(member);
            assert!(
                !bound.is_valid(&missing),
                "elapsed without {member} is refused"
            );
        }
        for (member, value) in [
            ("level", json!({"numerator": "1", "denominator": "2"})),
            ("unit", json!("ms")),
            ("reward", json!("elapsed")),
        ] {
            let mut extra = valid.clone();
            extra[member] = value;
            assert!(
                !bound.is_valid(&extra),
                "elapsed with extra {member} is refused"
            );
        }
        for invalid_comparison in ["less", "greater", "at-most"] {
            let mut invalid = valid.clone();
            invalid["comparison"] = json!(invalid_comparison);
            assert!(
                !bound.is_valid(&invalid),
                "comparison {invalid_comparison} is refused"
            );
        }
        for invalid_threshold in [
            json!(3),
            json!("3"),
            json!({"numerator": 3, "denominator": "1"}),
            json!({"numerator": "3", "denominator": "0"}),
        ] {
            let mut invalid = valid.clone();
            invalid["threshold"] = invalid_threshold;
            assert!(
                !bound.is_valid(&invalid),
                "non-rational threshold is refused: {invalid}"
            );
        }
    }
}

/// Timed idle choices use their complete canonical bodies, including in a mixture.
#[trace("TC-431", "FR-412-AC-43")]
#[test]
fn timed_idle_policy_wire_forms() {
    let choice = definition("ProbabilityPolicyChoice");
    let probability = json!({"numerator": "1", "denominator": "4"});
    let mixture = |action: &Value| {
        json!({"type": "randomized", "choices": [
            {"choice": ["idle-delay"], "probability": {"numerator": "3", "denominator": "4"}},
            {"choice": action, "probability": probability}
        ]})
    };
    for tag in ["enter-idle-delay", "idle-delay", "idle-observe"] {
        let action = json!([tag]);
        assert!(choice.is_valid(&action), "canonical {tag} is admitted");
        assert!(
            choice.is_valid(&mixture(&action)),
            "canonical {tag} alternative is admitted"
        );
    }
    for malformed in [
        json!([]),
        json!(["idle-unknown"]),
        json!(["idle_observe"]),
        json!(["idle-delay", 1]),
        json!({"type": "idle-observe"}),
    ] {
        assert!(
            !choice.is_valid(&malformed),
            "malformed idle body is refused: {malformed}"
        );
        assert!(
            !choice.is_valid(&mixture(&malformed)),
            "malformed idle alternative is refused: {malformed}"
        );
    }
    let valid = mixture(&json!(["idle-observe"]));
    assert!(
        choice.is_valid(&valid),
        "the geometric idle mixture is admitted"
    );
    for (name, pointer, value) in [
        (
            "one alternative",
            "/choices",
            json!([{"choice": ["idle-delay"], "probability": {"numerator": "1", "denominator": "1"}}]),
        ),
        (
            "non-rational probability",
            "/choices/0/probability",
            json!("3/4"),
        ),
        (
            "unknown alternative member",
            "/choices/0/extra",
            json!(true),
        ),
        ("unknown wrapper member", "/extra", json!(true)),
    ] {
        let mut malformed = valid.clone();
        if pointer == "/extra" {
            malformed["extra"] = value;
        } else if pointer == "/choices/0/extra" {
            malformed["choices"][0]["extra"] = value;
        } else {
            *malformed
                .pointer_mut(pointer)
                .expect("existing mixture member") = value;
        }
        assert!(!choice.is_valid(&malformed), "{name} is refused");
    }
    let published = positive("fr413-randomized-witness-scheduler");
    let transition = &published["document"]["counterexamples"][0]["counterexample"]["scheduler"]["entries"]
        [0]["choice"]["choices"][0]["choice"];
    assert!(
        choice.is_valid(transition),
        "existing transition choice remains admitted"
    );
    assert!(
        choice.is_valid(&json!({"type": "reset"})),
        "existing reset remains admitted"
    );
    assert!(
        choice.is_valid(&json!({"type": "randomized", "choices": [
            {"choice": transition, "probability": probability},
            {"choice": {"type": "reset"}, "probability": {"numerator": "3", "denominator": "4"}}
        ]})),
        "existing randomized reset form remains admitted"
    );
}

/// An obligation's optional owning model is distinct from its referenced subject model.
#[trace("TC-431", "FR-412-AC-44")]
#[test]
fn certificate_identity_preserves_optional_owner_wire_forms() {
    let identity = definition("CertificateIdentity");
    let certificate = definition("ProbabilityCertificate");
    let published = positive("probabilistic-outcome");
    let mut document = published["document"]["results"][1]["certificate"].clone();
    assert!(
        identity.is_valid(&document["identity"]),
        "the published owner identity is admitted"
    );
    assert!(
        certificate.is_valid(&document),
        "the published certificate is admitted"
    );
    document["identity"]["model"] = Value::Null;
    assert!(
        identity.is_valid(&document["identity"]),
        "an absent owner is encoded as null"
    );
    assert!(
        certificate.is_valid(&document),
        "a source-authored claim certificate has no model owner"
    );
    let valid = &document["identity"];
    for member in ["node_id", "model", "ordinal"] {
        let mut missing = valid.clone();
        missing
            .as_object_mut()
            .expect("identity object")
            .remove(member);
        assert!(
            !identity.is_valid(&missing),
            "identity without {member} is refused"
        );
    }
    for model in [json!(""), json!(0), json!(false), json!({}), json!([])] {
        let mut malformed = valid.clone();
        malformed["model"] = model;
        assert!(
            !identity.is_valid(&malformed),
            "invalid model kind or empty identity is refused: {malformed}"
        );
    }
    for (member, value) in [
        ("node_id", Value::Null),
        ("ordinal", json!(-1)),
        ("extra", json!(true)),
    ] {
        let mut malformed = valid.clone();
        malformed[member] = value;
        assert!(
            !identity.is_valid(&malformed),
            "invalid identity {member} is refused"
        );
    }
}

/// Compose the bound, certificate policy and witness wrapper without claiming replay.
#[trace(
    "TC-431",
    "FR-413-AC-20",
    "FR-413-AC-21",
    "FR-412-AC-43",
    "FR-412-AC-44"
)]
#[test]
fn expected_elapsed_counterexample_carries_idle_certificate_policy() {
    let outcome = definition(stage_definition("outcome"));
    let counterexample = definition("ProbabilisticCounterexample");
    let mut document = positive("fr413-randomized-witness-scheduler")["document"].clone();
    let mut certificate =
        positive("probabilistic-outcome")["document"]["results"][1]["certificate"].clone();
    let mixture = json!({"type": "randomized", "choices": [
        {"choice": ["idle-delay"], "probability": {"numerator": "3", "denominator": "4"}},
        {"choice": ["idle-observe"], "probability": {"numerator": "1", "denominator": "4"}}
    ]});
    // Reuse the published identity/key fixture; this qualifies wire shape, not a graph.
    certificate["identity"]["model"] = Value::Null;
    certificate["values"][0]["value"] = json!({"numerator": "5", "denominator": "1"});
    certificate["policy"] =
        json!([{ "state": certificate["values"][0]["state"], "choice": mixture }]);
    let witness = &mut document["counterexamples"][0]["counterexample"];
    witness["bound"] = json!({"type": "expected-elapsed", "comparison": "less-or-equal", "threshold": {"numerator": "3", "denominator": "1"}});
    witness["scheduler"]["entries"][0]["choice"] = mixture;
    witness["evidence"] = json!({"type": "subsystem", "certificates": [certificate]});
    assert_eq!(
        errors(&counterexample, witness),
        Vec::<String>::new(),
        "closed elapsed counterexample shape"
    );
    assert_eq!(
        errors(&outcome, &document),
        Vec::<String>::new(),
        "elapsed witness fits the result envelope"
    );

    for (name, pointer, value) in [
        ("strict bound", "/bound/comparison", json!("less")),
        (
            "malformed certificate idle body",
            "/evidence/certificates/0/policy/0/choice/choices/0/choice",
            json!(["idle-delay", 1]),
        ),
        (
            "non-rational scheduler probability",
            "/scheduler/entries/0/choice/choices/0/probability",
            json!("3/4"),
        ),
    ] {
        let mut malformed = document["counterexamples"][0]["counterexample"].clone();
        *malformed
            .pointer_mut(pointer)
            .expect("existing witness member") = value;
        assert!(!counterexample.is_valid(&malformed), "{name} is refused");
    }
    let mut malformed = document["counterexamples"][0]["counterexample"].clone();
    malformed["scheduler"]["entries"][0]["choice"]["extra"] = json!(true);
    assert!(
        !counterexample.is_valid(&malformed),
        "extra randomized scheduler member is refused"
    );
    malformed["scheduler"]["entries"][0]["choice"]
        .as_object_mut()
        .expect("mixture object")
        .remove("extra");
    malformed["scheduler"]["entries"][0]["choice"]["choices"]
        .as_array_mut()
        .expect("choices")
        .pop();
    assert!(
        !counterexample.is_valid(&malformed),
        "one-alternative scheduler is refused"
    );
}

/// The published `probabilistic-outcome` verdict, the base of the FR-410 wire
/// cases below.
fn published_statistical_verdict() -> Value {
    let vectors = parsed(VECTORS);
    let mut found = None;
    let mut stack = vec![vectors];
    while let Some(value) = stack.pop() {
        match value {
            Value::Object(map) => {
                if map.contains_key("witnesses") && map.contains_key("basis") {
                    found = Some(Value::Object(map));
                    break;
                }
                stack.extend(map.into_iter().map(|(_, v)| v));
            }
            Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    found.expect("a published StatisticalVerdict")
}

/// FR-410-AC-6 to FR-410-AC-11 and FR-331's `no-estimate` cause: the
/// statistical verdict wire forms, decided by the schema.
#[trace(
    "TC-355",
    "TC-358",
    "TC-359",
    "FR-410-AC-6",
    "FR-410-AC-7",
    "FR-410-AC-8",
    "FR-410-AC-9",
    "FR-410-AC-10",
    "FR-410-AC-11"
)]
#[test]
fn statistical_verdict_wire_forms() {
    let verdict = definition("StatisticalVerdict");
    let witness = definition("SampledWitness");
    let cause = definition("IncompleteCause");
    let transition = definition("TransitionIdentity");
    let base = published_statistical_verdict();
    assert!(verdict.is_valid(&base), "the published verdict is admitted");

    // AC-6: scheduled identity and the witness-local stutter form.
    let send = serde_json::json!({"type": "transition", "operation": "Server::send", "receiver": null, "arguments": [{"type": "integer", "value": "1"}]});
    let stutter = serde_json::json!({"type": "stutter"});
    let step = |transition: &Value, scheduled: &Value, random: Value| {
        serde_json::json!({
            "transition": transition, "post_state": base["provenance"]["tests"][0]["initial_state"], "scheduled": scheduled, "random": random, "draws": [], "rewards": []
        })
    };
    let sample = |steps: Vec<Value>, value: Value| {
        serde_json::json!({
            "test": 0, "trace_index": "0", "steps": steps, "probability": {"numerator": "1", "denominator": "2"}, "value": value
        })
    };
    let event_false = serde_json::json!({"type": "event", "value": false});
    let schema_state = |w: &Value| witness.is_valid(w);
    let with_state = |mut w: Value| {
        let state = serde_json::json!({"key": "eyJmaWVsZHMiOlt7Im5hbWUiOiJuIiwidmFsdWUiOnsidHlwZSI6ImludGVnZXIiLCJ2YWx1ZSI6IjIifX1dLCJuYW1lIjoiU3RhdGUiLCJ0eXBlIjoicmVjb3JkIn0"});
        for s in w["steps"].as_array_mut().unwrap() {
            s["post_state"] = state.clone();
        }
        w
    };
    let admitted = with_state(sample(
        vec![
            step(
                &send,
                &send,
                serde_json::json!([{"type": "integer", "value": "3"}]),
            ),
            step(&stutter, &stutter, serde_json::json!([])),
        ],
        event_false.clone(),
    ));
    assert!(
        schema_state(&admitted),
        "AC-6: a scheduled identity and a stutter step are admitted"
    );
    let mut bare = admitted.clone();
    bare["steps"][0]["scheduled"] = serde_json::json!({"type": "integer", "value": "1"});
    assert!(
        !schema_state(&bare),
        "AC-6: a bare typed value is no scheduled identity"
    );
    let mut stutter_op = admitted.clone();
    stutter_op["steps"][1]["transition"] =
        serde_json::json!({"type": "stutter", "operation": "Server::send"});
    assert!(
        !schema_state(&stutter_op),
        "AC-6: a stutter names no operation"
    );
    assert!(
        !transition.is_valid(&stutter),
        "the stutter form is local to the witness step"
    );

    // AC-7: censored measure and quantile.
    let horizon = serde_json::json!({"type": "censored", "horizon": {"value": {"numerator": "10", "denominator": "1"}}});
    let censored = with_state(sample(vec![], horizon.clone()));
    assert!(
        schema_state(&censored),
        "AC-7: a censored witness value is admitted"
    );
    assert!(
        !schema_state(&with_state(sample(
            vec![],
            serde_json::json!({"type": "censored"})
        ))),
        "AC-7: censored needs horizon"
    );
    let mut quantile = base.clone();
    quantile["estimate"]["quantile"] = horizon;
    assert!(
        verdict.is_valid(&quantile),
        "AC-7: a censored quantile is admitted"
    );

    // AC-8: no estimate, and the no-estimate cause.
    let mut no_estimate = base.clone();
    no_estimate.as_object_mut().unwrap().remove("estimate");
    assert!(
        !verdict.is_valid(&no_estimate),
        "AC-8: an accepted verdict needs an estimate"
    );
    let mut no_value = base.clone();
    no_value["estimate"]
        .as_object_mut()
        .unwrap()
        .remove("value");
    assert!(
        !verdict.is_valid(&no_value),
        "AC-8: an estimate carries value"
    );
    for reason in ["no-counted-sample", "no-positive-weight-cycle"] {
        assert!(
            cause.is_valid(&serde_json::json!({"type": "no-estimate", "reason": reason})),
            "{reason}"
        );
    }
    assert!(!cause.is_valid(&serde_json::json!({"type": "no-estimate", "reason": "no-counted-sample", "limit": "max_samples"})), "AC-8: no-estimate names no limit");

    // AC-9: counts are integers.
    let mut text_count = base.clone();
    text_count["basis"]["samples"] = Value::from("40");
    assert!(
        !verdict.is_valid(&text_count),
        "AC-9: a count is a JSON integer"
    );

    // AC-10 and AC-11: the two decisions that carry no estimate.
    let undefined = serde_json::json!({"type": "undefined-evaluation", "where": {"position": 1, "document": "document-3", "locus": {"node": {"ordinal": 0, "package": "example", "path": ["Example", "Tank"]}, "occurrence": {"role": "claim", "ordinal": 0}}}, "cause": "absent-key"});
    let without = |decision: Value| {
        let mut v = base.clone();
        v["decision"] = decision.clone();
        v.as_object_mut().unwrap().remove("estimate");
        v["tests"][0]["decision"] = decision;
        v["tests"][0].as_object_mut().unwrap().remove("estimate");
        v
    };
    for (id, decision) in [
        (
            "AC-10",
            serde_json::json!({"type": "rejected", "cause": undefined}),
        ),
        (
            "AC-11",
            serde_json::json!({"type": "undecided", "cause": {"type": "undecided-successor"}}),
        ),
    ] {
        let absent = without(decision);
        assert!(verdict.is_valid(&absent), "{id}: no estimate is admitted");
        let mut present = absent.clone();
        present["estimate"] = base["estimate"].clone();
        assert!(!verdict.is_valid(&present), "{id}: an estimate is refused");
    }
    let indifference =
        without(serde_json::json!({"type": "undecided", "cause": {"type": "indifference-region"}}));
    assert!(
        !verdict.is_valid(&indifference),
        "AC-11: indifference-region needs an estimate"
    );
}

/// FR-410-AC-14: a sampled witness records each step's draws in consumption
/// order, the losing racer's delay included, its rewards, and under a grid
/// the run end; the schema decides each shape.
#[trace("TC-431", "FR-410-AC-14")]
#[test]
fn sampled_witness_draws_rewards_and_end() {
    let verdict = definition("StatisticalVerdict");
    let rational = |n: &str, d: &str| json!({"numerator": n, "denominator": d});
    let identity = |operation: &str| json!({"type": "transition", "operation": operation, "receiver": null, "arguments": []});
    let delay_draw = |choice: Value, operation: &str, delay: Value| json!({"choice": choice, "delay": {"identity": identity(operation), "delay": delay}});
    // Two racers at one step: `reply` wins at 1, the losing `timeout` drew 5/2.
    let step = json!({
        "transition": identity("Call::reply"), "post_state": state(1), "scheduled": identity("Call::reply"), "random": [],
        "delay": rational("1", "1"),
        "draws": [delay_draw(json!(0), "Call::reply", rational("1", "1")), delay_draw(json!(1), "Call::timeout", rational("5", "2"))],
        "rewards": []
    });
    let time_lock = json!({"type": "time-lock", "state": state(2), "stamp": rational("7", "2")});
    let witness = |steps: Vec<Value>, end: Option<Value>| {
        let mut w = json!({"test": 0, "trace_index": "0", "steps": steps, "probability": rational("1", "2"), "value": {"type": "event", "value": false}});
        if let Some(end) = end {
            w["end"] = end;
        }
        w
    };
    let mut timed = published_statistical_verdict();
    timed["basis"]["grid"] = json!(16);
    let with = |base: &Value, w: Value| {
        let mut v = base.clone();
        v["witnesses"] = json!([w]);
        v
    };

    let admitted = with(&timed, witness(vec![step.clone()], Some(time_lock.clone())));
    assert!(
        verdict.is_valid(&admitted),
        "a timed witness with a loser draw and a time-lock end is admitted"
    );
    for end in [
        json!({"type": "crossing", "step": step.clone()}),
        json!({"type": "idle-tail"}),
        json!({"type": "complete"}),
    ] {
        assert!(
            verdict.is_valid(&with(
                &timed,
                witness(vec![step.clone()], Some(end.clone()))
            )),
            "end {end} is admitted"
        );
    }
    let mut free_point = step.clone();
    free_point["draws"][1]["choice"] = Value::Null;
    assert!(
        verdict.is_valid(&with(
            &timed,
            witness(vec![free_point], Some(time_lock.clone()))
        )),
        "a delay draw that drew no value has choice null"
    );
    let mut rewarded = step.clone();
    rewarded["rewards"] = json!([{"name": "duration", "value": {"type": "rational", "numerator": "1", "denominator": "1", "unit": "ms"}}]);
    assert!(
        verdict.is_valid(&with(
            &timed,
            witness(vec![rewarded.clone()], Some(time_lock.clone()))
        )),
        "a step reward is admitted"
    );

    let untimed = published_statistical_verdict();
    assert!(
        untimed["basis"].get("grid").is_none(),
        "the published verdict has no grid"
    );
    let send = identity("Server::send");
    let untimed_step = json!({
        "transition": send, "post_state": state(1), "scheduled": send, "random": [],
        "draws": [{"choice": 0, "item": 1}], "rewards": []
    });
    assert!(
        verdict.is_valid(&with(&untimed, witness(vec![untimed_step], None))),
        "an untimed witness with item draws and no end is admitted"
    );

    let refused = |v: &Value, why: &str| assert!(!verdict.is_valid(v), "{why} is refused");
    for member in ["draws", "rewards"] {
        let mut missing = step.clone();
        missing.as_object_mut().unwrap().remove(member);
        refused(
            &with(&timed, witness(vec![missing], Some(time_lock.clone()))),
            &format!("a step without {member}"),
        );
    }
    let mut both = step.clone();
    both["draws"][0]["item"] = json!(0);
    refused(
        &with(&timed, witness(vec![both], Some(time_lock.clone()))),
        "a draw with delay and item",
    );
    let mut null_item = step.clone();
    null_item["draws"] = json!([{"choice": null, "item": 0}]);
    refused(
        &with(&timed, witness(vec![null_item], Some(time_lock.clone()))),
        "an item draw with choice null",
    );
    let mut no_identity = step.clone();
    no_identity["draws"][1]["delay"]
        .as_object_mut()
        .unwrap()
        .remove("identity");
    refused(
        &with(&timed, witness(vec![no_identity], Some(time_lock.clone()))),
        "a delay draw without identity",
    );
    let mut nameless = rewarded.clone();
    nameless["rewards"][0]
        .as_object_mut()
        .unwrap()
        .remove("name");
    refused(
        &with(&timed, witness(vec![nameless], Some(time_lock.clone()))),
        "a reward without name",
    );
    refused(
        &with(&timed, witness(vec![step.clone()], None)),
        "a witness without end under a grid",
    );
    refused(
        &with(
            &untimed,
            witness(vec![step.clone()], Some(time_lock.clone())),
        ),
        "a witness with end and no grid",
    );
    refused(
        &with(
            &timed,
            witness(
                vec![step.clone()],
                Some(json!({"type": "time-lock", "state": state(2)})),
            ),
        ),
        "a time-lock end without stamp",
    );
    refused(
        &with(
            &timed,
            witness(vec![step.clone()], Some(json!({"type": "crossing"}))),
        ),
        "a crossing end without step",
    );
    refused(
        &with(
            &timed,
            witness(vec![step.clone()], Some(json!({"type": "horizon"}))),
        ),
        "an unknown end type",
    );

    // A stutter step consumes no draw and earns no reward (a schema rule).
    let stutter = json!({"type": "stutter"});
    let stutter_step = json!({"transition": stutter, "post_state": state(1), "scheduled": stutter, "random": [], "draws": [], "rewards": []});
    assert!(
        verdict.is_valid(&with(
            &timed,
            witness(
                vec![step.clone(), stutter_step.clone()],
                Some(time_lock.clone())
            )
        )),
        "a stutter step with no draws and no rewards is admitted"
    );
    let mut drawn_stutter = stutter_step.clone();
    drawn_stutter["draws"] = json!([{"choice": 0, "item": 0}]);
    refused(
        &with(
            &timed,
            witness(vec![step.clone(), drawn_stutter], Some(time_lock.clone())),
        ),
        "a stutter step with a draw",
    );
    let mut rewarded_stutter = stutter_step;
    rewarded_stutter["rewards"] = rewarded["rewards"].clone();
    refused(
        &with(
            &timed,
            witness(vec![step, rewarded_stutter], Some(time_lock.clone())),
        ),
        "a stutter step with a reward",
    );

    // Reward order, duplicates and one entry per declared reward are replay
    // checks: the schema admits a reward named twice.
    let mut twice = rewarded.clone();
    let reward = twice["rewards"][0].clone();
    twice["rewards"].as_array_mut().unwrap().push(reward);
    assert!(
        verdict.is_valid(&with(&timed, witness(vec![twice], Some(time_lock)))),
        "a reward named twice is left to replay"
    );
}

/// FR-418-AC-19: a task-product certificate's unreached node and extra edge
/// are named rejection rules at the node and edge loci.
#[trace("TC-371", "FR-418-AC-19")]
#[test]
fn task_product_canonical_closure_rules() {
    let rejected = definition("CertificateRejected");
    for cause in [
        serde_json::json!({"type": "certificate-rejected", "rule": "unreached-node", "at": {"node": 3}}),
        serde_json::json!({"type": "certificate-rejected", "rule": "extra-edge", "at": {"edge": 5}}),
    ] {
        assert!(rejected.is_valid(&cause), "{cause}");
    }
    assert!(!rejected.is_valid(&serde_json::json!({"type": "certificate-rejected", "rule": "unreached-node", "at": {"edge": 5}})), "unreached-node is a node rule");
    assert!(!rejected.is_valid(&serde_json::json!({"type": "certificate-rejected", "rule": "extra-edge", "at": {"node": 3}})), "extra-edge is an edge rule");
}

const LONG_RUN_COMPONENT_VECTORS: &str =
    include_str!("../proposals/backend-provider-v1/long-run-component-vectors.json");

/// Terminal bodies have their own closed alternative. Shape admission says
/// nothing about whether the fixture's state really enables that action.
#[trace("TC-2115", "FR-412-AC-48")]
#[test]
fn terminal_long_run_policy_shape_controls() {
    let validator = definition("ProbabilityCertificate");
    let vectors = parsed(include_str!(
        "../proposals/backend-provider-v1/terminal-long-run-vectors.json"
    ));
    for case in vectors["cases"].as_array().unwrap() {
        let mut certificate = vectors["base"].clone();
        certificate["objective"]["optimization"] = case["optimization"].clone();
        certificate["components"][0]["policy"] = case["policy"].clone();
        assert_eq!(
            validator.is_valid(&certificate),
            case["schema_valid"].as_bool().unwrap(),
            "{}",
            case["id"]
        );
    }
    let schema = parsed(SCHEMA);
    let choices = schema["$defs"]["ProbabilityPolicyChoice"]["oneOf"]
        .as_array()
        .unwrap();
    assert_eq!(choices.len(), 5);
    assert_eq!(choices[4]["$ref"], "#/$defs/ProbabilityTerminalAction");
    let idle = definition("ProbabilityIdleAction");
    assert!(!idle.is_valid(&json!(["terminal-stutter"])));
    let terminal = definition("ProbabilityTerminalAction");
    assert!(terminal.is_valid(&json!(["terminal-stutter"])));
    assert!(!terminal.is_valid(&json!(["idle-observe"])));
    assert!(definition("LongRunClassPair").is_valid(&vectors["base"]["components"][0]));
    // Existing ordinary identity, reset and timed-idle choices stay admitted.
    let choice = definition("ProbabilityPolicyChoice");
    for existing in [
        json!({"type": "transition", "operation": "stay", "receiver": null, "arguments": []}),
        json!({"type": "reset"}),
        json!(["idle-delay"]),
    ] {
        assert!(choice.is_valid(&existing));
    }
}

/// Scalar mixed-weight transport remains closed, with value and witness policy
/// required. This is schema qualification, not numerical model evidence.
#[trace("TC-2115", "FR-412-AC-33", "FR-412-AC-47")]
#[test]
fn tc_2115_mixed_weight_component_carries_a_zero_weight_pair() {
    let validator = definition("ProbabilityCertificate");
    let vectors = parsed(LONG_RUN_COMPONENT_VECTORS);
    for case in vectors["cases"].as_array().expect("cases") {
        let mut certificate = vectors["base"].clone();
        certificate["components"] = case["components"].clone();
        assert_eq!(
            validator.is_valid(&certificate),
            case["valid"].as_bool().expect("valid"),
            "{}",
            case["id"]
        );
    }
}

/// The scalar pair retains Rational typing, canonical member order and closed
/// object shape; requiring its policy does not widen the other formats.
#[trace("TC-2115", "FR-412-AC-33", "FR-412-AC-47")]
#[test]
fn tc_2115_scalar_zero_pair_retains_rationals_and_canonical_shape() {
    let validator = definition("ProbabilityCertificate");
    let vectors = parsed(LONG_RUN_COMPONENT_VECTORS);
    let mut certificate = vectors["base"].clone();
    certificate["components"] = vectors["cases"][0]["components"].clone();
    let bytes = jcs_canonicalize(&certificate).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        certificate
    );
    let pair = &certificate["components"][0]["zero_weight"];
    assert_eq!(jcs_canonicalize(pair).unwrap(),
        br#"{"bias":[{"state":"Ag","value":{"denominator":"1","numerator":"0"}}],"gain":{"denominator":"1","numerator":"0"},"policy":[{"choice":{"arguments":[],"operation":"stay-b","receiver":null,"type":"transition"},"state":"Ag"}],"value":{"denominator":"2","numerator":"1"}}"#);
    for value in [
        json!("1/2"),
        json!(0.5),
        json!({"numerator": 1, "denominator": "2"}),
    ] {
        let mut adverse = certificate.clone();
        adverse["components"][0]["zero_weight"]["value"] = value;
        assert!(!validator.is_valid(&adverse));
    }
    let mut array = certificate.clone();
    array["components"][0]["zero_weight"] = json!([pair]);
    assert!(!validator.is_valid(&array), "the zero pair stays scalar");
    let mut extra = certificate;
    extra["components"][0]["zero_weight"]["unexpected"] = json!([]);
    assert!(!validator.is_valid(&extra));
}

/// FR-331-AC-69: a non-proved state-graph result entry names its claim instance
/// by a typed key, and a two-parameter evidence arm lists both bindings.
#[trace("TC-431", "FR-331-AC-69")]
#[test]
fn tc_431_state_graph_result_instance_and_evidence_list() {
    let result = definition("Result");
    let key = json!({"type": "integer", "value": "1"});
    let instance = json!({"type": "instance", "parameter": "c", "key": key});
    let entry = json!({
        "request_index": 0,
        "backend": "engine",
        "kind": "temporal-satisfaction",
        "result": "inconclusive",
        "cause": {"type": "undecided-successor"},
        "instance": instance
    });
    assert!(result.is_valid(&entry), "{:?}", errors(&result, &entry));
    for refused in [
        json!({"type": "instance", "parameter": "c", "key": null}),
        json!({"type": "instance", "parameter": "c"}),
        json!({"type": "instance", "key": key}),
        json!({"type": "instance", "parameter": "c", "key": key, "population": "p"}),
    ] {
        let mut altered = entry.clone();
        altered["instance"] = refused.clone();
        assert!(!result.is_valid(&altered), "{refused}");
    }
    let mut proved = json!({
        "request_index": 0,
        "backend": "engine",
        "kind": "temporal-satisfaction",
        "result": "proved",
        "basis": {"type": "exhaustive"},
        "certification": "uncertified"
    });
    assert!(result.is_valid(&proved), "{:?}", errors(&result, &proved));
    proved["instance"] = instance;
    assert!(
        !result.is_valid(&proved),
        "a proved entry names no instance"
    );

    let evidence = definition("GraphEvidence");
    let binding = |parameter: &str| json!({"parameter": parameter, "key": key});
    let arm = |instance: Value| {
        json!({
            "type": "graph-evidence",
            "arm": "trap",
            "instance": instance,
            "stem": {"type": "model-path", "initial": "0", "steps": []}
        })
    };
    let listed = arm(json!([binding("v"), binding("w")]));
    assert!(
        evidence.is_valid(&listed),
        "{:?}",
        errors(&evidence, &listed)
    );
    for refused in [
        json!([binding("v")]),
        json!([binding("v"), {"parameter": "w", "key": null}]),
        json!([binding("v"), {"parameter": "w", "key": key, "population": "p"}]),
    ] {
        assert!(!evidence.is_valid(&arm(refused.clone())), "{refused}");
    }
}

/// FR-393-AC-8: an instance's `parameter` and `key` are null together or not
/// at all, and a state-graph result entry's key stays typed.
#[trace("TC-431", "FR-393-AC-8")]
#[test]
fn tc_431_graph_instance_parameter_and_key_are_null_together() {
    let evidence = definition("GraphEvidence");
    let result = definition("Result");
    let key = json!({"type": "integer", "value": "1"});
    let instance = |parameter: Value, key: Value| json!({"type": "instance", "parameter": parameter, "key": key});
    let arm = |instance: &Value| {
        json!({
            "type": "graph-evidence",
            "arm": "trap",
            "instance": instance,
            "stem": {"type": "model-path", "initial": "0", "steps": []}
        })
    };
    let entry = |instance: &Value| {
        json!({
            "request_index": 0,
            "backend": "engine",
            "kind": "temporal-satisfaction",
            "result": "inconclusive",
            "cause": {"type": "undecided-successor"},
            "instance": instance
        })
    };
    for admitted in [
        instance(Value::Null, Value::Null),
        instance(json!("c"), key.clone()),
    ] {
        let value = arm(&admitted);
        assert!(
            evidence.is_valid(&value),
            "{admitted}: {:?}",
            errors(&evidence, &value)
        );
    }
    for refused in [
        instance(json!("c"), Value::Null),
        instance(Value::Null, key),
    ] {
        assert!(!evidence.is_valid(&arm(&refused)), "{refused}");
        assert!(
            !result.is_valid(&entry(&refused)),
            "result entry: {refused}"
        );
    }
    let unbound = instance(Value::Null, Value::Null);
    assert!(
        !result.is_valid(&entry(&unbound)),
        "a result entry's key is never null"
    );
}

/// FR-331-AC-71, FR-393-AC-7: a proved witnessed entry carries its evidence as
/// a non-empty array of witness arms, and no other proof basis carries any.
#[trace("TC-431", "FR-331-AC-71")]
#[trace("TC-431", "FR-393-AC-7")]
#[test]
fn tc_431_proved_witnessed_evidence_is_an_array_of_witness_arms() {
    let result = definition("Result");
    let arm = |key: &str| {
        json!({
            "type": "graph-evidence",
            "arm": "witness",
            "instance": {"type": "instance", "parameter": "v", "key": {"type": "integer", "value": key}},
            "paths": [{"path": {"type": "model-path", "initial": "0", "steps": []}, "source": {"type": "explored"}}]
        })
    };
    let entry = |basis: Value, evidence: Value| {
        json!({
            "request_index": 0,
            "backend": "engine",
            "kind": "temporal-satisfaction",
            "result": "proved",
            "certification": "certified",
            "basis": basis,
            "evidence": evidence
        })
    };
    let witnessed = json!({"type": "witnessed", "sources": [{"type": "explored"}]});
    let two = entry(witnessed.clone(), json!([arm("1"), arm("2")]));
    assert!(result.is_valid(&two), "{:?}", errors(&result, &two));
    let single = entry(witnessed.clone(), arm("1"));
    assert!(result.is_valid(&single), "{:?}", errors(&result, &single));
    let altered = entry(witnessed.clone(), json!([]));
    assert!(!result.is_valid(&altered), "empty array");
    let mut trap = two.clone();
    trap["evidence"][1] = json!({
        "type": "graph-evidence", "arm": "trap",
        "instance": {"type": "instance", "parameter": "v", "key": {"type": "integer", "value": "2"}},
        "stem": {"type": "model-path", "initial": "0", "steps": []}
    });
    assert!(!result.is_valid(&trap), "an array holds witness arms only");
    let inductive = entry(json!({"type": "inductive", "depth": 1}), json!([arm("1")]));
    assert!(
        !result.is_valid(&inductive),
        "an inductive proof carries no evidence"
    );
}
