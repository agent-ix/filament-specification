// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Protocol declarations in the published conformance corpus.

use std::path::Path;

use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::trace;
use serde_json::Value;

#[path = "support/base64url.rs"]
mod base64url;

const CORPUS: &str = include_str!("../proposals/conformance-corpus-v1/fixtures/complete-v1.json");
const SCHEMA: &str = include_str!("../proposals/conformance-corpus-v1/schema.json");
const PACKAGE_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const GROUNDED: &[&str] = &[
    "V1-PROT-001",
    "V1-PROT-003",
    "V1-PROT-004",
    "V1-PROT-005",
    "V1-PROT-009",
    "V1-PROT-010",
    "V1-PROT-011",
    "V1-PROT-016",
];
const NATIVE: &[&str] = &["V1-PROT-002", "V1-PROT-026", "V1-PROT-031"];
/// Recording pairs whose adverse member is a refuted (violation) outcome, not a refused input.
const RECORDED: &[&str] = &["V1-PROT-008", "V1-PROT-015"];
/// Tool-only protocol capabilities with public adapters.
const TOOL: &[&str] = &["V1-PROT-027", "V1-PROT-028"];
/// Public `fsl analyze` pairs asserted by the corpus and runtime readers.
const ANALYZED: &[&str] = &[
    "V1-PROT-006",
    "V1-PROT-007",
    "V1-PROT-012",
    "V1-PROT-013",
    "V1-PROT-014",
    "V1-PROT-019",
    "V1-PROT-020",
    "V1-PROT-021",
    "V1-PROT-025",
    "V1-PROT-029",
    "V1-PROT-030",
];

