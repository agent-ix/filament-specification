// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Authored recording comparison schema and candidate closure checks.
//! Native producer and original-recording admission remain separate evidence.

use ix_trace_rs::trace;
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("../proposals/conformance-corpus-v1/schema.json");

fn parsed(text: &str) -> Value {
    serde_json::from_str(text).expect("authored JSON is valid")
}

fn definition_validator(schema: &Value, name: &str) -> jsonschema::Validator {
    let wrapper = json!({
        "$schema": schema["$schema"],
        "$defs": schema["$defs"],
        "$ref": format!("#/$defs/{name}"),
    });
    let registry = jsonschema::Registry::new()
        .add(
            "urn:filament:checked-package:v2",
            parsed(include_str!("../proposals/checked-package-v2/schema.json")),
        )
        .expect("existing checked-package schema registers")
        .prepare()
        .expect("schema registry prepares");
    jsonschema::options()
        .with_registry(&registry)
        .build(&wrapper)
        .expect("recording comparison schema compiles")
}

/// These are schema admission checks on authored comparison values, not
/// evidence that a native recording producer or contextual reader ran.
#[test]
#[trace("FR-336-AC-21")]
fn recording_projection_preserves_required_empty_fields_and_closed_rows() {
    let validator = definition_validator(&parsed(SCHEMA), "RecordingProjection");
    let key =
        json!({"authority":"test/workflow", "kind":"workflow-instance", "identity":[0,255,128]});
    let value = json!({"items":[{
        "request_index":0, "claim_name":"Pay",
        "recording":{"authority":"test","identity":"recording"},
        "obligations":[
            {"obligation":{"kind":"channel-premise","node":"Order"},"verdict":"satisfied","basis":"observed","witness":[]},
            {"obligation":{"kind":"window","node":"Pay::Main::Paid","instance":key},"verdict":"violated","cause":"missing","basis":"observed","witness":[]},
            {"obligation":{"kind":"compensation","node":"Pay::Main::Paid","instance":key},"verdict":"satisfied","basis":"observed","witness":[0],"attempt_outcomes":[]}
        ],
        "instance_recovery":[{"instance":key,"outcome":"untriggered"}]
    }]});
    assert!(
        validator.is_valid(&value),
        "valid empty fields are retained"
    );
    for pointer in [
        "/items/0/obligations/0/witness",
        "/items/0/obligations/1/witness",
        "/items/0/obligations/2/attempt_outcomes",
        "/items/0/instance_recovery",
    ] {
        let mut changed = value.clone();
        let (parent, member) = pointer.rsplit_once('/').expect("member pointer");
        changed
            .pointer_mut(parent)
            .expect("parent")
            .as_object_mut()
            .expect("object")
            .remove(member);
        assert!(
            !validator.is_valid(&changed),
            "omitting {pointer} must refuse"
        );
    }
    for (pointer, replacement) in [
        ("/items/0/obligations/0/verdict", json!("unknown")),
        ("/items/0/obligations/1/cause", json!("Missing")),
        (
            "/items/0/obligations/2/obligation/kind",
            json!("compensate"),
        ),
        ("/items/0/obligations/2/obligation/instance", json!("w-1")),
        (
            "/items/0/instance_recovery/0/outcome",
            json!("activation-unknown"),
        ),
    ] {
        let mut changed = value.clone();
        *changed.pointer_mut(pointer).expect("member exists") = replacement;
        assert!(
            !validator.is_valid(&changed),
            "invalid {pointer} must refuse"
        );
    }
    for pointer in [
        "/items/0",
        "/items/0/obligations/0",
        "/items/0/obligations/2/obligation",
        "/items/0/instance_recovery/0",
    ] {
        let mut changed = value.clone();
        changed
            .pointer_mut(pointer)
            .expect("object")
            .as_object_mut()
            .expect("object")
            .insert("extra".to_owned(), json!(true));
        assert!(
            !validator.is_valid(&changed),
            "unknown member at {pointer} must refuse"
        );
    }
    let mut changed = value.clone();
    changed["items"][0]["obligations"][0]["attempt_outcomes"] = json!([]);
    assert!(
        !validator.is_valid(&changed),
        "channel rows cannot gain attempts"
    );
    changed = value;
    changed["items"][0]["obligations"][2]["attempt_outcomes"] =
        json!([{"observation":1,"outcome":"successful","extra":true}]);
    assert!(
        !validator.is_valid(&changed),
        "attempt child members are closed"
    );
}

