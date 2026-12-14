// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! The two typed Runtime/Run packets use listed provisions relative to their descriptors.

use super::{corpus, input, vector};
use ix_trace_rs::trace;
use serde_json::{Value, json};
use std::path::Path;

fn wire(value: &Value) -> Value {
    serde_json::from_str(value.as_str().expect("owner wire text")).expect("owner wire JSON")
}

pub(super) fn check_provisions(row: &Value, request: &Value, path: &str) {
    let directory = Path::new(path).parent().unwrap();
    let mut files = vec![json!({"kind":"input","path":path})];
    let mut add = |kind: &str, file: &Value| {
        files.push(json!({"kind":kind, "path":directory.join(file.as_str().unwrap())}));
    };
    let read = |file: &Value| {
        input(
            directory
                .strip_prefix("inputs")
                .unwrap()
                .join(file.as_str().unwrap())
                .to_str()
                .unwrap(),
        )
    };
    let owner = &row["expected"]["value"]["owner"];
    assert_eq!(row["expected"]["disposition"], "value");
    assert_eq!(row["subject"]["consumer_type"], "runtime");
    assert_eq!(row["subject"]["operation"], "run");
    assert_eq!(&request["fixture"], owner);
    match row["capability_id"].as_str().unwrap() {
        "V1-RUN-006" => {
            assert_eq!(owner, "plan-authority");
            add("source", &request["program"]);
            for model in request["models"].as_array().unwrap() {
                add("model", model);
            }
            add("bytes", &request["progress"]);
            assert!(request["events"].is_null());
        }
        "V1-RUN-007" => {
            assert_eq!(owner, "closed-population-query");
            for name in ["context", "components", "bundle", "lineage"] {
                add("bytes", &request[name]);
            }
            assert_eq!(request["children"], json!([]));
            add("bytes", &read(&request["context"])["producer"]);
            let components = read(&request["components"]);
            for (name, component) in components.as_object().unwrap() {
                if name == "observations" {
                    for record in component.as_array().unwrap() {
                        add("bytes", &record["bytes"]);
                    }
                } else {
                    add("bytes", &component["bytes"]);
                }
            }
        }
        other => panic!("unexpected packet {other}"),
    }
    let listed = row["input"]["files"].as_array().unwrap();
    assert_eq!(files.len(), listed.len());
    for file in files {
        assert!(listed.contains(&file), "missing {file}");
    }
}

#[test]
#[trace("FR-336-AC-1", "FR-061-AC-3")]
fn plan_authority_binds_the_emitted_claim_tick_and_progress() {
    let corpus = corpus();
    let expected =
        |suffix: &str| &vector(&corpus, &format!("V1-RUN-006-{suffix}"))["expected"]["value"];
    let admitted = expected("positive");
    assert_eq!(admitted["variant"], "admitted");
    let payload = &admitted["payload"];
    let mut request = input("plan-authority/fixture.json");
    let claim = &request["checked_claim"];
    let association = wire(&payload["association_bytes"]);
    let progress = wire(&payload["progress_bytes"]);
    let order = wire(&payload["order_bytes"]);
    let row = &association["rows"][0];
    assert_eq!(payload["original_source"]["identity"], request["source"][1]);
    assert_eq!(
        payload["original_source"]["authority"],
        request["source"][0]
    );
    assert_eq!(wire(&row["claim"]["clause_node"]), claim[1]);
    assert_eq!(row["claim"]["role"], claim[2]["role"]);
    assert_eq!(row["claim"]["ordinal"], claim[2]["ordinal"].to_string());
    assert_eq!(
        association["progress_document_identity"],
        progress["identity"]
    );
    assert_eq!(
        association["population_identity"],
        progress["subject"]["population_identity"]
    );
    assert_eq!(
        association["progress_authority_identity"],
        progress["payload"]["authority_identity"]
    );
    assert_eq!(order["source"]["period"], payload["checked_tick_period"]);
    assert_eq!(
        order["source"]["operation"],
        wire(&row["source"]["operation_node"])
    );
    assert_eq!(
        payload["checked_tick_period"],
        json!({"numerator":"2","denominator":"1"})
    );
    assert_eq!(admitted["budget"]["read_storage_consumed"], 84_177_406);
    assert!(wire(&payload["package_bytes"])["checked_term_data"].is_object());

    request["checked_claim"][2]["ordinal"] = json!(1);
    assert_eq!(request, input("plan-authority/foreign-ordinal.json"));
    assert_eq!(expected("refusal")["variant"], "claim");
    assert_eq!(expected("refusal")["payload"], Value::Null);
    let empty = expected("empty-progress");
    assert_eq!(input("plan-authority/progress.json"), json!({}));
    assert_eq!(empty["variant"], "progress-admission");
    assert_eq!(
        empty["payload"]["cause"]["payload"]["code"],
        "QOBS-AUTH-INVALID-SELECTION"
    );
    assert_eq!(empty["budget"]["consumed"], json!({"work":0,"storage":0}));
}

