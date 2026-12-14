// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Agent-IX

//! Authored scoped-guard schema qualification. Contract IR separately
//! exercises semantic admission against these same authored package bytes.

use ix_trace_rs::trace;
use serde_json::{Value, json};

#[path = "support/operand_slots.rs"]
mod operand_slots;

const SCHEMA: &str = include_str!("../proposals/checked-package-v2/schema.json");
const PACKAGE: &str =
    include_str!("../proposals/checked-package-v2/fixtures/positive-guard-families.json");
const VECTORS: &str = include_str!("../proposals/checked-package-v2/guard-family-vectors.json");
const LEGACY: &str =
    include_str!("../proposals/checked-package-v2/fixtures/positive-timed-clause-nodes.json");

fn validator(definition: &str) -> jsonschema::Validator {
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema JSON");
    jsonschema::validator_for(
        &json!({"$defs":schema["$defs"],"$ref":format!("#/$defs/{definition}")}),
    )
    .expect("definition schema")
}

fn apply(value: &mut Value, patch: &Value) {
    let path = patch["path"].as_str().expect("patch path");
    let (parent, member) = path.rsplit_once('/').expect("patch member");
    let target = value.pointer_mut(parent).expect("patch parent");
    match (patch["op"].as_str().expect("patch operation"), target) {
        ("replace", Value::Object(fields)) => {
            *fields.get_mut(member).expect("existing member") = patch["value"].clone()
        }
        ("replace", Value::Array(items)) => {
            items[member.parse::<usize>().expect("index")] = patch["value"].clone()
        }
        ("remove", Value::Array(items)) => {
            items.remove(member.parse::<usize>().expect("index"));
        }
        ("add", Value::Array(items)) if member == "-" => items.push(patch["value"].clone()),
        ("add", Value::Array(items)) => items.insert(
            member.parse::<usize>().expect("index"),
            patch["value"].clone(),
        ),
        other => panic!("unsupported authored patch {other:?}"),
    }
}

#[trace("FR-322-AC-568", "FR-322-AC-569")]
#[test]
fn scoped_guard_family_schema_vectors() {
    let package: Value = serde_json::from_str(PACKAGE).expect("authored package");
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    let package_validator = jsonschema::validator_for(&schema).expect("package validator");
    let errors: Vec<_> = package_validator
        .iter_errors(&package)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect();
    assert!(errors.is_empty(), "authored package: {errors:?}");
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let cases = vectors["schema_cases"].as_array().expect("schema cases");
    let part_validator = validator("TimedGuardPart");
    assert_eq!(cases.len(), 15);
    for case in cases {
        let mut part = package
            .pointer(vectors["part_pointer"].as_str().expect("part pointer"))
            .expect("authored scoped part")
            .clone();
        for patch in case["patch"].as_array().expect("patch") {
            apply(&mut part, patch);
        }
        assert_eq!(
            part_validator.is_valid(&part),
            case["valid"].as_bool().expect("expected validity"),
            "{}",
            case["id"]
        );
    }
}

#[trace("FR-322-AC-570")]
#[test]
fn scoped_guard_schema_does_not_widen_legacy_or_clock_predicate() {
    let package: Value = serde_json::from_str(PACKAGE).expect("authored scoped package");
    let part = &package["semantic_graph"]["nodes"][94]["body"]["members"][1]["value"]["members"][0];
    assert!(validator("TimedGuardPart").is_valid(part));
    assert!(!validator("ClockPredicatePart").is_valid(part));
    assert!(!validator("SemanticTerm").is_valid(part));
    let legacy: Value = serde_json::from_str(LEGACY).expect("legacy package");
    for node in legacy["semantic_graph"]["nodes"]
        .as_array()
        .expect("legacy nodes")
    {
        if node["semantic_form"] == "clock_guard" {
            for part in node["body"]["members"][1]["value"]["members"]
                .as_array()
                .expect("legacy parts")
            {
                assert!(
                    validator("TimedGuardPart").is_valid(part),
                    "existing guard part"
                );
                assert!(
                    part["members"]
                        .as_array()
                        .expect("part")
                        .iter()
                        .all(|member| member["name"] != "families")
                );
            }
        }
    }
}

fn constraint_at_milliseconds(constraint: &Value, milliseconds: u64) -> bool {
    let members = constraint["body"]["members"]
        .as_array()
        .expect("constraint members");
    let (numerator, denominator) = members[5]["value"]["value"]
        .as_str()
        .expect("exact bound")
        .split_once('/')
        .expect("rational bound");
    let left = u128::from(milliseconds) * denominator.parse::<u128>().expect("denominator");
    let right = numerator.parse::<u128>().expect("numerator") * 1000;
    match members[4]["value"]["value"].as_str().expect("comparison") {
        "lt" => left < right,
        "gt" => left > right,
        other => panic!("unexpected authored comparison {other}"),
    }
}

#[trace("FR-322-AC-568", "FR-415-AC-33")]
#[test]
fn scoped_guard_witness_unions_alternatives_before_quantifying_slots() {
    let package =
        operand_slots::index_view(&serde_json::from_str(PACKAGE).expect("authored package"));
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes");
    let family = &nodes[94]["body"]["members"][1]["value"]["members"][0]["members"][1]["value"]["members"]
        [0];
    let alternatives: Vec<_> = family["members"][3]["value"]["members"]
        .as_array()
        .expect("alternatives")
        .iter()
        .map(|part| {
            let target = &part["members"][1]["target"];
            nodes
                .iter()
                .find(|node| node["node_id"] == *target)
                .expect("authored constraint target")
        })
        .collect();
    assert_eq!(alternatives.len(), 2);
    let union = |value| {
        alternatives
            .iter()
            .any(|constraint| constraint_at_milliseconds(constraint, value))
    };
    assert!([3, 9].into_iter().all(union));
    assert!(![3, 6].into_iter().all(union));
    assert!([6, 9].into_iter().any(union));
    assert!(![6].into_iter().any(union));
    assert!(std::iter::empty().all(union));
    assert!(!std::iter::empty().any(union));
    assert!(
        !alternatives.iter().any(|constraint| [3, 9]
            .into_iter()
            .all(|value| constraint_at_milliseconds(constraint, value))),
        "two flat each alternatives reject the grouped witness"
    );
}
