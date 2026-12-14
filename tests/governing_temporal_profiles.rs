// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const PROTOCOL: &str =
    include_str!("../proposals/checked-package-v2/fixtures/protocol-node-base.json");

fn control_body() -> Value {
    let package: Value = serde_json::from_str(PROTOCOL).unwrap();
    package["semantic_graph"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["semantic_form"] == "compensation")
        .unwrap()["body"]
        .clone()
}

fn definition_schema(definition: &str) -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    jsonschema::validator_for(&json!({
        "$schema": schema["$schema"],
        "$defs": schema["$defs"],
        "$ref": format!("#/$defs/{definition}")
    }))
    .unwrap()
}

#[test]
#[trace("FR-322-AC-668")]
fn governing_control_reference_is_a_required_closed_definition_ref() {
    let schema = definition_schema("ProtocolControlApplication");
    let original = control_body();
    assert!(schema.is_valid(&original));
    for profile in [
        Value::Null,
        json!("timestamped_event"),
        json!({}),
        json!({"authority":"agent-ix"}),
        json!({"identity":"profile"}),
        json!({"authority":"", "identity":"profile"}),
        json!({"authority":"agent-ix", "identity":7}),
        json!({"authority":"agent-ix", "identity":"profile", "clock":"extra"}),
    ] {
        let mut body = original.clone();
        body["temporal_profile"] = profile;
        assert!(!schema.is_valid(&body), "{body}");
    }
    let mut absent = original;
    absent.as_object_mut().unwrap().remove("temporal_profile");
    assert!(!schema.is_valid(&absent));
}

#[test]
#[trace("FR-322-AC-668", "FR-322-AC-359")]
fn governing_profile_is_a_body_member_and_never_a_temporal_row_member() {
    let schema = definition_schema("ProtocolControlApplication");
    let original = control_body();
    let profile = original["temporal_profile"].clone();
    let mut law_copy = original.clone();
    law_copy["operation"]["temporal_profile"] = profile.clone();
    assert!(!schema.is_valid(&law_copy));
    let mut argument_copy = original.clone();
    argument_copy["arguments"][0]["temporal_profile"] = profile.clone();
    assert!(!schema.is_valid(&argument_copy));
    let mut package: Value = serde_json::from_str(PROTOCOL).unwrap();
    let full = jsonschema::validator_for(&serde_json::from_str::<Value>(SCHEMA).unwrap()).unwrap();
    assert!(full.is_valid(&package));
    package["temporal_bindings"][0]["temporal_profile"] = profile;
    assert!(!full.is_valid(&package));
}

#[test]
#[trace(
    "FR-322-AC-668",
    "FR-322-AC-670",
    "FR-322-AC-671",
    "FR-322-AC-673",
    "FR-322-AC-674"
)]
fn authored_governing_control_packages_meet_the_published_schema_contract() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/checked-package-v2/fixtures/governing-control-profiles");
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(root.join("vectors.json")).unwrap()).unwrap();
    let schema =
        jsonschema::validator_for(&serde_json::from_str::<Value>(SCHEMA).unwrap()).unwrap();
    let cases = manifest["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 30);
    for case in cases {
        let wire: Value = serde_json::from_slice(
            &std::fs::read(root.join(case["package"].as_str().unwrap())).unwrap(),
        )
        .unwrap();
        assert_eq!(
            schema.is_valid(&wire),
            case["schema_admits"].as_bool().unwrap(),
            "{}",
            case["id"]
        );
    }
}

#[test]
#[trace("FR-322-AC-668")]
fn governing_profile_is_forbidden_in_generic_and_unrelated_protocol_bodies() {
    let body = control_body();
    assert!(
        !definition_schema("SemanticTerm").is_valid(&body),
        "a generic application has only its original five members"
    );
    let package: Value = serde_json::from_str(PROTOCOL).unwrap();
    let mut node = package["semantic_graph"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["semantic_form"] == "compensation")
        .unwrap()
        .clone();
    node["semantic_form"] = json!("role");
    assert!(
        !definition_schema("ProtocolNode").is_valid(&node),
        "an unrelated protocol form cannot carry the governing profile member"
    );
}
