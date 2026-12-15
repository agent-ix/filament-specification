// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Runtime corpus inputs and independently specified model observations.

use std::path::PathBuf;

use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::trace;
use serde_json::{Value, json};

#[path = "support/runtime_packets.rs"]
mod runtime_packets;

const CORPUS: &str = include_str!("../proposals/conformance-corpus-v1/fixtures/complete-v1.json");
const SCHEMA: &str = include_str!("../proposals/conformance-corpus-v1/schema.json");
const PACKAGE_SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const CAPABILITIES: &[&str] = &[
    "V1-RUN-001",
    "V1-RUN-002",
    "V1-RUN-003",
    "V1-RUN-005",
    "V1-RUN-006",
    "V1-RUN-007",
    "V1-RUN-008",
    "V1-RUN-009",
    "V1-RUN-010",
    "V1-RUN-011",
    "V1-RUN-012",
    "V1-RUN-013",
    "V1-RUN-014",
    "V1-RUN-015",
    "V1-RUN-016",
    "V1-RUN-017",
    "V1-RUN-018",
    "V1-RUN-019",
];
/// Positives whose expected value is the operation's public native record, not a `filament-outcome/1` envelope.
const SPECIALIZED: &[&str] = &["V1-RUN-014", "V1-RUN-017", "V1-RUN-019"];

fn corpus() -> Value {
    serde_json::from_str(CORPUS).expect("published corpus JSON")
}

fn vector<'a>(corpus: &'a Value, id: &str) -> &'a Value {
    corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .find(|row| row["id"] == id)
        .unwrap_or_else(|| panic!("missing vector {id}"))
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("proposals/conformance-corpus-v1/fixtures")
}

fn input(name: &str) -> Value {
    let bytes = std::fs::read(root().join("inputs").join(name)).expect("input bytes");
    serde_json::from_slice(&bytes).expect("input JSON")
}

