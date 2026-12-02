// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! FR-832 wire-shape qualification. These schema checks do not assert the
//! strict reader's model, binding, Boolean-body or completeness joins.

use ix_trace_rs::trace;
use serde_json::{Value, json};

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const PACKAGE: &str =
    include_str!("../proposals/checked-package-v2/fixtures/positive-clause-operations.json");

fn schema() -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(SCHEMA).expect("published schema is JSON");
    jsonschema::meta::validate(&schema).expect("published schema is valid Draft 2020-12");
    jsonschema::validator_for(&schema).expect("published schema compiles")
}

fn package() -> Value {
    serde_json::from_str(PACKAGE).expect("published positive package is JSON")
}

fn row() -> Value {
    // Deliberately qualify shape only: resolving these references and the
    // clause against a selected model is the strict reader's separate job.
    json!({
        "owner": {"package": "money", "path": ["Money"], "ordinal": 0},
        "clause": "ix://example/money/Money/NonNegative",
        "body": {"package": "money", "path": ["NonNegative", "body"], "ordinal": 0},
        "self_parameter": {"package": "money", "path": ["NonNegative", "self"], "ordinal": 0},
        "applies_to": [
            {"package": "money", "path": ["Money"], "ordinal": 0},
            {"package": "money", "path": ["TaxedMoney"], "ordinal": 0}
        ]
    })
}

#[trace("FR-832-AC-1")]
#[test]
fn wire_accepts_absent_empty_and_structurally_complete_invariant_forms() {
    let validator = schema();
    let mut package = package();
    assert!(package.get("type_invariant_forms").is_none());
    assert!(validator.is_valid(&package), "unchanged positive package");
    for forms in [json!([]), json!([row()])] {
        package["type_invariant_forms"] = forms;
        let errors: Vec<_> = validator.iter_errors(&package).collect();
        assert!(errors.is_empty(), "valid carrier shape: {errors:?}");
    }
}

#[trace("FR-832-AC-1")]
#[test]
fn wire_refuses_null_non_array_and_open_or_incomplete_invariant_rows() {
    let validator = schema();
    let mut cases = vec![Value::Null, json!({}), json!([null])];
    for member in ["owner", "clause", "body", "self_parameter", "applies_to"] {
        let mut incomplete = row();
        incomplete.as_object_mut().unwrap().remove(member);
        cases.push(json!([incomplete]));
    }
    let mut extra = row();
    extra["invented_receiver"] = json!(true);
    cases.push(json!([extra]));
    for forms in cases {
        let mut package = package();
        package["type_invariant_forms"] = forms;
        let errors: Vec<_> = validator.iter_errors(&package).collect();
        assert!(!errors.is_empty(), "malformed carrier admitted: {package}");
        assert!(
            errors.iter().any(|error| error
                .instance_path()
                .to_string()
                .starts_with("/type_invariant_forms")),
            "wrong refusal locus: {errors:?}"
        );
    }
}

#[trace("FR-832-AC-1")]
#[test]
fn wire_refuses_empty_identity_duplicate_types_and_malformed_node_references() {
    let validator = schema();
    let mut cases = Vec::new();
    for clause in [json!(""), Value::Null, json!(42)] {
        let mut changed = row();
        changed["clause"] = clause;
        cases.push(changed);
    }
    for applies in [json!([]), json!([row()["owner"], row()["owner"]])] {
        let mut changed = row();
        changed["applies_to"] = applies;
        cases.push(changed);
    }
    for member in ["owner", "body", "self_parameter"] {
        for invalid in [
            json!({"package": "money", "path": ["Money"]}),
            json!({"package": "money", "path": [], "ordinal": 0}),
            json!({"package": "money", "path": ["Money"], "ordinal": -1}),
            json!({"package": "money", "path": ["Money"], "ordinal": 0, "extra": 1}),
        ] {
            let mut changed = row();
            changed[member] = invalid;
            cases.push(changed);
        }
    }
    let mut changed = row();
    changed["applies_to"] = json!([{"package": "money", "path": ["Money"]}]);
    cases.push(changed);
    for changed in cases {
        let mut package = package();
        package["type_invariant_forms"] = json!([changed]);
        let errors: Vec<_> = validator.iter_errors(&package).collect();
        assert!(!errors.is_empty(), "malformed row admitted: {package}");
        assert!(
            errors.iter().any(|error| error
                .instance_path()
                .to_string()
                .starts_with("/type_invariant_forms/0/")),
            "wrong refusal locus: {errors:?}"
        );
    }
}
