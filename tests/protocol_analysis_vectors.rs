// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

use ix_trace_rs::trace;
use serde_json::{json, Value};

const VECTORS: &str = include_str!("../proposals/protocol-analysis/vectors.json");
const RESULT_SCHEMA: &str =
    include_str!("../proposals/protocol-analysis/native-run-result.schema.json");
const BACKEND_SCHEMA: &str = include_str!("../proposals/backend-provider-v1/schema.json");
const CHECKED_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");

fn parsed(source: &'static str) -> Value {
    serde_json::from_str(source).expect("published JSON is valid")
}

fn validator(schema: Value) -> jsonschema::Validator {
    let registry = jsonschema::Registry::new()
        .add("urn:filament:checked-package:v2", parsed(CHECKED_SCHEMA))
        .expect("checked-package schema registers")
        .add("urn:filament:backend-provider:v1", parsed(BACKEND_SCHEMA))
        .expect("backend-provider schema registers")
        .prepare()
        .expect("schema registry prepares");
    jsonschema::meta::validate(&schema).expect("protocol result schema is valid Draft 2020-12");
    jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("protocol result schema compiles")
}

fn vectors() -> Value {
    parsed(VECTORS)
}

#[trace("FR-351-AC-8", "FR-352-AC-14")]
#[test]
fn published_protocol_vectors_bind_witnesses_to_authored_assessed_roots() {
    let root_validator = validator(json!({
        "$ref": "urn:filament:backend-provider:v1#/$defs/ProtocolSeparatingWitness/properties/value_path/properties/root"
    }));
    let universe_validator = validator(json!({
        "$ref": "urn:filament:backend-provider:v1#/$defs/NodeId"
    }));
    let type_validator = validator(json!({
        "type": "array",
        "minItems": 1,
        "items": {"$ref": "urn:filament:backend-provider:v1#/$defs/OriginalDeclarationKey"}
    }));
    let vectors = vectors();
    for group in ["projection", "realizability"] {
        for case in vectors[group]
            .as_array()
            .expect("engine vector set is an array")
        {
            let root = &case["assessed_root"];
            assert!(
                root_validator.is_valid(root),
                "{}: invalid assessed_root",
                case["id"]
            );
            let universe: Value = serde_json::from_str(
                root["subject"]["universe"]
                    .as_str()
                    .expect("universe is text"),
            )
            .expect("universe is structural node-id text");
            assert!(
                universe_validator.is_valid(&universe),
                "{}: invalid universe node id",
                case["id"]
            );
            let object_type: Value =
                serde_json::from_str(root["subject"]["type"].as_str().expect("type is text"))
                    .expect("type is structural owner-chain text");
            assert!(
                type_validator.is_valid(&object_type),
                "{}: invalid type owner chain",
                case["id"]
            );
            if case["expected"]["analysis"]["settlement"]["result"] == "refuted" {
                assert_eq!(
                    case["expected"]["witness"]["value_path"]["root"], *root,
                    "{}: witness root differs from the authored request input",
                    case["id"]
                );
            }
        }
    }
}

#[trace("TC-255", "FR-352-AC-14")]
#[test]
fn published_protocol_analysis_vectors_cover_both_engines_and_validate() {
    let vectors = vectors();
    let validate = validator(parsed(RESULT_SCHEMA));
    assert_eq!(vectors["format"], "filament.protocol-analysis-vectors/v1");

    for (group, analysis_kind, key_kind) in [
        ("projection", "local-projection", "projection"),
        ("realizability", "realizability", "realizability"),
    ] {
        let cases = vectors[group]
            .as_array()
            .expect("engine vector set is an array");
        let mut outcomes = Vec::new();
        for case in cases {
            assert!(!case["id"].as_str().unwrap_or_default().is_empty());
            assert!(!case["protocol_source"]
                .as_str()
                .unwrap_or_default()
                .is_empty());
            assert!(!case["question"].as_str().unwrap_or_default().is_empty());
            let analyzer_case = &case["traceability"]["analyzer_case"];
            assert!(!analyzer_case["path"]
                .as_str()
                .unwrap_or_default()
                .is_empty());
            assert!(!analyzer_case["test"]
                .as_str()
                .unwrap_or_default()
                .is_empty());
            assert!(!analyzer_case["trace"]
                .as_str()
                .unwrap_or_default()
                .is_empty());
            assert!(analyzer_case["item_index"].is_u64());
            assert_eq!(
                analyzer_case["expected_outcome"],
                case["expected"]["analysis"]["settlement"]["result"]
            );
            let wire_case = &case["traceability"]["wire_case"];
            assert!(!wire_case["path"].as_str().unwrap_or_default().is_empty());
            assert!(!wire_case["test"].as_str().unwrap_or_default().is_empty());
            assert!(!wire_case["trace"].as_str().unwrap_or_default().is_empty());
            let expected = &case["expected"];
            assert!(
                validate.is_valid(expected),
                "{}: invalid expected result",
                case["id"]
            );
            assert_eq!(expected["analysis"]["kind"], analysis_kind);
            assert_eq!(expected["analysis"]["key"]["kind"], key_kind);
            outcomes.push(
                expected["analysis"]["settlement"]["result"]
                    .as_str()
                    .unwrap(),
            );
            if case["id"] == "projection-outside-bounded-static" {
                assert_eq!(case["ticket_key"], "G-111");
                assert_eq!(expected["analysis"]["key"]["profile"], "bounded-static");
                assert!(case["protocol_source"]
                    .as_str()
                    .unwrap()
                    .contains("on each"));
                assert_eq!(
                    expected["analysis"]["settlement"]["diagnostic"]["cause"],
                    "activation-on-each"
                );
            } else {
                assert!(case.get("ticket_key").is_none());
            }
        }
        for outcome in ["proved", "refuted", "inconclusive", "unsupported"] {
            assert!(outcomes.contains(&outcome), "{group} lacks {outcome}");
        }
    }
}

#[trace("TC-255", "FR-352-AC-15")]
#[test]
fn protocol_result_schema_rejects_missing_refutation_witness_and_unknown_kind() {
    let validate = validator(parsed(RESULT_SCHEMA));
    let vectors = vectors();
    let refuted = vectors["projection"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["expected"]["analysis"]["settlement"]["result"] == "refuted")
        .expect("refutation vector exists");

    let mut missing_witness = refuted["expected"].clone();
    missing_witness.as_object_mut().unwrap().remove("witness");
    assert!(!validate.is_valid(&missing_witness));

    let mut unknown_kind = refuted["expected"].clone();
    unknown_kind["analysis"]["settlement"]["result"] = json!("unknown");
    assert!(!validate.is_valid(&unknown_kind));
}
