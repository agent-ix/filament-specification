// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Check authored rows against independent public command captures. The runner
//! owns request preflight and execution. No capture is a listed runner input.

use super::{FIXTURE, SCHEMA, definition_validator};
use filament_verification_contracts::jcs_canonicalize;
use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::path::Path;

fn fixture() -> Value {
    // Preserve original node operands when comparing the complete wire values.
    serde_json::from_str(FIXTURE).expect("published corpus")
}

fn vector<'a>(corpus: &'a Value, id: &str) -> &'a Value {
    let mut rows = corpus["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|v| v["id"] == id);
    let row = rows.next().unwrap_or_else(|| panic!("missing {id}"));
    assert!(rows.next().is_none(), "duplicate {id}");
    row
}

fn capture(file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/command-routes")
        .join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn request(row: &Value, files: &[(&str, &str)], format: &str) -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/fixtures/inputs");
    let listed: Vec<_> = files
        .iter()
        .map(|(kind, name)| {
            assert!(root.join(name).is_file(), "missing {name}");
            json!({"kind":kind, "path":format!("inputs/{name}")})
        })
        .collect();
    assert_eq!(row["input"]["files"], json!(listed), "{}", row["id"]);
    let path = root.join(files[1].1);
    let input: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(input["format"], format);
    let body = &input["request"];
    assert_eq!(
        body["program"]["source"]["file"],
        Path::new(files[0].1).file_name().unwrap().to_str().unwrap()
    );
    body.clone()
}