#[test]
#[trace(
    "FR-336-AC-1",
    "FR-112-AC-1",
    "FR-112-AC-3",
    "FR-112-AC-4",
    "FR-112-AC-5",
    "FR-113-AC-5"
)]
fn closed_population_counts_each_declared_member_in_its_own_window_or_snapshot() {
    let corpus = corpus();
    let outcome = |suffix: &str| {
        let expected = &vector(&corpus, &format!("V1-RUN-007-{suffix}"))["expected"]["value"];
        assert_eq!(expected["variant"], "evaluated");
        let payload = &expected["payload"];
        let native = wire(&payload["native_bytes"]);
        let mut usage = native["usage"].clone();
        usage["output_bytes"] = json!(payload["native_bytes"].as_str().unwrap().len());
        assert_eq!(usage.as_object().unwrap().len(), 7);
        assert_eq!(payload["usage"], usage);
        native
    };
    for (suffix, case, times, bounds) in [
        (
            "positive",
            "first-window",
            &["0", "29"][..],
            Some(("0", "30")),
        ),
        (
            "second-window",
            "second-window",
            &["30"][..],
            Some(("30", "60")),
        ),
        ("snapshot", "snapshot", &["-100", "100"][..], None),
    ] {
        let part = |name: &str| {
            input(&format!(
                "closed-population-query/{case}-{name}.native.json"
            ))
        };
        let population = part("population");
        let payload = &population["payload"];
        let selection = &payload["selection"];
        let native = outcome(suffix);
        let result = &native["outcome"];
        assert_eq!(
            native["population_identity"],
            payload["population_identity"]
        );
        assert_eq!(
            native["membership_rule_identity"],
            payload["membership_rule_identity"]
        );
        assert_eq!(
            native["closure_component_identity"],
            part("closure")["identity"]
        );
        assert_eq!(result["status"], "complete");
        assert_eq!(result["value"], json!({"kind":"count","value":times.len()}));
        assert_eq!(
            result["participation"].as_array().unwrap().len(),
            times.len()
        );
        assert_eq!(
            payload["required_members"].as_array().unwrap().len(),
            times.len()
        );
        if let Some((start, end)) = bounds {
            assert_eq!(selection["kind"], "event-time-window");
            assert_eq!(selection["start_nanos"], start);
            assert_eq!(selection["end_exclusive_nanos"], end);
            let progress = part("progress");
            assert_eq!(progress["payload"]["boundary"]["lower_nanos"], start);
            assert_eq!(
                progress["payload"]["boundary"]["carrier_end_exclusive_nanos"],
                end
            );
        } else {
            assert_eq!(selection["kind"], "snapshot");
        }
        // Participation follows the position ledger. In the snapshot its order
        // is the reverse of the member declarations and observation files.
        let ledger = part("position");
        let completeness = part("completeness");
        assert_eq!(native["position_component_identity"], ledger["identity"]);
        assert_eq!(
            native["completeness_component_identity"],
            completeness["identity"]
        );
        let positions = ledger["payload"]["positions"].as_array().unwrap();
        let facts = completeness["payload"]["facts"].as_array().unwrap();
        assert_eq!(positions.len(), times.len());
        assert_eq!(facts.len(), times.len());
        for (i, time) in times.iter().enumerate() {
            let record = part(&format!("observation-{i}"));
            let observation = &record["payload"]["observation_id"];
            let fact = facts
                .iter()
                .find(|fact| &fact["observation_identity"] == observation)
                .expect("declared member for each observation");
            assert_eq!(fact["member_identity"], payload["required_members"][i]);
            let position = positions
                .iter()
                .position(|entry| &entry["observation_identity"] == observation)
                .expect("ledger position for each observation");
            assert_eq!(positions[position]["position"], position.to_string());
            let member = &result["participation"][position];
            assert_eq!(member["position"], position);
            assert_eq!(member["included"], true);
            assert_eq!(member["member_identity"], fact["member_identity"]);
            assert_eq!(&member["observation_identity"], observation);
            assert_eq!(record["payload"]["event_time_nanos"], *time);
        }
    }
    let mut original = input("closed-population-query/first-window-fixture.json");
    assert_eq!(
        original["query"][10],
        outcome("positive")["population_identity"]
    );
    original["query"][10] = json!("foreign-independent-selection");
    assert_eq!(
        original,
        input("closed-population-query/foreign-population.json")
    );
    let refusal = outcome("refusal");
    assert_eq!(refusal["outcome"]["status"], "refused");
    assert_eq!(refusal["outcome"]["reason"], "foreign-authority");
}