#[test]
#[trace(
    "FR-336-AC-1",
    "FR-336-AC-18",
    "FR-836-AC-1",
    "FR-836-AC-2",
    "FR-836-AC-4",
    "FR-433-AC-2"
)]
fn supplied_protocol_trace_pair_preserves_property_settlement_and_stale_first_step() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let rows: Vec<_> = corpus["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["capability_id"] == "V1-PROT-025")
        .collect();
    assert_eq!(rows.len(), 2, "one positive and genuine stale-step adverse");
    assert_eq!(
        corpus["coverage"]["primary"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["capability_id"] == "V1-PROT-025")
            .count(),
        1
    );
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let mut traces = Vec::new();
    let mut requests = Vec::new();
    for class in ["positive", "refusal"] {
        let row = rows
            .iter()
            .find(|row| row["class"] == class)
            .expect("pair member");
        assert_eq!(row["id"], format!("V1-PROT-025-{class}"));
        assert_eq!(
            row["subject"],
            serde_json::json!({"consumer_type":"runtime","operation":"analyze"})
        );
        assert_eq!(
            row["expected"]["disposition"], "value",
            "whole printed outcome"
        );
        let files = row["input"]["files"].as_array().unwrap();
        assert_eq!(files.len(), 5);
        let listed: Vec<_> = files
            .iter()
            .map(|file| file["path"].as_str().unwrap())
            .collect();
        let request_path = files.iter().find(|file| file["kind"] == "input").unwrap()["path"]
            .as_str()
            .unwrap();
        let directory = Path::new(request_path).parent().unwrap();
        let read = |file: &str| {
            let path = directory.join(file);
            assert!(
                listed.contains(&path.to_str().unwrap()),
                "complete input closure: {}",
                path.display()
            );
            let bytes = std::fs::read(root.join(path)).unwrap();
            let value: Value = serde_json::from_slice(&bytes).expect("JSON input");
            assert_eq!(jcs_canonicalize(&value).unwrap(), bytes);
            value
        };
        let request = read(
            Path::new(request_path)
                .file_name()
                .unwrap()
                .to_str()
                .unwrap(),
        );
        let native = &request["request"];
        assert_eq!(request["format"], "native-analyze/1");
        let source = directory.join(native["program"]["source"]["file"].as_str().unwrap());
        assert!(listed.contains(&source.to_str().unwrap()));
        let source = std::fs::read_to_string(root.join(source)).unwrap();
        assert!(source.contains("requires temporal Holding;"));
        assert!(source.contains("eventually holds(k.v = k.v)"));
        assert!(source.contains("case yes when { got.ok } sequence Ship"));
        assert_eq!(
            native["models"],
            serde_json::json!([{"format":"semantic-ir/2.0.0","source":{"authority":"test","document":"Fill","file":"run-012-model.json","formal_revision":1,"identity":"fill-model"}}])
        );
        read(native["models"][0]["source"]["file"].as_str().unwrap());
        let documents: Vec<_> = native["documents"]
            .as_array()
            .unwrap()
            .iter()
            .map(|document| read(document["file"].as_str().unwrap()))
            .collect();
        let trace = documents
            .iter()
            .find(|document| document["format"] == "filament.protocol-trace/v1")
            .unwrap();
        assert_eq!(
            trace.as_object().unwrap().len(),
            3,
            "closed carrier, omitted initial_state"
        );
        assert_eq!(
            native["items"],
            serde_json::json!([{"claim":"Flow","kind":"finite-replay","trace":trace["identity"]}])
        );
        assert_eq!(native["source_observation"], documents[0]["identity"]);
        let outcome = &row["expected"]["value"];
        assert_eq!(outcome["format"], "filament-outcome/1");
        assert_eq!(outcome["operation"], "analyze");
        assert_eq!(outcome["items"].as_array().unwrap().len(), 1);
        assert!(outcome["diagnostics"].as_array().unwrap().is_empty());
        assert!(outcome["result"].is_null());
        let item = &outcome["items"][0];
        assert_eq!(item["claim_name"], "Flow");
        assert_eq!(item["request"]["kind"], "finite-replay");
        assert_eq!(item["request"]["trace"], trace["identity"]);
        assert_eq!(
            item["request"]["claim"]["node"]["package"],
            native["program"]["source"]["identity"]
        );
        if class == "positive" {
            assert_eq!(outcome["category"], "success");
            assert_eq!(outcome["aggregate"]["status"], "complete");
            assert_eq!(item["record"]["result"], "proved");
            assert_eq!(item["record"]["steps"], 3);
            assert_eq!(item["record"]["trace"], trace["identity"]);
            assert_eq!(
                item["record"]["basis"],
                serde_json::json!({"type":"bounded-complete","depth":3})
            );
            assert_eq!(
                item["disposition"],
                serde_json::json!({"stage":"evaluate","category":"success","basis":"closed-scope","temporal":{"kind":"holds"},"truth":true})
            );
        } else {
            assert_eq!(outcome["category"], "refusal");
            assert_eq!(item["record"]["result"], "declined");
            assert_eq!(
                item["record"]["cause"],
                serde_json::json!({"kind":"invalid-input","code":"invalid_runtime_input"})
            );
            assert_eq!(
                item["record"]["diagnostic"],
                serde_json::json!({"code":"invalid_runtime_input","cause":"invalid-value","detail":{"position":0}})
            );
            assert_eq!(
                item["disposition"],
                serde_json::json!({"stage":"admit","category":"refusal","basis":"unavailable","refusal":{"code":"invalid_runtime_input","cause":"invalid-value","fields":{"position":"0"}}})
            );
            assert!(item["record"].get("steps").is_none());
        }
        traces.push(trace.clone());
        requests.push(native.clone());
    }
    for member in [
        "program",
        "models",
        "subject",
        "items",
        "invocation",
        "source_observation",
    ] {
        assert_eq!(
            requests[0][member], requests[1][member],
            "pair preserves {member}"
        );
    }
    let prefix = traces[0]["prefix"].as_array().unwrap();
    assert_eq!(prefix.len(), 3);
    assert_eq!(prefix[0]["transition"]["step"], "send");
    assert_eq!(prefix[0]["transition"]["node"], "Main/Placed");
    assert_eq!(prefix[1]["transition"]["step"], "receive");
    assert_eq!(prefix[1]["transition"]["node"], "Main/Got");
    assert_eq!(
        prefix[1]["transition"]["message"],
        prefix[0]["transition"]["message"]
    );
    assert_eq!(
        prefix[1]["transition"]["record"],
        prefix[0]["send_record"]["payload"]
    );
    assert_eq!(prefix[1]["transition"]["delivery"], "0");
    assert_eq!(
        prefix[0]["send_record"]["payload"]["fields"][0]["value"],
        serde_json::json!({"type":"boolean","value":true})
    );
    assert_eq!(prefix[2]["transition"]["step"], "finish");
    assert_eq!(prefix[2]["recovery_summary"], "untriggered");
    for step in prefix {
        assert!(base64url::decode(step["post_state"]["key"].as_str().unwrap()).is_some());
    }
    assert_eq!(
        traces[1]["prefix"],
        serde_json::json!([prefix[1]]),
        "adverse retains the complete genuine receive wrapper"
    );
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_refinement_pair_preserves_cas_proof_and_lost_update_replay() {
    let corpus: Value = serde_json::from_str(CORPUS).unwrap();
    let vectors = corpus["vectors"].as_array().unwrap();
    let item = |id: &str| {
        &vectors.iter().find(|row| row["id"] == id).unwrap()["expected"]["value"]["items"][0]
    };
    let cas = item("V1-PROT-030-positive");
    assert_eq!(cas["claim_name"], "CasTwice");
    assert_eq!(cas["record"]["result"], "proved");
    assert_eq!(cas["record"]["basis"]["type"], "exhaustive");
    assert_eq!(cas["record"]["certification"], "uncertified");
    assert_eq!(cas["axes"]["settlement"], "closed-scope");
    let lost = item("V1-PROT-030-refusal");
    assert_eq!(lost["claim_name"], "CasTwice");
    assert_eq!(lost["record"]["result"], "refuted");
    assert_eq!(
        lost["counterexample"]["refinement_failure"],
        serde_json::json!({"kind":"NoAbstractMatch","position":"4"})
    );
    assert_eq!(
        lost["replay"]["status"],
        "reproduced-with-evaluated-witness"
    );
    assert_eq!(lost["replay"]["target"]["refinement"], "CasTwice");
}

#[test]
#[trace("FR-336-AC-1", "FR-336-AC-4")]
fn grounded_protocol_pairs_have_valid_inputs_and_located_refusals() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    assert_eq!(
        jcs_canonicalize(&corpus).expect("corpus canonicalizes"),
        CORPUS.as_bytes(),
        "published corpus bytes satisfy FR-336 canonical JSON admission"
    );
    let schema: Value = serde_json::from_str(SCHEMA).expect("corpus schema JSON");
    let package: Value = serde_json::from_str(PACKAGE_SCHEMA).expect("package schema JSON");
    let registry = jsonschema::Registry::new()
        .add("urn:filament:checked-package:v2", package)
        .expect("register checked package")
        .prepare()
        .expect("prepare registry");
    let validator = jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("compile corpus schema");
    assert!(
        validator.is_valid(&corpus),
        "published corpus conforms to its schema"
    );
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary rows");
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    for capability in GROUNDED {
        assert_eq!(
            primary
                .iter()
                .filter(|row| row["capability_id"] == *capability)
                .count(),
            1
        );
        let rows: Vec<_> = vectors
            .iter()
            .filter(|row| {
                row["capability_id"] == *capability
                    && row["applicability"]["consumer_types"]
                        .as_array()
                        .is_some_and(|types| types.iter().any(|kind| kind == "language"))
            })
            .collect();
        assert_eq!(rows.len(), 2, "{capability}: one positive and one refusal");
        for class in ["positive", "refusal"] {
            let row = rows
                .iter()
                .find(|row| row["class"] == class)
                .expect("class exists");
            for file in row["input"]["files"].as_array().expect("files") {
                let path = file["path"].as_str().expect("path");
                assert!(root.join(path).is_file(), "{capability}: {path}");
            }
            if class == "refusal" {
                let expected = &row["expected"];
                for member in ["code", "cause"] {
                    assert!(!expected[member].as_str().expect(member).is_empty());
                }
                let locus = &expected["details"]["locus"];
                assert_eq!(locus["kind"], "region");
                let source = row["input"]["files"][0]["path"]
                    .as_str()
                    .expect("source path");
                let bytes = std::fs::read(root.join(source)).expect("source bytes");
                let start = locus["start"].as_u64().expect("start");
                let end = locus["end"].as_u64().expect("end");
                assert!(start < end && end <= u64::try_from(bytes.len()).expect("source size"));
                assert_eq!(locus["source"]["identity"], source);
            }
        }
    }
    let mut listed: Vec<_> = primary
        .iter()
        .filter_map(|row| row["capability_id"].as_str())
        .filter(|id| id.starts_with("V1-PROT-"))
        .collect();
    listed.sort_unstable();
    assert_eq!(
        listed,
        {
            let mut all: Vec<_> = GROUNDED
                .iter()
                .chain(NATIVE)
                .chain(RECORDED)
                .chain(TOOL)
                .chain(ANALYZED)
                .copied()
                .collect();
            all.sort_unstable();
            all
        },
        "unresolved protocol capabilities are not claimed"
    );
}

