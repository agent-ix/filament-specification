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

#[trace("FR-322-AC-569")]
#[test]
fn scoped_guard_references_are_closed_throughout_full_packages() {
    let package: Value = serde_json::from_str(PACKAGE).expect("authored package");
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    let validator = jsonschema::validator_for(&schema).expect("package validator");
    let part = "/semantic_graph/nodes/94/body/members/1/value/members/0";
    let family = format!("{part}/members/1/value/members/0");
    let child = format!("{family}/members/3/value/members/0");
    let mut with_own_constraint = package.clone();
    let constraint = with_own_constraint
        .pointer(&format!("{child}/members/1"))
        .unwrap()
        .clone();
    with_own_constraint
        .pointer_mut(&format!("{part}/members"))
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(constraint.clone());
    let nested_case = vectors["reader_cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|case| case["subject"] == "nested-each")
        .unwrap();
    let mut nested = package.clone();
    for patch in nested_case["patch"].as_array().unwrap() {
        apply(&mut nested, patch);
    }
    let inner = format!("{child}/members/1/value/members/0");
    let inner_child = format!("{inner}/members/3/value/members/0");
    nested
        .pointer_mut(&format!("{inner_child}/members"))
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(constraint);
    let cases = [
        (&package, format!("{part}/members/0/value")),
        (&package, format!("{family}/members/0/value")),
        (&package, format!("{family}/members/1/value/members/0")),
        (&package, format!("{child}/members/0/value")),
        (&package, format!("{child}/members/1")),
        (&with_own_constraint, format!("{part}/members/2")),
        (&nested, format!("{inner}/members/0/value")),
        (&nested, format!("{inner}/members/1/value/members/0")),
        (&nested, format!("{inner_child}/members/0/value")),
        (&nested, format!("{inner_child}/members/1")),
    ];
    for (base, pointer) in cases {
        assert!(validator.is_valid(base), "valid layout at {pointer}");
        let mut extra = base.pointer(&pointer).unwrap().clone();
        extra["extra"] = json!(true);
        for (label, reference) in [
            ("absent target", json!({"term":"reference"})),
            (
                "malformed target",
                json!({"term":"reference", "target":false}),
            ),
            ("unknown field", extra),
        ] {
            let mut candidate = base.clone();
            *candidate.pointer_mut(&pointer).unwrap() = reference;
            assert!(!validator.is_valid(&candidate), "{label} at {pointer}");
        }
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
    assert_eq!(
        serde_json::to_vec(&legacy["semantic_graph"]["nodes"][47]).expect("bounded guard bytes"),
        serde_json::to_vec(&package["semantic_graph"]["nodes"][47])
            .expect("retained bounded guard bytes")
    );
    assert_eq!(
        legacy["semantic_graph"]["operand_rows"][47],
        package["semantic_graph"]["operand_rows"][47]
    );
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

#[trace("FR-322-AC-568", "FR-322-AC-569", "FR-322-AC-570")]
#[test]
fn scoped_guard_reader_vectors_have_authored_schema_and_distinct_nested_ids() {
    let package: Value = serde_json::from_str(PACKAGE).expect("authored package");
    let vectors: Value = serde_json::from_str(VECTORS).expect("vectors");
    let schema: Value = serde_json::from_str(SCHEMA).expect("schema");
    let validator = jsonschema::validator_for(&schema).expect("package validator");
    let cases = vectors["reader_cases"].as_array().expect("reader cases");
    assert_eq!(cases.len(), 16);
    let mut nested_ids = Vec::new();
    for case in cases {
        let mut candidate = package.clone();
        for patch in case["patch"].as_array().expect("patches") {
            apply(&mut candidate, patch);
        }
        assert_eq!(
            validator.is_valid(&candidate),
            !case["subject"]
                .as_str()
                .expect("subject")
                .starts_with("empty-"),
            "{}",
            case["id"]
        );
        if case["subject"] == "nested-each" || case["subject"] == "nested-some" {
            nested_ids.push(candidate["semantic_graph"]["nodes"][94]["node_id"].clone());
        }
    }
    assert_eq!(nested_ids.len(), 2);
    assert_ne!(
        nested_ids[0], nested_ids[1],
        "changing the nested quantifier changes identity"
    );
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

fn id_order(left: &Value, right: &Value, nodes: &[Value]) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let package = left["package"]
        .as_str()
        .expect("package")
        .cmp(right["package"].as_str().expect("package"));
    if package != Ordering::Equal {
        return package;
    }
    let left_path = left["path"].as_array().expect("path");
    let right_path = right["path"].as_array().expect("path");
    for (left, right) in left_path.iter().zip(right_path) {
        let order = match (left.as_str(), right.as_str()) {
            (Some(left), Some(right)) => left.cmp(right),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => id_order(
                &nodes[usize::try_from(left["node"].as_u64().expect("node index"))
                    .expect("index fits")]["node_id"],
                &nodes[usize::try_from(right["node"].as_u64().expect("node index"))
                    .expect("index fits")]["node_id"],
                nodes,
            ),
        };
        if order != Ordering::Equal {
            return order;
        }
    }
    left_path
        .len()
        .cmp(&right_path.len())
        .then_with(|| left["ordinal"].as_u64().cmp(&right["ordinal"].as_u64()))
}

#[trace("FR-322-AC-568")]
#[test]
fn scoped_guard_authored_dependencies_have_structural_order() {
    let package =
        operand_slots::index_view(&serde_json::from_str(PACKAGE).expect("authored package"));
    let nodes = package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes")
        .clone();
    for node in package["semantic_graph"]["nodes"]
        .as_array()
        .expect("nodes")
    {
        assert!(
            node["dependencies"]
                .as_array()
                .expect("dependencies")
                .windows(2)
                .all(|pair| id_order(&pair[0], &pair[1], &nodes).is_lt()),
            "dependency order for {}",
            node["node_id"]
        );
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