#[test]
#[trace("FR-336-AC-21", "FR-287-AC-6")]
fn recording_projection_rejects_malformed_workflow_bytes() {
    let validator = definition_validator(&parsed(SCHEMA), "RecordingWorkflowInstance");
    let key =
        json!({"authority":"test/workflow","kind":"workflow-instance","identity":[0,255,128]});
    assert!(
        validator.is_valid(&key),
        "opaque non-UTF-8 bytes are admitted"
    );
    for bytes in [
        json!([]),
        json!("w-1"),
        json!([-1]),
        json!([256]),
        json!([1.5]),
        json!(["1"]),
    ] {
        let mut changed = key.clone();
        changed["identity"] = bytes;
        assert!(
            !validator.is_valid(&changed),
            "malformed identity: {changed}"
        );
    }
    for member in ["authority", "kind", "identity"] {
        let mut changed = key.clone();
        changed.as_object_mut().expect("key object").remove(member);
        assert!(!validator.is_valid(&changed), "missing {member}");
    }
    for (member, replacement) in [("authority", json!("")), ("kind", json!("role-instance"))] {
        let mut changed = key.clone();
        changed[member] = replacement;
        assert!(!validator.is_valid(&changed), "invalid {member}");
    }
}

#[test]
#[trace("FR-336-AC-21")]
fn recording_projection_limits_summary_omission_to_incomplete_input() {
    let validator = definition_validator(&parsed(SCHEMA), "RecordingProjection");
    let value = json!({"items":[{
        "request_index":0,"claim_name":"Pay","recording":{"authority":"test","identity":"recording"},
        "obligations":[],"record":{"result":"declined","cause":{"kind":"incomplete-input"}}
    }]});
    assert!(
        validator.is_valid(&value),
        "native owner still validates full disposition details"
    );
    let mut changed = value.clone();
    changed["items"][0]["record"]["cause"]["kind"] = json!("invalid-input");
    assert!(
        !validator.is_valid(&changed),
        "another cause gains no exception"
    );
    changed = value.clone();
    changed["items"][0]["instance_recovery"] = json!([]);
    assert!(
        !validator.is_valid(&changed),
        "incomplete input carries no summary member"
    );
    changed = value;
    changed["items"][0]["record"]["global"] = json!({"label":"proved"});
    assert!(
        !validator.is_valid(&changed),
        "incomplete input carries no global proof"
    );
    changed["items"][0]["record"] = json!({
        "result":"declined",
        "cause":{"kind":"invalid-input","code":"invalid_runtime_input"},
        "diagnostic":{"code":"invalid_runtime_input","cause":"invalid-value","detail":{}}
    });
    assert!(
        !validator.is_valid(&changed),
        "generic invalid-input cannot stand in for pending typed lifecycle provenance"
    );
}

