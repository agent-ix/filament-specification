// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Producer structural checks. Strict intake and semantic matching are
//! exercised separately by IT-003-SC-03.

use std::fs::File;
use std::io::Read;
use std::path::{Component, Path};

use filament_specification::{published_file, published_files};
use ix_trace_rs::trace;
use serde_json::{Value, json};

const ROOT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/proposals/shared-reference-2-draft"
);
/// Caller limits on one qualification fixture, with published defaults
/// (IT-003): bytes read and JSON values (nodes) parsed. Nesting depth is not a
/// limit: the parser keeps its open containers on the heap.
#[derive(Clone, Copy, Debug)]
struct IntakeLimits {
    bytes: usize,
    nodes: usize,
}

impl IntakeLimits {
    const DEFAULT: Self = Self {
        bytes: 1024 * 1024,
        nodes: 65_536,
    };
}

#[derive(Debug, PartialEq, Eq)]
enum IntakeFailure {
    /// The named limit was reached at its configured value; `raise` names the
    /// `IntakeLimits` field a caller raises to admit the input.
    Incomplete {
        limit: &'static str,
        value: usize,
        raise: &'static str,
    },
    Invalid,
}

impl IntakeFailure {
    fn bytes(limits: IntakeLimits) -> Self {
        Self::Incomplete {
            limit: "bytes",
            value: limits.bytes,
            raise: "IntakeLimits::bytes",
        }
    }

    fn nodes(limits: IntakeLimits) -> Self {
        Self::Incomplete {
            limit: "nodes",
            value: limits.nodes,
            raise: "IntakeLimits::nodes",
        }
    }
}

fn intake(bytes: &[u8]) -> Result<Value, IntakeFailure> {
    intake_with(bytes, IntakeLimits::DEFAULT)
}

/// One open container while parsing: an array's items so far, or an object's
/// members so far and the key awaiting its value.
enum Open {
    Array(Vec<Value>),
    Object(serde_json::Map<String, Value>, Option<String>),
}

fn skip_whitespace(bytes: &[u8], at: &mut usize) {
    while bytes
        .get(*at)
        .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b'\n' | b'\r'))
    {
        *at += 1;
    }
}

/// The end of the JSON string token starting at `at` (its opening quote).
fn string_end(bytes: &[u8], at: usize) -> Result<usize, IntakeFailure> {
    let mut index = at + 1;
    while let Some(byte) = bytes.get(index) {
        match byte {
            b'"' => return Ok(index + 1),
            b'\\' => index += 2,
            _ => index += 1,
        }
    }
    Err(IntakeFailure::Invalid)
}

/// The end of the number or literal token starting at `at`.
fn scalar_end(bytes: &[u8], at: usize) -> usize {
    let mut index = at;
    while bytes
        .get(index)
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
    {
        index += 1;
    }
    index
}

/// RFC 8259 JSON intake bounded only by the caller's byte and node limits.
/// Strings, numbers and literals are decoded by `serde_json` one token at a
/// time, so a lone surrogate, `NaN` or trailing content is `Invalid`; a raw
/// duplicate key keeps its last value.
///
/// The parse never builds a value it then drops recursively: on refusal every
/// partly built value is released by [`dispose`]. A caller holding a deeply
/// nested result releases it with [`dispose`] too.
fn intake_with(bytes: &[u8], limits: IntakeLimits) -> Result<Value, IntakeFailure> {
    if bytes.len() > limits.bytes {
        return Err(IntakeFailure::bytes(limits));
    }
    let mut stack: Vec<Open> = Vec::new();
    let parsed = parse(bytes, limits, &mut stack);
    for open in stack {
        match open {
            Open::Array(items) => items.into_iter().for_each(dispose),
            Open::Object(fields, _) => fields.into_iter().for_each(|(_, value)| dispose(value)),
        }
    }
    parsed
}