#[test]
#[trace("FR-336-AC-1", "FR-059-AC-7")]
fn captured_recordings_preserve_observed_obligations_and_located_refusal() {
    let corpus = corpus();
    let record = &vector(&corpus, "V1-RUN-003-positive")["expected"]["value"]["items"][0]["record"];
    let causal: Vec<_> = record["obligations"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|obligation| obligation["obligation"]["kind"] == "causal-order")
        .collect();
    assert_eq!(
        causal.len(),
        4,
        "communication and compiled-message obligations stay separate"
    );
    for (witness, endpoint) in [
        (json!([1, 0]), "Flow::Main::Placed -> Flow::Main::GotOne"),
        (json!([2, 0]), "Flow::Main::Placed -> Flow::Main::GotTwo"),
    ] {
        let pair: Vec<_> = causal
            .iter()
            .filter(|obligation| obligation["witness"] == witness)
            .collect();
        assert_eq!(pair.len(), 2);
        assert_eq!(
            pair[0], pair[1],
            "both distinct subjects retain the same complete public projection"
        );
        assert_eq!(pair[0]["obligation"]["node"], endpoint);
    }
    assert!(causal.iter().all(
        |obligation| obligation["basis"] == "observed" && obligation["verdict"] == "satisfied"
    ));
    let refusal = &vector(&corpus, "V1-RUN-003-refusal")["expected"]["value"]["items"][0]["record"];
    assert_eq!(refusal["result"], "declined");
    assert_eq!(refusal["diagnostic"]["code"], "invalid_runtime_input");
    assert_eq!(refusal["diagnostic"]["cause"], "invalid-value");
    assert_eq!(
        refusal["diagnostic"]["detail"]["pointer"],
        "/observations/1/keys/message"
    );
    assert!(refusal["obligations"].as_array().unwrap().iter().any(
        |obligation| obligation["verdict"] == "violated"
            && obligation["cause"] == "wrongly-correlated"
            && obligation["witness"] == json!([1, 0])
    ));
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_protocol_identity_cases_keep_all_three_vectors_and_complete_effect_keys() {
    let corpus = corpus();
    let rows: Vec<_> = corpus["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|row| row["capability_id"] == "V1-PROT-006")
        .collect();
    assert_eq!(rows.len(), 3);
    for id in [
        "V1-PROT-006-positive",
        "V1-PROT-006-positive-attempt-replay",
        "V1-PROT-006-refusal",
    ] {
        assert!(
            rows.iter().any(|row| row["id"] == id),
            "required identity case {id}"
        );
    }
    let flow = vector(&corpus, "V1-PROT-006-positive");
    let replay = vector(&corpus, "V1-RUN-003-positive");
    assert_eq!(flow["input"], replay["input"]);
    assert_eq!(flow["expected"], replay["expected"]);
    let recording = input("prot-006/attempt-replay/recording.json");
    let observations = recording["observations"].as_array().unwrap();
    assert_eq!(
        observations[0], observations[1],
        "equal effect identity retains all original facts"
    );
    assert_eq!(observations[0]["kind"], "effect");
    assert_eq!(
        observations[0]["keys"],
        json!({"attempt":"charge-1","business_effect":"effect-1","registration":"registration-1"})
    );
    assert_eq!(observations[2]["kind"], "attempt");
    assert_eq!(observations[2]["keys"]["attempt"], "charge-1");
    assert_eq!(observations[2]["outcome"], "successful");
    assert_eq!(observations[0]["instance"], observations[2]["instance"]);
    let pay =
        &vector(&corpus, "V1-PROT-006-positive-attempt-replay")["expected"]["value"]["items"][0];
    assert_eq!(pay["claim_name"], "Pay");
    assert_eq!(pay["record"]["result"], "proved");
    let contradiction = &vector(&corpus, "V1-PROT-006-refusal")["expected"]["value"]["items"][0];
    assert_eq!(contradiction["claim_name"], "Pay");
    assert_eq!(contradiction["record"]["result"], "declined");
    let diagnostic = &contradiction["record"]["diagnostic"];
    assert_eq!(diagnostic["code"], "invalid_runtime_input");
    assert_eq!(diagnostic["cause"], "invalid-value");
    assert_eq!(diagnostic["detail"]["pointer"], "/observations/1/record");
}

#[test]
#[trace("FR-336-AC-1")]
fn captured_finite_clause_pair_preserves_the_adverse_bound_and_prefix() {
    let corpus = corpus();
    let positive = &vector(&corpus, "V1-RUN-002-positive")["expected"]["value"]["items"][0];
    assert_eq!(positive["result"], "tested");
    assert_eq!(positive["axes"]["truth"], "true");
    let negative = &vector(&corpus, "V1-RUN-002-refusal")["expected"]["value"];
    assert_eq!(
        negative["category"], "violation",
        "this is an evaluated false clause, not malformed input"
    );
    let counterexample = &negative["items"][0]["counterexample"];
    assert_eq!(negative["items"][0]["result"], "refuted");
    assert_eq!(negative["items"][0]["axes"]["truth"], "false");
    assert_eq!(counterexample["interval"], json!({"lower":"0","upper":"1"}));
    assert_eq!(counterexample["prefix"].as_array().unwrap().len(), 3);
    assert_eq!(counterexample["trace_position"], 0);
}

#[test]
#[trace("FR-336-AC-1", "FR-336-AC-4", "FR-336-AC-18")]
fn runtime_vectors_are_canonical_complete_operation_inputs() {
    let corpus = corpus();
    assert_eq!(
        jcs_canonicalize(&corpus).expect("canonical corpus"),
        CORPUS.as_bytes()
    );
    let package: Value = serde_json::from_str(PACKAGE_SCHEMA).expect("package schema");
    let registry = jsonschema::Registry::new()
        .add("urn:filament:checked-package:v2", package)
        .expect("register package schema")
        .prepare()
        .expect("prepare registry");
    let schema: Value = serde_json::from_str(SCHEMA).expect("corpus schema");
    let validator = jsonschema::options()
        .with_registry(&registry)
        .build(&schema)
        .expect("build corpus schema");
    let errors: Vec<_> = validator
        .iter_errors(&corpus)
        .map(|error| error.to_string())
        .collect();
    assert!(errors.is_empty(), "corpus schema: {errors:?}");
    let runtime = corpus["coverage"]["consumer_rollups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["consumer_type"] == "runtime")
        .expect("runtime rollup")["capability_ids"]
        .as_array()
        .unwrap();
    for capability in CAPABILITIES {
        assert_eq!(runtime.iter().filter(|id| *id == *capability).count(), 1);
        let primary: Vec<_> = corpus["coverage"]["primary"]
            .as_array()
            .expect("primary")
            .iter()
            .filter(|row| row["capability_id"] == *capability)
            .collect();
        assert_eq!(primary.len(), 1, "one runtime primary for {capability}");
        assert_eq!(
            primary[0]["applicability"]["consumer_types"],
            json!(["runtime"])
        );
        for class in ["positive", "refusal"] {
            let row = vector(&corpus, &format!("{capability}-{class}"));
            assert_eq!(row["capability_id"], *capability);
            assert_eq!(row["class"], class);
            assert_eq!(row["subject"]["consumer_type"], "runtime");
            assert_eq!(row["expected"]["disposition"], "value");
            if *capability == "V1-RUN-011" {
                assert_eq!(
                    primary[0]["applicability"]["semantic_profiles"],
                    json!(["filament.temporal.timed/v1"])
                );
                assert_eq!(row["expected"]["value"]["format"], "filament.monitor-run/1");
                continue;
            }
            if matches!(*capability, "V1-RUN-006" | "V1-RUN-007") {
                // Typed packet provisions and owner values are checked below.
                assert_eq!(row["subject"]["operation"], "run");
                continue;
            }
            if class == "positive" && SPECIALIZED.contains(capability) {
                assert!(row["expected"]["value"].is_object());
                continue;
            }
            assert_eq!(row["expected"]["value"]["format"], "filament-outcome/1");
            if row["expected"]["value"]["operation"] == "execute" && class == "positive" {
                assert_eq!(row["expected"]["value"]["result"]["kind"], "completed");
                assert!(row["expected"]["value"]["result"]["value"].is_object());
            } else {
                assert!(row["expected"]["value"]["result"].is_null());
            }
        }
    }
    for row in corpus["vectors"]
        .as_array()
        .expect("vectors")
        .iter()
        .filter(|row| {
            row["capability_id"].as_str().is_some_and(|id| {
                id.starts_with("V1-RUN-")
                    || matches!(id, "V1-PROT-006" | "V1-PROT-030" | "V1-TEMP-023")
            })
        })
    {
        let listed: Vec<_> = row["input"]["files"]
            .as_array()
            .expect("files")
            .iter()
            .map(|file| file["path"].as_str().expect("file path"))
            .collect();
        for path in &listed {
            let bytes =
                std::fs::read(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
            if path.ends_with(".json") && path.starts_with("inputs/run-") {
                let value: Value = serde_json::from_slice(&bytes).expect("JSON input");
                assert_eq!(
                    jcs_canonicalize(&value).expect("canonical input"),
                    bytes,
                    "{path}"
                );
            } else if path.ends_with(".jsonl") && row["capability_id"] == "V1-RUN-011" {
                let mut canonical = Vec::new();
                for line in std::str::from_utf8(&bytes).unwrap().lines() {
                    let record: Value = serde_json::from_str(line).expect("monitor record");
                    canonical.extend(jcs_canonicalize(&record).unwrap());
                    canonical.push(b'\n');
                }
                assert_eq!(canonical, bytes, "{path}");
            }
        }
        let request_file = row["input"]["files"]
            .as_array()
            .expect("files")
            .iter()
            .find(|file| file["kind"] == "input")
            .expect("native request");
        let request: Value = serde_json::from_slice(
            &std::fs::read(root().join(request_file["path"].as_str().expect("request path")))
                .expect("request bytes"),
        )
        .expect("native JSON");
        if matches!(
            row["capability_id"].as_str(),
            Some("V1-RUN-006" | "V1-RUN-007")
        ) {
            runtime_packets::check_provisions(
                row,
                &request,
                request_file["path"].as_str().unwrap(),
            );
            continue;
        }
        let native = &request["request"];
        let request_directory = std::path::Path::new(request_file["path"].as_str().unwrap())
            .parent()
            .expect("request directory");
        assert!(
            listed.contains(
                &request_directory
                    .join(
                        native["program"]["source"]["file"]
                            .as_str()
                            .expect("source file")
                    )
                    .to_str()
                    .expect("source path")
            )
        );
        for model in native["models"].as_array().expect("models") {
            assert!(
                listed.contains(
                    &request_directory
                        .join(model["source"]["file"].as_str().expect("model file"))
                        .to_str()
                        .expect("model path")
                )
            );
        }
        if matches!(
            row["capability_id"].as_str(),
            Some(
                "V1-PROT-006"
                    | "V1-PROT-030"
                    | "V1-RUN-002"
                    | "V1-RUN-003"
                    | "V1-RUN-016"
                    | "V1-TEMP-023"
            )
        ) {
            let documents = native["documents"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|document| document["file"].as_str().expect("document file"));
            let observations = native["clause"]["observations"]
                .as_object()
                .into_iter()
                .flat_map(|observations| observations.values())
                .map(|file| file.as_str().expect("observation file"));
            for file in documents.chain(observations) {
                let relative = request_directory.join(file);
                assert!(
                    listed.contains(&relative.to_str().expect("relative file path")),
                    "{} requires listed transitive file {}",
                    row["id"],
                    relative.display()
                );
            }
        }
    }
}

#[test]
#[trace("FR-180-AC-5", "FR-336-AC-4")]
fn state_oracles_follow_inheritance_and_bounded_parent_order() {
    let corpus = corpus();
    let state = &vector(&corpus, "V1-RUN-001-positive")["expected"]["value"]["items"][0];
    let snapshot = input("run-001-current.json");
    assert_eq!(
        snapshot["populations"][0]["objects"][0]["fields"]["field"]["integer"],
        "7"
    );
    let model =
        std::fs::read_to_string(root().join("inputs/run-001-model.fsl")).expect("model source");
    assert!(model.contains("inherited") && model.contains("object Leaf extends Mid"));
    assert_eq!(
        snapshot["populations"][0]["objects"][0]["fields"]["inherited"]["integer"],
        "3"
    );
    assert_eq!(state["result"], "tested");
    assert_eq!(
        state["witness"]["operands"],
        json!([{"kind":"integer","decimal":"7"},{"kind":"integer","decimal":"7"}])
    );
    assert_eq!(
        state["witness"]["value_path"]["root"]["subject"]["object_identity"],
        "leaf-1"
    );
    for (suffix, low, high) in [("positive", 0, 1), ("max", 999, 1000)] {
        let snapshot = input(&format!("run-010-{suffix}-snapshot.json"));
        let objects = snapshot["populations"][0]["objects"]
            .as_array()
            .expect("objects");
        let versions: Vec<_> = objects
            .iter()
            .map(|object| {
                object["fields"]["versionNumber"]["integer"]
                    .as_str()
                    .expect("version")
                    .parse::<u16>()
                    .expect("bounded version")
            })
            .collect();
        assert_eq!(versions, [low, high]);
        assert!(versions[0] < versions[1] && versions[1] <= 1000);
        let item =
            &vector(&corpus, &format!("V1-RUN-010-{suffix}"))["expected"]["value"]["items"][0];
        assert_eq!(item["witness"]["operands"][0]["decimal"], low.to_string());
        assert_eq!(item["witness"]["operands"][1]["decimal"], high.to_string());
        assert_eq!(item["witness"]["deciding_element"]["value"], true);
    }
    for (suffix, object_index) in [("refusal", 0), ("above", 1)] {
        let snapshot = input(&format!("run-010-{suffix}-snapshot.json"));
        let value = snapshot["populations"][0]["objects"][object_index]["fields"]["versionNumber"]
            ["integer"]
            .as_str()
            .expect("version")
            .parse::<i32>()
            .expect("integer");
        assert!(!(0..=1000).contains(&value));
        let item =
            &vector(&corpus, &format!("V1-RUN-010-{suffix}"))["expected"]["value"]["items"][0];
        assert_eq!(item["cause"]["code"], "invalid_runtime_input");
        assert_eq!(
            item["cause"]["locus"]["pointer"],
            format!("/populations/0/objects/{object_index}/fields/versionNumber")
        );
        assert!(item["axes"]["truth"].is_null());
    }
}

#[test]
#[trace("FR-181-AC-21", "FR-336-AC-4")]
fn simulation_oracle_is_the_four_state_chain_with_effective_receiver_identity() {
    let corpus = corpus();
    let item = &vector(&corpus, "V1-RUN-013-positive")["expected"]["value"]["items"][0];
    let trace = &item["traces"][0];
    let states = trace["states"].as_array().expect("states");
    let steps = trace["steps"].as_array().expect("steps");
    assert_eq!(states.len(), 4);
    assert_eq!(steps.len(), 3);
    let values: Vec<_> = states.iter().map(|state| state["semantic"]["entries"][0]["value"]["entries"][0]["value"]["fields"][0]["value"]["value"].as_str().expect("counter").parse::<u8>().expect("integer")).collect();
    assert_eq!(values, [0, 1, 2, 3]);
    for (index, step) in steps.iter().enumerate() {
        assert_eq!(values[index + 1], values[index] + 1);
        assert_eq!(
            step["transition"]["operation"],
            "ix://test/counter/Counter/inc"
        );
        assert_eq!(step["transition"]["receiver"]["identity"], "61");
        assert_eq!(
            step["transition"]["receiver"]["object_type"],
            json!({"owner_effective_type":null,"original":{"package":"test/counter","node":"ix://test/counter/Counter"}})
        );
    }
    assert_eq!(
        item["coverage"],
        json!({"choices":"0","states":"4","transitions":"3"})
    );
    assert_eq!(item["frontier"], json!([]));
    assert!(item.get("axes").is_none());
    let refusal = &vector(&corpus, "V1-RUN-013-refusal")["expected"]["value"];
    assert_eq!(refusal["items"], json!([]));
    assert_eq!(refusal["diagnostics"][0]["code"], "invalid-request");
    assert!(refusal["diagnostics"][0]["locus"].is_null());
    assert!(refusal["diagnostics"][0]["cause"].is_null());
}

#[test]
#[trace("FR-191-AC-6", "FR-521-AC-2", "FR-336-AC-4")]
fn relational_cycle_oracle_keeps_item_axes_independent_of_aggregate_gaps() {
    let corpus = corpus();
    let mut value = 0;
    let mut visited = Vec::new();
    loop {
        if visited.contains(&value) {
            break;
        }
        visited.push(value);
        value = if value < 3 { value + 1 } else { 0 };
    }
    assert_eq!(visited, [0, 1, 2, 3]);
    let expected_axes = json!({"activation":"active","execution":"completed","truth":"true","settlement":"closed-scope"});
    for cap in ["V1-RUN-005", "V1-RUN-015"] {
        let positive = &vector(&corpus, &format!("{cap}-positive"))["expected"]["value"];
        assert_eq!(positive["items"][0]["record"]["result"], "proved");
        assert_eq!(positive["items"][0]["axes"], expected_axes);
        assert_eq!(
            positive["items"][0]["exploration"]["states"],
            visited.len().to_string()
        );
        let refusal = &vector(&corpus, &format!("{cap}-refusal"))["expected"]["value"];
        assert_eq!(
            refusal["items"][0]["record"]["diagnostic"]["code"],
            "unsupported_projection"
        );
        assert_eq!(
            refusal["items"][0]["axes"],
            json!({"activation":"unavailable","execution":null,"truth":null,"settlement":"unavailable"})
        );
        assert_eq!(
            refusal["items"][1], positive["items"][1],
            "generated deadlock item retains its independent successful result"
        );
        assert_eq!(refusal["aggregate"]["status"], "incomplete");
        assert_eq!(
            refusal["aggregate"]["gaps"].as_array().expect("gaps").len(),
            1
        );
    }
}

#[test]
#[trace("FR-180-AC-5", "FR-049-AC-2", "FR-049-AC-8", "FR-336-AC-4")]
fn recovery_aggregate_counts_refund_identities_and_requires_complete_population() {
    let corpus = corpus();
    let snapshot = input("run-008-positive-snapshot.json");
    let populations = snapshot["populations"].as_array().expect("populations");
    let objects = |name: &str| {
        &populations
            .iter()
            .find(|population| {
                population["population"] == format!("ix://test/workflow-aggregates/{name}")
            })
            .expect("selected population")["objects"]
    };
    let receipts = objects("delivery_receipts").as_array().expect("receipts");
    let received: std::collections::BTreeSet<_> = receipts
        .iter()
        .map(|receipt| {
            receipt["fields"]["effect"]["reference"]["key"]
                .as_str()
                .expect("effect")
        })
        .collect();
    assert_eq!(receipts.len(), 3);
    assert_eq!(
        received.len(),
        2,
        "duplicate receipts retain one refund identity"
    );
    let amounts = |name: &str, require_receipt: bool| {
        objects(name)
            .as_array()
            .expect("objects")
            .iter()
            .filter(|object| object["fields"]["order"]["reference"]["key"] == "o1")
            .filter(|object| {
                !require_receipt || received.contains(object["key"].as_str().expect("key"))
            })
            .map(|object| {
                object["fields"]["amount"]["integer"]
                    .as_str()
                    .expect("amount")
                    .parse::<u64>()
                    .expect("integer amount")
            })
            .collect::<Vec<_>>()
    };
    let reservations = amounts("reservations", false);
    let refunds = amounts("refunds", true);
    assert_eq!(reservations, [2, 2]);
    assert_eq!(
        refunds,
        [2, 2],
        "equal amounts on distinct effects both contribute"
    );
    assert_eq!(
        reservations.iter().sum::<u64>(),
        refunds.iter().sum::<u64>()
    );
    let positive = &vector(&corpus, "V1-RUN-008-positive")["expected"]["value"];
    assert_eq!(positive["operation"], "execute");
    assert_eq!(positive["items"], json!([]));
    assert_eq!(
        positive["result"],
        json!({"kind":"completed","value":{"type":"boolean","value":true}})
    );

    let refusal_snapshot = input("run-008-refusal-snapshot.json");
    let refund_population = refusal_snapshot["populations"]
        .as_array()
        .expect("populations")
        .iter()
        .find(|population| population["population"] == "ix://test/workflow-aggregates/refunds")
        .expect("refund population");
    assert_eq!(refund_population["complete"], false);
    let refusal = &vector(&corpus, "V1-RUN-008-refusal")["expected"]["value"];
    assert_eq!(refusal["category"], "incomplete");
    assert!(refusal["result"].is_null());
    let diagnostic = &refusal["diagnostics"][0];
    assert_eq!(diagnostic["code"], "incomplete_population");
    assert_eq!(diagnostic["cause"], "incomplete-scope");
    assert_eq!(diagnostic["locus"]["file"], "run-008-refusal.native");
    let source =
        std::fs::read_to_string(root().join("inputs/run-008-refusal.native")).expect("source");
    let query = "allInstances<Workflow::Refund>(refunds)";
    let start = source.find(query).expect("refund query");
    assert_eq!(diagnostic["locus"]["span"]["start"]["byte"], start);
    assert_eq!(
        diagnostic["locus"]["span"]["end"]["byte"],
        start + query.len()
    );
}

#[test]
#[trace("FR-111-AC-1", "FR-336-AC-4")]
fn relationship_navigation_oracle_preserves_endpoints_and_complete_extent() {
    let corpus = corpus();
    let snapshot = input("run-009-positive-snapshot.json");
    let relationship = "ix://test/workflow-relationships/relationship/Order-hasRefund-Refund";
    let extent = snapshot["relationships"]
        .as_array()
        .expect("relationship extents")
        .iter()
        .find(|row| row["relationship"] == relationship)
        .expect("declared refund extent");
    assert_eq!(extent["complete"], true);
    let targets = |key: &str| {
        extent["instances"]
            .as_array()
            .expect("ordered endpoint pairs")
            .iter()
            .filter(|row| row["source"]["key"] == key)
            .map(|row| row["target"]["key"].as_str().expect("target key"))
            .collect::<Vec<_>>()
    };
    assert_eq!(targets("o1"), ["r1"]);
    assert_eq!(targets("o2"), ["r2"]);
    let positive = &vector(&corpus, "V1-RUN-009-positive")["expected"]["value"];
    let result = &positive["result"]["value"];
    assert_eq!(result["type"], "option");
    assert_eq!(result["value"]["type"], "reference");
    assert_eq!(result["value"]["identity"], "7231");
    assert_eq!(
        result["value"]["object_type"],
        json!({"owner_effective_type":null,"original":{
            "package":"test/workflow-relationships",
            "node":"ix://test/workflow-relationships/Refund"
        }})
    );
    let mut incomplete = snapshot.clone();
    let position = incomplete["relationships"]
        .as_array()
        .expect("relationship extents")
        .iter()
        .position(|row| row["relationship"] == relationship)
        .expect("declared refund extent");
    incomplete["relationships"][position]["complete"] = json!(false);
    assert_eq!(incomplete, input("run-009-refusal-snapshot.json"));
    assert_eq!(targets("o1"), ["r1"], "the known candidate still exists");
    let refusal = &vector(&corpus, "V1-RUN-009-refusal")["expected"]["value"];
    assert!(refusal["result"].is_null());
    assert_eq!(refusal["diagnostics"][0]["code"], "incomplete_population");
    assert_eq!(refusal["diagnostics"][0]["cause"], "incomplete-scope");
    let source = std::fs::read_to_string(root().join("inputs/run-009.native")).expect("source");
    let span = &refusal["diagnostics"][0]["locus"]["span"];
    let start = usize::try_from(span["start"]["byte"].as_u64().expect("start")).unwrap();
    let end = usize::try_from(span["end"]["byte"].as_u64().expect("end")).unwrap();
    assert_eq!(&source[start..end], "order.refunds");
}

#[test]
#[trace("FR-180-AC-3", "FR-180-AC-5", "FR-336-AC-4")]
fn branching_world_oracle_proves_deadlock_freedom_and_refuses_an_absent_receiver() {
    let corpus = corpus();
    let positive_request = input("run-012-positive-analyze.json");
    let refusal_request = input("run-012-refusal-analyze.json");
    let start = input("run-012-start.json");
    let cells = start["populations"]
        .as_array()
        .expect("populations")
        .iter()
        .find(|population| population["population"] == "ix://test/fill/cells")
        .expect("cell population");
    let keys: Vec<_> = cells["objects"]
        .as_array()
        .expect("objects")
        .iter()
        .map(|object| object["key"].as_str().expect("key"))
        .collect();
    assert_eq!(keys, ["c"], "the start world holds exactly the receiver c");
    let receiver = |request: &Value| {
        request["request"]["subject"]["protocol"]["over"]["reference"]["key"]
            .as_str()
            .expect("receiver key")
            .to_owned()
    };
    assert_eq!(receiver(&positive_request), "c");
    assert_eq!(receiver(&refusal_request), "absent");
    assert!(!keys.contains(&receiver(&refusal_request).as_str()));
    // The pair differs only in the receiver key and the (identical) source file name.
    let mut normalised = refusal_request.clone();
    normalised["request"]["subject"]["protocol"]["over"]["reference"]["key"] = json!("c");
    normalised["request"]["program"]["source"]["file"] = json!("run-012-positive.native");
    assert_eq!(normalised, positive_request);
    assert_eq!(
        std::fs::read(root().join("inputs/run-012-positive.native")).expect("positive source"),
        std::fs::read(root().join("inputs/run-012-refusal.native")).expect("refusal source"),
    );

    let positive = &vector(&corpus, "V1-RUN-012-positive")["expected"]["value"];
    assert_eq!(positive["category"], "success");
    assert_eq!(positive["aggregate"]["status"], "complete");
    let item = &positive["items"][0];
    assert_eq!(item["claim_name"], "Pay");
    assert_eq!(item["record"]["result"], "proved");
    assert_eq!(item["record"]["basis"], json!({"type":"exhaustive"}));
    assert_eq!(item["record"]["certification"], "certified");
    assert_eq!(item["certificate"]["accepted"], true);
    assert_eq!(
        item["axes"],
        json!({"activation":"active","execution":"completed","truth":"true","settlement":"closed-scope"})
    );
    assert_eq!(
        item["exploration"],
        json!({"states":"80","transitions":"237","automaton_states":"1"})
    );
    // Cell is the graph node the claim names and the certificate identity cites.
    assert_eq!(
        item["request"]["claim"]["node"]["path"],
        json!(["Pay", {"node": 19}])
    );
    assert_eq!(
        item["certificate"]["identity"]["node_id"]["path"][1]["path"],
        json!(["model", "object_type", "ix://test/fill/Cell"])
    );
    assert_eq!(item["request"]["temporal"]["item_kind"], "deadlock-freedom");

    let refusal = &vector(&corpus, "V1-RUN-012-refusal")["expected"]["value"];
    assert_eq!(refusal["category"], "refusal");
    let item = &refusal["items"][0];
    assert_eq!(
        item["record"]["diagnostic"],
        json!({"code":"invalid_runtime_input","cause":"invalid-value"})
    );
    assert_eq!(item["record"]["result"], "declined");
    assert_eq!(
        item["request"]["temporal"]["subject"]["protocol"]["over"]["reference"]["key"],
        "absent"
    );
    assert!(item.get("exploration").is_none(), "no exploration ran");
    assert_eq!(
        item["axes"],
        json!({"activation":"unavailable","execution":null,"truth":null,"settlement":"unavailable"})
    );
    assert_eq!(
        refusal["aggregate"]["gaps"],
        json!([{"reason":"not-proved","request_index":0,"result":"declined"}])
    );
}

#[test]
#[trace("FR-193-AC-7", "FR-193-AC-23", "FR-336-AC-4")]
fn hybrid_oracle_refutes_the_slow_claim_at_the_first_lower_corner_and_refuses_rate_one() {
    let corpus = corpus();
    let source =
        std::fs::read_to_string(root().join("inputs/run-018-braking.native")).expect("source");
    // Moving admits v in [0,20] and a in [1,2]; the first lower corner is v=0,a=1.
    assert!(source.contains("v >= 0 and v <= 20 and a >= 1 and a <= 2"));
    let (v, a) = (0_i64, 1_i64);
    assert!((0..=20).contains(&v) && (1..=2).contains(&a));
    // TooSlow requires v > 5 over [0,10]; at time 0 it fails. SlowEnough (v < 30) holds.
    assert!(source.contains("temporal TooSlow") && source.contains("holds(h.v > 5)"));
    assert!(v <= 5, "the corner violates TooSlow at time 0");
    assert!(source.contains("holds(h.v < 30)") && v < 30);

    let item = &vector(&corpus, "V1-RUN-018-positive")["expected"]["value"]["items"][0];
    assert_eq!(item["claim_name"], "TooSlow");
    assert_eq!(item["record"]["result"], "refuted");
    assert_eq!(
        item["axes"],
        json!({"activation":"active","execution":"completed","truth":"false","settlement":"decisive-counterexample"})
    );
    assert_eq!(
        item["replay"],
        json!({"reproduced":true,"target":{"state_clause":"TooSlow"}})
    );
    let start = &item["counterexample"]["trace"]["start"];
    assert_eq!(start["mode"], "Moving");
    let point = |value: &Value| {
        assert_eq!(value["lower"], value["upper"], "a point enclosure");
        assert_eq!(value["lower"]["denominator"], "1");
        value["lower"]["numerator"]
            .as_str()
            .expect("numerator")
            .parse::<i64>()
            .expect("integer")
    };
    assert_eq!(point(&start["enclosure"]["v"]), v);
    assert_eq!(point(&start["enclosure"]["a"]), a);
    assert_eq!(point(&start["time"]), 0);
    assert_eq!(item["counterexample"]["trace"]["jumps"], json!([]));

    let refusal = &vector(&corpus, "V1-RUN-018-refusal")["expected"]["value"];
    assert_eq!(refusal["items"], json!([]));
    let diagnostic = &refusal["diagnostics"][0];
    assert_eq!(diagnostic["code"], "invalid_timed_model");
    assert_eq!(diagnostic["cause"], "rate-one-hybrid");
    let timer =
        std::fs::read_to_string(root().join("inputs/run-018-rate-one.native")).expect("timer");
    let start = usize::try_from(diagnostic["locus"]["start"].as_u64().expect("start")).unwrap();
    let end = usize::try_from(diagnostic["locus"]["end"].as_u64().expect("end")).unwrap();
    assert_eq!(
        &timer[start..end],
        "Timer",
        "the locus is the hybrid's name"
    );
    assert_eq!(
        timer.matches("t' = 1").count(),
        2,
        "every mode flows at rate one"
    );
}

#[test]
#[trace("FR-190-AC-9")]
fn model_based_refusal_names_the_zero_case_bound_before_any_case() {
    let corpus = corpus();
    let request = input("run-014-refusal-run.json");
    let positive = input("run-014-positive-run.json");
    // The refusal request differs from the positive one only in max_cases (0 here).
    let (mut refused, mut accepted) = (request.clone(), positive.clone());
    assert_eq!(refused["request"]["model_based_test"]["max_cases"], 0);
    assert!(accepted["request"]["model_based_test"]["max_cases"].as_u64() > Some(0));
    refused["request"]["model_based_test"]["max_cases"] = json!(0);
    accepted["request"]["model_based_test"]["max_cases"] = json!(0);
    assert_eq!(refused, accepted);
    let refusal = &vector(&corpus, "V1-RUN-014-refusal")["expected"]["value"];
    assert_eq!(refusal["category"], "refusal");
    assert_eq!(refusal["items"], json!([]));
    let diagnostic = &refusal["diagnostics"][0];
    assert_eq!(diagnostic["code"], "invalid_runtime_input");
    assert_eq!(diagnostic["cause"], "invalid-value");
    assert_eq!(diagnostic["details"]["path"], "/model_based_test/max_cases");
}

#[test]
#[trace("FR-190-AC-32", "FR-301-AC-2")]
fn model_based_positive_vector_matches_its_packet_and_refuted_exit() {
    let corpus = corpus();
    let vector = vector(&corpus, "V1-RUN-014-positive");
    let packet: Value = serde_json::from_slice(
        &std::fs::read(root().join("inputs/run-014-positive-expected.json")).expect("packet"),
    )
    .expect("packet JSON");

    assert_eq!(packet["expected_exit_code"], 10);
    assert_eq!(
        vector["expected"],
        json!({"disposition": "value", "value": packet["value"]})
    );
    assert_eq!(
        packet["value"]["model_based_test"]["counterexample"]["prefix"]
            .as_array()
            .expect("counterexample prefix")
            .len(),
        4
    );
}

#[test]
#[trace("FR-824-AC-1", "FR-824-AC-6")]
fn verification_plan_oracle_is_derived_from_the_plan_source() {
    let corpus = corpus();
    let source = std::fs::read_to_string(root().join("inputs/run-017.native")).expect("source");
    // Truth of each invariant literal and the checks of the Release plan, read from the source.
    let invariant = |name: &str| -> bool {
        let line = source
            .lines()
            .find(|line| line.starts_with(&format!("invariant {name} ")))
            .expect("invariant");
        let body = line
            .rsplit('{')
            .next()
            .expect("body")
            .trim_end_matches(['}', ' ']);
        body.trim() == "true"
    };
    let mut status = std::collections::BTreeMap::new();
    let mut exits = Vec::new();
    for line in source
        .lines()
        .filter(|line| line.trim_start().starts_with("check "))
    {
        let words: Vec<&str> = line
            .trim()
            .trim_end_matches(';')
            .split_whitespace()
            .collect();
        let step = words[1];
        let claim = words[words.iter().position(|w| *w == "claim").unwrap() + 1];
        let blocked_by = line
            .split("depends [")
            .nth(1)
            .map(|rest| rest.split(']').next().unwrap().to_owned());
        // A false invariant over the one initial object refutes on the zero-step case.
        let state = match &blocked_by {
            Some(dep) if status.get(dep.as_str()) == Some(&"refuted") => "blocked",
            _ if invariant(claim) => "tested",
            _ => "refuted",
        };
        status.insert(step.to_owned(), state);
        // FR-301: refuted exits 10, blocked 22, tested 0; the plan exits the highest.
        exits.push(match state {
            "refuted" => 10,
            "blocked" => 22,
            _ => 0,
        });
    }
    let plan = &vector(&corpus, "V1-RUN-017-positive")["expected"]["value"]["verification_plan"];
    assert_eq!(status.len(), 3);
    for (step, expected) in &status {
        assert_eq!(
            plan["dispositions"][step.as_str()]["status"],
            *expected,
            "{step}"
        );
    }
    assert_eq!(plan["dispositions"]["timely"]["blocked_by"], "safe");
    assert!(plan["dispositions"]["timely"]["result"].is_null());
    let failed: Vec<_> = status
        .iter()
        .filter(|(_, s)| **s == "refuted")
        .map(|(k, _)| k.clone())
        .collect();
    assert_eq!(plan["failed_steps"], json!(failed));
    assert_eq!(plan["status"], "failed");
    // The step `bound 20` is the number of generated cases of the passing step.
    assert_eq!(
        plan["dispositions"]["tested"]["result"]["cases"]["generated"],
        20
    );
    let packet = input("run-017-positive-expected.json");
    assert_eq!(
        packet["expected_exit_code"],
        json!(exits.iter().max().unwrap())
    );

    // FR-824-AC-6: a string seed refuses wrong-value-kind at the carried pointer.
    let request = input("run-017-refusal-run.json");
    assert!(request["request"]["verification_plan"]["seed"].is_string());
    let refusal = &vector(&corpus, "V1-RUN-017-refusal")["expected"]["value"];
    let diagnostic = &refusal["diagnostics"][0];
    assert_eq!(diagnostic["code"], "invalid_runtime_input");
    assert_eq!(diagnostic["cause"], "wrong-value-kind");
    assert_eq!(
        diagnostic["details"]["path"],
        "/request/verification_plan/seed"
    );
}

#[test]
#[trace("FR-194-AC-6")]
fn synthesis_oracle_finds_the_only_square_root_of_49_in_digit() {
    let corpus = corpus();
    let source = std::fs::read_to_string(root().join("inputs/run-019.native")).expect("source");
    assert!(source.contains("type Digit = Int[0, 9];"));
    assert!(source.contains("satisfies { Pick * Pick = 49 }"));
    // Enumerate Digit in order; the first (and only) satisfying value is the candidate.
    let found: Vec<i64> = (0..=9).filter(|d| d * d == 49).collect();
    assert_eq!(found, vec![7]);
    let synthesis = &vector(&corpus, "V1-RUN-019-positive")["expected"]["value"]["synthesis"];
    assert_eq!(
        synthesis["candidate"],
        json!({"type":"integer","value":found[0].to_string()})
    );
    assert_eq!(synthesis["check"], "validated");
    // The search visits candidates 0..=7, so eight evaluations and index 7.
    assert_eq!(synthesis["explored"]["visited"], found[0] + 1);
    assert_eq!(synthesis["lineage"]["index"], found[0]);
}

#[test]
// FSL FR-1037-AC-3 owns the S5 `last_stage` member.
#[trace("FR-823-AC-3")]
fn synthesis_refusal_vector_matches_its_packet_and_reaches_s5() {
    let corpus = corpus();
    let vector = vector(&corpus, "V1-RUN-019-refusal");
    let packet = input("run-019-expected.json");
    assert_eq!(packet["refusal"]["expected_exit_code"], 20);
    assert_eq!(
        vector["expected"],
        json!({"disposition": "value", "value": packet["refusal"]["value"]})
    );
    let value = &vector["expected"]["value"];
    assert_eq!(value["last_stage"], "S5");
    let diagnostic = &value["diagnostics"][0];
    assert_eq!(diagnostic["code"], "missing_declaration");
    assert_eq!(diagnostic["cause"], "missing-name");
    assert_eq!(diagnostic["details"]["path"], "/request/synthesis/declaration");
}

#[test]
#[trace("FR-336-AC-18")]
fn finite_hyper_pair_uses_the_supplied_population_and_complete_outcomes() {
    let corpus = corpus();
    for class in ["positive", "refusal"] {
        let row = vector(&corpus, &format!("V1-RUN-016-{class}"));
        assert_eq!(row["capability_id"], "V1-RUN-016");
        assert_eq!(row["class"], class);
        assert_eq!(
            row["subject"],
            json!({"consumer_type": "runtime", "operation": "analyze"})
        );
        assert_eq!(row["applicability"]["consumer_types"], json!(["runtime"]));
        let request_file = format!("run-016-{class}-analyze.json");
        let population_file = format!("run-016-{class}-population.json");
        assert_eq!(
            row["input"]["files"],
            json!([
                {"kind": "source", "path": "inputs/run-016.native"},
                {"kind": "input", "path": format!("inputs/{request_file}")},
                {"kind": "bytes", "path": format!("inputs/{population_file}")}
            ])
        );
        let request = input(&request_file);
        let native = &request["request"];
        assert_eq!(native["require_certified"], false);
        assert_eq!(native["program"]["source"]["file"], "run-016.native");
        let document = &native["documents"][0];
        assert_eq!(document["file"], population_file);
        assert_eq!(
            document["identity"],
            json!({"authority": "test", "identity": "population-3"})
        );
        assert_eq!(native["items"][0]["traces"], document["identity"]);
        let packet = input(&format!("run-016-{class}-expected.json"));
        assert_eq!(row["expected"]["value"], packet);
        assert_eq!(packet["items"].as_array().expect("items").len(), 1);
        let item = &packet["items"][0];
        assert_eq!(item["claim_name"], "Det");
        assert_eq!(item["request"]["traces"], document["identity"]);
    }
}

#[test]
#[trace("FR-191-AC-7")]
fn finite_hyper_positive_preserves_the_exhaustive_uncertified_proof() {
    let corpus = corpus();
    let population = input("run-016-positive-population.json");
    assert_eq!(population["closure"], "closed");
    let traces = population["traces"].as_array().expect("finite traces");
    assert_eq!(traces.len(), 3);
    for (trace, (identity, first)) in traces.iter().zip([("a", "0"), ("b", "0"), ("c", "2")]) {
        assert_eq!(trace["identity"], identity);
        let states = trace["states"].as_array().expect("states");
        assert_eq!(states.len(), 2);
        for (state, (inp, res)) in states.iter().zip([(first, "0"), ("1", "1")]) {
            assert_eq!(
                state["fields"],
                json!([
                    {"name": "inp", "value": {"type": "integer", "value": inp}},
                    {"name": "res", "value": {"type": "integer", "value": res}}
                ])
            );
        }
    }
    let packet = &vector(&corpus, "V1-RUN-016-positive")["expected"]["value"];
    assert_eq!(packet["aggregate"]["status"], "complete");
    let item = &packet["items"][0];
    assert_eq!(item["record"]["result"], "proved");
    assert_eq!(item["record"]["basis"]["type"], "exhaustive");
    assert_eq!(item["record"]["certification"], "uncertified");
}

#[test]
#[trace("FR-739-AC-3", "FR-520-AC-15")]
fn finite_hyper_refusal_keeps_the_caller_path_and_population_pointer() {
    let corpus = corpus();
    let mut population = input("run-016-refusal-population.json");
    let duplicate = population["traces"].as_array_mut().unwrap().pop().unwrap();
    assert_eq!(duplicate["identity"], "a");
    assert_eq!(population, input("run-016-positive-population.json"));
    let request = input("run-016-refusal-analyze.json");
    let document = &request["request"]["documents"][0];
    let packet = &vector(&corpus, "V1-RUN-016-refusal")["expected"]["value"];
    assert_eq!(packet["category"], "refusal");
    assert_eq!(packet["diagnostics"], json!([]));
    let item = &packet["items"][0];
    assert_eq!(item["record"]["result"], "declined");
    assert_eq!(item["diagnostics"].as_array().unwrap().len(), 1);
    let diagnostic = &item["diagnostics"][0];
    assert_eq!(diagnostic["code"], "invalid_runtime_input");
    assert_eq!(diagnostic["cause"], "invalid-value");
    assert_eq!(diagnostic["message"], "trace identity is duplicated");
    let pointer = "/traces/3/identity";
    assert_eq!(
        diagnostic["locus"],
        json!({
            "kind": "document", "document": document["identity"], "path": document["file"],
            "pointer": pointer, "member": "identity", "object": null
        })
    );
    assert_eq!(
        item["record"]["diagnostic"],
        json!({
            "code": diagnostic["code"], "cause": diagnostic["cause"],
            "detail": {"path": pointer}
        })
    );
}

const REFUND_POPULATION: &str = "ix://test/workflow-relationships/records";
const COMPENSATES: &str =
    "ix://test/workflow-relationships/relationship/Refund-compensates-PaymentAttempt";

#[test]
#[trace("FR-336-AC-1", "FR-180-AC-5", "FR-352-AC-11")]
fn timed_refund_batches_bind_the_whole_request_and_captured_result() {
    let corpus = corpus();
    let packet = input("run-011-expected.json");
    let cases = [
        ("positive", "positive", 0),
        ("wrong-amount", "metamorphic", 10),
        ("late", "just-outside", 10),
        ("pending", "incomplete", 0),
        ("refusal", "refusal", 0),
    ];
    assert_eq!(packet.as_object().unwrap().len(), cases.len());
    assert_eq!(
        corpus["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|row| row["capability_id"] == "V1-RUN-011")
            .count(),
        cases.len()
    );
    let source = std::fs::read_to_string(root().join("inputs/run-011.native")).unwrap();
    for fragment in [
        "time Workflow::Order dense unit ms;",
        "clock \"model-time\" on origin",
        "eventually[0 ms,120 ms]",
        "deref(o.refunds).amount = amount0",
        "o.refunds.compensates = paid",
    ] {
        assert!(source.contains(fragment), "{fragment}");
    }
    for (case, class, exit) in cases {
        let row = vector(&corpus, &format!("V1-RUN-011-{case}"));
        assert_eq!(row["capability_id"], "V1-RUN-011");
        assert_eq!(row["class"], class);
        if case == "wrong-amount" {
            assert_eq!(row["mutation_of"], "V1-RUN-011-positive");
        }
        assert_eq!(
            row["subject"],
            json!({"consumer_type":"runtime","operation":"run"})
        );
        assert_eq!(row["applicability"]["consumer_types"], json!(["runtime"]));
        let record_count = check_refund_inputs(case, row);
        let captured = &packet[case.replace('-', "_")];
        assert_eq!(captured["expected_exit_code"], exit);
        assert_eq!(row["expected"]["disposition"], "value");
        assert_eq!(row["expected"]["value"], captured["value"]);
        check_refund_batch(case, &captured["value"], record_count);
    }
}

fn check_refund_inputs(case: &str, row: &Value) -> usize {
    let name = format!("run-011-{case}-monitor.json");
    let request = input(&name);
    assert_eq!(request["format"], "native-monitor/1");
    let native = &request["request"];
    // Every reference in this six-member request must be in the listed closure.
    assert_eq!(native.as_object().unwrap().len(), 6);
    assert_eq!(
        native["trace"],
        json!({"kind":"timed","lower_boundary":"authoritative-origin"})
    );
    assert_eq!(
        native["clauses"],
        json!([{"name":"RefundDue","over":{"reference":{
            "key":"o1","population":REFUND_POPULATION
        }}}])
    );
    assert_eq!(
        native["program"],
        json!({"source":{"file":"run-011.native","authority":"agent-ix",
            "document":"IncrementalMonitor","formal_revision":1,"identity":"monitor-incremental"}})
    );
    assert_eq!(
        native["models"],
        json!([{"format":"semantic-ir/2.0.0","source":{"file":"run-011-model.json",
            "authority":"agent-ix","document":"WorkflowModel","formal_revision":1,
            "identity":"test:qsl-2740:model.semantic-ir.json"}}])
    );
    let stream = if case == "wrong-amount" {
        "positive"
    } else {
        case
    };
    let record_file = format!("run-011-{stream}-records.jsonl");
    assert_eq!(native["records"], record_file);
    let mut files = vec![
        json!({"kind":"input","path":format!("inputs/{name}")}),
        json!({"kind":"source","path":"inputs/run-011.native"}),
        json!({"kind":"model","path":"inputs/run-011-model.json"}),
        json!({"kind":"bytes","path":format!("inputs/{record_file}")}),
    ];
    let mut observations = json!({"s0":"run-011-s0.json"});
    let mut lines = vec![json!({"observation":"s0","stamp":"0"})];
    if case != "pending" {
        observations["s120"] = json!(match case {
            "refusal" => "run-011-s120-reversed.json",
            "wrong-amount" => "run-011-s120-wrong-amount.json",
            _ => "run-011-s120.json",
        });
        let stamp = if case == "late" { "121" } else { "120" };
        lines.push(json!({"observation":"s120","stamp":stamp}));
        if case != "refusal" {
            lines.push(json!({"through":stamp}));
        }
    }
    assert_eq!(native["observations"], observations);
    assert_eq!(records(&record_file), lines);
    for observation in observations.as_object().unwrap().values() {
        files.push(
            json!({"kind":"input","path":format!("inputs/{}", observation.as_str().unwrap())}),
        );
    }
    assert_eq!(row["input"]["files"], Value::Array(files), "{case}");

    lines.len()
}

fn check_refund_batch(case: &str, batch: &Value, record_count: usize) {
    assert_eq!(batch["format"], "filament.monitor-run/1");
    assert_eq!(batch["summary"]["format"], "filament.monitor-summary/1");
    assert_eq!(batch["summary"]["records"], record_count);
    assert_eq!(batch["summary"]["refused"], usize::from(case == "refusal"));
    assert!(batch["summary"].get("ledger").is_none());
    let events = batch["events"].as_array().unwrap();
    assert_eq!(events.len(), if case == "pending" { 1 } else { 2 });
    assert!(
        events
            .iter()
            .all(|event| event["format"] == "filament.monitor-event/1")
    );
    assert_eq!(events[0]["record"], 0);
    assert_eq!(events[0]["position"], 0);
    assert_pending_refund(&events[0]);
    let [clause] = batch["summary"]["clauses"].as_array().unwrap().as_slice() else {
        panic!("one RefundDue summary")
    };
    assert_eq!(clause["clause"], "RefundDue");
    if matches!(case, "pending" | "refusal") {
        assert_pending_refund(clause);
        assert_eq!(clause["settlement"], json!({"trigger":"finish","step":"1"}));
    } else {
        assert_eq!(events[1]["position"], 1);
        assert_eq!(
            events[1]["record"],
            if case == "wrong-amount" { 2 } else { 1 }
        );
        for key in ["clause", "category", "basis", "settled", "disposition"] {
            assert_eq!(events[1][key], clause[key], "{case}: {key}");
        }
    }
}

fn assert_pending_refund(result: &Value) {
    assert_eq!(result["clause"], "RefundDue");
    assert_eq!(result["category"], "pending");
    assert_eq!(result["basis"], "unsettled");
    assert_eq!(result["settled"], false);
    assert_eq!(result["disposition"]["temporal"]["kind"], "pending");
    assert!(result["disposition"].get("truth").is_none());
}

#[test]
#[trace("FR-180-AC-2")]
fn timed_refund_requires_the_captured_amount_within_the_inclusive_deadline() {
    let mut origin = input("run-011-s0.json");
    let mut response = input("run-011-s120.json");
    let population = &origin["populations"][0];
    assert_eq!(population["population"], REFUND_POPULATION);
    assert_eq!(population["complete"], true);
    for (name, source, target) in [
        ("Order-hasPaymentAttempt-PaymentAttempt", "o1", "p1"),
        ("Order-hasRefund-Refund", "o1", "r1"),
        ("Refund-compensates-PaymentAttempt", "r1", "p1"),
    ] {
        let id = format!("ix://test/workflow-relationships/relationship/{name}");
        let extent = origin["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["relationship"] == id)
            .unwrap();
        assert_eq!(extent["complete"], true);
        assert_eq!(
            extent["instances"][0],
            json!({
                "source":{"key":source,"population":REFUND_POPULATION},
                "target":{"key":target,"population":REFUND_POPULATION}
            })
        );
    }
    let objects = population["objects"].as_array().unwrap();
    let payment = objects.iter().find(|object| object["key"] == "p1").unwrap();
    let refund = objects
        .iter()
        .position(|object| object["key"] == "r1")
        .unwrap();
    assert_eq!(payment["fields"]["amount"]["integer"], "10");
    assert_eq!(
        objects[refund]["fields"],
        json!({"amount":{"integer":"10"},"done":{"integer":"0"}})
    );
    assert_eq!(
        origin["identity"],
        json!({"authority":"agent-ix","identity":"timed-refund:s0"})
    );
    let prefix = json!([{"document":origin["identity"]},{"document":response["identity"]}]);
    origin["identity"]["identity"] = json!("timed-refund:s120");
    origin["populations"][0]["objects"][refund]["fields"]["done"]["integer"] = json!("1");
    assert_eq!(response, origin);
    response["populations"][0]["objects"][refund]["fields"]["amount"]["integer"] = json!("9");
    assert_eq!(input("run-011-s120-wrong-amount.json"), response);

    let packet = input("run-011-expected.json");
    let success = &packet["positive"]["value"]["summary"]["clauses"][0];
    assert_eq!(success["category"], "success");
    assert_eq!(success["basis"], "closed-scope");
    assert_eq!(success["settled"], false);
    assert_eq!(success["disposition"]["truth"], true);
    assert_eq!(success["disposition"]["temporal"]["kind"], "holds");
    assert_eq!(
        success["settlement"],
        json!({"step":"3","trigger":"finish"})
    );
    for (case, horizon, step) in [("wrong_amount", "120", "3"), ("late", "121", "2")] {
        let value = &packet[case]["value"];
        let clause = &value["summary"]["clauses"][0];
        assert_eq!(clause["category"], "violation");
        assert_eq!(clause["basis"], "closed-scope");
        assert_eq!(clause["settled"], true);
        assert_eq!(clause["disposition"]["truth"], false);
        let temporal = &clause["disposition"]["temporal"];
        assert_eq!(temporal["kind"], "violated");
        assert_eq!(temporal["counterexample"]["trace"], "observed");
        assert_eq!(temporal["counterexample"]["trace_position"], 0);
        assert_eq!(temporal["counterexample"]["prefix"], prefix);
        // The wrong amount needs progress. A late observation itself closes the window.
        let mut settlement = json!({"trigger":"decided","basis":"closed-scope",
            "position":"0","horizon":horizon,"step":step});
        if case == "wrong_amount" {
            settlement["through"] = json!("120");
        }
        assert_eq!(clause["settlement"], settlement);
        assert_eq!(value["events"][1]["settlement"], settlement);
    }
}

#[test]
#[trace("FR-111-AC-5", "FR-180-AC-2")]
fn timed_refund_reversed_endpoints_refuse_the_record_without_advancing_the_trace() {
    let mut reversed = input("run-011-s120.json");
    let relation = reversed["relationships"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["relationship"] == COMPENSATES)
        .unwrap();
    let instance = &mut relation["instances"][0];
    assert_eq!(instance["source"]["key"], "r1");
    assert_eq!(instance["target"]["key"], "p1");
    let source = instance["source"].take();
    instance["source"] = instance["target"].take();
    instance["target"] = source;
    assert_eq!(input("run-011-s120-reversed.json"), reversed);

    let packet = input("run-011-expected.json");
    let batch = &packet["refusal"]["value"];
    let event = &batch["events"][1];
    assert_eq!(event["category"], "refusal");
    assert_eq!(event["record"], 1);
    assert_eq!(event["position"], 0);
    assert_eq!(event["settled"], false);
    assert_eq!(event["basis"], "unavailable");
    let disposition = &event["disposition"];
    assert_eq!(disposition["last_stage"], "S6a");
    assert!(disposition.get("truth").is_none());
    let [diagnostic] = disposition["diagnostics"].as_array().unwrap().as_slice() else {
        panic!("one reversed relationship diagnostic")
    };
    assert_eq!(diagnostic["code"], "invalid_runtime_input");
    assert_eq!(diagnostic["cause"], "wrong-value-kind");
    assert_eq!(
        diagnostic["details"],
        json!({
            "relationship":COMPENSATES,"instance":"0","end":"source",
            "population":REFUND_POPULATION,"object":"p1"
        })
    );
    assert_eq!(
        batch["summary"]["clauses"],
        packet["pending"]["value"]["summary"]["clauses"]
    );
}

const HELD: &[&str] = &["V1-RUN-004", "V1-RUN-021"];

fn records(name: &str) -> Vec<Value> {
    std::fs::read_to_string(root().join("inputs").join(name))
        .expect("records")
        .lines()
        .map(|line| serde_json::from_str(line).expect("record line"))
        .collect()
}

fn collect_pending<'a>(value: &'a Value, found: &mut Vec<&'a Value>) {
    match value {
        Value::Object(members) => {
            if members
                .get("temporal")
                .and_then(|temporal| temporal["kind"].as_str())
                .is_some_and(|kind| {
                    matches!(kind, "pending" | "pending-window" | "pending-next-event")
                })
            {
                found.push(value);
            }
            members
                .values()
                .for_each(|member| collect_pending(member, found));
        }
        Value::Array(items) => items.iter().for_each(|item| collect_pending(item, found)),
        _ => {}
    }
}

#[test]
#[trace("FR-336-AC-1")]
fn held_runtime_packets_have_no_vector_or_primary_row_and_say_why() {
    let corpus = corpus();
    let readme = include_str!("../proposals/conformance-corpus-v1/README.md");
    for id in HELD {
        assert!(
            corpus["vectors"]
                .as_array()
                .expect("vectors")
                .iter()
                .all(|row| row["capability_id"] != *id),
            "{id} has no vector"
        );
        assert!(
            corpus["coverage"]["primary"]
                .as_array()
                .expect("primary")
                .iter()
                .all(|row| row["capability_id"] != *id),
            "{id} has no primary row"
        );
        let row = readme
            .lines()
            .find(|line| {
                line.starts_with(&format!("| {} |", id.replace("V1-", "").replace('-', "")))
            })
            .unwrap_or_else(|| panic!("README row for {id}"));
        assert!(
            row.contains("held, not published"),
            "{id} is recorded as held"
        );
    }
    for id in HELD {
        let rolled = corpus["coverage"]["consumer_rollups"]
            .as_array()
            .expect("rollups")
            .iter()
            .any(|row| {
                row["capability_ids"]
                    .as_array()
                    .expect("ids")
                    .iter()
                    .any(|value| value == *id)
            });
        assert!(!rolled, "{id} is in no consumer rollup");
    }
}

#[test]
#[trace("FR-352-AC-11", "FR-352-AC-16")]
fn monitor_packets_write_no_truth_member_on_pending_dispositions() {
    let mut checked = 0;
    for name in [
        "run-002-expected.json",
        "run-004-expected.json",
        "run-011-expected.json",
    ] {
        let expected = input(name);
        let mut pending = Vec::new();
        collect_pending(&expected, &mut pending);
        for disposition in pending {
            checked += 1;
            assert_eq!(disposition["category"], "pending", "{name}");
            assert!(
                disposition.get("truth").is_none(),
                "{name}: pending carries no truth"
            );
        }
    }
    assert!(checked >= 4, "the packets contain pending dispositions");
}

#[test]
fn monitor_packet_expected_files_are_canonical_json() {
    for name in [
        "run-002-expected.json",
        "run-004-expected.json",
        "run-007-expected.json",
        "run-011-expected.json",
    ] {
        let bytes = std::fs::read(root().join("inputs").join(name)).expect("bytes");
        assert_eq!(
            jcs_canonicalize(&input(name)).expect("canonical"),
            bytes,
            "{name}"
        );
    }
}

#[test]
#[trace("FR-114-AC-5")]
fn counter_and_sample_monitor_packets_settle_where_the_supplied_trace_decides() {
    // RUN002: the counter reads 0, 1, 2; eventually[0,2] value=2 is decided at position 2.
    let mut values = Vec::new();
    for name in ["run-002-s0.json", "run-002-s1.json", "run-002-s2.json"] {
        let snapshot = input(name);
        let object = &snapshot["populations"][0]["objects"][0];
        assert_eq!(object["key"], "c1");
        values.push(
            object["fields"]["value"]["integer"]
                .as_str()
                .expect("value")
                .to_owned(),
        );
    }
    assert_eq!(values, ["0", "1", "2"]);
    let positive = &input("run-002-expected.json")["positive"]["value"];
    let events = positive["events"].as_array().expect("events");
    let decided = values
        .iter()
        .position(|value| value == "2")
        .expect("witness");
    assert_eq!(events.len(), values.len());
    for (record, event) in events.iter().enumerate() {
        assert_eq!(event["record"], record);
        assert_eq!(event["position"], record);
        assert_eq!(event["settled"], record >= decided);
        assert_eq!(
            event["category"],
            if record >= decided {
                "success"
            } else {
                "violation"
            }
        );
    }
    assert_eq!(events[decided]["settlement"]["basis"], "decisive-witness");
    assert_eq!(
        events[decided]["settlement"]["position"],
        decided.to_string()
    );
    assert_eq!(positive["summary"]["records"], 3);
    let short = &input("run-002-expected.json")["false_formula"]["value"];
    assert_eq!(short["summary"]["clauses"][0]["category"], "violation");
    assert_eq!(short["summary"]["clauses"][0]["settled"], true);

    // RUN004: levels 0,1,2,1,0; Reaches holds and Never is violated at the first 2, then both stay.
    let levels: Vec<String> = records("run-004-positive-records.jsonl")
        .iter()
        .map(|record| {
            record["observation"]["sample"]["level"]["integer"]
                .as_str()
                .expect("level")
                .to_owned()
        })
        .collect();
    assert_eq!(levels, ["0", "1", "2", "1", "0"]);
    let decided = levels
        .iter()
        .position(|level| level == "2")
        .expect("first 2");
    let positive = &input("run-004-expected.json")["positive"]["value"];
    let events = positive["events"].as_array().expect("events");
    let settled: Vec<_> = events
        .iter()
        .filter(|event| event["settled"] == true)
        .collect();
    assert_eq!(
        settled.len(),
        2,
        "each clause settles once and never changes again"
    );
    for event in &settled {
        assert_eq!(event["record"], decided);
        assert_eq!(event["settlement"]["horizon"], decided.to_string());
    }
    assert!(
        events
            .iter()
            .all(|event| event["record"].as_u64().expect("record") <= decided as u64)
    );
    let never = settled
        .iter()
        .find(|event| event["clause"] == "Never")
        .expect("Never");
    assert_eq!(never["category"], "violation");
    assert_eq!(
        never["disposition"]["temporal"]["counterexample"]["prefix"],
        json!([{"sample":"0"},{"sample":"1"},{"sample":"2"}])
    );
    assert_eq!(positive["summary"]["records"], levels.len());
    assert!(
        positive["summary"].get("ledger").is_none(),
        "finite summary has no ledger"
    );

    // RUN004 refusal: the fifth record restates stamp 2 after completeness through 2.
    let stream = records("run-004-refusal-records.jsonl");
    let stamps: Vec<_> = stream
        .iter()
        .filter_map(|record| record["stamp"].as_u64())
        .collect();
    assert_eq!(stamps, [0, 2, 2]);
    let watermark = stream[3]["progress"]["watermark"]
        .as_u64()
        .expect("watermark");
    assert_eq!(watermark, 2);
    assert!(
        stamps[2] <= watermark,
        "the refused stamp is already covered"
    );
    let refusal = &input("run-004-expected.json")["refusal"]["value"];
    let refused = refusal["events"]
        .as_array()
        .expect("events")
        .last()
        .expect("event");
    assert_eq!(refused["record"], 4);
    assert_eq!(
        refused["position"], 1,
        "two observations were accepted before it"
    );
    assert_eq!(refusal["summary"]["records"], 5);
    assert_eq!(refusal["summary"]["refused"], 1);
    let entry = &refusal["summary"]["ledger"]["entries"][0];
    assert_eq!(entry["watermark"], watermark);
    assert_eq!(entry["completeness"], json!({"complete": {"through": 2}}));
    let covered = entry["covered"].as_array().expect("covered");
    assert_eq!(covered[0]["stamp"], 0);
    assert_eq!(covered[1]["stamp"], 2);
    assert_eq!(
        covered[0]["fingerprint"], covered[1]["fingerprint"],
        "equal sample content, distinct positions"
    );
    assert_ne!(covered[0]["identity"], covered[1]["identity"]);
}