fn draft_json(root: &std::path::Path, path: &str) -> Value {
    assert!(
        std::path::Path::new(path)
            .components()
            .all(|component| matches!(component, std::path::Component::Normal(_))),
        "candidate closure path must be relative and contained: {path}"
    );
    let bytes = std::fs::read(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn assert_source_closure(root: &std::path::Path, request: &str, files: &[Value]) {
    let request = draft_json(root, request);
    let members = &request["request"];
    assert_eq!(request["format"], "native-analyze/1");
    assert!(members.get("package").is_none(), "source route is explicit");
    let listed: Vec<_> = files
        .iter()
        .map(|file| file.as_str().expect("file path"))
        .collect();
    let mut referenced = vec![
        members["program"]["source"]["file"]
            .as_str()
            .expect("program"),
    ];
    for model in members["models"].as_array().expect("models") {
        referenced.push(model["source"]["file"].as_str().expect("model file"));
    }
    for document in members["documents"].as_array().expect("documents") {
        referenced.push(document["file"].as_str().expect("document file"));
    }
    for path in referenced {
        assert!(listed.contains(&path), "request reference {path} is listed");
        assert!(
            std::path::Path::new(path)
                .components()
                .all(|component| matches!(component, std::path::Component::Normal(_))),
            "request reference {path} is contained"
        );
        assert!(root.join(path).is_file(), "request reference {path} exists");
    }
}

/// Checks publication boundaries and file closure only. It does not compile
/// these sources or establish any asserted recovery/ordering verdict.
#[test]
#[trace("FR-336-AC-22")]
fn recording_draft_source_closures_keep_genuine_package_handoffs_pending() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/drafts/recording");
    let schema = parsed(SCHEMA);
    let projection = definition_validator(&schema, "RecordingProjection");
    let row = definition_validator(&schema, "RecordingSelectedObligation");
    for family in ["prot-017", "prot-019"] {
        let family_root = root.join(family);
        let manifest = draft_json(&family_root, "cases.json");
        assert_eq!(manifest["status"], "independently-authored-unexecuted");
        assert_eq!(
            manifest["package_handoff"],
            "pending-genuine-public-compiler-handoff"
        );
        for case in manifest["cases"].as_array().expect("family cases") {
            let files = case["source_inputs"]
                .as_array()
                .expect("listed source inputs");
            let request = files
                .iter()
                .filter_map(Value::as_str)
                .find(|path| path.ends_with("-analyze.json"))
                .expect("source request");
            assert_source_closure(&family_root, request, files);
            let expected = draft_json(
                &family_root,
                case["expected"].as_str().expect("oracle path"),
            );
            assert!(
                projection.is_valid(&expected),
                "{family}/{} comparison shape",
                case["name"]
            );
            let package = draft_json(
                &family_root,
                case["package_request_template"]
                    .as_str()
                    .expect("package template"),
            );
            assert!(package["request"].get("program").is_none());
            assert!(package["request"].get("clocks").is_none());
            assert!(
                !case["package_missing"]
                    .as_array()
                    .expect("pending handoff")
                    .is_empty()
            );
        }
    }
    let manifest = draft_json(&root, "compensation-candidates.json");
    assert_eq!(manifest["qualification"]["active_primary"], false);
    assert_eq!(manifest["qualification"]["active_rollups"], false);
    for case in manifest["cases"].as_array().expect("compensation cases") {
        assert_eq!(
            case["package_status"],
            "pending-genuine-public-compiler-handoff"
        );
        let files: Vec<_> = case["source_files"]
            .as_array()
            .expect("source files")
            .iter()
            .map(|file| file["path"].clone())
            .collect();
        assert_source_closure(
            &root,
            case["source_request"].as_str().expect("source request"),
            &files,
        );
        let oracle = draft_json(&root, case["oracle"].as_str().expect("oracle"));
        assert_eq!(oracle["status"], "independently-authored-unexecuted");
        assert_eq!(
            case["input_status"],
            "template-awaiting-genuine-lifecycle-prefix"
        );
        assert_eq!(oracle["input_status"], case["input_status"]);
        let recording = draft_json(&root, case["recording"].as_str().expect("recording path"));
        assert!(
            recording.get("lifecycle").is_none(),
            "no genuine native prefix has been produced"
        );
        assert!(
            recording["observations"]
                .as_array()
                .expect("observations")
                .iter()
                .all(|observation| observation.get("evidence").is_none()),
            "templates cannot invent observation checkpoints or keep the retired snapshot bridge"
        );
        assert!(oracle["pending_lifecycle"]["authored_links"].is_array());
        assert!(
            oracle["assertions"]
                .as_array()
                .expect("assertions")
                .iter()
                .all(|assertion| assertion["kind"] != "instance-recovery"),
            "summary expectations remain conditional on actual native lifecycle authority"
        );
        if case.get("oracle_status").is_some() {
            assert_eq!(case["oracle_status"], "unresolved-native-prefix");
            assert!(
                oracle["unresolved"].is_object(),
                "unresolved goals remain explicit"
            );
            assert!(oracle.get("expected_projection").is_none());
            assert!(
                oracle["assertions"]
                    .as_array()
                    .expect("assertions")
                    .iter()
                    .all(|assertion| assertion["kind"] != "instance-recovery"),
                "an unresolved native prefix cannot assert a summary"
            );
        }
        for assertion in oracle["assertions"].as_array().expect("assertions") {
            if let Some(rows) = assertion.get("rows") {
                for expected in rows.as_array().expect("selected rows") {
                    assert!(
                        row.is_valid(expected),
                        "{} row shape: {expected}",
                        case["name"]
                    );
                }
            }
        }
        let package = draft_json(
            &root,
            case["package_request"].as_str().expect("package request"),
        );
        assert!(package["request"].get("program").is_none());
        assert!(package["request"].get("clocks").is_none());
        assert!(
            !root
                .join(
                    case["required_handoff"]["directory"]
                        .as_str()
                        .expect("handoff directory")
                )
                .exists(),
            "unproduced handoffs must not contain invented identity/equality evidence"
        );
    }
}

/// FR-520 reuses this existing FR-331 member codec in native subject
/// selections. This checks that remaining carrier with its
/// published schema, not merely whether each containing file parses as JSON.
#[test]
#[trace("FR-331-AC-32")]
fn recording_draft_proof_bounds_use_the_existing_subject_array_codec() {
    let backend = parsed(include_str!("../proposals/backend-provider-v1/schema.json"));
    let bounds = definition_validator(
        &backend,
        "Temporal/properties/subject/properties/proof_bounds",
    );
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/drafts/recording");
    let manifest = draft_json(&root, "compensation-candidates.json");
    let mut requests = 0;
    for case in manifest["cases"].as_array().expect("compensation cases") {
        for route in ["source_request", "package_request"] {
            let request = draft_json(&root, case[route].as_str().expect("request path"));
            let subject = &request["request"]["subject"];
            let offered = subject.get("proof_bounds").expect("explicit bounds member");
            assert!(
                bounds.is_valid(offered),
                "{} {route}: {offered}",
                case["name"]
            );
            let mut wrong = subject.clone();
            wrong["proof_bounds"] = json!({});
            assert!(
                !bounds.is_valid(&wrong["proof_bounds"]),
                "the old object codec must refuse"
            );
            requests += 1;
        }
        let recording = draft_json(&root, case["recording"].as_str().expect("recording path"));
        for observation in recording["observations"].as_array().expect("observations") {
            assert!(
                observation.pointer("/evidence/population").is_none(),
                "the superseded recovery population bridge is retired"
            );
        }
    }
    assert_eq!(
        requests, 58,
        "both routes of all compensation drafts were checked"
    );
    assert!(
        bounds.is_valid(&json!([])),
        "empty native proof bounds are an array"
    );
    assert!(
        !bounds.is_valid(&json!([{}])),
        "array elements retain the existing ProofBound contract"
    );
}