/// Releases a value without recursion: children move onto a heap stack
/// before their container is dropped, so nesting depth never reaches the
/// call stack.
fn dispose(value: Value) {
    let mut pending = vec![value];
    while let Some(current) = pending.pop() {
        match current {
            Value::Array(items) => pending.extend(items),
            Value::Object(fields) => pending.extend(fields.into_iter().map(|(_, value)| value)),
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }
}

/// The parse proper; `stack` holds the open containers and is left for the
/// caller to release when the parse refuses.
fn parse(
    bytes: &[u8],
    limits: IntakeLimits,
    stack: &mut Vec<Open>,
) -> Result<Value, IntakeFailure> {
    let mut nodes = 0_usize;
    let mut at = 0;
    let root = loop {
        skip_whitespace(bytes, &mut at);
        if let Some(Open::Object(_, key @ None)) = stack.last_mut() {
            match bytes.get(at) {
                Some(b'}') => {}
                Some(b'"') => {
                    let end = string_end(bytes, at)?;
                    *key = Some(
                        serde_json::from_slice(&bytes[at..end])
                            .map_err(|_| IntakeFailure::Invalid)?,
                    );
                    at = end;
                    skip_whitespace(bytes, &mut at);
                    if bytes.get(at) != Some(&b':') {
                        return Err(IntakeFailure::Invalid);
                    }
                    at += 1;
                    continue;
                }
                _ => return Err(IntakeFailure::Invalid),
            }
        }
        let closes = matches!(
            (stack.last(), bytes.get(at)),
            (Some(Open::Array(_)), Some(b']')) | (Some(Open::Object(_, None)), Some(b'}'))
        );
        let value = if closes {
            at += 1;
            match stack.pop() {
                Some(Open::Array(items)) => Value::Array(items),
                Some(Open::Object(fields, _)) => Value::Object(fields),
                None => return Err(IntakeFailure::Invalid),
            }
        } else {
            nodes += 1;
            if nodes > limits.nodes {
                return Err(IntakeFailure::nodes(limits));
            }
            match bytes.get(at) {
                Some(b'[') => {
                    at += 1;
                    stack.push(Open::Array(Vec::new()));
                    skip_whitespace(bytes, &mut at);
                    continue;
                }
                Some(b'{') => {
                    at += 1;
                    stack.push(Open::Object(serde_json::Map::new(), None));
                    continue;
                }
                Some(b'"') => {
                    let end = string_end(bytes, at)?;
                    let value = serde_json::from_slice(&bytes[at..end])
                        .map_err(|_| IntakeFailure::Invalid)?;
                    at = end;
                    value
                }
                Some(_) => {
                    let end = scalar_end(bytes, at);
                    let value = serde_json::from_slice(&bytes[at..end])
                        .map_err(|_| IntakeFailure::Invalid)?;
                    at = end;
                    value
                }
                None => return Err(IntakeFailure::Invalid),
            }
        };
        skip_whitespace(bytes, &mut at);
        match stack.last_mut() {
            None => break value,
            Some(Open::Array(items)) => {
                items.push(value);
                if bytes.get(at) == Some(&b',') {
                    at += 1;
                    skip_whitespace(bytes, &mut at);
                    if bytes.get(at) == Some(&b']') {
                        return Err(IntakeFailure::Invalid);
                    }
                } else if bytes.get(at) != Some(&b']') {
                    return Err(IntakeFailure::Invalid);
                }
            }
            Some(Open::Object(fields, key)) => {
                let Some(name) = key.take() else {
                    dispose(value);
                    return Err(IntakeFailure::Invalid);
                };
                if let Some(replaced) = fields.insert(name, value) {
                    dispose(replaced);
                }
                if bytes.get(at) == Some(&b',') {
                    at += 1;
                    skip_whitespace(bytes, &mut at);
                    if bytes.get(at) != Some(&b'"') {
                        return Err(IntakeFailure::Invalid);
                    }
                } else if bytes.get(at) != Some(&b'}') {
                    return Err(IntakeFailure::Invalid);
                }
            }
        }
    };
    skip_whitespace(bytes, &mut at);
    if at == bytes.len() {
        Ok(root)
    } else {
        dispose(root);
        Err(IntakeFailure::Invalid)
    }
}

/// The authored bytes of a fixture under `ROOT`, read up to the default byte
/// limit; a larger file is the named `bytes` limit.
fn bytes(name: &str) -> Result<Vec<u8>, IntakeFailure> {
    assert!(
        Path::new(name)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    );
    let limits = IntakeLimits::DEFAULT;
    let file = File::open(Path::new(ROOT).join(name)).expect("required authored fixture");
    let mut bytes = Vec::new();
    file.take(u64::try_from(limits.bytes + 1).expect("bounded constant"))
        .read_to_end(&mut bytes)
        .expect("read fixture");
    if bytes.len() > limits.bytes {
        return Err(IntakeFailure::bytes(limits));
    }
    Ok(bytes)
}

fn load(name: &str) -> Value {
    intake(&bytes(name).expect("fixture within the byte limit"))
        .expect("valid bounded authored fixture")
}

fn fixture(name: &str) -> Value {
    load(&format!("fixtures/{name}"))
}

fn validator() -> jsonschema::Validator {
    let schema = intake(
        published_file("proposals/shared-reference-2-draft/schema.json")
            .expect("published shared-reference schema"),
    )
    .expect("schema within producer input limits");
    jsonschema::meta::validate(&schema).expect("valid Draft 2020-12 schema");
    jsonschema::validator_for(&schema).expect("valid local closed schema")
}

fn artifact_reference(kind: &str) -> Value {
    json!({
        "refVersion": "ix.artifact-ref/3-draft",
        "kind": kind,
        "authority": "ix.test",
        "identity": "sample",
        "wire": {"identity": "ix.test.wire", "version": "1"},
        "language": null,
        "semanticProfile": null,
        "requiredFeatures": [],
    })
}

fn envelope(kind: &str, value: Value) -> Value {
    json!({"wireVersion": "ix.shared-reference/2-draft", "kind": kind, "value": value})
}

#[test]
#[trace("FR-660-AC-10")]
fn publication_returns_the_current_schema_and_omits_the_retired_schema() {
    let path = "proposals/shared-reference-2-draft/schema.json";
    let authored = include_bytes!("../proposals/shared-reference-2-draft/schema.json").as_slice();
    assert_eq!(published_file(path), Some(authored));
    assert_eq!(
        published_files("proposals/shared-reference-2-draft/")
            .find(|(candidate, _)| *candidate == path),
        Some((path, authored)),
    );
    let decoded = intake(authored).expect("published schema is JSON");
    assert_eq!(decoded["$id"], "urn:ix:shared-reference:2-draft");

    let retired = "proposals/state-core/schemas/shared-reference-1-draft.schema.json";
    assert!(published_file(retired).is_none());
    assert!(!published_files("proposals/state-core/").any(|(path, _)| path == retired));
}

#[test]
fn artifact_schema_admits_constructed_examples_with_nonempty_roles() {
    let schema = validator();
    for role in [
        "trace",
        "fault-model",
        "review-procedure",
        "oracle",
        "observation",
        "review-disposition",
        "consumer-selected-role",
    ] {
        let value = envelope("artifact", artifact_reference(role));
        assert!(schema.is_valid(&value), "nonempty role {role:?}");
    }
    let empty_role = envelope("artifact", artifact_reference(""));
    assert!(!schema.is_valid(&empty_role));
}

#[test]
fn historical_shared_reference_shapes_and_selectors_refuse() {
    let schema = validator();
    let roles = fixture("roles.json");
    let old_roles = roles.as_array().expect("historical roles");
    assert_eq!(old_roles.len(), 6);
    for role in old_roles {
        let old = role.get("envelope").expect("historical artifact envelope");
        assert_eq!(old["wireVersion"], "ix.shared-reference/2-draft");
        assert_eq!(old["value"]["refVersion"], "ix.artifact-ref/3-draft");
        assert!(!schema.is_valid(old), "historical role envelope {old}");
    }
    let old_semantic = fixture("semantic.json");
    assert!(
        !schema.is_valid(&old_semantic),
        "historical semantic envelope"
    );

    let current = envelope("artifact", artifact_reference("source"));
    assert!(schema.is_valid(&current));
    for (member, value) in [
        ("revision", json!({"namespace": "ix.test", "value": "1"})),
        ("digest", json!(format!("sha256:{}", "0".repeat(64)))),
    ] {
        let mut old = current.clone();
        old["value"][member] = value;
        assert!(!schema.is_valid(&old), "retired member {member}");
    }
    let mut unsupported_ref = current.clone();
    unsupported_ref["value"]["refVersion"] = json!("ix.artifact-ref/2-draft");
    assert!(!schema.is_valid(&unsupported_ref));
    for kind in ["artifact", "semantic", "source-map", "migration"] {
        let old = json!({
            "wireVersion": "ix.shared-reference/1-draft",
            "kind": kind,
            "value": current["value"],
        });
        assert!(!schema.is_valid(&old), "retired draft-1 {kind}");
    }
}

#[test]
#[trace("FR-493-AC-1")]
fn artifact_reference_requires_all_eight_members_and_closed_nested_records() {
    let schema = validator();
    let mut artifact = artifact_reference("source");
    artifact["language"] = json!({"identity": "ix.native", "edition": "1"});
    artifact["semanticProfile"] = json!({"identity": "ix.test.profile", "version": "1"});
    artifact["requiredFeatures"] = json!(["a", "b"]);
    let current = envelope("artifact", artifact);
    assert!(schema.is_valid(&current));

    for field in [
        "refVersion",
        "kind",
        "authority",
        "identity",
        "wire",
        "language",
        "semanticProfile",
        "requiredFeatures",
    ] {
        let mut candidate = current.clone();
        candidate["value"]
            .as_object_mut()
            .expect("artifact object")
            .remove(field);
        assert!(!schema.is_valid(&candidate), "missing {field}");
    }
    let mut extra = current.clone();
    extra["value"]["unexpected"] = json!(true);
    assert!(!schema.is_valid(&extra), "open artifact record");
    let mut wrong_version = current.clone();
    wrong_version["value"]["refVersion"] = json!("ix.artifact-ref/2-draft");
    assert!(!schema.is_valid(&wrong_version), "wrong artifact version");

    for field in ["kind", "authority", "identity"] {
        for value in [json!(""), json!(1)] {
            let mut candidate = current.clone();
            candidate["value"][field] = value;
            assert!(!schema.is_valid(&candidate), "invalid scalar {field}");
        }
    }
    for (field, members) in [
        ("wire", ["identity", "version"]),
        ("language", ["identity", "edition"]),
        ("semanticProfile", ["identity", "version"]),
    ] {
        let mut candidate = current.clone();
        candidate["value"][field]["unexpected"] = json!(true);
        assert!(!schema.is_valid(&candidate), "open nested record {field}");
        for member in members {
            let mut missing = current.clone();
            missing["value"][field]
                .as_object_mut()
                .expect("nested record")
                .remove(member);
            assert!(!schema.is_valid(&missing), "missing {field}.{member}");

            for value in [json!(""), json!(1)] {
                let mut invalid = current.clone();
                invalid["value"][field][member] = value;
                assert!(
                    !schema.is_valid(&invalid),
                    "invalid scalar {field}.{member}"
                );
            }
        }
    }
    let duplicates = intake(br#"["a","\u0061"]"#).expect("valid JSON array");
    for features in [json!([""]), duplicates] {
        let mut candidate = current.clone();
        candidate["value"]["requiredFeatures"] = features;
        assert!(!schema.is_valid(&candidate), "invalid decoded feature set");
    }
}

#[test]
#[trace("FR-494-AC-1")]
fn semantic_schema_requires_exactly_four_members_and_checks_null_profile() {
    let schema = validator();
    let semantic = envelope(
        "semantic",
        json!({
            "artifact": artifact_reference("source"),
            "language": null,
            "semanticProfile": null,
            "requiredFeatures": [],
        }),
    );
    assert!(schema.is_valid(&semantic), "explicit null metadata");
    for field in [
        "artifact",
        "language",
        "semanticProfile",
        "requiredFeatures",
    ] {
        let mut candidate = semantic.clone();
        candidate["value"]
            .as_object_mut()
            .expect("semantic object")
            .remove(field);
        assert!(!schema.is_valid(&candidate), "missing {field}");
    }
    let mut extra = semantic.clone();
    extra["value"]["unexpected"] = json!(true);
    assert!(!schema.is_valid(&extra), "open semantic record");

    let mut invalid = semantic.clone();
    invalid["value"]["language"] = json!({"identity": "ix.native", "edition": "1"});
    assert!(!schema.is_valid(&invalid), "language with null profile");
    let mut invalid = semantic.clone();
    invalid["value"]["requiredFeatures"] = json!(["a"]);
    assert!(!schema.is_valid(&invalid), "features with null profile");

    let mut candidate = semantic;
    let profile = json!({"identity": "ix.test.profile", "version": "1"});
    candidate["value"]["artifact"]["semanticProfile"] = profile.clone();
    candidate["value"]["semanticProfile"] = profile;
    candidate["value"]["artifact"]["requiredFeatures"] = json!(["a", "b"]);
    candidate["value"]["requiredFeatures"] = json!(["a", "b"]);
    assert!(schema.is_valid(&candidate), "populated matching metadata");

    candidate["value"]["requiredFeatures"] = json!(["a"]);
    assert!(
        schema.is_valid(&candidate),
        "the strict reader, rather than the schema, checks projected feature membership"
    );
    candidate["value"]["requiredFeatures"] =
        intake(br#"["a","\u0061"]"#).expect("valid JSON array");
    assert!(!schema.is_valid(&candidate), "duplicate outer features");
}

#[test]
#[trace("IT-003-SC-01")]
fn qualification_fixture_size_node_and_json_syntax_controls() {
    for raw in [
        br#""\ud800""#.as_slice(),
        b"NaN",
        b"{} {}",
        b"[0,]",
        b"{\"a\":0,}",
        b"01",
        b"[0",
    ] {
        assert_eq!(intake(raw), Err(IntakeFailure::Invalid), "{raw:?}");
    }
    assert_eq!(
        intake(br#"{"a":[true,null,{"b":"c"}],"d":-1.5e3}"#),
        Ok(json!({"a": [true, null, {"b": "c"}], "d": -1.5e3}))
    );
    let defaults = IntakeLimits::DEFAULT;
    let mut exact = vec![b' '; defaults.bytes];
    exact[0] = b'0';
    assert_eq!(intake(&exact), Ok(json!(0)));
    exact.push(b' ');
    assert_eq!(
        intake(&exact),
        Err(IntakeFailure::Incomplete {
            limit: "bytes",
            value: defaults.bytes,
            raise: "IntakeLimits::bytes",
        })
    );
    let limits = IntakeLimits {
        nodes: 3,
        ..defaults
    };
    assert_eq!(intake_with(b"[0,0]", limits), Ok(json!([0, 0])));
    for over in [b"[0,0,0]".as_slice(), b"[[[0]]]"] {
        assert_eq!(
            intake_with(over, limits),
            Err(IntakeFailure::Incomplete {
                limit: "nodes",
                value: 3,
                raise: "IntakeLimits::nodes",
            })
        );
    }
}

/// Nesting is bounded only by the node limit: 1000 levels, far past any
/// fixed parser depth, are admitted under the defaults.
#[test]
#[trace("IT-003-SC-01")]
fn qualification_fixture_nesting_is_not_a_limit() {
    let depth = 1000;
    let raw = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
    let mut value = intake(raw.as_bytes()).expect("deep nesting is admitted");
    for _ in 0..depth {
        value = value
            .as_array_mut()
            .and_then(Vec::pop)
            .expect("each level holds one array");
    }
    assert_eq!(value, json!(0));
}

/// A 40,000-level array, inside the default limits, parses and is released
/// on the default test-thread stack, and so is a refused input that has
/// already built a 40,000-level value.
#[test]
#[trace("IT-003-SC-01")]
fn qualification_fixture_deep_values_are_released_without_recursion() {
    let depth = 40_000;
    let raw = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
    let value = intake(raw.as_bytes()).expect("deep nesting is admitted");
    let mut levels = 0;
    let mut current = &value;
    while let Some(inner) = current.as_array().and_then(|items| items.first()) {
        levels += 1;
        current = inner;
    }
    assert_eq!((levels, current), (depth, &json!(0)));
    dispose(value);

    let trailing = format!("[{raw} x");
    assert_eq!(intake(trailing.as_bytes()), Err(IntakeFailure::Invalid));
    let unclosed = format!("[{raw}");
    assert_eq!(intake(unclosed.as_bytes()), Err(IntakeFailure::Invalid));
}