#[test]
#[trace("FR-311-AC-1", "FR-336-AC-1", "FR-336-AC-18")]
fn command_routes_have_exact_runtime_coverage() {
    let corpus = fixture();
    for (capability, operation, count) in [
        ("V1-PROT-007", "analyze", 2),
        ("V1-RUN-004", "monitor", 2),
        ("V1-RUN-021", "run", 2),
        ("V1-TEMP-019", "run", 2),
        ("V1-TEMP-025", "analyze", 5),
    ] {
        let primary: Vec<_> = corpus["coverage"]["primary"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|p| p["capability_id"] == capability)
            .collect();
        assert_eq!(primary.len(), 1, "{capability}");
        assert!(
            corpus["coverage"]["consumer_rollups"]
                .as_array()
                .unwrap()
                .iter()
                .any(|rollup| {
                    rollup["consumer_type"] == "runtime"
                        && rollup["capability_ids"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .filter(|id| *id == capability)
                            .count()
                            == 1
                }),
            "{capability} belongs to the runtime rollup"
        );
        assert_eq!(
            primary[0]["applicability"]["consumer_types"],
            json!(["runtime"])
        );
        let rows: Vec<_> = corpus["vectors"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|v| v["capability_id"] == capability)
            .collect();
        assert_eq!(rows.len(), count, "{capability}");
        for row in rows {
            assert_eq!(
                row["subject"],
                json!({"consumer_type":"runtime","operation":operation})
            );
            assert_eq!(row["applicability"]["consumer_types"], json!(["runtime"]));
            let suffix = row["id"]
                .as_str()
                .unwrap()
                .strip_prefix(&format!("{capability}-"))
                .unwrap();
            let class = match suffix {
                "horizon" | "resource" => "incomplete",
                "unsupported" => "refusal",
                "positive" | "refusal" => suffix,
                _ => panic!("unexpected vector {}", row["id"]),
            };
            assert_eq!(row["class"], class);
        }
    }
}

#[test]
#[trace("TC-231", "FR-311-AC-7", "FR-336-AC-4")]
fn stream_schema_rejects_each_file_role_and_output_shape_error() {
    let schema = serde_json::from_str(SCHEMA).unwrap();
    let validator = definition_validator(&schema, "Vector");
    let corpus = fixture();
    for class in ["positive", "refusal"] {
        let original = vector(&corpus, &format!("V1-RUN-004-{class}"));
        assert!(validator.is_valid(original));
        let reject = |row: &Value| assert!(!validator.is_valid(row), "admitted {row}");
        for index in 0..3 {
            let mut row = original.clone();
            row["input"]["files"].as_array_mut().unwrap().remove(index);
            reject(&row);
            let mut row = original.clone();
            row["input"]["files"][index]["kind"] =
                original["input"]["files"][(index + 1) % 3]["kind"].clone();
            reject(&row);
        }
        let mut extra = original.clone();
        extra["input"]["files"]
            .as_array_mut()
            .unwrap()
            .push(json!({"kind":"model","path":"extra.json"}));
        reject(&extra);
        let mut refusal = original.clone();
        refusal["expected"] =
            json!({"disposition":"refusal","code":"invalid_request","cause":"missing-name"});
        reject(&refusal);
        for member in ["exit_code", "jsonl"] {
            let mut row = original.clone();
            row["expected"]["value"]
                .as_object_mut()
                .unwrap()
                .remove(member);
            reject(&row);
        }
        let mut extra = original.clone();
        extra["expected"]["value"]["unused"] = json!(false);
        reject(&extra);
        for exit in [json!(-1), json!(256), json!(0.5), json!("0")] {
            let mut row = original.clone();
            row["expected"]["value"]["exit_code"] = exit;
            reject(&row);
        }
        for exit in [0, 255] {
            let mut row = original.clone();
            row["expected"]["value"]["exit_code"] = json!(exit);
            assert!(validator.is_valid(&row));
        }
        let text = original["expected"]["value"]["jsonl"].as_str().unwrap();
        for stream in [
            json!([]),
            json!(""),
            json!(text.replace('\n', "\r\n")),
            json!(text.strip_suffix('\n').unwrap()),
        ] {
            let mut row = original.clone();
            row["expected"]["value"]["jsonl"] = stream;
            reject(&row);
        }
    }
}

#[test]
#[trace("TC-231", "FR-311-AC-8")]
fn stream_capture_requires_the_exit_and_every_line_in_emission_order() {
    let corpus = fixture();
    for (class, exit, count) in [("positive", 10, 4), ("refusal", 0, 2)] {
        let id = format!("V1-RUN-004-{class}");
        let row = vector(&corpus, &id);
        let body = request(
            row,
            &[
                ("source", &format!("run-004-{class}.native")),
                ("input", &format!("run-004-{class}-stream.json")),
                ("bytes", &format!("run-004-{class}-records.jsonl")),
            ],
            "native-monitor/1",
        );
        assert!(body.get("records").is_none());
        let stream = capture(&format!("{id}.jsonl"));
        let oracle = |code: i32, text: &str| json!({"disposition":"value","value":{"exit_code":code,"jsonl":text}});
        assert_eq!(row["expected"], oracle(exit, &stream));
        let lines: Vec<_> = stream.split_inclusive('\n').collect();
        assert_eq!(lines.len(), count + 1);
        let events: Vec<Value> = lines
            .iter()
            .enumerate()
            .map(|(i, line)| {
                let event: Value = serde_json::from_str(line).unwrap();
                assert_eq!(
                    jcs_canonicalize(&event).unwrap(),
                    line.strip_suffix('\n').unwrap().as_bytes()
                );
                assert_eq!(
                    event["format"],
                    if i == count {
                        "filament.monitor-summary/1"
                    } else {
                        "filament.monitor-event/1"
                    }
                );
                event
            })
            .collect();
        let summary = &events[count];
        assert_eq!(summary["records"], 5);
        if class == "positive" {
            for (i, clause, truth) in [(2, "Reaches", true), (3, "Never", false)] {
                assert_eq!(events[i]["clause"], clause);
                assert_eq!(events[i]["settled"], true);
                assert_eq!(events[i]["settlement"]["step"], "3");
                assert_eq!(events[i]["disposition"]["truth"], truth);
            }
        } else {
            assert_eq!(events[1]["record"], 4);
            assert_eq!(events[1]["category"], "refusal");
            assert_eq!(summary["refused"], 1);
            assert_eq!(
                summary["ledger"]["entries"][0]["covered"]
                    .as_array()
                    .unwrap()
                    .len(),
                2
            );
            let changed = stream.replacen("\"watermark\":2", "\"watermark\":3", 1);
            assert_ne!(row["expected"], oracle(exit, &changed));
        }
        assert_ne!(row["expected"], oracle(exit + 1, &stream));
        assert_ne!(row["expected"], oracle(exit, &lines[1..].concat()));
        assert_ne!(
            row["expected"],
            oracle(exit, &format!("{}{stream}", lines[0]))
        );
        let mut swapped = lines.clone();
        swapped.swap(0, 1);
        assert_ne!(row["expected"], oracle(exit, &swapped.concat()));
        assert_ne!(
            row["expected"],
            oracle(exit, &stream.replacen("pending", "changed", 1))
        );
        assert_ne!(
            row["expected"],
            oracle(exit, stream.strip_suffix('\n').unwrap())
        );
    }
}

fn document<'a>(row: &'a Value, id: &str) -> &'a Value {
    let captured = capture(&format!("{id}.json"));
    let value = &row["expected"]["value"];
    assert_eq!(row["expected"]["disposition"], "value");
    // Plan and lowering were captured with the outer stdout LF, while
    // analyze was captured directly from the command's byte result.
    let mut bytes = jcs_canonicalize(value).unwrap();
    if row["subject"]["operation"] == "run" {
        bytes.push(b'\n');
    }
    assert_eq!(std::str::from_utf8(&bytes).unwrap(), captured, "{id}");
    value
}

