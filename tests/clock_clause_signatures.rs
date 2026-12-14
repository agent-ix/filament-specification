// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! FR-341 clock-signature package and selected-document qualification.
//! Full strict-reader admission/refusal belongs to filament-contract-ir.

use ix_trace_rs::trace;
use serde_json::Value;
use std::path::Path;

#[path = "support/operand_slots.rs"]
mod operand_slots;

const ROOT: &str = "proposals/checked-package-v2";
const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");

fn published(path: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(ROOT).join(path);
    serde_json::from_slice(&std::fs::read(path).expect("published fixture is readable"))
        .expect("published fixture is JSON")
}

#[trace("FR-341-AC-27")]
#[test]
fn clock_clause_signatures_publish_real_pre_and_post_clauses() {
    let schema: Value = serde_json::from_str(SCHEMA).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let vectors = published("clock-clause-signature-vectors.json");
    let cases = vectors["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 4);
    for case in cases {
        let package = published(case["fixture"].as_str().unwrap());
        validator.validate(&package).unwrap_or_else(|error| {
            panic!(
                "{}: schema defect at {}: {error}",
                case["id"],
                error.instance_path()
            )
        });
        let indexed = operand_slots::index_view(&package);
        let nodes = indexed["semantic_graph"]["nodes"].as_array().unwrap();
        let clauses: Vec<_> = nodes
            .iter()
            .filter(|node| node["semantic_form"] == "state_clause")
            .collect();
        assert_eq!(
            clauses.len(),
            2,
            "{}: real precondition and postcondition are present",
            case["id"]
        );
        assert_eq!(
            clauses[0]["body"]["operation"]["member"]["clause"],
            "precondition"
        );
        assert_eq!(
            clauses[1]["body"]["operation"]["member"]["clause"],
            "postcondition"
        );
        let names = indexed["claim_names"]
            .as_array()
            .expect("named clause carriers");
        assert_eq!(names.len(), 2, "each ordinary clause has its own name row");
        assert_ne!(names[0]["name"], names[1]["name"]);
        assert_ne!(
            names[0]["declaration_region"],
            names[1]["declaration_region"]
        );
        for clause in clauses {
            let named: Vec<_> = names
                .iter()
                .filter(|row| row["declaration"] == clause["node_id"])
                .collect();
            assert_eq!(
                named.len(),
                1,
                "each clause occurrence is named exactly once"
            );
            assert_eq!(named[0]["occurrence"]["role"], "claim");
            assert_eq!(named[0]["occurrence"]["ordinal"], 0);
            let source = indexed["source_map"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["node_id"] == clause["node_id"] && row["role"] == "claim")
                .unwrap();
            assert_eq!(named[0]["declaration_region"], source["regions"][0]);
            for binder in clause["body"]["arguments"][0]["members"]
                .as_array()
                .unwrap()
            {
                assert!(nodes.iter().any(|node| node["semantic_form"] == "parameter"
                    && node["node_id"] == binder["target"]));
            }
            assert_eq!(
                clause["body"]["arguments"][1]["target"],
                nodes[9]["node_id"]
            );
            assert_eq!(nodes[9]["body"]["members"][1]["value"]["value"], "Work");
        }
        assert!(
            !nodes.iter().any(|node| node["semantic_form"] == "clock"),
            "no Clock value node supplies a fabricated binder type"
        );
    }
}

/// Compare the authored value slots with the actual referenced binders. This
/// qualifies the published signature expectations, not full reader admission.
#[trace("FR-341-AC-27")]
#[test]
fn clock_clause_signature_vectors_match_selected_operation_value_slots() {
    let vectors = published("clock-clause-signature-vectors.json");
    for case in vectors["cases"].as_array().unwrap() {
        let package = operand_slots::index_view(&published(case["fixture"].as_str().unwrap()));
        let nodes = package["semantic_graph"]["nodes"].as_array().unwrap();
        let document = published(case["document"].as_str().unwrap());
        let owner = document["types"]
            .as_array()
            .unwrap()
            .iter()
            .find(|ty| ty["identity"] == nodes[4]["owner"]["node"])
            .unwrap();
        let operations: Vec<_> = owner["operations"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|operation| {
                operation["name"] == nodes[9]["body"]["members"][1]["value"]["value"]
            })
            .collect();
        assert_eq!(
            operations.len(),
            1,
            "{}: original operation exists uniquely",
            case["id"]
        );
        let operation = operations[0];
        assert_eq!(operation["identity"], "ix://acme/orders/Order/Work");
        let mut expected = vec![(Value::from("self"), nodes[5]["node_id"].clone())];
        for parameter in operation["params"].as_array().unwrap() {
            match parameter["typeRef"].as_str().unwrap() {
                "ix://filament/native/Clock" => {}
                "ix://filament/native/Integer" => {
                    expected.push((parameter["name"].clone(), nodes[1]["node_id"].clone()))
                }
                other => panic!("the published four cases have an unexpected type: {other}"),
            }
        }
        for clause in nodes
            .iter()
            .filter(|node| node["semantic_form"] == "state_clause")
        {
            let actual: Vec<_> = clause["body"]["arguments"][0]["members"]
                .as_array()
                .unwrap()
                .iter()
                .map(|reference| {
                    let parameter = nodes
                        .iter()
                        .find(|node| node["node_id"] == reference["target"])
                        .unwrap();
                    assert_eq!(parameter["semantic_form"], "parameter");
                    (
                        parameter["body"]["members"][0]["value"]["value"].clone(),
                        parameter["semantic_type"].clone(),
                    )
                })
                .collect();
            assert_eq!(
                actual
                    .iter()
                    .map(|(name, _)| name.clone())
                    .collect::<Vec<_>>(),
                *case["binders"].as_array().unwrap()
            );
            assert_eq!(
                actual == expected,
                case["expected"] == "admitted",
                "{}: the authored disposition agrees with the actual value signature",
                case["id"]
            );
        }
    }
}