#[test]
#[trace("FR-336-AC-1", "FR-336-AC-4")]
fn linked_assembly_is_a_tool_pair_on_the_existing_protocol_capability() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let primary = corpus["coverage"]["primary"]
        .as_array()
        .expect("primary rows")
        .iter()
        .find(|row| row["capability_id"] == "V1-PROT-003")
        .expect("existing primary row");
    assert_eq!(
        primary["applicability"]["consumer_types"],
        serde_json::json!(["language", "tool"])
    );
    for criterion in ["FR-050-AC-2", "FR-050-AC-4"] {
        assert!(
            corpus["coverage"]["criteria_rollups"]
                .as_array()
                .expect("criteria rollups")
                .iter()
                .any(|row| {
                    row["criterion_id"] == criterion
                        && row["capability_ids"]
                            .as_array()
                            .is_some_and(|ids| ids.iter().any(|id| id == "V1-PROT-003"))
                }),
            "{criterion} rolls up linked assembly coverage"
        );
    }
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    let rows: Vec<_> = vectors
        .iter()
        .filter(|row| {
            row["capability_id"] == "V1-PROT-003"
                && row["subject"]["consumer_type"] == "tool"
                && row["subject"]["operation"] == "linked-assembly"
        })
        .collect();
    assert_eq!(rows.len(), 2, "one linked assembly value and refusal");
    for (id, class, status) in [
        (
            "V1-PROT-003-linked-assembly-positive",
            "positive",
            "admitted",
        ),
        ("V1-PROT-003-linked-assembly-refusal", "refusal", "refused"),
    ] {
        let row = rows.iter().find(|row| row["id"] == id).expect(id);
        assert_eq!(row["class"], class);
        assert_eq!(row["expected"]["disposition"], "value");
        assert_eq!(row["expected"]["value"]["status"], status);
        for file in row["input"]["files"].as_array().expect("listed files") {
            let path = file["path"].as_str().expect("path");
            assert!(root.join(path).is_file(), "{id}: {path}");
        }
    }
}