#[test]
#[trace("FR-336-AC-1", "FR-051-AC-9", "FR-836-AC-1")]
fn related_send_replay_retains_the_failed_node_and_annotation() {
    let corpus = fixture();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("proposals/conformance-corpus-v1/fixtures/inputs");
    let mut traces = Vec::new();
    for class in ["positive", "refusal"] {
        let id = format!("V1-PROT-007-{class}");
        let row = vector(&corpus, &id);
        let dir = format!("prot-007/{class}");
        let body = request(
            row,
            &[
                ("source", &format!("{dir}/order.native")),
                ("input", &format!("{dir}/positive.json")),
                ("model", &format!("{dir}/run-012-model.json")),
                ("object-context", &format!("{dir}/run-012-start.json")),
                ("bytes", &format!("{dir}/trace.json")),
            ],
            "native-analyze/1",
        );
        let read = |name: &str| std::fs::read(root.join(&dir).join(name)).unwrap();
        let json = |name: &str| serde_json::from_slice::<Value>(&read(name)).unwrap();
        assert_eq!(body["models"][0]["source"]["file"], "run-012-model.json");
        assert_eq!(
            body["documents"],
            json!([{"file":"run-012-start.json"},{"file":"trace.json"}])
        );
        let source = String::from_utf8(read("order.native")).unwrap();
        assert!(source.contains("relationship Owns = M::owns;"));
        assert!(source.contains("send Placed via Order as (placed: Ack) related by Owns (k, k)"));
        let snapshot = json("run-012-start.json");
        assert_eq!(snapshot["identity"], body["source_observation"]);
        let extent = &snapshot["relationships"][0];
        assert_eq!(
            extent["relationship"],
            "ix://test/fill/relationship/Cell-owns-Cell"
        );
        assert_eq!(extent["complete"], true);
        let model = json("run-012-model.json");
        assert!(model["types"].as_array().unwrap().iter().any(|ty| {
            ty["relationships"].as_array().is_some_and(|links| {
                links
                    .iter()
                    .any(|link| link["identity"] == extent["relationship"])
            })
        }));
        let cell = &body["subject"]["protocol"]["over"]["reference"];
        assert_eq!(
            cell,
            &json!({"key":"c","population":"ix://test/fill/cells"})
        );
        let trace = json("trace.json");
        assert_eq!(trace["format"], "filament.protocol-trace/v1");
        assert_eq!(
            trace["identity"],
            json!({"authority":"test","identity":"order-trace"})
        );
        assert_eq!(
            body["items"],
            json!([{"claim":"Flow","kind":"finite-replay","trace":trace["identity"]}])
        );
        assert_eq!(trace["prefix"].as_array().unwrap().len(), 1);
        assert_eq!(trace["prefix"][0]["transition"]["node"], "Main/Placed");
        let outcome = document(row, &id);
        let item = &outcome["items"][0];
        assert_eq!(item["request"]["trace"], trace["identity"]);
        let record = &item["record"];
        if class == "positive" {
            assert_eq!(extent["instances"], json!([{"source":cell,"target":cell}]));
            assert_eq!(outcome["category"], "success");
            assert_eq!(record["result"], "proved");
            assert_eq!(record["certification"], "certified");
            assert_eq!(record["steps"], 1);
            assert_eq!(
                record["basis"],
                json!({"type":"bounded-complete","depth":1})
            );
        } else {
            assert_eq!(extent["instances"], json!([]));
            assert_eq!(outcome["category"], "refusal");
            assert_eq!(record["result"], "declined");
            assert_eq!(
                record["diagnostic"],
                json!({
                    "code":"invalid_runtime_input","cause":"invalid-value",
                    "detail":{"position":0,"node":"Main/Placed","relationship":"Owns"}
                })
            );
            let stale = vector(&corpus, "V1-PROT-025-refusal");
            assert_eq!(
                stale["expected"]["value"]["items"][0]["record"]["diagnostic"]["detail"],
                json!({"position":0})
            );
        }
        traces.push(trace);
    }
    let positive = &traces[0]["prefix"][0];
    let refusal = &traces[1]["prefix"][0];
    assert_eq!(positive["transition"], refusal["transition"]);
    assert_eq!(positive["send_record"], refusal["send_record"]);
    assert_ne!(positive["post_state"]["key"], refusal["post_state"]["key"]);
}

