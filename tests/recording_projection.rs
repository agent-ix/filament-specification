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
#[trace("FR-336-AC-23")]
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
#[trace("FR-336-AC-23", "FR-287-AC-6")]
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
#[trace("FR-336-AC-23")]
fn recording_projection_retains_incomplete_input_and_rejects_unattributed_invalid_input() {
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
        "generic invalid-input cannot establish typed lifecycle provenance"
    );
}

fn draft_json(root: &std::path::Path, path: &str) -> Value {
    let shared = std::path::Path::new("../../../fixtures/inputs");
    let contained = std::path::Path::new(path)
        .strip_prefix(shared)
        .unwrap_or(std::path::Path::new(path));
    assert!(
        contained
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

/// This admits comparison data only. Exact document/diagnostic correlation and
/// genuine retained ownership remain the original shared reader's obligations.
#[test]
#[trace("FR-336-AC-23")]
fn recording_projection_accepts_only_the_closed_typed_evidence_refusal_shape() {
    let validator = definition_validator(&parsed(SCHEMA), "RecordingProjection");
    for cause in ["invalid-value", "missing-member", "unknown-member"] {
        let value = json!({"items":[{
            "request_index":0,"claim_name":"Pay",
            "recording":{"authority":"test","identity":"recording"},"obligations":[],
            "record":{"settled_by":"result","backend":"fsl-analyze","result":"declined",
                "cause":{"kind":"invalid-input","code":"invalid_runtime_input"},
                "diagnostic":{"code":"invalid_runtime_input","cause":cause,
                    "detail":{"pointer":"/observations/3/evidence/trigger"}}}
        }]});
        assert!(validator.is_valid(&value), "{cause}");
        for pointer in ["observations/3", "/observations/~2", "/observations/~"] {
            let mut changed = value.clone();
            changed["items"][0]["record"]["diagnostic"]["detail"]["pointer"] = json!(pointer);
            assert!(
                !validator.is_valid(&changed),
                "invalid RFC6901 pointer {pointer}"
            );
        }
        for (path, replacement) in [
            ("/items/0/record/cause/code", json!("invalid_result")),
            ("/items/0/record/diagnostic/code", json!("invalid_result")),
            ("/items/0/record/diagnostic/cause", json!("unexpected")),
            ("/items/0/record/settled_by", json!("disposition")),
            ("/items/0/record/diagnostic/detail", json!({})),
        ] {
            let mut changed = value.clone();
            *changed.pointer_mut(path).unwrap() = replacement;
            assert!(
                !validator.is_valid(&changed),
                "wrong original member {path}"
            );
        }
        for (member, extra) in [
            ("global", json!({"label":"proved"})),
            ("instance_recovery", json!([])),
        ] {
            let mut changed = value.clone();
            changed["items"][0][member] = extra;
            assert!(!validator.is_valid(&changed), "refusal grants no {member}");
        }
        let mut changed = value;
        changed["items"][0]["record"]["diagnostic"]["detail"]["guessed"] = json!(true);
        assert!(
            !validator.is_valid(&changed),
            "pointer detail remains closed"
        );
    }
}

/// Whole original outcomes are comparison data, admitted by the production
/// native reader before the Driver gets here. This is no replacement decoder.
#[test]
#[trace("FR-336-AC-23")]
fn recording_expected_value_distinguishes_original_outcomes_from_recording_projections() {
    let mut schema = parsed(SCHEMA);
    let branch = schema["$defs"]["Vector"]["allOf"]
        .as_array()
        .unwrap()
        .iter()
        .find(|branch| branch.to_string().contains("recording-analysis"))
        .expect("the recording-analysis expected-value branch")
        .clone();
    schema["$defs"]["RecordingExpectedBranch"] = branch;
    let validator = definition_validator(&schema, "RecordingExpectedBranch");
    for category in ["refusal", "incomplete"] {
        let original = json!({"format":"filament-outcome/1","operation":"analyze",
            "last_stage":"S6c","category":category,"items":[],"diagnostics":[],
            "artifacts":[],"result":null});
        let mut vector = json!({"subject":{"consumer_type":"tool","operation":"recording-analysis"},
            "expected":{"disposition":"value","value":original}});
        assert!(
            validator.is_valid(&vector),
            "unchanged {category} envelope remains comparison data"
        );
        vector["expected"]["value"]["items"] = json!([{
            "request_index":0,"claim_name":"Pay","recording":{"authority":"test","identity":"recording"},
            "obligations":[],"instance_recovery":[]
        }]);
        assert!(
            !validator.is_valid(&vector),
            "normal/projection hybrid gains no native row exception"
        );
        for member in ["recording", "obligations", "instance_recovery"] {
            let mut item = serde_json::Map::new();
            item.insert(member.to_owned(), json!([]));
            vector["expected"]["value"]["items"] = json!([item]);
            assert!(
                !validator.is_valid(&vector),
                "ordinary fallback cannot carry {member}"
            );
        }
        vector["expected"]["value"] = json!({"items":[]});
        assert!(
            validator.is_valid(&vector),
            "original projection arm remains available"
        );
        vector["expected"]["value"] =
            json!({"format":"filament-outcome/1","operation":"execute","items":[]});
        assert!(
            !validator.is_valid(&vector),
            "an unrelated envelope is not a recording-analysis result"
        );
    }
}

/// Static schema/input closure evidence only: the independently authored native
/// outcomes still need the actual Driver and original shared reader on the 88 core and two supplemental routes.
#[test]
#[trace("FR-336-AC-23", "FR-336-AC-22")]
fn prepared_recording_corpus_keeps_core_88_and_supplemental_routes_closed_and_unqualified() {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Component, Path};

    let draft = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/drafts/recording");
    let root = draft.join("prepared");
    let corpus = draft_json(&root, "corpus.json");
    let index = draft_json(&root, "index.json");
    let reconciliation = draft_json(&root, "reconciliation.json");
    let original = draft_json(&draft, "compensation-candidates.json");
    let schema = parsed(SCHEMA);
    let whole = definition_validator(&schema, "Vector");
    let mut full_schema = schema.clone();
    let mut corpus_root = schema.clone();
    corpus_root.as_object_mut().unwrap().remove("$id");
    corpus_root.as_object_mut().unwrap().remove("$defs");
    full_schema["$defs"]["PreparedCorpus"] = corpus_root;
    let full = definition_validator(&full_schema, "PreparedCorpus");
    assert!(
        full.is_valid(&corpus),
        "{}",
        full.iter_errors(&corpus)
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );
    let vectors = corpus["vectors"].as_array().unwrap();
    let by_id = vectors
        .iter()
        .map(|vector| (vector["id"].as_str().unwrap(), vector))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(vectors.len(), 88);
    assert_eq!(by_id.len(), 88, "route ids are unique");
    assert_eq!(corpus["results"], json!([]));
    assert_eq!(index["results"], json!([]));
    for rollup in ["criteria_rollups", "consumer_rollups"] {
        assert_eq!(corpus["coverage"][rollup], json!([]));
    }
    assert_eq!(index["status"], "HELD-SCRATCH-NOT-PUBLISHED-NOT-QUALIFIED");
    assert_eq!(index["required_vectors"], 88);
    assert_eq!(index["currently_materialized_vectors"], 88);
    assert_eq!(
        reconciliation["status"],
        "EXPLICIT-PROPOSED-NATIVE-ADVERSE-RECONCILIATION-PENDING-INDEPENDENT-REVIEW-NOT-ACCEPTED"
    );
    let inventory = index["inventory"].as_array().unwrap();
    assert_eq!(inventory.len(), 88);
    let pending = inventory
        .iter()
        .filter(|entry| {
            entry["metadata_acceptance"] == "PENDING-EXPLICIT-NATIVE-ADVERSE-RECONCILIATION"
        })
        .map(|entry| entry["id"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    let pending_cases = reconciliation["cases"]
        .as_array()
        .unwrap()
        .iter()
        .map(|case| case["id"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(pending.len(), 20);
    assert_eq!(pending_cases.len(), 11);
    for id in &pending {
        let case = id
            .strip_suffix("-source")
            .or_else(|| id.strip_suffix("-package"))
            .expect("an actual route suffix");
        assert!(
            pending_cases.contains(case),
            "{id} retains explicit reconciliation"
        );
    }
    let cases = index["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 44);
    let case_ids = cases
        .iter()
        .map(|case| case["case_id"].as_str().unwrap())
        .collect::<BTreeSet<_>>();
    assert_eq!(case_ids.len(), 44);
    let mut original_case_ids = BTreeSet::new();
    for family in ["prot-017", "prot-019"] {
        let manifest = draft_json(&draft.join(family), "cases.json");
        for case in manifest["cases"].as_array().unwrap() {
            assert!(original_case_ids.insert(format!(
                "{}-{}",
                manifest["capability"].as_str().unwrap(),
                case["name"].as_str().unwrap()
            )));
        }
    }
    let originals = original["cases"].as_array().unwrap();
    for case in originals {
        assert!(original_case_ids.insert(format!(
            "{}-{}",
            case["capability_id"].as_str().unwrap(),
            case["name"].as_str().unwrap()
        )));
    }
    assert_eq!(original_case_ids.len(), 44);
    assert_eq!(
        case_ids,
        original_case_ids
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        "all original case identities remain exact"
    );
    let original_route_ids = original_case_ids
        .iter()
        .flat_map(|id| [format!("{id}-source"), format!("{id}-package")])
        .collect::<BTreeSet<_>>();
    assert_eq!(
        by_id.keys().copied().collect::<BTreeSet<_>>(),
        original_route_ids
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>(),
        "all original route identities remain exact"
    );
    assert_eq!(originals.len(), 29);
    for authored in originals {
        let id = format!(
            "{}-{}",
            authored["capability_id"].as_str().unwrap(),
            authored["name"].as_str().unwrap()
        );
        let case = cases
            .iter()
            .find(|case| case["case_id"] == id)
            .expect("original compensation case retained");
        assert_eq!(case["classification"], authored["classification"], "{id}");
        assert_eq!(
            case["authored"]["original_classification"], authored["classification"],
            "{id}"
        );
        for route in ["source", "package"] {
            assert_eq!(
                by_id[format!("{id}-{route}").as_str()]["class"],
                authored["classification"],
                "{id}-{route}"
            );
        }
    }
    let mut counts = BTreeMap::<&str, usize>::new();
    for vector in vectors {
        assert!(
            whole.is_valid(vector),
            "{}: {}",
            vector["id"],
            whole
                .iter_errors(vector)
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
                .join("\n")
        );
        *counts
            .entry(vector["capability_id"].as_str().unwrap())
            .or_default() += 1;
    }
    assert_eq!(
        counts,
        BTreeMap::from([
            ("V1-PROT-017", 18),
            ("V1-PROT-019", 12),
            ("V1-PROT-020", 8),
            ("V1-PROT-021", 8),
            ("V1-PROT-022", 42)
        ])
    );
    let supplemental_root = draft.join("supplemental-019");
    let supplemental = draft_json(&supplemental_root, "corpus.json");
    let supplemental_index = draft_json(&supplemental_root, "index.json");
    assert!(
        full.is_valid(&supplemental),
        "{}",
        full.iter_errors(&supplemental)
            .map(|error| error.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );
    let supplemental_vectors = supplemental["vectors"].as_array().unwrap();
    let supplemental_by_id = supplemental_vectors
        .iter()
        .map(|vector| (vector["id"].as_str().unwrap(), vector))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(supplemental_vectors.len(), 2);
    assert_eq!(supplemental_by_id.len(), 2);
    assert_eq!(vectors.len() + supplemental_vectors.len(), 90);
    assert!(
        supplemental_by_id.keys().all(|id| !by_id.contains_key(id)),
        "supplemental routes cannot replace the immutable core"
    );
    assert_eq!(supplemental["results"], json!([]));
    for rollup in ["criteria_rollups", "consumer_rollups"] {
        assert_eq!(supplemental["coverage"][rollup], json!([]));
    }
    assert_eq!(supplemental_index["core"]["case_count"], 44);
    assert_eq!(supplemental_index["core"]["vector_count"], 88);
    assert_eq!(
        supplemental_index["core"]["corpus_sha256"],
        "f213cd4af9bb0f16607e43551de518cc3e7d03c76b183b487b226bf8034b315c"
    );
    assert_eq!(
        supplemental_index["status"],
        "HELD-NO-OUTPUT-QUALIFICATION-NO-ACTIVATION"
    );
    assert_eq!(supplemental_index["results"], json!([]));
    assert_eq!(supplemental_index["supplemental_case_count"], 1);
    assert_eq!(supplemental_index["supplemental_vector_count"], 2);
    assert_eq!(supplemental_index["composed_case_count"], 45);
    assert_eq!(supplemental_index["composed_vector_count"], 90);
    assert_eq!(supplemental_index["family_019_composed_vector_count"], 14);
    let supplemental_cases = supplemental_index["supplemental_cases"].as_array().unwrap();
    assert_eq!(supplemental_cases.len(), 1);
    assert_eq!(
        supplemental_cases[0]["case_id"],
        "V1-PROT-019-origin-authority-mismatch"
    );
    assert_eq!(supplemental_cases[0]["classification"], "refusal");
    assert_eq!(supplemental_cases[0]["capability_id"], "V1-PROT-019");
    assert_eq!(
        supplemental_cases[0]["criteria"],
        json!(["FR-737-AC-6", "FR-336-AC-18"])
    );
    for route in ["source", "package"] {
        let id = format!("V1-PROT-019-origin-authority-mismatch-{route}");
        let vector = supplemental_by_id[id.as_str()];
        assert!(whole.is_valid(vector), "{id}");
        assert_eq!(vector["capability_id"], "V1-PROT-019");
        assert_eq!(vector["class"], "refusal");
        let expected = &vector["expected"]["value"];
        assert_eq!(expected["format"], "filament-outcome/1");
        assert_eq!(expected["operation"], "analyze");
        assert_eq!(expected["category"], "refusal");
        let items = expected["items"].as_array().unwrap();
        assert_eq!(items.len(), 1);
        let item = &items[0];
        for field in [
            "recording",
            "obligations",
            "closure",
            "instance_recovery",
            "global",
        ] {
            assert!(
                item.get(field).is_none(),
                "{id}: pre-row refusal grants no {field}"
            );
        }
        assert_eq!(item["record"]["result"], "declined");
        assert_eq!(
            item["record"]["cause"],
            json!({"kind":"invalid-input", "code":"invalid_runtime_input"})
        );
        assert_eq!(
            item["record"]["diagnostic"]["code"],
            "invalid_runtime_input"
        );
        assert_eq!(item["record"]["diagnostic"]["cause"], "invalid-value");
        assert_eq!(
            item["record"]["diagnostic"]["detail"],
            json!({"pointer":"/execution_instance/authority"})
        );
        assert_eq!(
            item["request"]["recording"],
            json!({"authority":"test", "identity":"recording"})
        );
        assert!(
            item.get("diagnostics").is_none(),
            "normal pre-row owner does not manufacture retained-evidence diagnostics"
        );
    }
    assert_eq!(counts["V1-PROT-019"] + supplemental_vectors.len(), 14);
    for (root, cases, by_id) in [
        (&root, cases, &by_id),
        (&supplemental_root, supplemental_cases, &supplemental_by_id),
    ] {
        for case in cases {
            let case_id = case["case_id"].as_str().unwrap();
            if matches!(
                case_id,
                "V1-PROT-019-adverse"
                    | "V1-PROT-019-positive"
                    | "V1-PROT-021-retained-retry-labels"
                    | "V1-PROT-021-third-distinct-attempt"
            ) {
                assert!(
                    case["output_qualification"].as_str().unwrap().starts_with(
                        "QUALIFIED-COHORT-E-EXACT-CLI-STDOUT-SOURCE-PACKAGE-BYTE-IDENTICAL"
                    ),
                    "{case_id}: cohort-E captured pair"
                );
            } else if matches!(
                case_id,
                "V1-PROT-020-equal-replay" | "V1-PROT-020-definitions-one-over"
            ) {
                // Published as qualified cohort-C pairs in complete-v1.json (#1080); this draft
                // index keeps its pre-publication status and is not their record. The other two
                // PROT-020 draft cases are unpublished and stay UNEXECUTED below.
            } else {
                assert_eq!(case["output_qualification"], "UNEXECUTED", "{case_id}");
            }
            for route in ["source", "package"] {
                let id = format!("{case_id}-{route}");
                let vector = by_id[id.as_str()];
                let route_owner = &case["routes"][route];
                let request_path = route_owner["request"].as_str().unwrap();
                let route_directory = Path::new(request_path).parent().unwrap();
                let route_root = root.join(route_directory);
                let files = vector["input"]["files"].as_array().unwrap();
                let mut listed = BTreeSet::new();
                for file in files {
                    let path = file["path"].as_str().unwrap();
                    let shared_inputs = Path::new("../../../fixtures/inputs").join(case_id);
                    let contained = Path::new(path)
                        .strip_prefix(&shared_inputs)
                        .unwrap_or(Path::new(path));
                    assert!(
                        contained
                            .components()
                            .all(|part| matches!(part, Component::Normal(_))),
                        "{id}: contained published file {path}"
                    );
                    assert!(
                        root.join(path).is_file(),
                        "{id}: published file exists {path}"
                    );
                    let relative = Path::new(path)
                        .strip_prefix(route_directory)
                        .expect("files belong to the actual route");
                    assert!(
                        listed.insert(relative.to_str().unwrap().to_owned()),
                        "{id}: no duplicate listed input"
                    );
                }
                assert!(listed.contains("analyze.json"));
                assert!(listed.contains("recording.json"));
                assert_eq!(
                    draft_json(&root, route_owner["independent_oracle"].as_str().unwrap()),
                    vector["expected"],
                    "{id}: authored oracle is unchanged"
                );
                let request = draft_json(&root, request_path);
                let members = &request["request"];
                if route == "source" {
                    let relative = listed.iter().map(|path| json!(path)).collect::<Vec<_>>();
                    assert_source_closure(&route_root, "analyze.json", &relative);
                } else {
                    assert_eq!(route_owner["source_deleted"], true);
                    assert!(members.get("program").is_none(), "{id}: no source fallback");
                    assert!(!route_root.join("program.fsl").exists());
                    assert!(!route_root.join("handoff/sources").exists());
                    assert!(files.iter().all(|file| file["kind"] != "source"));
                    let handoff = members["package"]["directory"].as_str().unwrap();
                    for member in [
                        "checked-package.json",
                        "identities.json",
                        "equality.json",
                        "dependencies.json",
                        "selection.json",
                        "inventory.json",
                    ] {
                        assert!(
                            listed.contains(&format!("{handoff}/{member}")),
                            "{id}: original handoff {member} is published"
                        );
                    }
                    for model in members["models"].as_array().unwrap() {
                        assert!(listed.contains(model["source"]["file"].as_str().unwrap()));
                    }
                    for document in members["documents"].as_array().unwrap() {
                        assert!(listed.contains(document["file"].as_str().unwrap()));
                    }
                }
            }
        }
    }
    let active = parsed(include_str!(
        "../proposals/conformance-corpus-v1/fixtures/complete-v1.json"
    ));
    let published = [
        "V1-PROT-019-adverse",
        "V1-PROT-019-positive",
        "V1-PROT-021-retained-retry-labels",
        "V1-PROT-021-third-distinct-attempt",
        "V1-PROT-020-equal-replay",
        "V1-PROT-020-definitions-one-over",
    ]
    .iter()
    .flat_map(|case| [format!("{case}-source"), format!("{case}-package")])
    .collect::<BTreeSet<_>>();
    for capability in counts.keys() {
        for vector in active["vectors"].as_array().unwrap() {
            if vector["capability_id"] == *capability {
                assert!(
                    published.contains(vector["id"].as_str().unwrap()),
                    "{capability}: only the published captured pairs are active"
                );
            }
        }
        if published.iter().any(|id| id.starts_with(capability)) {
            continue;
        }
        for collection in ["primary", "criteria_rollups", "consumer_rollups"] {
            assert!(
                !active["coverage"][collection]
                    .to_string()
                    .contains(capability),
                "{capability} remains outside active {collection}"
            );
        }
    }
}