#[test]
#[trace("FR-336-AC-1", "FR-336-AC-4")]
fn native_protocol_pairs_keep_the_complete_operation_result() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures");
    for capability in NATIVE.iter().chain(RECORDED) {
        let violation = RECORDED.contains(capability);
        for class in ["positive", "refusal"] {
            let rows: Vec<_> = vectors
                .iter()
                .filter(|row| row["capability_id"] == *capability && row["class"] == class)
                .collect();
            let [row] = rows.as_slice() else {
                panic!("{capability}: exactly one {class} row");
            };
            assert_eq!(row["subject"]["consumer_type"], "runtime");
            assert_eq!(row["subject"]["operation"], "analyze");
            assert_eq!(row["expected"]["disposition"], "value");
            let outcome = &row["expected"]["value"];
            assert_eq!(outcome["format"], "filament-outcome/1");
            assert_eq!(outcome["operation"], "analyze");
            if class == "refusal" && violation {
                assert_eq!(outcome["category"], "violation");
                assert_eq!(outcome["items"][0]["global"]["label"], "refuted");
                let ordering: Vec<_> = outcome["items"][0]["obligations"]
                    .as_array()
                    .expect("obligations")
                    .iter()
                    .filter(|entry| {
                        entry["obligation"]["kind"] == "causal-order"
                            && entry["verdict"] == "violated"
                    })
                    .collect();
                assert!(
                    !ordering.is_empty(),
                    "{capability}: a violated causal-order obligation"
                );
                assert!(ordering.iter().all(|entry| entry["cause"] == "misordered"));
            } else if class == "refusal" {
                assert_eq!(outcome["category"], "refusal");
                let diagnostic = if outcome["diagnostics"]
                    .as_array()
                    .expect("diagnostics")
                    .is_empty()
                {
                    &outcome["items"][0]["record"]["diagnostic"]
                } else {
                    &outcome["diagnostics"][0]
                };
                assert!(!diagnostic["code"].as_str().expect("code").is_empty());
                assert!(!diagnostic["cause"].as_str().expect("cause").is_empty());
            }
            for file in row["input"]["files"].as_array().expect("files") {
                let path = file["path"].as_str().expect("path");
                assert!(root.join(path).is_file(), "{capability}: {path}");
            }
        }
    }
}