#[test]
#[trace("FR-336-AC-1")]
fn plan_and_lowering_keep_complete_native_results_and_adverse_inputs() {
    let corpus = fixture();
    for (class, plan, lowering, policy) in [
        ("positive", "run021.json", "temp019.json", "NotFour"),
        (
            "refusal",
            "run021-refusal.json",
            "temp019-unsupported.json",
            "MissingPolicy",
        ),
    ] {
        let id = format!("V1-RUN-021-{class}");
        let row = vector(&corpus, &id);
        let body = request(
            row,
            &[
                ("source", "run021.native"),
                ("input", plan),
                ("model", "plan-counter.semantic-ir.json"),
                ("input", "run021-start.json"),
            ],
            "native-run/1",
        );
        assert_eq!(
            body["models"][0]["source"]["file"],
            "plan-counter.semantic-ir.json"
        );
        assert_eq!(body["synthesis"]["initial"], "run021-start.json");
        assert_eq!(body["synthesis"]["policy"], json!([policy]));
        let result = document(row, &id);
        if class == "positive" {
            assert_eq!(result["synthesis"]["status"], "optimal");
            assert_eq!(result["synthesis"]["certification"], "certified");
            assert_eq!(
                result["synthesis"]["replay"],
                json!({"outcome":"reproduced","steps":5})
            );
        } else {
            assert_eq!(result["category"], "refusal");
            assert_eq!(result["diagnostics"][0]["cause"], "missing-name");
            assert_eq!(
                result["diagnostics"][0]["details"]["path"],
                "/request/synthesis/policy/0"
            );
        }

        let id = format!("V1-TEMP-019-{class}");
        let row = vector(&corpus, &id);
        let body = request(
            row,
            &[("source", "temp019.native"), ("input", lowering)],
            "native-run/1",
        );
        let result = &document(row, &id)["tl_lowering"];
        assert_eq!(
            result["correspondence"],
            body["tl_lowering"]["correspondence"]
        );
        if class == "positive" {
            assert_eq!(result["disposition"], "supported");
            assert_eq!(result["formula"], "G[0,3] p0");
        } else {
            assert_eq!(result["disposition"], "unsupported");
            assert_eq!(result["dimensions"], json!(["direction"]));
        }
    }
}

#[test]
#[trace("FR-336-AC-1", "FR-521-AC-2")]
fn infinite_trace_outcomes_keep_distinct_results_and_exact_axes() {
    let corpus = fixture();
    for (case, file, result, execution, truth, settlement) in [
        (
            "positive",
            "proved",
            "proved",
            Some("completed"),
            Some("true"),
            "closed-scope",
        ),
        (
            "refusal",
            "refuted",
            "refuted",
            Some("completed"),
            Some("false"),
            "decisive-counterexample",
        ),
        (
            "horizon",
            "horizon",
            "inconclusive",
            Some("completed"),
            None,
            "unsettled",
        ),
        (
            "resource",
            "resource",
            "incomplete",
            Some("failed"),
            None,
            "unsettled",
        ),
        (
            "unsupported",
            "unsupported",
            "unsupported",
            None,
            None,
            "unavailable",
        ),
    ] {
        let id = format!("V1-TEMP-025-{case}");
        let row = vector(&corpus, &id);
        let body = request(
            row,
            &[
                ("source", "temp-025/workflow.fsl"),
                ("input", &format!("temp-025/{file}.json")),
                ("model", "temp-025/counter.json"),
                ("object-context", "temp-025/start.json"),
            ],
            "native-analyze/1",
        );
        assert_eq!(body["models"][0]["source"]["file"], "counter.json");
        assert_eq!(body["documents"], json!([{"file":"start.json"}]));
        let item = &document(row, &id)["items"][0];
        assert_eq!(item["claim_name"], body["items"][0]["claim"]);
        assert_eq!(item["record"]["result"], result);
        let activation = if execution.is_some() {
            "active"
        } else {
            "unavailable"
        };
        assert_eq!(
            item["axes"],
            json!({"activation":activation,"execution":execution,"truth":truth,"settlement":settlement})
        );
        match case {
            "positive" => assert_eq!(item["certificate"]["accepted"], true),
            "refusal" => assert_eq!(item["replay"]["reproduced"], true),
            "horizon" => {
                assert_eq!(body["items"][0]["temporal"], json!({"max_depth":1}));
                assert_eq!(
                    item["record"]["cause"],
                    json!({"kind":"bound-reached","depth":1})
                );
            }
            "resource" => {
                assert_eq!(
                    body["items"][0]["temporal"],
                    json!({"limits":{"max_states":1}})
                );
                assert_eq!(item["record"]["cause"]["setting"], "model_check.max_states");
            }
            "unsupported" => assert_eq!(body["engine_set"], "empty"),
            _ => unreachable!(),
        }
    }
}