#[test]
#[trace("FR-059-AC-6")]
fn recording_population_keeps_each_runtime_members_control_obligations() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let positive = vectors
        .iter()
        .find(|row| row["id"] == "V1-PROT-002-positive")
        .expect("population positive");
    let item = &positive["expected"]["value"]["items"][0];
    assert_eq!(item["global"]["label"], "proved");
    assert_eq!(item["global"]["complete"], true);
    assert_eq!(item["closure"]["state"], "closed");
    let controls: Vec<_> = item["obligations"]
        .as_array()
        .expect("obligations")
        .iter()
        .filter(|entry| entry["obligation"]["kind"] == "control")
        .collect();
    assert_eq!(controls.len(), 4);
    for (branch, offset) in [("left", 0), ("right", 1)] {
        for (identity, position) in [("x", offset), ("y", offset + 2)] {
            let control = controls
                .iter()
                .find(|entry| {
                    entry["obligation"]["node"] == format!("R::Main::Both::{branch}")
                        && entry["obligation"]["role_instance"]["identity"] == identity
                })
                .expect("exact member and branch control");
            assert_eq!(control["verdict"], "satisfied");
            assert_eq!(control["witness"], serde_json::json!([position]));
        }
    }
    let refused = vectors
        .iter()
        .find(|row| row["id"] == "V1-PROT-002-refusal")
        .expect("population refusal");
    let diagnostic = &refused["expected"]["value"]["items"][0]["record"]["diagnostic"];
    assert_eq!(diagnostic["code"], "invalid_runtime_input");
    assert_eq!(diagnostic["cause"], "invalid-value");
    assert!(
        diagnostic["detail"]["detail"]
            .as_str()
            .expect("detail")
            .contains("test:z outside the activated population")
    );
    assert!(diagnostic.get("locus").is_none());
}

#[test]
#[trace("FR-059-AC-3", "FR-059-AC-5")]
fn open_recording_preserves_pending_control_and_global_closure() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let row = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|row| row["id"] == "V1-PROT-026-open")
        .expect("open recording");
    assert_eq!(row["class"], "incomplete");
    assert_eq!(row["expected"]["disposition"], "value");
    let item = &row["expected"]["value"]["items"][0];
    assert_eq!(item["category"], "inconclusive");
    assert_eq!(item["global"]["label"], "inconclusive");
    assert_eq!(item["global"]["cause"], "open-history");
    assert_eq!(item["global"]["complete"], false);
    assert_eq!(item["closure"]["state"], "open");
    for kind in ["control", "channel-premise", "closure"] {
        let entries: Vec<_> = item["obligations"]
            .as_array()
            .expect("obligations")
            .iter()
            .filter(|entry| entry["obligation"]["kind"] == kind)
            .collect();
        assert_eq!(entries.len(), 1, "one {kind}");
        assert_eq!(entries[0]["verdict"], "pending");
    }
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let closed = vectors
        .iter()
        .find(|row| row["id"] == "V1-PROT-026-positive")
        .expect("closed recording");
    let closed = &closed["expected"]["value"]["items"][0];
    assert_eq!(closed["global"]["label"], "proved");
    assert_eq!(closed["closure"]["state"], "closed");
    assert_eq!(
        closed["closure"]["premises"]
            .as_array()
            .expect("premises")
            .len(),
        3
    );
    assert!(
        closed["obligations"]
            .as_array()
            .expect("obligations")
            .iter()
            .all(|entry| entry["verdict"] == "satisfied")
    );
    let refused = vectors
        .iter()
        .find(|row| row["id"] == "V1-PROT-026-refusal")
        .expect("role refusal");
    let diagnostic = &refused["expected"]["value"]["items"][0]["record"]["diagnostic"];
    assert_eq!(diagnostic["code"], "invalid_runtime_input");
    assert_eq!(diagnostic["cause"], "missing-name");
    assert_eq!(diagnostic["detail"]["position"], 0);
    assert!(
        diagnostic["detail"]["detail"]
            .as_str()
            .expect("detail")
            .contains("undeclared role `Courier`")
    );
    assert!(diagnostic.get("locus").is_none());
}

fn decoded_model_state(key: &str) -> Value {
    let bytes = base64url::decode(key).expect("model key uses canonical unpadded base64url");
    serde_json::from_slice(&bytes).expect("model key encodes a typed state")
}

#[test]
#[trace("FR-822-AC-2", "FR-822-AC-3", "FR-822-AC-5")]
fn recommendation_oracles_preserve_model_state_and_locate_observe_only_refusal() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let row = |suffix: &str| {
        vectors
            .iter()
            .find(|row| row["id"] == format!("V1-PROT-031-{suffix}"))
            .expect("recommendation row")
    };
    let item = &row("positive")["expected"]["value"]["items"][0];
    assert_eq!(item["replay"]["reproduced"], true);
    let prefix = item["counterexample"]["prefix"].as_array().expect("prefix");
    assert_eq!(prefix.len(), 2);
    assert_eq!(prefix[0]["transition"]["step"], "recommend");
    assert_eq!(prefix[1]["transition"]["step"], "attempt");
    let key = prefix[1]["post_state"]["key"].as_str().expect("state key");
    let noncanonical = format!(
        "{}1",
        key.strip_suffix('0').expect("fixture's final symbol")
    );
    assert!(
        base64url::decode(&noncanonical).is_none(),
        "nonzero trailing bits must refuse"
    );
    let advice = &prefix[0]["transition"]["recommendation"];
    assert_eq!(advice["type"], "protocol-recommendation");
    assert_eq!(advice["role"], "Auditor");
    assert_eq!(advice["node"], "Main/Advise");
    assert_eq!(advice["arguments"], serde_json::json!([]));
    for (position, value) in [(0, "0"), (1, "1")] {
        let state = decoded_model_state(
            prefix[position]["post_state"]["key"]
                .as_str()
                .expect("state key"),
        );
        assert_eq!(
            state["semantic"]["entries"][0]["value"]["entries"][0]["value"]["fields"][0]["value"]["value"],
            value
        );
    }
    let disabled = row("disabled");
    assert_eq!(disabled["class"], "just-outside");
    assert_eq!(disabled["expected"]["value"]["category"], "violation");
    assert_eq!(
        disabled["expected"]["value"]["items"][0]["counterexample"]["prefix"],
        serde_json::json!([])
    );
    let diagnostic = &row("refusal")["expected"]["value"]["diagnostics"][0];
    assert_eq!(diagnostic["code"], "ill_typed");
    assert_eq!(diagnostic["cause"], "operator-ineligible");
    let locus = &diagnostic["locus"];
    assert_eq!(locus["source"]["authority"], "example");
    assert_eq!(locus["source"]["identity"], "recommendation");
    let start = usize::try_from(locus["start"].as_u64().expect("start")).expect("start fits");
    let end = usize::try_from(locus["end"].as_u64().expect("end")).expect("end fits");
    let source =
        include_str!("../proposals/conformance-corpus-v1/fixtures/inputs/prot-031-refusal.native");
    assert_eq!(
        &source[start..end],
        "attempt Apply by Seller on M::Counter::inc contracts [SpaceAvailable, AppendOne]\n        as (applied: Boolean) { true };"
    );
}

#[test]
#[trace("FR-050-AC-4", "FR-465-AC-3", "FR-052-AC-3", "FR-053-AC-1")]
fn protocol_oracles_preserve_roles_channels_and_control_forms() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let vectors = corpus["vectors"].as_array().expect("vectors");
    let positive = |id: &str| {
        vectors
            .iter()
            .find(|row| row["id"] == id)
            .expect("positive row")
    };
    let package = &positive("V1-PROT-001-positive")["expected"]["value"];
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes");
    let roles: Vec<_> = nodes
        .iter()
        .filter(|node| node["node_tag"] == "protocol" && node["semantic_form"] == "role")
        .collect();
    assert_eq!(roles.len(), 2);
    assert_ne!(roles[0]["node_id"], roles[1]["node_id"]);
    for (capability, form) in [
        ("004", "channel"),
        ("005", "channel"),
        ("009", "choice"),
        ("010", "parallel"),
        ("011", "repeat"),
    ] {
        let id = format!("V1-PROT-{capability}-positive");
        let nodes = positive(&id)["expected"]["value"]["semantic_graph"]["nodes"]
            .as_array()
            .expect("nodes");
        assert!(
            nodes.iter().any(|node| node["node_tag"] == "protocol"
                && node["body"]["operation"]["member"]["operator"] == form),
            "{id}: {form}"
        );
    }
    let repeat_refusal = vectors
        .iter()
        .find(|row| row["id"] == "V1-PROT-011-refusal")
        .expect("zero progress refusal");
    assert_eq!(repeat_refusal["expected"]["code"], "unsupported_construct");
    assert_eq!(repeat_refusal["expected"]["cause"], "declaration-form");
}

#[test]
#[trace("FR-053-AC-5")]
fn direct_choice_input_read_refuses_at_the_read() {
    let corpus: Value = serde_json::from_str(CORPUS).expect("corpus JSON");
    let row = corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|row| row["id"] == "V1-PROT-016-refusal")
        .expect("direct input read");
    assert_eq!(row["expected"]["code"], "ill_typed");
    assert_eq!(row["expected"]["cause"], "operator-ineligible");
    let locus = &row["expected"]["details"]["locus"];
    let start = usize::try_from(locus["start"].as_u64().expect("start")).expect("start fits");
    let end = usize::try_from(locus["end"].as_u64().expect("end")).expect("end fits");
    let source =
        include_str!("../proposals/conformance-corpus-v1/fixtures/inputs/prot-016-refusal.native");
    assert_eq!(&source[start..end], "input.ready");
}
